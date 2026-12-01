//! Where a closed team's state can come back from: the state folder that
//! `close --keep-state` left in place, or an archive under
//! `$TEAMWIRE_HOME/archive/`, and what reopen says about a closed team.
//!
//! Never: write anything; read an archive outside `$TEAMWIRE_HOME/archive/`.

use std::path::{Path, PathBuf};

use teamwire_core::{Role, TeamName, TeamState};
use teamwire_store::{Store, database_path, newest_archive};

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
