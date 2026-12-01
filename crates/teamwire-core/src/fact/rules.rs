//! Who may write what (ADR 0063 decision 5). The CLI, the tools and the
//! service ask these two functions; none of them decides on its own.

use std::fmt;

use super::{Entry, Kind, Scope, State};
use crate::member::{Member, MemberKind};
use crate::names::Ulid;
use crate::timestamp::Timestamp;
use crate::who::Actor;

/// Where a writer or reader sits. `Shell` is the CLI or the facts-only
/// server with no member identity: the user, or a lead typing a command.
#[derive(Debug, Clone, Copy)]
pub enum Seat<'a> {
    Shell,
    Lead,
    /// A member, read from its row at the time of the call, so a relaunch
    /// that made it quiet counts at once.
    Member {
        member: &'a Member,
        team: &'a Ulid,
        team_created_at: Timestamp,
    },
}

/// The three kinds of member seat the rules tell apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    /// A non-quiet implementer or investigator.
    Writer,
    Closer,
    /// A reviewer, plan reviewer, reconciler or quiet member.
    Quiet,
}

pub(super) fn class(member: &Member) -> Class {
    if member.kind == MemberKind::Closer {
        Class::Closer
    } else if member.is_quiet() {
        Class::Quiet
    } else {
        Class::Writer
    }
}

impl Seat<'_> {
    /// The actor this seat writes as.
    pub fn actor(&self) -> Actor {
        match self {
            Self::Shell => Actor::User,
            Self::Lead => Actor::Lead,
            Self::Member { member, .. } => Actor::Member(member.role.clone()),
        }
    }

    /// The member's team, for a member seat.
    pub fn team(&self) -> Option<&Ulid> {
        match self {
            Self::Member { team, .. } => Some(team),
            Self::Shell | Self::Lead => None,
        }
    }
}

/// A change to an entry that exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOp {
    /// Update or retire.
    Edit,
    /// Accept or reject a proposal.
    Decide,
    Purge,
    /// Run a recheck; `pinned` is `--pinned-in`.
    Check {
        pinned: bool,
    },
}

/// Why a fact write was refused. `code` is the MCP error code and the code
/// the `entry.refused` event records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactRefusal {
    /// A quiet member writes.
    Quiet,
    /// A member edits an entry whose first revision it did not write.
    Owner,
    /// Only the user or the lead may do this.
    LeadOnly(String),
    Evidence(String),
    Text(String),
    NotFound(String),
    /// The team is closing or closed.
    TeamClosed(String),
    Invalid(String),
}

impl FactRefusal {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Quiet => "refused.fact_quiet",
            Self::Owner => "refused.fact_owner",
            Self::LeadOnly(_) => "refused.fact_lead_only",
            Self::Evidence(_) => "invalid.fact_evidence",
            Self::Text(_) => "invalid.fact_text",
            Self::NotFound(_) => "not_found.fact",
            Self::TeamClosed(_) => "refused.team_closed",
            Self::Invalid(_) => "invalid.argument",
        }
    }
}

impl fmt::Display for FactRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Quiet => f.write_str("a quiet member records no fact"),
            Self::Owner => f.write_str("a member changes only an entry it wrote first"),
            Self::LeadOnly(what)
            | Self::Evidence(what)
            | Self::Text(what)
            | Self::NotFound(what)
            | Self::TeamClosed(what)
            | Self::Invalid(what) => f.write_str(what),
        }
    }
}

impl std::error::Error for FactRefusal {}

/// The state a new entry is stored in, or why the seat may not add it.
pub fn add_state(
    seat: &Seat<'_>,
    kind: Kind,
    scope: Scope,
    propose: bool,
) -> Result<State, FactRefusal> {
    let not_proposer = || FactRefusal::Invalid("only the user proposes with --propose".to_owned());
    match seat {
        Seat::Shell if propose => Ok(State::Proposed),
        Seat::Shell => Ok(State::Active),
        Seat::Lead if propose => Err(not_proposer()),
        Seat::Lead => Ok(State::Active),
        Seat::Member { member, .. } => match class(member) {
            Class::Closer | Class::Quiet => Err(FactRefusal::Quiet),
            Class::Writer if kind == Kind::Decision => Err(FactRefusal::LeadOnly(
                "only the user and the lead record a decision".to_owned(),
            )),
            Class::Writer if propose => Err(not_proposer()),
            Class::Writer if scope == Scope::Team => Ok(State::Active),
            Class::Writer => Ok(State::Proposed),
        },
    }
}

/// Whether the seat may make this change to `entry`. The caller has
/// already checked that the seat may see the entry.
pub fn may_change(seat: &Seat<'_>, op: WriteOp, entry: &Entry) -> Result<(), FactRefusal> {
    let lead_only = |what: &str| Err(FactRefusal::LeadOnly(format!("only {what}")));
    match (seat, op) {
        (Seat::Shell, _) | (Seat::Lead, WriteOp::Edit | WriteOp::Decide) => Ok(()),
        (Seat::Lead, WriteOp::Purge) => lead_only("the user purges, from the CLI"),
        (Seat::Lead, WriteOp::Check { .. }) => Err(FactRefusal::Invalid(
            "the lead's tool runs no command; run teamwire facts check".to_owned(),
        )),
        (Seat::Member { member, team, .. }, op) => match (class(member), op) {
            (Class::Quiet, _) | (Class::Closer, WriteOp::Edit) => Err(FactRefusal::Quiet),
            (Class::Closer, WriteOp::Check { pinned: true })
            | (Class::Writer, WriteOp::Check { pinned: false }) => Ok(()),
            (Class::Writer, WriteOp::Check { pinned: true }) => Err(FactRefusal::Invalid(
                "a member re-checks in its own cwd; only the user and the closer use --pinned-in"
                    .to_owned(),
            )),
            (Class::Closer, WriteOp::Check { pinned: false }) => Err(FactRefusal::Invalid(
                "a closer re-checks with --pinned-in DIR only".to_owned(),
            )),
            (_, WriteOp::Decide) => lead_only("the user and the lead accept or reject"),
            (_, WriteOp::Purge) => lead_only("the user purges, from the CLI"),
            (Class::Writer, WriteOp::Edit) => {
                let me = Actor::Member(member.role.clone());
                if entry.first_written_by(&me, Some(team)) {
                    Ok(())
                } else {
                    Err(FactRefusal::Owner)
                }
            }
        },
    }
}
