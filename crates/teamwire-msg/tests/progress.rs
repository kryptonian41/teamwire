//! Progress updates (ADR 0072): what is stored, what holds over from the last
//! one, and what a reader can tell about how old it is.
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]
#[expect(dead_code, reason = "this file uses part of the shared rig")]
#[path = "support/rig.rs"]
mod rig;

use teamwire_core::{PROGRESS_MAX, Progress};
use teamwire_msg::{AskError, ProgressInput, save_progress};

use rig::Rig;

fn input(goal: Option<&str>, now: &str) -> ProgressInput {
    ProgressInput {
        goal: goal.map(str::to_owned),
        now: now.to_owned(),
        changed: "the review found nothing".to_owned(),
        next: "the merge".to_owned(),
    }
}

fn saved(rig: &Rig, limit: u32) -> Vec<Progress> {
    rig.store
        .read(|tx| tx.progress(limit)?.all_or_corrupt())
        .unwrap()
}

#[test]
fn an_older_update_stays_and_the_goal_holds_until_a_new_one() {
    let mut rig = Rig::new();
    let first = save_progress(&mut rig.ctx(), &input(None, "planning"));
    assert!(matches!(&first, Err(AskError::Invalid(why)) if why.contains("--goal")));
    for (goal, now) in [
        (Some("ship it"), "building"),
        (None, "in review"),
        (Some("ship half"), "merging"),
    ] {
        save_progress(&mut rig.ctx(), &input(goal, now)).unwrap();
    }
    let all = saved(&rig, u32::MAX);
    let shown: Vec<(&str, &str)> = all
        .iter()
        .map(|p| (p.goal.as_str(), p.now.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("ship half", "merging"),
            ("ship it", "in review"),
            ("ship it", "building")
        ]
    );
    assert_eq!(saved(&rig, 1).len(), 1);
}

#[test]
fn an_empty_or_long_text_is_refused_and_nothing_is_stored() {
    let mut rig = Rig::new();
    for now in [" ".to_owned(), "x".repeat(PROGRESS_MAX + 1)] {
        let done = save_progress(&mut rig.ctx(), &input(Some("ship it"), &now));
        assert!(matches!(done, Err(AskError::Invalid(_))), "{done:?}");
    }
    assert!(saved(&rig, 9).is_empty());
    let longest = "é".repeat(PROGRESS_MAX);
    save_progress(&mut rig.ctx(), &input(Some("ship it"), &longest)).unwrap();
    assert_eq!(saved(&rig, 9).len(), 1);
}

#[test]
fn a_damaged_newest_update_does_not_lose_the_goal() {
    let mut rig = Rig::new();
    save_progress(&mut rig.ctx(), &input(Some("ship it"), "building")).unwrap();
    save_progress(&mut rig.ctx(), &input(None, "in review")).unwrap();
    rig.store
        .write(|tx| {
            tx.connection()
                .execute("UPDATE progress SET ulid = 'bad' WHERE seq = 2", [])?;
            Ok(())
        })
        .unwrap();
    save_progress(&mut rig.ctx(), &input(None, "merging")).unwrap();
    let newest = saved(&rig, 1);
    assert_eq!(newest.first().unwrap().goal, "ship it");
}
