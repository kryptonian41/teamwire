//! The fact store, `facts.db` (ADR 0063): opening, its schema, and that
//! every write writes its event and nothing else.
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`FactReadTx::events` as a path does not infer the transaction's lifetime for `FactStore::read`"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use std::collections::BTreeMap;

use rusqlite::Connection;
use teamwire_core::fact::{Anchor, FactEventType, FactEvidence, Grade, Kind, Scope, State};
use teamwire_core::{Actor, Role, Timestamp, Ulid};
use teamwire_fakes::TestHome;
use teamwire_store::{
    Added, FACTS_APPLICATION_ID, FACTS_SCHEMA_V1_SQL, FACTS_SCHEMA_VERSION, FactStore, NewCheck,
    NewEntry, NewRevision, StoreError, facts_path,
};

fn at(secs: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_790_000_000_000 + secs * 1000).unwrap()
}

fn revision(text: &str, author: Actor) -> NewRevision {
    NewRevision {
        text: text.to_owned(),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the user said so".to_owned()),
            ..FactEvidence::default()
        },
        recheck: Some("true".to_owned()),
        author,
        author_team_ulid: None,
        author_generation: None,
        anchors: vec![Anchor {
            path: "src/lib.rs".to_owned(),
            blob: "abc".to_owned(),
            commit: "def".to_owned(),
        }],
    }
}

fn entry(text: &str, key: Option<&str>) -> NewEntry {
    NewEntry {
        kind: Kind::Fact,
        scope: Scope::Repository,
        repo_key: Some("/r/.git".to_owned()),
        repo_root: Some("/r".into()),
        team_ulid: None,
        team_name: None,
        refs: Vec::new(),
        state: State::Active,
        client_key: key.map(str::to_owned),
        revision: revision(text, Actor::User),
    }
}

fn kinds(store: &FactStore) -> Vec<FactEventType> {
    store
        .read(|tx| tx.events())
        .unwrap()
        .into_iter()
        .map(|e| e.kind)
        .collect()
}

#[test]
fn a_fresh_store_has_its_own_id_and_version() {
    let home = TestHome::new().unwrap();
    let store = FactStore::open(home.path()).unwrap();
    assert_eq!(store.schema_version().unwrap(), FACTS_SCHEMA_VERSION);
    drop(store);
    let conn = Connection::open(facts_path(home.path())).unwrap();
    let app: i32 = conn
        .query_row("PRAGMA application_id", [], |r| r.get(0))
        .unwrap();
    assert_eq!(app, FACTS_APPLICATION_ID);
    assert_eq!(app, 0x5457_4654);
}

#[test]
fn a_read_only_open_of_a_missing_store_creates_nothing() {
    let home = TestHome::new().unwrap();
    assert!(FactStore::open_read_only(home.path()).unwrap().is_none());
    assert!(FactStore::open_existing(home.path()).unwrap().is_none());
    assert!(!home.path().join("facts").exists());
}

#[test]
fn a_newer_store_is_refused_by_every_open() {
    let home = TestHome::new().unwrap();
    drop(FactStore::open(home.path()).unwrap());
    let conn = Connection::open(facts_path(home.path())).unwrap();
    conn.pragma_update(None, "user_version", FACTS_SCHEMA_VERSION + 1)
        .unwrap();
    drop(conn);
    let newer = StoreError::SchemaNewer {
        db: FACTS_SCHEMA_VERSION + 1,
        binary: FACTS_SCHEMA_VERSION,
    };
    assert_eq!(FactStore::open(home.path()).unwrap_err(), newer);
    assert_eq!(FactStore::open_read_only(home.path()).unwrap_err(), newer);
}

#[test]
fn a_file_with_the_team_stores_id_is_not_a_fact_store() {
    let home = TestHome::new().unwrap();
    std::fs::create_dir_all(home.path().join("facts")).unwrap();
    let conn = Connection::open(facts_path(home.path())).unwrap();
    conn.execute_batch("CREATE TABLE team (ulid TEXT PRIMARY KEY);")
        .unwrap();
    conn.pragma_update(None, "application_id", teamwire_store::APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    drop(conn);
    assert_eq!(
        FactStore::open_read_only(home.path()).unwrap_err(),
        StoreError::NotTeamwire
    );
}

#[test]
fn the_event_type_list_is_the_schema_check_list() {
    let check = FACTS_SCHEMA_V1_SQL
        .split("CREATE TABLE events")
        .nth(1)
        .and_then(|t| t.split("type IN (").nth(1))
        .and_then(|t| t.split("))").next())
        .unwrap();
    let listed: Vec<&str> = check
        .split(',')
        .map(|t| t.trim().trim_matches('\''))
        .collect();
    let all: Vec<&str> = FactEventType::ALL.iter().map(|t| t.as_str()).collect();
    assert_eq!(listed, all);
}

#[test]
fn every_write_writes_its_event() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let api = Actor::Member(Role::parse("api").unwrap());
    let first = store
        .write(|tx| tx.add_entry(at(1), &entry("one", None)))
        .unwrap();
    let mut proposed = entry("two", None);
    proposed.state = State::Proposed;
    let second = store.write(|tx| tx.add_entry(at(2), &proposed)).unwrap();
    let mut third_entry = entry("three", None);
    third_entry.state = State::Proposed;
    let third = store.write(|tx| tx.add_entry(at(3), &third_entry)).unwrap();
    assert_eq!(kinds(&store), [FactEventType::EntryAdded; 3]);

    let n = store
        .write(|tx| tx.revise(at(4), first.ulid(), &revision("one, again", Actor::Lead)))
        .unwrap();
    assert_eq!(n, 2);
    store
        .write(|tx| tx.accept(at(5), second.ulid(), &Actor::Lead))
        .unwrap();
    store
        .write(|tx| tx.reject(at(6), third.ulid(), "wrong", &Actor::User))
        .unwrap();
    store
        .write(|tx| {
            tx.add_check(
                at(7),
                &NewCheck {
                    entry: *first.ulid(),
                    n: 2,
                    commit_sha: Some("def".to_owned()),
                    exit_code: 0,
                    seconds: 1,
                    output: "ok".to_owned(),
                    anchor_blobs: BTreeMap::from([("src/lib.rs".to_owned(), "abc".to_owned())]),
                    run_by: api.clone(),
                    run_by_team_ulid: None,
                },
            )
        })
        .unwrap();
    store
        .write(|tx| tx.retire(at(8), second.ulid(), "replaced", Some("f001"), &Actor::User))
        .unwrap();
    store
        .write(|tx| tx.purge(at(9), first.ulid(), "a secret", &Actor::User))
        .unwrap();
    assert_eq!(
        kinds(&store),
        [
            FactEventType::EntryAdded,
            FactEventType::EntryAdded,
            FactEventType::EntryAdded,
            FactEventType::EntryRevised,
            FactEventType::EntryAccepted,
            FactEventType::EntryRejected,
            FactEventType::EntryChecked,
            FactEventType::EntryRetired,
            FactEventType::EntryPurged,
        ]
    );
    let checked = store.read(|tx| tx.events()).unwrap();
    let check_event = checked
        .iter()
        .find(|e| e.kind == FactEventType::EntryChecked)
        .unwrap();
    assert_eq!(check_event.role, Some(Role::parse("api").unwrap()));
    assert_eq!(
        check_event.data.get("actor"),
        Some(&serde_json::json!("member"))
    );

    let entries = store.read(|tx| tx.entries()).unwrap();
    assert!(entries.bad.is_empty(), "{:?}", entries.bad);
    let states: Vec<State> = entries.items.iter().map(|e| e.state).collect();
    assert_eq!(states, [State::Purged, State::Retired, State::Rejected]);
    let second_read = entries
        .items
        .iter()
        .find(|e| e.display_id == "f002")
        .unwrap();
    assert_eq!(second_read.replaced_by.as_deref(), Some("f001"));
    assert_eq!(second_read.retired_reason.as_deref(), Some("replaced"));
}

#[test]
fn a_refused_write_stores_only_its_event() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let rev = Actor::Member(Role::parse("rev").unwrap());
    store
        .write(|tx| tx.record_refused(at(1), &rev, "add", "refused.fact_quiet", None))
        .unwrap();
    assert_eq!(kinds(&store), [FactEventType::EntryRefused]);
    let events = store.read(|tx| tx.events()).unwrap();
    let event = events.first().unwrap();
    assert_eq!(
        event.data.get("code"),
        Some(&serde_json::json!("refused.fact_quiet"))
    );
    assert_eq!(event.data.get("op"), Some(&serde_json::json!("add")));
    assert_eq!(event.data.get("actor"), Some(&serde_json::json!("member")));
    assert!(store.read(|tx| tx.entries()).unwrap().items.is_empty());
    assert_eq!(store.read(|tx| tx.counter("entries")).unwrap(), 0);
}

#[test]
fn display_ids_come_from_the_counter_not_from_counting_rows() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let a = store
        .write(|tx| tx.add_entry(at(1), &entry("a", None)))
        .unwrap();
    let b = store
        .write(|tx| tx.add_entry(at(2), &entry("b", None)))
        .unwrap();
    assert_eq!((a.display_id(), b.display_id()), ("f001", "f002"));
    store
        .write(|tx| {
            tx.reader()
                .connection()
                .execute("UPDATE counters SET value = 41 WHERE name = 'entries'", [])?;
            Ok(())
        })
        .unwrap();
    let c = store
        .write(|tx| tx.add_entry(at(3), &entry("c", None)))
        .unwrap();
    assert_eq!(c.display_id(), "f042");
}

#[test]
fn a_second_add_with_the_same_key_by_the_same_author_writes_nothing() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let first = store
        .write(|tx| tx.add_entry(at(1), &entry("a", Some("memwire:1"))))
        .unwrap();
    let again = store
        .write(|tx| tx.add_entry(at(2), &entry("b", Some("memwire:1"))))
        .unwrap();
    assert!(matches!(first, Added::New { .. }));
    assert_eq!(
        again,
        Added::Existing {
            ulid: *first.ulid(),
            display_id: "f001".to_owned()
        }
    );
    let mut by_lead = entry("c", Some("memwire:1"));
    by_lead.revision.author = Actor::Lead;
    let lead = store.write(|tx| tx.add_entry(at(3), &by_lead)).unwrap();
    assert!(matches!(lead, Added::New { .. }));
    assert_eq!(kinds(&store), [FactEventType::EntryAdded; 2]);
    // A key is unique per author kind, role and, for a member, team.
    let member = |role: &str, team: u128| {
        let mut new = entry("d", Some("memwire:1"));
        new.revision.author = Actor::Member(Role::parse(role).unwrap());
        new.revision.author_team_ulid = Some(Ulid::from_parts(at(0), team));
        new
    };
    let api_a = store
        .write(|tx| tx.add_entry(at(4), &member("api", 1)))
        .unwrap();
    let web_a = store
        .write(|tx| tx.add_entry(at(5), &member("web", 1)))
        .unwrap();
    let api_b = store
        .write(|tx| tx.add_entry(at(6), &member("api", 2)))
        .unwrap();
    let api_a_again = store
        .write(|tx| tx.add_entry(at(7), &member("api", 1)))
        .unwrap();
    assert!(matches!(api_a, Added::New { .. }));
    assert!(matches!(web_a, Added::New { .. }), "{web_a:?}");
    assert!(matches!(api_b, Added::New { .. }), "{api_b:?}");
    assert_eq!(api_a_again.ulid(), api_a.ulid());
}

#[test]
fn a_purge_leaves_no_copy_of_the_text_in_the_file() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let mut new = entry("the token is hunter2", None);
    new.revision.evidence.source = Some("hunter2 in the env".to_owned());
    new.revision.recheck = Some("echo hunter2".to_owned());
    let added = store.write(|tx| tx.add_entry(at(1), &new)).unwrap();
    store
        .write(|tx| {
            tx.add_check(
                at(2),
                &NewCheck {
                    entry: *added.ulid(),
                    n: 1,
                    commit_sha: None,
                    exit_code: 0,
                    seconds: 0,
                    output: "hunter2".to_owned(),
                    anchor_blobs: BTreeMap::new(),
                    run_by: Actor::User,
                    run_by_team_ulid: None,
                },
            )
        })
        .unwrap();
    store
        .write(|tx| tx.purge(at(3), added.ulid(), "a secret", &Actor::User))
        .unwrap();
    let purged = store.read(|tx| tx.entry("f001")).unwrap().unwrap();
    assert_eq!(purged.state, State::Purged);
    let purge = purged.purge.as_ref().unwrap();
    assert_eq!(purge.reason, "a secret");
    assert_eq!(purge.at, at(3));
    drop(store);

    let conn = Connection::open(facts_path(home.path())).unwrap();
    let rows: i64 = conn
        .query_row(
            "SELECT (SELECT count(*) FROM revisions WHERE text || evidence || coalesce(recheck, '') LIKE '%hunter2%')
                  + (SELECT count(*) FROM checks WHERE output LIKE '%hunter2%')
                  + (SELECT count(*) FROM events WHERE data LIKE '%hunter2%')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0, "a row still holds the secret");
}

#[test]
fn a_check_of_a_purged_entry_is_refused() {
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let added = store
        .write(|tx| tx.add_entry(at(1), &entry("x", None)))
        .unwrap();
    store
        .write(|tx| tx.purge(at(2), added.ulid(), "a secret", &Actor::User))
        .unwrap();
    let late = NewCheck {
        entry: *added.ulid(),
        n: 1,
        commit_sha: None,
        exit_code: 0,
        seconds: 0,
        output: "late output".to_owned(),
        anchor_blobs: BTreeMap::new(),
        run_by: Actor::User,
        run_by_team_ulid: None,
    };
    let refused = store.write(|tx| tx.add_check(at(3), &late));
    assert!(
        matches!(refused, Err(StoreError::Constraint(_))),
        "{refused:?}"
    );
    let checks = store.read(|tx| tx.entry("f001")).unwrap().unwrap().checks;
    assert!(checks.is_empty());
}

/// Whether the file at `path`, if any, holds `marker` anywhere in its bytes.
fn file_holds(path: &std::path::Path, marker: &str) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    bytes.windows(marker.len()).any(|w| w == marker.as_bytes())
}

#[test]
fn a_purge_leaves_no_byte_of_the_text_in_the_database_or_its_log() {
    // SQLite keeps a removed row's bytes in the page's free space unless
    // secure_delete is on, and keeps the old page in the -wal file until a
    // checkpoint. A long text makes sure the leftover space would hold it.
    let marker = "LEAKED-SECRET-hunter2";
    let text = format!("{marker} {}", "x".repeat(130));
    let home = TestHome::new().unwrap();
    let mut store = FactStore::open(home.path()).unwrap();
    let mut new = entry(&text, None);
    new.revision.recheck = Some(format!("echo {marker}"));
    let added = store.write(|tx| tx.add_entry(at(1), &new)).unwrap();
    store
        .write(|tx| tx.purge(at(2), added.ulid(), "a secret", &Actor::User))
        .unwrap();
    let db = facts_path(home.path());
    let wal = db.with_file_name("facts.db-wal");
    assert!(!file_holds(&wal, marker), "the -wal file holds the secret");
    assert!(!file_holds(&db, marker), "facts.db holds the secret");
    drop(store);
    assert!(
        !file_holds(&db, marker),
        "facts.db holds the secret after close"
    );
}
