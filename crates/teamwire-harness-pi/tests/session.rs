//! Session files and state files: the folder, liveness and state from the
//! file the extension writes, and the context fill.

#![expect(
    clippy::unwrap_used,
    reason = "the test's helpers build fixtures from literals; a failure should fail the test"
)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test writes pi's files as pi and the extension would, not through the platform"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use teamwire_core::{
    Fill, Harness, Liveness, Pid, PlaceState, SessionId, SessionUsage, Timestamp, TokenCounts,
    ToolRun,
};
use teamwire_fakes::FakePlatform;
use teamwire_harness_pi::{Pi, PiConfig};

const ID: &str = "01a1725a-5528-728a-b86b-775340828a01";
const STARTED_MS: i64 = 1_790_000_000_000;
const T: Duration = Duration::from_secs(5);

fn header(id: &str) -> String {
    format!(
        r#"{{"type":"session","version":3,"id":"{id}","timestamp":"2026-10-25T09:18:05.096Z","cwd":"/work/api"}}"#
    )
}

fn fill(tokens: u64) -> String {
    format!(
        r#"{{"type":"custom","customType":"teamwire.fill","data":{{"tokens":{tokens},"window":200000}},"id":"f{tokens}","parentId":"a1","timestamp":"2026-10-25T09:19:00.000Z"}}"#
    )
}

const MESSAGE: &str = r#"{"type":"message","id":"m1","parentId":"a1","timestamp":"2026-10-25T09:18:07.000Z","message":{"role":"user","content":"hello","timestamp":1}}"#;

struct Rig {
    _dir: tempfile::TempDir,
    agent_dir: PathBuf,
    platform: Arc<FakePlatform>,
}

impl Rig {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let agent_dir = dir.path().join("agent");
        std::fs::create_dir_all(agent_dir.join("sessions/teamwire")).unwrap();
        Self {
            _dir: dir,
            agent_dir,
            platform: Arc::new(FakePlatform::new()),
        }
    }

    fn pi(&self) -> Pi {
        Pi::new(
            Arc::clone(&self.platform) as Arc<dyn teamwire_core::Platform>,
            PiConfig {
                agent_dir: self.agent_dir.clone(),
                pi_bin: "pi".into(),
                exclude_providers: Vec::new(),
            },
        )
    }

    /// Writes a session file named as pi names one.
    fn write(&self, stamp: &str, id: &str, lines: &[String]) -> PathBuf {
        let path = self
            .agent_dir
            .join(format!("sessions/teamwire/{stamp}_{id}.jsonl"));
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        path
    }

    /// Writes a state file as the extension writes one.
    fn state(&self, id: &str, pid: u32, started_ms: i64, state: &str) {
        std::fs::write(
            self.agent_dir
                .join(format!("sessions/teamwire/{id}.teamwire.json")),
            format!(r#"{{"pid":{pid},"started_at_ms":{started_ms},"state":"{state}"}}"#),
        )
        .unwrap();
    }

    fn run(&self, pid: u32, started_ms: i64) {
        self.platform.set_alive(Pid::new(pid), true);
        self.platform.set_started(
            Pid::new(pid),
            Some(Timestamp::from_unix_millis(started_ms).unwrap()),
        );
    }
}

fn id() -> SessionId {
    SessionId::parse(ID).unwrap()
}

#[test]
fn the_folder_comes_from_the_header() {
    let rig = Rig::new();
    assert_eq!(rig.pi().session_cwd(&id()).unwrap(), None);
    rig.write("2026-10-25T09-18-05-096Z", ID, &[header(ID)]);
    assert_eq!(
        rig.pi().session_cwd(&id()).unwrap(),
        Some(Path::new("/work/api").to_path_buf())
    );
}

#[test]
fn a_member_before_its_first_message_is_alive_and_has_its_process() {
    // pi has written no session file yet; only the extension's state file.
    let rig = Rig::new();
    rig.state(ID, 77, STARTED_MS, "idle");
    rig.run(77, STARTED_MS);
    assert_eq!(
        rig.pi().is_alive(&id(), T).unwrap(),
        Liveness::Alive(PlaceState::Idle)
    );
    assert_eq!(
        rig.pi().processes_for_session(&id(), T).unwrap(),
        vec![Pid::new(77)]
    );
}

#[test]
fn the_recorded_state_is_the_place_state() {
    let rig = Rig::new();
    rig.run(77, STARTED_MS);
    for (state, want) in [
        ("idle", PlaceState::Idle),
        ("working", PlaceState::Working),
        ("blocked", PlaceState::Blocked),
        ("something-new", PlaceState::Unknown),
    ] {
        rig.state(ID, 77, STARTED_MS, state);
        assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Alive(want));
    }
}

#[test]
fn a_process_that_ended_or_whose_pid_was_reused_is_dead() {
    let rig = Rig::new();
    rig.state(ID, 77, STARTED_MS, "working");
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Dead);
    // Another process took the pid a minute later.
    rig.run(77, STARTED_MS + 60_000);
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Dead);
    assert!(rig.pi().processes_for_session(&id(), T).unwrap().is_empty());
}

#[test]
fn a_session_its_process_left_is_dead_while_the_process_runs_on() {
    // A person ran /new in the pane: the same pi now runs another session.
    let rig = Rig::new();
    rig.state(ID, 77, STARTED_MS, "ended");
    rig.run(77, STARTED_MS);
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Dead);
    assert!(rig.pi().processes_for_session(&id(), T).unwrap().is_empty());
}

#[test]
fn no_state_file_is_unknown() {
    let rig = Rig::new();
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Unknown);
    rig.write(
        "2026-10-25T09-18-05-096Z",
        ID,
        &[header(ID), MESSAGE.to_owned()],
    );
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Unknown);
}

#[test]
fn the_fill_is_the_newest_reading() {
    let rig = Rig::new();
    assert_eq!(rig.pi().context_fill(&id(), None).unwrap(), None);
    let path = rig.write(
        "2026-10-25T09-18-05-096Z",
        ID,
        &[header(ID), fill(30_000), MESSAGE.to_owned(), fill(91_000)],
    );
    let want = Some(Fill {
        tokens: 91_000,
        window: 200_000,
    });
    assert_eq!(rig.pi().context_fill(&id(), None).unwrap(), want);
    let other = SessionId::parse("never-ran").unwrap();
    assert_eq!(rig.pi().context_fill(&other, Some(&path)).unwrap(), want);
}

/// A pi session file in the shape pi 1.4 writes, its message text cut out.
/// Some lines are made up for the test, in the shapes pi 1.6.0's
/// `session-format.md` documents, and each proves one rule of the reader:
/// - `u1` is a `"type":"usage"` line, as pi writes one when it warms a
///   prompt cache. Its model, usage and `cost` sit at the top level, and it
///   counts under that model.
/// - `t1` is a tool result with a `usage`, as pi writes one for a tool that
///   ran a model. It counts under the fixed key `summaries`. The real tool
///   result before it has no `usage` and adds nothing.
/// - `c1` is a compaction and `b1` a branch summary, each with the `usage`
///   of the model work that wrote its summary. Both count under
///   `summaries`.
/// - `x1` is a line of type `"custom"` that carries a top-level model and
///   usage and a whole nested assistant `message`. It proves that the
///   reader checks the line's type: a line of a type pi does not count adds
///   nothing, whatever it carries.
const USAGE_FIXTURE: &str = include_str!("fixtures/session-usage.jsonl");

/// Every line pi counts toward its totals counts once, by its model. pi
/// splits a response into input, output, cache reads and cache writes, as
/// Claude Code does. Its money is `usage.cost.total`, rounded per line to
/// whole millionths of a dollar: 25424 + 1000 (the cache warming of `u1`) +
/// 9515 (from 9515.3) + 23481 (from 23480.5) for the Gemini model. A model a
/// subscription pays for records 0. The `summaries` entry is the tool
/// result `t1` plus the compaction `c1` plus the branch summary `b1`:
/// 950 + 2000 + 1300 millionths of a dollar.
#[test]
fn the_usage_sums_every_assistant_message_by_model() {
    let rig = Rig::new();
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), None);
    let lines: Vec<String> = USAGE_FIXTURE.lines().map(str::to_owned).collect();
    let path = rig.write("2026-11-10T07-27-55-158Z", ID, &lines);
    let mut want = SessionUsage::new();
    want.insert(
        "claude-opus-5-5".to_owned(),
        TokenCounts {
            input: 4,
            output: 236,
            cache_read: 23_285,
            cache_creation: 24_976,
            cost_micro_usd: 0,
        },
    );
    want.insert(
        "gpt-5".to_owned(),
        TokenCounts {
            input: 10,
            output: 5,
            cache_read: 0,
            cache_creation: 0,
            cost_micro_usd: 60,
        },
    );
    want.insert(
        "google/gemini-4-argon".to_owned(),
        TokenCounts {
            input: 23_755,
            output: 856,
            cache_read: 33_498,
            cache_creation: 0,
            cost_micro_usd: 59_420,
        },
    );
    want.insert(
        "summaries".to_owned(),
        TokenCounts {
            input: 8_700,
            output: 640,
            cache_read: 1_300,
            cache_creation: 20,
            cost_micro_usd: 4_250,
        },
    );
    assert_eq!(
        rig.pi().session_usage(&id(), None).unwrap(),
        Some(want.clone())
    );
    let other = SessionId::parse("never-ran").unwrap();
    assert_eq!(
        rig.pi().session_usage(&other, Some(&path)).unwrap(),
        Some(want)
    );
}

/// pi writes a `"type":"usage"` line each time it warms a prompt cache, and
/// its `cacheWarming` setting is on by default. pi counts that line toward
/// the session's totals, under the line's own top-level `model`. The line
/// is the example in pi 1.6.0's `docs/session-format.md`.
#[test]
fn a_usage_line_counts_under_its_own_model() {
    let rig = Rig::new();
    let warm = r#"{"type":"usage","id":"f6g7h8i9","parentId":"e5f6g7h8","timestamp":"2024-12-03T14:08:00.000Z","kind":"cache_warm","provider":"anthropic","model":"claude-sonnet-4-5","usage":{"input":0,"output":0,"cacheRead":50000,"cacheWrite":0,"totalTokens":50000,"cost":{"input":0,"output":0,"cacheRead":0.015,"cacheWrite":0,"total":0.015}}}"#;
    rig.write(
        "2026-11-10T07-27-55-158Z",
        ID,
        &[header(ID), warm.to_owned()],
    );
    let mut want = SessionUsage::new();
    want.insert(
        "claude-sonnet-4-5".to_owned(),
        TokenCounts {
            input: 0,
            output: 0,
            cache_read: 50_000,
            cache_creation: 0,
            cost_micro_usd: 15_000,
        },
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), Some(want));
}

/// A tool that runs a model of its own records that work as the `usage` of
/// its tool result (pi 1.6.0's `message-types.md`). pi counts it toward the
/// session's totals, apart from any model, so teamwire counts it under the
/// fixed key `summaries`. A tool result without a `usage` adds nothing.
#[test]
fn a_tool_result_with_usage_counts_under_summaries() {
    let rig = Rig::new();
    let nested = r#"{"type":"message","id":"t1","parentId":"a1","timestamp":"2026-11-10T07:28:05.856Z","message":{"role":"toolResult","toolCallId":"call_1","toolName":"subagent","content":[],"usage":{"input":700,"output":40,"cacheRead":300,"cacheWrite":20,"totalTokens":1060,"cost":{"input":0.0007,"output":0.0002,"cacheRead":0.00003,"cacheWrite":0.00002,"total":0.00095}},"isError":false,"timestamp":1794295685856}}"#;
    let plain = r#"{"type":"message","id":"t2","parentId":"t1","timestamp":"2026-11-10T07:28:06.856Z","message":{"role":"toolResult","toolCallId":"call_2","toolName":"read","content":[],"isError":false,"timestamp":1794295686856}}"#;
    rig.write(
        "2026-11-10T07-27-55-158Z",
        ID,
        &[header(ID), nested.to_owned(), plain.to_owned()],
    );
    let mut want = SessionUsage::new();
    want.insert(
        "summaries".to_owned(),
        TokenCounts {
            input: 700,
            output: 40,
            cache_read: 300,
            cache_creation: 20,
            cost_micro_usd: 950,
        },
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), Some(want));
}

/// pi records the model work that writes a compaction summary or a branch
/// summary as the top-level `usage` of that line (pi 1.6.0's
/// `session-format.md`). pi counts both toward the session's totals, apart
/// from any model, so teamwire adds both under the fixed key `summaries`.
/// The two lines carry different numbers, so the sum needs each of them.
#[test]
fn a_compaction_and_a_branch_summary_count_under_summaries() {
    let rig = Rig::new();
    let compaction = r#"{"type":"compaction","id":"c1","parentId":"a1","timestamp":"2026-11-10T07:40:00.000Z","summary":"cut","firstKeptEntryId":"a1","tokensBefore":50000,"usage":{"input":5000,"output":400,"cacheRead":0,"cacheWrite":0,"totalTokens":5400,"cost":{"input":0.0015,"output":0.0005,"cacheRead":0,"cacheWrite":0,"total":0.002}}}"#;
    let branch = r#"{"type":"branch_summary","id":"b1","parentId":"a1","timestamp":"2026-11-10T07:41:00.000Z","fromId":"c1","summary":"cut","usage":{"input":3000,"output":200,"cacheRead":1000,"cacheWrite":0,"totalTokens":4200,"cost":{"input":0.0009,"output":0.0003,"cacheRead":0.0001,"cacheWrite":0,"total":0.0013}}}"#;
    rig.write(
        "2026-11-10T07-27-55-158Z",
        ID,
        &[header(ID), compaction.to_owned(), branch.to_owned()],
    );
    let mut want = SessionUsage::new();
    want.insert(
        "summaries".to_owned(),
        TokenCounts {
            input: 8_000,
            output: 600,
            cache_read: 1_000,
            cache_creation: 0,
            cost_micro_usd: 3_300,
        },
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), Some(want));
}

/// Two real replies from a pi 1.7.0 session with the `openrouter` provider,
/// their message text cut out, with a cache-warming `usage` line between
/// them. Each reply asked for the alias `~openai/gpt-astra-latest` as its
/// `model`, and the provider answered with `openai/gpt-6.2-astra`, which pi
/// recorded as its `responseModel`. The `usage` line `w1` is made up in the
/// shape pi 1.7.0's cache warmer writes: its `model` is the reply's
/// `responseModel ?? model`.
const RESPONSE_MODEL_FIXTURE: &str = include_str!("fixtures/session-usage-response-model.jsonl");

/// pi keys an assistant reply by its `responseModel` when that is a string,
/// and by its `model` otherwise (pi 1.7.0's `usage-totals.js`). So both
/// replies and the cache warming of their prompt count under one key, the
/// model that answered. The money is 220514 + 8789 (from 8788.8) + 13166
/// (from 13166.4) millionths of a dollar.
#[test]
fn an_aliased_reply_counts_under_the_model_that_answered() {
    let rig = Rig::new();
    let lines: Vec<String> = RESPONSE_MODEL_FIXTURE.lines().map(str::to_owned).collect();
    rig.write("2026-11-28T16-11-03-973Z", ID, &lines);
    let mut want = SessionUsage::new();
    want.insert(
        "openai/gpt-6.2-astra".to_owned(),
        TokenCounts {
            input: 6,
            output: 129,
            cache_read: 43_853,
            cache_creation: 21_972,
            cost_micro_usd: 242_469,
        },
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), Some(want));
}

/// A reply whose `responseModel` is missing or JSON `null` counts under its
/// `model`, as recorded, while a reply of the same `model` that holds a
/// `responseModel` counts under that. The aborted reply is real, from a pi
/// session with the `openrouter` provider, with made-up token counts so
/// that it adds to the sum. pi wrote no `responseModel` for it.
#[test]
fn a_reply_without_a_response_model_counts_under_its_model() {
    let rig = Rig::new();
    let answered = r#"{"type":"message","id":"r1","parentId":"a1","timestamp":"2026-11-20T17:05:20.000Z","message":{"role":"assistant","content":[],"api":"openai-completions","provider":"openrouter","model":"~openai/gpt-astra-latest","usage":{"input":100,"output":10,"cacheRead":0,"cacheWrite":0,"totalTokens":110,"cost":{"input":0.0008,"output":0.0004,"cacheRead":0,"cacheWrite":0,"total":0.0012}},"stopReason":"stop","timestamp":1795194320000,"responseModel":"openai/gpt-6.2-astra"}}"#;
    let missing = r#"{"type":"message","id":"9adfa564","parentId":"1ad62ce8","timestamp":"2026-11-20T17:05:29.360Z","message":{"role":"assistant","content":[],"api":"openai-completions","provider":"openrouter","model":"~openai/gpt-astra-latest","usage":{"input":40,"output":3,"cacheRead":0,"cacheWrite":0,"totalTokens":43,"cost":{"input":0.0003,"output":0.0001,"cacheRead":0,"cacheWrite":0,"total":0.0004}},"stopReason":"aborted","timestamp":1795194325242,"errorMessage":"Operation aborted","durationMs":4118,"thinkingLevel":"medium"}}"#;
    let null = r#"{"type":"message","id":"r3","parentId":"9adfa564","timestamp":"2026-11-20T17:05:40.000Z","message":{"role":"assistant","content":[],"api":"openai-completions","provider":"openrouter","model":"~openai/gpt-astra-latest","usage":{"input":7,"output":2,"cacheRead":50,"cacheWrite":5,"totalTokens":64,"cost":{"input":0.00005,"output":0.00002,"cacheRead":0.00002,"cacheWrite":0.00001,"total":0.0001}},"stopReason":"stop","timestamp":1795194340000,"responseModel":null}}"#;
    rig.write(
        "2026-11-20T16-53-40-834Z",
        ID,
        &[
            header(ID),
            answered.to_owned(),
            missing.to_owned(),
            null.to_owned(),
        ],
    );
    let mut want = SessionUsage::new();
    want.insert(
        "openai/gpt-6.2-astra".to_owned(),
        TokenCounts {
            input: 100,
            output: 10,
            cache_read: 0,
            cache_creation: 0,
            cost_micro_usd: 1_200,
        },
    );
    want.insert(
        "~openai/gpt-astra-latest".to_owned(),
        TokenCounts {
            input: 47,
            output: 5,
            cache_read: 50,
            cache_creation: 5,
            cost_micro_usd: 500,
        },
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), Some(want));
}

#[test]
fn a_session_with_no_assistant_message_has_no_usage() {
    let rig = Rig::new();
    rig.write(
        "2026-10-25T09-18-05-096Z",
        ID,
        &[header(ID), MESSAGE.to_owned(), fill(30_000)],
    );
    assert_eq!(rig.pi().session_usage(&id(), None).unwrap(), None);
}

/// A pi build that writes no `cost` object records no money, and the
/// reading's JSON keeps the four token keys it had before money existed.
#[test]
fn a_reply_without_a_cost_records_no_money_and_the_old_json() {
    let rig = Rig::new();
    let reply = r#"{"type":"message","id":"a1","parentId":null,"timestamp":"2026-11-10T07:28:05.843Z","message":{"role":"assistant","content":[],"model":"gpt-5","usage":{"input":10,"output":5,"cacheRead":2,"cacheWrite":1,"totalTokens":18}}}"#;
    rig.write(
        "2026-11-10T07-27-55-158Z",
        ID,
        &[header(ID), reply.to_owned()],
    );
    let usage = rig.pi().session_usage(&id(), None).unwrap().unwrap();
    assert_eq!(usage.get("gpt-5").map(|c| c.cost_micro_usd), Some(0));
    assert_eq!(
        serde_json::to_value(&usage).unwrap(),
        serde_json::json!({"gpt-5": {"input": 10, "output": 5, "cache_read": 2, "cache_creation": 1}})
    );
}

#[test]
fn another_sessions_state_is_not_read() {
    let rig = Rig::new();
    rig.state(
        "22222222-2222-4222-8222-222222222222",
        77,
        STARTED_MS,
        "idle",
    );
    rig.run(77, STARTED_MS);
    assert_eq!(rig.pi().is_alive(&id(), T).unwrap(), Liveness::Unknown);
}

/// The member's extension writes `tool` into the state file when a call
/// starts and drops it at the call's result. The tool comes from that field
/// while the recorded process runs the session.
#[test]
fn the_current_tool_comes_from_the_state_file() {
    let rig = Rig::new();
    rig.run(77, STARTED_MS);
    let file = rig
        .agent_dir
        .join(format!("sessions/teamwire/{ID}.teamwire.json"));
    let started = STARTED_MS + 60_000;
    std::fs::write(
        &file,
        format!(
            r#"{{"pid":77,"started_at_ms":{STARTED_MS},"state":"working","tool":{{"name":"bash","started_at_ms":{started}}}}}"#
        ),
    )
    .unwrap();
    assert_eq!(
        rig.pi().current_tool(&id(), None).unwrap(),
        Some(ToolRun {
            name: "bash".to_owned(),
            started_at: Timestamp::from_unix_millis(started).unwrap(),
        })
    );
    rig.state(ID, 77, STARTED_MS, "working");
    assert_eq!(rig.pi().current_tool(&id(), None).unwrap(), None);
}

/// A pi process that died mid-call never cleared its `tool`, so a state file
/// whose process is gone names no current call.
#[test]
fn a_dead_process_has_no_current_tool() {
    let rig = Rig::new();
    std::fs::write(
        rig.agent_dir
            .join(format!("sessions/teamwire/{ID}.teamwire.json")),
        format!(
            r#"{{"pid":77,"started_at_ms":{STARTED_MS},"state":"working","tool":{{"name":"bash","started_at_ms":{STARTED_MS}}}}}"#
        ),
    )
    .unwrap();
    assert_eq!(rig.pi().current_tool(&id(), None).unwrap(), None);
}
