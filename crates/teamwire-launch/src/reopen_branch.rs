//! The branch rules of reopen's worktree re-add (ADR 0065): a rescue
//! branch, a deleted branch, a taken path, launch's refusals for `TASK.md`
//! and `.worktrees/`, a branch checked out elsewhere, and commits after the
//! recorded tip each refuse the member.
//!
//! Never: write anything; let a moved or rewritten branch through unless
//! `--accept-moved` said so.

use std::path::Path;

use teamwire_core::Member;
use teamwire_store::{ClosedBranch, Ctx};

use crate::git::{run, stdout_of};
use crate::plan_worktree::{task_md_tracked, worktrees_not_ignored};
use crate::reopen::{ReopenOpts, ReopenOutcome};
use crate::reopen_worktree::{Recorded, Said};

/// How many commits a refusal lists before it gives only a count.
const SHOWN_COMMITS: usize = 10;

/// What the branch rules found: the tip to add at, whether the branch had
/// moved past its recorded tip (so `--accept-moved` let it through), and
/// whether git still lists the member's own worktree after its folder was
/// deleted by hand.
pub(crate) struct Checked {
    pub(crate) tip: String,
    pub(crate) moved: bool,
    pub(crate) stale_record: bool,
}

/// The branch rules: a rescue branch, a deleted branch, a taken path, a
/// branch checked out elsewhere, and commits after the recorded tip each
/// refuse. Returns the branch's tip now.
pub(crate) fn branch_rules(
    ctx: &Ctx<'_>,
    member: &Member,
    rec: &Recorded<'_>,
    opts: &ReopenOpts,
    said: &mut Said,
) -> Result<Checked, ReopenOutcome> {
    let role = &member.role;
    let platform = ctx.platform;
    let store_error = |e: teamwire_store::StoreError| {
        ReopenOutcome::failed(format!("the store could not be read: {e}"))
    };
    let closed = ctx
        .store
        .read(|tx| tx.closed_branch(role))
        .map_err(store_error)?;
    if let Some(ClosedBranch {
        rescue: Some(rescue),
        ..
    }) = &closed
    {
        return Err(ReopenOutcome::refused(format!(
            "close kept this member's newest work on the rescue branch {rescue}, not on {}; \
             add a new member on {rescue} with teamwire launch --add",
            rec.branch
        )));
    }
    let head = format!("refs/heads/{}", rec.branch);
    let now = stdout_of(
        platform,
        rec.repo,
        &["rev-parse", "--verify", "--quiet", &head],
    )
    .ok()
    .filter(|sha| !sha.is_empty())
    .ok_or_else(|| {
        ReopenOutcome::refused(format!(
            "its branch {} is gone from {}, so its worktree cannot be added back",
            rec.branch,
            rec.repo.display()
        ))
    })?;
    if rec.path.symlink_metadata().is_ok() {
        return Err(ReopenOutcome::refused(format!(
            "{} already exists. Save or delete what it holds and run `git worktree remove {}`, \
             then run reopen again",
            rec.path.display(),
            rec.path.display()
        )));
    }
    // Launch's refusals for the folder and `TASK.md`, at the branch's tip:
    // the repository may have changed since the member was launched.
    let slug = rec
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Some(why) = task_md_tracked(platform, rec.repo, &head)
        .or_else(|| worktrees_not_ignored(platform, rec.repo, &slug))
    {
        return Err(ReopenOutcome::refused(why));
    }
    let listed = Listed::of(platform, rec.repo, &head, rec.path);
    if listed.elsewhere {
        return Err(ReopenOutcome::refused(format!(
            "branch {} is already checked out in another worktree of {}; git allows one \
             checkout per branch",
            rec.branch,
            rec.repo.display()
        )));
    }
    let recorded = match closed.and_then(|c| c.tip) {
        Some(tip) => Some((tip, "close's record")),
        None => ctx
            .store
            .read(|tx| tx.newest_verified_head(role))
            .map_err(store_error)?
            .map(|sha| {
                (
                    sha,
                    "the newest teamwire verify record, as close recorded no tip",
                )
            }),
    };
    // `tip..now` lists the commits on the branch's tip that the recorded tip
    // lacks, for a moved and a rewritten branch alike: those are the commits
    // teamwire verify would count as the member's own.
    let moved = match &recorded {
        Some((tip, _)) if *tip == now => None,
        Some((tip, source)) if is_ancestor(ctx, rec.repo, tip, &now) => Some(format!(
            "branch {} has commits after its recorded tip {} ({source}):\n{}",
            rec.branch,
            short(tip),
            commits_since(ctx, rec.repo, tip, &now)
        )),
        Some((tip, source)) => Some(format!(
            "branch {} was rewritten: its tip {} does not come after its recorded tip {} \
             ({source}). The commits on its tip that the recorded tip lacks:\n{}",
            rec.branch,
            short(&now),
            short(tip),
            commits_since(ctx, rec.repo, tip, &now)
        )),
        None => Some(format!(
            "no tip of branch {} is recorded, so commits made after the close cannot be told \
             from the member's own",
            rec.branch
        )),
    };
    match (moved, &recorded) {
        (None, Some((tip, source))) => {
            said.notes.push(format!(
                "branch {} is at its recorded tip {} ({source})",
                rec.branch,
                short(tip)
            ));
            Ok(listed.checked(now, false))
        }
        (Some(why), _) if opts.accept_moved => {
            said.warnings.push(format!(
                "{role}: {why}\n--accept-moved: teamwire verify will count those commits as {role}'s own"
            ));
            Ok(listed.checked(now, true))
        }
        (Some(why), _) => Err(ReopenOutcome::refused(format!(
            "{why}\nto add the worktree back anyway, run reopen again with --accept-moved; \
             teamwire verify will then count those commits as this member's own"
        ))),
        (None, None) => Ok(listed.checked(now, false)),
    }
}

/// What `git worktree list` says about the member's branch.
struct Listed {
    /// The branch is checked out in a worktree other than the member's own.
    elsewhere: bool,
    /// git still lists the member's own path, whose folder is gone
    /// (`prunable`): a folder deleted by hand on an open team. A close
    /// prunes after it removes worktrees, so after a close this is false.
    stale_own: bool,
}

impl Listed {
    fn of(platform: &dyn teamwire_core::Platform, repo: &Path, head: &str, own: &Path) -> Self {
        let want = format!("branch {head}");
        let own = resolved(own);
        let mut listed = Self {
            elsewhere: false,
            stale_own: false,
        };
        let Ok(text) = stdout_of(platform, repo, &["worktree", "list", "--porcelain"]) else {
            return listed;
        };
        for block in text.split("\n\n") {
            let is_own = block
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("worktree "))
                .is_some_and(|p| resolved(Path::new(p)) == own);
            let prunable = block.lines().any(|l| l.starts_with("prunable"));
            if is_own && prunable {
                listed.stale_own = true;
            } else if block.lines().any(|l| l == want) {
                listed.elsewhere = true;
            }
        }
        listed
    }

    fn checked(&self, tip: String, moved: bool) -> Checked {
        Checked {
            tip,
            moved,
            stale_record: self.stale_own,
        }
    }
}

/// `path` with its parent's symbolic links resolved (macOS lists
/// `/private/var` for `/var`). The path itself may be gone, so only the
/// parent is resolved.
fn resolved(path: &Path) -> std::path::PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => {
            std::fs::canonicalize(parent).map_or_else(|_| path.to_path_buf(), |p| p.join(name))
        }
        _ => path.to_path_buf(),
    }
}

fn is_ancestor(ctx: &Ctx<'_>, repo: &Path, old: &str, new: &str) -> bool {
    run(
        ctx.platform,
        repo,
        &["merge-base", "--is-ancestor", old, new],
    )
    .is_ok_and(|o| o.success())
}

/// The commits reachable from `new` that `old` lacks, newest first, as
/// `git log --oneline` lines: at most `SHOWN_COMMITS`, then how many more.
fn commits_since(ctx: &Ctx<'_>, repo: &Path, old: &str, new: &str) -> String {
    let range = format!("{old}..{new}");
    let Ok(text) = stdout_of(
        ctx.platform,
        repo,
        &["log", "--oneline", "--no-decorate", &range],
    ) else {
        return "(git could not list them)".to_owned();
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut shown: Vec<String> = lines
        .iter()
        .take(SHOWN_COMMITS)
        .map(|l| format!("  {l}"))
        .collect();
    if lines.len() > SHOWN_COMMITS {
        shown.push(format!(
            "  ... and {} more",
            lines.len().saturating_sub(SHOWN_COMMITS)
        ));
    }
    shown.push(format!("{} commit(s) in all", lines.len()));
    shown.join("\n")
}

pub(crate) fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}
