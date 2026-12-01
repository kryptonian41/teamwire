//! `teamwire facts`: the fact sheet's commands (ADR 0063). This file works
//! out who calls: a process with no member identity is the user at a
//! terminal (`Caller::Shell`), and a member is proven by its token as
//! `teamwire send` proves it. The rules live in `teamwire-facts`.
//!
//! Never: hold `team.db` open while `facts.db` is written (ADR 0016). The
//! member and team rows are read in one read transaction of the team's
//! store, which closes before the service runs.

mod check;
mod read;
mod write;

use std::path::Path;
use std::process::ExitCode;

use teamwire_core::TeamName;
use teamwire_facts::{Caller, FactError, FactsEnv, TeamInfo};

pub(super) use crate::cmd::shared::Access;
use crate::cmd::shared::{
    REFUSED, STORE, caller_env, claims_member, fail, home_or_refuse, proven_member,
};
use crate::wiring::Wiring;
use crate::{FactsArgs, FactsCommand, Global};

const COMMAND: &str = "facts";

pub(crate) fn run(args: &FactsArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let home = match home_or_refuse(COMMAND, global) {
        Ok(home) => home,
        Err(code) => return code,
    };
    let env = FactsEnv {
        home: &home,
        platform: wiring.platform.as_ref(),
        clock: &wiring.clock,
    };
    let at = At {
        global,
        wiring,
        env,
    };
    match &args.command {
        FactsCommand::List(a) => read::list(&at, a),
        FactsCommand::Show(a) => read::show(&at, a),
        FactsCommand::Add(a) => write::add(&at, a),
        FactsCommand::Update(a) => write::update(&at, a),
        FactsCommand::Retire(a) => write::retire(&at, a),
        FactsCommand::Accept(a) => write::accept(&at, a),
        FactsCommand::Reject(a) => write::reject(&at, a),
        FactsCommand::Purge(a) => write::purge(&at, a),
        FactsCommand::Check(a) => check::run(&at, a),
    }
}

/// What every subcommand runs with.
pub(super) struct At<'a> {
    global: &'a Global,
    wiring: &'a Wiring,
    env: FactsEnv<'a>,
}

/// Who calls. A process that carries any member variable must prove itself
/// as that member; it never falls back to the user.
pub(super) fn caller(
    at: &At<'_>,
    access: Access,
    team: Option<&str>,
    repo: Option<&Path>,
) -> Result<Caller, ExitCode> {
    let identity = caller_env(None);
    if claims_member(&identity) {
        if access == Access::Write && repo.is_some() {
            return Err(refuse(
                "invalid.argument: a member writes in its own cwd; leave out --repo",
            ));
        }
        let caller = proven_member(
            at.global,
            at.wiring,
            COMMAND,
            &identity,
            access,
            |tx, role| {
                Ok(match (tx.member(role)?, tx.team()?) {
                    (Some(member), Some(row)) => Some(Caller::Member {
                        member: Box::new(member),
                        team: TeamInfo::from(&row),
                    }),
                    _ => None,
                })
            },
        )?;
        if access == Access::Write
            && let Some(named) = team
            && caller.team().is_some_and(|t| t.name.as_str() != named)
        {
            return Err(refuse(
                "invalid.argument: a member writes for its own team; leave out --team",
            ));
        }
        return Ok(caller);
    }
    let team = team.map(|name| team_info(at.env.home, name)).transpose()?;
    let dir = match repo {
        Some(path) => Some(path.to_path_buf()),
        None => std::env::current_dir().ok(),
    };
    Ok(Caller::Shell { team, dir })
}

/// The team `name` from its running store, else from its newest archive.
pub(super) fn team_info(home: &Path, name: &str) -> Result<TeamInfo, ExitCode> {
    let team = TeamName::parse(name)
        .map_err(|e| refuse(&format!("invalid.argument: --team {name}: {e}")))?;
    match TeamInfo::find(home, &team) {
        Ok(Some(info)) => Ok(info),
        Ok(None) => Err(refuse(&format!(
            "invalid.argument: no team {team} under {}",
            home.display()
        ))),
        Err(e) => Err(fail(COMMAND, &e.to_string(), STORE)),
    }
}

/// A refusal: printed with its code, exit 1.
pub(super) fn refuse(message: &str) -> ExitCode {
    fail(COMMAND, message, REFUSED)
}

/// The exit for a failed service call: 1 for a refusal, 6 for the store.
pub(super) fn failed(e: &FactError) -> ExitCode {
    match e {
        FactError::Refused(_) => refuse(&e.to_string()),
        FactError::Store(_) => fail(COMMAND, &format!("{}: {e}", e.code()), STORE),
    }
}
