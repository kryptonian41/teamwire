//! What launch and close ask of the sheet: a member's pointer counts, the
//! team's entries for the archive, retiring the team's working memory, and
//! the team's undecided proposals.

use std::path::Path;

use serde::Serialize;
use serde_json::{Value, json};
use teamwire_core::fact::{Entry, Kind, Scope, Seat, State, Status};
use teamwire_core::{Actor, Timestamp, Ulid};
use teamwire_store::{FactStore, StoreError};

use crate::FactsEnv;
use crate::read::{Sheet, in_default_set};
use crate::status::{ReadAt, StatusReader};

/// The two numbers of launch's pointer line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct PointerCounts {
    pub facts: usize,
    pub decisions: usize,
}

/// The entries a member may see that are `current` at its base commit, in
/// its repository, its team or machine scope. `dir` is the member's
/// repository and `at` its base commit; with no visible entry no git runs,
/// so a launch with an empty sheet asks git nothing. With `touches`, a fact
/// counts only when one of its anchors touches the member's files.
pub fn pointer_counts(
    env: &FactsEnv<'_>,
    seat: &Seat<'_>,
    team: Option<&Ulid>,
    dir: Option<&Path>,
    at: Option<&str>,
    touches: Option<&dyn Fn(&str) -> bool>,
) -> Result<PointerCounts, StoreError> {
    let sheet = Sheet::read(env)?;
    let visible = sheet.visible(seat);
    let mut counts = PointerCounts::default();
    if visible.is_empty() {
        return Ok(counts);
    }
    // A base that does not resolve reads as no repository: the member's
    // repository entries then do not count, and launch goes on.
    let reader = ReadAt::resolve(env.platform, dir, at).unwrap_or_default();
    let now = env.clock.now();
    let mut status = StatusReader::new(env.platform, &reader);
    for entry in visible {
        if !in_default_set(&entry, &reader, team) {
            continue;
        }
        if status.status(&entry, now).status != Status::Current {
            continue;
        }
        match entry.kind {
            Kind::Decision => counts.decisions += 1,
            Kind::Fact => {
                let touched = touches.is_none_or(|t| touches_any(&entry, t));
                if touched {
                    counts.facts += 1;
                }
            }
        }
    }
    Ok(counts)
}

/// Whether any anchored path of the entry's newest revision matches.
pub fn touches_any(entry: &Entry, touches: &dyn Fn(&str) -> bool) -> bool {
    entry
        .newest()
        .is_some_and(|r| r.anchors.iter().any(|a| touches(&a.path)))
}

/// Every entry this team wrote or named, of any scope, with every revision
/// and check, and the rows that did not parse:
/// `{"entries": [...], "errors": [...]}`. No store is
/// `{"entries": [], "errors": []}`.
pub fn export_team(env: &FactsEnv<'_>, team: &Ulid) -> Result<Value, StoreError> {
    let sheet = Sheet::read(env)?;
    let entries: Vec<&Entry> = sheet
        .entries
        .iter()
        .filter(|e| e.team_ulid.as_ref() == Some(team))
        .collect();
    let entries = serde_json::to_value(entries).map_err(|e| StoreError::Io(e.to_string()))?;
    Ok(json!({ "entries": entries, "errors": sheet.errors }))
}

/// Retires every `active` `team` entry of this team with the reason
/// `team closed`, in one write, and returns how many. It opens an existing
/// store only; running it twice changes nothing.
pub fn retire_team_entries(
    env: &FactsEnv<'_>,
    team: &Ulid,
    at: Timestamp,
) -> Result<usize, StoreError> {
    let Some(mut store) = FactStore::open_existing(env.home)? else {
        return Ok(0);
    };
    store.write(|tx| {
        let entries = tx.reader().entries()?.items;
        let mut retired = 0;
        for entry in entries.iter().filter(|e| retires_at_close(e, team)) {
            tx.retire(at, &entry.ulid, "team closed", None, &Actor::User)?;
            retired += 1;
        }
        Ok(retired)
    })
}

/// The display ids `retire_team_entries` would retire now, read-only, so
/// close's dry run can name them.
pub fn team_entries_to_retire(env: &FactsEnv<'_>, team: &Ulid) -> Result<Vec<String>, StoreError> {
    let sheet = Sheet::read(env)?;
    Ok(sheet
        .entries
        .iter()
        .filter(|e| retires_at_close(e, team))
        .map(|e| e.display_id.clone())
        .collect())
}

/// The team's working memory: its `active` `team` entries.
fn retires_at_close(entry: &Entry, team: &Ulid) -> bool {
    entry.scope == Scope::Team
        && entry.state == State::Active
        && entry.team_ulid.as_ref() == Some(team)
}

/// The display ids of this team's entries still `proposed`.
pub fn proposals_of_team(env: &FactsEnv<'_>, team: &Ulid) -> Result<Vec<String>, StoreError> {
    let sheet = Sheet::read(env)?;
    Ok(sheet
        .entries
        .iter()
        .filter(|e| e.state == State::Proposed && e.team_ulid.as_ref() == Some(team))
        .map(|e| e.display_id.clone())
        .collect())
}
