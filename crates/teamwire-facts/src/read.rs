//! Reading the sheet: `list` and `show` for the CLI and the tools. Every
//! read opens `facts.db` read-only, applies the read rule (`view`) for the
//! caller, and works out each entry's status at the reader's commit.

use std::path::PathBuf;

use serde::Serialize;
use teamwire_core::fact::{Entry, Grade, Kind, Scope, Seat, Status, view};
use teamwire_core::{Platform, Timestamp, Ulid, has_ref};
use teamwire_store::{FactStore, StoreError};

use crate::status::{ReadAt, StatusReader};
use crate::{Caller, FactsEnv};

/// How many entries a list returns unless `all` is set.
pub const DEFAULT_LIMIT: usize = 30;

/// Every entry of `facts.db`, and the rows that could not be read.
#[derive(Debug, Clone, Default)]
pub struct Sheet {
    pub entries: Vec<Entry>,
    pub errors: Vec<String>,
}

impl Sheet {
    /// Reads the whole store read-only. No file is an empty sheet, and
    /// nothing is created (WAT-11).
    pub fn read(env: &FactsEnv<'_>) -> Result<Self, StoreError> {
        let Some(store) = FactStore::open_read_only(env.home)? else {
            return Ok(Self::default());
        };
        let listing = store.entries()?;
        Ok(Self {
            entries: listing.items,
            errors: listing
                .bad
                .into_iter()
                .map(|b| format!("{} {}: {}", b.table, b.key, b.reason))
                .collect(),
        })
    }

    /// The entries `seat` may see, as it may see them.
    pub fn visible(&self, seat: &Seat<'_>) -> Vec<Entry> {
        self.entries.iter().filter_map(|e| view(seat, e)).collect()
    }
}

/// What a list asks for. Each set field narrows the list.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    /// One entry, by display id or ULID; every status counts.
    pub id: Option<String>,
    pub scope: Option<Scope>,
    pub kind: Option<Kind>,
    /// The reader's repository, in place of the caller's own.
    pub repo: Option<PathBuf>,
    /// Keeps the entries of this team, of any scope, in place of the
    /// default set.
    pub team: Option<Ulid>,
    pub reference: Option<String>,
    pub grep: Option<String>,
    pub grade: Option<Grade>,
    /// Replaces the default `current`.
    pub statuses: Vec<Status>,
    /// Keeps facts with an anchor at or under one of these.
    pub paths: Vec<String>,
    pub at: Option<String>,
    pub all: bool,
    pub limit: Option<usize>,
    /// Every revision and check, not only the newest.
    pub history: bool,
}

/// One entry as its reader sees it.
#[derive(Debug, Clone, Serialize)]
pub struct Listed {
    pub display_id: String,
    pub kind: Kind,
    pub scope: Scope,
    pub status: Status,
    /// `checked` when the newest check passed at or after the newest
    /// revision; `None` for a decision.
    pub grade: Option<Grade>,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The entry; its revisions and checks are the newest only unless the
    /// query asked for the history.
    pub entry: Entry,
}

/// `{"entries": [...], "errors": [...]}`, the JSON of `list` and `show`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListView {
    pub entries: Vec<Listed>,
    pub errors: Vec<String>,
    /// Set when `facts.db` exists and could not be read at all, so the
    /// empty list means nothing. The JSON leaves it out; `errors` says why.
    #[serde(skip)]
    pub unreadable: Option<StoreError>,
}

/// The directory a read covers: the named repository, else the caller's.
fn reader(
    platform: &dyn Platform,
    caller: &Caller,
    query: &ListQuery,
    errors: &mut Vec<String>,
) -> ReadAt {
    let dir = query.repo.as_deref().or_else(|| caller.dir());
    ReadAt::resolve(platform, dir, query.at.as_deref()).unwrap_or_else(|why| {
        errors.push(why);
        ReadAt::default()
    })
}

/// Whether `entry` is in the default set of a read: the reader's
/// repository, the machine, and the caller's team.
pub(crate) fn in_default_set(entry: &Entry, reader: &ReadAt, team: Option<&Ulid>) -> bool {
    match entry.scope {
        Scope::Machine => true,
        Scope::Repository => entry
            .repo_key
            .as_deref()
            .is_some_and(|k| reader.key() == Some(k)),
        Scope::Team => team.is_some_and(|t| entry.team_ulid.as_ref() == Some(t)),
    }
}

/// Whether an anchored path is `wanted` or under it.
fn under(path: &str, wanted: &str) -> bool {
    let wanted = wanted.trim_start_matches("./").trim_end_matches('/');
    wanted.is_empty()
        || path == wanted
        || path
            .strip_prefix(wanted)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn anchored_paths(entry: &Entry) -> Vec<String> {
    let mut paths: Vec<String> = entry.live_anchors().into_keys().collect();
    if let Some(newest) = entry.newest() {
        for a in &newest.anchors {
            if !paths.contains(&a.path) {
                paths.push(a.path.clone());
            }
        }
    }
    paths
}

pub(crate) fn listed(entry: Entry, status: crate::StatusOf, history: bool) -> Listed {
    let mut entry = entry;
    let grade = entry.shown_grade();
    let text = entry.newest().map(|r| r.text.clone()).unwrap_or_default();
    if !history {
        let newest = entry.revisions.pop();
        entry.revisions = newest.into_iter().collect();
        let check = entry.checks.pop();
        entry.checks = check.into_iter().collect();
    }
    Listed {
        display_id: entry.display_id.clone(),
        kind: entry.kind,
        scope: entry.scope,
        status: status.status,
        grade,
        text,
        changed: status.changed,
        reason: status.reason,
        entry,
    }
}

/// The entries `caller` may see that match `query`, newest first.
pub fn list(env: &FactsEnv<'_>, caller: &Caller, query: &ListQuery) -> ListView {
    let mut view = ListView::default();
    let sheet = match Sheet::read(env) {
        Ok(sheet) => sheet,
        Err(e) => {
            view.errors
                .push(format!("the fact store could not be read: {e}"));
            view.unreadable = Some(e);
            return view;
        }
    };
    view.errors.extend(sheet.errors.iter().cloned());
    let reader = reader(env.platform, caller, query, &mut view.errors);
    let seat = caller.seat();
    let own_team = caller.team().map(|t| t.ulid);
    let now: Timestamp = env.clock.now();
    let statuses = if query.statuses.is_empty() && query.id.is_none() {
        vec![Status::Current]
    } else {
        query.statuses.clone()
    };
    let mut status_of = StatusReader::new(env.platform, &reader);
    let mut found: Vec<Listed> = Vec::new();
    for entry in sheet.visible(&seat) {
        let selected = match (&query.id, &query.team) {
            (Some(id), _) => entry.display_id == *id || entry.ulid.to_string() == *id,
            (None, Some(team)) => entry.team_ulid.as_ref() == Some(team),
            (None, None) => in_default_set(&entry, &reader, own_team.as_ref()),
        };
        let matches = selected
            && query.scope.is_none_or(|s| entry.scope == s)
            && query.kind.is_none_or(|k| entry.kind == k)
            && query.grade.is_none_or(|g| entry.shown_grade() == Some(g))
            && query
                .reference
                .as_deref()
                .is_none_or(|r| has_ref(&entry.refs, r))
            && query.grep.as_deref().is_none_or(|g| {
                entry
                    .newest()
                    .is_some_and(|r| r.text.to_lowercase().contains(&g.to_lowercase()))
            })
            && (query.paths.is_empty()
                || anchored_paths(&entry)
                    .iter()
                    .any(|p| query.paths.iter().any(|w| under(p, w))));
        if !matches {
            continue;
        }
        let status = status_of.status(&entry, now);
        if !statuses.is_empty() && !statuses.contains(&status.status) {
            continue;
        }
        found.push(listed(entry, status, query.history));
    }
    found.sort_by(|a, b| {
        b.entry
            .updated_at
            .cmp(&a.entry.updated_at)
            .then_with(|| b.display_id.cmp(&a.display_id))
    });
    if !query.all {
        found.truncate(query.limit.unwrap_or(DEFAULT_LIMIT));
    }
    view.entries = found;
    view
}

/// One entry by id, whatever its status, or `None` when the caller may not
/// see it. `at` names the commit its anchors are compared at, as in `list`.
pub fn show(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    history: bool,
    at: Option<&str>,
) -> ListView {
    list(
        env,
        caller,
        &ListQuery {
            id: Some(id.to_owned()),
            history,
            at: at.map(str::to_owned),
            all: true,
            ..ListQuery::default()
        },
    )
}
