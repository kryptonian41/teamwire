//! The fact sheet at close (ADR 0063): `export_facts` writes the team's
//! entries into the archive, `retire_team_facts` retires the team's working
//! memory once the team is closed, and undecided proposals are named. A fact
//! store that is missing or cannot be read never stops a close.
#![expect(
    clippy::disallowed_methods,
    reason = "a test stands in for a disk that holds a damaged fact store"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

#[path = "support/rig.rs"]
pub mod rig;

use std::path::PathBuf;

use rig::{Rig, entries};
use serde_json::Value;
use teamwire_close::{CloseOpts, CloseTarget, close, plan_close};
use teamwire_core::fact::{FactEvidence, Grade, Kind, Scope, State};
use teamwire_core::{Actor, Clock, MemberKind, Ulid};
use teamwire_store::{FactStore, NewEntry, NewRevision, facts_path};

fn team() -> Rig {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    rig.add_pane_member("scout", MemberKind::Investigator);
    rig.team_file("reports/api.md", "- abc1234 did it\n");
    rig
}

/// Stores one fact by the user and returns its display id.
fn add(rig: &Rig, scope: Scope, team: Option<Ulid>, state: State) -> String {
    let mut store = FactStore::open(rig.home.path()).unwrap();
    let new = NewEntry {
        kind: Kind::Fact,
        scope,
        repo_key: None,
        repo_root: None,
        team_ulid: team,
        team_name: None,
        refs: Vec::new(),
        state,
        client_key: None,
        revision: NewRevision {
            text: "the build needs network".to_owned(),
            grade: Some(Grade::Reported),
            evidence: FactEvidence {
                source: Some("the user".to_owned()),
                ..FactEvidence::default()
            },
            recheck: None,
            author: Actor::User,
            author_team_ulid: None,
            author_generation: None,
            anchors: Vec::new(),
        },
    };
    let at = rig.clock.now();
    store
        .write(|tx| tx.add_entry(at, &new))
        .unwrap()
        .display_id()
        .to_owned()
}

/// Each entry's display id and state, as `facts.db` holds them now.
fn states(rig: &Rig) -> Vec<(String, State, Option<String>)> {
    FactStore::open_read_only(rig.home.path())
        .unwrap()
        .unwrap()
        .entries()
        .unwrap()
        .items
        .into_iter()
        .map(|e| (e.display_id, e.state, e.retired_reason))
        .collect()
}

fn one_archive(rig: &Rig) -> PathBuf {
    let all = entries(&rig.archive_root());
    assert_eq!(all.len(), 1, "{all:?}");
    all.first().unwrap().clone()
}

/// The display ids in the archive's `facts.json`.
fn exported(rig: &Rig) -> Vec<String> {
    let path = one_archive(rig).join("facts.json");
    assert!(path.is_file(), "the archive has no facts.json");
    let text = std::fs::read_to_string(path).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    json.get("entries")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .filter_map(|e| e.get("display_id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn step_names(steps: impl IntoIterator<Item = String>) -> Vec<String> {
    steps.into_iter().collect()
}

const WARNING: &str = "1 fact proposals from this team are undecided: teamwire facts list --team alpha --status proposed";

#[test]
fn a_close_archives_the_teams_entries_then_retires_its_team_entries() {
    let mut rig = team();
    let ours = Some(rig.team().ulid);
    let other = Some(Ulid::from_parts(rig.clock.now(), 9));
    let working = add(&rig, Scope::Team, ours, State::Active);
    let kept = add(&rig, Scope::Repository, ours, State::Active);
    let theirs = add(&rig, Scope::Team, other, State::Active);
    let proposal = add(&rig, Scope::Repository, ours, State::Proposed);

    let report = close(&mut rig.ctx(), CloseTarget::Team, CloseOpts::default());
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert_eq!(
        step_names(report.steps.iter().map(|s| s.step.clone())),
        [
            "lock",
            "export_facts",
            "archive",
            "verify_archive",
            "remove_worktrees",
            "close_places",
            "release_hold",
            "finish",
            "retire_team_facts",
            "archive_final",
            "delete_state",
        ]
    );
    assert_eq!(
        exported(&rig),
        [working.clone(), kept.clone(), proposal.clone()]
    );
    assert_eq!(
        states(&rig),
        [
            (working, State::Retired, Some("team closed".to_owned())),
            (kept, State::Active, None),
            (theirs, State::Active, None),
            (proposal, State::Proposed, None),
        ]
    );
    assert_eq!(report.facts_warning.as_deref(), Some(WARNING));
}

#[test]
fn a_close_with_no_fact_store_exports_no_entry_and_creates_no_store() {
    let mut rig = team();
    let report = close(&mut rig.ctx(), CloseTarget::Team, CloseOpts::default());
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert_eq!(exported(&rig), Vec::<String>::new());
    assert!(!rig.home.path().join("facts").exists());
    assert_eq!(report.facts_warning, None);
    let retire = report
        .steps
        .iter()
        .find(|s| s.step == "retire_team_facts")
        .unwrap();
    assert!(retire.ok, "{retire:?}");
}

#[test]
fn an_unreadable_fact_store_skips_both_steps_and_the_close_goes_on() {
    let mut rig = team();
    let path = facts_path(rig.home.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "not a database").unwrap();
    let report = close(&mut rig.ctx(), CloseTarget::Team, CloseOpts::default());
    assert_eq!(report.stopped_at, None, "{report:?}");
    for name in ["export_facts", "retire_team_facts"] {
        let step = report.steps.iter().find(|s| s.step == name).unwrap();
        assert!(step.ok, "{step:?}");
        assert!(step.detail.starts_with("skipped: "), "{step:?}");
    }
    assert!(!one_archive(&rig).join("facts.json").exists());
    assert_eq!(std::fs::read(&path).unwrap(), b"not a database");
}

#[test]
fn the_dry_run_plans_both_steps_and_the_warning_and_changes_nothing() {
    let mut rig = team();
    let ours = Some(rig.team().ulid);
    add(&rig, Scope::Team, ours, State::Active);
    add(&rig, Scope::Repository, ours, State::Proposed);
    let before = states(&rig);
    let plan = plan_close(&rig.ctx(), CloseTarget::Team);
    let names = step_names(plan.steps.iter().map(|s| s.step.clone()));
    let around = [
        "lock",
        "export_facts",
        "archive",
        "finish",
        "retire_team_facts",
        "delete_state",
    ];
    let order: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| around.contains(n))
        .collect();
    assert_eq!(order, around, "{names:?}");
    let pos = |name: &str| names.iter().position(|n| n == name);
    assert_eq!(
        pos("export_facts").map(|p| p + 1),
        pos("archive"),
        "{names:?}"
    );
    assert_eq!(
        pos("retire_team_facts").map(|p| p + 1),
        pos("delete_state"),
        "{names:?}"
    );
    assert_eq!(plan.facts_warning.as_deref(), Some(WARNING));
    assert_eq!(states(&rig), before);
    assert!(!rig.team_dir().join("facts.json").exists());
}
