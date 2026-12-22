//! The models Claude Code can start a member on, read from the `claude`
//! program.
//!
//! The program answers the `initialize` request of its stream-json input,
//! the one the Agent SDK sends, with the models this account can pick. No
//! prompt is sent, so no model runs. The adapter also carries a fixed list,
//! for when the program gives no answer. A model on that list may be out of
//! reach for this account, and its aliases resolve to other versions on
//! other providers.
//!
//! Never: put any part of the reply but its model rows in a value, an error
//! or a log. The reply also holds account details.

use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;
use teamwire_core::{CatalogSource, Command, ModelCatalog, ModelInfo, Platform};

use crate::fill::{disable_1m_from_env, model_window};

/// The values of `claude --effort`, lowest first (`claude --help`, Claude
/// Code 2.1.317).
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

const ONE_MILLION: u64 = 1_000_000;
const TWO_HUNDRED_THOUSAND: u64 = 200_000;

// The aliases and ids come from Claude Code's "Model configuration" page,
// the table of model aliases and the table of effort levels:
// https://code.claude.com/docs/en/model-config
// Read on 2026-11-03 (again, for the 4.5 models), on 2026-11-13 for
// Fable 5.2, and on 2026-12-22 for Opus 5.6 and Sonnet 5.6. This list is
// used only when the `claude` program gives none, so an entry it lacks costs
// a warning at launch, not a refusal.
//
// The page has `opus` resolve to Opus 5.6 and `sonnet` to Sonnet 5.6 on every
// provider it lists, from Claude Code v2.1.354. Opus 5.5 and Sonnet 5.5 stay
// reachable by id.
//
// The page says that, unless ANTHROPIC_DEFAULT_FABLE_MODEL is set, `fable`
// resolves to Fable 5.2 everywhere except Claude apps gateway sessions, which
// get Fable 5. This holds from Claude Code v2.1.321. Fable 5.1 and Fable 5
// stay reachable by id. The page gives every Fable model the effort levels
// `low` to `max` and the native 1M window.
//
// Left out on purpose: `default`, `best` and `opusplan`, which are modes or
// depend on the account rather than naming one model, and the `[1m]`
// suffix. The effort table on that page lists `low` to `max` for the 5.x
// models and Opus 4.7 and 4.8, and omits `xhigh` for Opus 4.6 and Sonnet 4.6;
// Claude Code runs a missing level as the highest level below it. The page
// says a model that table omits takes no effort, so the 4.5 models are
// `thinking: false`. The page names `claude-haiku-4-5` and
// `claude-sonnet-4-5` and gives the 1M window only to the models listed in
// its extended-context section, so the 4.5 models have 200K. `claude-opus-4-5`
// is not on the page; pi's claude-bridge list on this machine carries it.
//
// Each entry is the id, its alias if it has one, its context window, and
// whether it takes an effort level.
const MODELS: [(&str, Option<&str>, u64, bool); 17] = [
    ("claude-fable-5-2", Some("fable"), ONE_MILLION, true),
    ("claude-fable-5-1", None, ONE_MILLION, true),
    ("claude-fable-5", None, ONE_MILLION, true),
    ("claude-opus-5-6", Some("opus"), ONE_MILLION, true),
    ("claude-opus-5-5", None, ONE_MILLION, true),
    ("claude-opus-5", None, ONE_MILLION, true),
    ("claude-opus-4-8", None, ONE_MILLION, true),
    ("claude-opus-4-7", None, ONE_MILLION, true),
    ("claude-opus-4-6", None, TWO_HUNDRED_THOUSAND, true),
    ("claude-opus-4-5", None, TWO_HUNDRED_THOUSAND, false),
    ("claude-sonnet-5-6", Some("sonnet"), ONE_MILLION, true),
    ("claude-sonnet-5-5", None, ONE_MILLION, true),
    ("claude-sonnet-5", None, ONE_MILLION, true),
    ("claude-sonnet-4-6", None, TWO_HUNDRED_THOUSAND, true),
    ("claude-sonnet-4-5", None, TWO_HUNDRED_THOUSAND, false),
    ("claude-haiku-5-5", Some("haiku"), ONE_MILLION, true),
    ("claude-haiku-4-5", None, TWO_HUNDRED_THOUSAND, false),
];

/// The id of the one request, which its reply repeats.
const REQUEST_ID: &str = "teamwire-models";

/// The row that stands for the account's default model. The word is a
/// choice, not a model, so it is never listed.
const DEFAULT_ROW: &str = "default";

/// One row of the reply. The Agent SDK documents it as `ModelInfo`, where
/// `resolvedModel` is optional:
/// <https://code.claude.com/docs/en/agent-sdk/typescript>
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    /// What `--model` takes: an alias such as `opus`, or a full id.
    value: String,
    /// The full id `value` starts.
    resolved_model: Option<String>,
    /// Missing on a model that takes no effort level.
    supports_effort: Option<bool>,
}

impl Row {
    /// Whether every name the row gives is one `--model` could take.
    fn is_named(&self) -> bool {
        let named = |name: &str| !name.trim().is_empty();
        named(&self.value) && self.resolved_model.as_deref().is_none_or(named)
    }
}

/// The list the `claude` program reports, else the built-in one with the
/// reason.
pub(crate) fn catalog(
    platform: &dyn Platform,
    claude_bin: &str,
    timeout: Duration,
) -> ModelCatalog {
    let (source, fallback, models) = match listed(platform, claude_bin, timeout) {
        Ok(models) => (CatalogSource::Listed, None, models),
        Err(why) => (CatalogSource::Builtin, Some(why), builtin()),
    };
    ModelCatalog {
        source,
        fallback,
        models,
        efforts: EFFORTS.map(str::to_owned).to_vec(),
    }
}

/// The models the program reports, or why there are none. The reason never
/// quotes the program's output, on either stream.
fn listed(
    platform: &dyn Platform,
    claude_bin: &str,
    timeout: Duration,
) -> Result<Vec<ModelInfo>, String> {
    let out = platform
        .run(&request(claude_bin), timeout)
        .map_err(|e| format!("`claude` did not run: {e}"))?;
    if out.timed_out {
        return Err(format!("`claude` gave no answer within {timeout:?}"));
    }
    if out.exit_code != 0 {
        return Err(format!(
            "`claude` exited {} when asked for its models",
            out.exit_code
        ));
    }
    let models = merged(rows(&String::from_utf8_lossy(&out.stdout))?);
    if models.is_empty() {
        return Err("the reply of `claude` names no model".to_owned());
    }
    Ok(models)
}

/// The command that asks for the list. `--safe-mode` keeps the user's
/// hooks, plugins and MCP servers out of the run, teamwire's own hooks among
/// them, and `--no-session-persistence` leaves no session behind.
fn request(claude_bin: &str) -> Command {
    let line = serde_json::json!({
        "type": "control_request",
        "request_id": REQUEST_ID,
        "request": { "subtype": "initialize" },
    });
    Command::new(claude_bin)
        .args([
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
            "--verbose",
            "--safe-mode",
            "--no-session-persistence",
            "--strict-mcp-config",
        ])
        .stdin(format!("{line}\n"))
}

/// The model rows of the reply to our request, in the program's order.
fn rows(stdout: &str) -> Result<Vec<Row>, String> {
    let reply = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|doc| {
            doc.get("type").and_then(Value::as_str) == Some("control_response")
                && doc.pointer("/response/request_id").and_then(Value::as_str) == Some(REQUEST_ID)
        })
        .ok_or("`claude` printed no reply to the request for its models")?;
    if reply.pointer("/response/subtype").and_then(Value::as_str) == Some("error") {
        return Err("`claude` refused the request for its models".to_owned());
    }
    let models = reply
        .pointer("/response/response/models")
        .ok_or("the reply of `claude` holds no model list")?;
    // serde's own message can quote the value it could not read.
    Vec::<Row>::deserialize(models)
        .ok()
        .filter(|rows| rows.iter().all(Row::is_named))
        .ok_or_else(|| "the model list of `claude` has a shape teamwire does not know".to_owned())
}

/// One entry per model id, in the order the rows first name it. Several rows
/// can start one model: `default` and `opus` do.
fn merged(rows: Vec<Row>) -> Vec<ModelInfo> {
    let disable_1m = disable_1m_from_env();
    let mut models: Vec<ModelInfo> = Vec::new();
    for row in rows {
        let is_default = row.value == DEFAULT_ROW;
        let id = match row.resolved_model {
            Some(id) => id,
            None if is_default => continue,
            None => row.value.clone(),
        };
        let alias = (!is_default && row.value != id).then_some(row.value);
        let thinking = row.supports_effort.unwrap_or(false);
        if let Some(known) = models.iter_mut().find(|m| m.id == id) {
            known.thinking |= thinking;
            known
                .aliases
                .extend(alias.filter(|a| !known.aliases.contains(a)));
        } else {
            models.push(ModelInfo {
                context_tokens: model_window(&id, disable_1m),
                id,
                aliases: alias.into_iter().collect(),
                provider: None,
                thinking,
            });
        }
    }
    name_without_dates(&mut models);
    models
}

/// Gives each model whose id ends in a date the undated name as an alias.
/// `claude` reports `claude-haiku-4-5-20251001`, while Claude Code's docs, and
/// so a spec, write `claude-haiku-4-5`. A name some row already uses stays
/// with that row.
fn name_without_dates(models: &mut [ModelInfo]) {
    for i in 0..models.len() {
        let Some(name) = models.get(i).and_then(|m| undated(&m.id)) else {
            continue;
        };
        let name = name.to_owned();
        let used = models
            .iter()
            .any(|m| m.id == name || m.aliases.contains(&name));
        if let Some(model) = models.get_mut(i).filter(|_| !used) {
            model.aliases.push(name);
        }
    }
}

/// `id` without the `-YYYYMMDD` it ends in. `None` when it ends in no date.
fn undated(id: &str) -> Option<&str> {
    let (name, date) = id.rsplit_once('-')?;
    let is_date = date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit());
    (is_date && !name.is_empty()).then_some(name)
}

/// The fixed list, for when the program gives none.
fn builtin() -> Vec<ModelInfo> {
    MODELS
        .iter()
        .map(|(id, alias, context, thinking)| ModelInfo {
            id: (*id).to_owned(),
            aliases: alias.iter().map(|a| (*a).to_owned()).collect(),
            provider: None,
            context_tokens: Some(*context),
            thinking: *thinking,
        })
        .collect()
}
