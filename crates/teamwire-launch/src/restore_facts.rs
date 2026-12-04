//! The facts step of `reopen --restore` (ADR 0065): the team entries in
//! `facts.db` that the team's close retired become active again.
//!
//! Never: stop a restore because the fact store is missing or fails; make
//! active an entry a person retired, which close did not.

use teamwire_core::{EventType, Timestamp, Ulid};
use teamwire_facts::FactsEnv;
use teamwire_store::{Ctx, TeamRow};

use crate::restore::RestoreEnv;

/// The events that open or close a team. The newest of them says whether
/// the team was last restored.
const LIFECYCLE: [EventType; 4] = [
    EventType::TeamCreated,
    EventType::TeamClosing,
    EventType::TeamClosed,
    EventType::TeamRestored,
];

/// The team's ulid, and when its close began: close retired the team's
/// entries at or after that time.
pub(crate) type Retired<'a> = (&'a Ulid, Option<Timestamp>);

pub(crate) fn facts_env<'a>(env: &RestoreEnv<'a>) -> FactsEnv<'a> {
    FactsEnv {
        home: env.home,
        platform: env.platform,
        clock: env.clock,
    }
}

/// The facts line of a dry run: the entries restore would make active.
pub(crate) fn facts_plan(
    facts: &FactsEnv<'_>,
    (team, closing_since): Retired<'_>,
    warnings: &mut Vec<String>,
) -> String {
    let Some(since) = closing_since else {
        warnings.push(NO_CLOSE_TIME.to_owned());
        return "facts: none to make active again".to_owned();
    };
    if no_fact_store(facts, warnings) {
        return "facts: none to make active again".to_owned();
    }
    match teamwire_facts::team_entries_to_reactivate(facts, team, since) {
        Ok(ids) if ids.is_empty() => "facts: no team entry that close retired".to_owned(),
        Ok(ids) => format!("facts: would make active again {}", ids.join(", ")),
        Err(e) => {
            warnings.push(format!("the fact store cannot be read ({e})"));
            "facts: unknown".to_owned()
        }
    }
}

/// Makes the team entries its close retired active again. A fact store that
/// is missing or fails never stops the restore.
pub(crate) fn reactivate_facts(
    facts: &FactsEnv<'_>,
    retired: Retired<'_>,
    now: Timestamp,
    warnings: &mut Vec<String>,
) -> String {
    if no_fact_store(facts, warnings) {
        return "facts: none made active again".to_owned();
    }
    match reactivate(facts, retired, now, warnings) {
        Some(0) => "facts: no team entry that close retired".to_owned(),
        Some(n) => made_active(n),
        None => "facts: none made active again".to_owned(),
    }
}

/// Plain reopen of a team whose newest lifecycle event is `team.restored`
/// runs the facts step again, so a step that failed or was cut short during
/// the restore finishes later; a second run changes nothing. Returns a line
/// when it made an entry active.
pub(crate) fn reactivate_after_restore(
    ctx: &Ctx<'_>,
    team: &TeamRow,
    warnings: &mut Vec<String>,
) -> Option<String> {
    let newest = ctx.store.read(|tx| {
        let restored = tx
            .latest_of_kinds(None, &LIFECYCLE)?
            .is_some_and(|e| e.kind == EventType::TeamRestored);
        let since = tx.latest_event(None, EventType::TeamClosing)?;
        Ok(restored.then(|| since.map(|e| e.time)))
    });
    let closing_since = match newest {
        Ok(Some(since)) => since,
        Ok(None) => return None,
        Err(e) => {
            warnings.push(format!(
                "the store could not be read to check the restore's facts step ({e})"
            ));
            return None;
        }
    };
    let facts = FactsEnv {
        home: ctx.home,
        platform: ctx.platform,
        clock: ctx.clock,
    };
    let now = ctx.clock.now();
    match reactivate(&facts, (&team.ulid, closing_since), now, warnings) {
        Some(n) if n > 0 => Some(made_active(n)),
        _ => None,
    }
}

/// The facts step itself: how many entries it made active, or `None` with a
/// warning when it could not run.
fn reactivate(
    facts: &FactsEnv<'_>,
    (team, closing_since): Retired<'_>,
    now: Timestamp,
    warnings: &mut Vec<String>,
) -> Option<usize> {
    let Some(since) = closing_since else {
        warnings.push(NO_CLOSE_TIME.to_owned());
        return None;
    };
    match teamwire_facts::reactivate_team_entries(facts, team, since, now) {
        Ok(n) => Some(n),
        Err(e) => {
            warnings.push(format!(
                "the fact store could not be written ({e}); the team's retired facts stay \
                 retired until the next teamwire reopen of this team"
            ));
            None
        }
    }
}

/// True, with a warning, when there is no fact store: the facts library
/// reads a missing store as one with no entries, which would let restore
/// say that close retired none. Plain reopen's rerun of the step stays
/// quiet, so the warning is not repeated on every reopen.
fn no_fact_store(facts: &FactsEnv<'_>, warnings: &mut Vec<String>) -> bool {
    let path = teamwire_store::facts_path(facts.home);
    if path.is_file() {
        return false;
    }
    warnings.push(format!(
        "there is no fact store at {}, so the team's retired facts cannot be made active again",
        path.display()
    ));
    true
}

fn made_active(n: usize) -> String {
    format!("facts: {n} team entries that close retired are active again")
}

const NO_CLOSE_TIME: &str =
    "the team's database records no team.closing event, so its retired facts stay retired";
