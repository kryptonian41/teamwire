//! `teamwire facts check`: runs the recheck of each selected fact and
//! exits 0 when every check that ran passed, 2 when any failed, 1 on a
//! refusal.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use teamwire_core::Mode;
use teamwire_facts::{CheckOutcome, CheckReport, CheckRequest, Select};

use super::{Access, At, caller, failed, refuse, team_info};
use crate::FactsCheckArgs;
use crate::cmd::shared::{STORE, fail, say};

pub(super) fn run(at: &At<'_>, a: &FactsCheckArgs) -> ExitCode {
    // `--team` here selects facts; it never changes who runs the check.
    let who = match caller(at, Access::Write, None, None) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    let select = match (&a.id, &a.team, &a.repo) {
        (Some(id), _, _) => Select::Id(id.clone()),
        (None, Some(team), _) => match team_info(at.env.home, team) {
            Ok(info) => Select::Team(info.ulid),
            Err(code) => return code,
        },
        (None, None, Some(repo)) => Select::Repo(repo.clone()),
        (None, None, None) => {
            return refuse("invalid.argument: name a fact, --team T or --repo PATH");
        }
    };
    // Only a pinned check needs the worktrees, and it must see all of them:
    // the one it cannot read may hold the pinned directory.
    let worktrees = if a.pinned_in.is_some() {
        match worktrees(at) {
            Ok(dirs) => dirs,
            Err(why) => {
                return refuse(&format!(
                    "invalid.argument: --pinned-in cannot be checked against every member's \
                     worktree: {why}"
                ));
            }
        }
    } else {
        Vec::new()
    };
    let req = CheckRequest {
        select,
        dir: a.in_dir.clone(),
        pinned: a.pinned_in.clone(),
        timeout: Duration::from_secs(a.timeout),
        worktrees,
    };
    match teamwire_facts::check(&at.env, &who, &req) {
        Ok(report) => {
            if a.json {
                match serde_json::to_string(&report) {
                    Ok(text) => say(&format!("{text}\n")),
                    Err(e) => return fail("facts", &e.to_string(), STORE),
                }
            } else {
                say(&render(&report));
            }
            u8::try_from(report.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from)
        }
        Err(e) => failed(&e),
    }
}

/// The worktree of every member of every open team: a pinned directory may
/// not be inside one. A team that cannot be read is an error, never an
/// empty list.
fn worktrees(at: &At<'_>) -> Result<Vec<PathBuf>, String> {
    let teams = teamwire_store::open_teams(at.env.home, None)
        .map_err(|e| format!("the teams could not be listed: {e}"))?;
    let mut dirs = Vec::new();
    for (name, read) in teams {
        let members = read.and_then(|open| match open {
            Some(open) => open.store.read(|tx| Ok(tx.members()?.items)),
            None => Ok(Vec::new()),
        });
        let members = members.map_err(|e| format!("team {name} could not be read: {e}"))?;
        dirs.extend(
            members
                .into_iter()
                .filter(|m| m.mode == Mode::Worktree)
                .map(|m| m.cwd),
        );
    }
    Ok(dirs)
}

/// One line per fact: `f001 passed at <commit> in 0 s`,
/// `f002 failed with exit 1 at <commit> in 0 s: <output>`, or
/// `f003 skipped: <reason>`.
pub(super) fn render(report: &CheckReport) -> String {
    let mut out = String::new();
    for line in &report.lines {
        let commit = line.commit.as_deref().unwrap_or("no commit");
        let text = match &line.outcome {
            CheckOutcome::Passed => format!(
                "{} passed at {commit} in {} s",
                line.display_id, line.seconds
            ),
            CheckOutcome::Failed { exit_code } => format!(
                "{} failed with exit {exit_code} at {commit} in {} s: {}",
                line.display_id, line.seconds, line.output
            ),
            CheckOutcome::Skipped { reason } => format!("{} skipped: {reason}", line.display_id),
        };
        out.push_str(&text);
        out.push('\n');
    }
    if report.lines.is_empty() {
        out.push_str("no fact to check\n");
    }
    out
}
