//! `teamwire evidence apply --from DIR`: bring a refreshed copy back into
//! the user's folder, such as the work repository a refresh of a folder
//! without git used (ADR 0068). It checks the copy, shows it beside the
//! user's, and replaces only on a yes or `--replace`, after the zip backup
//! that `folder::replace` makes. New and changed notes come with it.
//!
//! Never: apply a copy that breaks a rule, or replace without a terminal
//! unless `--replace` says so.

use std::path::Path;
use std::process::ExitCode;

use teamwire_core::{Clock, Platform};

use super::COMMAND;
use super::compare::{self, Decision, Side};
use super::folder::replace;
use super::git::git_state;
use super::snapshot::modified;
use super::store::{self, EvidenceSource};
use crate::EvidenceApplyArgs;
use crate::cmd::shared::{REFUSED, fail, say, say_line};

/// The question asked before the user's copy is replaced.
const QUESTION: &str = "Replace yours with the refreshed copy? [y/N]";

/// Whether a terminal can be asked, and the user's answer to a question.
pub(super) struct Ask<'a> {
    pub(super) terminal: bool,
    pub(super) answer: &'a mut dyn FnMut(&str) -> String,
}

pub(super) fn run(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    args: &EvidenceApplyArgs,
    ask: &mut Ask<'_>,
) -> ExitCode {
    let from = &args.from;
    let theirs_file = from.join("evidence.json");
    let bytes = match std::fs::read(&theirs_file) {
        Ok(bytes) => bytes,
        Err(e) => {
            return fail(
                COMMAND,
                &format!("cannot read {}: {e}", theirs_file.display()),
                REFUSED,
            );
        }
    };
    let theirs = match store::parse_checked(&bytes, &theirs_file.display().to_string()) {
        Ok(evidence) => evidence,
        Err(e) => return fail(COMMAND, &format!("{e}\nnothing was applied"), REFUSED),
    };
    let EvidenceSource::User(path) = store::locate(home) else {
        return fail(
            COMMAND,
            &format!(
                "you have no evidence at {} to apply to; run teamwire evidence pull first",
                store::user_file(home).display()
            ),
            REFUSED,
        );
    };
    let ours = match std::fs::read(&path) {
        Ok(ours) => ours,
        Err(e) => {
            return fail(
                COMMAND,
                &format!("cannot read {}: {e}", path.display()),
                REFUSED,
            );
        }
    };
    if ours == bytes {
        say_line(&format!(
            "your evidence at {} is already the refreshed copy, as of {}; nothing to do",
            path.display(),
            theirs.as_of
        ));
        return ExitCode::SUCCESS;
    }
    let parsed = store::parse(&ours, &path.display().to_string());
    let git = git_state(platform, &store::folder(home));
    let mine = Side {
        label: "your evidence",
        owner: "yours",
        read: match &parsed {
            Ok(e) => Ok((e.as_of.as_str(), e.entries.len())),
            Err(e) => Err(e.to_string()),
        },
        modified: modified(&path),
        last_commit: git.as_ref().and_then(|g| g.last_commit),
        note: None,
    };
    let label = format!("refreshed copy at {}", from.display());
    let refreshed = Side {
        modified: modified(&theirs_file),
        ..Side::of(&label, "the refreshed copy", &theirs)
    };
    say(&compare::compare(&mine, &refreshed));
    if args.dry_run {
        say_line("dry run: nothing was written");
        return ExitCode::SUCCESS;
    }
    let input = if ask.terminal && !args.replace {
        (ask.answer)(QUESTION)
    } else {
        String::new()
    };
    let command = format!(
        "teamwire evidence apply --from {} --replace",
        from.display()
    );
    if let Decision::Keep(line) = compare::confirm(ask.terminal, &input, args.replace, &command) {
        say_line(&line);
        return ExitCode::SUCCESS;
    }
    let notes = from.join("notes");
    let message = format!("evidence: apply the refresh as of {}", theirs.as_of);
    let mut announce = |zip: &Path| say_line(&format!("backup: {}", zip.display()));
    match replace(
        platform,
        clock,
        home,
        &bytes,
        notes.is_dir().then_some(notes.as_path()),
        &message,
        &mut announce,
    ) {
        Ok(done) => {
            say_line(&format!(
                "replaced {} with the refreshed copy as of {}",
                path.display(),
                theirs.as_of
            ));
            for note in &done.notes {
                say_line(&format!("copied notes/{}", note.display()));
            }
            if done.committed {
                say_line(&format!("committed: {message}"));
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(COMMAND, &e.to_string(), REFUSED),
    }
}
