//! `team_decisions` through a real `rmcp` client: the caller is proven like
//! `team_log`, every kind of member and the lead may call it, a quiet member
//! other than the closer sees only blocks recorded before it launched
//! (ADR 0064), and the result is the JSON of `teamwire decisions --json`.
#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods,
    reason = "a test indexes the JSON it checks and writes the reports a member would write"
)]

#[expect(dead_code, reason = "this file uses part of the shared rig")]
#[path = "support/rig.rs"]
mod rig;

use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use teamwire_core::{
    Clock as _, CompletionStatus, FinalSource, HarnessId, HostId, LeadRoute, MemberKind, Mode,
    Role, TeamName, Timestamp,
};
use teamwire_mcp::McpCaller;
use teamwire_store::{NewCompletion, NewMember, NewTeam, Store};

use rig::{Client, Rig, call, ok, refused, token_of, two_members};

fn report(dir: &Path, role: &str, text: &str) {
    let reports = dir.join("reports");
    std::fs::create_dir_all(&reports).unwrap();
    std::fs::write(reports.join(format!("{role}.md")), text).unwrap();
}

/// `role` finishes its current generation at `at`: its completion is stored.
fn complete(store: &mut Store, role: &str, at: Timestamp) {
    let role = Role::parse(role).unwrap();
    let generation = store
        .read(|tx| tx.member(&role))
        .unwrap()
        .unwrap()
        .generation;
    store
        .write(|tx| {
            tx.insert_completion(
                at,
                &NewCompletion {
                    role: role.clone(),
                    generation,
                    status: CompletionStatus::Done,
                    summary: "done".to_owned(),
                    final_message: None,
                    final_source: FinalSource::None,
                },
            )
        })
        .unwrap();
}

/// A second passes, so what happens next is after what came before.
fn tick(rig: &Rig) {
    rig.clock.advance(Duration::from_secs(1));
}

/// The roles `team` lists with at least one block, in `out`'s order.
fn with_blocks(out: &Value, team: &str) -> Vec<String> {
    out["teams"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["team"] == team)
        .flat_map(|t| t["members"].as_array().unwrap())
        .filter(|m| !m["blocks"].as_array().unwrap().is_empty())
        .map(|m| m["role"].as_str().unwrap().to_owned())
        .collect()
}

/// What `client` reads of its own team: the roles with blocks.
async fn seen(client: &Client) -> Vec<String> {
    let result = call(client, "team_decisions", json!({})).await;
    with_blocks(ok(&result), "alpha")
}

/// A second team `beta` with one member working in `repo`.
fn add_team(rig: &Rig, name: &str, repo: &std::path::Path) -> Store {
    let team = TeamName::parse(name).unwrap();
    let at = rig.clock.now();
    let mut store = Store::open(rig.home.path(), &team).unwrap();
    store
        .write(|tx| {
            tx.create_team(
                at,
                &NewTeam {
                    name: team.clone(),
                    title: name.to_owned(),
                    lead_harness: HarnessId::from_static("fake"),
                    lead_host: HostId::from_static("fake"),
                    lead_route: LeadRoute::Sink,
                    lead_session: None,
                },
            )?;
            tx.insert_member(
                at,
                &NewMember {
                    role: Role::parse("db").unwrap(),
                    title: "the database".to_owned(),
                    kind: MemberKind::Implementer,
                    mode: Mode::Pane,
                    harness: HarnessId::from_static("fake"),
                    host: HostId::from_static("fake"),
                    cwd: repo.to_path_buf(),
                    repo: None,
                    branch: None,
                    base: None,
                    base_sha: None,
                    check: None,
                    owns: vec![],
                    deadline_s: 1800,
                },
            )
        })
        .unwrap();
    store
}

#[tokio::test]
async fn a_member_reads_its_own_team_by_default() {
    let (rig, api, _web) = two_members().await;
    let dir = rig.home.path().join("teams/alpha");
    report(&dir, "web", "## Decisions I made\n- used a table\n");
    let result = call(&api, "team_decisions", json!({})).await;
    let out = ok(&result);
    assert_eq!(out["errors"], json!([]));
    assert!(out.get("truncated").is_none());
    let team = &out["teams"][0];
    assert_eq!(team["team"], "alpha");
    let web = team["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["role"] == "web")
        .unwrap();
    assert_eq!(web["blocks"][0]["text"], "- used a table");
    assert_eq!(web["blocks"][0]["heading"], "## Decisions I made");
}

#[tokio::test]
async fn every_kind_of_member_and_the_lead_may_read() {
    let mut rig = Rig::new();
    let kinds = [
        ("impl", MemberKind::Implementer),
        ("rev", MemberKind::Reviewer),
        ("inv", MemberKind::Investigator),
        ("clo", MemberKind::Closer),
    ];
    for (name, kind) in kinds {
        rig.add_member(name, kind);
    }
    // `impl` reports after every member launched.
    tick(&rig);
    report(
        &rig.home.path().join("teams/alpha"),
        "impl",
        "## Decisions I made\n- used a table\n",
    );
    complete(&mut rig.store, "impl", rig.clock.now());
    for (name, kind) in kinds {
        let client = rig.member_client(name, &token_of(name)).await;
        let result = call(&client, "team_decisions", json!({})).await;
        let out = ok(&result);
        assert_eq!(out["teams"][0]["team"], "alpha", "{name}");
        // The reviewer launched before `impl` recorded its block, so the
        // block is hidden from it. The closer, like a member that is not
        // quiet, sees every block.
        let sees = kind != MemberKind::Reviewer;
        assert_eq!(with_blocks(out, "alpha") == ["impl"], sees, "{name}");
    }
    let lead = rig.client(McpCaller::Lead).await;
    let result = call(&lead, "team_decisions", json!({"team": "alpha"})).await;
    assert_eq!(ok(&result)["teams"][0]["team"], "alpha");
    assert_eq!(with_blocks(ok(&result), "alpha"), ["impl"]);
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
async fn of_reads_another_team_and_grep_reaches_an_archive() {
    let (rig, api, _web) = two_members().await;
    let beta = add_team(&rig, "beta", &rig.home.path().join("work/api"));
    report(
        &rig.home.path().join("teams/beta"),
        "db",
        "Decisions I made:\n- chose WAL mode\n",
    );
    let result = call(&api, "team_decisions", json!({"of": "beta"})).await;
    assert_eq!(
        ok(&result)["teams"][0]["members"][0]["blocks"][0]["text"],
        "- chose WAL mode"
    );

    // A closed team: its folder is moved to the archive, with a checksum file.
    let archived = rig.home.path().join("archive/gamma-2026-09-30");
    std::fs::create_dir_all(&archived).unwrap();
    beta.backup_to(&archived.join("team.db")).unwrap();
    std::fs::write(archived.join("SHA256SUMS"), b"").unwrap();
    report(
        &archived,
        "db",
        "## Decisions I made\n- the archive says wal too\n",
    );
    std::fs::remove_dir_all(rig.home.path().join("teams/beta")).unwrap();
    let result = call(&api, "team_decisions", json!({"grep": "WAL"})).await;
    let out = ok(&result);
    assert_eq!(out["teams"].as_array().unwrap().len(), 1);
    assert_eq!(out["teams"][0]["live"], false);
}

#[tokio::test]
async fn limit_cuts_the_blocks_and_says_so() {
    let (rig, api, _web) = two_members().await;
    let dir = rig.home.path().join("teams/alpha");
    report(
        &dir,
        "api",
        "## Decisions I made\n- a\n## Decisions I made\n- b\n## Decisions I made\n- c\n",
    );
    let result = call(&api, "team_decisions", json!({"limit": 2, "role": "api"})).await;
    let out = ok(&result);
    assert_eq!(out["truncated"], true);
    assert_eq!(
        out["teams"][0]["members"][0]["blocks"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test]
async fn an_unknown_team_and_a_wrong_token_are_refused() {
    let (rig, api, _web) = two_members().await;
    let result = call(&api, "team_decisions", json!({"of": "nope"})).await;
    assert_eq!(refused(&result), "refused.unknown_team");
    let intruder = rig.member_client("api", "not-the-token").await;
    let result = call(&intruder, "team_decisions", json!({})).await;
    assert_eq!(refused(&result), "refused.identity");
}

#[tokio::test]
async fn ref_picks_teams_by_provider_and_id() {
    let (rig, api, _web) = two_members().await;
    let mut beta = add_team(&rig, "beta", &rig.home.path().join("work/api"));
    beta.write(|tx| {
        tx.set_refs(&[teamwire_core::TicketRef {
            provider: "linear".to_owned(),
            id: "GKA-580".to_owned(),
        }])
    })
    .unwrap();
    report(
        &rig.home.path().join("teams/beta"),
        "db",
        "## Decisions I made\n- x\n",
    );
    let result = call(&api, "team_decisions", json!({"ref": "linear:gka-580"})).await;
    let out = ok(&result);
    assert_eq!(out["teams"].as_array().unwrap().len(), 1);
    assert_eq!(out["teams"][0]["team"], "beta");
    assert_eq!(
        out["teams"][0]["refs"][0],
        json!({"provider": "linear", "id": "GKA-580"})
    );
    let result = call(&api, "team_decisions", json!({"ref": "jira:GKA-580"})).await;
    assert_eq!(ok(&result)["teams"], json!([]));
}

#[tokio::test]
async fn only_teams_that_share_a_repository_with_the_caller_are_read() {
    let (rig, api, _web) = two_members().await;
    // beta works inside alpha's api directory, in a worktree; gamma elsewhere.
    add_team(&rig, "beta", &rig.home.path().join("work/api/.worktrees/b"));
    add_team(&rig, "gamma", &rig.home.path().join("elsewhere"));
    // A team rooted at the filesystem root shares nothing.
    add_team(&rig, "atroot", std::path::Path::new("/"));
    for team in ["beta", "gamma", "atroot"] {
        report(
            &rig.home.path().join("teams").join(team),
            "db",
            "## Decisions I made\n- x marks\n",
        );
    }
    let result = call(&api, "team_decisions", json!({"grep": "x marks"})).await;
    let names: Vec<_> = ok(&result)["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["team"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["beta"]);
    for team in ["gamma", "atroot"] {
        let result = call(&api, "team_decisions", json!({"of": team})).await;
        assert_eq!(refused(&result), "refused.other_repo", "{team}");
    }
    let result = call(&api, "team_decisions", json!({"of": "beta"})).await;
    assert_eq!(ok(&result)["teams"][0]["team"], "beta");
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
