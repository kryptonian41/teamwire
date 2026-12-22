//! The step from schema version 15 to 16 adds the table `progress`
//! (ADR 0072) and leaves every other row as it was.
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use rusqlite::Connection;
use teamwire_core::{TeamName, Timestamp};
use teamwire_fakes::TestHome;
use teamwire_store::{
    APPLICATION_ID, NewProgress, SCHEMA_V1_SQL, SCHEMA_V2_SQL, SCHEMA_V3_SQL, SCHEMA_V4_SQL,
    SCHEMA_V5_SQL, SCHEMA_V6_SQL, SCHEMA_V7_SQL, SCHEMA_V8_SQL, SCHEMA_V9_SQL, SCHEMA_V10_SQL,
    SCHEMA_V11_SQL, SCHEMA_V12_SQL, SCHEMA_V13_SQL, SCHEMA_V14_SQL, SCHEMA_V15_SQL, SCHEMA_VERSION,
    Store, database_path,
};

fn team() -> TeamName {
    TeamName::parse("alpha").unwrap()
}

#[test]
fn a_version_15_store_migrates_keeps_every_row_and_takes_an_update() {
    let home = TestHome::new().unwrap();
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
        SCHEMA_V14_SQL,
        SCHEMA_V15_SQL,
    ] {
        conn.execute_batch(step).unwrap();
    }
    conn.pragma_update(None, "application_id", APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", 15).unwrap();
    conn.execute_batch(
        "INSERT INTO team (id, ulid, name, title, state, lead_harness, lead_host, lead_route, created_at)
         VALUES (1, '01J9ZQ0000000000000000TEAM', 'alpha', 'Alpha', 'open', 'claude-code', 'herdr', 'sink',
                 '2026-12-01T00:00:00.000Z');
         INSERT INTO events (ulid, time, type, role, subject, data, writer_version) VALUES
           ('01J9ZQ000000000000000EVT01', '2026-12-01T00:00:01.000Z', 'team.created', NULL, NULL, '{}', '0.46.0');
         INSERT INTO asks (ulid, display_id, text, recommend, blocks, asked_at, state)
         VALUES ('01J9ZQ000000000000000ASK01', 'a001', 'Merge?', 'yes', 'all', '2026-12-01T00:00:02.000Z', 'open');",
    )
    .unwrap();
    drop(conn);

    let mut store = Store::open(home.path(), &team()).unwrap();
    assert_eq!(SCHEMA_VERSION, 16);
    assert_eq!(store.schema_version().unwrap(), 16);
    let (events, asks) = store
        .read(|tx| {
            let events: i64 =
                tx.connection()
                    .query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
            Ok((events, tx.asks()?.all_or_corrupt()?.len()))
        })
        .unwrap();
    assert_eq!((events, asks), (1, 1));

    let at = Timestamp::from_unix_millis(1_797_000_000_000).unwrap();
    let new = NewProgress {
        goal: "ship".to_owned(),
        now: "building".to_owned(),
        changed: "started".to_owned(),
        next: "review".to_owned(),
    };
    assert!(store.write(|tx| tx.save_progress(at, &new)).unwrap());
    let saved = store.read(|tx| tx.progress(9)?.all_or_corrupt()).unwrap();
    assert_eq!(saved.len(), 1);
}
