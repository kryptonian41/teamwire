//! Progress updates (ADR 0072): the lead's saved words on where the work
//! stands. Nothing is sent to anyone.

use teamwire_core::{PROGRESS_MAX, Refusal};
use teamwire_store::{Ctx, NewProgress};

use crate::SendError;
use crate::ask::{AskError, checked};

/// What the lead gave on the command line. Without a goal, the last one holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressInput {
    pub goal: Option<String>,
    pub now: String,
    pub changed: String,
    pub next: String,
}

/// Stores one update. The caller proved the lead. The goal is carried over
/// inside the write, so two saves at once cannot lose a new goal.
pub fn save_progress(ctx: &mut Ctx<'_>, input: &ProgressInput) -> Result<(), AskError> {
    let field = |what: &str, text: &str| checked(what, text, PROGRESS_MAX);
    let goal = input
        .goal
        .as_deref()
        .map(|g| field("--goal", g))
        .transpose()?;
    let now = field("--now", &input.now)?;
    let changed = field("--changed", &input.changed)?;
    let next = field("--next", &input.next)?;
    let at = ctx.clock.now();
    let saved = ctx.store.write(|tx| {
        // Every row, so that a damaged newest one does not hide the last goal.
        let saved = tx.reader().progress(u32::MAX)?;
        let last = saved.items.into_iter().next();
        let Some(goal) = goal.or(last.map(|p| p.goal)) else {
            return Ok(None);
        };
        let new = NewProgress {
            goal,
            now,
            changed,
            next,
        };
        tx.save_progress(at, &new).map(Some)
    })?;
    match saved {
        Some(true) => Ok(()),
        Some(false) => Err(SendError::Refused(Refusal::TeamClosed).into()),
        None => Err(AskError::Invalid(
            "--goal is needed: this team has no saved goal".to_owned(),
        )),
    }
}
