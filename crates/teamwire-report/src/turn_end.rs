//! Route A of ADR 0007: what the member's Stop hook does when a turn ends.

use std::time::Duration;

use serde_json::json;
use teamwire_core::harness::WatchStart;
use teamwire_core::{
    HarnessId, LeadRoute, Member, MemberState, Registry, ReportState, Role, Route, TeamName,
    TurnEnd, TurnEndReply, one_line,
};
use teamwire_deliver::{
    DeliveryOutcome, WatchText, deliver_line, deliver_line_within, result_line,
    watch_lease_is_dead, watch_text,
};
use teamwire_store::{CompletionRecord, Ctx, Party, ResultOutcome, StoreError};

use crate::final_message;
use crate::note::{FIX_THEN_STOP, READ_THEN_STOP, gap_note, unread_note};
use crate::paths::{report_file, team_dir};
use crate::reminder::{mark_stopped, unread};
use crate::reprompt_hold::{Corrective, owed};
use crate::result_file::{MISSING_FROM_HARNESS, Rendered, write_current};

/// The cap on a result line that ends with the no-watch note: the 1000
/// characters `result_line` allows, and room for the note after them.
const NOTE_LINE_CHARS: usize = 1200;

/// The pause between two tries of a claim that failed. A busy store has
/// already waited its own busy timeout before it fails.
const CLAIM_PAUSE: Duration = Duration::from_millis(500);

/// The most claim tries in one hook, so the retries end even on a clock
/// that stands still. Eight busy timeouts of 5 s fill the 40 s budget.
const CLAIM_TRIES: u32 = 8;

/// The name a hook run gives its events (`docs/metrics.md` section 5). The
/// harness that existed before this name was derived keeps its own.
fn hook_name(harness: &HarnessId) -> String {
    match harness.as_str() {
        "claude-code" => "claude-stop".to_owned(),
        other => format!("{other}-stop"),
    }
}

/// Route A of ADR 0007: hold once for gaps or unread messages, else write
/// the result and deliver it.
///
/// Never fails: every problem is logged and the turn ends normally. A failed
/// write still leaves its `store.error` row. A failed hold write still
/// holds, a failed final-message write is skipped, and a failed claim is
/// tried again inside the hook budget, so a busy store at the last turn end
/// does not leave the result `pending`. Nothing is typed without a claim.
pub fn on_turn_end(ctx: &mut Ctx<'_>, me: &Role, t: &TurnEnd) -> TurnEndReply {
    let started = ctx.clock.monotonic();
    let reply = match run(ctx, me, t, started) {
        Ok(reply) => reply,
        Err(e) => {
            tracing::warn!(error = %e, role = %me, "the turn-end hook could not finish");
            TurnEndReply::Continue
        }
    };
    ctx.store.record_failure(ctx.clock.now(), "turn_end");
    reply
}

/// The member's harness reads its own session file (pi). A harness
/// that gives no reading leaves the transcript the hook was handed to the
/// Claude Code reader here, which finds nothing in another harness's file.
fn session_usage(ctx: &Ctx<'_>, member: &Member, t: &TurnEnd) -> Option<serde_json::Value> {
    ctx.registry
        .harness(&member.harness)
        .ok()
        .and_then(|h| {
            h.session_usage(&t.session, t.transcript.as_deref())
                .ok()
                .flatten()
        })
        .and_then(|usage| serde_json::to_value(usage).ok())
        .or_else(|| {
            t.transcript
                .as_deref()
                .and_then(crate::usage::session_usage)
        })
}

/// `started + budget`, or `None` when that is beyond what an `Instant` can
/// hold: adding would panic, and a hook must always exit 0.
fn deadline_after(started: std::time::Instant, budget: Duration) -> Option<std::time::Instant> {
    started.checked_add(budget)
}

fn hook_data(ctx: &Ctx<'_>, member: &Member, started: std::time::Instant) -> serde_json::Value {
    json!({ "hook": hook_name(&member.harness), "hook_ms": hook_ms(ctx, started) })
}

fn hook_ms(ctx: &Ctx<'_>, started: std::time::Instant) -> u64 {
    let ms = ctx
        .clock
        .monotonic()
        .saturating_duration_since(started)
        .as_millis();
    u64::try_from(ms).unwrap_or(u64::MAX)
}

fn run(
    ctx: &mut Ctx<'_>,
    me: &Role,
    t: &TurnEnd,
    started: std::time::Instant,
) -> Result<TurnEndReply, StoreError> {
    // A subagent's stop is not the member's turn ending (REP-10).
    if t.subagent {
        return Ok(TurnEndReply::Continue);
    }
    // The member is matched by session id and team identity together
    // (REP-11): the store is this team's, and the session must be the recorded one.
    let Some(member) = ctx
        .store
        .read(|tx| tx.member(me))?
        .filter(|m| m.state != MemberState::Removed)
        .filter(|m| m.session_id.as_ref() == Some(&t.session))
    else {
        return Ok(TurnEndReply::Continue);
    };
    mark_stopped(ctx, me);
    let latest = ctx
        .store
        .read(|tx| tx.latest_completion(me))?
        .filter(|r| r.completion.generation == member.generation);

    let mut check_error = None;
    if !t.hold_already_active {
        // The corrective hold is a backstop: a store it cannot read (a
        // damaged reprompt) costs the hold, never the member's result.
        let corrective = owed(ctx, &member, latest.as_ref()).unwrap_or_else(|e| {
            tracing::warn!(error = %e, role = %member.role, "could not check the reprompt hold");
            None
        });
        let (note, error) = hold(ctx, &member, latest.as_ref(), corrective.as_ref(), started)?;
        if let Some(note) = note {
            return Ok(TurnEndReply::Hold(note));
        }
        check_error = error;
    }

    // Only a completion nobody delivered yet is delivered. `delivering` is a
    // crash left over: it is delivered once more (REP-2).
    if let Some(record) = latest {
        match record.completion.report_state {
            ReportState::Pending | ReportState::Delivering => {
                deliver(ctx, &member, record, t, started, check_error.as_deref())?;
            }
            ReportState::Delivered
                if record.completion.route == Some(Route::Watch)
                    && record.completion.final_message.is_none() =>
            {
                late_final(ctx, &member, &record, t)?;
            }
            ReportState::Delivered | ReportState::Undelivered | ReportState::Unconfirmed => {}
        }
    }
    Ok(TurnEndReply::Continue)
}

/// The note that ends a result line while no watch runs, worded for this
/// team's lead harness. A lead harness that cannot be found gets the Monitor
/// wording, as the lead Stop hook does.
fn no_watch_suffix(registry: &Registry, harness: &HarnessId, team: &TeamName) -> String {
    let start = registry
        .harness(harness)
        .map_or(WatchStart::MonitoredCommand, |h| {
            h.capabilities().watch_start
        });
    watch_text(start, WatchText::ResultSuffix, team)
}

/// True when no live watch holds the lease: none was ever taken, its process
/// is gone, or its heartbeat is old.
fn watch_is_dead(ctx: &Ctx<'_>) -> Result<bool, StoreError> {
    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "`ReadTx::watch_lease` as a path does not infer the transaction's lifetime for `Store::read`"
    )]
    let lease = ctx.store.read(|tx| tx.watch_lease())?;
    let now = ctx.clock.now();
    Ok(lease.is_none_or(|l| watch_lease_is_dead(&l, ctx.platform, now)))
}

/// A completion the watch already reported (route B) has no final message
/// yet. When the member's turn ends, record it and rewrite the result file.
/// Nothing is typed: the watch printed its line.
fn late_final(
    ctx: &mut Ctx<'_>,
    member: &Member,
    record: &CompletionRecord,
    t: &TurnEnd,
) -> Result<(), StoreError> {
    let (text, source) = final_message::pick(t);
    if text.is_none() {
        return Ok(());
    }
    let ulid = record.completion.ulid;
    ctx.store.write(|tx| {
        tx.set_completion_final(&ulid, text.as_deref(), source)
            .map(|_| ())
    })?;
    if let Err(e) = write_current(ctx, member, &ulid, MISSING_FROM_HARNESS) {
        tracing::warn!(error = %e, role = %member.role, "could not rewrite the result file");
    }
    Ok(())
}

/// The one hold a stop may get: report gaps (once per generation), unread
/// messages (once per message) and the generation's corrective hold (once
/// per generation, ADR 0059), in one note.
fn hold(
    ctx: &mut Ctx<'_>,
    member: &Member,
    latest: Option<&CompletionRecord>,
    corrective: Option<&Corrective>,
    started: std::time::Instant,
) -> Result<(Option<String>, Option<String>), StoreError> {
    // A `delivering` completion already passed the check before the crash.
    let check_report = latest.is_some_and(|r| r.completion.report_state == ReportState::Pending)
        && member.gate_told_generation != Some(member.generation);
    let (gaps, check_error) = if check_report {
        crate::check_report(ctx, member)
    } else {
        (teamwire_core::ReportGaps::default(), None)
    };
    let told = !gaps.is_empty();
    // A handoff or a question round not yet delivered goes to the lead at
    // this stop: an unread message is left unread, and unreminded, for the
    // next session or the next round, which reads it then.
    let waits = latest.is_some_and(|r| {
        matches!(
            r.completion.report_state,
            ReportState::Pending | ReportState::Delivering
        ) && crate::reprompt_hold::waits_on_purpose(r)
    });
    let unread = if waits {
        Vec::new()
    } else {
        unread(ctx, &member.role)?
    };
    if !told && unread.is_empty() && corrective.is_none() {
        return Ok((None, check_error));
    }
    let ids: Vec<String> = unread.iter().map(|u| u.display_id.clone()).collect();
    let at = ctx.clock.now();
    let mut data = json!({
        "hook": hook_name(&member.harness),
        "hook_ms": hook_ms(ctx, started),
        "gaps": gaps,
        "unread": ids,
    });
    if let (Some(fields), Some(error)) = (data.as_object_mut(), &check_error) {
        fields.insert("report_check_error".to_owned(), json!(error));
    }
    let recipient = teamwire_core::Recipient::Member(member.role.clone());
    // The corrective hold is claimed in the write that records it: two
    // stops of one generation that both found it owed run one after the
    // other here, and only the first records it (ADR 0059).
    let held = ctx.store.write(|tx| {
        let claimed = match corrective {
            Some(_) => !crate::reprompt_hold::already_held(&tx.reader(), member)?,
            None => false,
        };
        if !told && unread.is_empty() && !claimed {
            return Ok(false);
        }
        let mut data = data.clone();
        if let (Some(fields), Some(c), true) = (data.as_object_mut(), corrective, claimed) {
            fields.insert("corrective".to_owned(), c.data());
        }
        if told {
            tx.hold_member(at, &member.role, member.generation, &data)?;
        } else {
            tx.hold_member_unread(at, &member.role, &data)?;
        }
        for u in &unread {
            // A message read since the list was made is left alone.
            tx.mark_reminded(at, &u.message, &recipient).ok();
        }
        Ok(claimed)
    });
    // The member still hears the facts. With nothing recorded, the next
    // stop may hold once more, which is better than a result it never fixed.
    let corrective = match held {
        Ok(true) => corrective,
        Ok(false) if !told && ids.is_empty() => return Ok((None, check_error)),
        Ok(false) => None,
        Err(e) => {
            tracing::warn!(error = %e, role = %member.role, "could not record the hold");
            corrective
        }
    };
    let mut parts = Vec::new();
    if told {
        parts.push(gap_note(
            &gaps,
            &report_file(ctx, &member.role),
            FIX_THEN_STOP,
        ));
    }
    if let Some(c) = corrective {
        parts.push(c.note());
    }
    if !ids.is_empty() {
        parts.push(format!("{} {READ_THEN_STOP}", unread_note(&ids)));
    }
    Ok((Some(parts.join(" ")), check_error))
}

fn deliver(
    ctx: &mut Ctx<'_>,
    member: &Member,
    record: CompletionRecord,
    t: &TurnEnd,
    started: std::time::Instant,
    check_error: Option<&str>,
) -> Result<(), StoreError> {
    let ulid = record.completion.ulid;
    // The final message is recorded at stop time, from the hook first. A
    // crash left-over keeps the message it already has when this stop has none.
    let (text, source) = final_message::pick(t);
    let (text, source) = if text.is_some() {
        (text, source)
    } else {
        (
            record.completion.final_message.clone(),
            record.completion.final_source,
        )
    };
    // The result matters more than its final message: a failed write keeps
    // the row as it was, and the delivery goes on. The result file still
    // carries the text this hook holds.
    let saved = ctx.store.write(|tx| {
        tx.set_completion_final(&ulid, text.as_deref(), source)
            .map(|_| ())
    });
    let mut record = ctx.store.read(|tx| tx.completion(&ulid))?.unwrap_or(record);
    if let Err(e) = saved {
        tracing::warn!(error = %e, role = %member.role, "could not record the final message");
        record.completion.final_message = text;
        record.completion.final_source = source;
    }

    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "`ReadTx::team` as a path does not infer the transaction's lifetime for `Store::read`"
    )]
    let team = ctx.store.read(|tx| tx.team())?;
    let Some(team) = team else {
        return Ok(());
    };
    let Some(dir) = team_dir(ctx) else {
        return Ok(());
    };
    let report = report_file(ctx, &member.role);
    let rendered = Rendered {
        team: team.name.as_str(),
        team_ulid: &team.ulid,
        team_dir: &dir,
        member,
        record: &record,
        final_message: record.completion.final_message.as_deref(),
        final_source: record.completion.final_source,
        report: &report,
        final_missing: MISSING_FROM_HARNESS,
        now: ctx.clock.now(),
    };
    let written = match crate::result_file::write(ctx, &rendered) {
        Ok(w) => Some(w),
        Err(e) => {
            // The lead still hears about the result; the summary is in the line.
            tracing::warn!(error = %e, role = %member.role, "could not write the result file");
            None
        }
    };

    // No host for the lead: the watch prints the result (DEL-17).
    // shortcut: this route writes no `result.delivering`, so no usage is
    // recorded; read the transcript in the watch's delivery path to cover it.
    if team.lead_route == LeadRoute::Watch {
        return Ok(());
    }

    // The session's token usage rides on the claim event. A transcript that
    // cannot be read leaves the key out and never stops the delivery.
    // `session` lets the metrics tell one session's running totals from the next.
    let mut claim_data = json!({ "session": t.session.to_string() });
    if let (Some(usage), Some(data)) = (session_usage(ctx, member, t), claim_data.as_object_mut()) {
        data.insert("usage".to_owned(), usage);
    }
    // Take the delivery. No write transaction is open while the host works.
    // A Stop hook blocks the next stop of the same session, so two hooks of
    // one member never overlap: a `delivering` row seen here is a crash left
    // over, at any age, and is delivered once more (REP-2).
    let deadline = deadline_after(started, Duration::from_secs(ctx.config.hook_budget_s));
    if claim(ctx, &ulid, &claim_data, deadline)?.is_none() {
        return Ok(());
    }
    // A result file that was not written is missing or holds an older
    // result, so the line names the member's own report instead.
    let path = written
        .as_ref()
        .map_or_else(|| report.clone(), |w| w.path.clone());
    let c = &record.completion;
    let mut line = result_line(&team.name, &c.role, c.status, &c.summary, &path);
    // A lead that is idle reads the result before it ever stops, so the line
    // itself says that nothing is watching (ADR 0018 point 6). The note is
    // advice: a lease that cannot be read skips it and never stops delivery.
    if watch_is_dead(ctx).unwrap_or(false) {
        let suffix = no_watch_suffix(ctx.registry, &team.lead_harness, &team.name);
        line = one_line(&format!("{line} {suffix}"), NOTE_LINE_CHARS);
    }
    let outcome = match deadline {
        Some(deadline) => deliver_line_within(ctx, &Party::Lead, &line, deadline),
        // A budget too large for the clock is no deadline at all.
        None => deliver_line(ctx, &Party::Lead, &line),
    };
    let result = match outcome {
        DeliveryOutcome::HandedOff => ResultOutcome {
            state: ReportState::Delivered,
            route: Some(Route::HostTyping),
            error: None,
            result_sha256: written.as_ref().map(|w| w.sha256),
        },
        DeliveryOutcome::Unconfirmed(e) => ResultOutcome {
            state: ReportState::Unconfirmed,
            route: Some(Route::HostTyping),
            error: Some(e),
            result_sha256: written.as_ref().map(|w| w.sha256),
        },
        DeliveryOutcome::Undelivered(e) => ResultOutcome {
            state: ReportState::Undelivered,
            route: None,
            error: Some(e),
            result_sha256: written.as_ref().map(|w| w.sha256),
        },
    };
    let mut extra = hook_data(ctx, member, started);
    if let (Some(error), Some(data)) = (check_error, extra.as_object_mut()) {
        data.insert("report_check_error".to_owned(), json!(error));
    }
    let at = ctx.clock.now();
    ctx.store.write(|tx| {
        tx.finish_completion_delivery_with(at, &ulid, &result, &extra)
            .map(|_| ())
    })
}

/// Claims the completion for delivery, trying again after a failed write
/// while the deadline and `CLAIM_TRIES` allow. The last error is returned.
fn claim(
    ctx: &mut Ctx<'_>,
    ulid: &teamwire_core::Ulid,
    data: &serde_json::Value,
    deadline: Option<std::time::Instant>,
) -> Result<Option<ReportState>, StoreError> {
    let mut tries = 1;
    loop {
        let at = ctx.clock.now();
        // `delivering` at any age is a crash left over (see the caller).
        let claimed = ctx
            .store
            .write(|tx| tx.claim_completion_for_delivery_with(at, ulid, Duration::ZERO, data));
        let e = match claimed {
            Ok(claimed) => return Ok(claimed),
            Err(e) => e,
        };
        let left = deadline.map(|d| d.saturating_duration_since(ctx.clock.monotonic()));
        if tries >= CLAIM_TRIES || left.is_some_and(|l| l.is_zero()) {
            return Err(e);
        }
        tracing::warn!(error = %e, try_n = tries, "could not claim the result; trying again");
        std::thread::sleep(left.map_or(CLAIM_PAUSE, |l| CLAIM_PAUSE.min(l)));
        tries += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lead_harness_that_cannot_be_found_gets_the_monitor_wording() {
        let suffix = no_watch_suffix(
            &Registry::new(),
            &HarnessId::from_static("unknown"),
            &TeamName::parse("alpha").unwrap(),
        );
        assert_eq!(suffix, "(no watch is running: teamwire watch alpha)");
    }

    #[test]
    fn the_hook_name_follows_the_harness() {
        let name = |id: &'static str| hook_name(&HarnessId::from_static(id));
        assert_eq!(name("claude-code"), "claude-stop");
        assert_eq!(name("pi"), "pi-stop");
        assert_eq!(name("other"), "other-stop");
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "the test needs a real Instant to add a Duration::MAX to"
    )]
    fn a_budget_too_large_for_the_clock_is_no_deadline() {
        let now = std::time::Instant::now();
        assert_eq!(deadline_after(now, Duration::MAX), None);
        assert_eq!(
            deadline_after(now, Duration::from_secs(40)),
            Some(now + Duration::from_secs(40))
        );
    }
}
