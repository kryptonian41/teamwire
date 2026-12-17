//! `reopen <team> --restore` (ADR 0065): a closed team comes back, under its
//! own name and into its own `TEAMWIRE_HOME`. In order: the source (a kept
//! state folder, `--archive DIR`, or the newest archive), the caller (an
//! interactive session of the team's lead harness), the archive's check, the
//! copy back, then one store write that opens the team with the caller as
//! its lead. The members come back through reopen's member step afterwards.
//!
//! Never: write into an archive (ADR 0015); read an archive outside
//! `$TEAMWIRE_HOME/archive/`; resume the old lead; issue a new token; write
//! anything on a dry run, or before the caller and the archive passed.
//!
//! Invariants: a restore that stops before its store write leaves the team
//! closed, and running it again finishes the job; one that stops after it
//! leaves the team open, and plain reopen brings back the rest.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::json;
use teamwire_core::{
    CallerSession, Clock, FileLock, HarnessId, Platform, PlatformErrorCode, Registry, Role,
    SessionKind, TeamName,
};
use teamwire_store::{
    ARCHIVE_SUMS, ArchiveSums, Store, check_archive_db, check_archive_files, restore_lock_path,
    sha256_hex,
};
use thiserror::Error;

use crate::restore_copy::{copy_back, remove_leftovers};
use crate::restore_facts::{facts_env, facts_plan, reactivate_facts};
use crate::restore_marker;
use crate::restore_source::{Source, pick_source, read_source, refuse_odd_files, source_line};

/// What a restore runs with. There is no team store yet, so no `Ctx`.
pub struct RestoreEnv<'a> {
    pub home: &'a Path,
    pub registry: &'a Registry,
    pub platform: &'a dyn Platform,
    pub clock: &'a dyn Clock,
    /// The caller's environment, read by each harness to name its session.
    pub caller: &'a dyn Fn(&str) -> Option<String>,
}

impl std::fmt::Debug for RestoreEnv<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RestoreEnv")
            .field("home", &self.home)
            .finish_non_exhaustive()
    }
}

/// The options of `reopen --restore` that act before the member step.
#[derive(Debug, Clone, Default)]
pub struct RestoreOpts {
    /// A plain folder name under `$TEAMWIRE_HOME/archive/`.
    pub archive: Option<String>,
    /// Named in the refusal for an open team, whose members plain reopen
    /// brings back.
    pub role: Option<Role>,
    pub dry_run: bool,
}

/// What restore did, or on a dry run would do, before the member step: one
/// line per step, and the warnings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestoreReport {
    pub lines: Vec<String>,
    pub warnings: Vec<String>,
    /// The archive restore read, `None` for a kept state folder. A dry run
    /// plans the members from it, because it copies nothing.
    pub archive: Option<PathBuf>,
}

/// Why restore stopped. `Refused` changed nothing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RestoreError {
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Failed(String),
}

/// How long restore waits for the restore lock that another restore or a
/// close of the same team holds. Each holds it for a copy and one store
/// write, or for one archive check and a rename.
const LOCK_WAIT: Duration = Duration::from_secs(5);

/// Restores team `team` as `opts` says, up to and including the store write
/// that opens it, and makes the facts its close retired active again.
pub fn restore(
    env: &RestoreEnv<'_>,
    team: &TeamName,
    opts: &RestoreOpts,
) -> Result<RestoreReport, RestoreError> {
    let mut report = RestoreReport::default();
    let source = pick_source(env.home, team, opts)?;
    let is_archive = matches!(source, Source::Archive(_));
    refuse_odd_files(source.dir(), is_archive).map_err(|why| {
        let what = if is_archive {
            "archive"
        } else {
            "state folder"
        };
        RestoreError::Refused(format!(
            "the {what} {} failed restore's check: {why}",
            source.dir().display()
        ))
    })?;
    // An archive is checked before its database is first read: a damaged
    // `team.db` is then named as damaged.
    let (sums, seen) = match &source {
        Source::Archive(dir) => {
            let (sums, seen) = check_whole_archive(dir)?;
            (Some(sums), seen)
        }
        Source::Copied(_, note) => (Some(note.sums_sha256.clone()), ArchiveSums::new()),
        Source::Kept(_) => (None, ArchiveSums::new()),
    };
    let found = read_source(&source, team)?;
    // A role the team never had is refused before anything changes: once
    // the store write opened the team, `--restore` cannot run again.
    if let Some(role) = &opts.role
        && !found.roles.contains(role)
    {
        return Err(RestoreError::Refused(format!(
            "team {team} has no member {role}; nothing was restored"
        )));
    }
    let caller = check_caller(env, team, &found.row.lead_harness)?;
    report.lines.push(format!(
        "caller: session {} of {}, interactive",
        caller.id, found.row.lead_harness
    ));
    report.lines.push(source_line(&source, &found));
    if let Source::Archive(dir) = &source {
        report.archive = Some(dir.clone());
        report.lines.push(
            "archive check: every file matches SHA256SUMS, nothing else is there, and team.db passes integrity_check"
                .to_owned(),
        );
    }
    report
        .lines
        .push(format!("new lead: session {} (this session)", caller.id));
    let facts = facts_env(env);
    let retired = (&found.row.ulid, found.closing_since);
    if opts.dry_run {
        report
            .lines
            .push(facts_plan(&facts, retired, &mut report.warnings));
        return Ok(report);
    }
    // The first look above wrote nothing, so a refusal changed nothing.
    // Under the lock the team's state is looked at again: another restore
    // or a close may have changed it since.
    let lock = restore_lock(env, team)?;
    if pick_source(env.home, team, opts)? != source {
        return Err(RestoreError::Refused(format!(
            "team {team}'s state changed while restore checked it; nothing was copied or opened. \
             Run the same command again"
        )));
    }
    if let Source::Archive(dir) = &source {
        for leftover in remove_leftovers(env.home, team).map_err(RestoreError::Failed)? {
            report.warnings.push(format!(
                "removed {}, a copy an earlier restore left",
                leftover.display()
            ));
        }
        let sums = sums.as_deref().unwrap_or_default();
        let state = copy_back(env.platform, env.home, team, dir, (sums, &seen))
            .map_err(RestoreError::Failed)?;
        report.lines.push(format!("copied to {}", state.display()));
    }
    let data = match (source.archive(), &sums) {
        (Some(dir), Some(sums)) => json!({
            "source": "archive",
            "archive": dir.to_string_lossy(),
            "sums_sha256": sums,
        }),
        _ => json!({ "source": "kept_state" }),
    };
    let cwd = env
        .registry
        .harness(&found.row.lead_harness)
        .ok()
        .and_then(|h| h.session_cwd(&caller.id).ok().flatten());
    let mut store = Store::open_existing(env.home, team)
        .map_err(|e| RestoreError::Failed(format!("the copied store cannot be opened: {e}")))?;
    let now = env.clock.now();
    let opened = store
        .write(|tx| tx.restore_team(now, &data, &caller.id, cwd.as_deref()))
        .map_err(|e| RestoreError::Failed(format!("the team could not be opened: {e}")))?;
    if !opened {
        return Err(RestoreError::Refused(format!(
            "team {team} is no longer closed; another command changed it while restore ran"
        )));
    }
    drop(lock);
    report.lines.push(format!("team {team} is open"));
    if let Err(why) = restore_marker::remove(env.home, team) {
        report.warnings.push(why);
    }
    report
        .lines
        .push(reactivate_facts(&facts, retired, now, &mut report.warnings));
    Ok(report)
}

/// The per-team restore lock (`restoring/<team>.lock`), which close also
/// takes around its last archive check and the delete of the state folder.
fn restore_lock(env: &RestoreEnv<'_>, team: &TeamName) -> Result<FileLock, RestoreError> {
    let path = restore_lock_path(env.home, team);
    env.platform.lock_file(&path, LOCK_WAIT).map_err(|e| {
        if e.code == PlatformErrorCode::TimedOut {
            RestoreError::Refused(format!(
                "another teamwire command held the restore lock {} for {} s: a restore or a close \
                 of team {team} is running; nothing was copied or opened. Run again once it ends",
                path.display(),
                LOCK_WAIT.as_secs()
            ))
        } else {
            RestoreError::Failed(format!(
                "the restore lock {} cannot be taken: {}",
                path.display(),
                e.detail
            ))
        }
    })
}

/// The archive's whole check (`check_archive_files`, then
/// `check_archive_db`). Returns the hash of its `SHA256SUMS`, which
/// `team.restored` records, and the hash each listed file had, which the
/// copy compares its bytes with.
fn check_whole_archive(dir: &Path) -> Result<(String, ArchiveSums), RestoreError> {
    let refused = |why: String| {
        RestoreError::Refused(format!(
            "the archive {} failed its check: {why}",
            dir.display()
        ))
    };
    let seen = check_archive_files(dir).map_err(refused)?;
    check_archive_db(dir).map_err(refused)?;
    let bytes = std::fs::read(dir.join(ARCHIVE_SUMS))
        .map_err(|e| RestoreError::Refused(format!("cannot read {ARCHIVE_SUMS}: {e}")))?;
    Ok((sha256_hex(&bytes), seen))
}

/// The caller must be an interactive session of the team's lead harness:
/// `adopt_lead_in` changes the lead's session, never its harness or host.
fn check_caller(
    env: &RestoreEnv<'_>,
    team: &TeamName,
    lead_harness: &HarnessId,
) -> Result<CallerSession, RestoreError> {
    let harness = env.registry.harness(lead_harness).map_err(|e| {
        RestoreError::Refused(format!("team {team}'s lead harness is not available: {e}"))
    })?;
    match harness.caller_session(env.caller) {
        Some(session) if session.kind == SessionKind::Interactive => Ok(session),
        Some(session) => Err(RestoreError::Refused(format!(
            "this session ({}) is a {} session, not an interactive one; restore makes the \
             calling session the team's lead, so run it from an interactive {lead_harness} session",
            session.id, session.kind
        ))),
        None => {
            let other = env
                .registry
                .harness_ids()
                .into_iter()
                .filter(|id| *id != lead_harness.as_str())
                .find(|id| {
                    HarnessId::parse(id)
                        .ok()
                        .and_then(|id| env.registry.harness(&id).ok())
                        .is_some_and(|h| h.caller_session(env.caller).is_some())
                });
            Err(RestoreError::Refused(match other {
                Some(other) => format!(
                    "this is a {other} session, and team {team} was led from {lead_harness}; \
                     a lead on another harness cannot restore it"
                ),
                None => format!(
                    "restore makes the calling session the team's lead, and this command does \
                     not run in an interactive {lead_harness} session; run it from one"
                ),
            }))
        }
    }
}

#[cfg(test)]
mod tests;
