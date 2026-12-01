//! The note `reopen --restore` keeps while its copy of an archive is
//! `teams/<team>` and the team is still closed (ADR 0065):
//! `$TEAMWIRE_HOME/restoring/<team>.source`. Restore writes it just before
//! the rename that makes the copy `teams/<team>`, and removes it once the
//! store write opened the team. A restore killed in between leaves a closed
//! `teams/<team>` that looks like a `--keep-state` folder. The note says the
//! folder is a copy of an archive, so the next run finishes it as one, and
//! `team.restored` still names the archive and its `SHA256SUMS` hash.
//!
//! Never: trust a note whose team or newest event differs from the folder's.
//! The folder changed since the copy, so the note is out of date.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use teamwire_core::{Platform, TeamName};
use teamwire_store::{Store, TeamRow};

use crate::restore_copy::RESTORING;

/// What the copy in `teams/<team>` was made from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Marker {
    /// The archive folder the copy came from.
    pub(crate) archive: PathBuf,
    /// The SHA-256 of that archive's `SHA256SUMS`.
    pub(crate) sums_sha256: String,
    /// The copied team's ulid.
    pub(crate) team: String,
    /// The copied store's newest event `seq`: any later write changes it.
    pub(crate) seq: u64,
}

pub(crate) fn marker_path(home: &Path, team: &TeamName) -> PathBuf {
    home.join(RESTORING).join(format!("{team}.source"))
}

/// The team's ulid and newest event `seq` in the database at `db`.
pub(crate) fn fingerprint(db: &Path) -> Result<(String, u64), String> {
    let store = Store::open_read_only_at(db)
        .map_err(|e| format!("the copied database cannot be read: {e}"))?;
    store
        .read(|tx| Ok((tx.team()?, tx.last_event_seq()?)))
        .map_err(|e| format!("the copied database cannot be read: {e}"))
        .and_then(|(row, seq)| match row {
            Some(row) => Ok((row.ulid.to_string(), seq)),
            None => Err("the copied database has no team row".to_owned()),
        })
}

pub(crate) fn write(
    platform: &dyn Platform,
    home: &Path,
    team: &TeamName,
    marker: &Marker,
) -> Result<(), String> {
    let path = marker_path(home, team);
    let text = serde_json::to_vec(marker).map_err(|e| format!("cannot write the note: {e}"))?;
    platform
        .write_atomic(&path, &text)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Removes the note. One that is already gone is fine.
pub(crate) fn remove(home: &Path, team: &TeamName) -> Result<(), String> {
    let path = marker_path(home, team);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot remove {}: {e}", path.display())),
    }
}

/// The note for the closed `teams/<team>` whose row is `row` and whose
/// newest event is `seq`, when the note still matches it. A note that does
/// not match is out of date: the folder is then kept state, and the store
/// write that opens the team removes the note.
pub(crate) fn matching(
    home: &Path,
    team: &TeamName,
    row: &TeamRow,
    seq: Option<u64>,
) -> Option<Marker> {
    let bytes = std::fs::read(marker_path(home, team)).ok()?;
    serde_json::from_slice::<Marker>(&bytes)
        .ok()
        .filter(|note| note.team == row.ulid.to_string() && Some(note.seq) == seq)
}
