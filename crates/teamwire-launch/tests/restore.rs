//! `restore` (ADR 0065) against the fake harness: the caller rule, the
//! choice of source, and the store write that opens a closed team. The
//! archive and its copy are tested through the real binary, in
//! `crates/teamwire-cli/tests/reopen_restore.rs`.

#![expect(
    clippy::disallowed_methods,
    reason = "a test stands in for a person who moves, renames or links a team's folder by hand"
)]
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::redundant_closure_for_method_calls,
    reason = "helper functions in an integration-test file unwrap and panic; a failure there fails the test"
)]

#[cfg(test)]
#[path = "support/common.rs"]
#[expect(
    dead_code,
    reason = "each test binary uses a different part of the shared helpers"
)]
mod common;

use std::sync::Arc;

use common::Rig;
use serde_json::json;
use teamwire_core::{
    Clock, EventType, Harness, HarnessId, HostId, LeadRoute, Pid, Registry, SessionId, SessionKind,
    TeamName, TeamState, Timestamp,
};
use teamwire_fakes::{FakeHarness, FakeHost};
use teamwire_launch::{RestoreEnv, RestoreError, RestoreOpts, RestoreReport, restore};
use teamwire_store::{CloseEnd, NewTeam, Store};

fn sid(text: &str) -> SessionId {
    SessionId::parse(text).unwrap()
}

fn alpha() -> TeamName {
    TeamName::parse("alpha").unwrap()
}

fn at(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_790_000_000_000 + n).unwrap()
}

/// Team `alpha`, led by `old-lead` on the fake harness, in its state folder.
/// With `closed`, it was closed with `--keep-state`.
fn team(rig: &Rig, closed: bool) {
    team_named(rig, &alpha(), closed);
}

/// [`team`], under the name `name`.
fn team_named(rig: &Rig, name: &TeamName, closed: bool) {
    let mut store = Store::open(rig.home.path(), name).unwrap();
    store
        .write(|tx| {
            tx.create_team(
                at(0),
                &NewTeam {
                    name: name.clone(),
                    title: "Alpha".to_owned(),
                    lead_harness: HarnessId::from_static(FakeHarness::ID),
                    lead_host: HostId::from_static(FakeHost::ID),
                    lead_route: LeadRoute::Sink,
                    lead_session: Some((sid("old-lead"), SessionKind::Interactive)),
                },
            )?;
            if closed {
                tx.begin_close(at(1), Pid::new(1))?;
                tx.finish_close(at(2), &CloseEnd::Completed)?;
            }
            Ok(())
        })
        .unwrap();
}

fn run_with(
    rig: &Rig,
    registry: &Registry,
    opts: &RestoreOpts,
) -> Result<RestoreReport, RestoreError> {
    let nothing = |_: &str| None;
    let env = RestoreEnv {
        home: rig.home.path(),
        registry,
        platform: &*rig.platform,
        clock: &rig.clock as &dyn Clock,
        caller: &nothing,
    };
    restore(&env, &alpha(), opts)
}

fn run(rig: &Rig, opts: &RestoreOpts) -> Result<RestoreReport, RestoreError> {
    run_with(rig, &rig.registry, opts)
}

fn refusal(result: Result<RestoreReport, RestoreError>) -> String {
    match result {
        Err(RestoreError::Refused(why)) => why,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn team_row(rig: &Rig) -> teamwire_store::TeamRow {
    Store::open_read_only(rig.home.path(), &alpha())
        .unwrap()
        .read(|tx| tx.team())
        .unwrap()
        .unwrap()
}

#[test]
fn a_kept_state_folder_opens_in_place_with_the_caller_as_its_lead() {
    let rig = Rig::new();
    team(&rig, true);
    rig.harness.set_interactive_caller(sid("new-lead"));
    rig.harness
        .set_session_cwd(sid("new-lead"), rig.work.path());
    let report = run(&rig, &RestoreOpts::default()).unwrap();
    let state = rig.home.path().join("teams/alpha");
    assert!(
        report.lines.iter().any(|l| l.starts_with(&format!(
            "source: the kept state folder {} (team ",
            state.display()
        ))),
        "{report:?}"
    );
    assert!(report.lines.iter().any(|l| l == "team alpha is open"));
    let row = team_row(&rig);
    assert_eq!(row.state, TeamState::Open);
    assert_eq!(row.lead_session, Some(sid("new-lead")));
    let store = Store::open_read_only(rig.home.path(), &alpha()).unwrap();
    let restored = store
        .read(|tx| tx.latest_event(None, EventType::TeamRestored))
        .unwrap()
        .unwrap();
    assert_eq!(restored.data, json!({ "source": "kept_state" }));
    let adopted = store
        .read(|tx| tx.latest_event(None, EventType::TeamLeadAdopted))
        .unwrap()
        .unwrap();
    assert_eq!(
        adopted.data.get("lead_cwd").and_then(|v| v.as_str()),
        Some(rig.work.path().to_string_lossy().as_ref())
    );
    // Running it again on the now open team refuses and names plain reopen.
    let again = refusal(run(&rig, &RestoreOpts::default()));
    assert!(again.contains("teamwire reopen alpha --role R"), "{again}");
}

#[test]
fn a_caller_on_another_harness_is_refused_and_nothing_changes() {
    let rig = Rig::new();
    team(&rig, true);
    // The team's lead harness cannot name this session; pi can.
    rig.harness.set_caller(None);
    let pi = Arc::new(FakeHarness::with_id(HarnessId::from_static("pi")));
    pi.set_interactive_caller(sid("pi-session"));
    let mut registry = Registry::new();
    registry
        .add_harness(Arc::clone(&rig.harness) as Arc<dyn Harness>)
        .unwrap();
    registry.add_harness(pi as Arc<dyn Harness>).unwrap();
    let why = refusal(run_with(&rig, &registry, &RestoreOpts::default()));
    assert!(
        why.contains("this is a pi session, and team alpha was led from fake"),
        "{why}"
    );
    assert!(
        why.contains("a lead on another harness cannot restore it"),
        "{why}"
    );
    assert_eq!(team_row(&rig).state, TeamState::Closed);
    assert_eq!(team_row(&rig).lead_session, Some(sid("old-lead")));
}

#[test]
fn a_caller_that_is_not_an_interactive_session_is_refused() {
    let rig = Rig::new();
    team(&rig, true);
    rig.harness.set_background_caller(sid("bg"));
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(why.contains("not an interactive one"), "{why}");
    rig.harness.set_caller(None);
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(
        why.contains("does not run in an interactive fake session"),
        "{why}"
    );
    assert_eq!(team_row(&rig).state, TeamState::Closed);
}

#[test]
fn a_name_taken_by_an_open_team_is_refused_with_the_plain_reopen_command() {
    let rig = Rig::new();
    team(&rig, false);
    let opts = RestoreOpts {
        role: Some(teamwire_core::Role::parse("api").unwrap()),
        ..RestoreOpts::default()
    };
    let why = refusal(run(&rig, &opts));
    assert!(
        why.contains("is open; --restore brings back only a closed team"),
        "{why}"
    );
    assert!(
        why.contains("run: teamwire reopen alpha --role api [--accept-moved] [--setup CMD]"),
        "{why}"
    );
    assert_eq!(team_row(&rig).lead_session, Some(sid("old-lead")));
}

#[test]
fn an_archive_name_must_be_a_plain_folder_name_and_not_beside_a_kept_folder() {
    let rig = Rig::new();
    for name in [
        "../alpha-2026-12-01",
        "x/alpha",
        "..",
        ".",
        "a..b",
        "alpha-2026-12-1",
        "beta-2026-12-01",
    ] {
        let opts = RestoreOpts {
            archive: Some(name.to_owned()),
            ..RestoreOpts::default()
        };
        let why = refusal(run(&rig, &opts));
        assert!(why.contains("not a path"), "{name}: {why}");
    }
    team(&rig, true);
    let opts = RestoreOpts {
        archive: Some("alpha-2026-12-01".to_owned()),
        ..RestoreOpts::default()
    };
    let why = refusal(run(&rig, &opts));
    assert!(why.contains("its state is kept in"), "{why}");
    assert!(why.contains("--archive alpha-2026-12-01"), "{why}");
    assert_eq!(team_row(&rig).state, TeamState::Closed);
}

#[test]
fn a_dry_run_says_the_plan_and_writes_nothing() {
    let rig = Rig::new();
    team(&rig, true);
    let db = rig.home.path().join("teams/alpha/team.db");
    let before = std::fs::read(&db).unwrap();
    let opts = RestoreOpts {
        dry_run: true,
        ..RestoreOpts::default()
    };
    let report = run(&rig, &opts).unwrap();
    for start in ["caller: ", "source: ", "new lead: ", "facts: "] {
        assert!(
            report.lines.iter().any(|l| l.starts_with(start)),
            "{start}: {report:?}"
        );
    }
    assert_eq!(std::fs::read(&db).unwrap(), before);
    assert_eq!(team_row(&rig).state, TeamState::Closed);
    assert!(!rig.home.path().join("restoring").exists());
}

/// With no `facts.db` at all, the restore and its dry run warn that the
/// team's retired facts cannot come back, rather than say none were retired.
#[test]
fn a_missing_fact_store_gives_a_warning() {
    let rig = Rig::new();
    team(&rig, true);
    rig.harness.set_interactive_caller(sid("new-lead"));
    let facts = rig.home.path().join("facts/facts.db");
    assert!(!facts.exists());
    let warned = |report: &RestoreReport| {
        report.warnings.iter().any(|w| {
            w == &format!(
                "there is no fact store at {}, so the team's retired facts cannot be made \
                 active again",
                facts.display()
            )
        })
    };
    let dry = RestoreOpts {
        dry_run: true,
        ..RestoreOpts::default()
    };
    let report = run(&rig, &dry).unwrap();
    assert!(warned(&report), "{report:?}");
    let report = run(&rig, &RestoreOpts::default()).unwrap();
    assert!(warned(&report), "{report:?}");
    assert!(
        !report
            .lines
            .iter()
            .any(|l| l == "facts: no team entry that close retired"),
        "{report:?}"
    );
    assert!(!facts.exists(), "restore never makes a fact store");
}

/// A restore waits for the restore lock that a close or another restore of
/// the team holds, and refuses when the wait ends. Nothing changed.
#[test]
fn a_held_restore_lock_refuses_the_restore_and_changes_nothing() {
    use teamwire_core::Platform as _;
    let rig = Rig::new();
    team(&rig, true);
    rig.harness.set_interactive_caller(sid("new-lead"));
    let path = teamwire_store::restore_lock_path(rig.home.path(), &alpha());
    let held = rig
        .platform
        .lock_file(&path, std::time::Duration::ZERO)
        .unwrap();
    let why = refusal(run(&rig, &RestoreOpts::default()));
    drop(held);
    assert!(why.contains("held the restore lock"), "{why}");
    assert_eq!(team_row(&rig).state, TeamState::Closed);
}

/// Under the lock, restore looks at the team again. A state folder that a
/// close deleted while restore waited for the lock is refused, not opened.
#[test]
fn a_state_folder_deleted_while_restore_waited_for_the_lock_is_refused() {
    use teamwire_core::Platform as _;
    let rig = Rig::new();
    team(&rig, true);
    rig.harness.set_interactive_caller(sid("new-lead"));
    let path = teamwire_store::restore_lock_path(rig.home.path(), &alpha());
    let held = rig
        .platform
        .lock_file(&path, std::time::Duration::from_secs(1))
        .unwrap();
    rig.platform.inner.log().clear();
    let result =
        std::thread::scope(|s| {
            let restoring = s.spawn(|| run(&rig, &RestoreOpts::default()));
            // The fake records the call before it waits, so restore has made
            // its first look at the team once the call is in the log.
            let asked =
                (0..1000).any(|_| {
                    let asked =
                        rig.platform.inner.log().calls().iter().any(|c| {
                            c.name == "lock_file" && c.detail == path.display().to_string()
                        });
                    if !asked {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    asked
                });
            assert!(asked, "restore never asked for the lock");
            std::fs::remove_dir_all(rig.home.path().join("teams/alpha")).unwrap();
            drop(held);
            restoring.join().unwrap()
        });
    assert!(
        matches!(&result, Err(RestoreError::Refused(_))),
        "{result:?}"
    );
}

/// A kept folder whose database records another team is refused: a closed
/// team beta's folder renamed to `teams/alpha` would open beta's row under
/// alpha's name.
#[test]
fn a_kept_folder_that_holds_another_team_is_refused() {
    let rig = Rig::new();
    let beta = TeamName::parse("beta").unwrap();
    team_named(&rig, &beta, true);
    let teams = rig.home.path().join("teams");
    std::fs::rename(teams.join("beta"), teams.join("alpha")).unwrap();
    rig.harness.set_interactive_caller(sid("new-lead"));
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(why.contains("holds team beta, not alpha"), "{why}");
    let row = Store::open_read_only(rig.home.path(), &alpha())
        .unwrap()
        .read(|tx| tx.team())
        .unwrap()
        .unwrap();
    assert_eq!(row.state, TeamState::Closed, "nothing was opened");
}

/// A kept folder that holds another team, still open, is refused by its
/// name first: the state check alone would name the wrong team.
#[test]
fn a_kept_folder_that_holds_another_open_team_is_refused_by_its_name() {
    let rig = Rig::new();
    let beta = TeamName::parse("beta").unwrap();
    team_named(&rig, &beta, false);
    let teams = rig.home.path().join("teams");
    std::fs::rename(teams.join("beta"), teams.join("alpha")).unwrap();
    rig.harness.set_interactive_caller(sid("new-lead"));
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(
        why.contains(
            "holds team beta, not alpha; restore brings a team back only under its own name"
        ),
        "{why}"
    );
}

/// A symbolic link in a kept folder is refused: teamwire never writes one
/// there, and its target can be another home's files.
#[test]
fn a_kept_folder_with_a_symbolic_link_is_refused() {
    let rig = Rig::new();
    team(&rig, true);
    let outside = rig.work.path().join("outside.md");
    std::fs::write(&outside, "elsewhere\n").unwrap();
    let briefs = rig.home.path().join("teams/alpha/briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    std::os::unix::fs::symlink(&outside, briefs.join("api.md")).unwrap();
    rig.harness.set_interactive_caller(sid("new-lead"));
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(
        why.contains("symbolic link") && why.contains("briefs/api.md"),
        "{why}"
    );
    assert_eq!(team_row(&rig).state, TeamState::Closed);
}

/// `teams/alpha` that is itself a symbolic link is refused: restore would
/// write its migration and its open into the link's target.
#[test]
fn a_kept_folder_that_is_a_symbolic_link_is_refused() {
    let rig = Rig::new();
    team(&rig, true);
    let state = rig.home.path().join("teams/alpha");
    let elsewhere = rig.work.path().join("alpha-elsewhere");
    std::fs::rename(&state, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &state).unwrap();
    rig.harness.set_interactive_caller(sid("new-lead"));
    let why = refusal(run(&rig, &RestoreOpts::default()));
    assert!(why.contains("is a symbolic link"), "{why}");
    assert_eq!(team_row(&rig).state, TeamState::Closed);
}
