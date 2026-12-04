//! `teamwire evidence check` and `teamwire evidence status`: the two
//! commands that only read.

use std::path::Path;
use std::process::ExitCode;

use teamwire_core::{Platform, check_evidence};

use super::git::git_state;
use super::snapshot::{modified, utc_minute};
use super::store::{self, EvidenceSource};
use crate::EvidenceCheckArgs;
use crate::cmd::shared::{REFUSED, say};

/// Checks FILE, or the copy precedence picks under `home`, and prints each
/// problem. Exit 0 when the file keeps every rule, 1 when it does not or
/// cannot be read.
pub(super) fn check(home: Option<&Path>, args: &EvidenceCheckArgs) -> ExitCode {
    let (name, bytes) = match (&args.file, home) {
        (Some(file), _) => (file.display().to_string(), std::fs::read(file)),
        (None, Some(home)) => match store::locate(home) {
            EvidenceSource::User(path) => {
                let read = std::fs::read(&path);
                (EvidenceSource::User(path).describe(), read)
            }
            EvidenceSource::Builtin => (
                EvidenceSource::Builtin.describe(),
                Ok(store::builtin_bytes().to_vec()),
            ),
        },
        (None, None) => {
            say("no state directory: set --home, TEAMWIRE_HOME or HOME, or name a FILE\n");
            return ExitCode::from(REFUSED);
        }
    };
    let bytes = match bytes {
        Ok(bytes) => bytes,
        Err(e) => {
            say(&format!("{name}: cannot read it: {e}\n"));
            return ExitCode::from(REFUSED);
        }
    };
    let evidence = match store::parse(&bytes, &name) {
        Ok(evidence) => evidence,
        Err(e) => {
            say(&format!("{e}\n"));
            return ExitCode::from(REFUSED);
        }
    };
    let problems = check_evidence(&evidence);
    if problems.is_empty() {
        say(&format!(
            "{name}: as_of {}, {} entries, no problems\n",
            evidence.as_of,
            evidence.entries.len()
        ));
        return ExitCode::SUCCESS;
    }
    let mut lines = vec![format!("{name}: {} problems", problems.len())];
    lines.extend(problems.iter().map(|p| format!("  {p}")));
    say(&(lines.join("\n") + "\n"));
    ExitCode::from(REFUSED)
}

/// Prints the copy in use, its date and size, its file's time, its git
/// state and the upstream URL. Exit 1 when the user's copy is broken, after
/// printing the rest.
pub(super) fn status(platform: &dyn Platform, home: &Path, url: &str) -> ExitCode {
    let source = store::locate(home);
    let folder = store::folder(home);
    let mut lines = vec![match &source {
        EvidenceSource::User(_) => format!("evidence: {}", source.describe()),
        EvidenceSource::Builtin => format!(
            "evidence: built in; you have no copy at {}",
            store::user_file(home).display()
        ),
    }];
    let loaded = store::load(home);
    let broken = match &loaded {
        Ok(loaded) => {
            lines.push(format!(
                "as_of {}, {} entries",
                loaded.evidence.as_of,
                loaded.evidence.entries.len()
            ));
            None
        }
        Err(e) => {
            lines.push("as_of unknown: the copy is broken, see below".to_owned());
            Some(e.to_string())
        }
    };
    lines.push(match source.path() {
        Some(path) => match modified(path) {
            Some(t) => format!("file modified {}", utc_minute(t)),
            None => "file modified: unknown".to_owned(),
        },
        None => "file modified: none, the copy is compiled into teamwire".to_owned(),
    });
    lines.push(if !folder.is_dir() {
        format!(
            "git repository: no, there is no folder {}",
            folder.display()
        )
    } else {
        match git_state(platform, &folder) {
            None => format!("git repository: no, {} is not one", folder.display()),
            Some(git) => format!(
                "git repository: yes, last commit {}, uncommitted changes: {}",
                git.last_commit
                    .map_or_else(|| "none yet".to_owned(), utc_minute),
                if git.uncommitted { "yes" } else { "none" }
            ),
        }
    });
    lines.push(format!("upstream: {url}"));
    if let Some(broken) = &broken {
        lines.push(broken.clone());
    }
    say(&(lines.join("\n") + "\n"));
    if broken.is_some() {
        ExitCode::from(REFUSED)
    } else {
        ExitCode::SUCCESS
    }
}
