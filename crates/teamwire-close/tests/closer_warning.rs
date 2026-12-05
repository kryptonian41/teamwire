//! The warning of a whole-team close while the team's code has had no
//! closer. Leads closed teams with no closer when nothing said so.
#[path = "support/rig.rs"]
pub mod rig;

use rig::{Rig, git};
use std::time::Duration;
use teamwire_close::{CloseOpts, CloseTarget, close, plan_close};
use teamwire_core::{
    Actor, Clock, CompletionStatus, FinalSource, MemberKind, MessageType, Recipient, Role,
};
use teamwire_store::{NewCompletion, NewMessage, NewVerifyRecord};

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

fn record_done_with(rig: &mut Rig, role: &str, generation: u32, summary: &str) {
    let now = rig.clock.now();
    let role = rig.member(role).role;
    let res = rig.store.write(|tx| {
        tx.insert_completion(
            now,
            &NewCompletion {
                role,
                generation,
                status: CompletionStatus::Done,
                summary: summary.to_owned(),
                final_message: None,
                final_source: FinalSource::None,
            },
        )
    });
    assert!(res.is_ok(), "{res:?}");
}

fn record_done(rig: &mut Rig, role: &str, generation: u32) {
    record_done_with(rig, role, generation, "done");
}

fn record_verify(rig: &mut Rig, role: &str, verdict: &str) {
    let member = rig.member(role);
    let head = git(&member.cwd, &["rev-parse", "HEAD"]);
    let now = rig.clock.now();
    let res = rig.store.write(|tx| {
        tx.insert_verify_record(
            now,
            &NewVerifyRecord {
                role: member.role,
                head_sha: head,
                verdict: verdict.to_owned(),
                exit_code: Some(i32::from(verdict != "PASS")),
                seconds: Some(1),
                flags: vec![],
                log_sha256: None,
            },
        )
    });
    assert!(res.is_ok(), "{res:?}");
}

fn record_verify_pass(rig: &mut Rig, role: &str) {
    record_verify(rig, role, "PASS");
}

fn record_amend_note(rig: &mut Rig, role: &str) {
    let now = rig.clock.now();
    let member_role = rig.member(role).role;
    let res = rig.store.write(|tx| {
        tx.insert_message(
            now,
            &NewMessage {
                sender: Actor::Lead,
                recipients: vec![Recipient::Member(member_role)],
                kind: MessageType::Note,
                body: "CHECK AMENDED: widened check".to_owned(),
                client_key: None,
                re: None,
                commit: None,
            },
        )
    });
    assert!(res.is_ok(), "{res:?}");
}

/// Sets up a single committed implementer (`api`) that finished, passed
/// `teamwire verify` at HEAD, and was then reviewed by `rev` (done) with an
/// unchanged base.
fn clean_reviewed_rig() -> Rig {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    record_done(&mut rig, "api", 1);
    record_verify_pass(&mut rig, "api");

    rig.clock.advance(Duration::from_secs(10));
    rig.add_pane_member("rev", MemberKind::Reviewer);
    record_done(&mut rig, "rev", 1);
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
fn verified_implementer_without_reviewer_still_warns() {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    record_done(&mut rig, "api", 1);
    record_verify_pass(&mut rig, "api");

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn push_and_pr_comment_nothing_to_do_rounds_still_need_no_closer() {
    let mut rig = clean_reviewed_rig();
    // Generation 2: push/PR round with no new commit.
    rig.clock.advance(Duration::from_secs(10));
    let now = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(now, &Role::parse("api").unwrap(), "push"))
        .unwrap();
    rig.clock.advance(Duration::from_secs(5));
    record_done(&mut rig, "api", 2);

    // Generation 3: PR comment round ending `nothing to do:` with no new commit.
    rig.clock.advance(Duration::from_secs(10));
    let now = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(now, &Role::parse("api").unwrap(), "pr comments"))
        .unwrap();
    rig.clock.advance(Duration::from_secs(5));
    record_done_with(&mut rig, "api", 3, "nothing to do: already addressed");

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn question_round_or_handoff_before_review_needs_no_closer() {
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    // Gen 1 ended in handoff before committing; gen 2 committed and verified.
    record_done_with(&mut rig, "api", 1, "handoff: continuing");
    rig.clock.advance(Duration::from_secs(5));
    let now = rig.clock.now();
    rig.store
        .write(|tx| tx.bump_generation(now, &Role::parse("api").unwrap(), "handoff"))
        .unwrap();
    commit(&rig, "api");
    record_done(&mut rig, "api", 2);
    record_verify_pass(&mut rig, "api");

    rig.clock.advance(Duration::from_secs(10));
    rig.add_pane_member("rev", MemberKind::Reviewer);
    record_done(&mut rig, "rev", 1);

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn gen1_commit_after_review_still_warns_even_if_verified() {
    let mut rig = clean_reviewed_rig();
    // Commit added directly in generation 1 after the reviewer finished.
    rig.clock.advance(Duration::from_secs(10));
    commit(&rig, "api");
    record_verify_pass(&mut rig, "api");

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn newer_fail_or_flagged_at_same_head_still_warns() {
    let mut rig = clean_reviewed_rig();
    rig.clock.advance(Duration::from_secs(5));
    record_verify(&mut rig, "api", "FAIL");
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );

    rig.clock.advance(Duration::from_secs(5));
    record_verify(&mut rig, "api", "FLAGGED");
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn amend_after_pass_still_warns_until_reverified() {
    let mut rig = clean_reviewed_rig();
    rig.clock.advance(Duration::from_secs(5));
    record_amend_note(&mut rig, "api");

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );

    // Re-verifying the same reviewed HEAD after the amend restores clean status.
    rig.clock.advance(Duration::from_secs(5));
    record_verify_pass(&mut rig, "api");
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn detached_worktree_commit_still_warns() {
    let mut rig = clean_reviewed_rig();
    let cwd = rig.member("api").cwd;
    git(&cwd, &["checkout", "-q", "--detach", "HEAD"]);
    git(&cwd, &["commit", "-q", "--allow-empty", "-m", "detached"]);

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn reviewer_handoff_or_unfinished_review_set_still_warns() {
    // Handoff summary on reviewer does not count as a finished review.
    let mut rig = Rig::new();
    rig.add_worktree_member("api", MemberKind::Implementer);
    commit(&rig, "api");
    record_done(&mut rig, "api", 1);
    record_verify_pass(&mut rig, "api");
    rig.clock.advance(Duration::from_secs(10));
    rig.add_pane_member("rev", MemberKind::Reviewer);
    record_done_with(&mut rig, "rev", 1, "handoff: half way");
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );

    // A review set with a reconciler requires the reconciler to finish Done.
    let mut rig = clean_reviewed_rig();
    rig.add_pane_member("revjoin", MemberKind::Reconciler);
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
    rig.clock.advance(Duration::from_secs(5));
    record_done(&mut rig, "revjoin", 1);
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
    );
}

#[test]
fn afk_team_always_warns_without_closer() {
    let mut rig = clean_reviewed_rig();
    let ends = "2099-01-01T00:00:00Z";
    rig.store
        .write(|tx| {
            tx.connection()
                .execute("UPDATE team SET afk_budget_ends_at = ?1", [ends])?;
            Ok(())
        })
        .unwrap();

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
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
fn base_drift_still_warns_without_closer_including_when_base_omitted() {
    let mut rig = clean_reviewed_rig();
    // Advance the base branch (`main`) in the main repo after launch.
    git(&rig.repo, &["commit", "-q", "--allow-empty", "-m", "drift"]);
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );

    // Same drift detection when `base` is NULL (spec omitted `base`).
    rig.store
        .write(|tx| {
            tx.connection()
                .execute("UPDATE members SET base = NULL WHERE role = 'api'", [])?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team)
            .closer_warning
            .as_deref(),
        Some(WARNING)
    );
}

#[test]
fn annotated_tag_base_does_not_falsely_report_drift() {
    let mut rig = clean_reviewed_rig();
    let base_sha = rig.member("api").base_sha.unwrap();
    git(&rig.repo, &["tag", "-a", "v1", "-m", "release", &base_sha]);
    rig.store
        .write(|tx| {
            tx.connection()
                .execute("UPDATE members SET base = 'v1' WHERE role = 'api'", [])?;
            Ok(())
        })
        .unwrap();

    assert_eq!(
        plan_close(&rig.ctx(), CloseTarget::Team).closer_warning,
        None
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
