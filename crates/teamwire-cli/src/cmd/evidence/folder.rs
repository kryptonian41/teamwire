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
use super::notes::{Staged, stage_notes};
use super::snapshot::utc_stamp;
use super::store::{EvidenceError, folder, present, user_file};

/// The rules every agent that edits the folder follows.
const AGENTS: &str = include_str!("agents_template.md");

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
    /// Symlinks under `notes_from` that were skipped, relative to `notes/`.
    pub(crate) skipped: Vec<PathBuf>,
    /// True when the folder is a git repository and a commit was made.
    pub(crate) committed: bool,
}

/// Replaces the user's copy under `home`. In order:
///
/// 1. the zip backup, then `report` with `backup: <zip>`;
/// 2. every file of `notes_from` read in full, with `report` given
///    `skipped symlink notes/<path>` for each symlink, which is never
///    followed. A note that cannot be read stops the replace here, with
///    nothing written and the backup kept;
/// 3. `evidence.json` written from `evidence_bytes`, then each new or
///    changed note into `notes/`;
/// 4. in a git folder, one commit of those files with `commit_message`.
///
/// If the backup fails nothing changes. A failed write or commit after
/// step 3 began is an error that says what was written.
pub(crate) fn replace(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    evidence_bytes: &[u8],
    notes_from: Option<&Path>,
    commit_message: &str,
    report: &mut dyn FnMut(&str),
) -> Result<Replaced, EvidenceError> {
    let backup = backup(platform, clock, home)?;
    report(&format!("backup: {}", backup.display()));
    let dir = folder(home);
    let notes_dir = dir.join("notes");
    let staged = match notes_from {
        Some(from) => stage_notes(from, &notes_dir).map_err(|e| {
            error(format!(
                "{e}; nothing was written, and the backup at {} stays",
                backup.display()
            ))
        })?,
        None => Staged::default(),
    };
    for link in &staged.skipped {
        report(&format!("skipped symlink notes/{}", link.display()));
    }
    let file = user_file(home);
    platform.write_atomic(&file, evidence_bytes).map_err(|e| {
        error(format!(
            "cannot write {}: {e}; nothing was written",
            file.display()
        ))
    })?;
    let mut notes = Vec::new();
    for (name, bytes) in &staged.writes {
        let target = notes_dir.join(name);
        let written = target
            .parent()
            .map_or(Ok(()), |parent| platform.create_dir_all(parent))
            .and_then(|()| platform.write_atomic(&target, bytes));
        if let Err(e) = written {
            return Err(error(format!(
                "wrote {} but cannot write {}: {e}; the backup at {} holds the folder as it was",
                file.display(),
                target.display(),
                backup.display()
            )));
        }
        notes.push(name.clone());
    }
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
        skipped: staged.skipped,
        committed,
    })
}

/// What `init_folder` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Initialised {
    /// The files it wrote, relative to the folder.
    pub(crate) created: Vec<PathBuf>,
    /// True when it made the repository: no `.git` was there before.
    pub(crate) git_init: bool,
    /// True when it made a commit.
    pub(crate) committed: bool,
}

/// Makes the evidence folder under `home`, or adds what an existing one
/// lacks: `evidence.json` from `evidence_bytes`, `notes/.gitkeep`,
/// `AGENTS.md` with the evidence rules, `CLAUDE.md` pointing at it, and
/// with `git` a `.gitignore` for `.worktrees/`. Anything already at a
/// piece's path, a dangling symlink included, is never touched. With `git`,
/// a folder that is not yet the top of its own repository gets `git init`,
/// and the pieces are committed.
///
/// It finishes or leaves nothing it made behind: when a write, `git init`
/// or the first commit fails, it removes the files, folders and `.git` it
/// made, then returns the error, so a rerun starts clean.
pub(crate) fn init_folder(
    platform: &dyn Platform,
    home: &Path,
    git_wanted: bool,
    evidence_bytes: &[u8],
) -> Result<Initialised, EvidenceError> {
    let dir = folder(home);
    let mut made = Made {
        folder_existed: present(&dir),
        notes_existed: present(&dir.join("notes")),
        created: Vec::new(),
        git_init: false,
    };
    match fill(platform, &dir, git_wanted, evidence_bytes, &mut made) {
        Ok(committed) => Ok(Initialised {
            created: made.created,
            git_init: made.git_init,
            committed,
        }),
        Err(e) => Err(undo(platform, &dir, &made, &e)),
    }
}

/// What `init_folder` has made so far, so a failure can take it back.
struct Made {
    folder_existed: bool,
    notes_existed: bool,
    /// Files written, relative to the folder. Each is recorded only when
    /// nothing was at its path before.
    created: Vec<PathBuf>,
    /// True when this call made `.git`: none was there before `git init`.
    git_init: bool,
}

/// The steps of `init_folder`; true when a commit was made.
fn fill(
    platform: &dyn Platform,
    dir: &Path,
    git_wanted: bool,
    evidence_bytes: &[u8],
    made: &mut Made,
) -> Result<bool, EvidenceError> {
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
    for (name, bytes) in &pieces {
        let path = dir.join(name);
        if present(&path) {
            continue;
        }
        platform
            .write_atomic(&path, bytes)
            .map_err(|e| error(format!("cannot write {}: {e}", path.display())))?;
        made.created.push(PathBuf::from(name));
    }
    if !git_wanted {
        return Ok(false);
    }
    if git_state(platform, dir).is_none() {
        // `git_state` also says no when git cannot run, so a `.git` may
        // already be here. Only a `.git` this call makes is its own to
        // remove: one that was there before is the user's history.
        made.git_init = !present(&dir.join(".git"));
        let init = git(dir, &["-c", "init.defaultBranch=main", "init", "-q"]);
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
    let names: Vec<&str> = if made.git_init {
        pieces.iter().map(|(name, _)| *name).collect()
    } else {
        made.created.iter().filter_map(|p| p.to_str()).collect()
    };
    commit(platform, dir, &names, "evidence: start the evidence folder")
        .map_err(|e| error(format!("the first commit in {} failed: {e}", dir.display())))
}

/// Takes back what `made` records and returns `cause` with what was done
/// about it. A folder `init_folder` made goes whole. In a folder that was
/// there, a `.git` it made goes, its files are unstaged in a repository
/// that was there, and its files and a `notes/` it made go.
fn undo(platform: &dyn Platform, dir: &Path, made: &Made, cause: &EvidenceError) -> EvidenceError {
    let mut left = Vec::new();
    if !made.folder_existed {
        if let Err(e) = platform.remove_dir_all(dir) {
            left.push(format!("{}: {e}", dir.display()));
        }
    } else {
        if made.git_init {
            let git_dir = dir.join(".git");
            if present(&git_dir)
                && let Err(e) = platform.remove_dir_all(&git_dir)
            {
                left.push(format!("{}: {e}", git_dir.display()));
            }
        } else if !made.created.is_empty() {
            // Best effort: a staged file the next step deletes would show
            // as a staged deletion of nothing.
            let names: Vec<&str> = made.created.iter().filter_map(|p| p.to_str()).collect();
            let _unstaged =
                platform.run(&git(dir, &["reset", "-q", "--"]).args(names), GIT_TIMEOUT);
        }
        for name in &made.created {
            let path = dir.join(name);
            if let Err(e) = std::fs::remove_file(&path) {
                left.push(format!("{}: {e}", path.display()));
            }
        }
        if !made.notes_existed {
            let notes = dir.join("notes");
            if let Err(e) = platform.remove_dir_all(&notes) {
                left.push(format!("{}: {e}", notes.display()));
            }
        }
    }
    if left.is_empty() {
        error(format!(
            "{cause}; removed what this step made, so a rerun starts clean"
        ))
    } else {
        error(format!("{cause}; could not remove {}", left.join(", ")))
    }
}

#[cfg(test)]
mod tests;
