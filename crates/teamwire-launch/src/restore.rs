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

use serde_json::json;
use teamwire_core::{
    CallerSession, Clock, EventType, HarnessId, Platform, Registry, Role, SessionKind, TeamName,
    TeamState, Timestamp,
};
use teamwire_facts::FactsEnv;
use teamwire_store::{
    ARCHIVE_SUMS, NO_DATABASE_HINT, Store, TeamRow, check_archive, database_path, newest_archive,
    sha256_hex,
};
use thiserror::Error;

use crate::restore_copy::{copy_back, remove_leftovers};
use crate::restore_source::archive_dir;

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
}

/// Why restore stopped. `Refused` changed nothing.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RestoreError {
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Failed(String),
}

/// Where the closed team's state comes from.
enum Source {
    /// `teams/<team>`, left by `close --keep-state`.
    Kept(PathBuf),
    /// An archive folder under `$TEAMWIRE_HOME/archive/`.
    Archive(PathBuf),
}

impl Source {
    fn dir(&self) -> &Path {
        match self {
            Self::Kept(dir) | Self::Archive(dir) => dir,
        }
    }
}

/// What the source's database says about the team.
struct Found {
    row: TeamRow,
    closed_at: Option<Timestamp>,
    closing_since: Option<Timestamp>,
}

/// Restores team `team` as `opts` says, up to and including the store write
/// that opens it, and makes the facts its close retired active again.
pub fn restore(
    env: &RestoreEnv<'_>,
    team: &TeamName,
    opts: &RestoreOpts,
) -> Result<RestoreReport, RestoreError> {
    let mut report = RestoreReport::default();
    let source = pick_source(env.home, team, opts)?;
    let found = read_source(&source)?;
    let caller = check_caller(env, team, &found.row.lead_harness)?;
    report.lines.push(format!(
        "caller: session {} of {}, interactive",
        caller.id, found.row.lead_harness
    ));
    report.lines.push(source_line(&source, &found));
    let sums = match &source {
        Source::Archive(dir) => {
            check_archive(dir).map_err(|why| {
                RestoreError::Refused(format!(
                    "the archive {} failed its check: {why}",
                    dir.display()
                ))
            })?;
            report.lines.push(
                "archive check: every file matches SHA256SUMS, nothing else is there, and team.db passes integrity_check"
                    .to_owned(),
            );
            let bytes = std::fs::read(dir.join(ARCHIVE_SUMS))
                .map_err(|e| RestoreError::Refused(format!("cannot read {ARCHIVE_SUMS}: {e}")))?;
            Some(sha256_hex(&bytes))
        }
        Source::Kept(_) => None,
    };
    report
        .lines
        .push(format!("new lead: session {} (this session)", caller.id));
    let facts = facts_env(env);
    if opts.dry_run {
        report
            .lines
            .push(facts_plan(&facts, &found, &mut report.warnings));
        return Ok(report);
    }
    if let Source::Archive(dir) = &source {
        for leftover in remove_leftovers(env.home, team).map_err(RestoreError::Failed)? {
            report.warnings.push(format!(
                "removed {}, a copy an earlier restore left",
                leftover.display()
            ));
        }
        let state = copy_back(env.platform, env.home, team, dir).map_err(RestoreError::Failed)?;
        report.lines.push(format!("copied to {}", state.display()));
    }
    let data = match (&source, &sums) {
        (Source::Archive(dir), Some(sums)) => json!({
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
    report.lines.push(format!("team {team} is open"));
    report
        .lines
        .push(reactivate_facts(&facts, &found, now, &mut report.warnings));
    Ok(report)
}

/// The kept state folder, `--archive DIR`, or the newest archive.
fn pick_source(home: &Path, team: &TeamName, opts: &RestoreOpts) -> Result<Source, RestoreError> {
    let db = database_path(home, team);
    let state_dir = home.join("teams").join(team.as_str());
    if db.is_file() {
        let row = team_row(&Store::open_read_only(home, team))?;
        if row.state != TeamState::Closed {
            let role = opts
                .role
                .as_ref()
                .map_or_else(|| " --role R".to_owned(), |r| format!(" --role {r}"));
            return Err(RestoreError::Refused(format!(
                "team {team} in {} is {}; --restore brings back only a closed team. To bring \
                 back its members, run: teamwire reopen {team}{role} [--accept-moved] [--setup CMD]",
                state_dir.display(),
                row.state
            )));
        }
        if let Some(name) = &opts.archive {
            return Err(RestoreError::Refused(format!(
                "team {team} was closed with --keep-state, so its state is kept in {}, and \
                 --archive {name} names another source; run again without --archive to restore \
                 the kept folder, or move that folder away to restore the archive",
                state_dir.display()
            )));
        }
        return Ok(Source::Kept(state_dir));
    }
    if state_dir.symlink_metadata().is_ok() {
        return Err(RestoreError::Refused(format!(
            "{} exists but holds no team database; move it away, then run again",
            state_dir.display()
        )));
    }
    let archives = home.join("archive");
    if let Some(name) = &opts.archive {
        let plain = !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains('/')
            && !name.contains('\\');
        if !plain {
            return Err(RestoreError::Refused(format!(
                "--archive takes a folder name under {}, not a path: {name}",
                archives.display()
            )));
        }
        let dir = archives.join(name);
        let named = Store::open_read_only_at(&dir.join("team.db"))
            .ok()
            .and_then(|s| team_row(&Ok(s)).ok());
        return match named {
            Some(row) if row.name == *team => Ok(Source::Archive(dir)),
            Some(row) => Err(RestoreError::Refused(format!(
                "the archive {} holds team {}, not {team}",
                dir.display(),
                row.name
            ))),
            None => Err(RestoreError::Refused(format!(
                "{} is not an archive of a team",
                dir.display()
            ))),
        };
    }
    newest_archive(home, team, &mut Vec::new())
        .map(|a| Source::Archive(archive_dir(&a.path)))
        .ok_or_else(|| {
            RestoreError::Refused(format!(
                "no database for team {team} at {}, and no archive of it under {}. {NO_DATABASE_HINT}",
                db.display(),
                archives.display()
            ))
        })
}

#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
fn team_row(store: &Result<Store, teamwire_store::StoreError>) -> Result<TeamRow, RestoreError> {
    let store = store
        .as_ref()
        .map_err(|e| RestoreError::Failed(format!("the team's database cannot be read: {e}")))?;
    store
        .read(|tx| tx.team())
        .map_err(|e| RestoreError::Failed(format!("the team row cannot be read: {e}")))?
        .ok_or_else(|| RestoreError::Refused("the database has no team row".to_owned()))
}

/// The source's team row and close times, read only.
fn read_source(source: &Source) -> Result<Found, RestoreError> {
    let store = Store::open_read_only_at(&source.dir().join("team.db"));
    let row = team_row(&store)?;
    if row.state != TeamState::Closed {
        return Err(RestoreError::Refused(format!(
            "the archive {} records team {} as {}, not closed",
            source.dir().display(),
            row.name,
            row.state
        )));
    }
    let time = |kind| {
        store
            .as_ref()
            .ok()
            .and_then(|s| s.read(|tx| tx.latest_event(None, kind)).ok().flatten())
            .map(|e| e.time)
    };
    Ok(Found {
        closed_at: time(EventType::TeamClosed),
        closing_since: time(EventType::TeamClosing),
        row,
    })
}

fn source_line(source: &Source, found: &Found) -> String {
    let what = match source {
        Source::Kept(dir) => format!("the kept state folder {}", dir.display()),
        Source::Archive(dir) => format!("the archive {}", dir.display()),
    };
    let closed = found
        .closed_at
        .map_or_else(|| "an unknown time".to_owned(), |t| t.to_string());
    format!(
        "source: {what} (team {}, closed at {closed})",
        found.row.ulid
    )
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

fn facts_env<'a>(env: &RestoreEnv<'a>) -> FactsEnv<'a> {
    FactsEnv {
        home: env.home,
        platform: env.platform,
        clock: env.clock,
    }
}

/// The facts line of a dry run: the entries restore would make active.
fn facts_plan(facts: &FactsEnv<'_>, found: &Found, warnings: &mut Vec<String>) -> String {
    let Some(since) = found.closing_since else {
        warnings.push(NO_CLOSE_TIME.to_owned());
        return "facts: none to make active again".to_owned();
    };
    match teamwire_facts::team_entries_to_reactivate(facts, &found.row.ulid, since) {
        Ok(ids) if ids.is_empty() => "facts: no team entry that close retired".to_owned(),
        Ok(ids) => format!("facts: would make active again {}", ids.join(", ")),
        Err(e) => {
            warnings.push(format!("the fact store cannot be read ({e})"));
            "facts: unknown".to_owned()
        }
    }
}

/// Makes the team entries its close retired active again. A fact store that
/// is missing or fails never stops the restore.
fn reactivate_facts(
    facts: &FactsEnv<'_>,
    found: &Found,
    now: Timestamp,
    warnings: &mut Vec<String>,
) -> String {
    let Some(since) = found.closing_since else {
        warnings.push(NO_CLOSE_TIME.to_owned());
        return "facts: none made active again".to_owned();
    };
    match teamwire_facts::reactivate_team_entries(facts, &found.row.ulid, since, now) {
        Ok(0) => "facts: no team entry that close retired".to_owned(),
        Ok(n) => format!("facts: {n} team entries that close retired are active again"),
        Err(e) => {
            warnings.push(format!(
                "the fact store could not be written ({e}); the team's retired facts stay retired"
            ));
            "facts: none made active again".to_owned()
        }
    }
}

const NO_CLOSE_TIME: &str =
    "the team's database records no team.closing event, so its retired facts stay retired";
