//! The notes a replace copies in from a refreshed folder: every file read
//! in full before anything is written, and no symlink ever followed
//! (ADR 0067).

use std::path::{Path, PathBuf};

use super::store::EvidenceError;

fn error(what: impl Into<String>) -> EvidenceError {
    EvidenceError(what.into())
}

/// The notes a replace will write, all read before anything is written.
#[derive(Debug, Default)]
pub(super) struct Staged {
    /// Each new or changed file, relative to `notes/`, with its bytes.
    pub(super) writes: Vec<(PathBuf, Vec<u8>)>,
    /// Each symlink, relative to `notes/`. `from` itself is `""`.
    pub(super) skipped: Vec<PathBuf>,
}

/// Reads every file under `from` whose copy under `to` is missing or
/// differs, keeping its relative path. A symlink, at any depth or at
/// `from` itself, is listed and never followed, so a link that a refresh
/// team left in its notes cannot pull a file from elsewhere on disk into
/// the user's folder. A `.git` folder is skipped. Anything that is not a
/// file, a folder or a link, such as a named pipe, is refused, because
/// reading it can block.
pub(super) fn stage_notes(from: &Path, to: &Path) -> Result<Staged, EvidenceError> {
    let mut staged = Staged::default();
    let shown = |rel: &Path| format!("notes/{}", rel.display());
    if std::fs::symlink_metadata(from).is_ok_and(|m| m.file_type().is_symlink()) {
        staged.skipped.push(PathBuf::new());
        return Ok(staged);
    }
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let dir = from.join(&rel);
        let cannot =
            |e: std::io::Error| error(format!("cannot read the notes folder {}: {e}", shown(&rel)));
        for entry in std::fs::read_dir(&dir).map_err(cannot)? {
            let entry = entry.map_err(cannot)?;
            let name = rel.join(entry.file_name());
            if entry.file_name() == ".git" {
                continue;
            }
            // `DirEntry::file_type` does not follow a symlink.
            let kind = entry
                .file_type()
                .map_err(|e| error(format!("cannot read the note {}: {e}", shown(&name))))?;
            if kind.is_symlink() {
                staged.skipped.push(name);
            } else if kind.is_dir() {
                todo.push(name);
            } else if kind.is_file() {
                let bytes = std::fs::read(entry.path())
                    .map_err(|e| error(format!("cannot read the note {}: {e}", shown(&name))))?;
                if !std::fs::read(to.join(&name)).is_ok_and(|old| old == bytes) {
                    staged.writes.push((name, bytes));
                }
            } else {
                return Err(error(format!("the note {} is not a file", shown(&name))));
            }
        }
    }
    staged.writes.sort();
    staged.skipped.sort();
    Ok(staged)
}
