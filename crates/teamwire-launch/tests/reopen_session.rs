//! Reopen's session check (ADR 0065): a member whose saved session the
//! harness reports as gone is refused before anything is added back, and
//! one the harness cannot tell about goes on with a warning.

#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

#[cfg(test)]
#[path = "support/common.rs"]
#[expect(
    dead_code,
    reason = "each test binary uses a different part of the shared helpers"
)]
mod common;

use std::time::Duration;

use common::{Rig, member_row, pane_member, team_spec};
use teamwire_core::{Address, Clock, Host, SessionId};
use teamwire_launch::{ReopenOpts, ReopenOutcome, ReopenReport, reopen};
use teamwire_store::{Ctx, Store};

/// Launches team `demo` with a pane member per role, then closes every tab.
fn closed_team(rig: &Rig, roles: &[&str]) -> Store {
    rig.harness
        .set_session_cwd(SessionId::parse("lead-session").unwrap(), rig.work.path());
    let members: Vec<_> = roles
        .iter()
        .map(|r| pane_member(r, r, rig.work.path()))
        .collect();
    let (_, store) = rig.launch(
        "demo",
        rig.validate(&team_spec("demo", &members), false).unwrap(),
    );
    for r in roles {
        let place = member_row(&store, r).unwrap().place.unwrap();
        let name = Address::parse(&format!("tw_demo_{r}")).unwrap();
        rig.host
            .close(&place, &name, Duration::from_secs(5))
            .unwrap();
    }
    rig.host.log().clear();
    store
}

fn run(rig: &Rig, store: &mut Store) -> ReopenReport {
    let mut ctx = Ctx {
        home: rig.home.path(),
        store,
        registry: &rig.registry,
        platform: &*rig.platform,
        clock: &rig.clock as &dyn Clock,
        config: &rig.config,
    };
    let opts = ReopenOpts {
        role: None,
        ..ReopenOpts::default()
    };
    reopen(&mut ctx, &opts).unwrap()
}

fn outcome<'a>(report: &'a ReopenReport, who: &str) -> &'a ReopenOutcome {
    &report
        .members
        .iter()
        .find(|(r, _)| r.as_str() == who)
        .unwrap()
        .1
}

#[test]
fn a_member_whose_saved_session_is_gone_is_refused_with_launch_add() {
    let rig = Rig::new();
    let mut store = closed_team(&rig, &["gone", "kept"]);
    let session = member_row(&store, "gone").unwrap().session_id.unwrap();
    rig.harness.set_session_saved(session.clone(), Some(false));
    let report = run(&rig, &mut store);
    let ReopenOutcome::Refused(why) = outcome(&report, "gone") else {
        unreachable!("gone: {:?}", outcome(&report, "gone"));
    };
    assert!(
        why.contains(&format!("saved session {session} is gone")),
        "{why}"
    );
    assert!(why.contains("teamwire launch --add"), "{why}");
    assert_eq!(outcome(&report, "kept"), &ReopenOutcome::Reopened);
    let spawned: Vec<String> = rig
        .host
        .log()
        .calls()
        .into_iter()
        .filter(|c| c.name == "spawn")
        .map(|c| c.detail)
        .collect();
    assert!(!spawned.iter().any(|s| s == "tw_demo_gone"), "{spawned:?}");
}

#[test]
fn a_session_the_harness_cannot_tell_about_is_resumed_with_a_warning() {
    let rig = Rig::new();
    let mut store = closed_team(&rig, &["api"]);
    let session = member_row(&store, "api").unwrap().session_id.unwrap();
    rig.harness.set_session_saved(session.clone(), None);
    let report = run(&rig, &mut store);
    assert_eq!(outcome(&report, "api"), &ReopenOutcome::Reopened);
    assert!(
        report.warnings.iter().any(|w| w
            == &format!(
                "api: the harness cannot tell whether session {session} is still saved; reopen resumes it anyway"
            )),
        "{:?}",
        report.warnings
    );
}
