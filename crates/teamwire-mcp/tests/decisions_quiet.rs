//! `team_decisions` and the quiet rule (ADR 0066), through a real `rmcp`
//! client: a quiet member other than the closer sees only the blocks
//! recorded before it launched, in its own team, another running team and
//! an archive, and a damaged row never shows it every block.
#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods,
    reason = "a test indexes the JSON it checks and writes the reports a member would write"
)]

#[expect(dead_code, reason = "this file uses part of the shared rig")]
#[path = "support/rig.rs"]
mod rig;

#[path = "support/decisions_kit.rs"]
mod kit;

use serde_json::{Value, json};
use teamwire_core::{Clock as _, MemberKind, Role};
use teamwire_mcp::McpCaller;

use kit::{add_team, complete, report, tick, with_blocks};
use rig::{Client, Rig, call, ok, refused, token_of};

/// What `client` reads of its own team: the roles with blocks.
async fn seen(client: &Client) -> Vec<String> {
    let result = call(client, "team_decisions", json!({})).await;
    with_blocks(ok(&result), "alpha")
}

#[tokio::test]
async fn a_reviewer_launched_after_the_implementers_done_sees_its_block_until_it_works_again() {
    let mut rig = Rig::new();
    rig.add_member("impl", MemberKind::Implementer);
    report(
        &rig.home.path().join("teams/alpha"),
        "impl",
        "## Decisions I made\n- used a table\n",
    );
    tick(&rig);
    complete(&mut rig.store, "impl", rig.clock.now());
    tick(&rig);
    rig.add_member("rev", MemberKind::Reviewer);
    let rev = rig.member_client("rev", &token_of("rev")).await;
    assert_eq!(seen(&rev).await, ["impl"]);

    // A reprompt starts a generation in which `impl` may rewrite its report,
    // so nothing ties the report to a time before the reviewer launched.
    tick(&rig);
    let role = Role::parse("impl").unwrap();
    let at = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(at, &role, "m001"))
        .unwrap();
    let result = call(&rev, "team_decisions", json!({})).await;
    let members: Vec<&str> = ok(&result)["teams"][0]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["role"].as_str().unwrap())
        .collect();
    // A hidden member is left out, as `role` leaves out the others. The
    // reviewer has recorded nothing itself yet, so it is left out too.
    assert_eq!(members, Vec::<&str>::new());
    tick(&rig);
    complete(&mut rig.store, "impl", rig.clock.now());
    assert_eq!(seen(&rev).await, Vec::<String>::new());
    let lead = rig.client(McpCaller::Lead).await;
    let result = call(&lead, "team_decisions", json!({"team": "alpha"})).await;
    assert_eq!(with_blocks(ok(&result), "alpha"), ["impl"]);
}

#[tokio::test]
async fn readers_launched_together_never_see_each_other_and_their_reconciler_sees_both() {
    let mut rig = Rig::new();
    rig.add_member("ra", MemberKind::Reviewer);
    rig.add_member("rb", MemberKind::Reviewer);
    let dir = rig.home.path().join("teams/alpha");
    let ra = rig.member_client("ra", &token_of("ra")).await;
    let rb = rig.member_client("rb", &token_of("rb")).await;
    report(&dir, "ra", "## Decisions I made\n- a's finding\n");
    report(&dir, "rb", "## Decisions I made\n- b's finding\n");
    // Before either reports, and after both did.
    for _ in 0..2 {
        assert_eq!(seen(&ra).await, Vec::<String>::new());
        assert_eq!(seen(&rb).await, Vec::<String>::new());
        tick(&rig);
        complete(&mut rig.store, "ra", rig.clock.now());
        complete(&mut rig.store, "rb", rig.clock.now());
    }
    tick(&rig);
    rig.add_member("rec", MemberKind::Reconciler);
    let rec = rig.member_client("rec", &token_of("rec")).await;
    assert_eq!(seen(&rec).await, ["ra", "rb"]);
}

#[tokio::test]
async fn a_quiet_member_sees_another_teams_block_only_when_recorded_before_it_launched() {
    let mut rig = Rig::new();
    let shared = rig.home.path().join("work/rev");
    // beta's member reports before the reviewer launches, gamma's after.
    let mut beta = add_team(&rig, "beta", &shared);
    report(
        &rig.home.path().join("teams/beta"),
        "db",
        "## Decisions I made\n- x marks beta\n",
    );
    complete(&mut beta, "db", rig.clock.now());
    tick(&rig);
    rig.add_member("rev", MemberKind::Reviewer);
    tick(&rig);
    let mut gamma = add_team(&rig, "gamma", &shared);
    report(
        &rig.home.path().join("teams/gamma"),
        "db",
        "## Decisions I made\n- x marks gamma\n",
    );
    complete(&mut gamma, "db", rig.clock.now());

    let rev = rig.member_client("rev", &token_of("rev")).await;
    let lead = rig.client(McpCaller::Lead).await;
    let teams = |out: &Value| -> Vec<String> {
        out["teams"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["team"].as_str().unwrap().to_owned())
            .collect()
    };
    let grep = json!({"grep": "x marks"});
    let lead_grep = json!({"team": "alpha", "grep": "x marks"});
    let result = call(&rev, "team_decisions", grep.clone()).await;
    assert_eq!(teams(ok(&result)), ["beta"]);
    let result = call(&rev, "team_decisions", json!({"of": "gamma"})).await;
    assert_eq!(with_blocks(ok(&result), "gamma"), Vec::<String>::new());
    let result = call(&lead, "team_decisions", lead_grep.clone()).await;
    assert_eq!(teams(ok(&result)), ["beta", "gamma"]);

    // Archived, gamma's block keeps the time of the completion that
    // recorded it.
    let archived = rig.home.path().join("archive/gamma-2026-09-30");
    std::fs::create_dir_all(&archived).unwrap();
    gamma.backup_to(&archived.join("team.db")).unwrap();
    std::fs::write(archived.join("SHA256SUMS"), b"").unwrap();
    report(&archived, "db", "## Decisions I made\n- x marks gamma\n");
    drop(gamma);
    std::fs::remove_dir_all(rig.home.path().join("teams/gamma")).unwrap();
    let result = call(&rev, "team_decisions", grep).await;
    assert_eq!(teams(ok(&result)), ["beta"]);
    let result = call(&lead, "team_decisions", lead_grep).await;
    assert_eq!(teams(ok(&result)), ["beta", "gamma"]);
    assert_eq!(ok(&result)["teams"][1]["live"], false);
}

#[tokio::test]
async fn a_reprompt_of_the_quiet_member_does_not_move_its_launch() {
    let mut rig = Rig::new();
    rig.add_member("impl", MemberKind::Implementer);
    rig.add_member("rev", MemberKind::Reviewer);
    report(
        &rig.home.path().join("teams/alpha"),
        "impl",
        "## Decisions I made\n- used a table\n",
    );
    tick(&rig);
    complete(&mut rig.store, "impl", rig.clock.now());
    // The reviewer's second generation starts after `impl` reported; its
    // launch is still the start of its first.
    tick(&rig);
    let role = Role::parse("rev").unwrap();
    let at = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(at, &role, "m001"))
        .unwrap();
    let rev = rig.member_client("rev", &token_of("rev")).await;
    assert_eq!(seen(&rev).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_damaged_completion_hides_its_teams_blocks_from_a_quiet_member_and_says_so() {
    let mut rig = Rig::new();
    rig.add_member("impl", MemberKind::Implementer);
    rig.add_member("web", MemberKind::Implementer);
    report(
        &rig.home.path().join("teams/alpha"),
        "impl",
        "## Decisions I made\n- used a table\n",
    );
    tick(&rig);
    complete(&mut rig.store, "impl", rig.clock.now());
    complete(&mut rig.store, "web", rig.clock.now());
    tick(&rig);
    rig.add_member("rev", MemberKind::Reviewer);
    let rev = rig.member_client("rev", &token_of("rev")).await;
    assert_eq!(seen(&rev).await, ["impl"]);

    // A damaged row may be anyone's newest completion, so no report of the
    // team is tied to a time.
    rig.store
        .write(|tx| {
            tx.connection().execute(
                "UPDATE completions SET created_at = 'not a time' WHERE role = 'web'",
                (),
            )?;
            Ok(())
        })
        .unwrap();
    let result = call(&rev, "team_decisions", json!({})).await;
    assert_eq!(with_blocks(ok(&result), "alpha"), Vec::<String>::new());
    assert_eq!(ok(&result)["errors"].as_array().unwrap().len(), 1);
    // The lead reads no completion, so the damage changes nothing for it.
    let lead = rig.client(McpCaller::Lead).await;
    let result = call(&lead, "team_decisions", json!({"team": "alpha"})).await;
    assert_eq!(with_blocks(ok(&result), "alpha"), ["impl"]);
    assert_eq!(ok(&result)["errors"], json!([]));
}

#[tokio::test]
async fn a_damaged_launch_event_fails_only_a_quiet_caller() {
    let mut rig = Rig::new();
    rig.add_member("impl", MemberKind::Implementer);
    rig.add_member("clo", MemberKind::Closer);
    rig.add_member("rev", MemberKind::Reviewer);
    report(
        &rig.home.path().join("teams/alpha"),
        "impl",
        "## Decisions I made\n- used a table\n",
    );
    tick(&rig);
    complete(&mut rig.store, "impl", rig.clock.now());
    rig.store
        .write(|tx| {
            tx.connection().execute(
                "UPDATE events SET time = 'yesterday' WHERE type = 'member.creating'",
                (),
            )?;
            Ok(())
        })
        .unwrap();
    // Only a quiet caller needs its launch, so the damage changes nothing
    // for the others.
    for name in ["impl", "clo"] {
        let client = rig.member_client(name, &token_of(name)).await;
        assert_eq!(seen(&client).await, ["impl"], "{name}");
    }
    // A quiet caller whose launch cannot be read gets an error, never every
    // block.
    let rev = rig.member_client("rev", &token_of("rev")).await;
    let result = call(&rev, "team_decisions", json!({})).await;
    assert_eq!(refused(&result), "internal");
}
