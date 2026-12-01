//! The facts step of `reopen --restore` (ADR 0065): the team entries in
//! `facts.db` that the team's close retired become active again.
//!
//! Never: stop a restore because the fact store is missing or fails; make
//! active an entry a person retired, which close did not.

use teamwire_core::{Timestamp, Ulid};
use teamwire_facts::FactsEnv;

use crate::restore::RestoreEnv;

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
    (team, closing_since): Retired<'_>,
    now: Timestamp,
    warnings: &mut Vec<String>,
) -> String {
    let Some(since) = closing_since else {
        warnings.push(NO_CLOSE_TIME.to_owned());
        return "facts: none made active again".to_owned();
    };
    match teamwire_facts::reactivate_team_entries(facts, team, since, now) {
        Ok(0) => "facts: no team entry that close retired".to_owned(),
        Ok(n) => format!("facts: {n} team entries that close retired are active again"),
        Err(e) => {
            warnings.push(format!(
                "the fact store could not be written ({e}); the team's retired facts stay retired"
            ));
            "facts: none made active again".to_owned()
        }
    }
}

const NO_CLOSE_TIME: &str =
    "the team's database records no team.closing event, so its retired facts stay retired";
