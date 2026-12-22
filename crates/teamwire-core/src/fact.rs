//! The fact sheet's types (ADR 0063): an entry is a graded `fact` or a dated
//! `decision`, in a `team`, `repository` or `machine` scope, with every
//! revision and every re-check kept. The rule for who may write is in
//! `rules`, the rule for what a viewer sees in `view`, the text caps in
//! `text`. Status needs git, so the `teamwire-facts` service works it out.

mod rules;
mod text;
mod view;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::names::{Role, TeamName, Ulid};
use crate::spec::TicketRef;
use crate::strings::string_enum;
use crate::timestamp::Timestamp;
use crate::who::Actor;

pub use rules::{FactRefusal, Seat, WriteOp, add_state, may_change};
pub use text::{
    KEY_MAX, OUTPUT_MAX, TEXT_MAX, check_key, clean_field, clean_output, clean_reason, clean_text,
    parse_cite,
};
pub use view::view;

string_enum! {
    pub enum Kind {
        Fact => "fact",
        Decision => "decision",
    }
}

string_enum! {
    pub enum Scope {
        /// One team's working memory; close retires it.
        Team => "team",
        /// One repository, keyed by the real path of its git common directory.
        Repository => "repository",
        /// This machine and its tools.
        Machine => "machine",
    }
}

string_enum! {
    /// How a fact's revision is backed. `checked` is never written: an entry
    /// shows it when its newest check passed at or after its newest revision.
    pub enum Grade {
        Observed => "observed",
        Read => "read",
        Reported => "reported",
        Checked => "checked",
    }
}

string_enum! {
    /// The stored state of an entry. Only these change by a write.
    pub enum State {
        Active => "active",
        Proposed => "proposed",
        Retired => "retired",
        Rejected => "rejected",
        Purged => "purged",
    }
}

string_enum! {
    /// What a reader is told about an entry, worked out at every read and
    /// never stored (ADR 0063 decision 4).
    pub enum Status {
        Current => "current",
        Suspect => "suspect",
        Contradicted => "contradicted",
        Old => "old",
        Proposed => "proposed",
        Retired => "retired",
        Rejected => "rejected",
        Purged => "purged",
    }
}

string_enum! {
    /// The event types of `facts.db`. They are not `EventType`s: a team's
    /// `events` table and the dashboard's list do not hold them.
    pub enum FactEventType {
        EntryAdded => "entry.added",
        EntryRevised => "entry.revised",
        EntryRetired => "entry.retired",
        EntryAccepted => "entry.accepted",
        EntryRejected => "entry.rejected",
        EntryPurged => "entry.purged",
        EntryChecked => "entry.checked",
        EntryRefused => "entry.refused",
    }
}

string_enum! {
    /// Who wrote a revision or ran a check, as its own column, so that a
    /// member's role can never read as the user or the lead.
    pub enum AuthorKind {
        User => "user",
        Lead => "lead",
        Member => "member",
    }
}

string_enum! {
    /// Who made a decision. Only the user and the lead decide.
    pub enum DecidedBy {
        User => "user",
        Lead => "lead",
    }
}

/// How many days an unanchored fact stays `current` with no new revision
/// and no passing check.
pub const OLD_AFTER_DAYS: u64 = 30;

/// The display id of the `n`th entry: `f` and at least three digits.
pub fn display_id(n: u64) -> String {
    format!("f{n:03}")
}

/// The number in a display id, or `None` when `text` is not one.
pub fn parse_display_id(text: &str) -> Option<u64> {
    let digits = text.strip_prefix('f')?;
    if digits.len() < 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// An actor as two columns. `None` for a sender in another team, which a
/// proof never yields.
pub fn author_of(actor: &Actor) -> Option<(AuthorKind, Option<Role>)> {
    match actor {
        Actor::User => Some((AuthorKind::User, None)),
        Actor::Lead => Some((AuthorKind::Lead, None)),
        Actor::Member(role) => Some((AuthorKind::Member, Some(role.clone()))),
        Actor::Relay | Actor::Other(_) => None,
    }
}

/// The two columns back as an actor. A member with no role is `None`.
pub fn actor_of(kind: AuthorKind, role: Option<&Role>) -> Option<Actor> {
    match (kind, role) {
        (AuthorKind::User, _) => Some(Actor::User),
        (AuthorKind::Lead, _) => Some(Actor::Lead),
        (AuthorKind::Member, Some(role)) => Some(Actor::Member(role.clone())),
        (AuthorKind::Member, None) => None,
    }
}

/// The evidence a writer gives (ADR 0063 decision 3), stored as JSON. Which
/// fields a grade needs is checked by the service, which runs git.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FactEvidence {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// `path:line` citations of a `read` fact.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<DecidedBy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_on: Option<String>,
}

/// A repository file a fact depends on, with its blob id when it was
/// written. The status compares the blob at the reader's commit with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub path: String,
    pub blob: String,
    pub commit: String,
}

/// One revision of an entry. An update writes a new one with every field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub n: u32,
    pub text: String,
    /// `None` for a decision.
    pub grade: Option<Grade>,
    pub evidence: FactEvidence,
    pub recheck: Option<String>,
    pub author_kind: AuthorKind,
    /// Set only for a member.
    pub author_role: Option<Role>,
    pub author_team_ulid: Option<Ulid>,
    /// The member's generation when it wrote; `None` for the user and the lead.
    pub author_generation: Option<u32>,
    pub written_at: Timestamp,
    pub anchors: Vec<Anchor>,
}

impl Revision {
    pub fn author(&self) -> Option<Actor> {
        actor_of(self.author_kind, self.author_role.as_ref())
    }
}

/// One run of a fact's `recheck`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub ulid: Ulid,
    /// The revision it checked.
    pub n: u32,
    /// HEAD of the directory it ran in, when that is a git checkout.
    pub commit_sha: Option<String>,
    pub exit_code: i32,
    pub seconds: u64,
    /// The last 400 characters, as one line.
    pub output: String,
    /// Each anchored path and its blob at `commit_sha`.
    pub anchor_blobs: BTreeMap<String, String>,
    pub run_by_kind: AuthorKind,
    pub run_by_role: Option<Role>,
    pub run_by_team_ulid: Option<Ulid>,
    pub at: Timestamp,
}

impl Check {
    pub fn passed(&self) -> bool {
        self.exit_code == 0
    }
}

/// Who purged an entry, when and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Purge {
    pub by_kind: AuthorKind,
    pub by_role: Option<Role>,
    pub at: Timestamp,
    pub reason: String,
}

/// One entry with its whole history: revisions by `n`, checks by time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub ulid: Ulid,
    pub display_id: String,
    pub kind: Kind,
    pub scope: Scope,
    pub repo_key: Option<String>,
    pub repo_root: Option<PathBuf>,
    /// The team of the first revision's writer, or the team the user named.
    pub team_ulid: Option<Ulid>,
    pub team_name: Option<TeamName>,
    /// The refs of that team when the entry was added.
    pub refs: Vec<TicketRef>,
    pub state: State,
    pub client_key: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub retired_reason: Option<String>,
    pub replaced_by: Option<String>,
    pub purge: Option<Purge>,
    pub revisions: Vec<Revision>,
    pub checks: Vec<Check>,
}

impl Entry {
    pub fn first(&self) -> Option<&Revision> {
        self.revisions.first()
    }

    pub fn newest(&self) -> Option<&Revision> {
        self.revisions.last()
    }

    /// The newest check of the newest revision that ran at or after it was
    /// written: the one time rule for checks (ADR 0063 decision 4). A check
    /// of an older revision that finished later never counts for the newest.
    pub fn check_of_newest(&self) -> Option<&Check> {
        let newest = self.newest()?;
        self.checks
            .iter()
            .rev()
            .find(|c| c.n == newest.n && c.at >= newest.written_at)
    }

    /// The newest passing check, of any revision.
    pub fn newest_passing_check(&self) -> Option<&Check> {
        self.checks.iter().rev().find(|c| c.passed())
    }

    /// The anchors a status compares: the newest revision's paths, each
    /// with the blob the newest passing check of that revision saw, when it
    /// ran at or after the revision. A path the check could not read keeps
    /// the revision's blob, so a git error never drops an anchor.
    pub fn live_anchors(&self) -> BTreeMap<String, String> {
        let Some(newest) = self.newest() else {
            return BTreeMap::new();
        };
        let check = self
            .checks
            .iter()
            .rev()
            .find(|c| c.passed() && c.n == newest.n && c.at >= newest.written_at);
        newest
            .anchors
            .iter()
            .map(|a| {
                let blob = check
                    .and_then(|c| c.anchor_blobs.get(&a.path))
                    .unwrap_or(&a.blob);
                (a.path.clone(), blob.clone())
            })
            .collect()
    }

    /// The grade shown: `checked` when the newest check passed at or after
    /// the newest revision, else the newest revision's own.
    pub fn shown_grade(&self) -> Option<Grade> {
        let newest = self.newest()?;
        newest.grade?;
        match self.check_of_newest() {
            Some(check) if check.passed() => Some(Grade::Checked),
            _ => newest.grade,
        }
    }

    /// Whether `actor` of team `team` wrote the first revision.
    pub fn first_written_by(&self, actor: &Actor, team: Option<&Ulid>) -> bool {
        self.first().is_some_and(|first| {
            first.author().as_ref() == Some(actor)
                && (first.author_kind != AuthorKind::Member
                    || first.author_team_ulid.as_ref() == team)
        })
    }
}

#[cfg(test)]
mod tests;
