//! Every git call the fact sheet makes, through `Platform::run`, each bounded
//! by 10 seconds and each one only reading. A failed call is an `Err` with
//! the reason, which a status shows as `suspect` (ADR 0045's rule).

use std::path::{Path, PathBuf};
use std::time::Duration;

use teamwire_core::{Command, Platform, RunOutput};

/// One git call reads a few objects; ten seconds bounds a hung filesystem.
pub(crate) const GIT_TIMEOUT: Duration = Duration::from_secs(10);

/// The variables that tell git which repository to use whatever folder it
/// runs in. git sets them inside a hook. `Git` answers for its own folder,
/// so with one of them every folder would seem to be one repository.
const REPO_VARS: [&str; 3] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR"];

/// One repository, addressed by a directory inside it.
pub(crate) struct Git<'a> {
    platform: &'a dyn Platform,
    dir: &'a Path,
}

/// A checkout: the key every worktree of one repository shares, and the
/// top-level path of this checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoAt {
    /// The real path of `git rev-parse --git-common-dir`.
    pub key: String,
    pub root: PathBuf,
}

impl<'a> Git<'a> {
    pub(crate) fn new(platform: &'a dyn Platform, dir: &'a Path) -> Self {
        Self { platform, dir }
    }

    fn run(&self, args: &[&str]) -> Result<RunOutput, String> {
        let mut cmd = Command::new("git")
            .args(["-c", "core.quotepath=off"])
            .args(args.iter().copied())
            .cwd(self.dir)
            .env_clear();
        // A `Command` can only add a variable or clear them all, so the
        // process's own go back in, less the three.
        for (name, value) in std::env::vars_os() {
            if let (Some(name), Some(value)) = (name.to_str(), value.to_str())
                && !REPO_VARS.contains(&name)
            {
                cmd = cmd.env(name, value);
            }
        }
        let cmd = cmd
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0");
        self.platform
            .run(&cmd, GIT_TIMEOUT)
            .map_err(|e| format!("git {}: {e}", args.join(" ")))
    }

    fn stdout(&self, args: &[&str]) -> Result<String, String> {
        let out = self.run(args)?;
        if !out.success() {
            return Err(format!(
                "git {} in {} exited {}: {}",
                args.join(" "),
                self.dir.display(),
                out.exit_code,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// The checkout `dir` is in, or `None` when it is in no repository.
    pub(crate) fn repo(&self) -> Option<RepoAt> {
        let out = self
            .stdout(&["rev-parse", "--git-common-dir", "--show-toplevel"])
            .ok()?;
        let mut lines = out.lines();
        let common = lines.next()?.trim();
        let root = lines.next()?.trim();
        let common = self.dir.join(common);
        let key = std::fs::canonicalize(&common).unwrap_or(common);
        let root = PathBuf::from(root);
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        Some(RepoAt {
            key: key.display().to_string(),
            root,
        })
    }

    /// The key of the repository `dir` is in, from `--git-common-dir`
    /// alone, so a bare repository or a `.git` folder has one too.
    fn key(&self) -> Option<String> {
        let common = self.stdout(&["rev-parse", "--git-common-dir"]).ok()?;
        let common = self.dir.join(common.trim());
        let key = std::fs::canonicalize(&common).unwrap_or(common);
        Some(key.display().to_string())
    }

    /// The key of the repository this checkout's `origin` remote names, when
    /// that is a local path, as `git clone <path>` records it. A network URL
    /// (`https://`, `ssh://`, `git@host:path`) gives `None`: a clone of a
    /// server is not shown to hold this machine's repository.
    pub(crate) fn origin_key(&self) -> Option<String> {
        let url = self
            .stdout(&["config", "--get", "remote.origin.url"])
            .ok()?;
        let path = self.dir.join(local_path(url.trim())?);
        if !path.is_dir() {
            return None;
        }
        Git::new(self.platform, &path).key()
    }

    /// The full sha `rev` names, when it names a commit.
    pub(crate) fn commit(&self, rev: &str) -> Result<String, String> {
        let spec = format!("{rev}^{{commit}}");
        Ok(self
            .stdout(&[
                "rev-parse",
                "--verify",
                "--quiet",
                "--end-of-options",
                &spec,
            ])
            .map_err(|_| format!("{rev} names no commit in {}", self.dir.display()))?
            .trim()
            .to_owned())
    }

    pub(crate) fn head(&self) -> Result<String, String> {
        self.commit("HEAD")
    }

    /// Whether HEAD is detached.
    pub(crate) fn detached(&self) -> Result<bool, String> {
        Ok(!self.run(&["symbolic-ref", "--quiet", "HEAD"])?.success())
    }

    /// The blob id of `path` at `commit`: `Ok(None)` when no file has that
    /// path there (or it is a folder), `Err` when git fails.
    pub(crate) fn blob(&self, commit: &str, path: &str) -> Result<Option<String>, String> {
        let out = self.stdout(&["ls-tree", "-z", "--full-tree", commit, "--", path])?;
        // `<mode> <type> <id>\t<path>\0`, one entry for one path.
        Ok(out
            .split('\0')
            .find(|e| !e.is_empty())
            .and_then(|e| e.split('\t').next())
            .and_then(|meta| {
                let mut parts = meta.split(' ');
                let _mode = parts.next();
                let kind = parts.next();
                let id = parts.next();
                (kind == Some("blob")).then_some(id).flatten()
            })
            .map(str::to_owned))
    }

    /// How many lines the blob holds: a last line with no newline counts.
    pub(crate) fn line_count(&self, blob: &str) -> Result<usize, String> {
        let text = self.stdout(&["cat-file", "blob", blob])?;
        let newlines = text.bytes().filter(|b| *b == b'\n').count();
        Ok(newlines + usize::from(!text.is_empty() && !text.ends_with('\n')))
    }
}

/// The path a remote URL names on this machine: a plain path, or a
/// `file:///` URL. Anything with another scheme, or git's `host:path`
/// form (a colon before the first slash), is a network URL.
fn local_path(url: &str) -> Option<PathBuf> {
    if let Some(rest) = url.strip_prefix("file://") {
        return rest.starts_with('/').then(|| PathBuf::from(rest));
    }
    let before_slash = url.split('/').next().unwrap_or_default();
    if url.is_empty() || url.contains("://") || before_slash.contains(':') {
        return None;
    }
    Some(PathBuf::from(url))
}
