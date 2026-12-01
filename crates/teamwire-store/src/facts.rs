//! The fact store, `$TEAMWIRE_HOME/facts/facts.db` (ADR 0063): one file for
//! every team, opened by the team store's code with its own
//! `application_id` and migration list. `FactTx` holds the writes and
//! `FactReadTx` the reads; each write writes its event row in the same
//! transaction. It has no `store.error` row: a failure goes back to the
//! caller.

mod moves;
mod read;
mod write;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use rusqlite::OpenFlags;

use crate::error::StoreError;
use crate::store::{Schema, Store};

pub use read::{FactEvent, FactReadTx};
pub use write::{Added, FactTx, NewCheck, NewEntry, NewRevision};

/// `PRAGMA application_id` of the fact store: the ASCII bytes `TWFT`.
pub const FACTS_APPLICATION_ID: i32 = 0x5457_4654;

/// The DDL of the fact store's version 1.
pub const FACTS_SCHEMA_V1_SQL: &str = include_str!("facts/schema_v1.sql");

/// The fact store's schema version this binary writes.
pub const FACTS_SCHEMA_VERSION: u32 = 1;

const FACTS_MIGRATIONS: [&str; FACTS_SCHEMA_VERSION as usize] = [FACTS_SCHEMA_V1_SQL];

static FACTS_SCHEMA: Schema = Schema {
    application_id: FACTS_APPLICATION_ID,
    migrations: &FACTS_MIGRATIONS,
    older_columns: false,
    secure_delete: true,
};

/// The fact store's file: `<home>/facts/facts.db`.
pub fn facts_path(home: &Path) -> PathBuf {
    home.join("facts").join("facts.db")
}

/// The open fact store. Like a team's `Store`, one connection, never kept
/// across calls.
#[derive(Debug)]
pub struct FactStore {
    db: Store,
}

impl FactStore {
    /// Opens the store for writing, creating its folder and file on the
    /// first write, and migrates it forward. A newer file is refused with
    /// `SchemaNewer`.
    pub fn open(home: &Path) -> Result<Self, StoreError> {
        let path = facts_path(home);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        Store::open_read_write(&path, OpenFlags::SQLITE_OPEN_CREATE, &FACTS_SCHEMA)
            .map(|db| Self { db })
    }

    /// Opens an existing store for writing; `Ok(None)` when there is no
    /// file. Close uses it, because it must never create one.
    pub fn open_existing(home: &Path) -> Result<Option<Self>, StoreError> {
        let path = facts_path(home);
        if !path.is_file() {
            return Ok(None);
        }
        Store::open_read_write(&path, OpenFlags::empty(), &FACTS_SCHEMA).map(|db| Some(Self { db }))
    }

    /// Opens the store to read: `Ok(None)` when there is no file, and
    /// nothing on disk changes either way (WAT-11).
    pub fn open_read_only(home: &Path) -> Result<Option<Self>, StoreError> {
        let path = facts_path(home);
        if !path.is_file() {
            return Ok(None);
        }
        Store::open_read_only_with(&path, &FACTS_SCHEMA).map(|db| Some(Self { db }))
    }

    /// Runs `f` inside BEGIN IMMEDIATE; commits on Ok, rolls back on Err.
    /// After a write that purged an entry, the `-wal` file is checkpointed
    /// and emptied, so the purged text is left in neither file (FCT-8).
    pub fn write<T>(
        &mut self,
        f: impl FnOnce(&FactTx<'_>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let purged = Cell::new(false);
        let out = self
            .db
            .write(|tx| f(&FactTx::new(tx.connection(), tx.writer_version(), &purged)))?;
        if purged.get() {
            self.db.checkpoint_truncate()?;
        }
        Ok(out)
    }

    /// Runs `f` inside one read transaction.
    pub fn read<T>(
        &self,
        f: impl FnOnce(&FactReadTx<'_>) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.db.read(|tx| f(&FactReadTx::new(tx.connection())))
    }

    /// Every entry, whole, in one read transaction.
    pub fn entries(&self) -> Result<crate::Listing<teamwire_core::fact::Entry>, StoreError> {
        self.db
            .read(|tx| FactReadTx::new(tx.connection()).entries())
    }

    /// `PRAGMA user_version`.
    pub fn schema_version(&self) -> Result<u32, StoreError> {
        self.db.schema_version()
    }

    /// `PRAGMA quick_check`: `ok`, or the problems it found.
    pub fn quick_check(&self) -> Result<String, StoreError> {
        self.db.quick_check()
    }

    /// Sets the version recorded in each event's `writer_version`.
    #[must_use]
    pub fn with_writer_version(self, version: impl Into<String>) -> Self {
        Self {
            db: self.db.with_writer_version(version),
        }
    }
}
