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
use teamwire_core::{EventType, MemberKind};

/// The data of the close's `remove_worktrees` step.
fn remove_step(rig: &Rig) -> Value {
    let steps = rig.events(EventType::CloseStep);
    steps
        .into_iter()
        .find(|e| e.data.get("step") == Some(&json!("remove_worktrees")))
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

#[test]
fn a_worktree_already_gone_records_no_tip() {
    let mut rig = Rig::new();
    let api = rig.add_worktree_member("api", MemberKind::Implementer);
    git(
        &rig.repo,
        &["worktree", "remove", &api.cwd.display().to_string()],
    );
    // Someone else's commit on the branch after the worktree went.
    git(&rig.repo, &["branch", "-f", "br-api", "main"]);

    let report = close(&mut rig.ctx(), CloseTarget::Team, keep_state());
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert_eq!(key(&remove_step(&rig), "tips"), json!({}));
}
