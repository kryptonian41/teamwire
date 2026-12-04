//! The fact store's state changes, checks and refusals: retire, accept,
//! reject, purge, `add_check` and `record_refused`. Each writes its event in
//! the same transaction, as the writes in `write.rs` do.

use rusqlite::params;
use serde_json::json;
use teamwire_core::fact::{FactEventType, State};
use teamwire_core::{Actor, Role, Timestamp, Ulid};

use super::write::{FactTx, NewCheck, columns, json_error};
use crate::error::StoreError;
use crate::tx::{exactly_one, fresh_ulid};

/// A change of state: from one of `from` to `to`, as event `kind`, with
/// `set` naming more columns to set from `?3` on, and `note` adding keys to
/// the event's data.
#[derive(Clone, Copy)]
struct Move<'s> {
    from: &'s [State],
    to: State,
    kind: FactEventType,
    set: &'s str,
    note: &'s [(&'s str, &'s str)],
}

impl FactTx<'_> {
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
            note,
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
        let mut data = json!({ "display_id": shown, "state": to.as_str() });
        if let Some(map) = data.as_object_mut() {
            for (key, value) in note {
                map.insert((*key).to_owned(), json!(value));
            }
        }
        self.event(at, kind, by, Some(entry), data)?;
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
                note: &[],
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
                note: &[],
            },
            &[],
        )
    }

    /// `retired` to `active` again, as `entry.accepted` with `from` and
    /// `reason` in its data, for an entry that a team's close retired with
    /// `retired_reason` when `reopen --restore` brings the team back (ADR
    /// 0065). The retire reason moves from the row into the event, so a
    /// later close records its own. The facts database's closed list of
    /// event types stays as it is, so an older teamwire still opens it.
    pub fn reactivate(
        &self,
        at: Timestamp,
        entry: &Ulid,
        retired_reason: &str,
        reason: &str,
        by: &Actor,
    ) -> Result<(), StoreError> {
        self.move_state(
            at,
            entry,
            by,
            &Move {
                from: &[State::Retired],
                to: State::Active,
                kind: FactEventType::EntryAccepted,
                set: ", retired_reason = NULL, replaced_by = NULL",
                note: &[
                    ("from", State::Retired.as_str()),
                    ("retired_reason", retired_reason),
                    ("reason", reason),
                ],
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
                note: &[],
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
        self.purged.set(true);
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
                note: &[],
            },
            &[&kind.as_str(), &role_text, &reason],
        )
    }

    /// Stores one check of revision `n`, as `entry.checked`. A purged entry
    /// takes no check, so a check that ends after the purge cannot store
    /// its output back.
    pub fn add_check(&self, at: Timestamp, check: &NewCheck) -> Result<Ulid, StoreError> {
        let shown = self.shown(&check.entry)?;
        let state: String = self.conn.query_row(
            "SELECT state FROM entries WHERE ulid = ?1",
            [check.entry.to_string()],
            |r| r.get(0),
        )?;
        if state == State::Purged.as_str() {
            return Err(StoreError::Constraint(format!(
                "entry {shown} is purged and takes no check"
            )));
        }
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
