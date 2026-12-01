//! The copy step of `reopen --restore` (ADR 0065): an archive becomes the
//! team's state folder again. The copy is built under
//! `$TEAMWIRE_HOME/restoring/`, outside `teams/`, so no command lists a
//! half-built copy as a team, and is renamed to `teams/<team>` once whole.
//!
//! Never: write into the archive (ADR 0015); copy close's own files at the
//! archive's root (a copied `SHA256SUMS` would fail the next close's check);
//! replace a `teams/<team>` that exists.

use std::path::{Path, PathBuf};

use teamwire_core::{Platform, TeamName};
use teamwire_store::{
    ARCHIVE_OWN_FILES, ArchiveSums, Store, archive_tree, restoring_dir, sha256_hex, slash_path,
};

use crate::restore_marker::{self, Marker};

/// The staging folders of `team`. A team name has no hyphen, so
/// `<team>-` never starts another team's folder.
fn staging_prefix(team: &TeamName) -> String {
    format!("{team}-")
}

/// Removes the staging folders an earlier restore of `team` left, and
/// returns them.
pub(crate) fn remove_leftovers(home: &Path, team: &TeamName) -> Result<Vec<PathBuf>, String> {
    let root = restoring_dir(home);
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Ok(Vec::new());
    };
    let prefix = staging_prefix(team);
    let mut removed = Vec::new();
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let path = entry.path();
            std::fs::remove_dir_all(&path)
                .map_err(|e| format!("cannot remove the leftover {}: {e}", path.display()))?;
            removed.push(path);
        }
    }
    Ok(removed)
}

/// Copies the archive at `archive` to `teams/<team>` under `home`: `team.db`
/// through `SQLite`'s backup API, every other file with its mode, and every
/// folder private (0700), as launch makes a member's folder. `checked` is
/// the hash of the archive's `SHA256SUMS`, and the hash each listed file
/// had when the archive was checked: every file copied must still have it.
/// Just before the rename it writes the note that says the copy came from
/// `archive`. Returns the state folder.
pub(crate) fn copy_back(
    platform: &dyn Platform,
    home: &Path,
    team: &TeamName,
    archive: &Path,
    checked: (&str, &ArchiveSums),
) -> Result<PathBuf, String> {
    let (sums_sha256, seen) = checked;
    let root = restoring_dir(home);
    std::fs::create_dir_all(&root).map_err(|e| format!("cannot make {}: {e}", root.display()))?;
    let stage = root.join(format!("{}{}", staging_prefix(team), std::process::id()));
    // `create_dir`, not `create_dir_all`: it fails when the path exists.
    std::fs::create_dir(&stage).map_err(|e| format!("cannot make {}: {e}", stage.display()))?;
    private(&stage);
    fill(platform, archive, &stage, seen)?;
    let teams = home.join("teams");
    std::fs::create_dir_all(&teams).map_err(|e| format!("cannot make {}: {e}", teams.display()))?;
    let dest = teams.join(team.as_str());
    // `rename` replaces an empty folder, so look first.
    if dest.symlink_metadata().is_ok() {
        return Err(format!(
            "{} appeared while the copy was made; the copy is left in {}",
            dest.display(),
            stage.display()
        ));
    }
    let (ulid, seq) = restore_marker::fingerprint(&stage.join("team.db"))?;
    let note = Marker {
        archive: archive.to_path_buf(),
        sums_sha256: sums_sha256.to_owned(),
        team: ulid,
        seq,
    };
    restore_marker::write(platform, home, team, &note)?;
    #[expect(
        clippy::disallowed_methods,
        reason = "renaming the finished copy is the one atomic step that makes it the team's folder; write_atomic writes a file"
    )]
    let moved = std::fs::rename(&stage, &dest);
    if let Err(e) = moved {
        // No copy is in `teams/`, so the note describes nothing.
        restore_marker::remove(home, team).ok();
        return Err(format!(
            "cannot move {} to {}: {e}",
            stage.display(),
            dest.display()
        ));
    }
    Ok(dest)
}

/// Each file is read once, and its bytes are compared with the hash the
/// archive's check saw before they are written: a file changed after the
/// check is never copied. `team.db` goes through the backup API, which reads
/// it on its own, so the file is hashed again after the backup.
fn fill(
    platform: &dyn Platform,
    archive: &Path,
    stage: &Path,
    seen: &ArchiveSums,
) -> Result<(), String> {
    let db = archive.join("team.db");
    Store::open_read_only_at(&db)
        .and_then(|store| store.backup_to(&stage.join("team.db")))
        .map_err(|e| format!("the database could not be copied from the archive: {e}"))?;
    let bytes = std::fs::read(&db).map_err(|e| format!("cannot read {}: {e}", db.display()))?;
    as_checked("team.db", &bytes, seen)?;
    let tree = archive_tree(archive)?;
    let mut copied = 1;
    for dir in &tree.dirs {
        let to = stage.join(dir);
        std::fs::create_dir_all(&to).map_err(|e| format!("cannot make {}: {e}", to.display()))?;
        private(&to);
    }
    for rel in &tree.files {
        if ARCHIVE_OWN_FILES.contains(&slash_path(rel).as_str()) {
            continue;
        }
        let from = archive.join(rel);
        let bytes =
            std::fs::read(&from).map_err(|e| format!("cannot read {}: {e}", from.display()))?;
        as_checked(&slash_path(rel), &bytes, seen)?;
        let to = stage.join(rel);
        platform
            .write_atomic(&to, &bytes)
            .map_err(|e| format!("cannot write {}: {e}", to.display()))?;
        copy_mode(&from, &to)?;
        copied += 1;
    }
    // Every listed file was found and matched once, so a count short of the
    // list means a file went away after the check.
    if copied != seen.len() {
        return Err(changed("a file the check saw is gone from the archive"));
    }
    Ok(())
}

/// Refuses `bytes` unless they hash to what the archive's check saw for
/// `name`. A file the check did not see is refused too.
fn as_checked(name: &str, bytes: &[u8], seen: &ArchiveSums) -> Result<(), String> {
    if seen.get(name) == Some(&sha256_hex(bytes)) {
        return Ok(());
    }
    Err(changed(&format!(
        "archived file {name} is not what the check saw"
    )))
}

fn changed(what: &str) -> String {
    format!(
        "{what}: the archive changed during the restore, so nothing was opened. Run the same \
         command again to check the archive again"
    )
}

/// A per-run file holds a member's token, so its 0600 must come back too.
fn copy_mode(from: &Path, to: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt as _;
    let mode = std::fs::metadata(from)
        .map_err(|e| format!("cannot read the mode of {}: {e}", from.display()))?
        .permissions()
        .mode()
        & 0o777;
    std::fs::set_permissions(to, std::fs::Permissions::from_mode(mode))
        .map_err(|e| format!("cannot set the mode of {}: {e}", to.display()))
}

fn private(dir: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    if let Err(e) = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)) {
        tracing::warn!(path = %dir.display(), error = %e, "restored folder not made private");
    }
}
