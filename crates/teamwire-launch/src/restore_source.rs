//! Where a closed team's state can come back from: the state folder that
//! `close --keep-state` left in place, a copy an earlier restore left there,
//! or an archive under `$TEAMWIRE_HOME/archive/`. Restore's source step picks
//! one and reads its team row read-only; reopen says here what it says about
//! a closed team.
//!
//! Never: write anything; read an archive outside `$TEAMWIRE_HOME/archive/`.

use std::path::{Path, PathBuf};

use teamwire_core::{EventType, Role, TeamName, TeamState, Timestamp};
use teamwire_store::{
    ARCHIVE_DB_FILES, NO_DATABASE_HINT, Store, TeamRow, archive_name_ok, archive_tree,
    database_path,
};

use crate::restore::{RestoreError, RestoreOpts};
use crate::restore_marker::{self, Marker};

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
    let archive = newest_archive_by_name(home, team);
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

/// The newest archive folder of `team` under `home`, by its name. Close
/// names each `<team>-<day>`, `<team>-<day>-HHMMSS` or
/// `<team>-<day>-HHMMSS-<n>` (`archive_name_ok`). The day, then the time
/// (a bare day first), then the number order them. A damaged archive is
/// still the newest: restore's check then names its damaged file, and
/// never falls back to an older run's archive.
pub(crate) fn newest_archive_by_name(home: &Path, team: &TeamName) -> Option<PathBuf> {
    let root = home.join("archive");
    std::fs::read_dir(&root)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            archive_name_ok(team, &name).then_some(name)
        })
        .max_by_key(|name| archive_order(team, name))
        .map(|name| root.join(name))
}

/// The order of one team's archive names: the day, the time (none sorts
/// first), then the number.
fn archive_order(team: &TeamName, name: &str) -> (String, String, u64) {
    let stamp = name.get(team.as_str().len() + 1..).unwrap_or_default();
    let day = stamp.get(..10).unwrap_or_default().to_owned();
    let time = stamp.get(11..17).unwrap_or_default().to_owned();
    let n = stamp.get(18..).and_then(|n| n.parse().ok()).unwrap_or(0);
    (day, time, n)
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

/// Where the closed team's state comes from.
#[derive(PartialEq, Eq)]
pub(crate) enum Source {
    /// `teams/<team>`, left by `close --keep-state`.
    Kept(PathBuf),
    /// An archive folder under `$TEAMWIRE_HOME/archive/`.
    Archive(PathBuf),
    /// `teams/<team>`, the copy of an archive that an earlier restore made
    /// and did not open: it stopped between its rename and its store write.
    Copied(PathBuf, Marker),
}

impl Source {
    pub(crate) fn dir(&self) -> &Path {
        match self {
            Self::Kept(dir) | Self::Archive(dir) | Self::Copied(dir, _) => dir,
        }
    }

    /// The archive the team's state comes from, and its `SHA256SUMS` hash
    /// once checked.
    pub(crate) fn archive(&self) -> Option<&Path> {
        match self {
            Self::Kept(_) => None,
            Self::Archive(dir) => Some(dir),
            Self::Copied(_, note) => Some(&note.archive),
        }
    }
}

/// What the source's database says about the team.
pub(crate) struct Found {
    pub(crate) row: TeamRow,
    pub(crate) closed_at: Option<Timestamp>,
    pub(crate) closing_since: Option<Timestamp>,
    pub(crate) roles: Vec<Role>,
}

/// The kept state folder, `--archive DIR`, or the newest archive.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::last_event_seq` as a path does not infer the transaction's lifetime for `Store::read`"
)]
pub(crate) fn pick_source(
    home: &Path,
    team: &TeamName,
    opts: &RestoreOpts,
) -> Result<Source, RestoreError> {
    let db = database_path(home, team);
    let state_dir = home.join("teams").join(team.as_str());
    let archives = home.join("archive");
    if db.is_file() {
        let store = Store::open_read_only(home, team);
        let row = team_row(&store)?;
        if row.name != *team {
            return Err(RestoreError::Refused(format!(
                "{} holds team {}, not {team}; restore brings a team back only under its own \
                 name, so move that folder away",
                state_dir.display(),
                row.name
            )));
        }
        if row.state != TeamState::Closed {
            let role = opts
                .role
                .as_ref()
                .map_or_else(|| " --role R".to_owned(), |r| format!(" --role {r}"));
            return Err(RestoreError::Refused(format!(
                "team {team} in {} is {}; --restore brings back only a closed team. To bring \
                 back its members, run: teamwire reopen {team}{role} [--accept-moved] [--setup CMD]",
                state_dir.display(),
                row.state
            )));
        }
        let seq = store
            .as_ref()
            .ok()
            .and_then(|s| s.read(|tx| tx.last_event_seq()).ok());
        if let Some(note) = restore_marker::matching(home, team, &row, seq) {
            if let Some(name) = &opts.archive
                && archives.join(name) != note.archive
            {
                return Err(RestoreError::Refused(format!(
                    "{} is the copy of the archive {} that an earlier restore made and did not \
                     open, and --archive {name} names another archive; run again without \
                     --archive to finish that restore, or move {} away to restore {name}",
                    state_dir.display(),
                    note.archive.display(),
                    state_dir.display()
                )));
            }
            return Ok(Source::Copied(state_dir, note));
        }
        if let Some(name) = &opts.archive {
            return Err(RestoreError::Refused(format!(
                "team {team} was closed with --keep-state, so its state is kept in {}, and \
                 --archive {name} names another source; run again without --archive to restore \
                 the kept folder, or move that folder away to restore the archive",
                state_dir.display()
            )));
        }
        return Ok(Source::Kept(state_dir));
    }
    if state_dir.symlink_metadata().is_ok() {
        return Err(RestoreError::Refused(format!(
            "{} exists but holds no team database; move it away, then run again",
            state_dir.display()
        )));
    }
    if let Some(name) = &opts.archive {
        if !archive_name_ok(team, name) {
            return Err(RestoreError::Refused(format!(
                "--archive takes the name of an archive folder under {}, not a path: {name:?}; \
                 write {team}-YYYY-MM-DD, {team}-YYYY-MM-DD-HHMMSS or {team}-YYYY-MM-DD-HHMMSS-<n>, \
                 as teamwire events --archive takes it",
                archives.display()
            )));
        }
        let dir = archives.join(name);
        if dir.symlink_metadata().is_err() {
            return Err(RestoreError::Refused(format!(
                "there is no archive {name} under {}",
                archives.display()
            )));
        }
        // The check names what is wrong with it, a damaged `team.db` too.
        return Ok(Source::Archive(dir));
    }
    newest_archive_by_name(home, team)
        .map(Source::Archive)
        .ok_or_else(|| {
            RestoreError::Refused(format!(
                "no database for team {team} at {}, and no archive of it under {}. {NO_DATABASE_HINT}",
                db.display(),
                archives.display()
            ))
        })
}

#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
fn team_row(store: &Result<Store, teamwire_store::StoreError>) -> Result<TeamRow, RestoreError> {
    let store = store
        .as_ref()
        .map_err(|e| RestoreError::Failed(format!("the team's database cannot be read: {e}")))?;
    store
        .read(|tx| tx.team())
        .map_err(|e| RestoreError::Failed(format!("the team row cannot be read: {e}")))?
        .ok_or_else(|| RestoreError::Refused("the database has no team row".to_owned()))
}

/// The source's team row, close times and roles, read only.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::members` as a path does not infer the transaction's lifetime for `Store::read`"
)]
pub(crate) fn read_source(source: &Source, team: &TeamName) -> Result<Found, RestoreError> {
    let store = Store::open_read_only_at(&source.dir().join("team.db"));
    let row = team_row(&store)?;
    if row.name != *team {
        return Err(RestoreError::Refused(format!(
            "{} holds team {}, not {team}",
            source.dir().display(),
            row.name
        )));
    }
    if row.state != TeamState::Closed {
        return Err(RestoreError::Refused(format!(
            "the archive {} records team {} as {}, not closed",
            source.dir().display(),
            row.name,
            row.state
        )));
    }
    let time = |kind| {
        store
            .as_ref()
            .ok()
            .and_then(|s| s.read(|tx| tx.latest_event(None, kind)).ok().flatten())
            .map(|e| e.time)
    };
    let roles = store
        .as_ref()
        .ok()
        .and_then(|s| s.read(|tx| tx.members()).ok())
        .map(|members| members.items.into_iter().map(|m| m.role).collect())
        .unwrap_or_default();
    Ok(Found {
        closed_at: time(EventType::TeamClosed),
        closing_since: time(EventType::TeamClosing),
        row,
        roles,
    })
}

pub(crate) fn source_line(source: &Source, found: &Found) -> String {
    let what = match source {
        Source::Kept(dir) => format!("the kept state folder {}", dir.display()),
        Source::Archive(dir) => format!("the archive {}", dir.display()),
        Source::Copied(dir, note) => format!(
            "{}, the copy of the archive {} that an earlier restore made and did not open",
            dir.display(),
            note.archive.display()
        ),
    };
    let closed = found
        .closed_at
        .map_or_else(|| "an unknown time".to_owned(), |t| t.to_string());
    format!(
        "source: {what} (team {}, closed at {closed})",
        found.row.ulid
    )
}
