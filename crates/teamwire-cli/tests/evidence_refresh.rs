//! `teamwire evidence refresh`, run as the binary in a `TestHome`
//! (ADR 0068): the specs and briefs it writes for a git folder and for a
//! folder without git, and that each spec passes launch's validation once
//! its `CHANGEME`s are filled. `git` is the real program, in temporary
//! folders. The upstream URL is a `file://` fixture, so no test reaches the
//! network.
#![expect(
    clippy::disallowed_methods,
    reason = "the test starts the teamwire binary and runs git in throwaway folders"
)]
#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;
use teamwire_core::{Config, Harness, HarnessId, HostId, Registry};
use teamwire_fakes::{FakeHarness, FakeHost, FakePlatform, TestHome};
use teamwire_launch::{ValidateEnv, parse_spec, validate};

struct Run {
    code: i32,
    out: String,
    err: String,
}

/// The binary with a clean environment and the system `PATH`, where `git`
/// lives. `stdin` is not a terminal, so no question is asked.
fn teamwire(home: &Path, env: &[(&str, &str)], args: &[&str]) -> Run {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_teamwire"));
    cmd.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("TEAMWIRE_HOME", home)
        .args(args)
        .stdin(std::process::Stdio::null());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    Run {
        code: out.status.code().unwrap(),
        out: String::from_utf8(out.stdout).unwrap(),
        err: String::from_utf8(out.stderr).unwrap(),
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("/usr/bin/git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// Three judgement entries from two sources, as of 2026-12-01.
fn evidence_text() -> String {
    let entry = |rank: u32, source: &str, published: &str| {
        serde_json::json!({
            "task_class": "judgement",
            "model": format!("model-{rank}"),
            "rank": rank,
            "claim": "A claim.",
            "source": source,
            "url": "https://example.com/b",
            "published": published,
            "kind": "benchmark",
        })
    };
    serde_json::json!({
        "as_of": "2026-12-01",
        "entries": [
            entry(1, "Old board", "2026-08-01"),
            entry(2, "Old board", "2026-08-02"),
            entry(1, "New board", "2026-11-01"),
            entry(2, "New board", "2026-11-01"),
        ],
    })
    .to_string()
}

/// A home whose evidence folder `evidence pull` made, with git or without.
fn home_with_evidence(git_folder: bool) -> TestHome {
    let home = TestHome::new().unwrap();
    let upstream = home.path().join("upstream.json");
    std::fs::write(&upstream, evidence_text()).unwrap();
    let url = format!("file://{}", upstream.display());
    let answer = if git_folder { "yes" } else { "no" };
    let run = teamwire(
        home.path(),
        &[("TEAMWIRE_EVIDENCE_URL", &url)],
        &["evidence", "pull", "--git", answer],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    home
}

fn spec(dir: &Path, wave: u8) -> Value {
    let text = std::fs::read_to_string(dir.join(format!("wave{wave}.json"))).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn a_git_folder_gets_specs_that_work_on_the_folder_itself() {
    let home = home_with_evidence(true);
    let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    let folder = home.path().join("evidence");
    let plan = home.path().join("evidence-work/evr/plan");
    for role in [
        "srcboards",
        "srcmodels",
        "srcthin",
        "evdata",
        "evrev",
        "closer",
    ] {
        let brief = std::fs::read_to_string(plan.join(format!("{role}.md"))).unwrap();
        assert!(!brief.contains("{{"), "{role}: {brief}");
    }
    let boards = std::fs::read_to_string(plan.join("srcboards.md")).unwrap();
    // Each source's newest entry, the oldest source first.
    assert!(
        boards.contains(
            "- Old board: newest entry published 2026-08-02, https://example.com/b\n\
             - New board: newest entry published 2026-11-01"
        ),
        "{boards}"
    );
    assert!(boards.contains("as of 2026-12-01, 4 entries"), "{boards}");
    let evdata = &spec(&plan, 2)["children"][0];
    assert_eq!(evdata["repo"], folder.display().to_string());
    assert_eq!(evdata["base"], "main");
    assert_eq!(evdata["branch"], "evr/evdata");
    assert_eq!(evdata["model"], "CHANGEME");
    for child in spec(&plan, 1)["children"].as_array().unwrap() {
        assert_eq!(child["cwd"], folder.display().to_string());
    }
    let wave1 = plan.join("wave1.json");
    assert!(
        run.out.contains(&format!(
            "teamwire launch --dry-run --spec {}",
            wave1.display()
        )),
        "{}",
        run.out
    );
    assert!(!run.out.contains("evidence apply"), "{}", run.out);
    assert!(!home.path().join("evidence-work/evr/repo").exists());
}

#[test]
fn a_folder_without_git_is_copied_to_a_work_repository() {
    let home = home_with_evidence(false);
    let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    let repo = home.path().join("evidence-work/evr/repo");
    assert_eq!(
        std::fs::read_to_string(repo.join("evidence.json")).unwrap(),
        evidence_text()
    );
    assert!(repo.join("AGENTS.md").is_file());
    assert!(repo.join("notes/.gitkeep").is_file());
    let ignore = std::fs::read_to_string(repo.join(".gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l == ".worktrees/"), "{ignore}");
    assert_eq!(git(&repo, &["rev-list", "--count", "HEAD"]), "1");
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");
    assert!(!home.path().join("evidence/.git").exists());
    let plan = home.path().join("evidence-work/evr/plan");
    let evdata = &spec(&plan, 2)["children"][0];
    assert_eq!(evdata["repo"], repo.display().to_string());
    assert_eq!(evdata["base"], "main");
    assert_eq!(
        spec(&plan, 1)["children"][0]["cwd"],
        repo.display().to_string()
    );
    assert!(
        run.out.contains(&format!(
            "teamwire evidence apply --from {}",
            repo.display()
        )),
        "{}",
        run.out
    );
}

#[test]
fn a_spec_already_there_is_kept_without_force() {
    let home = home_with_evidence(true);
    let args = ["evidence", "refresh", "--team", "evr"];
    assert_eq!(teamwire(home.path(), &[], &args).code, 0);
    let wave1 = home.path().join("evidence-work/evr/plan/wave1.json");
    std::fs::write(&wave1, "mine").unwrap();
    let run = teamwire(home.path(), &[], &args);
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(run.err.contains("--force"), "{}", run.err);
    assert_eq!(std::fs::read_to_string(&wave1).unwrap(), "mine");
    let forced = teamwire(home.path(), &[], &[&args[..], &["--force"]].concat());
    assert_eq!(forced.code, 0, "{}{}", forced.out, forced.err);
    assert_ne!(std::fs::read_to_string(&wave1).unwrap(), "mine");
}

#[test]
fn the_default_team_is_evref_and_the_date_and_out_takes_another_folder() {
    let home = home_with_evidence(true);
    let run = teamwire(home.path(), &[], &["evidence", "refresh"]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    let teams: Vec<String> = std::fs::read_dir(home.path().join("evidence-work"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(teams.len(), 1, "{teams:?}");
    let digits = teams[0].strip_prefix("evref").unwrap();
    assert!(
        digits.len() == 4 && digits.chars().all(|c| c.is_ascii_digit()),
        "{teams:?}"
    );
    let out = home.path().join("elsewhere");
    let run = teamwire(
        home.path(),
        &[],
        &[
            "evidence",
            "refresh",
            "--team",
            "evr",
            "--out",
            out.to_str().unwrap(),
        ],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert!(out.join("wave4.json").is_file());
    assert_eq!(
        spec(&out, 4)["children"][0]["task_file"],
        out.join("closer.md").display().to_string()
    );
}

#[test]
fn without_a_copy_or_with_a_bad_team_name_refresh_refuses() {
    let home = TestHome::new().unwrap();
    let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(run.err.contains("teamwire evidence pull"), "{}", run.err);
    assert!(!home.path().join("evidence-work").exists());
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "refresh", "--team", "ev-ref"],
    );
    assert_eq!(run.code, 3, "{}{}", run.out, run.err);
}

#[test]
fn a_git_folder_without_the_worktrees_line_gets_it_committed() {
    let home = TestHome::new().unwrap();
    let folder = home.path().join("evidence");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("evidence.json"), evidence_text()).unwrap();
    git(&folder, &["init", "-q", "-b", "trunk"]);
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "mine"]);
    let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert_eq!(
        std::fs::read_to_string(folder.join(".gitignore")).unwrap(),
        ".worktrees/\n"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "");
    assert_eq!(git(&folder, &["rev-list", "--count", "HEAD"]), "2");
    let plan = home.path().join("evidence-work/evr/plan");
    assert_eq!(spec(&plan, 2)["children"][0]["base"], "trunk");
}

/// A second refresh of a team must not copy the user's older evidence over
/// the work its team merged or committed in the work repository.
#[test]
fn a_second_refresh_of_a_team_never_copies_over_its_work() {
    let home = home_with_evidence(false);
    let args = ["evidence", "refresh", "--team", "evr"];
    assert_eq!(teamwire(home.path(), &[], &args).code, 0);
    let work = home.path().join("evidence-work/evr");
    let repo = work.join("repo");
    // The team's merged result, then a branch it has not merged.
    let merged = evidence_text().replace("2026-12-01", "2026-12-20");
    std::fs::write(repo.join("evidence.json"), &merged).unwrap();
    git(&repo, &["commit", "-q", "-am", "merge evr/evdata"]);
    let other = home.path().join("other");
    let out = other.to_str().unwrap();
    for extra in [
        &["--out", out][..],
        &["--out", out, "--force"],
        &["--force"],
    ] {
        let run = teamwire(home.path(), &[], &[&args[..], extra].concat());
        assert_eq!(run.code, 1, "{extra:?}: {}{}", run.out, run.err);
        assert!(
            run.err.contains(&format!(
                "{} holds work of an earlier refresh of team evr",
                repo.display()
            )),
            "{extra:?}: {}",
            run.err
        );
        assert!(
            run.err.contains(&format!(
                "teamwire evidence apply --from {}",
                repo.display()
            )),
            "{}",
            run.err
        );
    }
    assert_eq!(
        std::fs::read_to_string(repo.join("evidence.json")).unwrap(),
        merged
    );
    assert_eq!(git(&repo, &["rev-list", "--count", "HEAD"]), "2");
    assert!(!other.exists());
}

#[test]
fn a_commit_on_an_unmerged_branch_is_work_too() {
    let home = home_with_evidence(false);
    let args = ["evidence", "refresh", "--team", "evr"];
    assert_eq!(teamwire(home.path(), &[], &args).code, 0);
    let repo = home.path().join("evidence-work/evr/repo");
    git(&repo, &["checkout", "-q", "-b", "evr/evdata"]);
    std::fs::write(repo.join("notes/draft.md"), "draft\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "draft"]);
    git(&repo, &["checkout", "-q", "main"]);
    let run = teamwire(home.path(), &[], &[&args[..], &["--force"]].concat());
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(
        run.err.contains("holds work of an earlier refresh"),
        "{}",
        run.err
    );
}

#[test]
fn a_second_refresh_needs_another_name_or_force_to_rewrite_its_plan() {
    let home = home_with_evidence(false);
    let args = ["evidence", "refresh", "--team", "evr"];
    assert_eq!(teamwire(home.path(), &[], &args).code, 0);
    let work = home.path().join("evidence-work/evr");
    let other = home.path().join("other");
    let run = teamwire(
        home.path(),
        &[],
        &[&args[..], &["--out", other.to_str().unwrap()]].concat(),
    );
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(
        run.err.contains(&format!(
            "{} already exists from an earlier refresh of team evr; pick another --team name",
            work.display()
        )),
        "{}",
        run.err
    );
    assert!(!other.exists());
    // Only the seed commit is there, so --force writes the plan again.
    let forced = teamwire(home.path(), &[], &[&args[..], &["--force"]].concat());
    assert_eq!(forced.code, 0, "{}{}", forced.out, forced.err);
    assert_eq!(
        git(&work.join("repo"), &["rev-list", "--all", "--count"]),
        "1"
    );
}

/// A copy into the work repository that fails part way removes the work
/// folder it made, so the next refresh of the team starts clean.
#[test]
fn a_failed_copy_leaves_no_work_folder_behind() {
    let home = home_with_evidence(false);
    let link = home.path().join("evidence/notes/loop");
    std::os::unix::fs::symlink("..", &link).unwrap();
    let args = ["evidence", "refresh", "--team", "evr"];
    let run = teamwire(home.path(), &[], &args);
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    let work = home.path().join("evidence-work/evr");
    assert!(
        run.err.contains(&format!("removed {}", work.display())),
        "{}",
        run.err
    );
    assert!(!work.exists(), "the half-made copy is still there");
    std::fs::remove_file(&link).unwrap();
    let run = teamwire(home.path(), &[], &args);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert_eq!(
        git(&work.join("repo"), &["rev-list", "--all", "--count"]),
        "1"
    );
}

/// A work repository with no commit, or a folder that never became one,
/// holds no team's work: the message says what is there, and `--force`
/// starts it over.
#[test]
fn force_starts_over_a_work_repository_without_commits() {
    let home = home_with_evidence(false);
    let args = ["evidence", "refresh", "--team", "evr"];
    let repo = home.path().join("evidence-work/evr/repo");
    for (state, make) in [
        ("is not a git repository", false),
        ("is a git repository with no commit", true),
    ] {
        std::fs::create_dir_all(repo.join("notes")).unwrap();
        std::fs::write(repo.join("notes/half.md"), "half a copy\n").unwrap();
        if make {
            git(&repo, &["init", "-q"]);
        }
        let run = teamwire(home.path(), &[], &args);
        assert_eq!(run.code, 1, "{state}: {}{}", run.out, run.err);
        assert!(
            run.err.contains(&format!("{} {state}", repo.display())),
            "{state}: {}",
            run.err
        );
        assert!(!run.err.contains("holds work"), "{state}: {}", run.err);
        let run = teamwire(home.path(), &[], &[&args[..], &["--force"]].concat());
        assert_eq!(run.code, 0, "{state}: {}{}", run.out, run.err);
        assert_eq!(git(&repo, &["rev-list", "--all", "--count"]), "1");
        assert!(!repo.join("notes/half.md").exists(), "{state}");
        std::fs::remove_dir_all(home.path().join("evidence-work")).unwrap();
    }
}

// ---- the specs pass launch's validation ----

/// A platform that runs real processes (the launch check asks git about the
/// repository) and answers everything else like the in-process fake.
#[derive(Debug, Default)]
struct RealGit {
    inner: FakePlatform,
}

impl teamwire_core::Platform for RealGit {
    fn pid_alive(&self, pid: teamwire_core::Pid) -> bool {
        self.inner.pid_alive(pid)
    }
    fn env_of(
        &self,
        pid: teamwire_core::Pid,
        var: &str,
    ) -> Result<Option<String>, teamwire_core::PlatformError> {
        self.inner.env_of(pid, var)
    }
    fn run(
        &self,
        cmd: &teamwire_core::Command,
        _timeout: std::time::Duration,
    ) -> Result<teamwire_core::RunOutput, teamwire_core::PlatformError> {
        let mut c = std::process::Command::new(&cmd.program);
        c.args(&cmd.args);
        if let Some(dir) = &cmd.cwd {
            c.current_dir(dir);
        }
        c.envs(cmd.env.iter().map(|(k, v)| (k, v)));
        c.stdin(std::process::Stdio::null());
        let out = c.output().map_err(|e| {
            teamwire_core::PlatformError::new(teamwire_core::PlatformErrorCode::Io, e.to_string())
        })?;
        Ok(teamwire_core::RunOutput {
            exit_code: out.status.code().unwrap_or(-1),
            stdout: out.stdout,
            stderr: out.stderr,
            timed_out: false,
        })
    }
    fn write_atomic(&self, path: &Path, bytes: &[u8]) -> Result<(), teamwire_core::PlatformError> {
        self.inner.write_atomic(path, bytes)
    }
    fn sleep_hold(&self) -> Option<&dyn teamwire_core::SleepHold> {
        self.inner.sleep_hold()
    }
    fn free_bytes(&self, path: &Path) -> Result<u64, teamwire_core::PlatformError> {
        self.inner.free_bytes(path)
    }
    fn on_network_fs(&self, path: &Path) -> Result<bool, teamwire_core::PlatformError> {
        self.inner.on_network_fs(path)
    }
}

/// `text` with each `CHANGEME` filled as a lead would, validated as a new
/// team in a fresh `TestHome` with the fake harness and host.
fn validates(text: &str, user_home: &Path) {
    let filled = text
        .replace(
            "echo 'CHANGEME: fill in the worktree setup command' >&2; false",
            "true",
        )
        .replace("\"model\": \"CHANGEME\"", "\"model\": \"claude-opus-5-5\"")
        .replace("\"effort\": \"CHANGEME\"", "\"effort\": \"high\"");
    assert!(!filled.contains("CHANGEME"), "{filled}");
    let state = TestHome::new().unwrap();
    let harness = Arc::new(FakeHarness::new());
    harness.set_interactive_caller(teamwire_core::SessionId::parse("lead-session").unwrap());
    let mut registry = Registry::new();
    registry
        .add_harness(Arc::clone(&harness) as Arc<dyn Harness>)
        .unwrap();
    registry.add_host(Arc::new(FakeHost::new())).unwrap();
    let platform = RealGit::default();
    let config = Config::default();
    let env = ValidateEnv {
        home: state.path(),
        registry: &registry,
        platform: &platform,
        clock: &teamwire_fakes::FakeClock::new(),
        config: &config,
        lead_harness: HarnessId::from_static(FakeHarness::ID),
        lead_host: HostId::from_static(FakeHost::ID),
        user_home: Some(user_home.to_path_buf()),
        teamwire_bin: PathBuf::from("/usr/local/bin/teamwire"),
    };
    let spec = parse_spec(&filled).unwrap_or_else(|e| unreachable!("{e:?}"));
    let plan = validate(&spec, false, &env).unwrap_or_else(|e| unreachable!("{e:?}"));
    assert_eq!(plan.members.len(), spec.children.len());
}

#[test]
fn each_wave_passes_launch_validation_once_its_changemes_are_filled() {
    for git_folder in [true, false] {
        let home = home_with_evidence(git_folder);
        let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
        assert_eq!(run.code, 0, "{}{}", run.out, run.err);
        let plan = home.path().join("evidence-work/evr/plan");
        let user_home = TestHome::new().unwrap();
        for wave in 1..=4 {
            let text = std::fs::read_to_string(plan.join(format!("wave{wave}.json"))).unwrap();
            validates(&text, user_home.path());
        }
    }
}
