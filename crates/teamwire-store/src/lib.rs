//! The team's `SQLite` database and the fact store (`facts.db`, ADR 0063):
//! opening each with the required settings, migrating it, and one typed
//! transaction method per operation (listed on `Tx`, `ReadTx`, `FactTx` and
//! `FactReadTx`). It also holds `Ctx`, the handle every service takes.
//!
//! Never: hold a write transaction open during an external call; write
//! outside `Store::write`; create or migrate from a read-only open; read
//! the clock (event methods take `at: Timestamp` from `Clock::now`).
//!
//! Invariants: every write runs inside BEGIN IMMEDIATE and writes its event
//! row in the same transaction, except the bookkeeping writes named on `Tx`;
//! display ids come from `counters`, never from counting rows; each file
//! carries its own `application_id` and is left at its own schema version by
//! a read-write open; a damaged row is reported in a `Listing`, never read as
//! success.

mod archive;
mod ask;
mod completion;
mod ctx;
mod delivery;
mod dialog;
mod error;
mod export;
mod facts;
mod member;
mod message;
mod older;
mod places;
mod progress;
mod received;
mod reopen;
mod restore;
mod standing;
mod store;
mod team;
#[cfg(test)]
mod testkit;
mod tx;
mod verify;
mod watch;

pub use archive::{
    ARCHIVE_DB_FILES, ARCHIVE_DB_NEW, ARCHIVE_OWN_FILES, ARCHIVE_SUMS, ARCHIVE_SUMS_NEXT,
    ArchiveSums, ArchiveTree, archive_tree, check_archive, check_archive_db, check_archive_files,
    read_archive_sums, sha256_hex, slash_path,
};
pub use ask::NewAsk;
pub use completion::{CompletionRecord, NewCompletion, ResultOutcome};
pub use ctx::{Ctx, Party};
pub use delivery::{DeliveryRecord, DeliveryUpdate};
pub use dialog::{AnswerOutcome, DialogRecord, dialogs_from};
pub use error::{NO_DATABASE_HINT, StoreError};
pub use export::{ExportClaim, ExportHolder, ExportMark};
pub use facts::{
    Added, FACTS_APPLICATION_ID, FACTS_SCHEMA_V1_SQL, FACTS_SCHEMA_VERSION, FactEvent, FactReadTx,
    FactStore, FactTx, NewCheck, NewEntry, NewRevision, facts_path,
};
pub use member::NewMember;
pub use message::{InboxEntry, MessageFilter, NewMessage, SentRecord, StoredMessage};
pub use places::{
    TeamDb, archive_name_ok, newest_archive, restore_lock_path, restoring_dir, team_databases,
};
pub use progress::NewProgress;
pub use received::ReceivedMessage;
pub use reopen::RunOptions;
pub use restore::ClosedBranch;
pub use store::{
    APPLICATION_ID, BUSY_TIMEOUT_MS, Store, WRITER_VERSION, database_path, team_names,
    user_key_path,
};
pub use team::{CloseEnd, NewTeam, OpenTeam, TeamRead, TeamRow, open_teams};
pub use tx::{BadRow, Listing, ReadTx, Tx, same_hash, sha256, token_hash};
pub use verify::{NewVerifyRecord, VerifyRow, Waiver};
pub use watch::{Announcement, LeaseOutcome, WatchLease};

/// The schema version this binary writes.
pub const SCHEMA_VERSION: u32 = 16;

/// The DDL of schema version 1.
pub const SCHEMA_V1_SQL: &str = include_str!("schema/v1.sql");

/// The step from schema version 1 to 2: the start time beside each recorded
/// owner pid.
pub const SCHEMA_V2_SQL: &str = include_str!("schema/v2.sql");

/// The step from schema version 2 to 3: senders and recipients in another
/// team. It changes no table; it only moves the version.
pub const SCHEMA_V3_SQL: &str = include_str!("schema/v3.sql");

/// The step from schema version 3 to 4: the `events` table rebuilt with the
/// `delivery.reentered` type in its CHECK list. Every row is kept.
pub const SCHEMA_V4_SQL: &str = include_str!("schema/v4.sql");

/// The step from schema version 4 to 5: `team.afk_budget_ends_at`, set only
/// on an AFK run's team.
pub const SCHEMA_V5_SQL: &str = include_str!("schema/v5.sql");

/// The step from schema version 5 to 6: the `events` table rebuilt with the
/// `member.refused` type in its CHECK list. Every row is kept.
pub const SCHEMA_V6_SQL: &str = include_str!("schema/v6.sql");

/// The step from schema version 6 to 7: the `events` table rebuilt with the
/// `member.handoff` type in its CHECK list. Every row is kept.
pub const SCHEMA_V7_SQL: &str = include_str!("schema/v7.sql");

/// The step from schema version 7 to 8: the `events` table rebuilt with the
/// `delivery.recipient_stopped` type in its CHECK list. Every row is kept.
pub const SCHEMA_V8_SQL: &str = include_str!("schema/v8.sql");

/// The step from schema version 8 to 9: the `members` table rebuilt with the
/// `plan_reviewer` kind in its CHECK list. Every row is kept, and the
/// foreign keys of other tables still name `members`.
pub const SCHEMA_V9_SQL: &str = include_str!("schema/v9.sql");

/// The step from schema version 9 to 10: the `team.refs` column, and the
/// `events` table rebuilt with the `team.refs_added` type in its CHECK list.
/// Every row is kept.
pub const SCHEMA_V10_SQL: &str = include_str!("schema/v10.sql");

/// The DDL that takes version 10 to 11: `events` rebuilt with
/// `member.woken` in its type list (ADR 0043).
pub const SCHEMA_V11_SQL: &str = include_str!("schema/v11.sql");

/// The DDL that takes version 11 to 12: `events` rebuilt with the three
/// permission-dialog types in its type list (ADR 0052).
pub const SCHEMA_V12_SQL: &str = include_str!("schema/v12.sql");

/// The DDL that takes version 12 to 13: `members` rebuilt with the
/// `reconciler` kind in its CHECK list and the `quiet` and `set_label`
/// columns. Every row is kept, and the foreign keys of other tables still
/// name `members`.
pub const SCHEMA_V13_SQL: &str = include_str!("schema/v13.sql");

/// The DDL that takes version 13 to 14: `events` rebuilt with
/// `team.restored` and `member.worktree_readded` in its type list
/// (ADR 0065). Every row is kept.
pub const SCHEMA_V14_SQL: &str = include_str!("schema/v14.sql");

/// The DDL that takes version 14 to 15: the `asks` table, and `events`
/// rebuilt with the three ask types in its type list (ADR 0071).
pub const SCHEMA_V15_SQL: &str = include_str!("schema/v15.sql");

/// The DDL that takes version 15 to 16: the `progress` table (ADR 0072).
pub const SCHEMA_V16_SQL: &str = include_str!("schema/v16.sql");

#[cfg(test)]
mod tests {
    use teamwire_core::{
        CompletionStatus, DeliveryState, EventType, FinalSource, MemberKind, MemberState,
        MessageType, Mode, ReportState, Route,
    };

    const TABLES: [&str; 14] = [
        "asks",
        "progress",
        "team",
        "members",
        "messages",
        "deliveries",
        "completions",
        "verify_records",
        "waivers",
        "watch_lease",
        "announcements",
        "counters",
        "events",
        "metric_export",
    ];

    fn schema() -> rusqlite::Connection {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        // The migration list itself, so a new step cannot be left out here.
        for step in crate::store::MIGRATIONS {
            conn.execute_batch(step).unwrap();
        }
        conn
    }

    fn values<T: Copy>(all: &[T], as_str: fn(T) -> &'static str) -> Vec<&'static str> {
        all.iter().map(|v| as_str(*v)).collect()
    }

    #[test]
    fn ddl_creates_every_table() {
        let conn = schema();
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
            )
            .unwrap();
        let mut found: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        found.sort();
        let mut expected: Vec<String> = TABLES.iter().map(|t| (*t).to_owned()).collect();
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn ddl_has_the_integrity_indexes() {
        let conn = schema();
        for index in [
            "messages_sender_key",
            "messages_sender_seq",
            "messages_display",
            "completions_role_n",
        ] {
            let unique: i64 = conn
                .query_row(
                    "SELECT \"unique\" FROM pragma_index_list(?1) WHERE name = ?2",
                    [index.split('_').next().unwrap(), index],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(unique, 1, "{index}");
        }
    }

    fn check_column(conn: &rusqlite::Connection, table: &str, column: &str, good: &[&str]) {
        // Each statement runs inside a savepoint that is rolled back, so the
        // rows other columns need are present and nothing stays behind.
        let insert = |value: &str| -> rusqlite::Result<usize> {
            conn.execute_batch("SAVEPOINT probe")?;
            let result = insert_row(conn, table, column, value);
            conn.execute_batch("ROLLBACK TO probe; RELEASE probe")?;
            result
        };
        for value in good {
            let result = insert(value);
            assert!(
                result.is_ok(),
                "{table}.{column} refused {value}: {result:?}"
            );
        }
        assert!(
            insert("no_such_value").is_err(),
            "{table}.{column} took a bad value"
        );
    }

    fn insert_row(
        conn: &rusqlite::Connection,
        table: &str,
        column: &str,
        value: &str,
    ) -> rusqlite::Result<usize> {
        let member = |role: &str, kind: &str, mode: &str, state: &str| {
            conn.execute(
                "INSERT INTO members (role, title, kind, mode, harness, host, cwd, deadline_s, state, generation, gen_started_at)
                 VALUES (?1, 't', ?2, ?3, 'claude-code', 'herdr', '/x', 1800, ?4, 1, 't0')",
                [role, kind, mode, state],
            )
        };
        let message = |ulid: &str, kind: &str| {
            conn.execute(
                "INSERT INTO messages (ulid, display_id, sender, seq, type, body, body_sha256, created_at)
                 VALUES (?1, ?1, 'lead', 1, ?2, 'b', zeroblob(32), 't0')",
                [ulid, kind],
            )
        };
        match (table, column) {
            ("members", "kind") => member("a", value, "pane", "started"),
            ("members", "mode") => member("a", "reviewer", value, "started"),
            ("members", "state") => member("a", "reviewer", "pane", value),
            ("messages", "type") => message("m1", value),
            ("deliveries", column) => {
                message("m1", "note")?;
                let (state, route) = if column == "state" { (value, "inbox") } else { ("pending", value) };
                conn.execute(
                    "INSERT INTO deliveries (message_ulid, recipient, state, route) VALUES ('m1', 'a', ?1, ?2)",
                    [state, route],
                )
            }
            ("completions", column) => {
                member("a", "reviewer", "pane", "started")?;
                let mut v = ["done", "none", "pending", "inbox"];
                let slot = ["status", "final_source", "report_state", "route"]
                    .iter()
                    .position(|c| *c == column)
                    .unwrap();
                if let Some(field) = v.get_mut(slot) {
                    *field = value;
                }
                conn.execute(
                    "INSERT INTO completions (ulid, role, generation, n, status, summary, final_source, report_state, route, created_at)
                     VALUES ('c1', 'a', 1, 1, ?1, 's', ?2, ?3, ?4, 't0')",
                    v,
                )
            }
            ("events", "type") => conn.execute(
                "INSERT INTO events (ulid, time, type, writer_version) VALUES ('e1', 't0', ?1, '0.0.0')",
                [value],
            ),
            _ => Err(rusqlite::Error::InvalidColumnName(format!("{table}.{column}"))),
        }
    }

    #[test]
    fn enum_columns_take_exactly_the_core_values() {
        let conn = schema();
        check_column(
            &conn,
            "members",
            "kind",
            &values(MemberKind::ALL, MemberKind::as_str),
        );
        check_column(&conn, "members", "mode", &values(Mode::ALL, Mode::as_str));
        check_column(
            &conn,
            "members",
            "state",
            &values(MemberState::ALL, MemberState::as_str),
        );
        check_column(
            &conn,
            "messages",
            "type",
            &values(MessageType::ALL, MessageType::as_str),
        );
        check_column(
            &conn,
            "deliveries",
            "state",
            &values(DeliveryState::ALL, DeliveryState::as_str),
        );
        check_column(
            &conn,
            "deliveries",
            "route",
            &values(Route::ALL, Route::as_str),
        );
        check_column(
            &conn,
            "completions",
            "status",
            &values(CompletionStatus::ALL, CompletionStatus::as_str),
        );
        check_column(
            &conn,
            "completions",
            "final_source",
            &values(FinalSource::ALL, FinalSource::as_str),
        );
        check_column(
            &conn,
            "completions",
            "report_state",
            &values(ReportState::ALL, ReportState::as_str),
        );
        check_column(
            &conn,
            "completions",
            "route",
            &values(Route::ALL, Route::as_str),
        );
        check_column(
            &conn,
            "events",
            "type",
            &values(EventType::ALL, EventType::as_str),
        );
    }

    #[test]
    fn delivery_needs_its_message() {
        let conn = schema();
        let orphan = conn.execute(
            "INSERT INTO deliveries (message_ulid, recipient, state) VALUES ('nope', 'a', 'pending')",
            [],
        );
        assert!(orphan.is_err());
    }
}
