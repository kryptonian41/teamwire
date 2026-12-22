//! Progress updates (ADR 0072): what the lead last told the user about where
//! the work stands, and every update before it.

use serde::{Deserialize, Serialize};

use crate::names::Ulid;
use crate::timestamp::Timestamp;

/// The longest text of one field, in characters.
pub const PROGRESS_MAX: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub ulid: Ulid,
    /// The end state the user asked for.
    pub goal: String,
    pub now: String,
    /// Since the update before this one, the lead's own choices too.
    pub changed: String,
    /// What happens without the user. What needs the user is an ask.
    pub next: String,
    pub saved_at: Timestamp,
}
