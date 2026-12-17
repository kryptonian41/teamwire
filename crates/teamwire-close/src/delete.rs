//! Deleting a closed team's state directory so that a kill at any moment
//! leaves either the whole directory, database included, or no directory.
//! `remove_dir_all` removes files one at a time, so a kill partway through
//! once left a `teams/<team>` with no `team.db`: nothing could read it, and a
//! rerun of close could not finish it. The directory is first renamed out of
//! `teams/` into `<home>/deleting/<team>.<pid>`, which is one atomic step on
//! one filesystem, and only then removed. A directory a killed close left
//! there is removed by a later close, once the pid in its name is dead.

use std::path::{Path, PathBuf};
use std::time::Duration;

use teamwire_core::{FileLock, Pid, PlatformErrorCode, TeamName};
use teamwire_store::{Ctx, restore_lock_path};

/// How long the delete waits for a restore of the same team: one copy and
/// one store write.
const RESTORE_WAIT: Duration = Duration::from_secs(5);

/// Takes the team's restore lock (`restoring/<team>.lock`, ADR 0065). A
/// `reopen --restore` holds it from its last look at the team through the
/// store write that opens it, so close's last check and its delete never run
/// across a restore that opens the state folder in place.
pub(crate) fn lock_restores(ctx: &Ctx<'_>, team: &TeamName) -> Result<FileLock, String> {
    let path = restore_lock_path(ctx.home, team);
    ctx.platform.lock_file(&path, RESTORE_WAIT).map_err(|e| {
        if e.code == PlatformErrorCode::TimedOut {
            format!(
                "a reopen --restore of team {team} held the restore lock {} for {} s; nothing \
                 was deleted. Run close again once it ends",
                path.display(),
                RESTORE_WAIT.as_secs()
            )
        } else {
            format!(
                "the restore lock {} cannot be taken: {}",
                path.display(),
                e.detail
            )
        }
    })
}

/// The directory beside `teams/` that holds team directories on their way
/// out. Nothing reads it as teams.
const DELETING: &str = "deleting";

/// Moves `team_dir` out of `teams/`, then removes it. The step fails only
/// when the move fails, because until then the team is still whole. A
/// removal that fails after the move leaves a directory the next close
/// removes, and the team itself is gone, so the step still succeeds.
pub(crate) fn delete_team_dir(
    ctx: &Ctx<'_>,
    team: &TeamName,
    team_dir: &Path,
) -> Result<String, String> {
    let doomed = stage(ctx, team.as_str(), team_dir)?;
    Ok(match std::fs::remove_dir_all(&doomed) {
        Ok(()) => format!("deleted {}", team_dir.display()),
        Err(e) => format!(
            "deleted {} from teams/; {} is left for a later close to remove: {e}",
            team_dir.display(),
            doomed.display()
        ),
    })
}

/// Moves `from` into `<home>/deleting/<name>.<pid>` and returns that path.
fn stage(ctx: &Ctx<'_>, name: &str, from: &Path) -> Result<PathBuf, String> {
    let deleting = ctx.home.join(DELETING);
    std::fs::create_dir_all(&deleting)
        .map_err(|e| format!("cannot create {}: {e}", deleting.display()))?;
    remove_left_over(ctx, &deleting);
    let doomed = deleting.join(format!("{name}.{}", std::process::id()));
    // A directory under this name was left by an earlier process with the
    // same pid, which is dead: this process now owns the pid.
    if doomed.exists() {
        std::fs::remove_dir_all(&doomed)
            .map_err(|e| format!("cannot remove {}: {e}", doomed.display()))?;
    }
    move_dir(from, &doomed)
        .map_err(|e| format!("cannot move {} to deleting/: {e}", from.display()))?;
    Ok(doomed)
}

/// The folders outside the team directory that hold one team's throwaway
/// files, as (what it is, its staging prefix, its path): the closer's clone
/// and build folder, which can hold tens of gigabytes, and the members'
/// scratch folders. The archive copies neither, and nothing else removes them.
pub(crate) fn team_caches(
    ctx: &Ctx<'_>,
    team: &TeamName,
) -> [(&'static str, &'static str, PathBuf); 2] {
    [
        (
            "closer cache",
            "closer",
            ctx.home.join("cache").join("closer").join(team.as_str()),
        ),
        (
            "scratch folders",
            "scratch",
            teamwire_core::team_scratch_dir(ctx.home, team),
        ),
    ]
}

/// Moves each of the team's cache folders that exists into `deleting/`. The
/// caller does this before it deletes the team directory, so a kill between
/// the two leaves the folders where a later close of any team removes them.
/// A failure is only a note: the team's work is already safe in the archive.
pub(crate) fn stage_caches(
    ctx: &Ctx<'_>,
    team: &TeamName,
) -> Vec<(&'static str, Result<PathBuf, String>)> {
    team_caches(ctx, team)
        .into_iter()
        .filter(|(_, _, dir)| std::fs::symlink_metadata(dir).is_ok())
        // `_` cannot occur in a team name, so this never collides with a
        // team's own staged directory.
        .map(|(what, prefix, dir)| {
            (
                what,
                stage(ctx, &format!("{prefix}_{}", team.as_str()), &dir),
            )
        })
        .collect()
}

/// Removes a folder `stage_caches` moved, and returns the note for the
/// step's detail.
pub(crate) fn remove_staged(what: &str, staged: Result<PathBuf, String>) -> String {
    match staged {
        Err(e) => format!("{what} kept: {e}"),
        Ok(doomed) => match std::fs::remove_dir_all(&doomed) {
            Ok(()) => format!("deleted the {what}"),
            Err(e) => format!(
                "{what} moved to {}, left for a later close to remove: {e}",
                doomed.display()
            ),
        },
    }
}

/// Removes every `<name>.<pid>` directory under `deleting` whose pid is
/// dead. A live pid is a close that is removing its own directory now.
fn remove_left_over(ctx: &Ctx<'_>, deleting: &Path) {
    let Ok(entries) = std::fs::read_dir(deleting) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(pid) = name
            .to_str()
            .and_then(|n| n.rsplit_once('.'))
            .and_then(|(_, pid)| pid.parse::<u32>().ok())
        else {
            continue;
        };
        if ctx.platform.pid_alive(Pid::new(pid)) {
            continue;
        }
        if let Err(e) = std::fs::remove_dir_all(entry.path()) {
            tracing::warn!(path = %entry.path().display(), error = %e, "a left-over directory in deleting/ could not be removed");
        }
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "renaming a whole directory writes no file; Platform::write_atomic is for file contents"
)]
fn move_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(from, to)
}
