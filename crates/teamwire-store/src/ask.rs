//! The rows of `asks` (ADR 0071). Each write checks the team and the ask's
//! state inside its own transaction and records its event there. The event
//! names the ask and never copies its texts or a session id.

use rusqlite::Row;
use serde_json::json;
use teamwire_core::{
    AnsweredBy, Ask, AskState, DisplayId, EventType, SessionId, TeamState, Timestamp,
};

use crate::error::StoreError;
use crate::tx::{Listing, ReadTx, Tx, col, listing, one, parsed, parsed_opt, ts, ts_opt, ulid_col};

const COLUMNS: &str = "ulid, display_id, text, recommend, blocks, link, asked_at, state, answer, \
                       closed_at, answered_by, answer_session";

/// What a lead writes when it asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAsk {
    pub text: String,
    pub recommend: String,
    pub blocks: String,
    pub link: Option<String>,
}

fn read(row: &Row<'_>) -> Result<Ask, String> {
    Ok(Ask {
        ulid: ulid_col(row, 0)?,
        display_id: parsed(row, 1, "display id", DisplayId::parse)?,
        text: col(row, 2)?,
        recommend: col(row, 3)?,
        blocks: col(row, 4)?,
        link: col(row, 5)?,
        asked_at: ts(row, 6)?,
        state: parsed(row, 7, "state", AskState::parse)?,
        answer: col(row, 8)?,
        closed_at: ts_opt(row, 9)?,
        answered_by: parsed_opt(row, 10, "answered_by", AnsweredBy::parse)?,
        answer_session: parsed_opt(row, 11, "session id", SessionId::parse)?,
    })
}

impl ReadTx<'_> {
    /// Every ask, oldest first. A database from before version 15, opened
    /// read-only, has no such table and so no asks.
    pub fn asks(&self) -> Result<Listing<Ask>, StoreError> {
        let present: bool = self.connection().query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'asks')",
            [],
            |r| r.get(0),
        )?;
        if !present {
            return Ok(Listing::default());
        }
        let mut stmt = self
            .connection()
            .prepare(&format!("SELECT {COLUMNS} FROM asks ORDER BY rowid"))?;
        listing("asks", &mut stmt, [], read)
    }

    pub fn ask(&self, id: &DisplayId) -> Result<Option<Ask>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare(&format!("SELECT {COLUMNS} FROM asks WHERE display_id = ?1"))?;
        one(listing("asks", &mut stmt, [id.as_str()], read)?)
    }
}

impl Tx<'_> {
    /// Stores an open ask. An open ask with the same text is returned as it
    /// is, so a lead that repeats the command asks once. `None` when the team
    /// is not open.
    pub fn open_ask(&self, at: Timestamp, new: &NewAsk) -> Result<Option<Ask>, StoreError> {
        let reader = self.reader();
        if reader.team()?.is_none_or(|t| t.state != TeamState::Open) {
            return Ok(None);
        }
        let same = reader
            .asks()?
            .items
            .into_iter()
            .find(|a| a.state == AskState::Open && a.text == new.text);
        if same.is_some() {
            return Ok(same);
        }
        let n = self.next_counter("ask_id")?;
        let display_id = DisplayId::ask(n)
            .ok_or_else(|| StoreError::Constraint(format!("ask id {n} is out of range")))?;
        let ulid = self.new_ulid(at);
        self.connection().execute(
            "INSERT INTO asks (ulid, display_id, text, recommend, blocks, link, asked_at, state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'open')",
            rusqlite::params![
                ulid.to_string(),
                display_id.as_str(),
                new.text,
                new.recommend,
                new.blocks,
                new.link,
                at.to_string(),
            ],
        )?;
        let data = json!({ "ask": display_id.as_str() });
        self.record_event(at, EventType::AskOpened, None, Some(&ulid), &data)?;
        reader.ask(&display_id)
    }

    /// Stores the user's answer. An ask or a team that is not open is a
    /// constraint error, which rolls back whatever else the transaction wrote.
    pub fn answer_ask(
        &self,
        at: Timestamp,
        id: &DisplayId,
        answer: &str,
        by: AnsweredBy,
        session: Option<&SessionId>,
    ) -> Result<(), StoreError> {
        self.team_is_open(id)?;
        let changed = self.connection().execute(
            "UPDATE asks SET state = 'answered', answer = ?2, closed_at = ?3, answered_by = ?4,
                             answer_session = ?5
              WHERE display_id = ?1 AND state = 'open'",
            rusqlite::params![
                id.as_str(),
                answer,
                at.to_string(),
                by.as_str(),
                session.map(SessionId::as_str),
            ],
        )?;
        self.closed(at, id, changed, EventType::AskAnswered, Some(by))
    }

    /// Closes an ask without an answer, with the lead's reason.
    pub fn withdraw_ask(
        &self,
        at: Timestamp,
        id: &DisplayId,
        reason: &str,
    ) -> Result<(), StoreError> {
        self.team_is_open(id)?;
        let changed = self.connection().execute(
            "UPDATE asks SET state = 'withdrawn', answer = ?2, closed_at = ?3
              WHERE display_id = ?1 AND state = 'open'",
            rusqlite::params![id.as_str(), reason, at.to_string()],
        )?;
        self.closed(at, id, changed, EventType::AskWithdrawn, None)
    }

    /// A team that is closing or closed keeps its asks as the archive has them.
    fn team_is_open(&self, id: &DisplayId) -> Result<(), StoreError> {
        match self.reader().team()? {
            Some(t) if t.state == TeamState::Open => Ok(()),
            _ => Err(StoreError::Constraint(format!(
                "ask {id} belongs to a team that is not open"
            ))),
        }
    }

    fn closed(
        &self,
        at: Timestamp,
        id: &DisplayId,
        changed: usize,
        kind: EventType,
        by: Option<AnsweredBy>,
    ) -> Result<(), StoreError> {
        let ask = self.reader().ask(id)?;
        let (1, Some(ask)) = (changed, ask) else {
            return Err(StoreError::Constraint(format!("ask {id} is not open")));
        };
        let data = json!({ "ask": id.as_str(), "by": by.map(AnsweredBy::as_str) });
        self.record_event(at, kind, None, Some(&ask.ulid), &data)?;
        Ok(())
    }
}
