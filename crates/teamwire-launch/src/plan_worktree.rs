//! The git side of checking a worktree member: branch, base, slug, ignore rule.

use std::path::Path;

use teamwire_core::MemberSpec;

use crate::WorktreePlan;
use crate::git;
use crate::plan::{Bad, Cx, branch_ok};
use crate::validate::is_failed;

pub(crate) fn worktree_plan(
    cx: &mut Cx<'_>,
    child: &MemberSpec,
    repo: &Path,
    bad: &mut Bad<'_>,
    warnings: &mut Vec<String>,
) -> Option<WorktreePlan> {
    let role = child.role.as_str();
    let platform = cx.env.platform;
    let branch = child.branch.clone().unwrap_or_else(|| role.to_owned());
    if !branch_ok(&branch) {
        bad(
            "branch",
            "bad_branch",
            format!("branch {branch:?} is not a usable branch name"),
        );
        return None;
    }
    let slug = branch.replace('/', "-");
    if let Some(other) = cx
        .slugs
        .insert((repo.to_path_buf(), slug.clone()), role.to_owned())
    {
        bad(
            "branch",
            "slug_collision",
            format!("roles {other} and {role} both map to the directory .worktrees/{slug}"),
        );
        return None;
    }
    let path = repo.join(".worktrees").join(&slug);
    let mut reuse = false;
    if path.exists() {
        if leftover_is_reusable(cx, child, repo, &branch, &path) {
            reuse = true;
        } else {
            bad(
                "branch",
                "path_exists",
                format!(
                    "{} already exists. If an earlier launch left it, save or delete what it \
                     holds and run `git worktree remove {}`; otherwise pick another branch",
                    path.display(),
                    path.display()
                ),
            );
            return None;
        }
    }
    match git::run(platform, repo, &["rev-parse", "--git-dir"]) {
        Ok(out) if out.success() => {}
        Ok(out) => {
            bad(
                "repo",
                "not_a_repo",
                format!(
                    "{} is not a git repository: {}",
                    repo.display(),
                    git::failure_text(&out)
                ),
            );
            return None;
        }
        Err(e) => {
            bad("repo", "git_failed", e);
            return None;
        }
    }
    // `branch_ok` keeps the name a safe directory name; git has rules of its
    // own (`foo.lock`, `a/.b`) that only git can check.
    match git::run(platform, repo, &["check-ref-format", "--branch", &branch]) {
        Ok(o) if o.success() => {}
        Ok(_) => {
            bad(
                "branch",
                "bad_branch",
                format!("git does not accept {branch:?} as a branch name"),
            );
            return None;
        }
        Err(e) => {
            bad(
                "branch",
                "git_failed",
                format!("could not check {branch:?}: {e}"),
            );
            return None;
        }
    }
    let head = format!("refs/heads/{branch}");
    let branch_exists = git::run(platform, repo, &["rev-parse", "--verify", "--quiet", &head])
        .is_ok_and(|o| o.success());
    if branch_exists {
        if !reuse && checked_out(platform, repo, &head) {
            bad(
                "branch",
                "branch_checked_out",
                format!(
                    "branch {branch} is already checked out in another worktree of {}; \
                     git allows one checkout per branch",
                    repo.display()
                ),
            );
            return None;
        }
        let ignored = child
            .base
            .as_ref()
            .map_or(String::new(), |b| format!("; base {b} is ignored"));
        warnings.push(format!(
            "role {role}: branch {branch} already exists and is reused{ignored}"
        ));
    } else if let Some(base) = &child.base {
        let spec = format!("{base}^{{commit}}");
        if !git::run(platform, repo, &["rev-parse", "--verify", "--quiet", &spec])
            .is_ok_and(|o| o.success())
        {
            bad(
                "base",
                "bad_base",
                format!("base {base} is not a commit in {}", repo.display()),
            );
            return None;
        }
    }
    let start = if branch_exists {
        head.clone()
    } else {
        child.base.as_deref().unwrap_or("HEAD").to_owned()
    };
    if let Some(why) = task_md_tracked(platform, repo, &start) {
        bad("branch", "task_md_tracked", why);
        return None;
    }
    if let Some(why) = worktrees_not_ignored(platform, repo, &slug) {
        bad("branch", "worktree_not_ignored", why);
        return None;
    }
    Some(WorktreePlan {
        repo: repo.to_path_buf(),
        branch,
        path,
        base: child.base.clone(),
        branch_exists,
        reuse,
    })
}

/// The refusal when `repo` tracks a `TASK.md` at `start`. The brief is
/// written to `TASK.md` in the worktree: a tracked file would be
/// overwritten, and `info/exclude` does nothing for a tracked file. Reopen
/// checks the same before it adds a worktree back.
pub(crate) fn task_md_tracked(
    platform: &dyn teamwire_core::Platform,
    repo: &Path,
    start: &str,
) -> Option<String> {
    let tracked = format!("{start}:TASK.md");
    git::run(platform, repo, &["cat-file", "-e", &tracked])
        .is_ok_and(|o| o.success())
        .then(|| {
            format!(
                "{} tracks a file named TASK.md at {start}; the member's brief is written to \
                 that name in its worktree. Rename the tracked file, or start the member from a \
                 commit without it",
                repo.display()
            )
        })
}

/// The refusal when git does not ignore `.worktrees/<slug>` in `repo`, so
/// `git add -A` there would commit the member's checkout.
pub(crate) fn worktrees_not_ignored(
    platform: &dyn teamwire_core::Platform,
    repo: &Path,
    slug: &str,
) -> Option<String> {
    let ignore_path = format!(".worktrees/{slug}/x");
    git::run(platform, repo, &["check-ignore", "-q", &ignore_path])
        .is_ok_and(|o| o.exit_code == 1)
        .then(|| {
            format!(
                ".worktrees is not ignored by {}; add it to .gitignore, or `git add -A` will \
                 commit the member's checkout",
                repo.display()
            )
        })
}

/// True when `git worktree list` shows `refs/heads/<branch>` checked out.
pub(crate) fn checked_out(platform: &dyn teamwire_core::Platform, repo: &Path, head: &str) -> bool {
    let want = format!("branch {head}");
    git::stdout_of(platform, repo, &["worktree", "list", "--porcelain"])
        .is_ok_and(|text| text.lines().any(|l| l == want))
}

/// A relaunch of a member that failed before it started may use the path an
/// earlier launch could not take back: it is a registered worktree of the same
/// branch and still sits on the commit the member started from.
fn leftover_is_reusable(
    cx: &Cx<'_>,
    child: &MemberSpec,
    repo: &Path,
    branch: &str,
    path: &Path,
) -> bool {
    let platform = cx.env.platform;
    let Some(old) = cx
        .existing
        .and_then(|e| e.members.iter().find(|m| m.role == child.role))
    else {
        return false;
    };
    let started = cx
        .existing
        .is_some_and(|e| e.ever_started.contains(&child.role));
    let (true, false, Some(start)) = (is_failed(old), started, old.base_sha.as_deref()) else {
        return false;
    };
    let Ok(listing) = git::stdout_of(platform, repo, &["worktree", "list", "--porcelain"]) else {
        return false;
    };
    let Ok(real) = std::fs::canonicalize(path) else {
        return false;
    };
    let want_branch = format!("branch refs/heads/{branch}");
    let registered = listing.split("\n\n").any(|entry| {
        let mut lines = entry.lines();
        lines
            .next()
            .and_then(|l| l.strip_prefix("worktree "))
            .is_some_and(|p| std::fs::canonicalize(p).is_ok_and(|p| p == real))
            && entry.lines().any(|l| l == want_branch)
    });
    registered
        && git::stdout_of(platform, path, &["rev-parse", "HEAD"]).is_ok_and(|head| head == start)
}
