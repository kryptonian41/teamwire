//! The writes: add, update, retire, accept, reject and purge. Each one
//! checks the rules, the text and the evidence (running git) first, then
//! opens `facts.db` for one short write. A refusal stores only its
//! `entry.refused` event.

use std::path::Path;

use serde::Serialize;
use teamwire_core::fact::{
    Entry, FactEvidence, FactRefusal, Grade, Kind, Scope, State, WriteOp, add_state, check_key,
    clean_reason, clean_text, may_change, parse_display_id, view,
};
use teamwire_core::{TeamState, Ulid};
use teamwire_store::{Added, FactStore, NewEntry, NewRevision};

use crate::evidence::{self, Claim};
use crate::git::{Git, RepoAt};
use crate::read::Sheet;
use crate::{Caller, FactError, FactsEnv};

/// A new entry, as the CLI's flags or the tool's arguments give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddRequest {
    pub kind: Kind,
    pub scope: Scope,
    pub text: String,
    pub grade: Option<Grade>,
    pub evidence: FactEvidence,
    pub anchors: Vec<String>,
    pub recheck: Option<String>,
    /// Store it `proposed`: the user only.
    pub propose: bool,
    /// An idempotency key: a second add with it returns the first entry.
    pub key: Option<String>,
}

/// An update. Each field left out keeps the newest revision's value; a new
/// grade or evidence replaces both, and the evidence is checked again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryChange {
    pub text: Option<String>,
    pub grade: Option<Grade>,
    pub evidence: Option<FactEvidence>,
    pub anchors: Option<Vec<String>>,
    pub recheck: Option<String>,
}

/// What a write did. Every write's JSON and tool result carries these.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WriteReport {
    pub display_id: String,
    pub ulid: Ulid,
    pub state: State,
    /// True when an add's key matched an earlier entry and nothing was written.
    pub duplicate_of_key: bool,
    /// The revision written, for an add or an update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<u32>,
}

/// Records the refusal as `entry.refused` and hands it back. A failure to
/// record it does not hide the refusal.
fn refused(
    env: &FactsEnv<'_>,
    caller: &Caller,
    op: &str,
    refusal: FactRefusal,
    entry: Option<&Ulid>,
) -> FactError {
    if let Ok(mut store) = FactStore::open(env.home) {
        let at = env.clock.now();
        let actor = caller.actor();
        let _recorded = store.write(|tx| tx.record_refused(at, &actor, op, refusal.code(), entry));
    }
    FactError::Refused(refusal)
}

/// A write that names a team refuses once the team is closing or closed.
fn team_open(caller: &Caller) -> Result<(), FactRefusal> {
    match caller.team() {
        Some(team) if team.state != TeamState::Open => Err(FactRefusal::TeamClosed(format!(
            "team {} is {}",
            team.name, team.state
        ))),
        _ => Ok(()),
    }
}

/// The caller's checkout, when its directory is in a repository.
fn repo_of(env: &FactsEnv<'_>, dir: Option<&Path>) -> Option<RepoAt> {
    dir.and_then(|d| Git::new(env.platform, d).repo())
}

/// Adds an entry (ADR 0063 decisions 1 to 5, 8).
pub fn add(
    env: &FactsEnv<'_>,
    caller: &Caller,
    req: &AddRequest,
) -> Result<WriteReport, FactError> {
    add_checked(env, caller, req).map_err(|e| match e {
        FactError::Refused(r) => refused(env, caller, "add", r, None),
        other @ FactError::Store(_) => other,
    })
}

fn add_checked(
    env: &FactsEnv<'_>,
    caller: &Caller,
    req: &AddRequest,
) -> Result<WriteReport, FactError> {
    let seat = caller.seat();
    let state = add_state(&seat, req.kind, req.scope, req.propose)?;
    let text = clean_text(&req.text)?;
    if let Some(key) = &req.key {
        check_key(key)?;
    }
    team_open(caller)?;
    let team = caller.team();
    if req.scope == Scope::Team && team.is_none() {
        return Err(FactRefusal::Invalid(
            "a team entry needs a team: name one with --team".to_owned(),
        )
        .into());
    }
    let dir = caller.dir();
    let repo = repo_of(env, dir);
    if req.scope == Scope::Repository && repo.is_none() {
        return Err(FactRefusal::Invalid(
            "a repository entry needs a git repository: run it inside one, or pass --repo"
                .to_owned(),
        )
        .into());
    }
    let git_dir = repo.as_ref().and(dir);
    let checked = evidence::check(
        env.platform,
        git_dir,
        Claim {
            kind: req.kind,
            scope: req.scope,
            grade: req.grade,
            evidence: &req.evidence,
            anchors: &req.anchors,
            recheck: req.recheck.as_deref(),
        },
    )?;
    let repo = repo.filter(|_| req.scope != Scope::Machine);
    let new = NewEntry {
        kind: req.kind,
        scope: req.scope,
        repo_key: repo.as_ref().map(|r| r.key.clone()),
        repo_root: repo.map(|r| r.root),
        team_ulid: team.map(|t| t.ulid),
        team_name: team.map(|t| t.name.clone()),
        refs: team.map(|t| t.refs.clone()).unwrap_or_default(),
        state,
        client_key: req.key.clone(),
        revision: NewRevision {
            text,
            grade: checked.grade,
            evidence: checked.evidence,
            recheck: checked.recheck,
            author: caller.actor(),
            author_team_ulid: team.map(|t| t.ulid),
            author_generation: caller.generation(),
            anchors: checked.anchors,
        },
    };
    let at = env.clock.now();
    let added = FactStore::open(env.home)?.write(|tx| tx.add_entry(at, &new))?;
    let (duplicate, state) = match &added {
        Added::New { .. } => (false, state),
        Added::Existing { display_id, .. } => {
            let found = FactStore::open(env.home)?.read(|tx| tx.entry(display_id))?;
            (true, found.map_or(state, |e| e.state))
        }
    };
    Ok(WriteReport {
        display_id: added.display_id().to_owned(),
        ulid: *added.ulid(),
        state,
        duplicate_of_key: duplicate,
        revision: (!duplicate).then_some(1),
    })
}

/// The entry `id` as the caller may see it, or `not_found.fact`.
fn visible_entry(env: &FactsEnv<'_>, caller: &Caller, id: &str) -> Result<Entry, FactError> {
    let not_found = || FactRefusal::NotFound(format!("no fact or decision {id}"));
    if parse_display_id(id).is_none() && Ulid::parse(id).is_err() {
        return Err(not_found().into());
    }
    let sheet = Sheet::read(env)?;
    sheet
        .entries
        .iter()
        .find(|e| e.display_id == id || e.ulid.to_string() == id)
        .and_then(|e| view(&caller.seat(), e))
        .ok_or_else(|| not_found().into())
}

fn state_is(entry: &Entry, allowed: &[State], what: &str) -> Result<(), FactRefusal> {
    if allowed.contains(&entry.state) {
        Ok(())
    } else {
        Err(FactRefusal::Invalid(format!(
            "{} is {}; only an entry that is {what} can be changed this way",
            entry.display_id, entry.state
        )))
    }
}

/// Runs `body` on the visible entry `id`, recording a refusal under `op`.
fn change(
    env: &FactsEnv<'_>,
    caller: &Caller,
    op: &str,
    id: &str,
    body: impl FnOnce(&Entry) -> Result<WriteReport, FactError>,
) -> Result<WriteReport, FactError> {
    let entry = match visible_entry(env, caller, id) {
        Ok(entry) => entry,
        Err(FactError::Refused(r)) => return Err(refused(env, caller, op, r, None)),
        Err(e) => return Err(e),
    };
    body(&entry).map_err(|e| match e {
        FactError::Refused(r) => refused(env, caller, op, r, Some(&entry.ulid)),
        other @ FactError::Store(_) => other,
    })
}

fn report(entry: &Entry, state: State, revision: Option<u32>) -> WriteReport {
    WriteReport {
        display_id: entry.display_id.clone(),
        ulid: entry.ulid,
        state,
        duplicate_of_key: false,
        revision,
    }
}

/// Writes a new revision of `id` with every field, checked again.
pub fn update(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    req: &EntryChange,
) -> Result<WriteReport, FactError> {
    change(env, caller, "update", id, |entry| {
        state_is(
            entry,
            &[State::Active, State::Proposed],
            "active or proposed",
        )?;
        may_change(&caller.seat(), WriteOp::Edit, entry)?;
        team_open(caller)?;
        let newest = entry
            .newest()
            .ok_or_else(|| FactRefusal::NotFound(format!("{id} has no revision")))?;
        let text = clean_text(req.text.as_deref().unwrap_or(&newest.text))?;
        let regraded = req.grade.is_some() || req.evidence.is_some();
        let grade = if regraded {
            req.grade.or(newest.grade)
        } else {
            newest.grade
        };
        let evidence = req
            .evidence
            .clone()
            .unwrap_or_else(|| newest.evidence.clone());
        let cited: Vec<String> = newest
            .evidence
            .cites
            .iter()
            .filter_map(|c| c.rsplit_once(':').map(|(p, _)| p.to_owned()))
            .collect();
        let anchors = req.anchors.clone().unwrap_or_else(|| {
            newest
                .anchors
                .iter()
                .filter(|a| !cited.contains(&a.path))
                .map(|a| a.path.clone())
                .collect()
        });
        let recheck = req.recheck.clone().or_else(|| newest.recheck.clone());
        let dir = caller.dir();
        let repo = if entry.repo_key.is_some() {
            repo_of(env, dir)
        } else {
            None
        };
        if let Some(key) = &entry.repo_key
            && repo.as_ref().map(|r| &r.key) != Some(key)
        {
            return Err(FactRefusal::Invalid(format!(
                "{id} belongs to the repository at {key}; update it from a checkout of that \
                 repository, or pass --repo"
            ))
            .into());
        }
        let checked = evidence::check(
            env.platform,
            repo.as_ref().and(dir),
            Claim {
                kind: entry.kind,
                scope: entry.scope,
                grade,
                evidence: &evidence,
                anchors: &anchors,
                recheck: recheck.as_deref(),
            },
        )?;
        let team = caller.team();
        let rev = NewRevision {
            text,
            grade: checked.grade,
            evidence: checked.evidence,
            recheck: checked.recheck,
            author: caller.actor(),
            author_team_ulid: team.map(|t| t.ulid),
            author_generation: caller.generation(),
            anchors: checked.anchors,
        };
        let at = env.clock.now();
        let n = FactStore::open(env.home)?.write(|tx| tx.revise(at, &entry.ulid, &rev))?;
        Ok(report(entry, entry.state, Some(n)))
    })
}

/// Retires `id` with a reason and, when given, the id that replaced it.
pub fn retire(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
    replaced_by: Option<&str>,
) -> Result<WriteReport, FactError> {
    change(env, caller, "retire", id, |entry| {
        state_is(
            entry,
            &[State::Active, State::Proposed],
            "active or proposed",
        )?;
        may_change(&caller.seat(), WriteOp::Edit, entry)?;
        team_open(caller)?;
        let reason = clean_reason(reason)?;
        if let Some(other) = replaced_by {
            let known = parse_display_id(other).is_some()
                && Sheet::read(env)?
                    .entries
                    .iter()
                    .any(|e| e.display_id == other);
            if !known || other == entry.display_id {
                return Err(FactRefusal::Invalid(format!(
                    "replaced_by {other} names no other entry"
                ))
                .into());
            }
        }
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?
            .write(|tx| tx.retire(at, &entry.ulid, &reason, replaced_by, &actor))?;
        Ok(report(entry, State::Retired, None))
    })
}

/// Moves a proposal to `active`.
pub fn accept(env: &FactsEnv<'_>, caller: &Caller, id: &str) -> Result<WriteReport, FactError> {
    change(env, caller, "accept", id, |entry| {
        may_change(&caller.seat(), WriteOp::Decide, entry)?;
        state_is(entry, &[State::Proposed], "proposed")?;
        team_open(caller)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.accept(at, &entry.ulid, &actor))?;
        Ok(report(entry, State::Active, None))
    })
}

/// Moves a proposal to `rejected` with a reason.
pub fn reject(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
) -> Result<WriteReport, FactError> {
    change(env, caller, "reject", id, |entry| {
        may_change(&caller.seat(), WriteOp::Decide, entry)?;
        state_is(entry, &[State::Proposed], "proposed")?;
        team_open(caller)?;
        let reason = clean_reason(reason)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.reject(at, &entry.ulid, &reason, &actor))?;
        Ok(report(entry, State::Rejected, None))
    })
}

/// Empties every text of `id` and keeps who purged it, when and why.
pub fn purge(
    env: &FactsEnv<'_>,
    caller: &Caller,
    id: &str,
    reason: &str,
) -> Result<WriteReport, FactError> {
    change(env, caller, "purge", id, |entry| {
        may_change(&caller.seat(), WriteOp::Purge, entry)?;
        state_is(
            entry,
            &[
                State::Active,
                State::Proposed,
                State::Retired,
                State::Rejected,
            ],
            "not purged",
        )?;
        let reason = clean_reason(reason)?;
        let at = env.clock.now();
        let actor = caller.actor();
        FactStore::open(env.home)?.write(|tx| tx.purge(at, &entry.ulid, &reason, &actor))?;
        Ok(report(entry, State::Purged, None))
    })
}
