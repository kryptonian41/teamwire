//! `reopen --restore` (ADR 0065): a closed team becomes open again. The
//! state change, its `team.restored` event and the new lead are one write,
//! so a restore that stops before it leaves the team closed, and one that
//! stops after it leaves the team open with its new lead.
//!
//! Never: restore a team that is not `closed`; resume the old lead.

use std::path::Path;

use serde_json::Value;
use teamwire_core::{EventType, SessionId, SessionKind, Timestamp};

use crate::error::StoreError;
use crate::tx::Tx;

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
