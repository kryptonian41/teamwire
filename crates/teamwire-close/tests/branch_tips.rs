//! Close records where each worktree member's branch stood, and the rescue
//! branch it made, in the `remove_worktrees` step's data. A later reopen
//! that adds the worktree again reads them to tell commits made after the
//! close from the member's own (ADR 0065).
#![expect(
    clippy::disallowed_methods,
    reason = "a test stands in for a member that commits in its worktree"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

#[path = "support/rig.rs"]
pub mod rig;

use rig::{Rig, git};
use serde_json::{Value, json};
use teamwire_close::{CloseOpts, CloseTarget, close};
use teamwire_core::{Clock, EventType, MemberKind, Role};

/// The data of the newest `remove_worktrees` close step.
fn remove_step(rig: &Rig) -> Value {
    let steps = rig.events(EventType::CloseStep);
    steps
        .into_iter()
        .rfind(|e| e.data.get("step") == Some(&json!("remove_worktrees")))
        .unwrap()
        .data
}

/// The value at `k`, or null when the key is missing.
fn key(v: &Value, k: &str) -> Value {
    v.get(k).cloned().unwrap_or(Value::Null)
}

fn keep_state() -> CloseOpts {
    CloseOpts {
        keep_state: true,
        ..CloseOpts::default()
    }
}

fn commit(dir: &std::path::Path, file: &str) -> String {
    std::fs::write(dir.join(file), "fn a() {}\n").unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", file]);
    git(dir, &["rev-parse", "HEAD"])
}

#[test]
fn close_records_each_worktree_branch_tip_and_no_rescue() {
    let mut rig = Rig::new();
    let api = rig.add_worktree_member("api", MemberKind::Implementer);
    let web = rig.add_worktree_member("web", MemberKind::Implementer);
    rig.add_pane_member("scout", MemberKind::Investigator);
    let api_tip = commit(&api.cwd, "lib.rs");
    let web_tip = git(&web.cwd, &["rev-parse", "HEAD"]);

    let report = close(&mut rig.ctx(), CloseTarget::Team, keep_state());
    assert_eq!(report.stopped_at, None, "{report:?}");
    let data = remove_step(&rig);
    assert_eq!(key(&data, "outcome"), json!("ok"), "{data}");
    assert_eq!(
        key(&data, "tips"),
        json!({ "api": api_tip, "web": web_tip })
    );
    assert_eq!(key(&data, "rescues"), json!({}));
}

#[test]
fn close_records_the_rescue_branch_of_a_detached_head() {
    let mut rig = Rig::new();
    let api = rig.add_worktree_member("api", MemberKind::Implementer);
    let branch_tip = git(&api.cwd, &["rev-parse", "HEAD"]);
    git(&api.cwd, &["checkout", "-q", "--detach"]);
    let sha = commit(&api.cwd, "lib.rs");

    let report = close(&mut rig.ctx(), CloseTarget::Team, keep_state());
    assert_eq!(report.stopped_at, None, "{report:?}");
    let rescue = format!(
        "teamwire/rescue/{}-api-{}",
        rig::TEAM,
        sha.get(..7).unwrap()
    );
    let data = remove_step(&rig);
    assert_eq!(key(&data, "rescues"), json!({ "api": rescue }));
    assert_eq!(
        key(&data, "tips"),
        json!({ "api": branch_tip }),
        "the recorded branch's own tip"
    );
}

/// With no earlier record, the branch of a worktree that is already gone
/// is where the member's work ended, so close records its tip.
#[test]
fn a_worktree_already_gone_at_the_first_close_records_its_tip() {
    let mut rig = Rig::new();
    let api = rig.add_worktree_member("api", MemberKind::Implementer);
    let tip = commit(&api.cwd, "lib.rs");
    git(
        &rig.repo,
        &["worktree", "remove", &api.cwd.display().to_string()],
    );

    let report = close(&mut rig.ctx(), CloseTarget::Team, keep_state());
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert_eq!(key(&remove_step(&rig), "tips"), json!({ "api": tip }));
}

/// A member a restore did not add back has no folder at the next close.
/// The earlier close's record stays the one that counts, even when the
/// branch moved since.
#[test]
fn a_later_close_keeps_the_earlier_record_of_a_worktree_already_gone() {
    let mut rig = Rig::new();
    let api = rig.add_worktree_member("api", MemberKind::Implementer);
    let earlier = commit(&api.cwd, "lib.rs");
    let now = rig.clock.now();
    let step = json!({
        "step": "remove_worktrees",
        "outcome": "ok",
        "tips": { "api": earlier },
        "rescues": {},
    });
    rig.store
        .write(|tx| {
            tx.record_event(now, EventType::CloseStep, None, None, &step)
                .map(|_| ())
        })
        .unwrap();
    git(
        &rig.repo,
        &["worktree", "remove", &api.cwd.display().to_string()],
    );
    // Someone else's commit on the branch after the worktree went.
    git(&rig.repo, &["branch", "-f", "br-api", "main"]);

    let report = close(&mut rig.ctx(), CloseTarget::Team, keep_state());
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert_eq!(key(&remove_step(&rig), "tips"), json!({}));
    let role = Role::parse("api").unwrap();
    let kept = rig.store.read(|tx| tx.closed_branch(&role)).unwrap();
    assert_eq!(kept.and_then(|b| b.tip), Some(earlier));
}
