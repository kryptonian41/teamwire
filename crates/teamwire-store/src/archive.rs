//! What a team's archive holds and the check of an archive by its own
//! content: `SHA256SUMS` lists every file with its SHA-256, the files match
//! it, nothing else is there, and the archived `team.db` passes
//! `integrity_check`. Close writes archives and adds its comparison with the
//! live team folder; `reopen --restore` checks an archive before it copies
//! one back (ADR 0065). Both read the archive through this module.
//!
//! Never: write into an archive (ADR 0015); follow a symbolic link.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::Store;
use crate::tx::sha256;

/// `team.db` and the files `SQLite` keeps beside it. The backup API writes a
/// whole, current copy of the database, so the live files are never copied.
pub const ARCHIVE_DB_FILES: [&str; 4] =
    ["team.db", "team.db-wal", "team.db-shm", "team.db-journal"];
/// The list of every archived file and its SHA-256, in the format
/// `shasum -a 256 -c` reads.
pub const ARCHIVE_SUMS: &str = "SHA256SUMS";
/// The next `SHA256SUMS`, written before close replaces `team.db` with its
/// second backup and renamed into place after, so a file that checks out
/// exists at every instant.
pub const ARCHIVE_SUMS_NEXT: &str = "SHA256SUMS.next";
/// Close's second backup of `team.db`, while it is being made.
pub const ARCHIVE_DB_NEW: &str = "team.db.new";

/// The files at an archive's root that close adds and that are not the
/// team's own: a copy of the team folder leaves them out.
pub const ARCHIVE_OWN_FILES: [&str; 3] = [ARCHIVE_SUMS, ARCHIVE_SUMS_NEXT, ARCHIVE_DB_NEW];

/// One line per archived file: its path under the archive (with `/`) and
/// its SHA-256 as lowercase hex.
pub type ArchiveSums = BTreeMap<String, String>;

/// The SHA-256 of `bytes` as 64 lowercase hex digits, the form
/// `SHA256SUMS` holds.
pub fn sha256_hex(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            // Writing to a `String` cannot fail.
            write!(text, "{byte:02x}").ok();
            text
        })
}

/// Paths under a folder, relative to it, each list sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchiveTree {
    pub dirs: Vec<PathBuf>,
    pub files: Vec<PathBuf>,
    /// Symbolic links and anything that is neither a file nor a folder.
    pub links: Vec<PathBuf>,
}

/// Every folder and every regular file under `root`, other than the
/// database files at its top (`ARCHIVE_DB_FILES`). A symbolic link is left
/// out and named in `links`, because a copy of its target could reach
/// outside the team's own files.
pub fn archive_tree(root: &Path) -> Result<ArchiveTree, String> {
    let mut tree = ArchiveTree::default();
    let mut pending = vec![PathBuf::new()];
    while let Some(rel) = pending.pop() {
        let here = root.join(&rel);
        let entries =
            std::fs::read_dir(&here).map_err(|e| format!("cannot read {}: {e}", here.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read {}: {e}", here.display()))?;
            let child = rel.join(entry.file_name());
            if rel.as_os_str().is_empty()
                && ARCHIVE_DB_FILES.iter().any(|d| entry.file_name() == *d)
            {
                continue;
            }
            let kind = entry
                .file_type()
                .map_err(|e| format!("cannot stat {}: {e}", child.display()))?;
            if kind.is_symlink() {
                tree.links.push(child);
            } else if kind.is_dir() {
                tree.dirs.push(child.clone());
                pending.push(child);
            } else if kind.is_file() {
                tree.files.push(child);
            } else {
                tree.links.push(child);
            }
        }
    }
    tree.dirs.sort();
    tree.files.sort();
    Ok(tree)
}

/// A relative path with `/` between its parts, as `SHA256SUMS` names it.
pub fn slash_path(rel: &Path) -> String {
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The `SHA256SUMS`-format file `name` in `dest`, read.
pub fn read_archive_sums(dest: &Path, name: &str) -> Result<ArchiveSums, String> {
    let text = std::fs::read_to_string(dest.join(name))
        .map_err(|e| format!("cannot read {name} in {}: {e}", dest.display()))?;
    let mut sums = ArchiveSums::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let (hash, path) = line
            .split_once("  ")
            .filter(|(hash, _)| hash.len() == 64)
            .ok_or_else(|| format!("{name} has a line that is not `<sha256>  <path>`: {line}"))?;
        sums.insert(path.to_owned(), hash.to_owned());
    }
    Ok(sums)
}

/// Checks the archive's files by their own content and returns the hash
/// each listed file had: its line in the list, or for `team.db` the line of
/// `SHA256SUMS.next` it matched. A restore compares the bytes it copies
/// with these. The list must name `team.db`. Every file `SHA256SUMS` names
/// must hash to what it says, and the archive must hold nothing else
/// besides close's own files. While close's second backup replaces
/// `team.db`, the archive may hold a `SHA256SUMS.next`; `team.db` then may
/// match either list.
pub fn check_archive_files(dest: &Path) -> Result<ArchiveSums, String> {
    let sums = read_archive_sums(dest, ARCHIVE_SUMS)?;
    // The hash loop checks only the files the list names, and `integrity_check`
    // passes any whole database, so a list without `team.db` would let
    // another team's database through.
    if !sums.contains_key("team.db") {
        return Err(format!(
            "{ARCHIVE_SUMS} lists no team.db: the archive is not trusted"
        ));
    }
    let next = if dest.join(ARCHIVE_SUMS_NEXT).is_file() {
        Some(read_archive_sums(dest, ARCHIVE_SUMS_NEXT)?)
    } else {
        None
    };
    let mut seen = ArchiveSums::new();
    for (path, want) in &sums {
        let file = dest.join(path);
        let bytes = std::fs::read(&file)
            .map_err(|e| format!("archived file {path} cannot be read: {e}"))?;
        let got = sha256_hex(&bytes);
        let also = next
            .as_ref()
            .filter(|_| path == "team.db")
            .and_then(|n| n.get(path));
        if &got != want && also != Some(&got) {
            return Err(format!(
                "archived file {path} does not match {ARCHIVE_SUMS}: the archive is not trusted"
            ));
        }
        seen.insert(path.clone(), got);
    }
    let archived = archive_tree(dest)?;
    let extra: Vec<String> = archived
        .files
        .iter()
        .map(|p| slash_path(p))
        .filter(|p| p != "team.db" && !ARCHIVE_OWN_FILES.contains(&p.as_str()))
        .filter(|p| !sums.contains_key(p))
        .collect();
    if !extra.is_empty() {
        return Err(format!(
            "the archive holds files {ARCHIVE_SUMS} does not list: {}",
            extra.join(", ")
        ));
    }
    Ok(seen)
}

/// Opens the archived `team.db` read-only and runs `integrity_check` on it.
/// Returns the open store, so a caller can read the team row.
pub fn check_archive_db(dest: &Path) -> Result<Store, String> {
    let db = Store::open_read_only_at(&dest.join("team.db"))
        .map_err(|e| format!("the archived database cannot be opened: {e}"))?;
    let integrity = db
        .integrity_check()
        .map_err(|e| format!("the archived database cannot be checked: {e}"))?;
    if integrity != "ok" {
        return Err(format!("the archived database is damaged: {integrity}"));
    }
    Ok(db)
}

/// `check_archive_files`, then `check_archive_db`: the whole check that
/// needs only the archive. The error names the file that failed.
pub fn check_archive(dest: &Path) -> Result<Store, String> {
    check_archive_files(dest)?;
    check_archive_db(dest)
}
