//! A fresh lead's command line (ADR 0051): the new session's id, the old
//! lead's allowed flags, the permission mode and model of the old
//! transcript, and the first prompt last. Nothing is written.

#![expect(
    clippy::unwrap_used,
    reason = "tests build fixtures from literals; a failure should fail the test"
)]

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use teamwire_core::{Harness, LeadStart, Platform, SessionId};
use teamwire_fakes::FakePlatform;
use teamwire_harness_claude::{ClaudeCode, ClaudeConfig};

const OLD: &str = "0f2c7b1e-6a4d-4e8b-9c3f-1a2b3c4d5e6f";
const NEW: &str = "7d9e1f2a-3b4c-4d5e-8f6a-7b8c9d0e1f2a";
const PROMPT: &str = "You are a teamwire lead. Take over.";

fn claude(dir: &Path) -> ClaudeCode {
    ClaudeCode::new(
        Arc::new(FakePlatform::new()),
        ClaudeConfig {
            claude_dir: dir.to_path_buf(),
            claude_json: dir.join("claude.json"),
            claude_bin: "claude".to_owned(),
        },
    )
}

fn request(old_args: &str) -> LeadStart {
    LeadStart {
        old_session: SessionId::parse(OLD).unwrap(),
        old_args: old_args.split(' ').map(str::to_owned).collect(),
        new_session: SessionId::parse(NEW).unwrap(),
        prompt: PROMPT.to_owned(),
        caller_env_set: Vec::new(),
    }
}

/// `request`, with the remote-control variable named as set in the caller.
fn connected(old_args: &str) -> LeadStart {
    LeadStart {
        caller_env_set: vec![BRIDGE.to_owned()],
        ..request(old_args)
    }
}

const BRIDGE: &str = "CLAUDE_CODE_BRIDGE_SESSION_ID";
const ON: &str = "remote control: on for the new lead, because the old lead has a remote control \
                  connection (CLAUDE_CODE_BRIDGE_SESSION_ID is set)";
const OFF: &str = "remote control: not passed to the new lead, because the old lead has no \
                   remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is not set; Claude \
                   Code before 2.1.199 never sets it). Claude Code's remoteControlAtStartup \
                   setting can still connect it.";

fn words(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_owned).collect()
}

/// A user line and an assistant line with the keys a real Claude Code
/// transcript of this machine carries (2026-11-17).
fn user(mode: &str) -> Value {
    json!({
        "type": "user", "isSidechain": false, "userType": "external",
        "sessionId": OLD, "permissionMode": mode,
        "message": { "role": "user", "content": "go on" },
    })
}

fn assistant(model: &str, sidechain: bool) -> Value {
    json!({
        "type": "assistant", "isSidechain": sidechain, "sessionId": OLD,
        "requestedModel": model, "effort": "high",
        "message": {
            "role": "assistant", "model": model, "type": "message",
            "usage": { "input_tokens": 5, "cache_read_input_tokens": 400_000 },
        },
    })
}

fn transcript(dir: &Path, lines: &[Value]) {
    let file = dir.join("projects/-work-lead").join(format!("{OLD}.jsonl"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut text = lines
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    text.push('\n');
    FakePlatform::new()
        .write_atomic(&file, text.as_bytes())
        .unwrap();
}

#[test]
fn the_new_lead_gets_its_own_session_the_allowed_flags_and_the_prompt_last() {
    let dir = tempfile::tempdir().unwrap();
    let old = format!(
        "/opt/bin/claude --dangerously-skip-permissions --model opus --effort=xhigh --verbose \
         --resume {OLD} --add-dir /x --settings {{\"env\":{{\"TOKEN\":\"s3cret\"}}}} -c -r --ide -- old prompt"
    );
    // `-r` takes an optional value, so the flag after it is no value.
    let spec = claude(dir.path()).lead_start(&request(&old)).unwrap();
    assert_eq!(
        spec.argv,
        words(&format!(
            "claude --session-id {NEW} --dangerously-skip-permissions --model opus --effort=xhigh --verbose --ide"
        ))
        .into_iter()
        .chain([PROMPT.to_owned()])
        .collect::<Vec<_>>()
    );
    assert_eq!(spec.dropped, words("--add-dir --settings"));
    let all = format!("{:?}", (&spec.argv, &spec.dropped));
    assert!(!all.contains("s3cret"), "{all}");
    assert!(!all.contains(OLD), "{all}");
}

#[test]
fn the_transcript_wins_for_the_permission_mode_and_the_model() {
    let dir = tempfile::tempdir().unwrap();
    // The newest main-chain model is opus. A newer subagent line and two
    // newer API error lines, one marked and one with Claude Code's
    // `<synthetic>` model, do not count.
    let mut marked = assistant("claude-sonnet-5-5", false);
    marked
        .as_object_mut()
        .unwrap()
        .insert("isApiErrorMessage".to_owned(), json!(true));
    transcript(
        dir.path(),
        &[
            user("bypassPermissions"),
            assistant("claude-opus-5-5", false),
            assistant("claude-haiku-5-5", true),
            marked,
            assistant("<synthetic>", false),
        ],
    );
    let spec = claude(dir.path())
        .lead_start(&request("claude --dangerously-skip-permissions"))
        .unwrap();
    assert_eq!(
        spec.argv,
        words(&format!(
            "claude --session-id {NEW} --permission-mode bypassPermissions --model claude-opus-5-5"
        ))
        .into_iter()
        .chain([PROMPT.to_owned()])
        .collect::<Vec<_>>()
    );
}

#[test]
fn a_mode_changed_away_from_bypass_keeps_the_right_to_switch_back() {
    let dir = tempfile::tempdir().unwrap();
    transcript(
        dir.path(),
        &[
            user("bypassPermissions"),
            assistant("claude-opus-5-5", false),
            user("acceptEdits"),
        ],
    );
    let spec = claude(dir.path())
        .lead_start(&request(
            "claude --dangerously-skip-permissions --permission-mode=auto --model claude-opus-5-5[1m]",
        ))
        .unwrap();
    // The old model value starts with the transcript's, so its `[1m]` stays.
    assert_eq!(
        spec.argv,
        words(&format!(
            "claude --session-id {NEW} --model claude-opus-5-5[1m] \
             --allow-dangerously-skip-permissions --permission-mode acceptEdits"
        ))
        .into_iter()
        .chain([PROMPT.to_owned()])
        .collect::<Vec<_>>()
    );
}

#[test]
fn a_newest_mode_claude_does_not_accept_passes_no_permission_flag() {
    // The user went from acceptEdits back to the default mode. The newest
    // mode decides, so the older acceptEdits never comes back.
    let dir = tempfile::tempdir().unwrap();
    transcript(
        dir.path(),
        &[
            user("acceptEdits"),
            assistant("claude-opus-5-5", false),
            user("default"),
        ],
    );
    let spec = claude(dir.path()).lead_start(&request("claude")).unwrap();
    assert_eq!(
        spec.argv,
        [
            "claude",
            "--session-id",
            NEW,
            "--model",
            "claude-opus-5-5",
            PROMPT
        ]
    );
    assert!(spec.dropped.is_empty(), "{:?}", spec.dropped);
    assert_eq!(spec.warnings.len(), 1, "{:?}", spec.warnings);
    assert!(
        spec.warnings.iter().any(|w| w.contains("\"default\"")),
        "{:?}",
        spec.warnings
    );

    // An old bypass flag and an older bypass line give no bypass either.
    let dir = tempfile::tempdir().unwrap();
    transcript(dir.path(), &[user("bypassPermissions"), user("default")]);
    let spec = claude(dir.path())
        .lead_start(&request(
            "claude --dangerously-skip-permissions --allow-dangerously-skip-permissions \
             --permission-mode=plan",
        ))
        .unwrap();
    assert_eq!(spec.argv, ["claude", "--session-id", NEW, PROMPT]);
    assert_eq!(
        spec.dropped,
        words(
            "--dangerously-skip-permissions --allow-dangerously-skip-permissions --permission-mode"
        )
    );
    assert!(
        spec.warnings.iter().any(|w| w.contains("\"default\"")),
        "{:?}",
        spec.warnings
    );
}

#[test]
fn with_no_mode_in_the_transcript_the_old_flags_decide() {
    let dir = tempfile::tempdir().unwrap();
    transcript(dir.path(), &[assistant("claude-opus-5-5", false)]);
    let spec = claude(dir.path())
        .lead_start(&request("claude --dangerously-skip-permissions"))
        .unwrap();
    assert_eq!(
        spec.argv,
        [
            "claude",
            "--session-id",
            NEW,
            "--dangerously-skip-permissions",
            "--model",
            "claude-opus-5-5",
            PROMPT
        ]
    );
    assert!(spec.warnings.is_empty(), "{:?}", spec.warnings);
}

#[test]
fn claude_code_reads_only_the_remote_control_variable_of_the_caller() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(claude(dir.path()).lead_start_env(), [BRIDGE]);
}

#[test]
fn an_old_lead_with_remote_control_gives_a_new_lead_with_remote_control_right_after_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let spec = claude(dir.path())
        .lead_start(&connected("claude --verbose"))
        .unwrap();
    assert_eq!(
        spec.argv,
        [
            "claude",
            "--remote-control",
            "--session-id",
            NEW,
            "--verbose",
            PROMPT
        ]
    );
    // `--remote-control` takes an optional name, so the word after it must
    // be a flag, never the prompt.
    let at = spec
        .argv
        .iter()
        .position(|a| a == "--remote-control")
        .unwrap();
    assert!(
        spec.argv.get(at + 1).is_some_and(|w| w.starts_with('-')),
        "{:?}",
        spec.argv
    );
    assert_eq!(spec.notes, [ON]);
    assert!(spec.warnings.is_empty(), "{:?}", spec.warnings);
}

#[test]
fn an_old_lead_without_remote_control_gives_todays_command_line_and_says_off() {
    let dir = tempfile::tempdir().unwrap();
    let spec = claude(dir.path())
        .lead_start(&request("claude --verbose"))
        .unwrap();
    assert_eq!(
        spec.argv,
        ["claude", "--session-id", NEW, "--verbose", PROMPT]
    );
    assert_eq!(spec.notes, [OFF]);
    assert!(spec.warnings.is_empty(), "{:?}", spec.warnings);
}

#[test]
fn the_old_leads_own_remote_control_flag_is_neither_carried_nor_dropped() {
    let dir = tempfile::tempdir().unwrap();
    for old in [
        "claude --rc --verbose",
        "claude --rc phone --verbose",
        "claude --rc=phone --verbose",
        "claude --remote-control --verbose",
        "claude --remote-control phone --verbose",
        "claude --remote-control=phone --verbose",
    ] {
        // Only the caller's variable decides, so the old flag gives the same
        // command line as no flag, with or without a connection.
        let spec = claude(dir.path()).lead_start(&request(old)).unwrap();
        assert_eq!(
            spec.argv,
            ["claude", "--session-id", NEW, "--verbose", PROMPT],
            "{old}"
        );
        assert!(spec.dropped.is_empty(), "{old}: {:?}", spec.dropped);
        assert_eq!(spec.notes, [OFF], "{old}");

        let spec = claude(dir.path()).lead_start(&connected(old)).unwrap();
        assert_eq!(
            spec.argv,
            [
                "claude",
                "--remote-control",
                "--session-id",
                NEW,
                "--verbose",
                PROMPT
            ],
            "{old}"
        );
        assert!(spec.dropped.is_empty(), "{old}: {:?}", spec.dropped);
        assert_eq!(spec.notes, [ON], "{old}");
    }
}

#[test]
fn the_remote_session_id_never_reaches_the_command_line_or_any_line() {
    // The request names the variable only. The value is a remote session
    // id of the form `session_<id>`, so no word of the result may hold one.
    let dir = tempfile::tempdir().unwrap();
    for req in [
        connected("claude --rc session_01Abc"),
        request("claude --rc session_01Abc"),
    ] {
        let spec = claude(dir.path()).lead_start(&req).unwrap();
        let all = format!(
            "{:?}",
            (&spec.argv, &spec.notes, &spec.warnings, &spec.dropped)
        );
        assert!(!all.contains("session_"), "{all}");
    }
}
