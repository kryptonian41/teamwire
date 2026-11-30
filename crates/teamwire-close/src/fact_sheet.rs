//! The fact sheet's part of a whole-team close (ADR 0063): `export_facts`
//! writes the team's entries to `facts.json` in the team directory, so the
//! archive holds them; `retire_team_facts` retires the team's working memory
//! once the team is closed; and undecided proposals are named in a warning.
//! (`facts.rs` beside this file is something else: the member facts close
//! reads.)
//!
//! Never: create `facts.db`; stop a close because the fact store cannot be
//! read or written. Such a step is `ok`, and its detail starts `skipped: `.

use std::path::Path;

use serde_json::Value;
use teamwire_core::Ulid;
use teamwire_facts::FactsEnv;
use teamwire_store::{Ctx, TeamRow};

/// The export's name in the team directory, and so in the archive.
pub(crate) const FACTS_FILE: &str = "facts.json";

fn env<'a>(ctx: &'a Ctx<'_>) -> FactsEnv<'a> {
    FactsEnv {
        home: ctx.home,
        platform: ctx.platform,
        clock: ctx.clock,
    }
}

fn count(value: &Value) -> usize {
    value
        .get("entries")
        .and_then(Value::as_array)
        .map_or(0, Vec::len)
}

/// Writes every entry of `team`, of any scope, to `<team_dir>/facts.json`.
/// No store gives `{"entries": [], "errors": []}`. Returns the step's detail.
pub(crate) fn export(ctx: &Ctx<'_>, team: &Ulid, team_dir: &Path) -> String {
    let value = match teamwire_facts::export_team(&env(ctx), team) {
        Ok(value) => value,
        Err(e) => return format!("skipped: the fact store could not be read ({e})"),
    };
    let text = match serde_json::to_string_pretty(&value) {
        Ok(text) => text + "\n",
        Err(e) => return format!("skipped: the entries could not be written as JSON ({e})"),
    };
    let path = team_dir.join(FACTS_FILE);
    match ctx.platform.write_atomic(&path, text.as_bytes()) {
        Ok(()) => format!(
            "{} fact sheet entries written to {FACTS_FILE}",
            count(&value)
        ),
        Err(e) => format!("skipped: {} could not be written ({e})", path.display()),
    }
}

/// What `export` will write, for the dry run.
pub(crate) fn export_plan(ctx: &Ctx<'_>, team: &Ulid, team_dir: &Path) -> String {
    let path = team_dir.join(FACTS_FILE);
    match teamwire_facts::export_team(&env(ctx), team) {
        Ok(value) => format!(
            "write {} with this team's {} fact sheet entries",
            path.display(),
            count(&value)
        ),
        Err(e) => format!("skip: the fact store cannot be read ({e})"),
    }
}

/// Retires the team's `active` `team` entries with the reason `team
/// closed`. Running it twice changes nothing.
pub(crate) fn retire(ctx: &Ctx<'_>, team: &Ulid) -> String {
    match teamwire_facts::retire_team_entries(&env(ctx), team, ctx.clock.now()) {
        Ok(0) => "no active team entry to retire".to_owned(),
        Ok(n) => format!("{n} team entries retired: team closed"),
        Err(e) => format!("skipped: the fact store could not be written ({e})"),
    }
}

/// What `retire` will do, for the dry run.
pub(crate) fn retire_plan(ctx: &Ctx<'_>, team: &Ulid) -> String {
    match teamwire_facts::team_entries_to_retire(&env(ctx), team) {
        Ok(ids) if ids.is_empty() => "no active team entry to retire".to_owned(),
        Ok(ids) => format!("retire {}: team closed", ids.join(", ")),
        Err(e) => format!("skip: the fact store cannot be read ({e})"),
    }
}

/// The warning for this team's proposals that no lead decided, if any. A
/// store that cannot be read gives none: the export step says why.
pub(crate) fn proposals_warning(ctx: &Ctx<'_>, team: &TeamRow) -> Option<String> {
    let ids = teamwire_facts::proposals_of_team(&env(ctx), &team.ulid).ok()?;
    (!ids.is_empty()).then(|| {
        format!(
            "{} fact proposals from this team are undecided: teamwire facts list --team {} --status proposed",
            ids.len(),
            team.name
        )
    })
}
