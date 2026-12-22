//! `teamwire ask`: the lead stores a question for the user, or withdraws one
//! (ADR 0071).

use std::process::ExitCode;

use teamwire_core::{Actor, DisplayId, Refusal, TeamName};
use teamwire_msg::{AskError, SendError, prove_actor_logged, withdraw};
use teamwire_store::{Ctx, NewAsk};

use crate::cmd::send::error_code;
use crate::cmd::shared::{REFUSED, caller_env, fail, refuse_any_member, say, with_ctx};
use crate::wiring::Wiring;
use crate::{AskArgs, Global, USAGE};

/// The exit code of a failed ask or answer.
pub(crate) fn ask_error_code(e: &AskError) -> u8 {
    match e {
        AskError::Unknown(_) | AskError::Closed(_) => REFUSED,
        AskError::Invalid(_) => USAGE,
        AskError::Send(e) => error_code(e),
    }
}

pub(crate) fn run(args: &AskArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let team = match TeamName::parse(&args.team) {
        Ok(team) => team,
        Err(e) => return fail("ask", &e.to_string(), USAGE),
    };
    let withdrawn = match args.withdraw.as_deref().map(DisplayId::parse).transpose() {
        Ok(id) => id,
        Err(e) => return fail("ask", &e.to_string(), USAGE),
    };
    if let Some(code) = refuse_any_member("ask") {
        return code;
    }
    let done = with_ctx(global, wiring, &team, "ask", |ctx| {
        prove_the_lead(ctx)?;
        if let Some(id) = &withdrawn {
            withdraw(ctx, id, args.reason.as_deref().unwrap_or_default())?;
            return Ok(format!("{id} withdrawn\n"));
        }
        let text = |t: &Option<String>| t.clone().unwrap_or_default();
        let new = NewAsk {
            text: text(&args.text),
            recommend: text(&args.recommend),
            blocks: text(&args.blocks),
            link: args.link.clone(),
        };
        let ask = teamwire_msg::ask(ctx, &new)?;
        Ok(format!("{}\n", ask.display_id))
    });
    match done {
        Err(code) => code,
        Ok(Err(e)) => fail("ask", &AskError::to_string(&e), ask_error_code(&e)),
        Ok(Ok(text)) => {
            say(&text);
            ExitCode::SUCCESS
        }
    }
}

pub(crate) fn prove_the_lead(ctx: &mut Ctx<'_>) -> Result<(), AskError> {
    match prove_actor_logged(ctx, &caller_env(Some("lead".to_owned()))) {
        Ok(Actor::Lead) => Ok(()),
        Ok(_) => Err(SendError::Refused(Refusal::Identity).into()),
        Err(refusal) => Err(SendError::Refused(refusal).into()),
    }
}
