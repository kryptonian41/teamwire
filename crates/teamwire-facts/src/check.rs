//! `teamwire facts check`: runs the `recheck` of each selected fact with
//! `sh -c` in one directory, then stores every result in one write. A
//! passing check at a commit moves the fact's anchors to the blobs it saw
//! there (ADR 0063 decision 4).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Serialize;
use teamwire_core::fact::{Entry, FactRefusal, Kind, State, WriteOp, clean_output, may_change};
use teamwire_core::{Command, Ulid};
use teamwire_store::{FactStore, NewCheck};

use crate::git::Git;
use crate::read::Sheet;
use crate::write::team_open;
use crate::{Caller, FactError, FactsEnv};

/// Which facts a check runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Select {
    Id(String),
    /// Every fact the team wrote, of any scope.
    Team(Ulid),
    /// Every fact of the repository this directory is in.
    Repo(PathBuf),
}

/// A check run as the CLI's flags give it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRequest {
    pub select: Select,
    /// `--in DIR`.
    pub dir: Option<PathBuf>,
    /// `--pinned-in DIR`: a detached checkout of the fact's repository,
    /// outside every member's worktree.
    pub pinned: Option<PathBuf>,
    pub timeout: Duration,
    /// The worktrees of every member of an open team, which a pinned
    /// directory may not be inside.
    pub worktrees: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "outcome")]
pub enum CheckOutcome {
    Passed,
    Failed { exit_code: i32 },
    Skipped { reason: String },
}

/// One fact's line of a check run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckLine {
    pub display_id: String,
    #[serde(flatten)]
    pub outcome: CheckOutcome,
    pub commit: Option<String>,
    pub seconds: u64,
    /// The last characters of the output, as one line.
    pub output: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CheckReport {
    pub lines: Vec<CheckLine>,
}

impl CheckReport {
    /// 0 when every check that ran passed, 2 when any failed.
    pub fn exit_code(&self) -> i32 {
        if self
            .lines
            .iter()
            .any(|l| matches!(l.outcome, CheckOutcome::Failed { .. }))
        {
            2
        } else {
            0
        }
    }
}

fn invalid(why: impl Into<String>) -> FactError {
    FactError::Refused(FactRefusal::Invalid(why.into()))
}

fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The directory the checks run in, checked against the caller's seat.
fn directory(caller: &Caller, req: &CheckRequest) -> Result<(PathBuf, bool), FactError> {
    match (&req.dir, &req.pinned, caller) {
        (Some(_), Some(_), _) => Err(invalid("give --in DIR or --pinned-in DIR, not both")),
        (_, Some(pinned), _) => {
            let dir = real(pinned);
            if let Some(inside) = req.worktrees.iter().find(|w| dir.starts_with(real(w))) {
                return Err(invalid(format!(
                    "--pinned-in {} is inside the member worktree {}",
                    pinned.display(),
                    inside.display()
                )));
            }
            Ok((dir, true))
        }
        (Some(dir), None, Caller::Member { member, .. }) => {
            if real(dir) == real(&member.cwd) {
                Ok((real(dir), false))
            } else {
                Err(invalid("a member re-checks in its own cwd"))
            }
        }
        (None, None, Caller::Member { member, .. }) => Ok((real(&member.cwd), false)),
        (Some(dir), None, _) => Ok((real(dir), false)),
        (None, None, _) => Err(invalid(
            "name the directory with --in DIR or --pinned-in DIR",
        )),
    }
}

/// The facts the request selects, as the caller may see them.
fn targets(env: &FactsEnv<'_>, caller: &Caller, select: &Select) -> Result<Vec<Entry>, FactError> {
    let sheet = Sheet::read(env)?;
    let visible = sheet.visible(&caller.seat());
    let checkable =
        |e: &Entry| e.kind == Kind::Fact && matches!(e.state, State::Active | State::Proposed);
    match select {
        Select::Id(id) => {
            let entry = visible
                .into_iter()
                .find(|e| e.display_id == *id || e.ulid.to_string() == *id)
                .ok_or_else(|| FactRefusal::NotFound(format!("no fact or decision {id}")))?;
            if !checkable(&entry) {
                return Err(invalid(format!(
                    "{id} is a {} that is {}; only an active or proposed fact is re-checked",
                    entry.kind, entry.state
                )));
            }
            if entry.newest().and_then(|r| r.recheck.as_ref()).is_none() {
                return Err(invalid(format!("{id} has no recheck command")));
            }
            Ok(vec![entry])
        }
        Select::Team(team) => Ok(visible
            .into_iter()
            .filter(|e| checkable(e) && e.team_ulid.as_ref() == Some(team))
            .collect()),
        Select::Repo(path) => {
            let repo = Git::new(env.platform, path)
                .repo()
                .ok_or_else(|| invalid(format!("{} is in no git repository", path.display())))?;
            Ok(visible
                .into_iter()
                .filter(|e| checkable(e) && e.repo_key.as_deref() == Some(repo.key.as_str()))
                .collect())
        }
    }
}

/// Runs the checks the request selects and stores their results. A refusal
/// stores nothing but its event; a fact skipped for want of a recheck
/// stores no check.
pub fn check(
    env: &FactsEnv<'_>,
    caller: &Caller,
    req: &CheckRequest,
) -> Result<CheckReport, FactError> {
    let refuse = |e: FactError, entry: Option<&Ulid>| match e {
        FactError::Refused(r) => {
            if let Ok(mut store) = FactStore::open(env.home) {
                let at = env.clock.now();
                let actor = caller.actor();
                let _recorded =
                    store.write(|tx| tx.record_refused(at, &actor, "check", r.code(), entry));
            }
            FactError::Refused(r)
        }
        other @ FactError::Store(_) => other,
    };
    // A member's check writes a row of its team, so it refuses once the
    // team is closing, as every other write does. The user's check names
    // no team of its own and stays allowed after a team closes.
    if !matches!(caller, Caller::Shell { .. }) {
        team_open(caller).map_err(|r| refuse(r.into(), None))?;
    }
    let (dir, pinned) = directory(caller, req).map_err(|e| refuse(e, None))?;
    let seat = caller.seat();
    let entries = targets(env, caller, &req.select).map_err(|e| refuse(e, None))?;
    for entry in &entries {
        may_change(&seat, WriteOp::Check { pinned }, entry)
            .map_err(|r| refuse(r.into(), Some(&entry.ulid)))?;
    }
    let git = Git::new(env.platform, &dir);
    let repo = git.repo();
    let head = repo.as_ref().and_then(|_| git.head().ok());
    // A pinned clone has its own git folder, since verify's pin refuses one
    // that shares the member's. It still holds the fact's repository when
    // its `origin` is that repository's local path.
    let origin = if pinned { git.origin_key() } else { None };
    if pinned {
        let detached = git.detached().unwrap_or(false);
        if repo.is_none() || !detached {
            return Err(refuse(
                invalid(format!(
                    "--pinned-in {} must be a git checkout with a detached HEAD",
                    dir.display()
                )),
                None,
            ));
        }
    }
    let single = matches!(req.select, Select::Id(_));
    let mut report = CheckReport::default();
    let mut rows: Vec<NewCheck> = Vec::new();
    for entry in &entries {
        let skip = |reason: String| CheckLine {
            display_id: entry.display_id.clone(),
            outcome: CheckOutcome::Skipped { reason },
            commit: None,
            seconds: 0,
            output: String::new(),
        };
        let Some(newest) = entry.newest() else {
            continue;
        };
        let Some(recheck) = newest.recheck.as_deref() else {
            report.lines.push(skip("no recheck command".to_owned()));
            continue;
        };
        let same_repo = entry.repo_key.is_some()
            && (repo.as_ref().map(|r| &r.key) == entry.repo_key.as_ref()
                || origin.as_ref() == entry.repo_key.as_ref());
        if pinned && entry.repo_key.is_some() && !same_repo {
            let why = format!("{} is not a checkout of its repository", dir.display());
            if single {
                return Err(refuse(invalid(why), Some(&entry.ulid)));
            }
            report.lines.push(skip(why));
            continue;
        }
        let started = env.clock.now();
        let cmd = Command::new("sh").args(["-c", recheck]).cwd(&dir);
        let (exit_code, output) = match env.platform.run(&cmd, req.timeout) {
            Ok(out) => {
                let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
                text.push_str(&String::from_utf8_lossy(&out.stderr));
                (
                    if out.timed_out { 124 } else { out.exit_code },
                    clean_output(&text),
                )
            }
            Err(e) => (127, clean_output(&e.to_string())),
        };
        let seconds = env.clock.now().saturating_since(started).as_secs();
        let mut anchor_blobs = BTreeMap::new();
        if let (true, Some(head)) = (same_repo, &head) {
            for anchor in &newest.anchors {
                if let Ok(blob) = git.blob(head, &anchor.path) {
                    anchor_blobs.insert(anchor.path.clone(), blob.unwrap_or_default());
                }
            }
        }
        report.lines.push(CheckLine {
            display_id: entry.display_id.clone(),
            outcome: if exit_code == 0 {
                CheckOutcome::Passed
            } else {
                CheckOutcome::Failed { exit_code }
            },
            commit: head.clone(),
            seconds,
            output: output.clone(),
        });
        rows.push(NewCheck {
            entry: entry.ulid,
            n: newest.n,
            commit_sha: head.clone(),
            exit_code,
            seconds,
            output,
            anchor_blobs,
            run_by: caller.actor(),
            run_by_team_ulid: caller.team().map(|t| t.ulid),
        });
    }
    if !rows.is_empty() {
        let at = env.clock.now();
        FactStore::open(env.home)?.write(|tx| {
            for row in &rows {
                // The user may have purged the entry while its recheck ran;
                // its output must not come back after the purge.
                let entry = tx.reader().entry(&row.entry.to_string())?;
                if entry.is_some_and(|e| e.state == State::Purged) {
                    continue;
                }
                tx.add_check(at, row)?;
            }
            Ok(())
        })?;
    }
    Ok(report)
}
