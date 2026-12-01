//! The input of each tool: the shapes `tools/list` publishes as JSON schema
//! and the handlers read.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct SendInput {
    /// The team. The lead names it; a member's own team is implied.
    pub(crate) team: Option<String>,
    /// Roles or "lead" in this team; "role@team" or "lead@team" in another team.
    pub(crate) to: Vec<String>,
    /// notice, finding, question, answer; the lead may also send reprompt and note,
    /// to its own team only. A lead sends no notice.
    #[serde(rename = "type")]
    pub(crate) kind: String,
    /// The message: at most 600 characters for a notice, 800 for a finding,
    /// question or answer. Longer detail belongs in your report file.
    pub(crate) text: String,
    /// Required for a notice: the commit the notice is about.
    pub(crate) commit: Option<String>,
    /// Required for an answer: the display id of the question.
    pub(crate) re: Option<String>,
    /// An idempotency key: the same key never makes a second message.
    pub(crate) key: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct ResendInput {
    pub(crate) team: Option<String>,
    /// The display id of the message, such as m014.
    pub(crate) id: String,
    /// Roles to retry; default is every resendable recipient.
    pub(crate) to: Option<Vec<String>>,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct InboxInput {
    pub(crate) team: Option<String>,
    /// Also return read messages, and mark nothing.
    #[serde(default)]
    pub(crate) all: bool,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct AckInput {
    pub(crate) team: Option<String>,
    /// Display ids, such as m014.
    pub(crate) ids: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct DoneInput {
    pub(crate) team: Option<String>,
    /// done, blocked or failed.
    pub(crate) status: String,
    /// One line, up to 2000 characters.
    pub(crate) summary: String,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct TeamOnly {
    /// The team. The lead names it; a member's own team is implied.
    pub(crate) team: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct MembersInput {
    /// The team. The lead names it; a member's own team is implied. Read from
    /// the raw arguments before the store opens; the field puts it in the schema.
    #[serde(rename = "team")]
    pub(crate) _team: Option<String>,
    /// Another team whose members to list, such as one found with `team_teams`.
    pub(crate) of: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct LogInput {
    pub(crate) team: Option<String>,
    /// Only messages to or from this role.
    pub(crate) role: Option<String>,
    /// At most this many rows; default 50.
    pub(crate) limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[expect(
    dead_code,
    reason = "`team` is read from the raw arguments before the store opens; the field puts it in the schema"
)]
pub(crate) struct DecisionsInput {
    /// The caller's team; the lead names it.
    pub(crate) team: Option<String>,
    /// The team to read, running or its newest archive. Default: the caller's own
    /// team, when `grep` is not given.
    pub(crate) of: Option<String>,
    /// Only this member.
    pub(crate) role: Option<String>,
    /// Only teams with this ticket ref: `provider:id`, or a bare id under any provider.
    #[serde(rename = "ref")]
    pub(crate) reference: Option<String>,
    /// Only blocks whose text contains this, ignoring case. Reaches every running
    /// team and every archive unless `of` is given.
    pub(crate) grep: Option<String>,
    /// At most this many blocks; default 50. The result says `truncated` when more matched.
    pub(crate) limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FactsInput {
    /// The caller's team; the lead names it, a member's own team is implied.
    /// Read from the raw arguments before the store opens; the field puts
    /// it in the schema.
    #[serde(rename = "team")]
    pub(crate) _team: Option<String>,
    /// The repository to read, as an absolute path. Default: your own.
    /// Read from the raw arguments, like `team`.
    #[serde(rename = "repo")]
    pub(crate) _repo: Option<String>,
    /// team, repository or machine.
    pub(crate) scope: Option<String>,
    /// fact or decision.
    pub(crate) kind: Option<String>,
    /// observed, read, reported or checked.
    pub(crate) grade: Option<String>,
    /// Statuses to keep, in place of the default `current`: current, suspect,
    /// contradicted, old, proposed, retired, rejected, purged.
    #[serde(default)]
    pub(crate) status: Vec<String>,
    /// Keep facts with an anchor at or under one of these paths.
    #[serde(default)]
    pub(crate) paths: Vec<String>,
    /// Keep the entries your team wrote, of any scope, in place of the
    /// default set (your repository, the machine and your team).
    #[serde(default)]
    pub(crate) by_team: bool,
    /// Only entries whose team carried this ticket ref.
    #[serde(rename = "ref")]
    pub(crate) reference: Option<String>,
    /// Only entries whose text contains this, ignoring case.
    pub(crate) grep: Option<String>,
    /// One entry by display id (f001) or ULID, whatever its status.
    pub(crate) id: Option<String>,
    /// With `id`: every revision and check, not only the newest.
    #[serde(default)]
    pub(crate) history: bool,
    /// Work out status at this commit of the repository read.
    pub(crate) at: Option<String>,
    /// At most this many entries; default 30.
    pub(crate) limit: Option<usize>,
}

/// The evidence of a revision. Which fields a grade needs: `observed` takes
/// `command`, `exit_code`, `commit` and `output`; `read` takes `commit` and
/// `cites`; `reported` takes `source`; a decision takes `decided_by` and
/// `decided_on`.
#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields)]
pub(crate) struct EvidenceInput {
    /// observed: the command that showed it, one line.
    pub(crate) command: Option<String>,
    /// observed: that command's exit code.
    pub(crate) exit_code: Option<i32>,
    /// observed and read: the commit it holds at.
    pub(crate) commit: Option<String>,
    /// observed: the end of the command's output.
    pub(crate) output: Option<String>,
    /// read: citations `path:line`; each cited path becomes an anchor.
    #[serde(default)]
    pub(crate) cites: Vec<String>,
    /// reported: who or what said it.
    pub(crate) source: Option<String>,
    /// A decision: user or lead.
    pub(crate) decided_by: Option<String>,
    /// A decision: the day, YYYY-MM-DD.
    pub(crate) decided_on: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FactInput {
    /// The caller's team; the lead names it, a member's own team is implied.
    /// Read from the raw arguments before the store opens; the field puts
    /// it in the schema.
    #[serde(rename = "team")]
    pub(crate) _team: Option<String>,
    /// add, update, retire, accept or reject.
    pub(crate) op: String,
    /// The entry, for every op but add: a display id (f001) or ULID.
    pub(crate) id: Option<String>,
    /// add: fact or decision.
    pub(crate) kind: Option<String>,
    /// add: team, repository or machine.
    pub(crate) scope: Option<String>,
    /// add and update: one line, at most 300 characters.
    pub(crate) text: Option<String>,
    /// A fact's grade: observed, read or reported.
    pub(crate) grade: Option<String>,
    pub(crate) evidence: Option<EvidenceInput>,
    /// Repository paths the fact depends on, at your HEAD.
    pub(crate) anchors: Option<Vec<String>>,
    /// One shell command line that exits 0 while the fact holds.
    pub(crate) recheck: Option<String>,
    /// retire and reject: why.
    pub(crate) reason: Option<String>,
    /// retire: the entry that takes its place.
    pub(crate) replaced_by: Option<String>,
    /// The repository the entry belongs to, as an absolute path. Default:
    /// your own. Read from the raw arguments, like `team`.
    #[serde(rename = "repo")]
    pub(crate) _repo: Option<String>,
    /// add: an idempotency key; a second add with it returns the first entry.
    pub(crate) key: Option<String>,
    /// add: store it as proposed. The facts-only server only.
    #[serde(default)]
    pub(crate) propose: bool,
}

/// The input schema of a tool, for `tools/list`.
pub(crate) fn input_schema(tool: &str) -> Option<JsonObject> {
    fn of<T: JsonSchema>() -> Option<JsonObject> {
        schemars::schema_for!(T).as_object().cloned()
    }
    match tool {
        "team_send" => of::<SendInput>(),
        "team_resend" => of::<ResendInput>(),
        "team_inbox" => of::<InboxInput>(),
        "team_ack" => of::<AckInput>(),
        "team_done" => of::<DoneInput>(),
        "team_status" | "team_teams" => of::<TeamOnly>(),
        "team_members" => of::<MembersInput>(),
        "team_log" => of::<LogInput>(),
        "team_decisions" => of::<DecisionsInput>(),
        "team_facts" => of::<FactsInput>(),
        "team_fact" => of::<FactInput>(),
        _ => None,
    }
}
