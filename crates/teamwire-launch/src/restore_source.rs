//! Where a closed team's state can come back from: the state folder that
//! `close --keep-state` left in place, or an archive under
//! `$TEAMWIRE_HOME/archive/`, and what reopen says about a closed team.
//!
//! Never: write anything; read an archive outside `$TEAMWIRE_HOME/archive/`.

use std::path::{Path, PathBuf};

use teamwire_core::{Role, TeamName, TeamState};
use teamwire_store::{ARCHIVE_DB_FILES, Store, archive_tree, database_path, newest_archive};

/// The refusal for a closed team, when `team` was closed: a full close left
/// an archive under `home`, or a `--keep-state` close left the state folder
/// marked closed. `None` for any other team, which reopen then reads as it
/// always has. Reads only, before reopen opens the store.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
pub fn closed_refusal(home: &Path, team: &TeamName, role: Option<&Role>) -> Option<String> {
    let db = database_path(home, team);
    let kept = if db.is_file() {
        let state = Store::open_read_only(home, team)
            .and_then(|store| store.read(|tx| tx.team()))
            .ok()
            .flatten()
            .map(|row| row.state);
        if state != Some(TeamState::Closed) {
            return None;
        }
        db.parent().map(Path::to_path_buf)
    } else {
        None
    };
    let archive = newest_archive(home, team, &mut Vec::new()).map(|a| archive_dir(&a.path));
    if kept.is_none() && archive.is_none() {
        return None;
    }
    Some(closed_text(
        home,
        team,
        archive.as_deref(),
        kept.as_deref(),
        role,
    ))
}

/// The folder of an archived `team.db`.
pub(crate) fn archive_dir(db: &Path) -> PathBuf {
    db.parent()
        .map_or_else(|| db.to_path_buf(), Path::to_path_buf)
}

/// Says the team was closed, where its state is, and the command that brings
/// it back.
pub(crate) fn closed_text(
    home: &Path,
    team: &TeamName,
    archive: Option<&Path>,
    kept: Option<&Path>,
    role: Option<&Role>,
) -> String {
    let archived = archive.map_or_else(
        || {
            format!(
                "no archive of it is under {}",
                home.join("archive").display()
            )
        },
        |a| format!("its newest archive is {}", a.display()),
    );
    let state = match kept {
        Some(dir) => format!(
            "team {team} was closed with --keep-state; its state is kept in {}, and {archived}",
            dir.display()
        ),
        None => format!("team {team} was closed; {archived}"),
    };
    let role = role.map_or_else(String::new, |r| format!(" --role {r}"));
    format!(
        "{state}. Reopen brings back only an open team. To bring this team back, run: \
         teamwire reopen {team} --restore{role}"
    )
}

/// Restore's own refusals for its source folder, beside the archive check
/// close shares: the folder or anything in it is a symbolic link, or
/// `team.db` is not a regular file. teamwire never makes a link there, and a
/// link can point at another home's files or into an archive. For an
/// archive, also the files `SQLite` keeps beside a database (`team.db-wal`,
/// `-shm`, `-journal`) at its root: close's backup never writes them, and
/// `SQLite` reads a `-wal` when restore opens `team.db` to copy it. Close's
/// own check leaves those alone, because close may hold the archived
/// database open while it checks.
pub(crate) fn refuse_odd_files(dir: &Path, archive: bool) -> Result<(), String> {
    let is_link = |p: &Path| {
        p.symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
    };
    if is_link(dir) {
        return Err(format!(
            "{} is a symbolic link; restore reads only a folder teamwire wrote",
            dir.display()
        ));
    }
    let db = dir.join("team.db");
    if !db.symlink_metadata().is_ok_and(|m| m.file_type().is_file()) {
        return Err(format!("{} is not a regular file", db.display()));
    }
    if archive {
        let side: Vec<&str> = ARCHIVE_DB_FILES
            .iter()
            .copied()
            .filter(|f| *f != "team.db" && dir.join(f).symlink_metadata().is_ok())
            .collect();
        if !side.is_empty() {
            return Err(format!(
                "the archive holds {}, which close never writes beside the backup of team.db",
                side.join(", ")
            ));
        }
    }
    let links = archive_tree(dir)?.links;
    if !links.is_empty() {
        let names: Vec<String> = links.iter().map(|l| l.display().to_string()).collect();
        return Err(format!(
            "{} holds a symbolic link or a special file, which teamwire never writes: {}",
            dir.display(),
            names.join(", ")
        ));
    }
    Ok(())
}
