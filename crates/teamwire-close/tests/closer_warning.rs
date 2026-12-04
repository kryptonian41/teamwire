//! The warning of a whole-team close while the team's code has had no
//! closer. Leads closed teams with no closer when nothing said so.
#[path = "support/rig.rs"]
pub mod rig;

use rig::{Rig, git};
use std::time::Duration;
use teamwire_close::{CloseOpts, CloseTarget, close, plan_close};
use teamwire_core::{Clock, CompletionStatus, FinalSource, MemberKind, Role};
use teamwire_store::{NewCompletion, NewVerifyRecord};

const WARNING: &str = "no closer reported on team alpha, and 1 implementer branch(es) have \
                       commits; add one from teamwire preset closer, or close anyway if the \
                       user said so.";

/// A commit on the member's branch that its base does not have.
fn commit(rig: &Rig, role: &str) {
    let cwd = rig.member(role).cwd;
    git(&cwd, &["commit", "-q", "--allow-empty", "-m", "work"]);
}

#[test]
fn a_close_with_committed_implementers_and_no_closer_report_warns_and_goes_on() {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    // An implementer with no commit of its own is not counted.
    rig.add_worktree_member("web", MemberKind::Implementer);
    // A closer that has not reported yet is no closer report.
    rig.add_pane_member("closer", MemberKind::Closer);

    let plan = plan_close(&rig.ctx(), CloseTarget::Team);
    assert_eq!(plan.closer_warning.as_deref(), Some(WARNING));
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);

    let report = close(&mut rig.ctx(), CloseTarget::Team, CloseOpts::default());
    assert_eq!(report.closer_warning.as_deref(), Some(WARNING));
    assert_eq!(report.stopped_at, None, "{report:?}");
    assert!(report.refusals.is_empty(), "{:?}", report.refusals);
    assert!(!rig.team_dir().exists(), "the close went on");
}

#[test]
fn a_closer_report_or_no_committed_implementer_means_no_warning() {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    rig.add_pane_member("closer", MemberKind::Closer);
    let (now, generation) = (rig.clock.now(), rig.member("closer").generation);
    rig.store
        .write(|tx| {
            tx.insert_completion(
                now,
                &NewCompletion {
                    role: Role::parse("closer").unwrap(),
                    generation,
                    status: CompletionStatus::Done,
                    summary: "checked".to_owned(),
                    final_message: None,
                    final_source: FinalSource::None,
                },
            )
        })
        .unwrap();
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );

    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    rig.add_pane_member("scout", MemberKind::Investigator);
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

fn record_done(rig: &mut Rig, role: &str, generation: u32) {
    let now = rig.clock.now();
    let role = rig.member(role).role;
    let res = rig.store.write(|tx| {
        tx.insert_completion(
            now,
            &NewCompletion {
                role,
                generation,
                status: CompletionStatus::Done,
                summary: "done".to_owned(),
                final_message: None,
                final_source: FinalSource::None,
            },
        )
    });
    assert!(res.is_ok(), "{res:?}");
}

fn record_verify_pass(rig: &mut Rig, role: &str) {
    let member = rig.member(role);
    let head = git(&member.cwd, &["rev-parse", "HEAD"]);
    let now = rig.clock.now();
    let res = rig.store.write(|tx| {
        tx.insert_verify_record(
            now,
            &NewVerifyRecord {
                role: member.role,
                head_sha: head,
                verdict: "PASS".to_owned(),
                exit_code: Some(0),
                seconds: Some(1),
                flags: vec![],
                log_sha256: None,
            },
        )
    });
    assert!(res.is_ok(), "{res:?}");
}

/// Sets up a single committed implementer (`api`) that finished gen 1, was
/// reviewed by `rev` (done), and passed `teamwire verify` at HEAD with an
/// unchanged base.
fn clean_reviewed_rig() -> Rig {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    record_done(&mut rig, "api", 1);

    rig.clock.advance(Duration::from_secs(10));
    rig.add_pane_member("rev", MemberKind::Reviewer);
    record_done(&mut rig, "rev", 1);

    rig.clock.advance(Duration::from_secs(5));
    record_verify_pass(&mut rig, "api");
    rig
}

#[test]
fn single_reviewed_implementer_without_fix_round_or_base_drift_needs_no_closer() {
    let mut rig = clean_reviewed_rig();
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn push_only_reprompt_on_verified_head_still_needs_no_closer() {
    let mut rig = clean_reviewed_rig();
    rig.clock.advance(Duration::from_secs(10));
    let now = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(now, &Role::parse("api").unwrap(), "push"))
        .unwrap();
    rig.clock.advance(Duration::from_secs(5));
    record_done(&mut rig, "api", 2);

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn post_review_fix_round_commit_still_warns_without_closer() {
    let mut rig = clean_reviewed_rig();
    rig.clock.advance(Duration::from_secs(10));
    let now = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(now, &Role::parse("api").unwrap(), "fix round 1"))
        .unwrap();
    // Fix Round 1 adds a new commit after generation 2 started, then verifies.
    commit(&rig, "api");
    rig.clock.advance(Duration::from_secs(5));
    record_verify_pass(&mut rig, "api");
    record_done(&mut rig, "api", 2);

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn base_drift_still_warns_without_closer() {
    let mut rig = clean_reviewed_rig();
    // Advance the base branch (`main`) in the main repo after launch.
    git(&rig.repo, &["commit", "-q", "--allow-empty", "-m", "drift"]);

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn two_committed_implementers_still_warn_even_when_reviewed() {
    let mut rig = clean_reviewed_rig();
    rig.add_worktree_member("web", MemberKind::Implementer);
    commit(&rig, "web");
    record_done(&mut rig, "web", 1);
    record_verify_pass(&mut rig, "web");

    let warning = plan_close(&rig.ctx(), CloseTarget::Team).closer_warning;
    assert!(
        warning
            .as_deref()
            .is_some_and(|w| w.contains("2 implementer branch(es)")),
        "expected 2-implementer warning, got {warning:?}"
    );
}
