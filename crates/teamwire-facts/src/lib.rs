//! The fact sheet's service (ADR 0063): writes with their evidence checked
//! in git, `status_at` worked out at every read, re-checks, launch's pointer
//! counts, and close's export and retire. The CLI, the MCP tools, launch and
//! close all call it.
//!
//! Never: run git or a recheck while `facts.db` is open for writing; hold
//! `team.db` and `facts.db` write locks at once (ADR 0016); store a status;
//! show a viewer an entry `teamwire_core::fact::view` hides; create
//! `facts.db` from a read.
//!
//! Invariants: every git call goes through `Platform::run` with a 10 s
//! bound; a refused write stores only its `entry.refused` event; event data
//! never holds an entry's text, evidence, recheck or output.

mod check;
mod evidence;
mod git;
mod read;
mod state;
mod status;
mod team;
mod write;

use std::path::{Path, PathBuf};

use teamwire_core::fact::{FactRefusal, Seat};
use teamwire_core::{
    Actor, Clock, Member, Platform, TeamName, TeamState, TicketRef, Timestamp, Ulid,
};
use teamwire_store::{Store, StoreError, TeamRow, newest_archive};
use thiserror::Error;

pub use check::{CheckLine, CheckOutcome, CheckReport, CheckRequest, Select, check};
pub use git::RepoAt;
pub use read::{DEFAULT_LIMIT, ListQuery, ListView, Listed, Sheet, list, show};
pub use state::{accept, purge, reject, retire};
pub use status::{ReadAt, StatusOf, StatusReader, status_with};
pub use team::{
    PointerCounts, export_team, pointer_counts, proposals_of_team, reactivate_team_entries,
    retire_team_entries, team_entries_to_reactivate, team_entries_to_retire, touches_any,
};
pub use write::{AddRequest, EntryChange, WriteReport, add, record_invalid, update};

/// What every service call takes: where the state lives, how to run git,
/// and the time.
#[derive(Clone, Copy)]
pub struct FactsEnv<'a> {
    pub home: &'a Path,
    pub platform: &'a dyn Platform,
    pub clock: &'a dyn Clock,
}

impl std::fmt::Debug for FactsEnv<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FactsEnv")
            .field("home", &self.home)
            .finish_non_exhaustive()
    }
}

/// The caller's team, read from its own `team.db` in its own read
/// transaction just before a fact write (ADR 0016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamInfo {
    pub ulid: Ulid,
    pub name: TeamName,
    pub state: TeamState,
    pub created_at: Timestamp,
    pub refs: Vec<TicketRef>,
}

impl TeamInfo {
    /// Team `name` from its running store, else from its newest archive,
    /// each opened read-only in its own read transaction. `Ok(None)` when
    /// neither exists or neither holds a team row.
    pub fn find(home: &Path, name: &TeamName) -> Result<Option<Self>, StoreError> {
        let store = match Store::open_read_only(home, name) {
            Ok(store) => store,
            Err(StoreError::NoDatabase { .. }) => {
                let mut errors = Vec::new();
                let Some(db) = newest_archive(home, name, &mut errors) else {
                    return Ok(None);
                };
                Store::open_read_only_at(&db.path)?
            }
            Err(e) => return Err(e),
        };
        store.read(|tx| Ok(tx.team()?.map(|row| Self::from(&row))))
    }
}

impl From<&TeamRow> for TeamInfo {
    fn from(row: &TeamRow) -> Self {
        Self {
            ulid: row.ulid,
            name: row.name.clone(),
            state: row.state,
            created_at: row.created_at,
            refs: row.refs.clone(),
        }
    }
}

/// Who calls, with what the rules need: the member row as it is now, the
/// team, and the directory whose repository is the caller's.
#[derive(Debug, Clone)]
pub enum Caller {
    /// The CLI or the facts-only server with no member identity.
    Shell {
        team: Option<TeamInfo>,
        dir: Option<PathBuf>,
    },
    /// The lead's tool.
    Lead {
        team: TeamInfo,
        dir: Option<PathBuf>,
    },
    /// A member proven by its token.
    Member { member: Box<Member>, team: TeamInfo },
}

impl Caller {
    pub fn seat(&self) -> Seat<'_> {
        match self {
            Self::Shell { .. } => Seat::Shell,
            Self::Lead { .. } => Seat::Lead,
            Self::Member { member, team } => Seat::Member {
                member,
                team: &team.ulid,
                team_created_at: team.created_at,
            },
        }
    }

    pub fn actor(&self) -> Actor {
        self.seat().actor()
    }

    pub fn team(&self) -> Option<&TeamInfo> {
        match self {
            Self::Shell { team, .. } => team.as_ref(),
            Self::Lead { team, .. } | Self::Member { team, .. } => Some(team),
        }
    }

    /// The directory git runs in for this caller: a member's `cwd`, else
    /// the directory the caller named or works in.
    pub fn dir(&self) -> Option<&Path> {
        match self {
            Self::Shell { dir, .. } | Self::Lead { dir, .. } => dir.as_deref(),
            Self::Member { member, .. } => Some(&member.cwd),
        }
    }

    /// The member's generation, recorded on each revision it writes.
    fn generation(&self) -> Option<u32> {
        match self {
            Self::Member { member, .. } => Some(member.generation),
            Self::Shell { .. } | Self::Lead { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FactError {
    /// A refusal from the rules, the text caps or the evidence check. Its
    /// `entry.refused` event is stored.
    #[error("{code}: {0}", code = .0.code())]
    Refused(FactRefusal),
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl From<FactRefusal> for FactError {
    fn from(refusal: FactRefusal) -> Self {
        Self::Refused(refusal)
    }
}

impl FactError {
    /// The code `docs/api/mcp.md` lists for this failure.
    pub fn code(&self) -> String {
        match self {
            Self::Refused(r) => r.code().to_owned(),
            Self::Store(e) => format!("store.{}", e.code()),
        }
    }
}
