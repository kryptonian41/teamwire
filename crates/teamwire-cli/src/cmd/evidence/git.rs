//! Whether the user's evidence folder is a git repository of its own, and
//! its state. Every git call goes through `Platform::run`.
//!
//! Invariants: a folder counts as a git repository only when it is the top
//! of its own repository. A `$TEAMWIRE_HOME` inside another repository,
//! such as a dotfiles checkout, does not make its evidence folder one.

use std::path::Path;
use std::time::Duration;

use teamwire_core::{Command, Platform, Timestamp};

/// How long one git call may take.
pub(crate) const GIT_TIMEOUT: Duration = Duration::from_secs(30);

/// A folder that is the top of its own git repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GitState {
    /// When the newest commit was made; `None` before the first commit.
    pub(crate) last_commit: Option<Timestamp>,
    /// True when `git status` lists any change, tracked or not.
    pub(crate) uncommitted: bool,
}

/// `git -C <folder> <args>`.
pub(crate) fn git(folder: &Path, args: &[&str]) -> Command {
    Command::new("git")
        .arg("-C")
        .arg(folder.display().to_string())
        .args(args.iter().copied())
}

/// The git state of `folder`, or `None` when it is not the top of its own
/// repository, does not exist, or git cannot be run.
pub(crate) fn git_state(platform: &dyn Platform, folder: &Path) -> Option<GitState> {
    let top = platform
        .run(&git(folder, &["rev-parse", "--show-toplevel"]), GIT_TIMEOUT)
        .ok()
        .filter(teamwire_core::RunOutput::success)?
        .stdout_trimmed();
    // git prints the resolved path, so compare both sides resolved: on macOS
    // a temporary folder under /var is really under /private/var.
    let same = match (std::fs::canonicalize(&top), std::fs::canonicalize(folder)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        return None;
    }
    let uncommitted = platform
        .run(&git(folder, &["status", "--porcelain"]), GIT_TIMEOUT)
        .ok()
        .filter(teamwire_core::RunOutput::success)
        .is_some_and(|o| !o.stdout_trimmed().is_empty());
    let last_commit = platform
        .run(&git(folder, &["log", "-1", "--format=%ct"]), GIT_TIMEOUT)
        .ok()
        .filter(teamwire_core::RunOutput::success)
        .and_then(|o| o.stdout_trimmed().parse::<i64>().ok())
        .and_then(|secs| Timestamp::from_unix_millis(secs.saturating_mul(1000)));
    Some(GitState {
        last_commit,
        uncommitted,
    })
}

/// The identity flags a commit needs when the folder's git config names no
/// author: `-c user.name=teamwire` and `-c user.email=teamwire@localhost`
/// for each missing key. The user's own identity wins wherever it is set.
fn fallback_identity(platform: &dyn Platform, folder: &Path) -> Vec<String> {
    let mut flags = Vec::new();
    for (key, value) in [
        ("user.name", "teamwire"),
        ("user.email", "teamwire@localhost"),
    ] {
        let set = platform
            .run(&git(folder, &["config", key]), GIT_TIMEOUT)
            .ok()
            .filter(teamwire_core::RunOutput::success)
            .is_some_and(|o| !o.stdout_trimmed().is_empty());
        if !set {
            flags.push("-c".to_owned());
            flags.push(format!("{key}={value}"));
        }
    }
    flags
}

/// Commits `paths`, relative to `folder`, with `message`, leaving anything
/// else the user staged out of the commit. Paths that do not exist are
/// left out. True when a commit was made; false when nothing changed.
pub(crate) fn commit(
    platform: &dyn Platform,
    folder: &Path,
    paths: &[&str],
    message: &str,
) -> Result<bool, String> {
    let present: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|p| folder.join(p).exists())
        .collect();
    if present.is_empty() {
        return Ok(false);
    }
    let run = |cmd: Command| -> Result<teamwire_core::RunOutput, String> {
        platform
            .run(&cmd, GIT_TIMEOUT)
            .map_err(|e| format!("git did not run: {e}"))
    };
    let added = run(git(folder, &["add", "--"]).args(present.iter().copied()))?;
    if !added.success() {
        return Err(format!("git add failed: {}", added.failure_text()));
    }
    let staged =
        run(git(folder, &["diff", "--cached", "--quiet", "--"]).args(present.iter().copied()))?;
    if staged.success() {
        return Ok(false);
    }
    let mut cmd = Command::new("git")
        .arg("-C")
        .arg(folder.display().to_string())
        .args(fallback_identity(platform, folder))
        .args(["commit", "-q", "-m", message, "--"]);
    cmd = cmd.args(present.iter().copied());
    let committed = run(cmd)?;
    if committed.success() {
        Ok(true)
    } else {
        Err(format!("git commit failed: {}", committed.failure_text()))
    }
}
