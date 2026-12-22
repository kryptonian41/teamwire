//! Asks (ADR 0071): a question the lead has for the human user, stored in the
//! team's own database until somebody answers or withdraws it.

use serde::{Deserialize, Serialize};

use crate::names::{DisplayId, SessionId, Ulid};
use crate::strings::string_enum;
use crate::timestamp::Timestamp;

string_enum! {
    /// `answered` and `withdrawn` are final.
    pub enum AskState {
        Open => "open",
        Answered => "answered",
        Withdrawn => "withdrawn",
    }
}

string_enum! {
    /// Who brought the user's answer: the user itself, proven by the user key;
    /// the team's lead, which heard it in its own chat; or a manager session
    /// that relays it.
    pub enum AnsweredBy {
        User => "user",
        Lead => "lead",
        Manager => "manager",
    }
}

/// The longest texts of an ask and of its answer, in characters.
pub const ASK_TEXT_MAX: usize = 800;
pub const ASK_NOTE_MAX: usize = 300;
pub const ANSWER_MAX: usize = 2000;

/// How the message that carries an answer to the lead begins; the ask's id
/// follows. The lead's hooks know an answer by it and by its sender.
pub const ANSWER_PREFIX: &str = "ANSWER to ";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    pub ulid: Ulid,
    /// `a001`, `a002`, ... within the team.
    pub display_id: DisplayId,
    pub text: String,
    /// What the lead recommends.
    pub recommend: String,
    /// What waits for the answer.
    pub blocks: String,
    /// A pull request or a report the user can open.
    pub link: Option<String>,
    pub asked_at: Timestamp,
    pub state: AskState,
    /// The user's words, or why the ask was withdrawn.
    pub answer: Option<String>,
    pub closed_at: Option<Timestamp>,
    /// Set on an answered ask only.
    pub answered_by: Option<AnsweredBy>,
    /// The harness session of a manager that relayed the answer.
    pub answer_session: Option<SessionId>,
}
