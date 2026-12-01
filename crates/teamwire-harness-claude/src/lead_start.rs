//! `Harness::lead_start`: `claude [--remote-control] --session-id <new>
//! <carried flags> <prompt>`. The old session's transcript wins over the old
//! process's arguments for the permission mode and the model, because a user
//! can change both in the middle of a session. Remote control is on for the
//! new lead only when the old lead has a remote control connection, which
//! Claude Code says by setting `CLAUDE_CODE_BRIDGE_SESSION_ID` in the old
//! lead's Bash tool, where `teamwire lead --handoff` runs (ADR 0064).

use std::path::Path;

use serde_json::Value;
use teamwire_core::{CarryRules, LeadStart, LeadStartSpec, SessionId, carry};

use crate::fill::{find_transcript, tail_lines};

/// The flags a new lead keeps, from `claude --help` (2026-11-17): the
/// permission flags, the model and its fallback, the effort, and four
/// switches that change nothing but the session's surface. The session flags
/// are replaced by the new session's own id. The remote control flags are
/// replaced too, because only the caller's variable decides remote control:
/// a user who turned it off in the old lead must not get it back. Each takes
/// an optional name.
const RULES: CarryRules<'static> = CarryRules {
    switches: &[
        DANGER,
        ALLOW_DANGER,
        "--chrome",
        "--no-chrome",
        "--ide",
        "--verbose",
    ],
    with_value: &[MODE, MODEL, "--effort", "--fallback-model"],
    replaced: &[
        ("--session-id", true),
        ("--resume", true),
        ("-r", true),
        ("--continue", false),
        ("-c", false),
        ("--fork-session", false),
        (REMOTE_CONTROL, true),
        ("--rc", true),
    ],
};

const DANGER: &str = "--dangerously-skip-permissions";
const ALLOW_DANGER: &str = "--allow-dangerously-skip-permissions";
const MODE: &str = "--permission-mode";
const MODEL: &str = "--model";
const REMOTE_CONTROL: &str = "--remote-control";

/// Set, and not empty, in the Bash tool of a session while it has an active
/// remote control connection; removed when the connection ends (Claude Code
/// 2.1.199 or later). Only its presence is read: the value is a remote
/// session id.
pub(crate) const BRIDGE_VAR: &str = "CLAUDE_CODE_BRIDGE_SESSION_ID";

const REMOTE_ON: &str = "remote control: on for the new lead, because the old lead has a remote \
                         control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is set)";
// Only what teamwire does: Claude Code's own `remoteControlAtStartup`
// setting can still connect the new lead, and teamwire reads no setting.
const REMOTE_OFF: &str = "remote control: not passed to the new lead, because the old lead has \
                          no remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is not \
                          set; Claude Code before 2.1.199 never sets it). Claude Code's \
                          remoteControlAtStartup setting can still connect it.";

/// The values `claude --permission-mode` accepts. A transcript value outside
/// them would make `claude` exit at once, so it is never passed.
const MODES: [&str; 6] = [
    "acceptEdits",
    "auto",
    "bypassPermissions",
    "manual",
    "dontAsk",
    "plan",
];

pub(crate) fn lead_start(claude_bin: &str, claude_dir: &Path, req: &LeadStart) -> LeadStartSpec {
    let new = &req.new_session;
    let (mut carried, mut dropped) = carry(&req.old_args, &RULES);
    let mut warnings = Vec::new();
    let (mode, model) = transcript_values(claude_dir, &req.old_session);
    // The newest mode decides. A newer mode outside the list must not let an
    // older, wider one win, so then no permission flag is passed at all.
    match mode {
        Some(mode) if MODES.contains(&mode.as_str()) => carried = with_mode(carried, &mode),
        Some(mode) => {
            let (kept, gone) = without_permission_flags(carried);
            carried = kept;
            dropped.extend(gone);
            warnings.push(format!(
                "the old session's newest permission mode {mode:?} is not one `claude \
                 --permission-mode` accepts, so the new lead starts with no permission flag"
            ));
        }
        None => {}
    }
    if let Some(model) = model {
        carried = with_model(carried, &model);
    }
    let remote = req.caller_env_set.iter().any(|name| name == BRIDGE_VAR);
    let mut argv = vec![claude_bin.to_owned()];
    // `--remote-control [name]` would take the next word as its name, so it
    // comes right after the program, where the next word is a flag.
    if remote {
        argv.push(REMOTE_CONTROL.to_owned());
    }
    argv.extend(["--session-id".to_owned(), new.as_str().to_owned()]);
    argv.extend(carried);
    argv.push(req.prompt.clone());
    let note = if remote { REMOTE_ON } else { REMOTE_OFF };
    LeadStartSpec {
        argv,
        dropped,
        warnings,
        notes: vec![note.to_owned()],
    }
}

/// The newest `permissionMode`, whatever its value, and the newest model of
/// a main-chain assistant line, from the end of the old session's transcript.
fn transcript_values(claude_dir: &Path, session: &SessionId) -> (Option<String>, Option<String>) {
    let Some(tail) = find_transcript(claude_dir, session).and_then(|f| tail_lines(&f)) else {
        return (None, None);
    };
    let mut mode = None;
    let mut model = None;
    for line in tail.lines().rev() {
        if mode.is_some() && model.is_some() {
            break;
        }
        let Ok(doc) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if doc.get("isSidechain").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if mode.is_none() {
            mode = doc
                .get("permissionMode")
                .and_then(Value::as_str)
                .map(str::to_owned);
        }
        // An API error is written as an assistant line with model
        // `<synthetic>`: it names no model the session ran on.
        if model.is_none()
            && doc.get("type").and_then(Value::as_str) == Some("assistant")
            && doc.get("isApiErrorMessage").and_then(Value::as_bool) != Some(true)
        {
            model = doc
                .pointer("/message/model")
                .and_then(Value::as_str)
                .filter(|m| !m.is_empty() && *m != "<synthetic>")
                .map(str::to_owned);
        }
    }
    (mode, model)
}

/// `carried` with the transcript's permission mode in place of the old
/// permission flags. A lead started with the bypass flag keeps the right to
/// switch to bypass again.
fn with_mode(carried: Vec<String>, mode: &str) -> Vec<String> {
    let had_danger = carried.iter().any(|a| a == DANGER);
    let mut out = without_flag(carried, MODE);
    out.retain(|a| a != DANGER);
    if had_danger && mode != "bypassPermissions" && !out.iter().any(|a| a == ALLOW_DANGER) {
        out.push(ALLOW_DANGER.to_owned());
    }
    out.extend([MODE.to_owned(), mode.to_owned()]);
    out
}

/// `carried` without any permission flag, and the names of the flags it
/// took out, each once.
fn without_permission_flags(carried: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut gone: Vec<String> = Vec::new();
    for flag in [DANGER, ALLOW_DANGER, MODE] {
        let named = carried
            .iter()
            .any(|a| a == flag || a.strip_prefix(flag).is_some_and(|r| r.starts_with('=')));
        if named {
            gone.push(flag.to_owned());
        }
    }
    let mut out = without_flag(carried, MODE);
    out.retain(|a| a != DANGER && a != ALLOW_DANGER);
    (out, gone)
}

/// `carried` with the transcript's model. An old `--model` value that starts
/// with that model is kept, so a suffix such as `[1m]` stays.
fn with_model(carried: Vec<String>, model: &str) -> Vec<String> {
    let old = value_of(&carried, MODEL);
    if old.as_deref().is_some_and(|v| v.starts_with(model)) {
        return carried;
    }
    let mut out = without_flag(carried, MODEL);
    out.extend([MODEL.to_owned(), model.to_owned()]);
    out
}

/// The value of `flag` in `args`, as `--flag value` or `--flag=value`.
fn value_of(args: &[String], flag: &str) -> Option<String> {
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if word == flag {
            return words.next().cloned();
        }
        if let Some(value) = word.strip_prefix(flag).and_then(|r| r.strip_prefix('=')) {
            return Some(value.to_owned());
        }
    }
    None
}

/// `args` without `flag` and its value, in either form.
fn without_flag(args: Vec<String>, flag: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut words = args.into_iter();
    while let Some(word) = words.next() {
        if word == flag {
            words.next();
        } else if !word
            .strip_prefix(flag)
            .is_some_and(|rest| rest.starts_with('='))
        {
            out.push(word);
        }
    }
    out
}
