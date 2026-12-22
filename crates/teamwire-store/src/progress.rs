//! The rows of `progress` (ADR 0072). A save adds a row; no row changes.

use rusqlite::{OptionalExtension as _, Row};
use teamwire_core::{Progress, TeamState, Timestamp};

use crate::error::StoreError;
use crate::tx::{Listing, ReadTx, Tx, col, listing, ts, ulid_col};

/// What a lead writes when it saves an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProgress {
    pub goal: String,
    pub now: String,
    pub changed: String,
    pub next: String,
}

fn read(row: &Row<'_>) -> Result<Progress, String> {
    Ok(Progress {
        ulid: ulid_col(row, 0)?,
        goal: col(row, 1)?,
        now: col(row, 2)?,
        changed: col(row, 3)?,
        next: col(row, 4)?,
        saved_at: ts(row, 5)?,
    })
}

impl ReadTx<'_> {
    /// The newest `limit` updates, newest first. A database from before
    /// version 16, opened read-only, has no such table and so no updates.
    pub fn progress(&self, limit: u32) -> Result<Listing<Progress>, StoreError> {
        let table: Option<i64> = self
            .connection()
            .query_row(
                "SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'progress'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        if table.is_none() {
            return Ok(Listing::default());
        }
        let mut stmt = self.connection().prepare(
            "SELECT ulid, goal, now_text, changed, next_text, saved_at FROM progress
              ORDER BY seq DESC LIMIT ?1",
        )?;
        listing("progress", &mut stmt, [limit], read)
    }

    /// How many member results were recorded after `at`: what an update saved
    /// then cannot know about.
    pub fn results_since(&self, at: Timestamp) -> Result<u32, StoreError> {
        Ok(self.connection().query_row(
            "SELECT count(*) FROM completions WHERE created_at > ?1",
            [at.to_string()],
            |r| r.get(0),
        )?)
    }
}

impl Tx<'_> {
    /// Adds an update. `false`, and nothing written, when the team is not
    /// open.
    pub fn save_progress(&self, at: Timestamp, new: &NewProgress) -> Result<bool, StoreError> {
        if self
            .reader()
            .team()?
            .is_none_or(|t| t.state != TeamState::Open)
        {
            return Ok(false);
        }
        self.connection().execute(
            "INSERT INTO progress (ulid, goal, now_text, changed, next_text, saved_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                self.new_ulid(at).to_string(),
                new.goal,
                new.now,
                new.changed,
                new.next,
                at.to_string(),
            ],
        )?;
        Ok(true)
    }
}
