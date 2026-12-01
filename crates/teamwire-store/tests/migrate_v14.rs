//! The step from schema version 13 to 14 rebuilds `events` so its closed
//! list of types holds `team.restored` and `member.worktree_readded`
//! (ADR 0065), on databases that real teams already hold, and on the
//! archives a restore copies back.
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use std::path::Path;

use rusqlite::Connection;
use teamwire_core::TeamName;
use teamwire_fakes::TestHome;
use teamwire_store::{
    APPLICATION_ID, SCHEMA_V1_SQL, SCHEMA_V2_SQL, SCHEMA_V3_SQL, SCHEMA_V4_SQL, SCHEMA_V5_SQL,
    SCHEMA_V6_SQL, SCHEMA_V7_SQL, SCHEMA_V8_SQL, SCHEMA_V9_SQL, SCHEMA_V10_SQL, SCHEMA_V11_SQL,
    SCHEMA_V12_SQL, SCHEMA_V13_SQL, SCHEMA_VERSION, Store, database_path,
};

fn team() -> TeamName {
    TeamName::parse("alpha").unwrap()
}

/// A version-13 database of a closed team, as an archive holds it, with
/// three events. The second-to-last row was deleted, so the `AUTOINCREMENT`
/// counter is above the highest `seq` left.
fn version_13_database(home: &TestHome) -> std::path::PathBuf {
    let path = database_path(home.path(), &team());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = Connection::open(&path).unwrap();
    for step in [
        SCHEMA_V1_SQL,
        SCHEMA_V2_SQL,
        SCHEMA_V3_SQL,
        SCHEMA_V4_SQL,
        SCHEMA_V5_SQL,
        SCHEMA_V6_SQL,
        SCHEMA_V7_SQL,
        SCHEMA_V8_SQL,
        SCHEMA_V9_SQL,
        SCHEMA_V10_SQL,
        SCHEMA_V11_SQL,
        SCHEMA_V12_SQL,
        SCHEMA_V13_SQL,
    ] {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "application_id", APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", 13).unwrap();
    conn.execute_batch(
        "INSERT INTO team (id, ulid, name, title, state, lead_harness, lead_host, lead_route, created_at)
         VALUES (1, '01J9ZQ0000000000000000TEAM', 'alpha', 'Alpha', 'closed', 'claude-code', 'herdr', 'sink',
                 '2026-11-01T00:00:00.000Z');
         INSERT INTO events (ulid, time, type, role, subject, data, writer_version) VALUES
           ('01J9ZQ000000000000000EVT01', '2026-11-01T00:00:01.000Z', 'team.created', NULL, NULL, '{}', '0.31.0'),
           ('01J9ZQ000000000000000EVT02', '2026-11-01T00:00:02.000Z', 'close.step', NULL, NULL, '{\"step\":\"finish\"}', '0.31.0'),
           ('01J9ZQ000000000000000EVT03', '2026-11-01T00:00:03.000Z', 'team.closed', NULL, NULL, '{\"outcome\":\"completed\"}', '0.31.0'),
           ('01J9ZQ000000000000000EVT04', '2026-11-01T00:00:04.000Z', 'close.step', NULL, NULL, '{\"step\":\"archive_final\"}', '0.31.0');
         DELETE FROM events WHERE seq = 4;",
    )
    .unwrap();
    path
}

fn event_rows(path: &Path) -> Vec<(i64, String, String)> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare("SELECT seq, ulid, type FROM events ORDER BY seq")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn insert(path: &Path, ulid: &str, kind: &str) -> rusqlite::Result<usize> {
    Connection::open(path).unwrap().execute(
        "INSERT INTO events (ulid, time, type, role, subject, data, writer_version)
         VALUES (?1, '2026-12-01T00:00:00.000Z', ?2, NULL, NULL, '{}', 'x')",
        [ulid, kind],
    )
}

#[test]
fn a_version_13_store_refuses_the_restore_events() {
    let home = TestHome::new().unwrap();
    let path = version_13_database(&home);
    for kind in ["team.restored", "member.worktree_readded"] {
        assert!(
            insert(&path, "01J9ZQ000000000000000EVT09", kind).is_err(),
            "{kind}"
        );
    }
}

#[test]
fn a_version_13_store_migrates_and_takes_the_restore_events() {
    let home = TestHome::new().unwrap();
    let path = version_13_database(&home);
    let before = event_rows(&path);
    assert_eq!(before.len(), 3);

    let store = Store::open(home.path(), &team()).unwrap();
    assert_eq!(SCHEMA_VERSION, 14);
    assert_eq!(store.schema_version().unwrap(), 14);
    drop(store);
    assert_eq!(event_rows(&path), before, "every event kept with its seq");

    insert(&path, "01J9ZQ000000000000000EVT05", "team.restored").unwrap();
    insert(
        &path,
        "01J9ZQ000000000000000EVT06",
        "member.worktree_readded",
    )
    .unwrap();
    assert!(insert(&path, "01J9ZQ000000000000000EVT07", "team.no_such").is_err());
    let after = event_rows(&path);
    assert_eq!(after.len(), 5);
    let seqs: Vec<i64> = after.iter().map(|r| r.0).collect();
    assert_eq!(
        seqs,
        [1, 2, 3, 5, 6],
        "a seq already given out, the deleted 4, is never given out again"
    );
}

#[test]
fn a_read_only_open_of_a_version_13_archive_writes_nothing() {
    let home = TestHome::new().unwrap();
    let path = version_13_database(&home);
    let before = std::fs::read(&path).unwrap();
    let store = Store::open_read_only_at(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 13);
    drop(store);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
