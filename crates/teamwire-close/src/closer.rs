//! The warning a whole-team close gives while the team's code has had no
//! closer. Leads closed teams whose implementers' work no closer had
//! checked. The warning is advice: the close still goes on.

use std::path::Path;

use teamwire_core::{CompletionStatus, Member, MemberKind, Timestamp};
use teamwire_store::{Ctx, TeamRow};

use crate::{git, remove};

/// The warning, or `None` once any closer reported (a removed one too),
/// when no implementer branch has a commit of its own, or when a non-AFK
/// team has a single committed implementer whose current HEAD already passed
/// `teamwire verify` at or before a completed review round, still has a valid
/// newest `PASS` (not invalidated by a later `FAIL`/`FLAGGED` or `amend`),
/// and whose target base has not drifted.
pub(crate) fn warning(ctx: &Ctx<'_>, team: &TeamRow, members: &[Member]) -> Option<String> {
    let reported = members.iter().any(|m| {
        m.kind == MemberKind::Closer
            && ctx
                .store
                .read(|tx| tx.latest_completion(&m.role))
                .ok()
                .flatten()
                .is_some()
    });
    if reported {
        return None;
    }
    let committed: Vec<&Member> = members
        .iter()
        .filter(|m| m.kind == MemberKind::Implementer && has_commits(ctx, m))
        .collect();
    if committed.is_empty() {
        return None;
    }
    // AFK runs push nothing to CI, so the closer stays mandatory there.
    if team.afk_budget_ends_at.is_none()
        && let [imp] = committed.as_slice()
        && clean_single_reviewed(ctx, imp, members)
    {
        return None;
    }
    let n = committed.len();
    Some(format!(
        "no closer reported on team {}, and {n} implementer branch(es) have commits; \
         add one from teamwire preset closer, or close anyway if the user said so.",
        team.name
    ))
}

/// True when the single committed implementer's current HEAD was already
/// verified `PASS` at or before a completed review round, its newest verify
/// record at HEAD is still a valid `PASS` (not superseded by `FAIL`/`FLAGGED`
/// or `teamwire amend`), and its base commit has not moved.
fn clean_single_reviewed(ctx: &Ctx<'_>, imp: &Member, members: &[Member]) -> bool {
    let Some(rev_done) = latest_review_round_done(ctx, members) else {
        return false;
    };
    let (Some(repo), Some(branch)) = (&imp.repo, &imp.branch) else {
        return false;
    };
    if !base_unchanged(ctx, repo, imp) {
        return false;
    }
    // Read the worktree's HEAD when present so detached-HEAD commits are not missed;
    // fall back to the branch ref once the worktree has been removed.
    let head = if imp.cwd.exists() {
        git::stdout_of(ctx.platform, &imp.cwd, &["rev-parse", "HEAD"])
    } else {
        git::stdout_of(ctx.platform, repo, &["rev-parse", branch])
    };
    let Ok(head) = head else {
        return false;
    };
    let Ok(verify_rows) = ctx
        .store
        .read(|tx| tx.verify_records(&imp.role)?.all_or_corrupt())
    else {
        return false;
    };
    // The newest verify record at HEAD must be PASS, matching `close --role`.
    let Some(newest_at_head) = verify_rows.iter().rfind(|r| r.record.head_sha == head) else {
        return false;
    };
    if newest_at_head.record.verdict != "PASS" {
        return false;
    }
    // An amend after the newest PASS invalidates it (CLS-9, ADR 0046).
    let Ok(amend_at) = remove::latest_amend_at(ctx, &imp.role) else {
        return false;
    };
    if amend_at.is_some_and(|at| newest_at_head.recorded_at <= at) {
        return false;
    }
    // Requiring a PASS for this exact HEAD recorded at or before `rev_done`
    // proves no unreviewed commit was added after review (even in generation 1),
    // while allowing question rounds, handoffs, push rounds, PR comment
    // `nothing to do:` rounds, and no-commit Fix Round 1 replies.
    verify_rows.iter().any(|r| {
        r.record.head_sha == head && r.record.verdict == "PASS" && r.recorded_at <= rev_done
    })
}

/// Completion timestamp of the finished review round: a reconciler when the
/// team used a review set, otherwise a single reviewer. Ignores `handoff:`
/// completions and stale generations.
fn latest_review_round_done(ctx: &Ctx<'_>, members: &[Member]) -> Option<Timestamp> {
    let has_set = members.iter().any(|m| {
        m.kind == MemberKind::Reconciler || (m.kind == MemberKind::Reviewer && m.set.is_some())
    });
    let target_kind = if has_set {
        MemberKind::Reconciler
    } else {
        MemberKind::Reviewer
    };
    members
        .iter()
        .filter(|m| m.kind == target_kind)
        .filter_map(|m| {
            let latest = ctx
                .store
                .read(|tx| tx.latest_completion(&m.role))
                .ok()
                .flatten()?;
            (latest.completion.generation == m.generation
                && latest.completion.status == CompletionStatus::Done
                && !teamwire_core::completion::is_handoff(&latest.completion.summary))
            .then_some(latest.completion.created_at)
        })
        .max()
}

/// True when the target base still resolves to `base_sha`. Uses `^{commit}` so
/// annotated tags match launch's `start_commit`, and checks repo `HEAD` when
/// the spec omitted `base`.
fn base_unchanged(ctx: &Ctx<'_>, repo: &Path, imp: &Member) -> bool {
    let Some(base_sha) = &imp.base_sha else {
        return false;
    };
    let target = match &imp.base {
        Some(base) => format!("{base}^{{commit}}"),
        None => "HEAD^{commit}".to_owned(),
    };
    git::stdout_of(ctx.platform, repo, &["rev-parse", &target])
        .ok()
        .is_some_and(|now| now == *base_sha)
}

/// The member's branch has a commit its base does not. A branch git cannot
/// read counts as none, because the warning never stops a close.
fn has_commits(ctx: &Ctx<'_>, member: &Member) -> bool {
    let (Some(repo), Some(branch), Some(base)) = (
        &member.repo,
        &member.branch,
        member.base_sha.as_ref().or(member.base.as_ref()),
    ) else {
        return false;
    };
    let range = format!("{base}..{branch}");
    git::stdout_of(ctx.platform, repo, &["rev-list", "--count", &range, "--"])
        .ok()
        .and_then(|n| n.parse::<u64>().ok())
        .is_some_and(|n| n > 0)
}
