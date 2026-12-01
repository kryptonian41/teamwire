//! What a viewer sees (ADR 0063 decision 6). The CLI with a member identity,
//! the member's tool, launch's pointer line and the planning warnings all
//! call `view`, so a quiet reader gets the same answer everywhere.

use super::rules::{Class, Seat, class};
use super::{AuthorKind, Entry, Scope, State};
use crate::timestamp::Timestamp;

/// The entry as `seat` may see it, or `None` when it may not see it.
///
/// The user and the lead see everything; purged text is already empty in
/// the store. A non-quiet member and a closer see every entry but another
/// team's `team` entries. A quiet member other than the closer sees only an
/// `active` entry whose first revision came from the user, the lead, or
/// before its team was created; of it, only such revisions, and only checks
/// run by the user, the lead or before that time. So a teammate's entry
/// stays hidden even after the lead revises it.
pub fn view(seat: &Seat<'_>, entry: &Entry) -> Option<Entry> {
    let Seat::Member {
        member,
        team,
        team_created_at,
    } = seat
    else {
        return Some(entry.clone());
    };
    if entry.scope == Scope::Team && entry.team_ulid.as_ref() != Some(*team) {
        return None;
    }
    if class(member) != Class::Quiet {
        return Some(entry.clone());
    }
    if entry.state != State::Active {
        return None;
    }
    let allowed =
        |kind: AuthorKind, at: Timestamp| kind != AuthorKind::Member || at < *team_created_at;
    let first = entry.first()?;
    if !allowed(first.author_kind, first.written_at) {
        return None;
    }
    let mut seen = entry.clone();
    seen.revisions
        .retain(|r| allowed(r.author_kind, r.written_at));
    seen.checks.retain(|c| allowed(c.run_by_kind, c.at));
    Some(seen)
}
