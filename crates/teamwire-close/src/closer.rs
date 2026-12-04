//! The warning a whole-team close gives while the team's code has had no
//! closer. Leads closed teams whose implementers' work no closer had
//! checked. The warning is advice: the close still goes on.

use teamwire_core::{CompletionStatus, Member, MemberKind, TeamName, Timestamp};
use teamwire_store::Ctx;

use crate::git;

/// The warning, or `None` once any closer reported (a removed one too),
/// when no implementer branch has a commit of its own, or when a single
/// committed implementer passed review and `teamwire verify` with no
/// post-review code edits and an unchanged base.
pub(crate) fn warning(ctx: &Ctx<'_>, team: &TeamName, members: &[Member]) -> Option<String> {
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
    if let [imp] = committed.as_slice()
        && clean_single_reviewed(ctx, imp, members)
    {
        return None;
    }
    let n = committed.len();
    Some(format!(
        "no closer reported on team {team}, and {n} implementer branch(es) have commits; \
         add one from teamwire preset closer, or close anyway if the user said so."
    ))
}

/// True when the single committed implementer was reviewed, passed verify at
/// its current HEAD with no post-review commits, and its base has not drifted.
fn clean_single_reviewed(ctx: &Ctx<'_>, imp: &Member, members: &[Member]) -> bool {
    let Some(rev_done) = latest_reviewer_done(ctx, members) else {
        return false;
    };
    let (Some(repo), Some(branch)) = (&imp.repo, &imp.branch) else {
        return false;
    };
    if !base_unchanged(ctx, repo, imp) {
        return false;
    }
    let Ok(head) = git::stdout_of(ctx.platform, repo, &["rev-parse", branch]) else {
        return false;
    };
    let Ok((completions, verify_rows)) = ctx.store.read(|tx| {
        let comps = tx.completions_of(&imp.role)?.all_or_corrupt()?;
        let rows = tx.verify_records(&imp.role)?.all_or_corrupt()?;
        Ok((comps, rows))
    }) else {
        return false;
    };
    let gen1_done_before_review = completions.iter().any(|c| {
        c.completion.generation == 1
            && c.completion.status == CompletionStatus::Done
            && c.completion.created_at <= rev_done
    });
    if !gen1_done_before_review {
        return false;
    }
    let passes_at_head: Vec<Timestamp> = verify_rows
        .iter()
        .filter(|r| r.record.head_sha == head && r.record.verdict == "PASS")
        .map(|r| r.recorded_at)
        .collect();
    if passes_at_head.is_empty() {
        return false;
    }
    match imp.generation {
        1 => true,
        // A push/PR reprompt adds no commits, so HEAD already passed verify
        // before generation 2 started. Any Fix Round 1 commit produces a new
        // HEAD that cannot have a pre-gen-2 PASS.
        2 => passes_at_head.iter().any(|&at| at < imp.gen_started_at),
        _ => false,
    }
}

fn latest_reviewer_done(ctx: &Ctx<'_>, members: &[Member]) -> Option<Timestamp> {
    members
        .iter()
        .filter(|m| m.kind == MemberKind::Reviewer)
        .filter_map(|m| {
            ctx.store
                .read(|tx| tx.completions_of(&m.role)?.all_or_corrupt())
                .ok()
        })
        .flatten()
        .filter(|c| c.completion.status == CompletionStatus::Done)
        .map(|c| c.completion.created_at)
        .max()
}

fn base_unchanged(ctx: &Ctx<'_>, repo: &std::path::Path, imp: &Member) -> bool {
    let (Some(base), Some(base_sha)) = (&imp.base, &imp.base_sha) else {
        return true;
    };
    git::stdout_of(ctx.platform, repo, &["rev-parse", base])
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
