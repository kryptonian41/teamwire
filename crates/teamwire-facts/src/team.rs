//! What launch, close and restore ask of the sheet: a member's pointer
//! counts, the team's entries for the archive, retiring the team's working
//! memory and making it active again, and the team's undecided proposals.

use std::path::Path;

use serde::Serialize;
use serde_json::{Value, json};
use teamwire_core::fact::{Entry, FactEventType, Kind, Scope, Seat, State, Status};
use teamwire_core::{Actor, Timestamp, Ulid};
use teamwire_store::{FactEvent, FactStore, StoreError};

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
            tx.retire(at, &entry.ulid, CLOSE_REASON, None, &Actor::User)?;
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

/// The reason close retires the team's working memory with.
const CLOSE_REASON: &str = "team closed";

/// Makes active again, in one write, the `team` entries of this team that
/// its close retired, when `reopen --restore` brings the team back (ADR
/// 0065), and returns how many. `closed_since` is when that close began.
/// It opens an existing store only; running it twice changes nothing.
pub fn reactivate_team_entries(
    env: &FactsEnv<'_>,
    team: &Ulid,
    closed_since: Timestamp,
    at: Timestamp,
) -> Result<usize, StoreError> {
    let Some(mut store) = FactStore::open_existing(env.home)? else {
        return Ok(0);
    };
    store.write(|tx| {
        let entries = tx.reader().entries()?.items;
        let events = tx.reader().events()?;
        let mut made_active = 0;
        for entry in entries
            .iter()
            .filter(|e| retired_at_close(e, team, closed_since, &events))
        {
            tx.reactivate(at, &entry.ulid, CLOSE_REASON, "team restored", &Actor::User)?;
            made_active += 1;
        }
        Ok(made_active)
    })
}

/// The display ids `reactivate_team_entries` would make active now,
/// read-only, so restore's dry run can name them.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`FactReadTx::events` as a path does not infer the transaction's lifetime for `FactStore::read`"
)]
pub fn team_entries_to_reactivate(
    env: &FactsEnv<'_>,
    team: &Ulid,
    closed_since: Timestamp,
) -> Result<Vec<String>, StoreError> {
    let sheet = Sheet::read(env)?;
    let events = match FactStore::open_read_only(env.home)? {
        Some(store) => store.read(|tx| tx.events())?,
        None => Vec::new(),
    };
    Ok(sheet
        .entries
        .iter()
        .filter(|e| retired_at_close(e, team, closed_since, &events))
        .map(|e| e.display_id.clone())
        .collect())
}

/// A `team` entry of this team that close retired: retired with close's
/// reason, at or after the close began, from `active`. Once a team is
/// closing, its lead and members can write no entry of it, so an entry
/// retired earlier with the same words was retired by hand, and stays
/// retired. Close retires only `active` entries, so a proposal retired
/// with those words was retired by a person too.
fn retired_at_close(
    entry: &Entry,
    team: &Ulid,
    closed_since: Timestamp,
    events: &[FactEvent],
) -> bool {
    entry.scope == Scope::Team
        && entry.state == State::Retired
        && entry.team_ulid.as_ref() == Some(team)
        && entry.retired_reason.as_deref() == Some(CLOSE_REASON)
        && entry.replaced_by.is_none()
        && entry.updated_at >= closed_since
        && active_before_retire(events, &entry.ulid)
}

/// True when the newest `entry.retired` event of `entry` moved it from
/// `active`. `entry.added` and every state move record the state they leave
/// the entry in (`entry.revised` records none), so the state before the
/// retire is the one the newest earlier such event recorded.
fn active_before_retire(events: &[FactEvent], entry: &Ulid) -> bool {
    let mut state: Option<&str> = None;
    let mut before_retire = None;
    for event in events.iter().filter(|e| e.subject.as_ref() == Some(entry)) {
        if event.kind == FactEventType::EntryRetired {
            before_retire = state;
        }
        if let Some(now) = event.data.get("state").and_then(Value::as_str) {
            state = Some(now);
        }
    }
    before_retire == Some(State::Active.as_str())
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
