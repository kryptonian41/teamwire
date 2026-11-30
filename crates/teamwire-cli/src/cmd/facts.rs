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

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use teamwire_core::{Actor, Role, TeamName};
use teamwire_facts::{Caller, FactError, FactsEnv, TeamInfo};
use teamwire_msg::CallerEnv;
use teamwire_store::{Ctx, Store, StoreError, newest_archive};

use crate::cmd::shared::{
    Opening, REFUSED, STORE, caller_env, fail, home_or_refuse, with_ctx_using, with_read_ctx,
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

/// Whether the caller's proof may record a refusal in the team's store: a
/// write does, a read changes nothing (WAT-11).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    Read,
    Write,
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
    if identity.is_member_session() {
        if access == Access::Write && repo.is_some() {
            return Err(refuse(
                "invalid.argument: a member writes in its own cwd; leave out --repo",
            ));
        }
        let caller = member(at, &identity, access)?;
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

/// A member proven by its token, with its row and its team's as they are
/// now. The store is closed when this returns.
fn member(at: &At<'_>, identity: &CallerEnv, access: Access) -> Result<Caller, ExitCode> {
    let (Some(team), Some(role), Some(_)) = (&identity.team, &identity.role, &identity.token)
    else {
        return Err(refuse(
            "refused.identity: TEAMWIRE_TEAM, TEAMWIRE_ROLE and TEAMWIRE_TOKEN are not all set",
        ));
    };
    let (Ok(team), Ok(role)) = (TeamName::parse(team), Role::parse(role)) else {
        return Err(refuse(
            "refused.identity: the team or role name is not valid",
        ));
    };
    let rows = |ctx: &mut Ctx<'_>| -> Result<Caller, ExitCode> {
        let proved = if access == Access::Write {
            teamwire_msg::prove_actor_logged(ctx, identity)
        } else {
            teamwire_msg::prove_actor(ctx, identity)
        };
        if proved.ok() != Some(Actor::Member(role.clone())) {
            return Err(refuse(
                "refused.identity: the token does not belong to this member",
            ));
        }
        match ctx.store.read(|tx| Ok((tx.member(&role)?, tx.team()?))) {
            Ok((Some(member), Some(row))) => Ok(Caller::Member {
                member: Box::new(member),
                team: TeamInfo::from(&row),
            }),
            Ok(_) => Err(refuse(&format!(
                "refused.identity: no member {role} in team {team}"
            ))),
            Err(e) => Err(fail(COMMAND, &e.to_string(), STORE)),
        }
    };
    let opened = if access == Access::Write {
        let opening = Opening {
            command: COMMAND,
            refusal_prefix: "refused.identity: ",
            ..Opening::default()
        };
        with_ctx_using(at.global, at.wiring, &team, "facts", opening, rows)
    } else {
        with_read_ctx(at.global, at.wiring, &team, rows)
    };
    opened.and_then(|r| r)
}

/// The team `name` from its running store, else from its newest archive,
/// read in its own read transaction.
pub(super) fn team_info(home: &Path, name: &str) -> Result<TeamInfo, ExitCode> {
    let team = TeamName::parse(name)
        .map_err(|e| refuse(&format!("invalid.argument: --team {name}: {e}")))?;
    let path: PathBuf = match Store::open_read_only(home, &team) {
        Ok(store) => return row_of(&store, &team),
        Err(StoreError::NoDatabase { .. }) => {
            let mut errors = Vec::new();
            match newest_archive(home, &team, &mut errors) {
                Some(db) => db.path,
                None => {
                    return Err(refuse(&format!(
                        "invalid.argument: no team {team} under {}",
                        home.display()
                    )));
                }
            }
        }
        Err(e) => return Err(fail(COMMAND, &e.to_string(), STORE)),
    };
    match Store::open_read_only_at(&path) {
        Ok(store) => row_of(&store, &team),
        Err(e) => Err(fail(COMMAND, &e.to_string(), STORE)),
    }
}

fn row_of(store: &Store, team: &TeamName) -> Result<TeamInfo, ExitCode> {
    match store.read(|tx| Ok(tx.team()?.map(|row| TeamInfo::from(&row)))) {
        Ok(Some(info)) => Ok(info),
        Ok(None) => Err(refuse(&format!(
            "invalid.argument: team {team} has no team row"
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
