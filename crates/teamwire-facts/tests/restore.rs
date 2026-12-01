//! `reopen --restore` makes active again the team entries that the team's
//! close retired (ADR 0065), and no other retired entry.
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`FactReadTx::events` as a path does not infer the transaction's lifetime for `FactStore::read`"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

#[path = "support/bed.rs"]
pub mod bed;

use std::time::Duration;

use bed::Bed;
use teamwire_core::fact::{FactEventType, FactEvidence, Grade, Kind, Scope, Status};
use teamwire_core::{Clock as _, TeamName, TeamState, Ulid};
use teamwire_facts::{
    AddRequest, Caller, TeamInfo, add, reactivate_team_entries, retire, retire_team_entries, show,
    team_entries_to_reactivate,
};
use teamwire_store::FactStore;

const FILES: &[(&str, &str)] = &[("src/lib.rs", "line one\n")];

fn working(text: &str) -> AddRequest {
    AddRequest {
        kind: Kind::Fact,
        scope: Scope::Team,
        text: text.to_owned(),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the user said so on 2026-12-01".to_owned()),
            ..FactEvidence::default()
        },
        anchors: Vec::new(),
        recheck: None,
        propose: false,
        key: None,
    }
}

fn team(name: &str, n: u128) -> TeamInfo {
    TeamInfo {
        ulid: Ulid::from_parts(bed::start(), n),
        name: TeamName::parse(name).unwrap(),
        state: TeamState::Open,
        created_at: bed::start(),
        refs: Vec::new(),
    }
}

fn caller(bed: &Bed, team: &TeamInfo) -> Caller {
    Caller::Shell {
        team: Some(team.clone()),
        dir: Some(bed.repo.path().to_path_buf()),
    }
}

fn status_of(bed: &Bed, id: &str) -> Status {
    let view = show(&bed.env(), &bed.shell(), id, false, None);
    view.entries.first().unwrap().status
}

#[test]
fn restore_makes_active_again_only_what_the_teams_close_retired() {
    let bed = Bed::new(FILES);
    let env = bed.env();
    let (alpha, beta) = (team("alpha", 5), team("beta", 6));
    let kept = add(&env, &caller(&bed, &alpha), &working("kept")).unwrap();
    // Retired by a person before the close, with close's own words.
    let by_hand = add(&env, &caller(&bed, &alpha), &working("by hand")).unwrap();
    retire(
        &env,
        &caller(&bed, &alpha),
        &by_hand.display_id,
        "team closed",
        None,
    )
    .unwrap();
    let other_team = add(&env, &caller(&bed, &beta), &working("beta's")).unwrap();
    bed.clock.advance(Duration::from_secs(60));
    // The close begins, and retires both teams' working memory.
    let since = bed.clock.now();
    bed.clock.advance(Duration::from_secs(5));
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed.clock.now()).unwrap(),
        1
    );
    assert_eq!(
        retire_team_entries(&env, &beta.ulid, bed.clock.now()).unwrap(),
        1
    );
    // Retired by the user after the close, for another reason.
    let late = add(&env, &caller(&bed, &alpha), &working("late")).unwrap();
    retire(&env, &bed.shell(), &late.display_id, "it was wrong", None).unwrap();

    assert_eq!(
        team_entries_to_reactivate(&env, &alpha.ulid, since).unwrap(),
        std::slice::from_ref(&kept.display_id)
    );
    bed.clock.advance(Duration::from_secs(60));
    assert_eq!(
        reactivate_team_entries(&env, &alpha.ulid, since, bed.clock.now()).unwrap(),
        1
    );
    assert_eq!(status_of(&bed, &kept.display_id), Status::Current);
    for id in [
        &by_hand.display_id,
        &other_team.display_id,
        &late.display_id,
    ] {
        assert_eq!(status_of(&bed, id), Status::Retired, "{id}");
    }
    let events = FactStore::open_existing(bed.home.path())
        .unwrap()
        .unwrap()
        .read(|tx| tx.events())
        .unwrap();
    let last = events.last().unwrap();
    assert_eq!(last.kind, FactEventType::EntryAccepted);
    assert_eq!(
        last.data,
        serde_json::json!({
            "display_id": kept.display_id, "state": "active", "from": "retired",
            "retired_reason": "team closed", "reason": "team restored", "actor": "user"
        })
    );

    // A second run changes nothing, and a later close retires it again.
    assert_eq!(
        reactivate_team_entries(&env, &alpha.ulid, since, bed.clock.now()).unwrap(),
        0
    );
    assert_eq!(
        team_entries_to_reactivate(&env, &alpha.ulid, since).unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed.clock.now()).unwrap(),
        1
    );
    assert_eq!(status_of(&bed, &kept.display_id), Status::Retired);
}

#[test]
fn no_fact_store_makes_nothing_active_and_creates_nothing() {
    let bed = Bed::new(FILES);
    let env = bed.env();
    let alpha = team("alpha", 5);
    assert_eq!(
        reactivate_team_entries(&env, &alpha.ulid, bed::start(), bed::start()).unwrap(),
        0
    );
    assert_eq!(
        team_entries_to_reactivate(&env, &alpha.ulid, bed::start()).unwrap(),
        Vec::<String>::new()
    );
    assert!(!bed.home.path().join("facts").exists());
}

/// A proposal that a person retired with close's own words after the close
/// began stays retired: close retires only active entries, so restore makes
/// active again only an entry that was active when it was retired.
#[test]
fn a_proposal_retired_with_closes_words_stays_retired() {
    let bed = Bed::new(FILES);
    let env = bed.env();
    let alpha = team("alpha", 5);
    let kept = add(&env, &caller(&bed, &alpha), &working("kept")).unwrap();
    let proposal = add(
        &env,
        &caller(&bed, &alpha),
        &AddRequest {
            propose: true,
            ..working("a proposal")
        },
    )
    .unwrap();
    bed.clock.advance(Duration::from_secs(60));
    let since = bed.clock.now();
    bed.clock.advance(Duration::from_secs(5));
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed.clock.now()).unwrap(),
        1
    );
    retire(
        &env,
        &bed.shell(),
        &proposal.display_id,
        "team closed",
        None,
    )
    .unwrap();
    assert_eq!(
        team_entries_to_reactivate(&env, &alpha.ulid, since).unwrap(),
        std::slice::from_ref(&kept.display_id)
    );
    assert_eq!(
        reactivate_team_entries(&env, &alpha.ulid, since, bed.clock.now()).unwrap(),
        1
    );
    assert_eq!(status_of(&bed, &kept.display_id), Status::Current);
    assert_eq!(status_of(&bed, &proposal.display_id), Status::Retired);
}
