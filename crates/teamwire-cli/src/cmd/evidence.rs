//! `teamwire evidence`: the user's own copy of the model evidence, at
//! `$TEAMWIRE_HOME/evidence/`, and the steps that read, check, fetch and
//! replace it (ADR 0067). `teamwire models --for` reads the evidence
//! through `store::load`, so the user's copy wins wherever evidence is shown.
//!
//! Never: fall back without a word to the compiled-in copy when the user's
//! copy is broken, or replace the user's copy without a zip backup first.

mod apply;
pub(crate) mod compare;
pub(crate) mod folder;
pub(crate) mod git;
mod notes;
pub(crate) mod pull;
mod read;
pub(crate) mod refresh;
pub(crate) mod snapshot;
pub(crate) mod store;

use std::io::IsTerminal as _;
use std::process::ExitCode;

use crate::cmd::shared::{home_or_refuse, state_home};
use crate::wiring::{Wiring, evidence_url};
use crate::{EvidenceArgs, EvidenceCommand, Global};

const COMMAND: &str = "evidence";

pub(crate) fn run(args: &EvidenceArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    match &args.command {
        // A named file needs no state directory.
        EvidenceCommand::Check(a) => read::check(state_home(global).as_deref(), a),
        EvidenceCommand::Status => {
            let home = match home_or_refuse(COMMAND, global) {
                Ok(home) => home,
                Err(code) => return code,
            };
            let url = evidence_url(&home, &|key| std::env::var(key).ok());
            read::status(wiring.platform.as_ref(), &home, &url)
        }
        EvidenceCommand::Pull(a) => {
            let home = match home_or_refuse(COMMAND, global) {
                Ok(home) => home,
                Err(code) => return code,
            };
            let url = evidence_url(&home, &|key| std::env::var(key).ok());
            let mut answer = pull::ask_stdin;
            let mut ask = pull::Ask::terminal(&mut answer);
            pull::run(
                wiring.platform.as_ref(),
                &wiring.clock,
                &home,
                &url,
                a,
                &mut ask,
            )
        }
        EvidenceCommand::Refresh(a) => {
            let home = match home_or_refuse(COMMAND, global) {
                Ok(home) => home,
                Err(code) => return code,
            };
            refresh::run(wiring.platform.as_ref(), &wiring.clock, &home, a)
        }
        EvidenceCommand::Apply(a) => {
            let home = match home_or_refuse(COMMAND, global) {
                Ok(home) => home,
                Err(code) => return code,
            };
            let mut answer = pull::ask_stdin;
            let mut ask = apply::Ask {
                terminal: std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
                answer: &mut answer,
            };
            apply::run(wiring.platform.as_ref(), &wiring.clock, &home, a, &mut ask)
        }
    }
}
