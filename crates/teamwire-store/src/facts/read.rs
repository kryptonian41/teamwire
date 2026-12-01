//! The fact store's reads. Each entry comes back whole, with its revisions
//! by number and its checks by time, so the read rule and the status see
//! the full history. A row that does not parse is reported in the
//! `Listing`, never read as an entry.

use std::collections::BTreeMap;
use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, Row};
use serde_json::Value;
use teamwire_core::fact::{
    Anchor, AuthorKind, Check, Entry, FactEventType, FactEvidence, Grade, Kind, Purge, Revision,
    Scope, State,
};
use teamwire_core::{Actor, Role, TeamName, TicketRef, Timestamp, Ulid};

use super::write::columns;
use crate::error::StoreError;
use crate::tx::{BadRow, Listing, col, listing, parsed, parsed_opt, ts, ts_opt, ulid_col};

/// One event row of the fact store.
#[derive(Debug, Clone, PartialEq)]
pub struct FactEvent {
    pub seq: i64,
    pub time: Timestamp,
    pub kind: FactEventType,
    pub role: Option<Role>,
    pub subject: Option<Ulid>,
    pub data: Value,
}

/// A read transaction on the fact store, open inside `FactStore::read`.
///
/// The reads: `entries` (every entry, whole), `entry` (one, by display id
/// or ULID), `by_key`, `events`, `counter`.
#[derive(Debug)]
pub struct FactReadTx<'a> {
    conn: &'a Connection,
}

const ENTRY_COLUMNS: &str = "ulid, display_id, kind, scope, repo_key, repo_root, team_ulid,
    team_name, refs, state, client_key, created_at, updated_at, retired_reason, replaced_by,
    purged_by_kind, purged_by_role, purged_at, purged_reason";

/// Parses a JSON column as `$ty`, naming the column on failure.
macro_rules! json_col {
    ($row:expr, $i:expr, $what:literal, $ty:ty) => {{
        let text: String = col($row, $i)?;
        serde_json::from_str::<$ty>(&text).map_err(|e| format!("{}: {e}", $what))
    }};
}

fn entry_row(row: &Row<'_>) -> Result<Entry, String> {
    let purged_by: Option<AuthorKind> = parsed_opt(row, 15, "purged_by_kind", AuthorKind::parse)?;
    let purge = match purged_by {
        None => None,
        Some(by_kind) => Some(Purge {
            by_kind,
            by_role: parsed_opt(row, 16, "purged_by_role", Role::parse)?,
            at: ts_opt(row, 17)?.ok_or("a purge with no time")?,
            reason: col::<Option<String>>(row, 18)?.unwrap_or_default(),
        }),
    };
    Ok(Entry {
        ulid: ulid_col(row, 0)?,
        display_id: col(row, 1)?,
        kind: parsed(row, 2, "kind", Kind::parse)?,
        scope: parsed(row, 3, "scope", Scope::parse)?,
        repo_key: col(row, 4)?,
        repo_root: col::<Option<String>>(row, 5)?.map(PathBuf::from),
        team_ulid: parsed_opt(row, 6, "team_ulid", Ulid::parse)?,
        team_name: parsed_opt(row, 7, "team_name", TeamName::parse)?,
        refs: json_col!(row, 8, "refs", Vec<TicketRef>)?,
        state: parsed(row, 9, "state", State::parse)?,
        client_key: col(row, 10)?,
        created_at: ts(row, 11)?,
        updated_at: ts(row, 12)?,
        retired_reason: col(row, 13)?,
        replaced_by: col(row, 14)?,
        purge,
        revisions: Vec::new(),
        checks: Vec::new(),
    })
}

fn revision_row(row: &Row<'_>) -> Result<(Ulid, Revision), String> {
    let author_kind = parsed(row, 7, "author_kind", AuthorKind::parse)?;
    let author_role = parsed_opt(row, 8, "author_role", Role::parse)?;
    if (author_kind == AuthorKind::Member) != author_role.is_some() {
        return Err("a member's revision needs a role, and only a member's".to_owned());
    }
    let evidence = json_col!(row, 5, "evidence", FactEvidence)?;
    Ok((
        ulid_col(row, 0)?,
        Revision {
            n: col(row, 1)?,
            text: col(row, 2)?,
            grade: parsed_opt(row, 3, "grade", Grade::parse)?,
            evidence,
            recheck: col::<Option<String>>(row, 6)?.filter(|r| !r.is_empty()),
            author_kind,
            author_role,
            author_team_ulid: parsed_opt(row, 9, "author_team_ulid", Ulid::parse)?,
            author_generation: col(row, 10)?,
            written_at: ts(row, 11)?,
            anchors: Vec::new(),
        },
    ))
}

fn check_row(row: &Row<'_>) -> Result<(Ulid, Check), String> {
    let seconds: i64 = col(row, 5)?;
    Ok((
        ulid_col(row, 0)?,
        Check {
            ulid: ulid_col(row, 1)?,
            n: col(row, 2)?,
            commit_sha: col(row, 3)?,
            exit_code: col(row, 4)?,
            seconds: u64::try_from(seconds).map_err(|e| format!("seconds: {e}"))?,
            output: col(row, 6)?,
            anchor_blobs: json_col!(row, 7, "anchor_blobs", BTreeMap<String, String>)?,
            run_by_kind: parsed(row, 8, "run_by_kind", AuthorKind::parse)?,
            run_by_role: parsed_opt(row, 9, "run_by_role", Role::parse)?,
            run_by_team_ulid: parsed_opt(row, 10, "run_by_team_ulid", Ulid::parse)?,
            at: ts(row, 11)?,
        },
    ))
}

impl<'a> FactReadTx<'a> {
    pub(crate) fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// The connection, for tests that damage a row on purpose.
    #[doc(hidden)]
    pub fn connection(&self) -> &Connection {
        self.conn
    }

    /// Every entry, oldest first, each with its whole history. An entry
    /// with a damaged revision, anchor or check is reported, not returned.
    pub fn entries(&self) -> Result<Listing<Entry>, StoreError> {
        self.entries_where("1 = 1", rusqlite::params![])
    }

    /// One entry by display id (`f014`) or ULID.
    pub fn entry(&self, id: &str) -> Result<Option<Entry>, StoreError> {
        let found = self.entries_where("display_id = ?1 OR ulid = ?1", [id])?;
        crate::tx::one(found)
    }

    fn entries_where<P: rusqlite::Params + Clone>(
        &self,
        filter: &str,
        params: P,
    ) -> Result<Listing<Entry>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {ENTRY_COLUMNS} FROM entries WHERE {filter}
             ORDER BY created_at, length(display_id), display_id"
        ))?;
        let mut out = listing("entries", &mut stmt, params.clone(), entry_row)?;
        let wanted = |table: &str| {
            format!("entry_ulid IN (SELECT ulid FROM entries WHERE {filter}) /* {table} */")
        };

        let mut stmt = self.conn.prepare(&format!(
            "SELECT entry_ulid, n, text, grade, NULL AS unused, evidence, recheck, author_kind,
                    author_role, author_team_ulid, author_generation, written_at
             FROM revisions WHERE {} ORDER BY entry_ulid, n",
            wanted("revisions")
        ))?;
        let revisions = listing("revisions", &mut stmt, params.clone(), revision_row)?;

        let mut stmt = self.conn.prepare(&format!(
            "SELECT entry_ulid, n, path, blob, commit_sha FROM anchors
             WHERE {} ORDER BY entry_ulid, n, path",
            wanted("anchors")
        ))?;
        let anchors = listing("anchors", &mut stmt, params.clone(), |row| {
            Ok((
                ulid_col(row, 0)?,
                col::<u32>(row, 1)?,
                Anchor {
                    path: col(row, 2)?,
                    blob: col(row, 3)?,
                    commit: col(row, 4)?,
                },
            ))
        })?;

        let mut stmt = self.conn.prepare(&format!(
            "SELECT entry_ulid, ulid, n, commit_sha, exit_code, seconds, output, anchor_blobs,
                    run_by_kind, run_by_role, run_by_team_ulid, at
             FROM checks WHERE {} ORDER BY at, ulid",
            wanted("checks")
        ))?;
        let checks = listing("checks", &mut stmt, params, check_row)?;

        let mut bad: Vec<BadRow> = Vec::new();
        bad.extend(revisions.bad);
        bad.extend(anchors.bad);
        bad.extend(checks.bad);
        let mut by_ulid: BTreeMap<Ulid, usize> = BTreeMap::new();
        for (i, e) in out.items.iter().enumerate() {
            by_ulid.insert(e.ulid, i);
        }
        let place = |ulid: &Ulid| by_ulid.get(ulid).copied();
        for (ulid, rev) in revisions.items {
            if let Some(e) = place(&ulid).and_then(|i| out.items.get_mut(i)) {
                e.revisions.push(rev);
            }
        }
        for (ulid, n, anchor) in anchors.items {
            if let Some(rev) = place(&ulid)
                .and_then(|i| out.items.get_mut(i))
                .and_then(|e| e.revisions.iter_mut().find(|r| r.n == n))
            {
                rev.anchors.push(anchor);
            }
        }
        for (ulid, check) in checks.items {
            if let Some(e) = place(&ulid).and_then(|i| out.items.get_mut(i)) {
                e.checks.push(check);
            }
        }
        // An entry is whole or not at all: one with a damaged part, or with
        // no revision, is reported in place of being shown half.
        let damaged: Vec<String> = bad.iter().map(|b| b.key.clone()).collect();
        out.items.retain(|e| {
            let whole = !e.revisions.is_empty() && !damaged.contains(&e.ulid.to_string());
            if !whole && e.revisions.is_empty() {
                bad.push(BadRow {
                    table: "entries",
                    key: e.display_id.clone(),
                    reason: "no readable revision".to_owned(),
                });
            }
            whole
        });
        out.bad.extend(bad);
        Ok(out)
    }

    /// The entry this author already added with client key `key`, as its
    /// ULID and display id. A key is unique per author kind, role and, for
    /// a member, team (`team`, the author's team).
    pub fn by_key(
        &self,
        key: &str,
        author: &Actor,
        team: Option<&Ulid>,
    ) -> Result<Option<(Ulid, String)>, StoreError> {
        let (kind, role) = columns(author)?;
        let team = team
            .filter(|_| kind == AuthorKind::Member)
            .map(Ulid::to_string);
        let found: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT ulid, display_id FROM entries
                 WHERE client_key = ?1 AND key_author_kind = ?2
                   AND coalesce(key_author_role, '') = ?3
                   AND coalesce(key_author_team, '') = ?4",
                rusqlite::params![
                    key,
                    kind.as_str(),
                    role.as_ref().map_or("", Role::as_str),
                    team.as_deref().unwrap_or(""),
                ],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        found
            .map(|(ulid, shown)| {
                Ulid::parse(&ulid)
                    .map(|u| (u, shown.clone()))
                    .map_err(|e| StoreError::bad_value("entries", &shown, e))
            })
            .transpose()
    }

    /// Every event, oldest first.
    pub fn events(&self) -> Result<Vec<FactEvent>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT seq, time, type, role, subject, data FROM events ORDER BY seq")?;
        let found = listing("events", &mut stmt, [], |row| {
            let data: String = col(row, 5)?;
            Ok(FactEvent {
                seq: col(row, 0)?,
                time: ts(row, 1)?,
                kind: parsed(row, 2, "type", FactEventType::parse)?,
                role: parsed_opt(row, 3, "role", Role::parse)?,
                subject: parsed_opt(row, 4, "subject", Ulid::parse)?,
                data: serde_json::from_str(&data).map_err(|e| format!("data: {e}"))?,
            })
        })?;
        found.all_or_corrupt()
    }

    /// The value of a counter, 0 when it was never used.
    pub fn counter(&self, name: &str) -> Result<u64, StoreError> {
        let value: Option<i64> = self
            .conn
            .query_row("SELECT value FROM counters WHERE name = ?1", [name], |r| {
                r.get(0)
            })
            .ok();
        Ok(value.map_or(0, |v| u64::try_from(v).unwrap_or(0)))
    }
}
