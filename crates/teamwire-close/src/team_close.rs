//! Closing the whole team, in the fixed order of CLS-1, under the close lock.

use std::path::{Path, PathBuf};

use serde_json::json;
use teamwire_core::platform::ProcessRef;
use teamwire_core::{EventType, Member, Mode, Pid, TeamName, TeamState};
use teamwire_store::{CloseEnd, Ctx, TeamRow};

use crate::facts::{self, live};
use crate::member_close::{close_place, ignored_warning, kept_branches, remove_worktree};
use crate::{
    CloseOpts, CloseReport, StepOutcome, archive, delete, exclude, fact_sheet, git, hold,
    worktree_lock,
};

/// `close --clear-stale-lock`: clears a lock whose owner is dead, and nothing
/// else. A live owner is never cleared.
pub(crate) fn clear_stale_lock(ctx: &mut Ctx<'_>) -> CloseReport {
    let mut report = CloseReport::default();
    let team = match read(ctx) {
        Ok((team, _)) => team,
        Err(why) => {
            report.refusals.push(why);
            return report;
        }
    };
    let owner = facts::close_owner(&team);
    if team.state == TeamState::Closing {
        if let Some(live) = owner.filter(|o| ctx.platform.process_alive(*o)) {
            report.refusals.push(format!(
                "the close lock belongs to pid {}, which is running; nothing was cleared",
                live.pid
            ));
            return report;
        }
        let now = ctx.clock.now();
        return match ctx.store.write(|tx| tx.clear_stale_close_lock(now, owner)) {
            // The update matched no row: another close took the lock, another
            // clear got there first, or the close finished.
            Ok(false) => {
                report.refusals.push(
                    "the close lock changed after it was checked (another close took it, or it was already cleared or released); nothing was cleared"
                        .to_owned(),
                );
                report
            }
            Ok(true) => {
                report.steps.push(StepOutcome {
                    step: "clear_stale_lock".to_owned(),
                    ok: true,
                    detail: "the close lock of a dead process was cleared; run the close again"
                        .to_owned(),
                });
                report
            }
            Err(e) => {
                report.stopped_at = Some("clear_stale_lock".to_owned());
                report.steps.push(StepOutcome {
                    step: "clear_stale_lock".to_owned(),
                    ok: false,
                    detail: e.to_string(),
                });
                report
            }
        };
    }
    report.steps.push(StepOutcome {
        step: "clear_stale_lock".to_owned(),
        ok: true,
        detail: "no close lock is held".to_owned(),
    });
    report
}

/// The team and its members, read fresh.
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]
pub(crate) fn read(ctx: &Ctx<'_>) -> Result<(TeamRow, Vec<Member>), String> {
    let team = ctx
        .store
        .read(|tx| tx.team())
        .map_err(|e| format!("the team cannot be read: {e}"))?
        .ok_or_else(|| "the store has no team row".to_owned())?;
    let members = ctx
        .store
        .read(|tx| tx.members()?.all_or_corrupt())
        .map_err(|e| format!("the members cannot be read: {e}"))?;
    Ok((team, members))
}

/// Runs the close of a team whose plan had no refusal.
pub(crate) fn run(ctx: &mut Ctx<'_>, opts: CloseOpts, observer: &dyn Fn(&str)) -> CloseReport {
    let team = match read(ctx) {
        Ok((team, _)) => team,
        Err(why) => {
            return CloseReport {
                refusals: vec![why],
                ..CloseReport::default()
            };
        }
    };
    let mut seq = Seq {
        team_dir: ctx.home.join("teams").join(team.name.as_str()),
        team: team.name.clone(),
        ctx,
        observer,
        report: CloseReport::default(),
        opts,
    };
    if team.state == TeamState::Closed {
        seq.finish_resumed();
    } else {
        seq.run_locked();
    }
    seq.report
}

struct Seq<'a, 'c> {
    ctx: &'a mut Ctx<'c>,
    observer: &'a dyn Fn(&str),
    report: CloseReport,
    opts: CloseOpts,
    team_dir: PathBuf,
    team: TeamName,
}

impl Seq<'_, '_> {
    /// Records how a step went, in the report and as `close.step`. Returns
    /// whether the sequence goes on. A failure names the step it stopped at.
    fn done(&mut self, step: &str, result: Result<String, String>) -> bool {
        self.done_with(step, result, serde_json::Map::new())
    }

    /// `done`, with `extra` added to the `close.step` data.
    fn done_with(
        &mut self,
        step: &str,
        result: Result<String, String>,
        extra: serde_json::Map<String, serde_json::Value>,
    ) -> bool {
        let (ok, detail) = match result {
            Ok(detail) => (true, detail),
            Err(detail) => (false, detail),
        };
        let now = self.ctx.clock.now();
        let mut data = json!({
            "step": step,
            "outcome": if ok { "ok" } else { "failed" },
            "reason": detail,
        });
        if let Some(map) = data.as_object_mut() {
            map.extend(extra);
        }
        if let Err(e) = self
            .ctx
            .store
            .write(|tx| tx.record_event(now, EventType::CloseStep, None, None, &data))
        {
            tracing::warn!(step, error = %e, "close.step could not be recorded");
        }
        self.report.steps.push(StepOutcome {
            step: step.to_owned(),
            ok,
            detail,
        });
        if !ok {
            self.report.stopped_at = Some(step.to_owned());
        }
        ok
    }

    /// The steps of a team that is `open`: take the lock, then the order.
    fn run_locked(&mut self) {
        (self.observer)("lock");
        let now = self.ctx.clock.now();
        let pid = Pid::new(std::process::id());
        let me = ProcessRef {
            pid,
            started: self.ctx.platform.process_started(pid),
        };
        match self.ctx.store.write(|tx| tx.begin_close(now, me)) {
            Ok(true) => {}
            Ok(false) => {
                self.report
                    .refusals
                    .push("the team is not open: another close holds the lock".to_owned());
                return;
            }
            Err(e) => {
                self.done(
                    "lock",
                    Err(format!("the close lock could not be taken: {e}")),
                );
                return;
            }
        }
        self.done("lock", Ok(format!("close lock taken by pid {pid}")));
        if !(self.recheck_outcome() && self.locked_steps()) {
            let step = self.report.stopped_at.clone().unwrap_or_default();
            self.give_up(&step);
            return;
        }
        // The team is closed. What is left must not reopen it: the archive
        // and the state directory are ordinary steps that can be run again.
        self.finish_resumed();
    }

    /// Undoes the lock after a step failed, so the next run starts from the
    /// first step. The archive that was taken stays, and is named in the report.
    fn give_up(&mut self, step: &str) {
        let now = self.ctx.clock.now();
        let end = CloseEnd::Failed {
            step: step.to_owned(),
        };
        if let Err(e) = self.ctx.store.write(|tx| tx.finish_close(now, &end)) {
            tracing::warn!(step, error = %e, "the close lock could not be given back");
        }
    }

    /// The outcome checks again, now that the lock stops every new send and
    /// reprompt (ADR 0059): a result that changed since the plan stops the
    /// close before anything is taken away. An `--abandon` reason is
    /// recorded here as its own step.
    fn recheck_outcome(&mut self) -> bool {
        (self.observer)("expect");
        let refusals = match read(self.ctx) {
            Ok((team, members)) => {
                crate::expect::outcome_refusals(self.ctx, &team, &members, &self.opts)
            }
            Err(why) => vec![why],
        };
        if !refusals.is_empty() {
            return self.done(
                "expect",
                Err(format!(
                    "the world changed under the lock: {}",
                    refusals.join("; ")
                )),
            );
        }
        if let Some(why) = self.opts.abandon.clone() {
            return self.done(
                "abandon",
                Ok(format!("closing as it is (--abandon): {why}")),
            );
        }
        if self.opts.expect.is_empty() {
            return true;
        }
        let names: Vec<String> = self.opts.expect.iter().map(ToString::to_string).collect();
        self.done(
            "expect",
            Ok(format!("results as expected: {}", names.join(", "))),
        )
    }

    /// Export the team's facts, archive, verify, remove worktrees, close
    /// places, release the hold, and mark the team closed. False at the first
    /// step that fails.
    fn locked_steps(&mut self) -> bool {
        self.export_facts()
            && self.archive()
            && self.verify_archive(false)
            && self.remove_worktrees()
            && self.close_places()
            && self.release_hold()
            && self.finish()
    }

    /// Writes `facts.json` into the team directory before the archive copies
    /// it. A fact store that cannot be read skips the export; close goes on.
    fn export_facts(&mut self) -> bool {
        (self.observer)("export_facts");
        let (team, _) = match read(self.ctx) {
            Ok(pair) => pair,
            Err(why) => return self.done("export_facts", Err(why)),
        };
        let detail = fact_sheet::export(self.ctx, &team.ulid, &self.team_dir);
        self.done("export_facts", Ok(detail))
    }

    /// Retires the team's working memory, now that the team is closed. A
    /// resumed close runs it again, which changes nothing; a fact store that
    /// cannot be written skips it, and close goes on.
    fn retire_team_facts(&mut self) {
        (self.observer)("retire_team_facts");
        let detail = match read(self.ctx) {
            Ok((team, _)) => fact_sheet::retire(self.ctx, &team.ulid),
            Err(why) => format!("skipped: {why}"),
        };
        self.done("retire_team_facts", Ok(detail));
    }

    fn archive(&mut self) -> bool {
        (self.observer)("archive");
        let (team, _) = match read(self.ctx) {
            Ok(pair) => pair,
            Err(why) => return self.done("archive", Err(why)),
        };
        let dest = archive::destination(self.ctx, &team.name, &self.opts);
        let result = archive::write(self.ctx, &team.name, &self.team_dir, &dest);
        if result.is_ok() || dest.exists() {
            self.report.archive = Some(dest);
        }
        self.done("archive", result)
    }

    fn verify_archive(&mut self, expect_closed: bool) -> bool {
        (self.observer)("verify_archive");
        let Some(dest) = self.report.archive.clone() else {
            return self.done(
                "verify_archive",
                Err("there is no archive to verify".to_owned()),
            );
        };
        let result = archive::verify(self.ctx, &self.team_dir, &dest, expect_closed)
            .map(|()| "every file hashes to SHA256SUMS and matches the team directory".to_owned());
        self.done("verify_archive", result)
    }

    /// Busy and dirty state, read again under the lock (CLS-3), right before
    /// a step that destroys something.
    fn recheck(&self) -> Result<Vec<Member>, String> {
        let (team, members) = read(self.ctx)?;
        let refusals = facts::member_refusals(self.ctx, &team.name, &members);
        if refusals.is_empty() {
            Ok(members)
        } else {
            Err(format!(
                "the world changed under the lock: {}",
                refusals.join("; ")
            ))
        }
    }

    fn remove_worktrees(&mut self) -> bool {
        (self.observer)("remove_worktrees");
        let members = match self.recheck() {
            Ok(members) => members,
            Err(why) => return self.done("remove_worktrees", Err(why)),
        };
        let mut problems = Vec::new();
        let mut notes = Vec::new();
        let mut repos: Vec<&Path> = Vec::new();
        // Where each worktree's branch stood, and any rescue branch, so a
        // reopen that adds the worktree again can tell commits made after
        // the close from the member's own (ADR 0065).
        let mut tips = serde_json::Map::new();
        let mut rescues = serde_json::Map::new();
        for member in live(&members).filter(|m| m.mode == Mode::Worktree) {
            if self.records_tip(member, &mut notes)
                && let (Some(repo), Some(branch)) = (&member.repo, &member.branch)
                && let Some(tip) = git::branch_tip(self.ctx.platform, repo, branch)
            {
                tips.insert(member.role.to_string(), json!(tip));
            }
            let detached = match kept_branches(self.ctx, &self.team, member, false) {
                Ok(kept) => {
                    self.report.branches_kept.extend(kept.branches);
                    self.report.unpushed.extend(kept.unpushed);
                    if let Some(rescue) = kept.rescue {
                        rescues.insert(member.role.to_string(), json!(rescue));
                    }
                    kept.detached
                }
                Err(why) => {
                    problems.push(why);
                    continue;
                }
            };
            if let Some(detail) = ignored_warning(self.ctx, member) {
                self.report.steps.push(StepOutcome {
                    step: member.role.to_string(),
                    ok: true,
                    detail,
                });
            }
            // A commit on a detached HEAD moves no branch, so one made after
            // the last HEAD check would be on no ref once the worktree goes:
            // the agent stops first. A HEAD on a branch keeps such a commit.
            if detached {
                match close_place(self.ctx, &self.team, member) {
                    Ok(note) => notes.extend(note),
                    Err(why) => {
                        problems.push(why);
                        continue;
                    }
                }
            }
            match remove_worktree(self.ctx, member) {
                Ok(note) => notes.push(note),
                Err(why) => problems.push(why),
            }
            // One prune per repository: it forgets every gone worktree of
            // that repository at once, and each prune waits for the
            // worktree lock on its own.
            if let Some(repo) = &member.repo
                && !repos.contains(&repo.as_path())
            {
                repos.push(repo);
            }
        }
        for repo in repos {
            // Forget worktree records whose directory is gone; never a force.
            worktree_lock::prune(self.ctx.platform, self.ctx.home, repo);
        }
        let alive: Vec<&Member> = live(&members).collect();
        notes.extend(exclude::take_back(self.ctx, &alive));
        let mut extra = serde_json::Map::new();
        extra.insert("tips".to_owned(), tips.into());
        extra.insert("rescues".to_owned(), rescues.into());
        self.done_all_with(
            "remove_worktrees",
            &notes,
            &problems,
            "no worktrees to remove",
            extra,
        )
    }

    /// Whether this close records `member`'s branch tip. A member whose
    /// folder exists is recorded. A member whose folder is already gone is
    /// recorded only when no earlier close recorded it: after a restore
    /// that did not add the member back, the earlier record is where the
    /// member's own work ended, and the branch may have moved since.
    fn records_tip(&self, member: &Member, notes: &mut Vec<String>) -> bool {
        if member.cwd.is_dir() {
            return true;
        }
        match self.ctx.store.read(|tx| tx.closed_branch(&member.role)) {
            Ok(earlier) => earlier.is_none(),
            Err(e) => {
                notes.push(format!(
                    "{}: its branch tip was not recorded, as the store could not be read: {e}",
                    member.role
                ));
                false
            }
        }
    }

    fn close_places(&mut self) -> bool {
        (self.observer)("close_places");
        let members = match self.recheck() {
            Ok(members) => members,
            Err(why) => return self.done("close_places", Err(why)),
        };
        let mut problems = Vec::new();
        let mut notes = Vec::new();
        for member in live(&members) {
            match close_place(self.ctx, &self.team, member) {
                Ok(Some(note)) => notes.push(note),
                Ok(None) => {}
                Err(why) => problems.push(why),
            }
        }
        self.done_all("close_places", &notes, &problems, "no places recorded")
    }

    fn release_hold(&mut self) -> bool {
        (self.observer)("release_hold");
        let (team, _) = match read(self.ctx) {
            Ok(pair) => pair,
            Err(why) => return self.done("release_hold", Err(why)),
        };
        let result = hold::release(self.ctx, &team);
        self.done("release_hold", result)
    }

    /// The team becomes `closed` here, and `team.closed` is written.
    fn finish(&mut self) -> bool {
        (self.observer)("finish");
        let now = self.ctx.clock.now();
        let result = match self
            .ctx
            .store
            .write(|tx| tx.finish_close(now, &CloseEnd::Completed))
        {
            Ok(true) => Ok("the team is closed".to_owned()),
            Ok(false) => Err("the close lock is no longer held".to_owned()),
            Err(e) => Err(format!("the team could not be marked closed: {e}")),
        };
        self.done("finish", result)
    }

    /// What follows a closed team: the archive gets a second backup so its
    /// database holds `team.closed`, then the state directory goes last.
    /// Every step is safe to run again on a closed team.
    fn finish_resumed(&mut self) {
        self.retire_team_facts();
        if self.report.archive.is_none() {
            // A rerun on a team that is already closed: nothing in the
            // archive yet, so the whole archive is taken and checked first.
            if !(self.archive() && self.verify_archive(true)) {
                return;
            }
        } else if !self.refresh_archive() {
            return;
        }
        self.delete_state();
    }

    fn refresh_archive(&mut self) -> bool {
        (self.observer)("archive_final");
        let Some(dest) = self.report.archive.clone() else {
            return self.done("archive_final", Err("there is no archive".to_owned()));
        };
        let result = archive::refresh_db(self.ctx, &dest)
            .and_then(|()| archive::verify(self.ctx, &self.team_dir, &dest, true))
            .map(|()| "the archived database now holds team.closed".to_owned());
        self.done("archive_final", result)
    }

    fn delete_state(&mut self) -> bool {
        (self.observer)("delete_state");
        if self.opts.keep_state {
            return self.done(
                "delete_state",
                Ok(format!("kept {}, marked closed", self.team_dir.display())),
            );
        }
        // The last look before the only copy goes: everything still on disk
        // must be in the archive, byte for byte.
        let Some(dest) = self.report.archive.clone() else {
            return self.done("delete_state", Err("there is no archive".to_owned()));
        };
        // Held from the check through the rename out of `teams/`: a restore
        // that opened the folder in place in between would lose it.
        let restores = match delete::lock_restores(self.ctx, &self.team) {
            Ok(lock) => lock,
            Err(why) => return self.done("delete_state", Err(why)),
        };
        if let Err(why) = archive::verify(self.ctx, &self.team_dir, &dest, true) {
            return self.done("delete_state", Err(why));
        }
        // Staged first: a kill after the team directory is gone must not
        // leave a cache no later close can reach.
        let staged = delete::stage_caches(self.ctx, &self.team);
        let result = delete::delete_team_dir(self.ctx, &self.team, &self.team_dir);
        drop(restores);
        let notes: Vec<String> = staged
            .into_iter()
            .map(|(what, staged)| delete::remove_staged(what, staged))
            .collect();
        let result = result.map(|detail| {
            [detail]
                .into_iter()
                .chain(notes)
                .collect::<Vec<_>>()
                .join("; ")
        });
        self.done("delete_state", result)
    }

    /// One step over many members: every member is tried, and any problem
    /// stops the sequence after the loop.
    fn done_all(&mut self, step: &str, notes: &[String], problems: &[String], none: &str) -> bool {
        self.done_all_with(step, notes, problems, none, serde_json::Map::new())
    }

    /// `done_all`, with `extra` added to the `close.step` data.
    fn done_all_with(
        &mut self,
        step: &str,
        notes: &[String],
        problems: &[String],
        none: &str,
        extra: serde_json::Map<String, serde_json::Value>,
    ) -> bool {
        let result = if problems.is_empty() {
            Ok(if notes.is_empty() {
                none.to_owned()
            } else {
                notes.join("; ")
            })
        } else {
            Err(problems.join("; "))
        };
        self.done_with(step, result, extra)
    }
}
