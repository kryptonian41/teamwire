//! `teamwire answer`: the user's answer to one ask, given by the user, by the
//! team's lead or by a manager session (ADR 0071).

use std::process::ExitCode;

use teamwire_core::{AnsweredBy, DisplayId, Refusal, TeamName};
use teamwire_msg::{AskError, CallerEnv, SendError, answer, prove_answerer, record_refusal};

use crate::cmd::ask::ask_error_code;
use crate::cmd::send::{exit_of, print_report};
use crate::cmd::shared::{caller_env, claims_member, fail, say, warn, with_ctx};
use crate::wiring::Wiring;
use crate::{AnswerArgs, Global, USAGE};

pub(crate) fn run(args: &AnswerArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let AnswerArgs { team, id, text } = args;
    let team = match TeamName::parse(team) {
        Ok(team) => team,
        Err(e) => return fail("answer", &e.to_string(), USAGE),
    };
    let id = match DisplayId::parse(id) {
        Ok(id) => id,
        Err(e) => return fail("answer", &e.to_string(), USAGE),
    };
    let caller = caller_env(None);
    let done = with_ctx(global, wiring, &team, "answer", |ctx| {
        let who = prove_answerer(ctx, &caller).map_err(|refusal| {
            record_refusal(ctx, None, &refusal, None, &[]);
            SendError::Refused(refusal)
        })?;
        answer(ctx, &who, &id, text)
    });
    let report = match done {
        Err(code) => return code,
        Ok(Err(e)) => {
            let code = fail("answer", &e.to_string(), ask_error_code(&e));
            if matches!(e, AskError::Send(SendError::Refused(Refusal::Identity))) {
                warn(&format!(
                    "{}. {id} is not answered, and the lead has not seen this answer. Do not retry from here: the user can give the answer in the lead's own chat",
                    why_refused(&caller)
                ));
            }
            return code;
        }
        Ok(Ok(report)) => report,
    };
    let by = match report.by {
        AnsweredBy::User => "the user",
        AnsweredBy::Lead => "the lead, in the user's words",
        AnsweredBy::Manager => "a manager session, in the user's words",
    };
    say(&format!("{id} answered by {by}\n"));
    // The answer is stored either way. A line that did not reach the lead's
    // pane is listed by the lead's hook, and the exit code says so.
    report.sent.map_or(ExitCode::SUCCESS, |sent| {
        print_report(&team, &sent);
        let code = exit_of(&sent);
        if code != 0 {
            warn(&format!(
                "the answer is stored; do not answer again. The lead's hook lists {} at the lead's next tool call",
                sent.display_id
            ));
        }
        ExitCode::from(code)
    })
}

/// Why `prove_answerer` refused `caller`, in its order.
fn why_refused(caller: &CallerEnv) -> &'static str {
    if claims_member(caller) {
        "this is a team member's session, and a member never answers for the user"
    } else if caller.user_key.is_some() {
        "TEAMWIRE_USER_KEY does not hold the user's key"
    } else {
        "no harness session id reached this command, so nothing shows who relays the answer"
    }
}
