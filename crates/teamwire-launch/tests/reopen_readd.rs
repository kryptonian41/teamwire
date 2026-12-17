//! Reopen adds back the worktree of a member whose folder a close removed
//! (ADR 0065): the branch rules, `TASK.md` and its exclude line, the setup
//! command, and `member.worktree_readded`. The repository is real git; the
//! close is played by removing the worktree and recording the step close
//! records.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "helper functions in an integration-test file unwrap and index; a failure there fails the test"
)]

#[cfg(test)]
#[path = "support/common.rs"]
#[expect(
    dead_code,
    reason = "each test binary uses a different part of the shared helpers"
)]
mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{Rig, git, member_row, one_worktree_team, role_events, with, write};
use serde_json::{Value, json};
use teamwire_core::{Address, Clock, EventType, Host, Role, SessionId};
use teamwire_launch::{ReopenOpts, ReopenOutcome, ReopenReport, reopen};
use teamwire_store::{Ctx, Store};

const SLOW: Duration = Duration::from_secs(5);

struct Closed {
    store: Store,
    repo: PathBuf,
    worktree: PathBuf,
}

/// Launches team `demo` with the worktree member `api` (with `setup`, when
/// given), commits once on its branch, then does what close does to it:
/// closes its tab, removes its worktree and the `/TASK.md` line, and records
/// the `remove_worktrees` step with the branch's tip, or with `step` as the
/// step's extra data when given.
fn closed(rig: &Rig, setup: Option<&str>, step: Option<Value>) -> Closed {
    let (spec, repo) = one_worktree_team(rig, "demo");
    let spec = match setup {
        Some(cmd) => with(spec, "setup", json!(cmd)),
        None => spec,
    };
    let (report, mut store) = rig.launch("demo", rig.validate(&spec, false).unwrap());
    assert!(
        report
            .members
            .iter()
            .all(|m| m.outcome == teamwire_launch::LaunchOutcome::Started),
        "{report:?}"
    );
    let worktree = repo.join(".worktrees/api");
    write(&worktree.join("api.txt"), "work\n");
    git(&worktree, &["add", "api.txt"]);
    git(&worktree, &["commit", "-q", "-m", "api work"]);
    let place = member_row(&store, "api").unwrap().place.unwrap();
    rig.host
        .close(&place, &Address::parse("tw_demo_api").unwrap(), SLOW)
        .unwrap();
    let tip = git(&repo, &["rev-parse", "refs/heads/api"]);
    git(
        &repo,
        &["worktree", "remove", "--force", &worktree.to_string_lossy()],
    );
    std::fs::remove_dir_all(rig.home.path().join("scratch/demo")).unwrap();
    let exclude = repo.join(".git/info/exclude");
    let kept: Vec<String> = std::fs::read_to_string(&exclude)
        .unwrap()
        .lines()
        .filter(|l| *l != "/TASK.md" && *l != "/made.txt")
        .map(|l| format!("{l}\n"))
        .collect();
    let kept = kept.concat();
    write(&exclude, &kept);
    let data = step.unwrap_or_else(|| json!({ "tips": { "api": tip } }));
    let mut data = data.as_object().unwrap().clone();
    data.insert("step".to_owned(), json!("remove_worktrees"));
    data.insert("outcome".to_owned(), json!("ok"));
    let at = rig.clock.now();
    store
        .write(|tx| {
            tx.record_event(at, EventType::CloseStep, None, None, &Value::Object(data))
                .map(|_| ())
        })
        .unwrap();
    rig.host.log().clear();
    Closed {
        store,
        repo,
        worktree,
    }
}

fn opts(accept_moved: bool) -> ReopenOpts {
    ReopenOpts {
        role: Some(Role::parse("api").unwrap()),
        accept_moved,
        ..ReopenOpts::default()
    }
}

fn run(rig: &Rig, store: &mut Store, opts: &ReopenOpts) -> ReopenReport {
    let mut ctx = Ctx {
        home: rig.home.path(),
        store,
        registry: &rig.registry,
        platform: &*rig.platform,
        clock: &rig.clock as &dyn Clock,
        config: &rig.config,
    };
    reopen(&mut ctx, opts).unwrap()
}

fn api(report: &ReopenReport) -> &ReopenOutcome {
    &report
        .members
        .iter()
        .find(|(r, _)| r.as_str() == "api")
        .unwrap()
        .1
}

fn refused(report: &ReopenReport) -> String {
    let ReopenOutcome::Refused(why) = api(report) else {
        unreachable!("api: {:?}", api(report));
    };
    why.clone()
}

fn readded(store: &Store) -> Vec<Value> {
    role_events(store, "api")
        .into_iter()
        .filter(|(kind, _)| kind == "member.worktree_readded")
        .map(|(_, data)| data)
        .collect()
}

/// Commits `n` times on `branch` outside any member's worktree.
fn commit_on(rig: &Rig, repo: &Path, branch: &str, n: usize) {
    let side = rig.work.path().join("side");
    git(
        repo,
        &["worktree", "add", "-q", &side.to_string_lossy(), branch],
    );
    for i in 0..n {
        write(&side.join(format!("later{i}.txt")), "later\n");
        git(&side, &["add", "-A"]);
        git(&side, &["commit", "-q", "-m", &format!("later {i}")]);
    }
    git(repo, &["worktree", "remove", &side.to_string_lossy()]);
}

#[test]
fn an_unchanged_branch_comes_back_with_task_md_and_its_exclude_line() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    let tip = git(&repo, &["rev-parse", "refs/heads/api"]);
    let report = run(&rig, &mut store, &opts(false));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert_eq!(git(&worktree, &["symbolic-ref", "--short", "HEAD"]), "api");
    assert_eq!(git(&worktree, &["rev-parse", "HEAD"]), tip);
    let brief = rig.home.path().join("teams/demo/briefs/api.md");
    assert_eq!(
        std::fs::read(worktree.join("TASK.md")).unwrap(),
        std::fs::read(brief).unwrap()
    );
    let exclude = std::fs::read_to_string(repo.join(".git/info/exclude")).unwrap();
    assert!(exclude.lines().any(|l| l == "/TASK.md"), "{exclude}");
    let notes: Vec<&str> = report.notes.iter().map(|(_, n)| n.as_str()).collect();
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("branch api is at its recorded tip")
                && n.contains("close's record")),
        "{notes:?}"
    );
    assert!(
        !report
            .warnings
            .iter()
            .any(|w| w.contains("no dependencies")),
        "a recorded empty setup warns nothing: {:?}",
        report.warnings
    );
    let file = std::fs::canonicalize(repo.join(".git/info/exclude")).unwrap();
    assert_eq!(
        readded(&store),
        [json!({
            "path": worktree.to_string_lossy(), "branch": "api", "tip": tip,
            "accepted_moved": false, "moved": false, "setup": "",
            "excluded": [{ "file": file.to_string_lossy(), "lines": ["/TASK.md"] }],
        })]
    );
    let scratch = rig.home.path().join("scratch/demo/api");
    assert!(scratch.is_dir(), "the scratch folder is made again");
    assert_eq!(std::fs::read_dir(&scratch).unwrap().count(), 0);
}

#[test]
fn a_moved_branch_is_refused_with_its_commits_unless_accept_moved() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    commit_on(&rig, &repo, "api", 12);
    let report = run(&rig, &mut store, &opts(false));
    let why = refused(&report);
    assert!(
        why.contains("branch api has commits after its recorded tip"),
        "{why}"
    );
    for i in [11, 2] {
        assert!(why.contains(&format!(" later {i}\n")), "{why}");
    }
    assert!(!why.contains(" later 1\n"), "only 10 are listed: {why}");
    assert!(why.contains("... and 2 more\n12 commit(s) in all"), "{why}");
    assert!(why.contains("--accept-moved"), "{why}");
    assert!(!worktree.exists());
    assert!(readded(&store).is_empty());

    let report = run(&rig, &mut store, &opts(true));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("teamwire verify will count those commits as api's own")),
        "{:?}",
        report.warnings
    );
    assert_eq!(readded(&store)[0]["accepted_moved"], json!(true));
    assert_eq!(readded(&store)[0]["moved"], json!(true));
}

/// `--accept-moved` on a branch that did not move lets nothing through, so
/// the event says the branch had not moved.
#[test]
fn accept_moved_on_an_unchanged_branch_records_that_nothing_moved() {
    let rig = Rig::new();
    let Closed { mut store, .. } = closed(&rig, None, None);
    let report = run(&rig, &mut store, &opts(true));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert_eq!(readded(&store)[0]["moved"], json!(false));
    assert_eq!(readded(&store)[0]["accepted_moved"], json!(true));
}

#[test]
fn a_rewritten_branch_is_refused() {
    let rig = Rig::new();
    let Closed {
        mut store, repo, ..
    } = closed(&rig, None, None);
    git(&repo, &["branch", "-f", "api", "main"]);
    commit_on(&rig, &repo, "api", 2);
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("branch api was rewritten"), "{why}");
    assert!(why.contains("(close's record)"), "{why}");
    for i in [1, 0] {
        assert!(why.contains(&format!(" later {i}\n")), "{why}");
    }
    assert!(why.contains("2 commit(s) in all"), "{why}");
    assert!(why.contains("--accept-moved"), "{why}");
}

/// A moved branch whose recorded tip came from a verify record says so, as
/// an unchanged one does.
#[test]
fn a_moved_branch_names_the_verify_record_it_was_measured_from() {
    let rig = Rig::new();
    let Closed {
        mut store, repo, ..
    } = closed(&rig, None, Some(json!({})));
    let tip = git(&repo, &["rev-parse", "refs/heads/api"]);
    let at = rig.clock.now();
    store
        .write(|tx| {
            tx.insert_verify_record(
                at,
                &teamwire_store::NewVerifyRecord {
                    role: Role::parse("api").unwrap(),
                    head_sha: tip.clone(),
                    verdict: "clean".to_owned(),
                    exit_code: Some(0),
                    seconds: Some(1),
                    flags: Vec::new(),
                    log_sha256: None,
                },
            )
            .map(|_| ())
        })
        .unwrap();
    commit_on(&rig, &repo, "api", 1);
    let why = refused(&run(&rig, &mut store, &opts(false)));
    let named = format!(
        "has commits after its recorded tip {} (the newest teamwire verify record, \
         as close recorded no tip)",
        &tip[..12]
    );
    assert!(why.contains(&named), "{why}");
    assert!(why.contains("1 commit(s) in all"), "{why}");
}

#[test]
fn a_deleted_branch_refuses_that_member() {
    let rig = Rig::new();
    let Closed {
        mut store, repo, ..
    } = closed(&rig, None, None);
    git(&repo, &["branch", "-D", "api"]);
    let why = refused(&run(&rig, &mut store, &opts(true)));
    assert!(why.contains("its branch api is gone from"), "{why}");
}

#[test]
fn a_rescue_branch_refuses_and_names_it() {
    let rig = Rig::new();
    let step = json!({ "tips": { "api": "0000000000000000000000000000000000000000" },
                       "rescues": { "api": "teamwire/rescue/demo-api" } });
    let Closed {
        mut store,
        worktree,
        ..
    } = closed(&rig, None, Some(step));
    let why = refused(&run(&rig, &mut store, &opts(true)));
    assert!(
        why.contains("rescue branch teamwire/rescue/demo-api"),
        "{why}"
    );
    assert!(why.contains("teamwire launch --add"), "{why}");
    assert!(!worktree.exists());
}

#[test]
fn a_taken_path_or_a_branch_checked_out_elsewhere_refuses() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    write(&worktree, "a file where the worktree goes\n");
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("already exists"), "{why}");
    assert!(why.contains("git worktree remove"), "{why}");
    std::fs::remove_file(&worktree).unwrap();
    let elsewhere = rig.work.path().join("elsewhere");
    git(
        &repo,
        &["worktree", "add", "-q", &elsewhere.to_string_lossy(), "api"],
    );
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("branch api is already checked out"), "{why}");
}

#[test]
fn without_close_s_record_the_newest_verify_record_or_nothing_decides() {
    let rig = Rig::new();
    let Closed {
        mut store, repo, ..
    } = closed(&rig, None, Some(json!({})));
    // No tip recorded at all: the branch counts as moved.
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("no tip of branch api is recorded"), "{why}");
    let tip = git(&repo, &["rev-parse", "refs/heads/api"]);
    let at = rig.clock.now();
    store
        .write(|tx| {
            tx.insert_verify_record(
                at,
                &teamwire_store::NewVerifyRecord {
                    role: Role::parse("api").unwrap(),
                    head_sha: tip.clone(),
                    verdict: "clean".to_owned(),
                    exit_code: Some(0),
                    seconds: Some(1),
                    flags: Vec::new(),
                    log_sha256: None,
                },
            )
            .map(|_| ())
        })
        .unwrap();
    let report = run(&rig, &mut store, &opts(false));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert!(
        report
            .notes
            .iter()
            .any(|(_, n)| n.contains("the newest teamwire verify record")),
        "{:?}",
        report.notes
    );
}

#[test]
fn the_recorded_setup_runs_again_and_its_files_are_recorded_for_close() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, Some("touch made.txt"), None);
    let report = run(&rig, &mut store, &opts(false));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert!(worktree.join("made.txt").is_file());
    let data = &readded(&store)[0];
    assert_eq!(data["setup"], "touch made.txt");
    let file = std::fs::canonicalize(repo.join(".git/info/exclude")).unwrap();
    assert_eq!(
        data["excluded"],
        json!([
            { "file": file.to_string_lossy(), "lines": ["/TASK.md"] },
            { "file": file.to_string_lossy(), "lines": ["/made.txt"] },
        ])
    );
}

#[test]
fn a_setup_that_fails_refuses_the_member_and_takes_its_worktree_back() {
    let rig = Rig::new();
    let marker = rig.work.path().join("fail-setup");
    let script = format!("test ! -e {} || exit 4", marker.display());
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, Some(&script), None);
    write(&marker, "");
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("setup exited 4"), "{why}");
    assert!(!worktree.exists(), "the worktree was taken back");
    let exclude = std::fs::read_to_string(repo.join(".git/info/exclude")).unwrap();
    assert!(!exclude.lines().any(|l| l == "/TASK.md"), "{exclude}");
    assert!(readded(&store).is_empty());
    assert_eq!(
        git(&repo, &["rev-parse", "--verify", "refs/heads/api"]).len(),
        40,
        "the branch stays"
    );
}

/// A worktree member an older build launched: its `member.creating` has no
/// `setup` key.
fn older_member(rig: &Rig) -> (Store, PathBuf) {
    let repo = rig.repo("proj");
    git(&repo, &["branch", "old"]);
    let tip = git(&repo, &["rev-parse", "refs/heads/old"]);
    let dir = rig.home.path().join("teams/demo/members/old");
    std::fs::create_dir_all(&dir).unwrap();
    write(&dir.join("settings.json"), "{}");
    let cwd = repo.join(".worktrees/old");
    common::seed_team(rig, "demo", |tx, at| {
        let old = Role::parse("old").unwrap();
        let mut member = common::new_member("old", "old", &cwd);
        member.mode = teamwire_core::Mode::Worktree;
        member.kind = teamwire_core::MemberKind::Implementer;
        member.repo = Some(repo.clone());
        member.branch = Some("old".to_owned());
        tx.insert_member(at, &member)?;
        tx.set_member_session(&old, &SessionId::parse("old-session").unwrap())?;
        tx.set_member_state(at, &old, teamwire_core::MemberState::Started, &json!({}))?;
        tx.record_event(
            at,
            EventType::CloseStep,
            None,
            None,
            &json!({ "step": "remove_worktrees", "tips": { "old": tip } }),
        )
        .map(|_| ())
    });
    let store = Store::open(
        rig.home.path(),
        &teamwire_core::TeamName::parse("demo").unwrap(),
    )
    .unwrap();
    (store, cwd)
}

#[test]
fn with_no_recorded_setup_setup_flag_runs_or_restore_warns() {
    let rig = Rig::new();
    let (mut store, cwd) = older_member(&rig);
    let only = |setup: Option<&str>| ReopenOpts {
        role: Some(Role::parse("old").unwrap()),
        setup: setup.map(str::to_owned),
        ..ReopenOpts::default()
    };
    let report = run(&rig, &mut store, &only(None));
    assert_eq!(report.members[0].1, ReopenOutcome::Reopened, "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("so its worktree has no dependencies installed; pass --setup CMD")),
        "{:?}",
        report.warnings
    );
    assert!(!cwd.join("flagged.txt").exists());

    let rig = Rig::new();
    let (mut store, cwd) = older_member(&rig);
    let report = run(&rig, &mut store, &only(Some("touch flagged.txt")));
    assert_eq!(report.members[0].1, ReopenOutcome::Reopened, "{report:?}");
    assert!(cwd.join("flagged.txt").is_file());
    assert!(
        !report
            .warnings
            .iter()
            .any(|w| w.contains("no dependencies"))
    );
    let data: Vec<Value> = role_events(&store, "old")
        .into_iter()
        .filter(|(k, _)| k == "member.worktree_readded")
        .map(|(_, d)| d)
        .collect();
    assert_eq!(data[0]["setup"], "touch flagged.txt");
}

#[test]
fn a_dry_run_checks_the_branch_and_adds_nothing() {
    let rig = Rig::new();
    let Closed {
        mut store,
        worktree,
        ..
    } = closed(&rig, None, None);
    let dry = ReopenOpts {
        dry_run: true,
        ..opts(false)
    };
    let report = run(&rig, &mut store, &dry);
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    let notes: Vec<&str> = report.notes.iter().map(|(_, n)| n.as_str()).collect();
    assert!(notes.iter().any(|n| n.starts_with("session ")), "{notes:?}");
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("branch api is at its recorded tip")),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("would add the worktree back at")),
        "{notes:?}"
    );
    assert!(!worktree.exists());
    assert!(readded(&store).is_empty());
    assert!(rig.host.log().calls().iter().all(|c| c.name != "spawn"));
}

/// A second team on the same branch gets the same worktree path. After the
/// close, a folder there is that team's checkout, not the member's: reopen
/// refuses the member as for a taken path and leaves the folder alone.
#[test]
fn a_checkout_another_team_made_at_the_path_is_refused() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    git(
        &repo,
        &["worktree", "add", &worktree.to_string_lossy(), "api"],
    );
    write(&worktree.join("TASK.md"), "the other team's brief\n");
    let why = refused(&run(&rig, &mut store, &opts(false)));
    assert!(why.contains("already exists"), "{why}");
    assert_eq!(
        std::fs::read_to_string(worktree.join("TASK.md")).unwrap(),
        "the other team's brief\n"
    );
    assert!(readded(&store).is_empty());
    assert!(rig.host.log().calls().iter().all(|c| c.name != "spawn"));
}

/// A setup that fails after it made a file leaves a worktree that git will
/// not remove without force. The next reopen must not take that folder as
/// the member's worktree and resume the member there with no setup.
#[test]
fn a_worktree_a_failed_setup_left_is_not_used_by_the_next_reopen() {
    let rig = Rig::new();
    let marker = rig.work.path().join("fail-setup");
    let script = format!(
        "test ! -e {} || {{ touch junk.txt; exit 4; }}",
        marker.display()
    );
    let Closed {
        mut store,
        worktree,
        ..
    } = closed(&rig, Some(&script), None);
    write(&marker, "");
    let first = refused(&run(&rig, &mut store, &opts(false)));
    assert!(first.contains("setup exited 4"), "{first}");
    assert!(worktree.join("junk.txt").is_file(), "git kept the folder");
    let again = refused(&run(&rig, &mut store, &opts(false)));
    assert!(again.contains("already exists"), "{again}");
    assert!(readded(&store).is_empty());
    assert!(rig.host.log().calls().iter().all(|c| c.name != "spawn"));
}

/// After `--restore`, the sleep hold starts before the member step: a
/// member's setup and resume can take minutes, and the caller already leads.
#[test]
fn after_a_restore_the_hold_starts_before_any_worktree_comes_back() {
    let rig = Rig::new();
    let Closed { mut store, .. } = closed(&rig, None, None);
    rig.harness.add_session(
        SessionId::parse("lead-session").unwrap(),
        vec![teamwire_core::Pid::new(4242)],
        teamwire_core::Liveness::Dead,
    );
    rig.platform.inner.log().clear();
    let restored = ReopenOpts {
        restored: true,
        ..opts(false)
    };
    let report = run(&rig, &mut store, &restored);
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    let calls = rig.platform.inner.log().calls();
    let at = |found: &dyn Fn(&teamwire_fakes::Call) -> bool| calls.iter().position(found);
    let hold = at(&|c| c.name == "hold_start").expect("the hold started");
    let task = at(&|c| c.name == "write_atomic" && c.detail.ends_with("TASK.md"))
        .expect("TASK.md was written");
    assert!(hold < task, "hold at call {hold}, TASK.md at call {task}");
    assert_eq!(rig.platform.inner.hold_events().len(), 1);
}

/// On an open team, a worktree folder deleted by hand comes back. git still
/// lists the deleted worktree as `prunable` until someone prunes it, so
/// the branch looks checked out, and `git worktree add` refuses the path.
#[test]
fn a_worktree_folder_deleted_by_hand_comes_back() {
    let rig = Rig::new();
    let (spec, repo) = one_worktree_team(&rig, "demo");
    let (_, mut store) = rig.launch("demo", rig.validate(&spec, false).unwrap());
    let worktree = repo.join(".worktrees/api");
    let place = member_row(&store, "api").unwrap().place.unwrap();
    rig.host
        .close(&place, &Address::parse("tw_demo_api").unwrap(), SLOW)
        .unwrap();
    std::fs::remove_dir_all(&worktree).unwrap();
    let listed = git(&repo, &["worktree", "list", "--porcelain"]);
    assert!(listed.contains("prunable"), "{listed}");
    let tip = git(&repo, &["rev-parse", "refs/heads/api"]);

    // No close recorded a tip, so the branch counts as moved.
    let report = run(&rig, &mut store, &opts(true));
    assert_eq!(api(&report), &ReopenOutcome::Reopened, "{report:?}");
    assert_eq!(git(&worktree, &["symbolic-ref", "--short", "HEAD"]), "api");
    assert_eq!(git(&worktree, &["rev-parse", "HEAD"]), tip);
}

/// git adds an existing branch by its name. A branch that moves while
/// reopen waits for the worktree lock would be checked out at a tip the
/// branch rules never saw, so reopen takes the worktree back and refuses.
#[test]
fn a_branch_that_moves_while_reopen_waits_for_the_worktree_lock_is_refused() {
    use teamwire_core::Platform as _;
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    let main = git(&repo, &["rev-parse", "refs/heads/main"]);
    let lock = common::worktree_lock(rig.home.path(), &repo.join(".git"));
    let held = rig.platform.lock_file(&lock, SLOW).unwrap();
    rig.platform.inner.log().clear();
    let report =
        std::thread::scope(|s| {
            let reopening = s.spawn(|| run(&rig, &mut store, &opts(false)));
            // The fake records the call before it waits, so the branch rules
            // have passed once the call is in the log.
            let asked =
                (0..1000).any(|_| {
                    let asked =
                        rig.platform.inner.log().calls().iter().any(|c| {
                            c.name == "lock_file" && c.detail == lock.display().to_string()
                        });
                    if !asked {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    asked
                });
            assert!(asked, "reopen never asked for the worktree lock");
            git(&repo, &["update-ref", "refs/heads/api", &main]);
            drop(held);
            reopening.join().unwrap()
        });
    let why = refused(&report);
    assert!(
        why.contains("branch api moved to") && why.contains("while reopen added its worktree"),
        "{why}"
    );
    assert!(!worktree.exists(), "the worktree was taken back");
    assert!(readded(&store).is_empty());
}

/// A branch that gained a tracked `TASK.md` after the close is refused with
/// launch's reason: the brief would overwrite the tracked file, and
/// `info/exclude` cannot hide that change.
#[test]
fn a_branch_that_tracks_task_md_is_refused_with_launchs_reason() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    let side = rig.work.path().join("side");
    git(
        &repo,
        &["worktree", "add", "-q", &side.to_string_lossy(), "api"],
    );
    write(&side.join("TASK.md"), "a tracked file\n");
    git(&side, &["add", "TASK.md"]);
    git(&side, &["commit", "-q", "-m", "track TASK.md"]);
    git(&repo, &["worktree", "remove", &side.to_string_lossy()]);
    let report = run(&rig, &mut store, &opts(true));
    let why = refused(&report);
    assert!(why.contains("tracks a file named TASK.md"), "{why}");
    assert!(!worktree.exists());
}

/// A main checkout that no longer ignores `.worktrees/` is refused with
/// launch's reason: `git add -A` there would commit the member's checkout.
#[test]
fn a_repository_that_no_longer_ignores_worktrees_is_refused_with_launchs_reason() {
    let rig = Rig::new();
    let Closed {
        mut store,
        repo,
        worktree,
    } = closed(&rig, None, None);
    write(&repo.join(".gitignore"), "");
    let report = run(&rig, &mut store, &opts(false));
    let why = refused(&report);
    assert!(why.contains(".worktrees is not ignored"), "{why}");
    assert!(!worktree.exists());
}

/// A dry run warns of a missing setup too, while `--setup` can still be
/// given: after the real run the folder exists, and no later reopen adds it
/// back to run a setup.
#[test]
fn a_dry_run_warns_that_no_setup_is_recorded() {
    let rig = Rig::new();
    let (mut store, cwd) = older_member(&rig);
    let dry = ReopenOpts {
        role: Some(Role::parse("old").unwrap()),
        dry_run: true,
        ..ReopenOpts::default()
    };
    let report = run(&rig, &mut store, &dry);
    assert_eq!(report.members[0].1, ReopenOutcome::Reopened, "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("so its worktree has no dependencies installed; pass --setup CMD")),
        "{:?}",
        report.warnings
    );
    assert!(!cwd.exists(), "a dry run adds nothing");
}
