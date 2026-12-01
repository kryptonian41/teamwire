//! Reopen: resume the sessions of a team whose sessions are gone. Every
//! session is checked first. The first tab then opens alone, the lead when it
//! is reopened, so a host that groups a team's tabs has a live tab to put the
//! others beside. The rest open at the same time: each waits seconds for its
//! session to load, and those waits do not depend on each other.
//!
//! Never: type into a reopened session; reopen a session that is running or
//! whose state is unknown (two processes on one session would make delivery
//! refuse with `two_places`); write anything on a dry run; write a token.
//!
//! Invariants: a member's identity lives in its per-run files, which a
//! resume reuses as they are; the session id never changes; only the
//! member's recorded place does.

use std::path::PathBuf;
use std::time::Duration;

use teamwire_core::{
    Address, Harness, Host, Liveness, Member, MemberLaunch, MemberState, Place, Role, SpawnRequest,
    StartupOutcome, TeamState, TrustPolicy,
};
use teamwire_store::{Ctx, RunOptions};
use thiserror::Error;

use crate::member_steps::{not_open, spawn};
use crate::reopen_lead::reopen_lead;
use crate::reopen_worktree::{Said, needs_readd, readd, scratch_again};
use crate::restore_facts::reactivate_after_restore;
use crate::{hold, watch_command};

const ALIVE_TIMEOUT: Duration = Duration::from_secs(5);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(30);

/// What to reopen.
#[derive(Debug, Clone, Default)]
pub struct ReopenOpts {
    /// Reopen only this member. The lead is then left alone.
    pub role: Option<Role>,
    /// Say what would happen; open nothing and write nothing.
    pub dry_run: bool,
    /// The user's home directory. The lead is never reopened there, because
    /// reopen would answer Claude's folder-trust dialog for it (LCH-15).
    pub user_home: Option<PathBuf>,
    /// `--restore` just opened the team with the caller as its lead: the
    /// old lead is not reopened, and the sleep hold starts even when no
    /// member opens (ADR 0065).
    pub restored: bool,
    /// Add a worktree back even when its branch has commits after its
    /// recorded tip.
    pub accept_moved: bool,
    /// The setup command for a worktree added back, when the store records
    /// none for the member (an older build launched it).
    pub setup: Option<String>,
    /// The folder that holds the team's per-run files, when it is not
    /// `teams/<team>` under the home. A dry run of `--restore` copies
    /// nothing, so it checks them in the archive it would copy.
    pub state_dir: Option<PathBuf>,
}

/// How one session's reopen ended. On a dry run `Reopened` means "would be".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReopenOutcome {
    Reopened,
    /// Nothing to do, or nothing safe to do.
    Skipped(String),
    /// Cannot be reopened as recorded; the reason says what is missing.
    Refused(String),
    /// The host or the harness failed.
    Failed(String),
}

impl ReopenOutcome {
    pub(crate) fn skipped(why: impl Into<String>) -> Self {
        Self::Skipped(why.into())
    }

    pub(crate) fn refused(why: impl Into<String>) -> Self {
        Self::Refused(why.into())
    }

    pub(crate) fn failed(why: impl Into<String>) -> Self {
        Self::Failed(why.into())
    }

    /// True for the two outcomes that make the command exit non-zero.
    pub fn is_problem(&self) -> bool {
        matches!(self, Self::Refused(_) | Self::Failed(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReopenReport {
    /// Lines about the team as a whole, such as a facts step that a restore
    /// left undone and this reopen finished.
    pub lines: Vec<String>,
    /// `None` when `--role` named a member, so the lead was not looked at.
    pub lead: Option<ReopenOutcome>,
    pub members: Vec<(Role, ReopenOutcome)>,
    /// What reopen found about each member before it acted: its session
    /// and, for a worktree added back, its branch.
    pub notes: Vec<(Role, String)>,
    pub warnings: Vec<String>,
    pub watch_command: String,
    pub dry_run: bool,
}

impl ReopenReport {
    pub fn has_problem(&self) -> bool {
        self.lead.iter().any(ReopenOutcome::is_problem)
            || self.members.iter().any(|(_, o)| o.is_problem())
    }
}

/// Why nothing was attempted.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ReopenError {
    #[error("the team has no record")]
    NoTeam,
    #[error("team {team} is {state}; only an open team can be reopened")]
    NotOpen { team: String, state: TeamState },
    #[error("no member {0} in this team")]
    NoMember(Role),
    #[error("the store could not be read: {0}")]
    Store(String),
}

/// Reopens the lead and the members of the team in `ctx`, as `opts` says.
/// One session's failure never stops the others.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
pub fn reopen(ctx: &mut Ctx<'_>, opts: &ReopenOpts) -> Result<ReopenReport, ReopenError> {
    let store_error = |e: teamwire_store::StoreError| ReopenError::Store(e.to_string());
    let team = ctx
        .store
        .read(|tx| tx.team())
        .map_err(store_error)?
        .ok_or(ReopenError::NoTeam)?;
    // A dry run of `--restore` plans the members of the closed team it
    // would open; nothing opened it.
    let planned = opts.restored && opts.dry_run && team.state == TeamState::Closed;
    if team.state != TeamState::Open && !planned {
        return Err(ReopenError::NotOpen {
            team: team.name.to_string(),
            state: team.state,
        });
    }
    let members = ctx
        .store
        .read(|tx| tx.members()?.all_or_corrupt())
        .map_err(store_error)?;
    if let Some(wanted) = &opts.role
        && !members.iter().any(|m| &m.role == wanted)
    {
        return Err(ReopenError::NoMember(wanted.clone()));
    }
    let mut report = ReopenReport {
        lines: Vec::new(),
        lead: None,
        members: Vec::new(),
        notes: Vec::new(),
        warnings: Vec::new(),
        watch_command: watch_command(ctx.registry, &team.lead_harness, &team.name),
        dry_run: opts.dry_run,
    };
    let lead = (&team.lead_harness, team.lead_session.as_ref());
    // Restore made the caller the lead, so the hold starts before the
    // member step, whose setups and resumes may take minutes.
    if opts.restored && !opts.dry_run {
        hold::ensure_hold(ctx, &team.name, lead, &mut report.warnings);
    }
    if !opts.restored && !opts.dry_run {
        report
            .lines
            .extend(reactivate_after_restore(ctx, &team, &mut report.warnings));
    }
    // `None` is the lead. Each entry passed every check and waits for its tab.
    let mut ready: Vec<(Option<Role>, Ready<'_>)> = Vec::new();
    if opts.role.is_none() && !opts.restored {
        let mut lead = None;
        report.lead = Some(reopen_lead(ctx, &team, opts, &mut lead));
        ready.extend(lead.map(|r| (None, r)));
    }
    for member in members
        .iter()
        .filter(|m| opts.role.as_ref().is_none_or(|r| *r == m.role))
    {
        let options = ctx
            .store
            .read(|tx| tx.run_options(&member.role))
            .map_err(store_error)?;
        let mut one = None;
        let mut said = Said::default();
        let outcome = reopen_member(ctx, &team, member, &options, opts, &mut said, &mut one);
        report.warnings.append(&mut said.warnings);
        report
            .notes
            .extend(said.notes.into_iter().map(|n| (member.role.clone(), n)));
        ready.extend(one.map(|r| (Some(member.role.clone()), r)));
        report.members.push((member.role.clone(), outcome));
    }
    let opened = open_all(&ready);
    for ((who, r), result) in ready.iter().zip(opened) {
        let outcome = match (result, who) {
            (Err(outcome), _) => outcome,
            (Ok(_), None) => ReopenOutcome::Reopened,
            (Ok(place), Some(role)) => {
                let outcome = record_place(ctx, role, r, &place);
                if outcome == ReopenOutcome::Reopened
                    && let Some(old) = members
                        .iter()
                        .find(|m| &m.role == role)
                        .and_then(|m| m.place.as_ref().map(|p| (m, p)))
                {
                    close_old_place(r, old.0, old.1, &place, &mut report.warnings);
                }
                outcome
            }
        };
        match who {
            None => report.lead = Some(outcome),
            Some(role) => {
                if let Some(entry) = report.members.iter_mut().find(|(r, _)| r == role) {
                    entry.1 = outcome;
                }
            }
        }
    }
    let opened = report.lead == Some(ReopenOutcome::Reopened)
        || report
            .members
            .iter()
            .any(|(_, o)| *o == ReopenOutcome::Reopened);
    if opened && !opts.restored && !opts.dry_run {
        hold::ensure_hold(ctx, &team.name, lead, &mut report.warnings);
    }
    Ok(report)
}

/// Checks one member. A member that passes is `Reopened` (on a dry run, "would
/// be") and, unless this is a dry run, leaves its tab request in `ready`.
fn reopen_member<'r>(
    ctx: &mut Ctx<'r>,
    team: &teamwire_store::TeamRow,
    member: &Member,
    options: &RunOptions,
    opts: &ReopenOpts,
    said: &mut Said,
    ready: &mut Option<Ready<'r>>,
) -> ReopenOutcome {
    match member.state {
        MemberState::Started => {}
        MemberState::Removed => return ReopenOutcome::skipped("removed"),
        MemberState::Failed => return ReopenOutcome::skipped("it failed to start"),
        MemberState::Creating => return ReopenOutcome::skipped("it never finished starting"),
    }
    let Some(session) = &member.session_id else {
        return ReopenOutcome::refused("no session is recorded, so there is nothing to resume");
    };
    let registry = ctx.registry;
    let (harness, host) = match (
        registry.harness(&member.harness),
        registry.host(&member.host),
    ) {
        (Ok(harness), Ok(host)) => (harness, host),
        (Err(e), _) => return ReopenOutcome::refused(e.to_string()),
        (_, Err(e)) => return ReopenOutcome::refused(e.to_string()),
    };
    match harness.is_alive(session, ALIVE_TIMEOUT) {
        Ok(Liveness::Dead) => {}
        Ok(Liveness::Alive(_)) => return ReopenOutcome::skipped("already open"),
        Ok(Liveness::Unknown) => return ReopenOutcome::skipped(UNKNOWN),
        Err(e) => {
            return ReopenOutcome::skipped(format!(
                "{UNKNOWN} ({e}); two processes on one session would make delivery refuse"
            ));
        }
    }
    // A worktree a close removed comes back below; on a dry run it is only
    // checked, so its folder is still missing after that.
    let adds_back = match needs_readd(ctx, member) {
        Ok(adds_back) => adds_back,
        Err(outcome) => return outcome,
    };
    // Before anything is added back: a resume of a session whose saved file
    // is gone fails later, or starts an empty session under the old id.
    // A restore's dry run plans every member, so it names each session.
    let planned = adds_back || opts.restored && opts.dry_run;
    match harness.session_saved(session) {
        Some(true) if planned => said.notes.push(format!("session {session} is saved")),
        Some(true) => {}
        Some(false) => {
            return ReopenOutcome::refused(format!(
                "its saved session {session} is gone, so it cannot be resumed; add a new member \
                 in its seat with teamwire launch --add"
            ));
        }
        None => said.warnings.push(format!(
            "{}: the harness cannot tell whether session {session} is still saved; reopen \
             resumes it anyway",
            member.role
        )),
    }
    if let Err(outcome) = readd(ctx, team, member, opts, said) {
        return outcome;
    }
    if !opts.dry_run {
        scratch_again(ctx, team, &member.role, &mut said.warnings);
    }
    if !(member.cwd.is_dir() || opts.dry_run && adds_back) {
        return ReopenOutcome::refused(format!(
            "its working directory {} is gone",
            member.cwd.display()
        ));
    }
    let launch = member_launch(
        ctx,
        &team.name,
        member,
        options,
        session,
        opts.state_dir.as_deref(),
    );
    let spec = match harness.resume_spec(&launch, session) {
        Ok(spec) => spec,
        Err(e) => {
            return ReopenOutcome::failed(format!("the harness could not build the resume: {e}"));
        }
    };
    if let Err(outcome) = reusable(&spec) {
        return outcome;
    }
    if !options.recorded {
        said.warnings.push(format!(
            "{} has no model or effort recorded (an older build started it), so it resumes on the harness's default",
            member.role
        ));
    }
    if opts.dry_run {
        return ReopenOutcome::Reopened;
    }
    let request = SpawnRequest {
        name: Address::of(&team.name, &member.role),
        title: member.title.clone(),
        team_title: team.title.clone(),
        // Reopen resumes the same session, so the same generation.
        generation: member.generation,
        cwd: member.cwd.clone(),
        argv: spec.argv,
        env: Vec::new(),
    };
    *ready = Some(Ready {
        harness,
        host,
        request,
        folder: member.repo.clone().unwrap_or_else(|| member.cwd.clone()),
    });
    ReopenOutcome::Reopened
}

const UNKNOWN: &str = "it is not known whether the session runs";

/// What a started member's harness needs to start one of its sessions again
/// with the per-run files launch wrote: the model and effort that
/// `member.started` recorded. The binary and the plugin switches are in
/// those files already, and a resume never writes them again. The files are
/// read in `state_dir` when given, else in `teams/<team>` under the home.
pub(crate) fn member_launch(
    ctx: &Ctx<'_>,
    team: &teamwire_core::TeamName,
    member: &Member,
    options: &RunOptions,
    session: &teamwire_core::SessionId,
    state_dir: Option<&std::path::Path>,
) -> MemberLaunch {
    let team_dir = state_dir.map_or_else(
        || ctx.home.join("teams").join(team.as_str()),
        std::path::Path::to_path_buf,
    );
    MemberLaunch::for_resume(
        &team_dir,
        team,
        member,
        session,
        (options.model.clone(), options.effort.clone()),
    )
}

/// Refuses a spec that needs what only launch had: an identity in the
/// host's environment (the token is not stored), or a per-run file that is
/// gone. The files are never written again; their token is a placeholder.
pub(crate) fn reusable(spec: &teamwire_core::LaunchSpec) -> Result<(), ReopenOutcome> {
    if spec.identity_channel == teamwire_core::IdentityChannel::HostEnv {
        return Err(ReopenOutcome::refused(
            "its identity travels in the host's environment and its token is not stored",
        ));
    }
    if let Some(file) = spec.files.iter().find(|f| !f.path.is_file()) {
        return Err(ReopenOutcome::refused(format!(
            "its file {} is missing",
            file.path.display()
        )));
    }
    Ok(())
}

/// A session that passed every check, with what its new tab needs.
pub(crate) struct Ready<'r> {
    pub(crate) harness: &'r dyn Harness,
    pub(crate) host: &'r dyn Host,
    pub(crate) request: SpawnRequest,
    /// Named in the advice when the folder's settings escalate the trust dialog.
    pub(crate) folder: PathBuf,
}

/// Opens one tab per entry, in order, and returns one result per entry. Tabs
/// open one at a time until one is up; the rest then open at the same time.
/// herdr puts a new tab beside a live agent of the team, so tabs opened
/// together before any is live would each start a workspace of their own.
fn open_all(ready: &[(Option<Role>, Ready<'_>)]) -> Vec<Result<Place, ReopenOutcome>> {
    let mut opened = Vec::with_capacity(ready.len());
    let mut rest = ready.iter();
    for (_, r) in rest.by_ref() {
        let result = open_place(r);
        let up = result.is_ok();
        opened.push(result);
        if up {
            break;
        }
    }
    let rest: Vec<_> = rest.collect();
    std::thread::scope(|s| {
        let threads: Vec<_> = rest
            .iter()
            .map(|entry| {
                let r = &entry.1;
                s.spawn(move || open_place(r))
            })
            .collect();
        opened.extend(threads.into_iter().map(|t| {
            t.join().unwrap_or_else(|_| {
                Err(ReopenOutcome::failed(
                    "the step that opened this tab stopped; look for a new tab in the host and \
                     close it before running reopen again",
                ))
            })
        }));
    });
    opened
}

/// Starts the request in a new tab and answers a plain folder-trust dialog as
/// launch does by default. On a failure after the spawn the new tab is
/// closed, as launch's undo does, so a second reopen cannot start the same
/// session twice. The stronger trust dialog is never answered.
pub(crate) fn open_place(r: &Ready<'_>) -> Result<Place, ReopenOutcome> {
    let place = match spawn(r.host, &r.request) {
        Ok(place) => place,
        Err(stop) if stop.refused => return Err(ReopenOutcome::Refused(stop.reason)),
        Err(stop) => return Err(ReopenOutcome::Failed(stop.reason)),
    };
    let failed = match r
        .harness
        .answer_startup(r.host, &place, TrustPolicy::Accept)
    {
        Ok(StartupOutcome::NoDialog | StartupOutcome::AnsweredPlainTrust) => return Ok(place),
        Ok(StartupOutcome::RefusedEscalated) => format!(
            "the folder's own settings ask for extra permissions, so the trust dialog was not \
             answered; open the member's harness yourself in {}, review and accept that dialog there, \
             then run reopen again",
            r.folder.display()
        ),
        Err(e) => format!("the trust step failed: {e}"),
    };
    Err(ReopenOutcome::Failed(close_new_tab(r, &place, &failed)))
}

/// Records a member's new place. It runs after its tab is up, so a failed
/// reopen leaves the old record as it was. A team a close locked meanwhile
/// gets no write, and the new tab is closed (CLS-3).
fn record_place(ctx: &mut Ctx<'_>, role: &Role, r: &Ready<'_>, place: &Place) -> ReopenOutcome {
    let mut closed = None;
    let written = ctx.store.write(|tx| {
        closed = not_open(&tx.reader())?;
        match closed {
            Some(_) => Ok(()),
            None => tx.set_member_place(role, place),
        }
    });
    match (written, closed) {
        (Ok(()), None) => ReopenOutcome::Reopened,
        (Ok(()), Some(state)) => ReopenOutcome::Refused(close_new_tab(
            r,
            place,
            &format!("team_closed: the team is {state}"),
        )),
        (Err(e), _) => ReopenOutcome::Failed(close_new_tab(
            r,
            place,
            &format!("the place could not be recorded: {e}"),
        )),
    }
}

/// Closes the tab a member had before reopen, once the new one runs and is
/// recorded: `close` knows only the recorded place, so the old tab would stay
/// as a dead `claude` and a bare shell. A tab the host no longer lists is
/// done. A tab that holds another live session is left open, and a failure to
/// close is a warning, never a failed reopen.
fn close_old_place(
    r: &Ready<'_>,
    member: &Member,
    old: &Place,
    new: &Place,
    warnings: &mut Vec<String>,
) {
    let role = &member.role;
    if old.id == new.id {
        return;
    }
    match r.host.list(CLOSE_TIMEOUT) {
        Ok(places) if !places.iter().any(|p| p.id == old.id) => return,
        Ok(_) => {}
        Err(e) => {
            warnings.push(format!(
                "{role}: reopened, but the old tab {} could not be checked ({e}); close it by hand if it is still there",
                old.id
            ));
            return;
        }
    }
    match r.host.occupant(old, CLOSE_TIMEOUT) {
        Ok(occupant) => {
            if let Some(other) = occupant
                .session
                .filter(|s| member.session_id.as_ref() != Some(s))
            {
                warnings.push(format!(
                    "{role}: reopened, but the old tab {} holds session {other}, so it was left open",
                    old.id
                ));
                return;
            }
        }
        Err(e) if e.code == teamwire_core::HostErrorCode::NotFound => return,
        Err(e) => {
            warnings.push(format!(
                "{role}: reopened, but who is in the old tab {} is not known ({e}), so it was left open",
                old.id
            ));
            return;
        }
    }
    match r.host.close(old, &r.request.name, CLOSE_TIMEOUT) {
        Ok(()) => {}
        Err(e) if e.code == teamwire_core::HostErrorCode::NotFound => {}
        Err(e) => warnings.push(format!(
            "{role}: reopened, but the old tab {} could not be closed ({e}); close it by hand",
            old.id
        )),
    }
}

/// Closes a tab reopen just opened, and says how that went after `failed`.
pub(crate) fn close_new_tab(r: &Ready<'_>, place: &Place, failed: &str) -> String {
    match r.host.close(place, &r.request.name, CLOSE_TIMEOUT) {
        Ok(()) => format!("{failed}; the new tab was closed"),
        Err(e) => format!(
            "{failed}; the new tab {} could not be closed ({e}): close it by hand before running \
             reopen again",
            place.id
        ),
    }
}
