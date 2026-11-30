//! The fact store's writes. Each one changes its rows and writes one event
//! in the same transaction (OBS-1). Event data carries ids, kinds, scopes,
//! states, grades, codes and actors, and never an entry's text, evidence,
//! recheck or output, so a purge leaves no copy behind.

use std::collections::BTreeMap;
use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use teamwire_core::fact::{
    Anchor, AuthorKind, FactEventType, FactEvidence, Grade, Kind, Scope, State, author_of,
    display_id,
};
use teamwire_core::{Actor, Role, TeamName, TicketRef, Timestamp, Ulid};

use super::read::FactReadTx;
use crate::error::StoreError;
use crate::tx::{exactly_one, fresh_ulid};

/// A revision to store: the first of a new entry, or an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRevision {
    pub text: String,
    pub grade: Option<Grade>,
    pub evidence: FactEvidence,
    pub recheck: Option<String>,
    pub author: Actor,
    pub author_team_ulid: Option<Ulid>,
    pub author_generation: Option<u32>,
    pub anchors: Vec<Anchor>,
}

/// An entry to add, with its first revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewEntry {
    pub kind: Kind,
    pub scope: Scope,
    pub repo_key: Option<String>,
    pub repo_root: Option<PathBuf>,
    pub team_ulid: Option<Ulid>,
    pub team_name: Option<TeamName>,
    pub refs: Vec<TicketRef>,
    pub state: State,
    pub client_key: Option<String>,
    pub revision: NewRevision,
}

/// What an add did: stored a new entry, or found one with the same key by
/// the same author and wrote nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Added {
    New { ulid: Ulid, display_id: String },
    Existing { ulid: Ulid, display_id: String },
}

impl Added {
    pub fn ulid(&self) -> &Ulid {
        match self {
            Self::New { ulid, .. } | Self::Existing { ulid, .. } => ulid,
        }
    }

    pub fn display_id(&self) -> &str {
        match self {
            Self::New { display_id, .. } | Self::Existing { display_id, .. } => display_id,
        }
    }
}

/// One finished run of a fact's recheck.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCheck {
    pub entry: Ulid,
    pub n: u32,
    pub commit_sha: Option<String>,
    pub exit_code: i32,
    pub seconds: u64,
    pub output: String,
    pub anchor_blobs: BTreeMap<String, String>,
    pub run_by: Actor,
    pub run_by_team_ulid: Option<Ulid>,
}

/// A change of state: from one of `from` to `to`, as event `kind`, with
/// `set` naming more columns to set from `?3` on.
#[derive(Clone, Copy)]
struct Move<'s> {
    from: &'s [State],
    to: State,
    kind: FactEventType,
    set: &'s str,
}

/// A write transaction on the fact store, open inside `FactStore::write`.
/// Every method takes the event time `at` from the caller.
///
/// The writes: `add_entry`, `revise`, `retire`, `accept`, `reject`,
/// `purge`, `add_check`, and `record_refused`, which stores only an
/// `entry.refused` event (MCP-2).
#[derive(Debug)]
pub struct FactTx<'a> {
    conn: &'a Connection,
    writer_version: &'a str,
}

fn columns(actor: &Actor) -> Result<(AuthorKind, Option<Role>), StoreError> {
    author_of(actor)
        .ok_or_else(|| StoreError::Constraint("an agent of another team writes no fact".to_owned()))
}

fn json_error(e: &serde_json::Error) -> StoreError {
    StoreError::Io(e.to_string())
}

impl<'a> FactTx<'a> {
    pub(crate) fn new(conn: &'a Connection, writer_version: &'a str) -> Self {
        Self {
            conn,
            writer_version,
        }
    }

    /// The reads, inside this same transaction.
    pub fn reader(&self) -> FactReadTx<'a> {
        FactReadTx::new(self.conn)
    }

    /// Writes one event row: the actor goes in `data` as `actor` and `role`,
    /// and a member's role in the `role` column too.
    fn event(
        &self,
        at: Timestamp,
        kind: FactEventType,
        by: &Actor,
        subject: Option<&Ulid>,
        mut data: Value,
    ) -> Result<Ulid, StoreError> {
        let (author_kind, role) = columns(by)?;
        if let Some(map) = data.as_object_mut() {
            map.insert("actor".to_owned(), json!(author_kind.as_str()));
            if let Some(role) = &role {
                map.insert("role".to_owned(), json!(role.as_str()));
            }
        }
        let ulid = fresh_ulid(at);
        self.conn.execute(
            "INSERT INTO events (ulid, time, type, role, subject, data, writer_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                ulid.to_string(),
                at.to_string(),
                kind.as_str(),
                role.as_ref().map(Role::as_str),
                subject.map(Ulid::to_string),
                data.to_string(),
                self.writer_version,
            ],
        )?;
        Ok(ulid)
    }

    /// The next value of a counter, created at 1. Display ids come only from
    /// here, never from counting rows.
    fn next_counter(&self, name: &str) -> Result<u64, StoreError> {
        let value: i64 = self.conn.query_row(
            "INSERT INTO counters (name, value) VALUES (?1, 1)
             ON CONFLICT (name) DO UPDATE SET value = value + 1
             RETURNING value",
            [name],
            |row| row.get(0),
        )?;
        u64::try_from(value).map_err(|_| StoreError::bad_value("counters", name, value))
    }

    /// Adds an entry and its first revision, as `entry.added`. With a
    /// `client_key` that this author already used, nothing is written and
    /// the earlier entry comes back as `Added::Existing`.
    pub fn add_entry(&self, at: Timestamp, new: &NewEntry) -> Result<Added, StoreError> {
        let (kind, role) = columns(&new.revision.author)?;
        let key_team = (kind == AuthorKind::Member)
            .then_some(new.revision.author_team_ulid.as_ref())
            .flatten()
            .map(Ulid::to_string);
        if let Some(key) = &new.client_key {
            let found: Option<(String, String)> = self
                .conn
                .query_row(
                    "SELECT ulid, display_id FROM entries
                     WHERE client_key = ?1 AND key_author_kind = ?2
                       AND coalesce(key_author_role, '') = ?3
                       AND coalesce(key_author_team, '') = ?4",
                    params![
                        key,
                        kind.as_str(),
                        role.as_ref().map_or("", Role::as_str),
                        key_team.as_deref().unwrap_or(""),
                    ],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            if let Some((ulid, display_id)) = found {
                let ulid = Ulid::parse(&ulid)
                    .map_err(|e| StoreError::bad_value("entries", &display_id, e))?;
                return Ok(Added::Existing { ulid, display_id });
            }
        }
        let shown = display_id(self.next_counter("entries")?);
        let ulid = fresh_ulid(at);
        self.conn.execute(
            "INSERT INTO entries (ulid, display_id, kind, scope, repo_key, repo_root,
                 team_ulid, team_name, refs, state, client_key, key_author_kind,
                 key_author_role, key_author_team, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?15)",
            params![
                ulid.to_string(),
                shown,
                new.kind.as_str(),
                new.scope.as_str(),
                new.repo_key,
                new.repo_root.as_ref().map(|p| p.display().to_string()),
                new.team_ulid.map(|u| u.to_string()),
                new.team_name.as_ref().map(TeamName::as_str),
                serde_json::to_string(&new.refs).map_err(|e| json_error(&e))?,
                new.state.as_str(),
                new.client_key,
                new.client_key.as_ref().map(|_| kind.as_str()),
                new.client_key.as_ref().and(role.as_ref()).map(Role::as_str),
                new.client_key.as_ref().and(key_team.as_ref()),
                at.to_string(),
            ],
        )?;
        self.insert_revision(at, &ulid, 1, &new.revision)?;
        self.event(
            at,
            FactEventType::EntryAdded,
            &new.revision.author,
            Some(&ulid),
            json!({
                "display_id": shown,
                "kind": new.kind.as_str(),
                "scope": new.scope.as_str(),
                "state": new.state.as_str(),
                "grade": new.revision.grade.map(Grade::as_str),
                "n": 1,
            }),
        )?;
        Ok(Added::New {
            ulid,
            display_id: shown,
        })
    }

    fn insert_revision(
        &self,
        at: Timestamp,
        entry: &Ulid,
        n: u32,
        rev: &NewRevision,
    ) -> Result<(), StoreError> {
        let (kind, role) = columns(&rev.author)?;
        self.conn.execute(
            "INSERT INTO revisions (entry_ulid, n, text, grade, evidence, recheck,
                 author_kind, author_role, author_team_ulid, author_generation, written_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                entry.to_string(),
                n,
                rev.text,
                rev.grade.map(Grade::as_str),
                serde_json::to_string(&rev.evidence).map_err(|e| json_error(&e))?,
                rev.recheck,
                kind.as_str(),
                role.as_ref().map(Role::as_str),
                rev.author_team_ulid.map(|u| u.to_string()),
                rev.author_generation,
                at.to_string(),
            ],
        )?;
        for anchor in &rev.anchors {
            self.conn.execute(
                "INSERT INTO anchors (entry_ulid, n, path, blob, commit_sha)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    entry.to_string(),
                    n,
                    anchor.path,
                    anchor.blob,
                    anchor.commit
                ],
            )?;
        }
        Ok(())
    }

    /// The display id of an entry, for event data.
    fn shown(&self, entry: &Ulid) -> Result<String, StoreError> {
        self.conn
            .query_row(
                "SELECT display_id FROM entries WHERE ulid = ?1",
                [entry.to_string()],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| StoreError::Constraint(format!("no such entry {entry}")))
    }

    /// Writes revision `n + 1` of an entry that is not purged, as
    /// `entry.revised`, and returns its number.
    pub fn revise(
        &self,
        at: Timestamp,
        entry: &Ulid,
        rev: &NewRevision,
    ) -> Result<u32, StoreError> {
        let shown = self.shown(entry)?;
        let n: u32 = self.conn.query_row(
            "SELECT coalesce(max(n), 0) + 1 FROM revisions WHERE entry_ulid = ?1",
            [entry.to_string()],
            |r| r.get(0),
        )?;
        let rows = self.conn.execute(
            "UPDATE entries SET updated_at = ?2 WHERE ulid = ?1 AND state != 'purged'",
            params![entry.to_string(), at.to_string()],
        )?;
        exactly_one(rows, format_args!("entry {shown} that is not purged"))?;
        self.insert_revision(at, entry, n, rev)?;
        self.event(
            at,
            FactEventType::EntryRevised,
            &rev.author,
            Some(entry),
            json!({ "display_id": shown, "grade": rev.grade.map(Grade::as_str), "n": n }),
        )?;
        Ok(n)
    }

    /// Moves the entry from one of `change.from` to `change.to`, with its
    /// event.
    fn move_state(
        &self,
        at: Timestamp,
        entry: &Ulid,
        by: &Actor,
        change: &Move<'_>,
        values: &[&dyn rusqlite::ToSql],
    ) -> Result<(), StoreError> {
        let Move {
            from,
            to,
            kind,
            set,
        } = *change;
        let shown = self.shown(entry)?;
        let allowed = from
            .iter()
            .map(|s| format!("'{}'", s.as_str()))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "UPDATE entries SET state = '{}', updated_at = ?2{set}
             WHERE ulid = ?1 AND state IN ({allowed})",
            to.as_str()
        );
        let ulid = entry.to_string();
        let at_text = at.to_string();
        let mut bound: Vec<&dyn rusqlite::ToSql> = vec![&ulid, &at_text];
        bound.extend_from_slice(values);
        let rows = self.conn.execute(&sql, bound.as_slice())?;
        exactly_one(
            rows,
            format_args!("entry {shown} in state {}", allowed.replace('\'', "")),
        )?;
        self.event(
            at,
            kind,
            by,
            Some(entry),
            json!({ "display_id": shown, "state": to.as_str() }),
        )?;
        Ok(())
    }

    /// `active` or `proposed` to `retired`, with a reason and an optional
    /// replacement, as `entry.retired`.
    pub fn retire(
        &self,
        at: Timestamp,
        entry: &Ulid,
        reason: &str,
        replaced_by: Option<&str>,
        by: &Actor,
    ) -> Result<(), StoreError> {
        self.move_state(
            at,
            entry,
            by,
            &Move {
                from: &[State::Active, State::Proposed],
                to: State::Retired,
                kind: FactEventType::EntryRetired,
                set: ", retired_reason = ?3, replaced_by = ?4",
            },
            &[&reason, &replaced_by],
        )
    }

    /// `proposed` to `active`, as `entry.accepted`.
    pub fn accept(&self, at: Timestamp, entry: &Ulid, by: &Actor) -> Result<(), StoreError> {
        self.move_state(
            at,
            entry,
            by,
            &Move {
                from: &[State::Proposed],
                to: State::Active,
                kind: FactEventType::EntryAccepted,
                set: "",
            },
            &[],
        )
    }

    /// `proposed` to `rejected` with a reason, as `entry.rejected`.
    pub fn reject(
        &self,
        at: Timestamp,
        entry: &Ulid,
        reason: &str,
        by: &Actor,
    ) -> Result<(), StoreError> {
        self.move_state(
            at,
            entry,
            by,
            &Move {
                from: &[State::Proposed],
                to: State::Rejected,
                kind: FactEventType::EntryRejected,
                set: ", retired_reason = ?3",
            },
            &[&reason],
        )
    }

    /// Empties the text, evidence and recheck of every revision and the
    /// output of every check, sets `purged` and keeps who, when and why, as
    /// `entry.purged`. Paths and blob ids of anchors stay.
    pub fn purge(
        &self,
        at: Timestamp,
        entry: &Ulid,
        reason: &str,
        by: &Actor,
    ) -> Result<(), StoreError> {
        let (kind, role) = columns(by)?;
        let ulid = entry.to_string();
        self.conn.execute(
            "UPDATE revisions SET text = '', evidence = '{}', recheck = ''
             WHERE entry_ulid = ?1",
            [&ulid],
        )?;
        self.conn.execute(
            "UPDATE checks SET output = '' WHERE entry_ulid = ?1",
            [&ulid],
        )?;
        let role_text = role.as_ref().map(|r| r.as_str().to_owned());
        self.move_state(
            at,
            entry,
            by,
            &Move {
                from: &[
                State::Active,
                State::Proposed,
                State::Retired,
                State::Rejected,
            ],
                to: State::Purged,
                kind: FactEventType::EntryPurged,
                set: ", purged_by_kind = ?3, purged_by_role = ?4, purged_at = ?2, purged_reason = ?5",
            },
            &[&kind.as_str(), &role_text, &reason],
        )
    }

    /// Stores one check of revision `n`, as `entry.checked`.
    pub fn add_check(&self, at: Timestamp, check: &NewCheck) -> Result<Ulid, StoreError> {
        let shown = self.shown(&check.entry)?;
        let (kind, role) = columns(&check.run_by)?;
        let ulid = fresh_ulid(at);
        self.conn.execute(
            "INSERT INTO checks (ulid, entry_ulid, n, commit_sha, exit_code, seconds, output,
                 anchor_blobs, run_by_kind, run_by_role, run_by_team_ulid, at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                ulid.to_string(),
                check.entry.to_string(),
                check.n,
                check.commit_sha,
                check.exit_code,
                i64::try_from(check.seconds).unwrap_or(i64::MAX),
                check.output,
                serde_json::to_string(&check.anchor_blobs).map_err(|e| json_error(&e))?,
                kind.as_str(),
                role.as_ref().map(Role::as_str),
                check.run_by_team_ulid.map(|u| u.to_string()),
                at.to_string(),
            ],
        )?;
        self.event(
            at,
            FactEventType::EntryChecked,
            &check.run_by,
            Some(&check.entry),
            json!({
                "display_id": shown,
                "n": check.n,
                "exit_code": check.exit_code,
                "check": ulid.to_string(),
            }),
        )?;
        Ok(ulid)
    }

    /// Stores only the `entry.refused` event of a refused write: the code,
    /// the operation, the actor and, when the entry is known, its id.
    pub fn record_refused(
        &self,
        at: Timestamp,
        by: &Actor,
        op: &str,
        code: &str,
        entry: Option<&Ulid>,
    ) -> Result<Ulid, StoreError> {
        let shown = entry.map(|e| self.shown(e)).transpose()?;
        self.event(
            at,
            FactEventType::EntryRefused,
            by,
            entry,
            json!({ "op": op, "code": code, "display_id": shown }),
        )
    }
}
