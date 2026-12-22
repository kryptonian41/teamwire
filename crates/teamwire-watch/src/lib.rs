//! The watch loop's single poll (WAT-1..WAT-22) and the read-only status
//! view. Both derive each member's state the same way, with two intended
//! differences: status reads an idle `"dispatch": false` member `quiet` at
//! once (WAT-3), and status ages are wall time, since only a running watch
//! measures the machine's sleeps.
//!
//! Never: call a writing host method; print more than one line per poll;
//! announce the same key twice (a restarted watch says `WATCHING` again,
//! and `TEAM-COMPLETE` again for a finished team); print `TEAM-COMPLETE`
//! in the line that said `WATCHING`, unless the watch polls once (WAT-20);
//! write anything from `status` (WAT-11).
//!
//! Invariants: an announcement is stored before it is printed, with its
//! generation or episode in its key; a line carries the poll's UTC time;
//! `TEAM-COMPLETE` comes once per watch, when nothing is left to watch.

mod afk;
mod apply;
mod context;
mod dialog;
mod lease;
mod memory;
mod observe;
mod plan;
mod poll;
mod snapshot;
mod status;
mod text;
mod tool;

use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use teamwire_core::{
    Actor, DeliveryState, DisplayId, Liveness, MessageType, Pid, Progress, Recipient, ReportState,
    Role, SessionId, TeamName, TeamState, TicketRef, Timestamp,
};

pub use lease::{WatchError, start, stop};
pub use memory::{WatchEnd, WatchMemory};
pub use poll::poll;

/// A delivery handed to the host and still not acknowledged after this long
/// counts as unread (ADR 0003 point 10).
pub const UNREAD_AFTER: Duration = Duration::from_secs(600);
/// The watch tells the lead about a question still unanswered after this long.
pub const UNANSWERED_AFTER: Duration = Duration::from_secs(600);

/// The lead as `status` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeadView {
    pub session_id: Option<SessionId>,
    pub liveness: Liveness,
}

/// One member as `status` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberView {
    pub role: Role,
    pub title: String,
    /// `done(<status>)`, `unreported`, `undelivered`, `unconfirmed`,
    /// `died?`, `blocked`, `working`, `quiet`, `late`, `prompted outside
    /// teamwire`, `not started` or `failed to start`.
    pub state: String,
    pub generation: u32,
    pub age_s: u64,
    pub deadline_s: u64,
    /// The teamwire version that started this member, from its
    /// `member.started` event. `None` before it started.
    pub started_by: Option<String>,
    /// True when `started_by` differs from the running teamwire.
    pub older_build: bool,
    /// The delivery state of its newest result.
    pub result: Option<ReportState>,
    pub branch: Option<String>,
    /// With `--role`: the command that resumes this member's session with
    /// its per-run configuration.
    pub resume_command: Option<String>,
    /// The fill of the member's session; `None` when unknown.
    pub context: Option<ContextView>,
    /// With `--role`, for a working member: the tool call its session runs
    /// now. `None` otherwise, or when the harness cannot tell.
    pub current_tool: Option<ToolView>,
}

/// A tool call that started and has no result yet, and how long it has run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolView {
    pub name: String,
    pub started_at: Timestamp,
    /// Whole seconds since `started_at`, by the watch's clock.
    pub seconds: u64,
}

/// How full a member's context window is, and where it hands off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextView {
    pub tokens: u64,
    pub window: u64,
    /// Whole percent of the window, rounded down.
    pub pct: u64,
    /// The token count at which the member is told to hand off.
    pub handoff_at: u64,
}

/// One of the last messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageView {
    pub display_id: DisplayId,
    pub time: Timestamp,
    #[serde(rename = "type")]
    pub kind: MessageType,
    pub from: Actor,
    pub to: Vec<Recipient>,
    pub excerpt: String,
}

/// A delivery that needs attention: `pending` over 60 s, `unconfirmed` or
/// `undelivered`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StuckDelivery {
    pub display_id: DisplayId,
    pub to: Recipient,
    pub state: DeliveryState,
    pub age_s: u64,
}

/// A message held for a member that asked for a handoff: stored, not typed,
/// and waiting for the fresh session or a reprompt (ADR 0043). It is not a
/// delivery that needs attention.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldDelivery {
    pub display_id: DisplayId,
    pub to: Recipient,
}

/// A delivery handed to its recipient's session that nobody acknowledged
/// within `UNREAD_AFTER`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadDelivery {
    pub display_id: DisplayId,
    pub to: Recipient,
    pub age_s: u64,
}

/// A question that no answer points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnansweredQuestion {
    pub display_id: DisplayId,
    pub from: Actor,
    pub to: Vec<Recipient>,
    pub age_s: u64,
}

/// A result the lead has not received.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndeliveredResult {
    pub role: Role,
    pub n: u32,
    pub report_state: ReportState,
    pub path: PathBuf,
}

/// Whether a watch is looking after the team.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatchState {
    /// A live process holds the lease and beats recently.
    Running,
    /// A lease row exists, but its process is gone or its heartbeat is old.
    Stale,
    /// No lease row: no watch was started, or it ended.
    #[default]
    None,
}

/// The team's watch as `status` shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchView {
    pub state: WatchState,
    pub pid: Option<Pid>,
    /// Seconds since the last heartbeat.
    pub heartbeat_age_s: Option<u64>,
}

/// The AFK budget and the decisions logged so far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AfkView {
    pub budget_ends_at: Timestamp,
    /// Zero once the budget is spent.
    pub seconds_left: u64,
    pub spent: bool,
    /// The `D<n>` entries in `afk/decisions.md`.
    pub decisions: u32,
}

/// One progress update of the lead, with how far behind it may be (ADR 0072).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressView {
    #[serde(flatten)]
    pub update: Progress,
    pub age_s: u64,
    /// The member results recorded after it was saved.
    pub results_since: u32,
}

/// `teamwire status <team>` and `team_status`. Read-only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusView {
    pub team: Option<TeamName>,
    pub title: Option<String>,
    pub state: Option<TeamState>,
    /// The tickets the team works on; empty when it has none.
    pub refs: Vec<TicketRef>,
    pub lead: Option<LeadView>,
    pub watch: WatchView,
    /// Set only for an AFK team.
    pub afk: Option<AfkView>,
    /// The lead's newest progress update; `None` before the first one, and in
    /// what a member reads.
    pub progress: Option<ProgressView>,
    pub members: Vec<MemberView>,
    /// The last five messages.
    pub messages: Vec<MessageView>,
    pub stuck_deliveries: Vec<StuckDelivery>,
    pub held_deliveries: Vec<HeldDelivery>,
    pub unread_deliveries: Vec<UnreadDelivery>,
    pub unanswered_questions: Vec<UnansweredQuestion>,
    pub undelivered_results: Vec<UndeliveredResult>,
    /// Why part of the view could not be read.
    pub errors: Vec<String>,
}

pub use status::{progress_view, status_with};
