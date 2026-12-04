//! The evidence step of `teamwire install`: it makes the user's evidence
//! folder, or compares the user's copy with teamwire's and replaces it only
//! on a yes (ADR 0067, ADR 0068). It runs after the lead setup, on every
//! install, through the functions of `cmd/evidence/`.
//!
//! Never: replace an existing copy without a zip backup and a yes,
//! `--evidence replace` or `--evidence builtin-replace`, write the
//! compiled-in copy over an existing copy after a failed fetch, or ask the
//! git question when the folder already exists.

use std::path::Path;
use std::time::Duration;

use teamwire_core::{Clock, Command, Platform};

use crate::cmd::evidence::compare::{self, Decision, GIT_QUESTION, REPLACE_QUESTION, Side};
use crate::cmd::evidence::folder::{init_folder, replace};
use crate::cmd::evidence::git::git_state;
use crate::cmd::evidence::snapshot::modified;
use crate::cmd::evidence::store::{self, EvidenceSource};
use crate::cmd::shared::say_line;

/// What the evidence step was asked to do, from `--evidence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Pull,
    Replace,
    Builtin,
    BuiltinReplace,
    Skip,
}

impl Mode {
    /// The mode for a value clap has already checked.
    pub(super) fn parse(value: &str) -> Self {
        match value {
            "replace" => Self::Replace,
            "builtin" => Self::Builtin,
            "builtin-replace" => Self::BuiltinReplace,
            "skip" => Self::Skip,
            _ => Self::Pull,
        }
    }

    fn fetches(self) -> bool {
        matches!(self, Self::Pull | Self::Replace)
    }

    /// Whether the mode replaces an existing copy without asking.
    fn replaces(self) -> bool {
        matches!(self, Self::Replace | Self::BuiltinReplace)
    }

    /// The command that replaces without asking, named when no terminal
    /// can be asked. It keeps the source the comparison showed, so a
    /// built-in comparison never names a command that fetches.
    fn replace_command(self) -> &'static str {
        if self.fetches() {
            "teamwire install --evidence replace"
        } else {
            "teamwire install --evidence builtin-replace"
        }
    }
}

/// What the step reads from outside the folder: the upstream URL, the
/// answer to the git question from `--evidence-git`, and the terminal.
pub(super) struct Inputs<'a> {
    pub(super) mode: Mode,
    pub(super) url: &'a str,
    pub(super) git_flag: Option<bool>,
    pub(super) terminal: bool,
    pub(super) answer: &'a mut dyn FnMut(&str) -> String,
}

/// Prints the evidence plan of a dry run. Nothing is fetched or written.
pub(super) fn plan(home: &Path, inputs: &Inputs<'_>) -> Vec<String> {
    let file = store::user_file(home);
    let builtin_as_of = store::builtin()
        .map(|b| b.evidence.as_of)
        .unwrap_or_default();
    match (inputs.mode, store::locate(home)) {
        (Mode::Skip, _) => Vec::new(),
        (mode, EvidenceSource::Builtin) => {
            let what = if mode.fetches() {
                format!(
                    "fetch the evidence from {} and write it to {}, or the built-in \
                     evidence as of {builtin_as_of} if the fetch fails",
                    inputs.url,
                    file.display()
                )
            } else {
                format!(
                    "write the built-in evidence as of {builtin_as_of} to {}",
                    file.display()
                )
            };
            let folder = store::folder(home);
            let git = match inputs.git_flag {
                Some(true) => format!("make {} a git repository", folder.display()),
                Some(false) => format!("keep {} without git", folder.display()),
                None if inputs.terminal => {
                    format!(
                        "ask whether to keep {} as a git repository",
                        folder.display()
                    )
                }
                None => format!("make {} a git repository", folder.display()),
            };
            vec![format!("would {what}"), format!("would {git}")]
        }
        (Mode::Pull, EvidenceSource::User(path)) => vec![format!(
            "would fetch the evidence from {} and compare it with your copy at {}; \
             yours is replaced only after a yes and a zip backup",
            inputs.url,
            path.display()
        )],
        (Mode::Replace, EvidenceSource::User(path)) => vec![format!(
            "would fetch the evidence from {} and replace your copy at {} after a zip backup",
            inputs.url,
            path.display()
        )],
        (Mode::Builtin, EvidenceSource::User(path)) => vec![format!(
            "would compare the built-in evidence as of {builtin_as_of} with your copy at {}; \
             yours is replaced only after a yes and a zip backup",
            path.display()
        )],
        (Mode::BuiltinReplace, EvidenceSource::User(path)) => vec![format!(
            "would replace your copy at {} with the built-in evidence as of {builtin_as_of} \
             after a zip backup",
            path.display()
        )],
    }
}

/// Runs the step and prints what it did. The error is the line to print,
/// after what was done was already printed.
pub(super) fn run(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    inputs: &mut Inputs<'_>,
) -> Result<(), String> {
    if inputs.mode == Mode::Skip {
        return Ok(());
    }
    match store::locate(home) {
        EvidenceSource::Builtin => first_copy(platform, home, inputs),
        EvidenceSource::User(path) => existing_copy(platform, clock, home, &path, inputs),
    }
}

/// The copy to write and where it came from: the upstream copy when the
/// mode fetches and the fetch works, else the compiled-in one.
struct Chosen {
    bytes: Vec<u8>,
    as_of: String,
    entries: usize,
    from: String,
}

fn builtin_copy() -> Result<Chosen, String> {
    let builtin = store::builtin().map_err(|e| e.to_string())?;
    Ok(Chosen {
        bytes: store::builtin_bytes().to_vec(),
        as_of: builtin.evidence.as_of.clone(),
        entries: builtin.evidence.entries.len(),
        from: "built into teamwire".to_owned(),
    })
}

/// Why a fetch failed, without the URL `fetch_upstream` puts in front.
fn reason(error: &str, url: &str) -> String {
    error
        .strip_prefix(&format!("cannot fetch the evidence from {url}: "))
        .unwrap_or(error)
        .to_owned()
}

/// No copy yet: make the folder with the upstream copy, or with the
/// compiled-in one when the fetch fails.
fn first_copy(platform: &dyn Platform, home: &Path, inputs: &mut Inputs<'_>) -> Result<(), String> {
    // A failed fetch is told only once the built-in copy is written.
    let mut fell_back = None;
    let chosen = if inputs.mode.fetches() {
        match store::fetch_upstream(platform, inputs.url) {
            Ok(up) => Chosen {
                as_of: up.evidence.as_of.clone(),
                entries: up.evidence.entries.len(),
                bytes: up.bytes,
                from: format!("from {}", inputs.url),
            },
            Err(e) => {
                fell_back = Some(reason(&e.to_string(), inputs.url));
                builtin_copy()?
            }
        }
    } else {
        builtin_copy()?
    };
    let git_wanted = match inputs.git_flag {
        Some(choice) => choice,
        None if inputs.terminal => compare::yes_by_default(&(inputs.answer)(GIT_QUESTION)),
        None => true,
    };
    let folder = store::folder(home);
    if git_wanted && !git_runs(platform) {
        return Err(format!(
            "git does not run, so {} was not made; install git, or run \
             teamwire install --evidence-git no",
            folder.display()
        ));
    }
    let done = init_folder(platform, home, git_wanted, &chosen.bytes).map_err(|e| e.to_string())?;
    if let Some(why) = fell_back {
        say_line(&format!(
            "could not fetch {}: {why}; wrote the built-in evidence as of {}; \
             run teamwire evidence pull later",
            inputs.url, chosen.as_of
        ));
    }
    say_line(&format!(
        "did write the evidence {}: as of {}, {} entries, {}",
        store::user_file(home).display(),
        chosen.as_of,
        chosen.entries,
        chosen.from
    ));
    if done.git_init {
        say_line(&format!(
            "did make {} a git repository; its first commit holds the copy",
            folder.display()
        ));
    }
    Ok(())
}

/// Whether `git --version` runs, so a folder is never half made when git
/// is missing.
fn git_runs(platform: &dyn Platform) -> bool {
    platform
        .run(
            &Command::new("git").arg("--version"),
            Duration::from_secs(10),
        )
        .is_ok_and(|o| o.success())
}

/// A copy exists: compare it with teamwire's, then replace it on a yes,
/// `--evidence replace` or `--evidence builtin-replace`. A failed fetch keeps the copy.
fn existing_copy(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    path: &Path,
    inputs: &mut Inputs<'_>,
) -> Result<(), String> {
    let (bytes, evidence, label, note) = if inputs.mode.fetches() {
        match store::fetch_upstream(platform, inputs.url) {
            Ok(up) => (
                up.bytes,
                up.evidence,
                "teamwire evidence (upstream)",
                inputs.url.to_owned(),
            ),
            Err(e) => {
                let why = format!(
                    "could not fetch {}: {}; kept your copy at {}",
                    inputs.url,
                    reason(&e.to_string(), inputs.url),
                    path.display()
                );
                // `replace` asked for teamwire's copy, so not getting it is
                // a failure; `pull` keeps the user's copy and goes on.
                if inputs.mode == Mode::Replace {
                    return Err(why);
                }
                say_line(&format!("{why}; run teamwire evidence pull later"));
                return Ok(());
            }
        }
    } else {
        let builtin = store::builtin().map_err(|e| e.to_string())?;
        (
            store::builtin_bytes().to_vec(),
            builtin.evidence,
            "teamwire evidence (built in)",
            "the copy built into this teamwire".to_owned(),
        )
    };
    let ours = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let as_of = evidence.as_of.clone();
    if ours == bytes {
        say_line(&format!(
            "your evidence at {} is already teamwire's, as of {as_of}; nothing to do",
            path.display()
        ));
        return Ok(());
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
        modified: modified(path),
        last_commit: git.as_ref().and_then(|g| g.last_commit),
        note: None,
    };
    let theirs = Side {
        note: Some(note),
        ..Side::of(label, "teamwire's", &evidence)
    };
    say_line(compare::compare(&mine, &theirs).trim_end());
    let replace_flag = inputs.mode.replaces();
    let input = if inputs.terminal && !replace_flag {
        (inputs.answer)(REPLACE_QUESTION)
    } else {
        String::new()
    };
    if let Decision::Keep(line) = compare::confirm(
        inputs.terminal,
        &input,
        replace_flag,
        inputs.mode.replace_command(),
    ) {
        say_line(&line);
        return Ok(());
    }
    let message = format!("evidence: install, as of {as_of}");
    // Install words its lines as "did ...", so the backup line is reworded.
    let mut report = |line: &str| match line.strip_prefix("backup: ") {
        Some(zip) => say_line(&format!("did back up your evidence to {zip}")),
        None => say_line(line),
    };
    let done = replace(platform, clock, home, &bytes, None, &message, &mut report)
        .map_err(|e| e.to_string())?;
    say_line(&format!(
        "did replace {} with teamwire evidence as of {as_of}",
        path.display()
    ));
    if done.committed {
        say_line(&format!("did commit: {message}"));
    }
    Ok(())
}
