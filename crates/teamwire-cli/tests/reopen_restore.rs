//! `teamwire reopen <team> --restore` through the real binary: a team that
//! `teamwire close` closed in full comes back from its archive. The teams are
//! launched by the real `teamwire launch` against `fake-herdr` and
//! `fake-claude`, in a temporary home and a throwaway repository.
#![expect(
    clippy::disallowed_methods,
    reason = "these tests run the real teamwire binary and git in a throwaway repository"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::{Value, json};
use teamwire_core::{Role, TeamName, TeamState};
use teamwire_fakes::{FakeHerdrEnv, TestHome};
use teamwire_store::Store;

/// A pid no process has, so a session file naming it is a session that ended.
const GONE: u32 = 2_000_000_000;
/// The lead that launched and closed the team.
const OLD_LEAD: &str = "lead-sess";
/// The session that restores the team.
const NEW_LEAD: &str = "new-lead-sess";

struct Rig {
    herdr: FakeHerdrEnv,
    home: TestHome,
    work: tempfile::TempDir,
}

struct Run {
    code: i32,
    out: String,
    err: String,
}

impl Run {
    fn both(&self) -> String {
        format!("{}{}", self.out, self.err)
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

impl Rig {
    fn new() -> Self {
        Self {
            herdr: FakeHerdrEnv::new().unwrap(),
            home: TestHome::new().unwrap(),
            work: tempfile::tempdir().unwrap(),
        }
    }

    /// Runs `teamwire <args>` as the session `caller`, in a cleared
    /// environment: the fakes' `PATH`, a temporary home, and `HERDR_ENV=1`.
    fn teamwire(&self, args: &[&str], caller: &str, stdin: Option<&str>) -> Run {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_teamwire"));
        cmd.args(args)
            .env_clear()
            .envs(self.herdr.env())
            .env("TEAMWIRE_HOME", self.home.path())
            .env("HERDR_ENV", "1")
            .env("CLAUDE_CODE_SESSION_ID", caller)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        input.write_all(stdin.unwrap_or_default().as_bytes()).ok();
        drop(input);
        let Output {
            status,
            stdout,
            stderr,
        } = child.wait_with_output().unwrap();
        Run {
            code: status.code().unwrap(),
            out: String::from_utf8_lossy(&stdout).into_owned(),
            err: String::from_utf8_lossy(&stderr).into_owned(),
        }
    }

    fn repo(&self) -> PathBuf {
        let repo = self.work.path().join("proj");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        std::fs::write(repo.join(".gitignore"), ".worktrees/\n").unwrap();
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "first"]);
        repo
    }

    fn store(&self) -> Store {
        Store::open_read_only(self.home.path(), &TeamName::parse("alpha").unwrap()).unwrap()
    }

    /// The file through which `fake-herdr` reads a pane's agent status.
    fn status_file(&self, place_id: &str) -> PathBuf {
        self.herdr
            .root()
            .join("fake-herdr-panes")
            .join(place_id.replace(':', "_"))
            .join("status.json")
    }

    /// Waits until every member has ended the turn its launch task started,
    /// so its transcript exists and `close` finds it idle. `fake-claude`
    /// writes `done` only after its Stop hooks return.
    fn wait_for_first_turns(&self) {
        let members = self.store().read(|tx| tx.members()).unwrap().items;
        for member in members {
            let Some(place) = member.place else { continue };
            let file = self.status_file(&place.id);
            let done = || {
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                serde_json::from_str::<Value>(&text)
                    .is_ok_and(|s| s.get("status").is_some_and(|v| v == "done"))
            };
            // 30 seconds, counted in polls so the test needs no clock.
            let ended = (0..1500).any(|_| {
                let ended = done();
                if !ended {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                ended
            });
            assert!(ended, "{}'s first turn did not end", member.role.as_str());
        }
    }

    /// The lead's session as Claude Code leaves it once it has ended.
    fn lead_session_file(&self) {
        let doc = json!({ "pid": GONE, "sessionId": OLD_LEAD, "cwd": self.work.path(),
                          "kind": "interactive" });
        self.herdr.add_session_file(GONE, &doc).unwrap();
    }

    /// Launches team `alpha` with the worktree member `api`, which commits
    /// once on its branch, and returns the repository and the member's
    /// session id.
    fn launch(&self) -> (PathBuf, String) {
        self.launch_with_setup(None)
    }

    /// [`Rig::launch`], with the spec's `setup` command when given.
    fn launch_with_setup(&self, setup: Option<&str>) -> (PathBuf, String) {
        let repo = self.repo();
        self.lead_session_file();
        let mut spec = json!({"team": "alpha", "title": "Alpha", "children": [
            {"role": "api", "title": "API work", "mode": "worktree", "repo": repo,
             "task": "build", "check": "true", "owns": ["src/"]}]});
        if let Some(cmd) = setup {
            spec.as_object_mut()
                .unwrap()
                .insert("setup".to_owned(), json!(cmd));
        }
        let run = self.teamwire(&["launch"], OLD_LEAD, Some(&spec.to_string()));
        assert_eq!(run.code, 0, "launch: {}", run.both());
        self.wait_for_first_turns();
        let worktree = repo.join(".worktrees/api");
        std::fs::create_dir_all(worktree.join("src")).unwrap();
        std::fs::write(worktree.join("src/lib.rs"), "fn a() {}\n").unwrap();
        git(&worktree, &["add", "-A"]);
        git(&worktree, &["commit", "-q", "-m", "work"]);
        let session = self
            .store()
            .read(|tx| tx.member(&Role::parse("api").unwrap()))
            .unwrap()
            .unwrap()
            .session_id
            .unwrap();
        (repo, session.as_str().to_owned())
    }
}

/// The reported bug: a team closed with `teamwire close` comes back with
/// `teamwire reopen <team> --restore`. The worktree is back on its branch,
/// the member resumes its old session, the team is open, and the caller
/// leads it.
#[test]
fn a_fully_closed_team_comes_back_with_restore() {
    let rig = Rig::new();
    let (repo, session) = rig.launch();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let worktree = repo.join(".worktrees/api");
    assert!(!worktree.exists(), "close removed the worktree");
    assert!(!rig.home.path().join("teams/alpha").exists());

    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "api"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 0, "restore: {}", run.both());
    assert!(
        run.out.lines().any(|l| l == "api reopened"),
        "{}",
        run.both()
    );
    assert!(worktree.is_dir(), "the worktree is back");
    assert_eq!(
        git(&worktree, &["symbolic-ref", "--short", "HEAD"]),
        "api",
        "on its own branch"
    );
    let resumed = rig
        .herdr
        .calls()
        .into_iter()
        .filter(|c| c.command() == "agent start")
        .map(|c| c.argv.join(" "))
        .rfind(|a| a.contains("tw_alpha_api"))
        .unwrap();
    assert!(
        resumed.contains(&format!("--resume {session}")),
        "{resumed}"
    );
    let team = rig.store().read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.state, TeamState::Open);
    assert_eq!(
        team.lead_session.map(|s| s.as_str().to_owned()).as_deref(),
        Some(NEW_LEAD)
    );
}

impl Rig {
    /// Launches team `alpha` with the pane member `scout` and waits out its
    /// first turn.
    fn launch_pane(&self) {
        self.lead_session_file();
        let spec = json!({"team": "alpha", "title": "Alpha", "children": [
            {"role": "scout", "title": "Scout", "mode": "pane", "cwd": self.work.path(),
             "task": "look around"}]});
        let run = self.teamwire(&["launch"], OLD_LEAD, Some(&spec.to_string()));
        assert_eq!(run.code, 0, "launch: {}", run.both());
        self.wait_for_first_turns();
    }

    /// The staging copies under `restoring/`: every name there but the
    /// team's restore lock, which close takes too.
    fn staging_copies(&self) -> Vec<String> {
        std::fs::read_dir(self.home.path().join("restoring"))
            .map(|entries| {
                entries
                    .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                    .filter(|name| name != "alpha.lock")
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The one archive under the home.
    fn archive(&self) -> PathBuf {
        let mut all: Vec<PathBuf> = std::fs::read_dir(self.home.path().join("archive"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(all.len(), 1, "{all:?}");
        all.pop().unwrap()
    }
}

/// Plain reopen of a closed team refuses with exit 1, and says the team was
/// closed, where its newest archive is, and the command that brings it back.
fn assert_names_the_way_back(run: &Run, archive: &Path, command: &str) {
    assert_eq!(run.code, 1, "{}", run.both());
    let err = &run.err;
    assert!(err.starts_with("teamwire reopen: "), "{err}");
    assert!(err.contains("team alpha was closed"), "{err}");
    assert!(
        err.contains(&format!("its newest archive is {}", archive.display())),
        "{err}"
    );
    assert!(err.contains(&format!("run: {command}\n")), "{err}");
    assert!(!err.contains("$TEAMWIRE_HOME"), "{err}");
}

#[test]
fn reopen_of_a_fully_closed_team_names_its_archive_and_restore() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    for (args, command) in [
        (&["reopen", "alpha"][..], "teamwire reopen alpha --restore"),
        (
            &["reopen", "alpha", "--dry-run"],
            "teamwire reopen alpha --restore",
        ),
        (
            &["reopen", "alpha", "--role", "scout"],
            "teamwire reopen alpha --restore --role scout",
        ),
    ] {
        let run = rig.teamwire(args, NEW_LEAD, None);
        assert_names_the_way_back(&run, &archive, command);
        assert!(!run.err.contains("no database"), "{}", run.err);
    }
    assert!(!rig.home.path().join("teams/alpha").exists());
}

#[test]
fn reopen_of_a_team_closed_with_keep_state_names_the_kept_folder_and_restore() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha", "--keep-state"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    let db = rig.home.path().join("teams/alpha/team.db");
    let before = std::fs::read(&db).unwrap();
    for args in [&["reopen", "alpha"][..], &["reopen", "alpha", "--dry-run"]] {
        let run = rig.teamwire(args, NEW_LEAD, None);
        assert_names_the_way_back(&run, &archive, "teamwire reopen alpha --restore");
        assert!(
            run.err.contains(&format!(
                "with --keep-state; its state is kept in {}",
                rig.home.path().join("teams/alpha").display()
            )),
            "{}",
            run.err
        );
    }
    assert_eq!(std::fs::read(&db).unwrap(), before, "the refusal wrote");
}

/// Each file of the archive, relative to it, that close copied from the
/// team folder (not `team.db` or `SHA256SUMS`).
fn archived_file(archive: &Path) -> PathBuf {
    let sums = std::fs::read_to_string(archive.join("SHA256SUMS")).unwrap();
    let rel = sums
        .lines()
        .filter_map(|l| l.split_once("  ").map(|(_, p)| p.to_owned()))
        .find(|p| p != "team.db")
        .unwrap();
    archive.join(rel)
}

#[test]
fn a_changed_archive_is_refused_and_names_the_file() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    let file = archived_file(&archive);
    let mut text = std::fs::read(&file).unwrap();
    text.extend_from_slice(b"changed\n");
    std::fs::write(&file, text).unwrap();
    let run = rig.teamwire(&["reopen", "alpha", "--restore"], NEW_LEAD, None);
    assert_eq!(run.code, 1, "{}", run.both());
    let rel = file.strip_prefix(&archive).unwrap().display().to_string();
    assert!(
        run.err
            .contains(&format!("archived file {rel} does not match SHA256SUMS")),
        "{}",
        run.err
    );
    assert!(!rig.home.path().join("teams/alpha").exists());
    assert_eq!(rig.staging_copies(), Vec::<String>::new());
}

#[test]
fn a_leftover_staging_copy_is_never_listed_and_the_next_restore_removes_it() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    let listings = |rig: &Rig| {
        [
            rig.teamwire(&["metrics", "--json"], NEW_LEAD, None).out,
            rig.teamwire(&["decisions", "--grep", "a", "--json"], NEW_LEAD, None)
                .out,
            rig.teamwire(&["status"], NEW_LEAD, None).out,
        ]
    };
    let before = listings(&rig);
    // A restore killed after it began its copy leaves this behind.
    let leftover = rig.home.path().join("restoring/alpha-99");
    std::fs::create_dir_all(&leftover).unwrap();
    std::fs::copy(archive.join("team.db"), leftover.join("team.db")).unwrap();
    assert_eq!(listings(&rig), before, "a staging copy was listed");

    let run = rig.teamwire(&["reopen", "alpha", "--restore"], NEW_LEAD, None);
    assert_eq!(run.code, 0, "restore: {}", run.both());
    assert!(
        run.err.contains(&format!(
            "warning: removed {}, a copy an earlier restore left",
            leftover.display()
        )),
        "{}",
        run.err
    );
    assert!(!leftover.exists());
    assert!(
        run.out.lines().any(|l| l == "scout reopened"),
        "{}",
        run.both()
    );
    let team = rig.store().read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.state, TeamState::Open);
    // The archive was only read.
    let sums = std::process::Command::new("shasum")
        .args(["-a", "256", "-c", "SHA256SUMS"])
        .current_dir(&archive)
        .output()
        .unwrap();
    assert!(sums.status.success());
}

/// The lines of the repository's `.git/info/exclude`.
fn exclude_lines(repo: &Path) -> Vec<String> {
    std::fs::read_to_string(repo.join(".git/info/exclude"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// A restored team closes again in full. The second close takes a second
/// archive whose `SHA256SUMS` check passes, deletes the state folder again,
/// and takes back the `info/exclude` lines that the re-added worktree's
/// setup added, including a line only the second setup run made.
#[test]
fn a_restored_team_closes_again_in_full() {
    let rig = Rig::new();
    let marker = rig.work.path().join("restored");
    // The setup run on the re-add makes a file the launch's run did not, so
    // only reopen's own record names its exclude line.
    let setup = format!(
        "touch made.txt; if test -e {}; then touch again.txt; fi",
        marker.display()
    );
    let (repo, _) = rig.launch_with_setup(Some(&setup));
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let first = rig.archive();
    let ours = ["/TASK.md", "/made.txt", "/again.txt"];
    assert!(
        exclude_lines(&repo)
            .iter()
            .all(|l| !ours.contains(&l.as_str())),
        "{:?}",
        exclude_lines(&repo)
    );

    std::fs::write(&marker, "").unwrap();
    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "api"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 0, "restore: {}", run.both());
    let worktree = repo.join(".worktrees/api");
    assert!(worktree.join("again.txt").is_file(), "{}", run.both());
    for line in ours {
        assert!(
            exclude_lines(&repo).iter().any(|l| l == line),
            "{line} missing: {:?}",
            exclude_lines(&repo)
        );
    }

    let again = rig.teamwire(&["close", "alpha"], NEW_LEAD, None);
    assert_eq!(again.code, 0, "second close: {}", again.both());
    assert!(!rig.home.path().join("teams/alpha").exists());
    assert!(!worktree.exists());
    let archives: Vec<PathBuf> = std::fs::read_dir(rig.home.path().join("archive"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(archives.len(), 2, "{archives:?}");
    let second = archives.iter().find(|a| **a != first).unwrap();
    let sums = std::process::Command::new("shasum")
        .args(["-a", "256", "-c", "SHA256SUMS"])
        .current_dir(second)
        .output()
        .unwrap();
    assert!(
        sums.status.success(),
        "{}",
        String::from_utf8_lossy(&sums.stdout)
    );
    let left = exclude_lines(&repo);
    assert!(
        left.iter().all(|l| !ours.contains(&l.as_str())),
        "the second close left {left:?}"
    );
}

/// Every path under `root` with its size and the hash of its bytes, so a
/// test can tell whether anything under it was written.
fn tree(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap().display().to_string();
            if path.is_dir() {
                out.push(format!("{rel}/"));
                todo.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                let sum: u64 = bytes.iter().map(|b| u64::from(*b)).sum();
                out.push(format!("{rel} {} {sum}", bytes.len()));
            }
        }
    }
    out.sort();
    out
}

/// `--restore --dry-run` from an archive prints the whole plan: the caller,
/// the source and its check, the new lead, and per member its session, its
/// branch and what restore would do. It writes nothing anywhere.
#[test]
fn a_restore_dry_run_prints_each_members_plan_and_writes_nothing() {
    let rig = Rig::new();
    let (repo, session) = rig.launch();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    let home_before = tree(rig.home.path());
    let repo_before = tree(&repo);

    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--dry-run"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 0, "dry run: {}", run.both());
    let worktree = repo.join(".worktrees/api");
    for line in [
        format!("restore: caller: session {NEW_LEAD} of claude-code, interactive"),
        format!("restore: source: the archive {} (team ", archive.display()),
        "restore: archive check: every file matches SHA256SUMS".to_owned(),
        format!("restore: new lead: session {NEW_LEAD} (this session)"),
        format!("api: session {session} is saved"),
        "api: branch api is at its recorded tip ".to_owned(),
        format!(
            "api: would add the worktree back at {} on branch api",
            worktree.display()
        ),
        "api would reopen".to_owned(),
        "dry run: nothing was copied, opened or written".to_owned(),
    ] {
        assert!(
            run.out.lines().any(|l| l.starts_with(&line)),
            "{line} missing:\n{}",
            run.both()
        );
    }
    assert!(!run.out.contains("lead --adopt"), "{}", run.out);
    assert_eq!(tree(rig.home.path()), home_before, "the dry run wrote");
    assert_eq!(tree(&repo), repo_before, "the dry run wrote");
    assert_eq!(rig.staging_copies(), Vec::<String>::new());
    assert!(!rig.home.path().join("teams/alpha").exists());
    assert!(!worktree.exists());
}

/// The dry run of a `--keep-state` close plans the members from the kept
/// folder, and writes nothing there either.
#[test]
fn a_restore_dry_run_of_a_kept_folder_plans_the_members_and_writes_nothing() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha", "--keep-state"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let before = tree(rig.home.path());
    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--dry-run"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 0, "dry run: {}", run.both());
    let kept = rig.home.path().join("teams/alpha");
    for line in [
        format!(
            "restore: source: the kept state folder {} (team ",
            kept.display()
        ),
        "scout would reopen".to_owned(),
        "dry run: nothing was copied, opened or written".to_owned(),
    ] {
        assert!(
            run.out.lines().any(|l| l.starts_with(&line)),
            "{line} missing:\n{}",
            run.both()
        );
    }
    // A pane member has no worktree to add back, and the plan still names
    // its session's state.
    assert!(
        run.out
            .lines()
            .any(|l| l.starts_with("scout: session ") && l.ends_with(" is saved")),
        "{}",
        run.both()
    );
    assert_eq!(tree(rig.home.path()), before, "the dry run wrote");
    let team = rig.store().read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.state, TeamState::Closed);
}

/// A restore that stopped after its store write left the team open. Running
/// `--restore` again refuses and names plain reopen, which brings back the
/// members the first run did not.
#[test]
fn restore_again_on_the_open_team_names_plain_reopen_which_brings_back_the_rest() {
    let rig = Rig::new();
    rig.lead_session_file();
    let spec = json!({"team": "alpha", "title": "Alpha", "children": [
        {"role": "scout", "title": "Scout", "mode": "pane", "cwd": rig.work.path(),
         "task": "look around"},
        {"role": "helper", "title": "Helper", "mode": "pane", "cwd": rig.work.path(),
         "task": "help"}]});
    let run = rig.teamwire(&["launch"], OLD_LEAD, Some(&spec.to_string()));
    assert_eq!(run.code, 0, "launch: {}", run.both());
    rig.wait_for_first_turns();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());

    let first = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "scout"],
        NEW_LEAD,
        None,
    );
    assert_eq!(first.code, 0, "restore: {}", first.both());
    assert!(!first.out.contains("helper"), "{}", first.both());

    let again = rig.teamwire(&["reopen", "alpha", "--restore"], NEW_LEAD, None);
    assert_eq!(again.code, 1, "{}", again.both());
    assert!(
        again.err.contains(
            "--restore brings back only a closed team. To bring back its members, run: \
             teamwire reopen alpha --role R"
        ),
        "{}",
        again.err
    );
    let rest = rig.teamwire(&["reopen", "alpha", "--role", "helper"], NEW_LEAD, None);
    assert_eq!(rest.code, 0, "reopen: {}", rest.both());
    assert!(
        rest.out.lines().any(|l| l == "helper reopened"),
        "{}",
        rest.both()
    );
}

/// `--restore --role` with a role the team never had refuses with exit 1
/// before anything is copied or opened, so the same restore can run again
/// with the right role.
#[test]
fn a_restore_of_a_role_the_team_never_had_changes_nothing() {
    let rig = Rig::new();
    rig.launch();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());

    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "nosuch"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 1, "{}", run.both());
    assert!(run.err.contains("no member nosuch"), "{}", run.both());
    assert!(
        !rig.home.path().join("teams/alpha").exists(),
        "nothing was copied back"
    );
    let again = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "api"],
        NEW_LEAD,
        None,
    );
    assert_eq!(again.code, 0, "restore: {}", again.both());
}

impl Rig {
    /// Adds the active `team` entry f001 of team alpha as its lead.
    fn add_team_fact(&self) {
        let add = self.teamwire(
            &[
                "facts",
                "add",
                "--kind",
                "fact",
                "--scope",
                "team",
                "--team",
                "alpha",
                "--text",
                "the cache is shared",
                "--grade",
                "reported",
                "--source",
                "the user",
            ],
            OLD_LEAD,
            None,
        );
        assert_eq!(add.code, 0, "facts add: {}", add.both());
        assert_eq!(self.fact_state("f001"), "active");
    }

    /// The state of fact `id`, as `teamwire facts show --json` prints it.
    fn fact_state(&self, id: &str) -> String {
        let run = self.teamwire(&["facts", "show", id, "--json"], NEW_LEAD, None);
        assert_eq!(run.code, 0, "facts show: {}", run.both());
        let doc: Value = serde_json::from_str(&run.out).unwrap();
        let state = doc
            .pointer("/entries/0/entry/state")
            .and_then(Value::as_str);
        assert!(state.is_some(), "no state: {doc}");
        state.unwrap().to_owned()
    }

    /// Sets the mode of `facts.db` and of the `-wal` and `-shm` files that
    /// `SQLite` makes beside it with the database's own mode.
    fn set_facts_mode(&self, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        for entry in std::fs::read_dir(self.home.path().join("facts")).unwrap() {
            let path = entry.unwrap().path();
            if path.to_string_lossy().contains("facts.db") {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
            }
        }
    }
}

/// A facts step that fails during `--restore` is a warning, and the next
/// plain reopen of the restored team runs it again: the fact close retired
/// is active again.
#[test]
fn a_facts_step_that_failed_during_restore_runs_again_on_the_next_reopen() {
    let rig = Rig::new();
    rig.launch();
    rig.add_team_fact();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    assert_eq!(rig.fact_state("f001"), "retired");

    rig.set_facts_mode(0o444);
    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "api"],
        NEW_LEAD,
        None,
    );
    rig.set_facts_mode(0o644);
    assert_eq!(run.code, 0, "restore: {}", run.both());
    assert!(
        run.err.contains("the fact store could not be written"),
        "{}",
        run.both()
    );
    assert_eq!(rig.fact_state("f001"), "retired");

    let again = rig.teamwire(&["reopen", "alpha", "--role", "api"], NEW_LEAD, None);
    assert_eq!(again.code, 0, "reopen: {}", again.both());
    assert!(
        again
            .out
            .contains("facts: 1 team entries that close retired are active again"),
        "{}",
        again.both()
    );
    assert_eq!(rig.fact_state("f001"), "active");
}

/// A `team.db-wal` beside the archived `team.db` is refused before restore
/// opens the database to copy it: close's backup never writes one, and
/// `SQLite` would read it into the copy.
#[test]
fn an_archive_with_a_database_side_file_is_refused() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    std::fs::write(archive.join("team.db-wal"), b"").unwrap();
    let run = rig.teamwire(&["reopen", "alpha", "--restore"], NEW_LEAD, None);
    assert_eq!(run.code, 1, "{}", run.both());
    assert!(run.err.contains("holds team.db-wal"), "{}", run.err);
    assert!(!rig.home.path().join("teams/alpha").exists());
}

/// An archived file replaced by a symbolic link is refused, even when the
/// link's target has the same bytes, so its hash still matches.
#[test]
fn an_archive_with_a_symbolic_link_is_refused() {
    let rig = Rig::new();
    rig.launch_pane();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    let archive = rig.archive();
    let file = archived_file(&archive);
    let outside = rig.work.path().join("same-bytes");
    std::fs::copy(&file, &outside).unwrap();
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&outside, &file).unwrap();
    let run = rig.teamwire(&["reopen", "alpha", "--restore"], NEW_LEAD, None);
    assert_eq!(run.code, 1, "{}", run.both());
    let rel = file.strip_prefix(&archive).unwrap().display().to_string();
    assert!(
        run.err.contains("symbolic link") && run.err.contains(&rel),
        "{}",
        run.err
    );
    assert!(!rig.home.path().join("teams/alpha").exists());
}

/// The team's facts that close retired are active again after `--restore`.
#[test]
fn a_fact_that_close_retired_is_active_after_restore() {
    let rig = Rig::new();
    rig.launch();
    rig.add_team_fact();
    let close = rig.teamwire(&["close", "alpha"], OLD_LEAD, None);
    assert_eq!(close.code, 0, "close: {}", close.both());
    assert_eq!(rig.fact_state("f001"), "retired");

    let run = rig.teamwire(
        &["reopen", "alpha", "--restore", "--role", "api"],
        NEW_LEAD,
        None,
    );
    assert_eq!(run.code, 0, "restore: {}", run.both());
    assert!(
        run.out
            .contains("restore: facts: 1 team entries that close retired are active again"),
        "{}",
        run.both()
    );
    assert_eq!(rig.fact_state("f001"), "active");
}
