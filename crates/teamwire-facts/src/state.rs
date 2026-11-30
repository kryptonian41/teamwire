//! The state changes: retire, accept, reject and purge. Each checks the
//! rules first, then writes once; a refusal stores only its event.

use teamwire_core::fact::{
    FactRefusal, State, WriteOp, clean_reason, may_change, parse_display_id,
};
use teamwire_store::FactStore;

use crate::read::Sheet;
use crate::write::{WriteReport, change, report, state_is, team_open};
use crate::{Caller, FactError, FactsEnv};

/// Retires `id` with a reason and, when given, the id that replaced it.
pub fn retire(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
    replaced_by: Option<&str>,
) -> Result<WriteReport, FactError> {
    change(env, caller, "retire", id, |entry| {
        state_is(
            entry,
            &[State::Active, State::Proposed],
            "active or proposed",
        )?;
        may_change(&caller.seat(), WriteOp::Edit, entry)?;
        team_open(caller)?;
        let reason = clean_reason(reason)?;
        if let Some(other) = replaced_by {
            let known = parse_display_id(other).is_some()
                && Sheet::read(env)?
                    .entries
                    .iter()
                    .any(|e| e.display_id == other);
            if !known || other == entry.display_id {
                return Err(FactRefusal::Invalid(format!(
                    "replaced_by {other} names no other entry"
                ))
                .into());
            }
        }
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?
            .write(|tx| tx.retire(at, &entry.ulid, &reason, replaced_by, &actor))?;
        Ok(report(entry, State::Retired, None))
    })
}

/// Moves a proposal to `active`.
pub fn accept(env: &FactsEnv<'_>, caller: &Caller, id: &str) -> Result<WriteReport, FactError> {
    change(env, caller, "accept", id, |entry| {
        may_change(&caller.seat(), WriteOp::Decide, entry)?;
        state_is(entry, &[State::Proposed], "proposed")?;
        team_open(caller)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.accept(at, &entry.ulid, &actor))?;
        Ok(report(entry, State::Active, None))
    })
}

/// Moves a proposal to `rejected` with a reason.
pub fn reject(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
) -> Result<WriteReport, FactError> {
    change(env, caller, "reject", id, |entry| {
        may_change(&caller.seat(), WriteOp::Decide, entry)?;
        state_is(entry, &[State::Proposed], "proposed")?;
        team_open(caller)?;
        let reason = clean_reason(reason)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.reject(at, &entry.ulid, &reason, &actor))?;
        Ok(report(entry, State::Rejected, None))
    })
}

/// Empties every text of `id` and keeps who purged it, when and why.
pub fn purge(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
) -> Result<WriteReport, FactError> {
    change(env, caller, "purge", id, |entry| {
        may_change(&caller.seat(), WriteOp::Purge, entry)?;
        state_is(
            entry,
            &[
                State::Active,
                State::Proposed,
                State::Retired,
                State::Rejected,
            ],
            "not purged",
        )?;
        let reason = clean_reason(reason)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.purge(at, &entry.ulid, &reason, &actor))?;
        Ok(report(entry, State::Purged, None))
    })
}
