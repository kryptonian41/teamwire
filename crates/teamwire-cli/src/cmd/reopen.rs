//! `teamwire reopen`: resume the sessions of a team whose sessions are gone.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use teamwire_core::{Config, Role, TeamName};
use teamwire_launch::{
    ReopenError, ReopenOpts, ReopenOutcome, ReopenReport, RestoreEnv, RestoreError, RestoreOpts,
    RestoreReport, closed_refusal, reopen, restore,
};
use teamwire_store::{Ctx, Store};
use teamwire_watch::UndeliveredResult;

use crate::cmd::shared::{
    PARTIAL, REFUSED, STORE, fail, home_or_refuse, refuse_member, say, state_home, warn, with_ctx,
    with_read_ctx,
};
use crate::cmd::status::results_block;
use crate::wiring::Wiring;
use crate::{Global, ReopenArgs, USAGE};

pub(crate) fn run(args: &ReopenArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let ReopenArgs {
        team,
        role,
        dry_run,
        restore: restoring,
        archive,
        accept_moved,
        setup,
    } = args;
    let team = match TeamName::parse(team) {
        Ok(team) => team,
        Err(e) => return fail("reopen", &e.to_string(), USAGE),
    };
    let role = match role.as_deref().map(Role::parse).transpose() {
        Ok(role) => role,
        Err(e) => return fail("reopen", &e.to_string(), USAGE),
    };
    if let Some(code) = refuse_member("reopen") {
        return code;
    }
    let mut opts = ReopenOpts {
        role,
        dry_run: *dry_run,
        user_home: std::env::var_os("HOME").map(PathBuf::from),
        restored: false,
        accept_moved: *accept_moved,
        setup: setup.clone(),
        state_dir: None,
    };
    if *restoring {
        let restored = match restore_state(global, wiring, &team, archive.clone(), &opts) {
            Ok(report) => report,
            Err(code) => return code,
        };
        print_restored(&restored);
        opts.restored = true;
        if opts.dry_run {
            // Nothing was copied, so the members are planned from the
            // archive restore would copy.
            opts.state_dir = restored.archive;
        }
    } else if let Some(text) =
        // A closed team is named as closed, with its archive and the command
        // that brings it back, before the store is opened: after a full
        // close there is no store to open.
        state_home(global)
            .and_then(|home| closed_refusal(&home, &team, opts.role.as_ref()))
    {
        return fail("reopen", &text, REFUSED);
    }
    let work = |ctx: &mut Ctx<'_>| {
        let result = reopen(ctx, &opts);
        let unreceived = teamwire_watch::status_with(ctx, None).undelivered_results;
        // A restore makes the caller the lead, and a dry run of one would.
        (result, opts.restored || caller_is_lead(ctx), unreceived)
    };
    // A dry run writes nothing, not even the migration of an older database.
    let outcome = match (&opts.state_dir, opts.dry_run) {
        (Some(archive), true) => with_archive_ctx(global, wiring, archive, work),
        (_, true) => with_read_ctx(global, wiring, &team, work),
        (_, false) => with_ctx(global, wiring, &team, "reopen", work),
    };
    match outcome {
        Err(code) => code,
        Ok((Err(e), _, _)) => {
            let code = match e {
                ReopenError::Store(_) => STORE,
                ReopenError::NoTeam | ReopenError::NotOpen { .. } | ReopenError::NoMember(_) => {
                    REFUSED
                }
            };
            fail("reopen", &e.to_string(), code)
        }
        Ok((Ok(report), caller_is_lead, unreceived)) => {
            print_report(&team, &report, (caller_is_lead, opts.restored), &unreceived);
            if report.has_problem() {
                ExitCode::from(PARTIAL)
            } else {
                ExitCode::SUCCESS
            }
        }
    }
}

/// `--restore` up to the member step: the source, the caller, the archive's
/// check, the copy and the store write that opens the team.
fn restore_state(
    global: &Global,
    wiring: &Wiring,
    team: &TeamName,
    archive: Option<String>,
    opts: &ReopenOpts,
) -> Result<RestoreReport, ExitCode> {
    let home = home_or_refuse("reopen", global)?;
    let lookup = |name: &str| std::env::var(name).ok();
    let env = RestoreEnv {
        home: &home,
        registry: &wiring.registry,
        platform: wiring.platform.as_ref(),
        clock: &wiring.clock,
        caller: &lookup,
    };
    let ropts = RestoreOpts {
        archive,
        role: opts.role.clone(),
        dry_run: opts.dry_run,
    };
    match restore(&env, team, &ropts) {
        Ok(report) => Ok(report),
        Err(RestoreError::Refused(why)) => Err(fail("reopen", &why, REFUSED)),
        Err(RestoreError::Failed(why)) => Err(fail("reopen", &why, STORE)),
    }
}

/// Runs `f` on the database in the archive a dry run of `--restore` would
/// copy, opened read-only, as `with_read_ctx` runs it on the team's own.
fn with_archive_ctx<T>(
    global: &Global,
    wiring: &Wiring,
    archive: &Path,
    f: impl FnOnce(&mut Ctx<'_>) -> T,
) -> Result<T, ExitCode> {
    let home = home_or_refuse("reopen", global)?;
    let mut store = Store::open_read_only_at(&archive.join("team.db"))
        .map_err(|e| fail("reopen", &e.to_string(), STORE))?;
    let config = Config::default();
    let mut ctx = Ctx {
        home: &home,
        store: &mut store,
        registry: &wiring.registry,
        platform: wiring.platform.as_ref(),
        clock: &wiring.clock,
        config: &config,
    };
    Ok(f(&mut ctx))
}

fn print_restored(report: &RestoreReport) {
    let mut out = String::new();
    for line in &report.lines {
        out.push_str("restore: ");
        out.push_str(line);
        out.push('\n');
    }
    say(&out);
    for w in &report.warnings {
        warn(&format!("warning: {w}"));
    }
}

/// True when the calling session is the one the team records as its lead.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
fn caller_is_lead(ctx: &Ctx<'_>) -> bool {
    let Ok(Some(team)) = ctx.store.read(|tx| tx.team()) else {
        return false;
    };
    let Ok(harness) = ctx.registry.harness(&team.lead_harness) else {
        return false;
    };
    match (
        harness.caller_session(&|name| std::env::var(name).ok()),
        team.lead_session,
    ) {
        (Some(caller), Some(lead)) => caller.id == lead,
        _ => false,
    }
}

fn line(who: &str, outcome: &ReopenOutcome, dry_run: bool) -> String {
    match outcome {
        ReopenOutcome::Reopened if dry_run => format!("{who} would reopen\n"),
        ReopenOutcome::Reopened => format!("{who} reopened\n"),
        ReopenOutcome::Skipped(why) => format!("{who} skipped: {why}\n"),
        ReopenOutcome::Refused(why) => format!("{who} refused: {why}\n"),
        ReopenOutcome::Failed(why) => format!("{who} failed: {why}\n"),
    }
}

/// Prints reopen's report. `restored` is true after `--restore`, whose dry
/// run also copied nothing.
fn print_report(
    team: &TeamName,
    report: &ReopenReport,
    (caller_is_lead, restored): (bool, bool),
    unreceived: &[UndeliveredResult],
) {
    let mut out = String::new();
    for l in &report.lines {
        writeln!(out, "{l}").ok();
    }
    if let Some(lead) = &report.lead {
        out.push_str(&line("lead", lead, report.dry_run));
    }
    for (role, outcome) in &report.members {
        for (_, note) in report.notes.iter().filter(|(r, _)| r == role) {
            writeln!(out, "{role}: {note}").ok();
        }
        out.push_str(&line(role.as_str(), outcome, report.dry_run));
    }
    if report.dry_run && restored {
        out.push_str("dry run: nothing was copied, opened or written\n");
    } else if report.dry_run {
        out.push_str("dry run: nothing was opened and nothing was written\n");
    }
    say(&out);
    for w in &report.warnings {
        warn(&format!("warning: {w}"));
    }
    let results = results_block(unreceived);
    if !results.is_empty() {
        let mut block = results.join("\n");
        block.push_str(
            "\nthe lead should read those files: teamwire never sends a result again by itself\n",
        );
        writeln!(
            block,
            "after reading them, run: teamwire received {team} <role>..."
        )
        .ok();
        say(&block);
    }
    let mut tail = format!("watch: {}\n", report.watch_command);
    tail.push_str(
        "a member that was killed mid-turn sits idle until the lead sends it a reprompt or a note\n",
    );
    if !caller_is_lead {
        writeln!(
            tail,
            "results go to the reopened lead; to make this session the lead instead, run: \
             teamwire lead --adopt {team}"
        )
        .ok();
    }
    say(&tail);
}
