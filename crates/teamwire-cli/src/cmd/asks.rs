//! `teamwire asks`: the questions the leads have for the user (ADR 0070).
//! Reads only. A member's session is refused: the texts are the lead's words
//! about members' work, and a fresh reviewer must not read them.

use std::process::ExitCode;

use serde::Serialize;
use serde_json::json;
use teamwire_core::{Ask, AskState, TeamName, TeamState, one_line};

use crate::cmd::shared::{
    STORE, fail, home_or_refuse, refuse_any_member, say, warn, with_read_ctx,
};
use crate::wiring::Wiring;
use crate::{AsksArgs, Global, USAGE};

/// The longest text printed for one field.
const FIELD_CHARS: usize = 2000;

#[derive(Serialize)]
struct Row {
    team: String,
    title: String,
    age_s: i64,
    #[serde(flatten)]
    ask: Ask,
}

pub(crate) fn run(args: &AsksArgs, global: &Global, wiring: &Wiring) -> ExitCode {
    if let Some(code) = refuse_any_member("asks") {
        return code;
    }
    let home = match home_or_refuse("asks", global) {
        Ok(home) => home,
        Err(code) => return code,
    };
    let names = match &args.team {
        Some(team) => match TeamName::parse(team) {
            Ok(team) => vec![team],
            Err(e) => return fail("asks", &e.to_string(), USAGE),
        },
        None => match teamwire_store::team_names(&home) {
            Ok(names) => names,
            Err(e) => return fail("asks", &e.to_string(), STORE),
        },
    };
    let mut rows: Vec<Row> = Vec::new();
    let mut code = ExitCode::SUCCESS;
    for name in &names {
        match with_read_ctx(global, wiring, name, |ctx| read(ctx, args)) {
            Ok(Ok((found, bad))) => {
                rows.extend(found);
                for row in bad {
                    warn(&format!("team {name}: an ask could not be read: {row}"));
                    code = ExitCode::from(STORE);
                }
            }
            Ok(Err(e)) => {
                warn(&format!("team {name} could not be read: {e}"));
                code = ExitCode::from(STORE);
            }
            Err(failed) => code = failed,
        }
    }
    rows.sort_by_key(|r| r.ask.asked_at);
    if args.json {
        say(&format!("{}\n", json!({ "asks": rows })));
        return code;
    }
    // A list that could not be read in full never claims there is nothing.
    if rows.is_empty() && code == ExitCode::SUCCESS {
        say("no open asks\n");
    }
    for row in &rows {
        say(&render(row));
    }
    code
}

/// The team's asks and the damaged rows. Without a named team, only an open
/// team counts: a closed one kept on disk waits for nobody.
fn read(
    ctx: &mut teamwire_store::Ctx<'_>,
    args: &AsksArgs,
) -> Result<(Vec<Row>, Vec<String>), String> {
    let (team, asks) = ctx
        .store
        .read(|tx| Ok((tx.team()?, tx.asks()?)))
        .map_err(|e| e.to_string())?;
    let Some(team) = team.filter(|t| args.team.is_some() || t.state != TeamState::Closed) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let now = ctx.clock.now();
    let rows = asks
        .items
        .into_iter()
        .filter(|a| args.all || a.state == AskState::Open)
        .map(|ask| Row {
            team: team.name.as_str().to_owned(),
            title: team.title.clone(),
            age_s: (now.unix_millis() - ask.asked_at.unix_millis()).max(0) / 1000,
            ask,
        })
        .collect();
    let bad = asks
        .bad
        .into_iter()
        .map(|b| format!("{}: {}", b.key, b.reason))
        .collect();
    Ok((rows, bad))
}

fn render(row: &Row) -> String {
    let line = |text: &str| one_line(text, FIELD_CHARS).into_string();
    let a = &row.ask;
    let link = a
        .link
        .as_ref()
        .map_or(String::new(), |l| format!("    link: {}\n", line(l)));
    let answer = a.answer.as_ref().map_or(String::new(), |answer| {
        let by = a
            .answered_by
            .map_or(String::new(), |by| format!(" (by {by})"));
        format!("    {}{by}: {}\n", a.state, line(answer))
    });
    format!(
        "{}  {}  {} {}m  {}\n    recommends: {}\n    blocks: {}\n{link}{answer}",
        row.team,
        a.display_id,
        a.state,
        row.age_s / 60,
        line(&a.text),
        line(&a.recommend),
        line(&a.blocks),
    )
}
