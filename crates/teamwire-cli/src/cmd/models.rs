//! `teamwire models`: the models a harness reaches on this machine, and
//! with `--for <class>` the public evidence and the user's past teams for
//! that task class, side by side and never blended.
//!
//! The evidence is the user's copy at `$TEAMWIRE_HOME/evidence/evidence.json`
//! when it exists, else the copy compiled into the binary, so the command
//! works wherever it is installed (ADR 0067). `cmd/evidence/store.rs` holds
//! that rule; the evidence section names the copy it read. A user copy that
//! is broken stops the command. The past teams come from `outcome_report`,
//! which reads every team and archive under the state directory.
//!
//! Never: write anything, or name one model as the best. The lead chooses.

mod family;
mod view;

use std::process::ExitCode;

use teamwire_core::{Evidence, HarnessId, TaskClass};

use crate::cmd::evidence::store;
use crate::cmd::shared::{REFUSED, fail, home_or_refuse, say};
use crate::wiring::Wiring;
use crate::{Global, ModelsArgs, USAGE};

pub(crate) fn run(args: &ModelsArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let ModelsArgs {
        harness,
        class,
        json,
    } = args;
    let class = match class.as_deref().map(TaskClass::parse) {
        None => None,
        Some(Ok(class)) => Some(class),
        Some(Err(_)) => {
            let names: Vec<&str> = TaskClass::ALL.iter().map(|c| c.as_str()).collect();
            return fail(
                "models",
                &format!(
                    "no task class named {}; the classes are {}",
                    class.as_deref().unwrap_or_default(),
                    names.join(", ")
                ),
                USAGE,
            );
        }
    };
    let id = match harness {
        Some(id) => match HarnessId::parse(id) {
            Ok(id) => id,
            Err(e) => return fail("models", &e.to_string(), USAGE),
        },
        None => wiring.lead_harness.clone(),
    };
    let Ok(adapter) = wiring.registry.harness(&id) else {
        return fail(
            "models",
            &format!(
                "no harness named {id}; the harnesses are {}",
                wiring.registry.harness_ids().join(", ")
            ),
            USAGE,
        );
    };
    let home = match class {
        Some(_) => match home_or_refuse("models", global) {
            Ok(home) => Some(home),
            Err(code) => return code,
        },
        None => None,
    };
    // Without a class nothing shows the evidence, so it is not read.
    let (evidence, origin) = match home.as_deref().map(store::load) {
        None => (
            Evidence {
                as_of: String::new(),
                entries: Vec::new(),
            },
            view::Origin::default(),
        ),
        Some(Ok(loaded)) => {
            let origin = view::Origin {
                source: loaded.source.as_str(),
                path: loaded.source.path().map(|p| p.display().to_string()),
                described: loaded.source.describe(),
            };
            (loaded.evidence, origin)
        }
        Some(Err(e)) => return fail("models", &e.to_string(), REFUSED),
    };
    let outcomes = || {
        home.as_deref()
            .map(teamwire_otel::outcome_report)
            .unwrap_or_default()
    };
    match view::gather(adapter, class, &evidence, &origin, &outcomes) {
        Ok(view) if *json => say(&format!("{}\n", view::json(&view))),
        Ok(view) => say(&view::text(&view)),
        Err(e) => {
            return fail(
                "models",
                &format!("harness {id} could not list its models: {e}"),
                REFUSED,
            );
        }
    }
    ExitCode::SUCCESS
}
