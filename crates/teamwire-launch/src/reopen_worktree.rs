//! Reopen's step for a worktree member whose folder is gone, after a close
//! removed it (ADR 0065): the branch rules, then the worktree at its
//! recorded path on its recorded branch, `TASK.md` and its `info/exclude`
//! line, the setup command, and `member.worktree_readded` with the exclude
//! lines that close takes back.
//!
//! Never: add a worktree on a branch with commits after its recorded tip
//! unless `--accept-moved` said so; add one detached at a rescue branch;
//! write anything on a dry run; force any git command.

use std::path::Path;

use serde_json::{Value, json};
use teamwire_core::{EventType, Member, Role};
use teamwire_store::{ClosedBranch, Ctx, TeamRow};

use crate::WorktreePlan;
use crate::git::{failure_text, run, stdout_of};
use crate::member_parts::Dirs;
use crate::member_steps::{run_setup_script, write_file};
use crate::plan_worktree::{task_md_tracked, worktrees_not_ignored};
use crate::reopen::{ReopenOpts, ReopenOutcome};
use crate::worktree::{self, Excluded};
use crate::worktree_lock::lock_worktrees;

/// How many commits a refusal lists before it gives only a count.
const SHOWN_COMMITS: usize = 10;

/// What reopen says about one member besides its outcome: notes on its
/// session and branch, and warnings, each already naming the member.
#[derive(Debug, Default)]
pub(crate) struct Said {
    pub(crate) notes: Vec<String>,
    pub(crate) warnings: Vec<String>,
}

/// What a re-add needs from the member's record.
struct Recorded<'m> {
    repo: &'m Path,
    branch: &'m str,
    path: &'m Path,
}

/// What the branch rules found: the tip to add at, whether the branch had
/// moved past its recorded tip (so `--accept-moved` let it through), and
/// whether git still lists the member's own worktree after its folder was
/// deleted by hand.
struct Checked {
    tip: String,
    moved: bool,
    stale_record: bool,
}

/// True when `member` worked in a worktree that reopen must add back: its
/// folder is gone, or a close removed it since launch or a reopen last made
/// it. A folder at the path after such a close is not the member's: another
/// team's member on the same branch gets the same path, and a re-add that
/// stopped leaves its folder there too.
pub(crate) fn needs_readd(ctx: &Ctx<'_>, member: &Member) -> Result<bool, ReopenOutcome> {
    if member.mode != teamwire_core::Mode::Worktree {
        return Ok(false);
    }
    let removed = ctx
        .store
        .read(|tx| tx.worktree_removed_by_close(&member.role))
        .map_err(|e| ReopenOutcome::failed(format!("the store could not be read: {e}")))?;
    Ok(removed || !member.cwd.is_dir())
}

/// Re-adds the worktree of `member` when `needs_readd` says so. `Ok` with
/// nothing to do for any other member. On a dry run it only checks, and
/// says in `notes` what it would do. A refusal changes nothing.
pub(crate) fn readd(
    ctx: &mut Ctx<'_>,
    team: &TeamRow,
    member: &Member,
    opts: &ReopenOpts,
    said: &mut Said,
) -> Result<(), ReopenOutcome> {
    if !needs_readd(ctx, member)? {
        return Ok(());
    }
    let (Some(repo), Some(branch)) = (&member.repo, &member.branch) else {
        return Err(ReopenOutcome::refused(format!(
            "its worktree {} is gone, and no repository or branch is recorded to add it back",
            member.cwd.display()
        )));
    };
    let rec = Recorded {
        repo,
        branch,
        path: &member.cwd,
    };
    let checked = branch_rules(ctx, member, &rec, opts, said)?;
    if opts.dry_run {
        // The setup is read on a dry run too, so its missing-setup warning
        // comes while `--setup` can still be given.
        setup_for(ctx, &member.role, opts, &mut said.warnings).map_err(ReopenOutcome::failed)?;
        said.notes.push(format!(
            "would add the worktree back at {} on branch {branch}",
            rec.path.display()
        ));
        return Ok(());
    }
    add_back(ctx, team, member, &rec, &checked, opts, said)
}

/// The branch rules: a rescue branch, a deleted branch, a taken path, a
/// branch checked out elsewhere, and commits after the recorded tip each
/// refuse. Returns the branch's tip now.
fn branch_rules(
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

fn add_back(
    ctx: &mut Ctx<'_>,
    team: &TeamRow,
    member: &Member,
    rec: &Recorded<'_>,
    checked: &Checked,
    opts: &ReopenOpts,
    said: &mut Said,
) -> Result<(), ReopenOutcome> {
    let tip = checked.tip.as_str();
    if checked.stale_record {
        // git refuses to add at a path it still lists, so its record of the
        // deleted folder goes first, as close prunes after its removes.
        let pruned = lock_worktrees(ctx.platform, ctx.home, rec.repo)
            .and_then(|_lock| run(ctx.platform, rec.repo, &["worktree", "prune"]))
            .and_then(|out| {
                if out.success() {
                    Ok(())
                } else {
                    Err(failure_text(&out))
                }
            });
        if let Err(why) = pruned {
            return Err(ReopenOutcome::failed(format!(
                "git's record of the deleted worktree could not be pruned: {why}"
            )));
        }
    }
    let warnings = &mut said.warnings;
    let role = &member.role;
    let plan = WorktreePlan {
        repo: rec.repo.to_path_buf(),
        branch: rec.branch.to_owned(),
        path: rec.path.to_path_buf(),
        base: None,
        branch_exists: true,
        reuse: false,
    };
    let made = worktree::add(ctx.platform, ctx.home, &plan, tip)
        .map_err(|why| ReopenOutcome::failed(format!("its worktree could not be added: {why}")))?;
    let mut excluded: Vec<Excluded> = Vec::new();
    // Launch's undo order: the worktree (no force), then the exclude lines,
    // so `TASK.md` is still ignored when git checks the worktree is clean.
    let undo = |ctx: &Ctx<'_>, excluded: &[Excluded], why: String| {
        let mut said = vec![why, worktree::remove(ctx.platform, ctx.home, &made).0];
        for e in excluded {
            said.push(worktree::unexclude(ctx.platform, ctx.home, e));
        }
        ReopenOutcome::refused(said.join("; "))
    };
    // git adds an existing branch by its name, so a branch that moved while
    // reopen waited for the worktree lock is checked out at its new tip,
    // which the branch rules never saw.
    let head = stdout_of(ctx.platform, rec.path, &["rev-parse", "HEAD"]);
    if head.as_deref() != Ok(tip) {
        let now = head.unwrap_or_else(|e| format!("unknown ({e})"));
        return Err(undo(
            ctx,
            &excluded,
            format!(
                "branch {} moved to {} while reopen added its worktree at {}; run reopen again \
                 to check the branch anew",
                rec.branch,
                short(&now),
                short(tip)
            ),
        ));
    }
    let dirs = Dirs {
        team: ctx.home.join("teams").join(team.name.as_str()),
    };
    match std::fs::read(dirs.brief(role)) {
        Ok(brief) => {
            if let Err(why) = write_file(ctx.platform, &rec.path.join("TASK.md"), &brief, 0o644) {
                return Err(undo(ctx, &excluded, why));
            }
        }
        Err(e) => warnings.push(format!(
            "{role}: TASK.md was not written, because its brief {} cannot be read ({e})",
            dirs.brief(role).display()
        )),
    }
    match worktree::exclude_task_md(ctx.platform, ctx.home, rec.path) {
        Ok(added) => excluded.extend(added),
        Err(why) => warnings.push(format!("{role}: {why}")),
    }
    let setup = setup_for(ctx, role, opts, warnings).map_err(|why| undo(ctx, &excluded, why))?;
    if !setup.trim().is_empty() {
        let log = dirs.setup_log(role);
        if let Err(why) = run_setup_script(ctx, &team.name, role, rec.path, &setup, &log) {
            return Err(undo(ctx, &excluded, why));
        }
        let (setup_notes, added) = worktree::exclude_setup_files(ctx.platform, ctx.home, rec.path);
        excluded.extend(added);
        warnings.extend(setup_notes.into_iter().map(|n| format!("{role}: {n}")));
    }
    let data = json!({
        "path": rec.path.to_string_lossy(),
        "branch": rec.branch,
        "tip": tip,
        "accepted_moved": opts.accept_moved,
        "moved": checked.moved,
        "setup": setup,
        "excluded": excluded
            .iter()
            .map(|e| json!({ "file": e.file.display().to_string(), "lines": e.lines }))
            .collect::<Vec<Value>>(),
    });
    let at = ctx.clock.now();
    let written = ctx.store.write(|tx| {
        tx.record_event(
            at,
            EventType::MemberWorktreeReadded,
            Some(role),
            None,
            &data,
        )
        .map(|_| ())
    });
    if let Err(e) = written {
        return Err(undo(
            ctx,
            &excluded,
            format!("the added worktree could not be recorded: {e}"),
        ));
    }
    said.notes.push(format!(
        "worktree added back at {} on branch {}",
        rec.path.display(),
        rec.branch
    ));
    Ok(())
}

/// The setup command for a re-added worktree: the recorded one, else
/// `--setup`, else none, with a warning that the checkout has no
/// dependencies installed.
fn setup_for(
    ctx: &Ctx<'_>,
    role: &Role,
    opts: &ReopenOpts,
    warnings: &mut Vec<String>,
) -> Result<String, String> {
    let recorded = ctx
        .store
        .read(|tx| tx.recorded_setup(role))
        .map_err(|e| format!("the store could not be read: {e}"))?;
    Ok(match (recorded, &opts.setup) {
        (Some(cmd), _) => cmd,
        (None, Some(cmd)) => cmd.clone(),
        (None, None) => {
            warnings.push(format!(
                "{role}: the store records no setup command for this member (an older build \
                 launched it), so its worktree has no dependencies installed; pass --setup CMD \
                 to run one"
            ));
            String::new()
        }
    })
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

fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

/// Makes the member's scratch folder again, empty, when a close deleted it.
/// A folder that is still there stays as it is.
pub(crate) fn scratch_again(
    ctx: &Ctx<'_>,
    team: &TeamRow,
    role: &Role,
    warnings: &mut Vec<String>,
) {
    let dir = teamwire_core::team_scratch_dir(ctx.home, &team.name).join(role.as_str());
    if dir.is_dir() {
        return;
    }
    if let Err(e) = std::fs::create_dir_all(&dir) {
        warnings.push(format!(
            "{role}: its scratch folder {} could not be made again: {e}",
            dir.display()
        ));
    }
}
