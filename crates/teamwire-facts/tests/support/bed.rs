//! Shared by the fact-sheet tests: a real git repository in a temporary
//! directory, a home, a fake clock, and a `Platform` that runs real git
//! and `sh`, so the evidence checks and rechecks run as they do for a user.
#![expect(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    reason = "test support: real git repositories need real processes and file writes, and a failure here fails the test"
)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::Duration;

use teamwire_core::{
    Command, Pid, Platform, PlatformError, PlatformErrorCode, RunOutput, SleepHold, Timestamp,
};
use teamwire_facts::{Caller, FactsEnv};
use teamwire_fakes::{FakeClock, FakePlatform, TestHome};

/// Runs real processes; everything else is the in-process fake.
#[derive(Debug)]
pub struct RealRun {
    inner: FakePlatform,
    before_next: Mutex<Option<(String, BeforeRun)>>,
}

/// Work a test does while the service waits for a command, such as a
/// change to the store from another connection.
pub struct BeforeRun(Box<dyn FnOnce() + Send>);

impl std::fmt::Debug for BeforeRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BeforeRun")
    }
}

impl RealRun {
    /// Calls `work` once, when the next command of `program` starts and
    /// before it runs.
    pub fn before_next_run(&self, program: &str, work: impl FnOnce() + Send + 'static) {
        *self.before_next.lock().unwrap() = Some((program.to_owned(), BeforeRun(Box::new(work))));
    }
}

impl Platform for RealRun {
    fn pid_alive(&self, pid: Pid) -> bool {
        self.inner.pid_alive(pid)
    }

    fn env_of(&self, pid: Pid, var: &str) -> Result<Option<String>, PlatformError> {
        self.inner.env_of(pid, var)
    }

    fn run(&self, cmd: &Command, _timeout: Duration) -> Result<RunOutput, PlatformError> {
        let hook = {
            let mut slot = self.before_next.lock().unwrap();
            if slot.as_ref().is_some_and(|(p, _)| *p == cmd.program) {
                slot.take()
            } else {
                None
            }
        };
        if let Some((_, BeforeRun(work))) = hook {
            work();
        }
        let mut process = std::process::Command::new(&cmd.program);
        process
            .args(&cmd.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = &cmd.cwd {
            process.current_dir(dir);
        }
        for (key, value) in &cmd.env {
            process.env(key, value);
        }
        let out = process
            .output()
            .map_err(|e| PlatformError::new(PlatformErrorCode::Io, e.to_string()))?;
        Ok(RunOutput {
            exit_code: out.status.code().unwrap_or(-1),
            stdout: out.stdout,
            stderr: out.stderr,
            timed_out: false,
        })
    }

    fn write_atomic(&self, path: &Path, bytes: &[u8]) -> Result<(), PlatformError> {
        self.inner.write_atomic(path, bytes)
    }

    fn sleep_hold(&self) -> Option<&dyn SleepHold> {
        self.inner.sleep_hold()
    }

    fn free_bytes(&self, path: &Path) -> Result<u64, PlatformError> {
        self.inner.free_bytes(path)
    }

    fn on_network_fs(&self, path: &Path) -> Result<bool, PlatformError> {
        self.inner.on_network_fs(path)
    }
}

/// A git repository in a temporary directory.
#[derive(Debug)]
pub struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    /// `main` with one commit that holds `files`.
    pub fn init(files: &[(&str, &str)]) -> Self {
        let repo = Self {
            dir: tempfile::Builder::new()
                .prefix("teamwire-facts-repo-")
                .tempdir()
                .unwrap(),
        };
        repo.git(&["init", "--quiet", "--initial-branch=main"]);
        let config = repo.path().join(".git").join("config");
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(config)
            .unwrap();
        file.write_all(
            b"[user]\n\tname = Test\n\temail = test@example.com\n[commit]\n\tgpgsign = false\n",
        )
        .unwrap();
        repo.commit(files, "initial");
        repo
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// The real path, as git and `canonicalize` give it.
    pub fn real(&self) -> PathBuf {
        std::fs::canonicalize(self.path()).unwrap()
    }

    /// Runs git in the repository; panics unless it exits 0. Returns stdout.
    pub fn git(&self, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(self.path())
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// Writes `files` and commits them; returns the new HEAD.
    pub fn commit(&self, files: &[(&str, &str)], message: &str) -> String {
        for (path, text) in files {
            let full = self.path().join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        self.head()
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }
}

/// A home, a clock, a real-process platform and one repository.
#[derive(Debug)]
pub struct Bed {
    pub home: TestHome,
    pub platform: RealRun,
    pub clock: FakeClock,
    pub repo: Repo,
}

pub fn start() -> Timestamp {
    Timestamp::from_unix_millis(1_790_000_000_000).unwrap()
}

impl Bed {
    pub fn new(files: &[(&str, &str)]) -> Self {
        Self {
            home: TestHome::new().unwrap(),
            platform: RealRun {
                inner: FakePlatform::new(),
                before_next: Mutex::new(None),
            },
            clock: FakeClock::starting_at(start()),
            repo: Repo::init(files),
        }
    }

    pub fn env(&self) -> FactsEnv<'_> {
        FactsEnv {
            home: self.home.path(),
            platform: &self.platform,
            clock: &self.clock,
        }
    }

    /// The user, in the repository.
    pub fn shell(&self) -> Caller {
        Caller::Shell {
            team: None,
            dir: Some(self.repo.path().to_path_buf()),
        }
    }
}
