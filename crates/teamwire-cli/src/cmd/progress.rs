//! `teamwire progress`: the lead saves where the work stands, and the user or
//! a manager session reads it (ADR 0072). A member's session is refused: the
//! texts are the lead's words about members' work, and a fresh reviewer must
//! not read them.

use std::process::ExitCode;

use serde_json::json;
use teamwire_core::{Clock as _, Progress, TeamName, one_line};
use teamwire_msg::{ProgressInput, save_progress};
use teamwire_store::Store;
use teamwire_watch::ProgressView;

use crate::cmd::ask::{ask_error_code, prove_the_lead};
use crate::cmd::events::locate;
use crate::cmd::shared::{
    REFUSED, STORE, fail, home_or_refuse, refuse_any_member, say, warn, with_ctx,
};
use crate::cmd::status::minutes;
use crate::wiring::Wiring;
use crate::{Global, ProgressArgs, USAGE};

/// The longest text printed for one field.
const FIELD_CHARS: usize = 2000;

pub(crate) fn run(args: &ProgressArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let team = match TeamName::parse(&args.team) {
        Ok(team) => team,
        Err(e) => return fail("progress", &e.to_string(), USAGE),
    };
    if let Some(code) = refuse_any_member("progress") {
        return code;
    }
    match (&args.now, &args.changed, &args.next) {
        (Some(now), Some(changed), Some(next)) => {
            let input = ProgressInput {
                goal: args.goal.clone(),
                now: now.clone(),
                changed: changed.clone(),
                next: next.clone(),
            };
            save(&team, &input, global, wiring)
        }
        _ => show(&team, args, global, wiring),
    }
}

fn save(team: &TeamName, input: &ProgressInput, global: &Global, wiring: &Wiring) -> ExitCode {
    let done = with_ctx(global, wiring, team, "progress", |ctx| {
        prove_the_lead(ctx)?;
        save_progress(ctx, input)
    });
    match done {
        Err(code) => code,
        Ok(Err(e)) => fail("progress", &e.to_string(), ask_error_code(&e)),
        Ok(Ok(())) => {
            say("saved\n");
            ExitCode::SUCCESS
        }
    }
}

/// The updates of a live team, or of an archive: a closed team's history is
/// what a user reads after an away run.
fn show(team: &TeamName, args: &ProgressArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    let home = match home_or_refuse("progress", global) {
        Ok(home) => home,
        Err(code) => return code,
    };
    let mut problems = Vec::new();
    let source = match locate(&home, team, args.archive.as_deref(), &mut problems) {
        Ok(source) => source,
        Err(message) => return fail("progress", &message, REFUSED),
    };
    let limit = if args.all { u32::MAX } else { 1 };
    let now = wiring.clock.now();
    let read = Store::open_read_only_at(&source.db).and_then(|store| {
        store.read(|tx| {
            let found = tx.progress(limit)?;
            let mut views = Vec::new();
            for p in found.items {
                views.push(teamwire_watch::progress_view(tx, p, now)?);
            }
            Ok((views, found.bad, tx.team()?.map(|t| t.name)))
        })
    });
    let (views, bad, named) = match read {
        Err(e) => return fail("progress", &e.to_string(), STORE),
        Ok(found) => found,
    };
    if let Some(archive) = &source.archive
        && named.as_ref() != Some(team)
    {
        let why = format!("archive {archive} is not an archive of team {team}");
        return fail("progress", &why, REFUSED);
    }
    if source.unchecked {
        problems.push("the archive has no SHA256SUMS file: the copy may be incomplete".to_owned());
    }
    for problem in &problems {
        warn(problem);
    }
    for row in &bad {
        warn(&format!(
            "an update could not be read: {}: {}",
            row.key, row.reason
        ));
    }
    if args.json {
        say(&format!(
            "{}\n",
            json!({ "archive": source.archive, "progress": views })
        ));
    } else {
        if let Some(archive) = &source.archive {
            say(&format!("team {team} is closed; from archive {archive}\n"));
        }
        if views.is_empty() && bad.is_empty() {
            say("no progress update yet\n");
        } else {
            say(&views.iter().map(render).collect::<Vec<_>>().join("\n"));
        }
    }
    if bad.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(STORE)
    }
}

/// `saved 40m ago, 2 results since`: how far behind the update may be.
pub(crate) fn freshness(view: &ProgressView) -> String {
    let results = match view.results_since {
        1 => "1 result".to_owned(),
        n => format!("{n} results"),
    };
    format!("saved {} ago, {results} since", minutes(view.age_s))
}

fn render(view: &ProgressView) -> String {
    let line = |text: &str| one_line(text, FIELD_CHARS).into_string();
    let Progress {
        goal,
        now,
        changed,
        next,
        saved_at,
        ..
    } = &view.update;
    format!(
        "{saved_at} ({})\n  Goal:     {}\n  Now:      {}\n  Changed:  {}\n  Next:     {}\n",
        freshness(view),
        line(goal),
        line(now),
        line(changed),
        line(next),
    )
}
