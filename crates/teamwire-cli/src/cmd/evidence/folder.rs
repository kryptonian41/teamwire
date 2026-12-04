//! Changes to the user's evidence folder: the zip backup, the replace that
//! follows it, and making the folder (ADR 0067). Files are written with
//! `Platform::write_atomic`; `zip` and `git` run through `Platform::run`.
//!
//! Never: write `evidence.json` before its backup exists, or overwrite an
//! existing `evidence.json` when making the folder.

use std::path::{Path, PathBuf};
use std::time::Duration;

use teamwire_core::{Clock, Command, Platform};

use super::git::{GIT_TIMEOUT, commit, git, git_state};
use super::snapshot::utc_stamp;
use super::store::{EvidenceError, folder, user_file};

/// The rules every agent that edits the folder follows.
const AGENTS: &str = include_str!("agents.md");

/// What Claude Code reads: a pointer to `AGENTS.md`.
const CLAUDE: &str = "@AGENTS.md\n";

/// What a git folder leaves out: the worktrees a refresh team works in.
const GITIGNORE: &str = ".worktrees/\n";

/// How long `zip` may take over the whole folder.
const ZIP_TIMEOUT: Duration = Duration::from_secs(120);

/// The folder of backups, `<home>/evidence-backups`.
pub(crate) fn backups(home: &Path) -> PathBuf {
    home.join("evidence-backups")
}

fn error(what: impl Into<String>) -> EvidenceError {
    EvidenceError(what.into())
}

/// Zips the whole evidence folder under `home`, `.git` included, to
/// `<home>/evidence-backups/evidence-<YYYYMMDDTHHMMSSZ>.zip` with the
/// system `zip` program, and returns the zip's path. The time is the
/// clock's, in UTC. A missing or failing `zip` is an error, and the caller
/// must then change nothing.
pub(crate) fn backup(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
) -> Result<PathBuf, EvidenceError> {
    let source = folder(home);
    if !source.is_dir() {
        return Err(error(format!(
            "there is no folder {} to back up",
            source.display()
        )));
    }
    let dir = backups(home);
    platform
        .create_dir_all(&dir)
        .map_err(|e| error(format!("cannot make {}: {e}", dir.display())))?;
    let stamp = utc_stamp(clock.now());
    // Two backups in one second get a number, so neither is overwritten.
    let zip = std::iter::once(format!("evidence-{stamp}.zip"))
        .chain((2..100).map(|n| format!("evidence-{stamp}-{n}.zip")))
        .map(|name| dir.join(name))
        .find(|path| !path.exists())
        .ok_or_else(|| {
            error(format!(
                "too many backups named evidence-{stamp} in {}",
                dir.display()
            ))
        })?;
    // -y stores a symlink as a link, so a link in the folder cannot pull
    // a file from outside it into the backup.
    let cmd = Command::new("zip")
        .args(["-q", "-r", "-y", &zip.display().to_string(), "."])
        .cwd(&source);
    let refused = |why: String| {
        error(format!(
            "the backup with zip failed, so nothing was replaced: {why}"
        ))
    };
    let out = platform
        .run(&cmd, ZIP_TIMEOUT)
        .map_err(|e| refused(format!("zip did not run: {e}")))?;
    if !out.success() {
        return Err(refused(out.failure_text()));
    }
    if !zip.is_file() {
        return Err(refused(format!("zip left no file at {}", zip.display())));
    }
    Ok(zip)
}

/// What `replace` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Replaced {
    pub(crate) backup: PathBuf,
    /// Note files written because they were new or changed, relative to
    /// `notes/`.
    pub(crate) notes: Vec<PathBuf>,
    /// True when the folder is a git repository and a commit was made.
    pub(crate) committed: bool,
}

/// Replaces the user's copy under `home`: the zip backup first, then
/// `announce` with the zip's path, then `evidence.json` written from
/// `evidence_bytes`, then each new or changed file of `notes_from` copied
/// into `notes/`, then, in a git folder, one commit of those files with
/// `commit_message`. If the backup fails nothing changes. A failed commit
/// is an error that says the files were written.
pub(crate) fn replace(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    evidence_bytes: &[u8],
    notes_from: Option<&Path>,
    commit_message: &str,
    announce: &mut dyn FnMut(&Path),
) -> Result<Replaced, EvidenceError> {
    let backup = backup(platform, clock, home)?;
    announce(&backup);
    let file = user_file(home);
    platform
        .write_atomic(&file, evidence_bytes)
        .map_err(|e| error(format!("cannot write {}: {e}", file.display())))?;
    let dir = folder(home);
    let notes = match notes_from {
        Some(from) => copy_notes(platform, from, &dir.join("notes"))?,
        None => Vec::new(),
    };
    let committed = match git_state(platform, &dir) {
        None => false,
        Some(_) => {
            commit(platform, &dir, &["evidence.json", "notes"], commit_message).map_err(|e| {
                error(format!(
                    "wrote {}, but the commit failed: {e}; backup at {}",
                    file.display(),
                    backup.display()
                ))
            })?
        }
    };
    Ok(Replaced {
        backup,
        notes,
        committed,
    })
}

/// Copies each file under `from` whose copy under `to` is missing or
/// differs, keeping its relative path. Nothing under `to` is deleted, and
/// a `.git` folder in `from` is skipped.
fn copy_notes(
    platform: &dyn Platform,
    from: &Path,
    to: &Path,
) -> Result<Vec<PathBuf>, EvidenceError> {
    let mut written = Vec::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let dir = from.join(&rel);
        let entries = std::fs::read_dir(&dir)
            .map_err(|e| error(format!("cannot read {}: {e}", dir.display())))?;
        for entry in entries {
            let entry = entry.map_err(|e| error(format!("cannot read {}: {e}", dir.display())))?;
            let name = rel.join(entry.file_name());
            let path = entry.path();
            if entry.file_name() == ".git" {
                continue;
            }
            if path.is_dir() {
                todo.push(name);
                continue;
            }
            let bytes = std::fs::read(&path)
                .map_err(|e| error(format!("cannot read {}: {e}", path.display())))?;
            let target = to.join(&name);
            if std::fs::read(&target).is_ok_and(|old| old == bytes) {
                continue;
            }
            if let Some(parent) = target.parent() {
                platform
                    .create_dir_all(parent)
                    .map_err(|e| error(format!("cannot make {}: {e}", parent.display())))?;
            }
            platform
                .write_atomic(&target, &bytes)
                .map_err(|e| error(format!("cannot write {}: {e}", target.display())))?;
            written.push(name);
        }
    }
    written.sort();
    Ok(written)
}

/// What `init_folder` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Initialised {
    /// The files it wrote, relative to the folder.
    pub(crate) created: Vec<PathBuf>,
    /// True when it ran `git init`.
    pub(crate) git_init: bool,
    /// True when it made a commit.
    pub(crate) committed: bool,
}

/// Makes the evidence folder under `home`, or adds what an existing one
/// lacks: `evidence.json` from `evidence_bytes`, `notes/.gitkeep`,
/// `AGENTS.md` with the evidence rules, `CLAUDE.md` pointing at it, and
/// with `git` a `.gitignore` for `.worktrees/`. An existing file is never
/// touched, `evidence.json` included. With `git`, a folder that is not yet
/// the top of its own repository gets `git init`, and the pieces are
/// committed.
pub(crate) fn init_folder(
    platform: &dyn Platform,
    home: &Path,
    git_wanted: bool,
    evidence_bytes: &[u8],
) -> Result<Initialised, EvidenceError> {
    let dir = folder(home);
    platform
        .create_dir_all(&dir.join("notes"))
        .map_err(|e| error(format!("cannot make {}: {e}", dir.display())))?;
    let mut pieces: Vec<(&str, &[u8])> = vec![
        ("evidence.json", evidence_bytes),
        ("notes/.gitkeep", b""),
        ("AGENTS.md", AGENTS.as_bytes()),
        ("CLAUDE.md", CLAUDE.as_bytes()),
    ];
    if git_wanted {
        pieces.push((".gitignore", GITIGNORE.as_bytes()));
    }
    let mut created = Vec::new();
    for (name, bytes) in &pieces {
        let path = dir.join(name);
        if path.exists() {
            continue;
        }
        platform
            .write_atomic(&path, bytes)
            .map_err(|e| error(format!("cannot write {}: {e}", path.display())))?;
        created.push(PathBuf::from(name));
    }
    if !git_wanted {
        return Ok(Initialised {
            created,
            git_init: false,
            committed: false,
        });
    }
    let git_init = git_state(platform, &dir).is_none();
    if git_init {
        let init = git(&dir, &["-c", "init.defaultBranch=main", "init", "-q"]);
        let out = platform
            .run(&init, GIT_TIMEOUT)
            .map_err(|e| error(format!("git did not run in {}: {e}", dir.display())))?;
        if !out.success() {
            return Err(error(format!(
                "git init failed in {}: {}",
                dir.display(),
                out.failure_text()
            )));
        }
    }
    // A new repository takes every piece; an old one only the new pieces.
    let names: Vec<&str> = if git_init {
        pieces.iter().map(|(name, _)| *name).collect()
    } else {
        created.iter().filter_map(|p| p.to_str()).collect()
    };
    let committed = commit(
        platform,
        &dir,
        &names,
        "evidence: start the evidence folder",
    )
    .map_err(|e| {
        error(format!(
            "made {}, but the first commit failed: {e}",
            dir.display()
        ))
    })?;
    Ok(Initialised {
        created,
        git_init,
        committed,
    })
}

#[cfg(test)]
mod tests;
