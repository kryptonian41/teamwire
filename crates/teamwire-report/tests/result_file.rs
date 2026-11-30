//! The result file: who wrote it, where the final message came from, and what
//! happens to a file the member wrote at that path.
#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods,
    reason = "a failing unwrap or index in an integration test fails the test, and the test stands in for a member writing its own files"
)]

#[expect(
    dead_code,
    reason = "each test binary uses a different part of the shared helpers"
)]
#[path = "support/kit.rs"]
mod kit;
#[path = "../../teamwire-deliver/tests/support/members.rs"]
mod members;
#[path = "../../teamwire-deliver/tests/support/rig.rs"]
mod rig;

use teamwire_core::fact::{FactEvidence, Grade, Kind, Scope, State};
use teamwire_core::{Actor, FinalSource, TurnEnd, TurnEndReply, Ulid};
use teamwire_report::on_turn_end;
use teamwire_store::{FactStore, NewEntry, NewRevision, facts_path};

use kit::{at, stop, team};

const REPORT: &str = "Decisions I made: none\n";

fn finish(rig: &mut rig::Rig, api: &teamwire_core::Role, t: &TurnEnd) {
    rig.write_report(api, REPORT);
    rig.complete_now(api);
    assert_eq!(on_turn_end(&mut rig.ctx(), api, t), TurnEndReply::Continue);
}

fn outbox(rig: &rig::Rig) -> String {
    std::fs::read_to_string(rig.team_dir().join("outbox/api.md")).unwrap()
}

/// A transcript whose last assistant line is a mid-work line.
fn transcript(rig: &rig::Rig, last: &str) -> std::path::PathBuf {
    let path = rig.home.path().join("transcript.jsonl");
    let lines = [
        r#"{"type":"user","message":{"content":"do it"}}"#.to_owned(),
        r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Early line"}]}}"#
            .to_owned(),
        "not json at all".to_owned(),
        format!(
            r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","name":"x"}},{{"type":"text","text":"{last}"}}]}}}}"#
        ),
    ];
    std::fs::write(&path, lines.join("\n")).unwrap();
    path
}

#[test]
fn hook_message_wins_over_transcript() {
    let (mut rig, api) = team();
    let mut t = stop("api-1");
    t.final_message = Some("The real final.".to_owned());
    t.transcript = Some(transcript(
        &rig,
        "Running the full verification command now.",
    ));
    finish(&mut rig, &api, &t);
    let text = outbox(&rig);
    assert!(text.contains("The real final."), "{text}");
    assert!(!text.contains("Running the full verification"), "{text}");
    assert!(text.contains("Final message from: hook"), "{text}");
    assert_eq!(rig.newest(&api).completion.final_source, FinalSource::Hook);
}

#[test]
fn transcript_is_the_fallback_and_the_file_says_so() {
    let (mut rig, api) = team();
    let mut t = stop("api-1");
    t.final_message = None;
    t.transcript = Some(transcript(&rig, "From the transcript."));
    finish(&mut rig, &api, &t);
    let text = outbox(&rig);
    assert!(text.contains("From the transcript."), "{text}");
    assert!(!text.contains("Early line"), "only the last assistant text");
    assert!(text.contains("Final message from: transcript"), "{text}");
    assert_eq!(
        rig.newest(&api).completion.final_source,
        FinalSource::Transcript
    );
}

#[test]
fn a_transcript_past_the_size_cap_is_not_read() {
    let (mut rig, api) = team();
    let mut t = stop("api-1");
    t.final_message = None;
    let path = transcript(&rig, "From the transcript.");
    // A sparse file past the 64 MiB cap: its length alone is too large.
    std::fs::File::options()
        .append(true)
        .open(&path)
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    t.transcript = Some(path);
    finish(&mut rig, &api, &t);
    let text = outbox(&rig);
    assert!(!text.contains("From the transcript."), "{text}");
    assert!(text.contains("Final message from: none"), "{text}");
    assert_eq!(rig.newest(&api).completion.final_source, FinalSource::None);
}

#[test]
fn no_final_message_at_all_is_said_plainly() {
    let (mut rig, api) = team();
    let mut t = stop("api-1");
    t.final_message = Some("   ".to_owned());
    t.transcript = Some(rig.home.path().join("missing.jsonl"));
    finish(&mut rig, &api, &t);
    let text = outbox(&rig);
    assert!(text.contains("Final message from: none"), "{text}");
    assert!(text.contains("not available"), "{text}");
    assert_eq!(rig.newest(&api).completion.final_source, FinalSource::None);
}

#[test]
fn unmarked_file_rescued_and_linked() {
    let (mut rig, api) = team();
    let outbox_dir = rig.team_dir().join("outbox");
    std::fs::create_dir_all(&outbox_dir).unwrap();
    std::fs::write(outbox_dir.join("api.md"), "My own long report.\n").unwrap();
    finish(&mut rig, &api, &stop("api-1"));

    let text = outbox(&rig);
    assert!(
        text.starts_with("<!-- teamwire:generated completion="),
        "{text}"
    );
    let rescued: Vec<_> = std::fs::read_dir(rig.team_dir().join("reports"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().contains("api.rescued-"))
        .collect();
    assert_eq!(rescued.len(), 1, "{rescued:?}");
    assert_eq!(
        std::fs::read_to_string(&rescued[0]).unwrap(),
        "My own long report.\n"
    );
    assert!(
        text.contains(&rescued[0].display().to_string()),
        "linked: {text}"
    );
}

#[test]
fn a_generated_file_is_replaced_not_rescued() {
    let (mut rig, api) = team();
    finish(&mut rig, &api, &stop("api-1"));
    rig.store
        .write(|tx| tx.bump_generation(kit::at(30), &api, "again").map(|_| ()))
        .unwrap();
    rig.complete_now(&api);
    let mut t = stop("api-1");
    t.final_message = Some("Second result.".to_owned());
    on_turn_end(&mut rig.ctx(), &api, &t);
    assert!(outbox(&rig).contains("Second result."));
    let rescued = std::fs::read_dir(rig.team_dir().join("reports"))
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .path()
                .to_string_lossy()
                .contains("rescued")
        })
        .count();
    assert_eq!(rescued, 0);
}

#[test]
fn the_file_shows_the_facts_the_lead_needs() {
    let (mut rig, api) = team();
    let briefs = rig.team_dir().join("briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    std::fs::write(
        briefs.join("api.md"),
        format!("Build the api.\n{}", "x".repeat(500)),
    )
    .unwrap();
    finish(&mut rig, &api, &stop("api-1"));
    let text = outbox(&rig);
    for needle in [
        "Status: done",
        "Generation: 1",
        "Completion: 1",
        "finished the api",
        "reports/api.md",
        "Build the api.",
    ] {
        assert!(text.contains(needle), "{needle} missing from {text}");
    }
    assert!(
        !text.contains(&"x".repeat(400)),
        "the task is cut to 300 characters"
    );
}

// ---- ADR 0063: the facts this member wrote in this generation ----

/// One fact, by `author` of team `team` at `generation`, as a member's
/// `team_fact` call stores it. Returns the entry's ULID and display id.
fn fact(
    rig: &rig::Rig,
    text: &str,
    author: Actor,
    team: Option<Ulid>,
    generation: Option<u32>,
) -> (Ulid, String) {
    let mut store = FactStore::open(rig.home.path()).unwrap();
    let new = NewEntry {
        kind: Kind::Fact,
        // A team entry needs its team; the user's has none, so it is a
        // machine fact.
        scope: if team.is_some() {
            Scope::Team
        } else {
            Scope::Machine
        },
        repo_key: None,
        repo_root: None,
        team_ulid: team,
        team_name: None,
        refs: Vec::new(),
        state: State::Active,
        client_key: None,
        revision: revision(text, author, team, generation),
    };
    let added = store.write(|tx| tx.add_entry(at(1), &new)).unwrap();
    (*added.ulid(), added.display_id().to_owned())
}

fn revision(text: &str, author: Actor, team: Option<Ulid>, generation: Option<u32>) -> NewRevision {
    NewRevision {
        text: text.to_owned(),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the member read it".to_owned()),
            ..FactEvidence::default()
        },
        recheck: None,
        author,
        author_team_ulid: team,
        author_generation: generation,
        anchors: Vec::new(),
    }
}

fn team_ulid(rig: &rig::Rig) -> Ulid {
    rig.store
        .read(|tx| Ok(tx.team()?.map(|t| t.ulid)))
        .unwrap()
        .unwrap()
}

/// The text of the `## Facts written` section, up to the next heading.
fn facts_section(text: &str) -> Option<&str> {
    let start = text.find("## Facts written\n\n")? + "## Facts written\n\n".len();
    let rest = &text[start..];
    Some(rest[..rest.find("\n## ").unwrap_or(rest.len())].trim_end())
}

#[test]
fn the_result_file_lists_each_fact_revision_this_member_wrote_in_this_generation() {
    let (mut rig, api) = team();
    let alpha = Some(team_ulid(&rig));
    let generation = rig
        .store
        .read(|tx| tx.member(&api))
        .unwrap()
        .unwrap()
        .generation;
    let me = || Actor::Member(api.clone());
    let long = "x".repeat(100);
    let (_, mine) = fact(&rig, &long, me(), alpha, Some(generation));
    fact(
        &rig,
        "an earlier session",
        me(),
        alpha,
        Some(generation + 1),
    );
    let (users_ulid, users) = fact(&rig, "the user's", Actor::User, None, None);
    fact(
        &rig,
        "same role, another team",
        me(),
        Some(Ulid::from_parts(at(1), 5)),
        Some(generation),
    );
    let mut store = FactStore::open(rig.home.path()).unwrap();
    store
        .write(|tx| {
            tx.revise(
                at(2),
                &users_ulid,
                &revision("revised by api", me(), alpha, Some(generation)),
            )
        })
        .unwrap();
    finish(&mut rig, &api, &stop("api-1"));
    let text = outbox(&rig);
    let order = (text.find("## Summary"), text.find("## Facts written"));
    assert!(
        matches!(order, (Some(summary), Some(facts)) if summary < facts),
        "{text}"
    );
    assert_eq!(
        facts_section(&text),
        Some(
            format!(
                "- {mine} fact team active: {}\u{2026}\n- {users} fact machine active: revised by api",
                "x".repeat(79)
            )
            .as_str()
        ),
        "{text}"
    );
}

#[test]
fn the_section_is_left_out_when_the_member_wrote_no_fact() {
    let (mut rig, api) = team();
    fact(&rig, "the user's", Actor::User, None, None);
    finish(&mut rig, &api, &stop("api-1"));
    let text = outbox(&rig);
    assert!(!text.contains("## Facts written"), "{text}");
    assert!(text.contains("## Summary"), "{text}");
}

#[test]
fn the_section_is_left_out_when_there_is_no_fact_store() {
    let (mut rig, api) = team();
    finish(&mut rig, &api, &stop("api-1"));
    let text = outbox(&rig);
    assert!(!text.contains("## Facts written"), "{text}");
    assert!(!facts_path(rig.home.path()).exists());
}

#[test]
fn an_unreadable_fact_store_gives_one_line_and_the_file_is_still_written() {
    let (mut rig, api) = team();
    let path = facts_path(rig.home.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "not a database").unwrap();
    finish(&mut rig, &api, &stop("api-1"));
    let text = outbox(&rig);
    let section = facts_section(&text).unwrap_or_default();
    assert!(
        section.starts_with("(the fact store could not be read: ") && !section.contains('\n'),
        "{text}"
    );
}
