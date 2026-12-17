//! `Tx::restore_team`: `reopen --restore` moves a closed team back to
//! `open` in one write, with `team.restored` and the new lead (ADR 0065).
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
)]

use std::path::Path;

use serde_json::json;
use teamwire_core::{
    EventType, HarnessId, HostId, LeadRoute, Pid, SessionId, SessionKind, TeamName, TeamState,
    Timestamp,
};
use teamwire_fakes::TestHome;
use teamwire_store::{CloseEnd, NewTeam, Store};

fn at(n: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_790_000_000_000 + n).unwrap()
}

fn session(id: &str) -> SessionId {
    SessionId::parse(id).unwrap()
}

/// Team `alpha`, led by `old`, closed in full.
fn closed_team(home: &TestHome) -> Store {
    let name = TeamName::parse("alpha").unwrap();
    let mut store = Store::open(home.path(), &name).unwrap();
    store
        .write(|tx| {
            tx.create_team(
                at(0),
                &NewTeam {
                    name,
                    title: "Alpha".to_owned(),
                    lead_harness: HarnessId::from_static("claude-code"),
                    lead_host: HostId::from_static("herdr"),
                    lead_route: LeadRoute::Sink,
                    lead_session: Some((session("old"), SessionKind::Interactive)),
                },
            )?;
            tx.begin_close(at(1), Pid::new(1))?;
            tx.finish_close(at(2), &CloseEnd::Completed).map(|_| ())
        })
        .unwrap();
    store
}

#[test]
fn a_closed_team_opens_with_its_event_and_the_new_lead_in_one_write() {
    let home = TestHome::new().unwrap();
    let mut store = closed_team(&home);
    let source =
        json!({ "source": "archive", "archive": "/a/alpha-2026-12-01", "sums_sha256": "ab" });
    let cwd = Path::new("/work/lead");
    let opened = store
        .write(|tx| tx.restore_team(at(3), &source, &session("new"), Some(cwd)))
        .unwrap();
    assert!(opened);
    let team = store.read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.state, TeamState::Open);
    assert_eq!(team.closing_pid, None);
    assert_eq!(team.lead_session, Some(session("new")));
    assert_eq!(team.lead_kind, Some(SessionKind::Interactive));
    let restored = store
        .read(|tx| tx.latest_event(None, EventType::TeamRestored))
        .unwrap()
        .unwrap();
    assert_eq!(restored.data, source);
    assert_eq!(restored.subject, Some(team.ulid));
    let adopted = store
        .read(|tx| tx.latest_event(None, EventType::TeamLeadAdopted))
        .unwrap()
        .unwrap();
    assert_eq!(
        adopted.data,
        json!({ "old_session": "old", "new_session": "new", "lead_cwd": "/work/lead" })
    );
    assert!(adopted.seq > restored.seq);
}

#[test]
fn a_team_that_is_not_closed_is_left_as_it_is() {
    let home = TestHome::new().unwrap();
    let mut store = closed_team(&home);
    let source = json!({ "source": "kept_state" });
    store
        .write(|tx| tx.restore_team(at(3), &source, &session("new"), None))
        .unwrap();
    let before = store.read(|tx| tx.events_after(0, None, None)).unwrap();
    // A second restore of the now open team changes nothing.
    let again = store
        .write(|tx| tx.restore_team(at(4), &source, &session("other"), None))
        .unwrap();
    assert!(!again);
    let after = store.read(|tx| tx.events_after(0, None, None)).unwrap();
    assert_eq!(after.items.len(), before.items.len());
    let team = store.read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.lead_session, Some(session("new")));
    // A team in the middle of a close is not restored either.
    store
        .write(|tx| tx.begin_close(at(5), Pid::new(1)))
        .unwrap();
    let closing = store
        .write(|tx| tx.restore_team(at(6), &source, &session("other"), None))
        .unwrap();
    assert!(!closing);
    let team = store.read(|tx| tx.team()).unwrap().unwrap();
    assert_eq!(team.state, TeamState::Closing);
}

#[test]
fn a_restored_team_takes_the_close_lock_again() {
    let home = TestHome::new().unwrap();
    let mut store = closed_team(&home);
    let source = json!({ "source": "kept_state" });
    store
        .write(|tx| tx.restore_team(at(3), &source, &session("new"), None))
        .unwrap();
    let locked = store
        .write(|tx| tx.begin_close(at(4), Pid::new(2)))
        .unwrap();
    assert!(locked, "a later close runs in full");
}
