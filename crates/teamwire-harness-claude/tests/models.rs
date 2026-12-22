//! `ClaudeCode::models`: the list the `claude` program reports, read from a
//! recorded reply, and the built-in list that stands in when the program
//! gives none.

use std::sync::Arc;
use std::time::Duration;

use teamwire_core::{
    CatalogSource, Harness, HarnessError, ModelCatalog, ModelFamily, ModelInfo, PlatformError,
    PlatformErrorCode, RunOutput,
};
use teamwire_fakes::FakePlatform;
use teamwire_harness_claude::{ClaudeCode, ClaudeConfig};

/// The reply of Claude Code 2.1.355 to the request on 2026-12-22, cut to its
/// model rows. The program's own reply also holds account details.
const REPLY: &str = include_str!("fixtures/initialize-models.jsonl");
const WAIT: Duration = Duration::from_secs(7);

/// An adapter whose `claude` prints nothing.
fn adapter() -> ClaudeCode {
    adapter_on(Arc::new(FakePlatform::new()))
}

fn adapter_on(platform: Arc<FakePlatform>) -> ClaudeCode {
    ClaudeCode::new(
        platform,
        ClaudeConfig {
            claude_dir: "/nowhere/claude".into(),
            claude_json: "/nowhere/claude.json".into(),
            claude_bin: "claude".into(),
        },
    )
}

/// The built-in list, which stands in for a program that prints nothing.
fn catalog() -> Result<ModelCatalog, HarnessError> {
    adapter().models(WAIT)
}

fn output(code: i32, stdout: &str, timed_out: bool) -> RunOutput {
    RunOutput {
        exit_code: code,
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
        timed_out,
    }
}

/// The catalog when `claude` exits 0 and prints `stdout`.
fn printed(stdout: &str) -> ModelCatalog {
    ran(Ok(output(0, stdout, false)))
}

/// The catalog when running `claude` ends as `result`.
fn ran(result: Result<RunOutput, PlatformError>) -> ModelCatalog {
    let platform = Arc::new(FakePlatform::new());
    platform.queue_run(result);
    adapter_on(platform)
        .models(WAIT)
        .unwrap_or_else(|e| unreachable!("a list always comes back: {e}"))
}

/// A reply that holds `rows`, a JSON array of model rows.
fn reply(rows: &str) -> String {
    let rows = rows.replace('\n', "");
    format!(
        r#"{{"type":"control_response","response":{{"subtype":"success","request_id":"teamwire-models","response":{{"models":{rows}}}}}}}"#
    )
}

fn info(id: &str, aliases: &[&str], context: Option<u64>, thinking: bool) -> ModelInfo {
    ModelInfo {
        id: id.to_owned(),
        aliases: aliases.iter().map(|a| (*a).to_owned()).collect(),
        provider: None,
        context_tokens: context,
        thinking,
    }
}

// ---- the list the program reports ----

#[test]
fn the_recorded_reply_lists_each_model_once_with_its_alias() {
    let catalog = printed(REPLY);
    assert_eq!(catalog.source, CatalogSource::Listed);
    assert_eq!(catalog.fallback, None);
    let million = Some(1_000_000);
    let small = Some(200_000);
    assert_eq!(
        catalog.models,
        [
            info("claude-opus-5-6", &["opus"], million, true),
            info("claude-fable-5-2", &["fable"], million, true),
            info("claude-sonnet-5-6", &["sonnet"], million, true),
            info("claude-haiku-5-5", &["haiku"], million, true),
            info("claude-opus-5-5", &[], million, true),
            info("claude-sonnet-5-5", &[], million, true),
            info("claude-fable-5-1", &[], million, true),
            info(
                "claude-haiku-4-5-20251001",
                &["claude-haiku-4-5"],
                small,
                false
            ),
            info("claude-sonnet-5", &[], million, true),
            info("claude-opus-5", &[], million, true),
            info("claude-fable-5", &[], million, true),
            info("claude-opus-4-8", &[], million, true),
            info("claude-opus-4-7", &[], million, true),
            info("claude-opus-4-6", &[], small, true),
        ]
    );
    assert_eq!(catalog.efforts, ["low", "medium", "high", "xhigh", "max"]);
    assert!(catalog.find("default").is_none());
}

#[test]
fn a_dated_id_still_matches_the_name_evidence_uses() {
    let catalog = printed(REPLY);
    let rows = catalog.same_model("claude-haiku-4-5");
    let ids: Vec<&str> = rows.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["claude-haiku-4-5-20251001"]);
}

/// The undated name goes to a dated id only while no row uses it, as its id
/// or its alias, before or after the dated row.
#[test]
fn an_undated_name_another_row_uses_is_not_added() {
    let dated = r#"{"value":"claude-x-5-20260101"}"#;
    for other in [
        r#"{"value":"claude-x-5"}"#,
        r#"{"value":"claude-x-5","resolvedModel":"claude-x-6"}"#,
        r#"{"value":"claude-x-5-20260202"}"#,
    ] {
        for rows in [format!("[{dated},{other}]"), format!("[{other},{dated}]")] {
            let catalog = printed(&reply(&rows));
            assert_eq!(catalog.models.len(), 2, "{rows}");
            let uses = |m: &&ModelInfo| {
                m.id == "claude-x-5" || m.aliases.iter().any(|a| a == "claude-x-5")
            };
            assert_eq!(catalog.models.iter().filter(uses).count(), 1, "{rows}");
        }
    }
}

#[test]
fn only_a_date_at_the_end_is_taken_off() {
    let rows = r#"[{"value":"claude-x-5-1234567"},{"value":"claude-y-5-2026010a"},
        {"value":"claude-z-20260101-v1"},{"value":"-20260101"}]"#;
    for model in printed(&reply(rows)).models {
        assert!(model.aliases.is_empty(), "{model:?}");
    }
}

#[test]
fn two_rows_of_one_model_become_one_entry_with_both_aliases() {
    let catalog = printed(&reply(
        r#"[{"value":"opus","resolvedModel":"claude-opus-5-6","supportsEffort":true},
            {"value":"best","resolvedModel":"claude-opus-5-6"},
            {"value":"opus","resolvedModel":"claude-opus-5-6"}]"#,
    ));
    assert_eq!(
        catalog.models,
        [info(
            "claude-opus-5-6",
            &["opus", "best"],
            Some(1_000_000),
            true
        )]
    );
}

/// `resolvedModel` is optional in the SDK's `ModelInfo`. Then `value` is the
/// only name the row gives, and `default` names no model at all.
#[test]
fn a_row_without_a_resolved_model_is_listed_by_its_value() {
    let catalog = printed(&reply(
        r#"[{"value":"default"},{"value":"claude-new-7","supportsEffort":true}]"#,
    ));
    assert_eq!(catalog.models, [info("claude-new-7", &[], None, true)]);
}

/// The default model of an account is reachable even when no other row
/// names it.
#[test]
fn the_default_row_adds_its_model_and_never_the_name_default() {
    let catalog = printed(&reply(
        r#"[{"value":"default","resolvedModel":"claude-opus-6"}]"#,
    ));
    assert_eq!(
        catalog.models,
        [info("claude-opus-6", &[], Some(1_000_000), false)]
    );
}

#[test]
fn the_reply_is_found_among_other_lines() {
    let other = r#"{"type":"system","subtype":"status"}"#;
    let another = r#"{"type":"control_response","response":{"subtype":"success","request_id":"r9","response":{"models":[{"value":"wrong"}]}}}"#;
    let catalog = printed(&format!("a warning\n{other}\n{another}\n{REPLY}"));
    assert_eq!(catalog.source, CatalogSource::Listed);
    assert!(catalog.find("wrong").is_none());
    assert!(catalog.find("claude-opus-5-6").is_some());
}

#[test]
fn the_request_runs_no_hook_and_leaves_no_session() {
    let platform = Arc::new(FakePlatform::new());
    platform.queue_run(Ok(output(0, REPLY, false)));
    adapter_on(Arc::clone(&platform)).models(WAIT).unwrap();

    let runs = platform.runs();
    assert_eq!(runs.len(), 1);
    let (command, timeout) = runs.first().unwrap();
    assert_eq!(command.program, "claude");
    assert_eq!(
        command.args,
        [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--safe-mode",
            "--no-session-persistence",
            "--strict-mcp-config",
        ]
    );
    assert_eq!(*timeout, WAIT);
    // One control request, and no user message, so no model runs.
    let stdin = String::from_utf8(command.stdin.clone().unwrap()).unwrap();
    assert_eq!(stdin.lines().count(), 1, "{stdin}");
    let line: serde_json::Value = serde_json::from_str(&stdin).unwrap();
    assert_eq!(
        line,
        serde_json::json!({
            "type": "control_request",
            "request_id": "teamwire-models",
            "request": { "subtype": "initialize" },
        })
    );
}

// ---- no list from the program ----

/// Asserts that `catalog` is the built-in list and that its reason holds
/// `why`.
fn assert_fell_back(catalog: &ModelCatalog, why: &str) {
    assert_eq!(catalog.source, CatalogSource::Builtin, "{why}");
    assert!(catalog.find("claude-sonnet-4-5").is_some(), "{why}");
    let reason = catalog.fallback.as_deref().unwrap_or_default();
    assert!(reason.contains(why), "{why:?} is not in {reason:?}");
}

#[test]
fn a_program_that_cannot_start_falls_back_with_the_reason() {
    let missing = PlatformError::new(PlatformErrorCode::NotFound, "claude: not found");
    assert_fell_back(&ran(Err(missing)), "claude: not found");
}

#[test]
fn a_failed_run_falls_back_even_with_a_reply_on_stdout() {
    assert_fell_back(&ran(Ok(output(3, REPLY, false))), "exited 3");
}

#[test]
fn a_timeout_falls_back_and_names_the_wait() {
    let out = output(RunOutput::TIMEOUT_EXIT, REPLY, true);
    assert_fell_back(&ran(Ok(out)), "no answer within 7s");
}

#[test]
fn output_without_a_model_list_falls_back_with_its_own_reason() {
    let error = r#"{"type":"control_response","response":{"subtype":"error","request_id":"teamwire-models","error":"no"}}"#;
    let no_list = r#"{"type":"control_response","response":{"subtype":"success","request_id":"teamwire-models","response":{}}}"#;
    for (stdout, why) in [
        (String::new(), "printed no reply"),
        ("not json\n[1]\n".to_owned(), "printed no reply"),
        (error.to_owned(), "refused"),
        (no_list.to_owned(), "no model list"),
        (reply("[]"), "names no model"),
        (reply(r#"[{"value":"default"}]"#), "names no model"),
        (reply(r#"{"opus":"claude-opus-5-6"}"#), "shape"),
        (reply(r#"["claude-opus-5-6"]"#), "shape"),
        (reply(r#"[{"resolvedModel":"claude-opus-5-6"}]"#), "shape"),
        (reply(r#"[{"value":" "}]"#), "shape"),
        (reply(r#"[{"value":"opus","resolvedModel":""}]"#), "shape"),
        (
            reply(r#"[{"value":"opus","supportsEffort":"yes"}]"#),
            "shape",
        ),
    ] {
        assert_fell_back(&printed(&stdout), why);
    }
}

/// The reply holds account details, so no reason may quote what the program
/// printed, on either stream.
#[test]
fn no_reason_quotes_what_the_program_printed() {
    let secret = "someone@example.com";
    let error = format!(
        r#"{{"type":"control_response","response":{{"subtype":"error","request_id":"teamwire-models","error":"{secret}"}}}}"#
    );
    let mut failed = output(1, secret, false);
    failed.stderr = secret.as_bytes().to_vec();
    for result in [
        failed,
        output(0, secret, false),
        output(0, &error, false),
        output(0, &reply(&format!(r#"["{secret}"]"#)), false),
        output(
            0,
            &reply(&format!(
                r#"[{{"value":"opus","supportsEffort":"{secret}"}}]"#
            )),
            false,
        ),
        output(RunOutput::TIMEOUT_EXIT, secret, true),
    ] {
        let reason = ran(Ok(result)).fallback.unwrap_or_default();
        assert!(!reason.is_empty());
        assert!(!reason.contains(secret), "{reason}");
    }
}

// ---- the built-in list ----

/// Claude Code starts only Claude models, so its every model value is of
/// the Claude family: the aliases, the full ids, and a name the core's
/// tables would not place (ADR 0056).
#[test]
fn every_claude_code_model_is_of_the_claude_family() {
    let adapter = adapter();
    for model in [
        "opus",
        "sonnet",
        "haiku",
        "fable",
        "claude-fable-5-2",
        "opusplan",
    ] {
        assert_eq!(adapter.model_family(model), ModelFamily::Claude, "{model}");
    }
    for row in &catalog().unwrap().models {
        assert_eq!(
            adapter.model_family(&row.id),
            ModelFamily::Claude,
            "{}",
            row.id
        );
    }
}

#[test]
fn the_list_is_fixed_and_says_so() {
    let catalog = catalog().unwrap();
    assert_eq!(catalog.source, CatalogSource::Builtin);
    assert!(!catalog.models.is_empty());
}

#[test]
fn every_alias_of_the_docs_resolves_to_its_current_model() {
    let catalog = catalog().unwrap();
    for (alias, id) in [
        ("fable", "claude-fable-5-2"),
        ("opus", "claude-opus-5-6"),
        ("sonnet", "claude-sonnet-5-6"),
        ("haiku", "claude-haiku-5-5"),
    ] {
        assert_eq!(catalog.find(alias).map(|m| m.id.as_str()), Some(id));
    }
}

#[test]
fn fable_5_2_has_1m_and_effort_and_the_older_fables_stay_without_an_alias() {
    let catalog = catalog().unwrap();
    let newest = catalog.find("claude-fable-5-2").unwrap();
    assert_eq!(newest.context_tokens, Some(1_000_000));
    assert!(newest.thinking);
    for id in ["claude-fable-5-1", "claude-fable-5"] {
        let model = catalog.find(id).unwrap();
        assert_eq!(model.id, id);
        assert!(model.aliases.is_empty(), "{id}");
    }
}

#[test]
fn the_5_6_models_have_1m_and_effort_and_the_5_5_ones_stay_without_an_alias() {
    let catalog = catalog().unwrap();
    for id in ["claude-opus-5-6", "claude-sonnet-5-6"] {
        let model = catalog.find(id).unwrap();
        assert_eq!(model.context_tokens, Some(1_000_000), "{id}");
        assert!(model.thinking, "{id}");
    }
    for id in ["claude-opus-5-5", "claude-sonnet-5-5"] {
        assert!(catalog.find(id).unwrap().aliases.is_empty(), "{id}");
    }
}

#[test]
fn every_listed_name_resolves_through_find() {
    let catalog = catalog().unwrap();
    for model in &catalog.models {
        for name in std::iter::once(&model.id).chain(&model.aliases) {
            assert_eq!(catalog.find(name).map(|m| &m.id), Some(&model.id), "{name}");
        }
    }
}

#[test]
fn the_4_5_models_are_listed_with_200k_and_no_effort_level() {
    let catalog = catalog().unwrap();
    for id in ["claude-haiku-4-5", "claude-opus-4-5", "claude-sonnet-4-5"] {
        let model = catalog.find(id).unwrap();
        assert_eq!(model.context_tokens, Some(200_000), "{id}");
        assert!(!model.thinking, "{id}");
    }
    for id in ["claude-haiku-5-5", "claude-opus-4-6", "claude-sonnet-4-6"] {
        assert!(catalog.find(id).unwrap().thinking, "{id}");
    }
}

#[test]
fn no_name_is_listed_twice() {
    let catalog = catalog().unwrap();
    let mut names: Vec<&String> = catalog
        .models
        .iter()
        .flat_map(|m| std::iter::once(&m.id).chain(&m.aliases))
        .collect();
    let all = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all);
}

#[test]
fn the_efforts_are_the_ones_the_effort_flag_takes() {
    assert_eq!(
        catalog().unwrap().efforts,
        ["low", "medium", "high", "xhigh", "max"]
    );
}

#[test]
fn a_mode_or_an_unlisted_name_does_not_resolve() {
    let catalog = catalog().unwrap();
    for name in ["default", "best", "opusplan", "gpt-6.1-sol", ""] {
        assert!(catalog.find(name).is_none(), "{name}");
    }
}
