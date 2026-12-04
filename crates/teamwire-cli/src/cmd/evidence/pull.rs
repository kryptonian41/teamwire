//! `teamwire evidence pull`: fetch teamwire's newest evidence and, when the
//! user has no copy, make the folder with it; when the user has one, show
//! both and replace only on a yes or `--replace`, after a zip backup
//! (ADR 0067).
//!
//! Never: write from an upstream copy that failed to fetch or breaks a
//! rule, write the compiled-in copy (that fallback belongs to install), or
//! replace without a terminal unless `--replace` says so.

use std::io::{IsTerminal as _, Write as _};
use std::path::Path;
use std::process::ExitCode;

use teamwire_core::{Clock, Platform};

use super::COMMAND;
use super::compare::{self, Decision, GIT_QUESTION, REPLACE_QUESTION, Side};
use super::folder::{init_folder, replace};
use super::git::git_state;
use super::snapshot::modified;
use super::store::{self, EvidenceSource, Fetched};
use crate::EvidencePullArgs;
use crate::cmd::shared::{REFUSED, fail, say, say_line};

/// The command that replaces without asking, for the line printed when no
/// terminal can be asked.
const REPLACE_COMMAND: &str = "teamwire evidence pull --replace";

/// What the command reads from outside: whether it may ask, and the
/// user's answer to a question.
pub(super) struct Ask<'a> {
    pub(super) terminal: bool,
    pub(super) answer: &'a mut dyn FnMut(&str) -> String,
}

impl Ask<'_> {
    /// Whether stdin and stdout are both a terminal, and an answer read
    /// from stdin after the question is printed.
    pub(super) fn terminal(answer: &mut dyn FnMut(&str) -> String) -> Ask<'_> {
        Ask {
            terminal: std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
            answer,
        }
    }
}

/// Prints `question` with no newline and reads one line from stdin. A read
/// that fails counts as an empty answer, which keeps the default.
pub(crate) fn ask_stdin(question: &str) -> String {
    say(&format!("{question} "));
    if let Err(e) = std::io::stdout().flush() {
        tracing::warn!(error = %e, "could not flush standard output");
    }
    let mut line = String::new();
    if let Err(e) = std::io::stdin().read_line(&mut line) {
        tracing::warn!(error = %e, "could not read the answer");
    }
    line
}

pub(super) fn run(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    url: &str,
    args: &EvidencePullArgs,
    ask: &mut Ask<'_>,
) -> ExitCode {
    let upstream = match store::fetch_upstream(platform, url) {
        Ok(upstream) => upstream,
        Err(e) => return fail(COMMAND, &format!("{e}\nnothing was written"), REFUSED),
    };
    let pull = Pull {
        platform,
        clock,
        home,
        url,
        args,
        upstream,
    };
    match store::locate(home) {
        EvidenceSource::Builtin => first_copy(&pull, ask),
        EvidenceSource::User(path) => existing_copy(&pull, &path, ask),
    }
}

/// What one pull works with, once the upstream copy is in hand.
struct Pull<'a> {
    platform: &'a dyn Platform,
    clock: &'a dyn Clock,
    home: &'a Path,
    url: &'a str,
    args: &'a EvidencePullArgs,
    upstream: Fetched,
}

/// No copy yet: make the folder with the upstream copy in it.
fn first_copy(pull: &Pull<'_>, ask: &mut Ask<'_>) -> ExitCode {
    let (platform, home, url, args, upstream) = (
        pull.platform,
        pull.home,
        pull.url,
        pull.args,
        &pull.upstream,
    );
    let file = store::user_file(home);
    let what = format!(
        "teamwire evidence as of {}, {} entries, from {url}",
        upstream.evidence.as_of,
        upstream.evidence.entries.len()
    );
    if args.dry_run {
        say(&format!(
            "you have no copy at {}; pull would write {what}\ndry run: nothing was written\n",
            file.display()
        ));
        return ExitCode::SUCCESS;
    }
    let git_wanted = match args.git.as_deref() {
        Some(choice) => choice == "yes",
        None if ask.terminal => compare::yes_by_default(&(ask.answer)(GIT_QUESTION)),
        None => true,
    };
    match init_folder(platform, home, git_wanted, &upstream.bytes) {
        Ok(done) => {
            let mut lines = vec![format!("wrote {}: {what}", file.display())];
            if done.git_init {
                lines.push(format!(
                    "{} is a git repository; its first commit holds the copy",
                    store::folder(home).display()
                ));
            }
            say(&(lines.join("\n") + "\n"));
            ExitCode::SUCCESS
        }
        Err(e) => fail(COMMAND, &e.to_string(), REFUSED),
    }
}

/// A copy exists: compare, then replace on a yes or `--replace`.
fn existing_copy(pull: &Pull<'_>, path: &Path, ask: &mut Ask<'_>) -> ExitCode {
    let (platform, clock, home, url, args, upstream) = (
        pull.platform,
        pull.clock,
        pull.home,
        pull.url,
        pull.args,
        &pull.upstream,
    );
    let ours = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            return fail(
                COMMAND,
                &format!("cannot read {}: {e}", path.display()),
                REFUSED,
            );
        }
    };
    let as_of = &upstream.evidence.as_of;
    if ours == upstream.bytes {
        say(&format!(
            "your copy at {} is already teamwire's, as of {as_of}; nothing to do\n",
            path.display()
        ));
        return ExitCode::SUCCESS;
    }
    // A copy that breaks a rule can still be compared and replaced; one
    // that does not parse is shown as unreadable.
    let parsed = store::parse(&ours, &path.display().to_string());
    let git = git_state(platform, &store::folder(home));
    let mine = Side {
        label: "your evidence",
        owner: "yours",
        read: match &parsed {
            Ok(e) => Ok((e.as_of.as_str(), e.entries.len())),
            Err(e) => Err(e.to_string()),
        },
        modified: modified(path),
        last_commit: git.as_ref().and_then(|g| g.last_commit),
        note: None,
    };
    let theirs = Side {
        note: Some(url.to_owned()),
        ..Side::of(
            "teamwire evidence (upstream)",
            "teamwire's",
            &upstream.evidence,
        )
    };
    say(&compare::compare(&mine, &theirs));
    if args.dry_run {
        say("dry run: nothing was written\n");
        return ExitCode::SUCCESS;
    }
    let input = if ask.terminal && !args.replace {
        (ask.answer)(REPLACE_QUESTION)
    } else {
        String::new()
    };
    if let Decision::Keep(line) =
        compare::confirm(ask.terminal, &input, args.replace, REPLACE_COMMAND)
    {
        say(&format!("{line}\n"));
        return ExitCode::SUCCESS;
    }
    let message = format!("evidence: pull upstream as of {as_of}");
    let mut announce = |zip: &Path| say_line(&format!("backup: {}", zip.display()));
    match replace(
        platform,
        clock,
        home,
        &upstream.bytes,
        None,
        &message,
        &mut announce,
    ) {
        Ok(done) => {
            let mut lines = vec![format!(
                "replaced {} with teamwire evidence as of {as_of}",
                path.display()
            )];
            if done.committed {
                lines.push(format!("committed: {message}"));
            }
            say(&(lines.join("\n") + "\n"));
            ExitCode::SUCCESS
        }
        Err(e) => fail(COMMAND, &e.to_string(), REFUSED),
    }
}

#[cfg(test)]
mod tests;
