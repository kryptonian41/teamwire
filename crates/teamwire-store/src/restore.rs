//! `reopen --restore` (ADR 0065): a closed team becomes open again. The
//! state change, its `team.restored` event and the new lead are one write,
//! so a restore that stops before it leaves the team closed, and one that
//! stops after it leaves the team open with its new lead.
//!
//! Reopen reads back here what close and launch recorded for a worktree
//! that comes back: the branch tip and any rescue branch, and the setup.
//!
//! Never: restore a team that is not `closed`; resume the old lead.

use std::path::Path;

use serde_json::Value;
use teamwire_core::{EventType, Role, SessionId, SessionKind, Timestamp};

use crate::error::StoreError;
use crate::tx::{ReadTx, Tx};

/// What close recorded about a worktree member's branch when it removed the
/// worktree (ADR 0065).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClosedBranch {
    /// The branch's tip at the close.
    pub tip: Option<String>,
    /// The branch close made to keep commits the member's branch did not
    /// hold, which then hold the member's newest work.
    pub rescue: Option<String>,
}

fn keyed(data: &Value, key: &str, role: &Role) -> Option<String> {
    data.get(key)?
        .get(role.as_str())?
        .as_str()
        .map(str::to_owned)
}

impl ReadTx<'_> {
    /// The newest `remove_worktrees` close step that names `role` in its
    /// `tips` or `rescues`. `None` for a store written before close
    /// recorded them, or a member whose worktree was gone at every close.
    pub fn closed_branch(&self, role: &Role) -> Result<Option<ClosedBranch>, StoreError> {
        let steps = self.events_at(&self.seqs_of(None, &[EventType::CloseStep])?)?;
        Ok(steps
            .iter()
            .rev()
            .filter(|e| e.data.get("step").and_then(Value::as_str) == Some("remove_worktrees"))
            .map(|e| ClosedBranch {
                tip: keyed(&e.data, "tips", role),
                rescue: keyed(&e.data, "rescues", role),
            })
            .find(|b| b.tip.is_some() || b.rescue.is_some()))
    }

    /// The commit `teamwire verify` last checked for `role`, if any.
    pub fn newest_verified_head(&self, role: &Role) -> Result<Option<String>, StoreError> {
        Ok(self
            .verify_records(role)?
            .items
            .last()
            .map(|r| r.record.head_sha.clone()))
    }

    /// The `seq` of the newest `remove_worktrees` close step that ended
    /// `ok`: every worktree of the team was gone after it. `None` when no
    /// close removed the team's worktrees.
    pub fn last_worktree_removal(&self) -> Result<Option<u64>, StoreError> {
        let steps = self.events_at(&self.seqs_of(None, &[EventType::CloseStep])?)?;
        Ok(steps
            .iter()
            .rev()
            .find(|e| {
                e.data.get("step").and_then(Value::as_str) == Some("remove_worktrees")
                    && e.data.get("outcome").and_then(Value::as_str) == Some("ok")
            })
            .map(|e| e.seq))
    }

    /// True when a close removed `role`'s worktree after launch or a reopen
    /// last made it, so a folder at its recorded path now belongs to someone
    /// else, or is what a re-add that stopped left (ADR 0065).
    pub fn worktree_removed_by_close(&self, role: &Role) -> Result<bool, StoreError> {
        let Some(removal) = self.last_worktree_removal()? else {
            return Ok(false);
        };
        let made = self
            .seqs_of(
                Some(role),
                &[EventType::MemberStarted, EventType::MemberWorktreeReadded],
            )?
            .pop();
        Ok(made.is_none_or(|seq| seq < removal))
    }

    /// The setup command `role`'s newest `member.creating` event recorded:
    /// `Some("")` for a member with none, `None` for a store written before
    /// launch recorded it.
    pub fn recorded_setup(&self, role: &Role) -> Result<Option<String>, StoreError> {
        let creating = self.latest_event(Some(role), EventType::MemberCreating)?;
        Ok(creating.and_then(|e| e.data.get("setup")?.as_str().map(str::to_owned)))
    }
}

impl Tx<'_> {
    /// Moves the team from `closed` to `open`, records `team.restored` with
    /// `source` as its data (where the state came from), and records
    /// `lead` as the team's interactive lead through `adopt_lead_in`. The
    /// close lock is clear afterwards, so a later close runs every step and
    /// takes a new archive. False when the team is not `closed`: nothing
    /// changes and no event is written.
    pub fn restore_team(
        &self,
        at: Timestamp,
        source: &Value,
        lead: &SessionId,
        lead_cwd: Option<&Path>,
    ) -> Result<bool, StoreError> {
        let Some(team) = self.reader().team()? else {
            return Err(StoreError::Constraint("no such team".to_owned()));
        };
        let rows = self.connection().execute(
            "UPDATE team SET state = 'open', closing_pid = NULL, closing_pid_started_at = NULL
             WHERE id = 1 AND state = 'closed'",
            [],
        )?;
        if rows == 0 {
            return Ok(false);
        }
        self.record_event(at, EventType::TeamRestored, None, Some(&team.ulid), source)?;
        self.adopt_lead_in(at, lead, SessionKind::Interactive, lead_cwd)?;
        Ok(true)
    }
}
