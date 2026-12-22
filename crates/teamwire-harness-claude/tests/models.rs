//! `ClaudeCode::models`: the list the `claude` program reports, read from a
//! recorded reply, and the built-in list that stands in when the program
//! gives none.

use std::sync::Arc;
use std::time::Duration;

use teamwire_core::{
    CatalogSource, Harness, HarnessError, ModelCatalog, ModelFamily, ModelInfo, RunOutput,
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

/// The catalog when `claude` exits 0 and prints `stdout`.
fn printed(stdout: &str) -> ModelCatalog {
    let platform = Arc::new(FakePlatform::new());
    platform.queue_run(Ok(RunOutput {
        exit_code: 0,
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
        timed_out: false,
    }));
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
            info("claude-haiku-4-5-20251001", &[], small, false),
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
        ("opus", "claude-opus-5-5"),
        ("sonnet", "claude-sonnet-5-5"),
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
