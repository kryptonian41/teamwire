//! The `fact-stale` flag (ADR 0063): a fact of the member's repository, or
//! of its team in that repository, anchors a file the member's branch
//! changed, and the file's blob at HEAD is not the anchored one.
//!
//! Never: open `facts.db` for writing or create it; take a git error for a
//! match (ADR 0045); hold a store transaction across a git call.

use std::collections::BTreeSet;

use teamwire_core::fact::{Entry, Kind, Scope, State};
use teamwire_core::{Actor, Member, Ulid};
use teamwire_store::{Ctx, FactStore};

use crate::VerifyError;
use crate::git::Git;
use crate::inspect::RawFlag;

/// The fact store as one verify run read it, with the team's ULID, which
/// names the team's own entries.
pub(crate) struct FactSheet {
    read: Read,
    team: Option<Ulid>,
}

enum Read {
    Entries(Vec<Entry>),
    Missing,
    Unreadable(String),
}

impl FactSheet {
    /// Reads every entry once, read-only. A missing or unreadable store is
    /// not an error: it raises no flag and gives the run one note.
    pub(crate) fn load(ctx: &Ctx<'_>) -> Result<Self, VerifyError> {
        let team = ctx.store.read(|tx| Ok(tx.team()?.map(|t| t.ulid)))?;
        let read = match FactStore::open_read_only(ctx.home) {
            Ok(None) => Read::Missing,
            Ok(Some(store)) => match store
                .entries()
                .and_then(teamwire_store::Listing::all_or_corrupt)
            {
                Ok(entries) => Read::Entries(entries),
                Err(e) => Read::Unreadable(e.to_string()),
            },
            Err(e) => Read::Unreadable(e.to_string()),
        };
        Ok(Self { read, team })
    }

    /// The one line the verify output gets when no fact was compared.
    pub(crate) fn note(&self) -> Option<String> {
        match &self.read {
            Read::Entries(_) => None,
            Read::Missing => {
                Some("fact-stale: not checked, the fact store does not exist yet".to_owned())
            }
            Read::Unreadable(why) => Some(format!(
                "fact-stale: not checked, the fact store could not be read ({why})"
            )),
        }
    }

    /// One flag per live fact and changed anchor path, for the diff from
    /// `start` to HEAD in the member's checkout. Every git call here runs
    /// only when a fact of this repository exists.
    pub(crate) fn stale_flags(&self, git: &Git<'_>, member: &Member, start: &str) -> Vec<RawFlag> {
        let Read::Entries(entries) = &self.read else {
            return Vec::new();
        };
        if entries.is_empty() {
            return Vec::new();
        }
        let Some(key) = git.common_dir() else {
            return Vec::new();
        };
        let key = key.display().to_string();
        let ours: Vec<&Entry> = entries
            .iter()
            .filter(|e| in_sheet(e, &key, self.team.as_ref()))
            .collect();
        if ours.is_empty() {
            return Vec::new();
        }
        // A failed diff is flagged by the diff rules already.
        let Ok(changed) = git.changed_paths(start) else {
            return Vec::new();
        };
        let changed: BTreeSet<String> = changed
            .into_iter()
            .map(|(_, path)| path)
            .filter(|path| !crate::is_task_file(path))
            .collect();
        let me = Actor::Member(member.role.clone());
        let mut flags = Vec::new();
        for entry in ours {
            for (path, anchored) in entry.live_anchors() {
                if !changed.contains(&path) {
                    continue;
                }
                let what = match git.blob("HEAD", &path) {
                    Ok(Some(now)) if now == anchored => continue,
                    // A check stores a file missing at its commit as "", so a
                    // passing check after the deletion clears the flag.
                    Ok(None) if anchored.is_empty() => continue,
                    Ok(Some(_)) => "which this branch changed".to_owned(),
                    Ok(None) => "which this branch deleted".to_owned(),
                    Err(e) => format!("whose blob at HEAD cannot be read ({e})"),
                };
                let id = &entry.display_id;
                flags.push(RawFlag::about(
                    path.clone(),
                    format!("fact-stale:{id}:{path}"),
                    format!(
                        "fact {id} anchors {path}, {what}: {}",
                        who_clears(entry, &me, self.team.as_ref())
                    ),
                ));
            }
        }
        flags
    }
}

/// A live fact of the repository `key`: a repository fact, or a team fact
/// of `team` written in that repository. Machine facts have no anchors.
fn in_sheet(entry: &Entry, key: &str, team: Option<&Ulid>) -> bool {
    entry.kind == Kind::Fact
        && matches!(entry.state, State::Active | State::Proposed)
        && entry.repo_key.as_deref() == Some(key)
        && match entry.scope {
            Scope::Repository => true,
            Scope::Team => team.is_some() && entry.team_ulid.as_ref() == team,
            Scope::Machine => false,
        }
}

/// Who clears the flag: anyone who may re-check, when the fact has a
/// recheck; else its writer, when that is this member; else the lead.
fn who_clears(entry: &Entry, me: &Actor, team: Option<&Ulid>) -> String {
    let id = &entry.display_id;
    let has_recheck = entry
        .newest()
        .and_then(|r| r.recheck.as_deref())
        .is_some_and(|c| !c.trim().is_empty());
    if has_recheck {
        format!("re-check with teamwire facts check {id}")
    } else if entry.first_written_by(me, team) {
        format!("update or retire {id}")
    } else {
        format!("the lead updates, retires or waives {id}")
    }
}
