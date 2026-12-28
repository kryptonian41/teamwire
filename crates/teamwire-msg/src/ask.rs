//! Asks (ADR 0071): the lead's questions for the human user. The lead opens
//! and withdraws them; the user, the lead or a manager session answers. An
//! answer that did not come from the lead is a message to the lead, stored in
//! the same transaction as the answer and typed after it.

use teamwire_core::{
    ANSWER_MAX, ANSWER_PREFIX, ASK_NOTE_MAX, ASK_TEXT_MAX, Actor, AnsweredBy, Ask, AskState,
    DisplayId, MessageType, Recipient, Refusal, SendRequest, SessionId, TeamState,
};
use teamwire_store::{Ctx, NewAsk, StoreError};
use thiserror::Error;

use crate::rules::Limits;
use crate::send::{read_team, send_limited, team_name};
use crate::{CallerEnv, SendError, SendReport, prove_actor};

/// Why an ask, an answer or a withdrawal was refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AskError {
    #[error("refused.unknown_ask: this team has no ask {0}")]
    Unknown(DisplayId),
    /// Carries what closed it, so the caller learns the first answer.
    #[error("refused.ask_closed: {}", closed_text(.0))]
    Closed(Box<Ask>),
    #[error("invalid.argument: {0}")]
    Invalid(String),
    #[error(transparent)]
    Send(#[from] SendError),
}

impl From<StoreError> for AskError {
    fn from(e: StoreError) -> Self {
        Self::Send(e.into())
    }
}

fn closed_text(ask: &Ask) -> String {
    format!(
        "{} is already {}: {}",
        ask.display_id,
        ask.state,
        ask.answer.as_deref().unwrap_or_default()
    )
}

/// A caller that may answer, as `prove_answerer` found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answerer {
    User,
    Lead,
    /// A harness session that is no member's and not the team's lead.
    Manager(SessionId),
}

/// What an answer did. `sent` is `None` when the lead itself answered: it has
/// the words already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerReport {
    pub by: AnsweredBy,
    pub sent: Option<SendReport>,
}

/// Proves who may answer. Any member variable refuses. A user key decides
/// alone: a wrong one is refused and never falls back to a manager. The
/// team's lead session is the lead. Any other harness session is a manager,
/// which proves only which session relayed the words: the threat is a
/// confused agent, not a hostile one (ADR 0008). A background session counts,
/// because the harness calls a forked session one while the user types in it,
/// and calls a scripted session interactive (ADR 0073).
pub fn prove_answerer(ctx: &Ctx<'_>, env: &CallerEnv) -> Result<Answerer, Refusal> {
    let token_file = env.token_file.as_deref().is_some_and(|v| !v.is_empty());
    if env.is_member_session() || token_file {
        return Err(Refusal::Identity);
    }
    let claim = |from: &str| CallerEnv {
        from: Some(from.to_owned()),
        ..env.clone()
    };
    if env.user_key.is_some() {
        return prove_actor(ctx, &claim("user")).map(|_| Answerer::User);
    }
    if prove_actor(ctx, &claim("lead")).is_ok() {
        return Ok(Answerer::Lead);
    }
    ctx.registry
        .caller_session(&|name| env.lookup(name))
        .map(|s| Answerer::Manager(s.id))
        .ok_or(Refusal::Identity)
}

/// `text` trimmed, or why it cannot be stored.
pub(crate) fn checked(what: &str, text: &str, max: usize) -> Result<String, AskError> {
    let text = text.trim();
    let got = text.chars().count();
    if text.is_empty() {
        return Err(AskError::Invalid(format!("{what} is empty")));
    }
    if got > max {
        return Err(AskError::Invalid(format!(
            "{what} is {got} characters; the limit is {max}"
        )));
    }
    Ok(text.to_owned())
}

/// Stores the lead's question. The caller proved the lead.
pub fn ask(ctx: &mut Ctx<'_>, new: &NewAsk) -> Result<Ask, AskError> {
    let new = NewAsk {
        text: checked("the question", &new.text, ASK_TEXT_MAX)?,
        recommend: checked("--recommend", &new.recommend, ASK_NOTE_MAX)?,
        blocks: checked("--blocks", &new.blocks, ASK_NOTE_MAX)?,
        link: new
            .link
            .as_deref()
            .map(|l| checked("--link", l, ASK_NOTE_MAX))
            .transpose()?,
    };
    ctx.store
        .write(|tx| tx.open_ask(ctx.clock.now(), &new))?
        .ok_or_else(|| SendError::Refused(Refusal::TeamClosed).into())
}

/// Closes an open ask without an answer. The caller proved the lead.
pub fn withdraw(ctx: &mut Ctx<'_>, id: &DisplayId, reason: &str) -> Result<(), AskError> {
    let reason = checked("--reason", reason, ASK_NOTE_MAX)?;
    open_one(ctx, id)?;
    let done = ctx
        .store
        .write(|tx| tx.withdraw_ask(ctx.clock.now(), id, &reason));
    settled(ctx, id, done.map_err(SendError::from))
}

/// Stores the user's answer to `id`. Unless the lead gave it, the lead gets
/// it as a message in the same transaction, so there is never a stored answer
/// that no message carries.
pub fn answer(
    ctx: &mut Ctx<'_>,
    who: &Answerer,
    id: &DisplayId,
    text: &str,
) -> Result<AnswerReport, AskError> {
    let text = checked("the answer", text, ANSWER_MAX)?;
    let ask = open_one(ctx, id)?;
    let (by, actor, session) = match who {
        Answerer::User => (AnsweredBy::User, Actor::User, None),
        Answerer::Lead => (AnsweredBy::Lead, Actor::Lead, None),
        Answerer::Manager(s) => (AnsweredBy::Manager, Actor::Relay, Some(s)),
    };
    if actor == Actor::Lead {
        let done = ctx
            .store
            .write(|tx| tx.answer_ask(ctx.clock.now(), id, &text, by, session));
        settled(ctx, id, done.map_err(SendError::from))?;
        return Ok(AnswerReport { by, sent: None });
    }
    let now = ctx.clock.now();
    let request = SendRequest {
        team: team_name(ctx)?,
        actor,
        to: vec![Recipient::Lead],
        kind: MessageType::Note,
        body: format!(
            "{ANSWER_PREFIX}{id}: {text}\n\nIt answers this ask only: {}",
            ask.text
        ),
        commit: None,
        re: None,
        // No key: with one, a second answer at the same moment would resume
        // the first message and report success for words nobody stored.
        client_key: None,
    };
    let sent = send_limited(
        ctx,
        request,
        Limits::Skip,
        &|tx| tx.answer_ask(now, id, &text, by, session),
        &mut |_| {},
    );
    settled(ctx, id, sent).map(|sent| AnswerReport {
        by,
        sent: Some(sent),
    })
}

/// The ask, when it is open.
fn open_one(ctx: &Ctx<'_>, id: &DisplayId) -> Result<Ask, AskError> {
    let ask = ctx
        .store
        .read(|tx| tx.ask(id))?
        .ok_or_else(|| AskError::Unknown(id.clone()))?;
    if ask.state == AskState::Open {
        Ok(ask)
    } else {
        Err(AskError::Closed(Box::new(ask)))
    }
}

/// Another command may close the ask, or the team, between the check and the write. The
/// write then fails as a whole, and this names what closed the ask instead of
/// the constraint it broke.
fn settled<T>(ctx: &Ctx<'_>, id: &DisplayId, done: Result<T, SendError>) -> Result<T, AskError> {
    match done {
        Err(SendError::Store(StoreError::Constraint(why))) => {
            if read_team(ctx)?.is_none_or(|t| t.state != TeamState::Open) {
                return Err(SendError::Refused(Refusal::TeamClosed).into());
            }
            open_one(ctx, id)?;
            Err(StoreError::Constraint(why).into())
        }
        other => Ok(other?),
    }
}
