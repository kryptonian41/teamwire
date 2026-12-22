//! The command line as clap sees it: every subcommand's arguments.
//!
//! Never: hold logic. Each command's file reads its own struct.

use std::path::PathBuf;
use std::time::Duration;

use clap::{ArgGroup, Args, Parser, Subcommand};

mod ask;
mod evidence;
mod facts;
mod install;
mod progress;

pub(crate) use ask::{AnswerArgs, AskArgs, AsksArgs};
pub(crate) use evidence::{
    EvidenceApplyArgs, EvidenceArgs, EvidenceCheckArgs, EvidenceCommand, EvidencePullArgs,
    EvidenceRefreshArgs,
};
pub(crate) use facts::{
    FactsAcceptArgs, FactsAddArgs, FactsArgs, FactsCheckArgs, FactsCommand, FactsListArgs,
    FactsReasonArgs, FactsRetireArgs, FactsShowArgs, FactsUpdateArgs, RevisionFlags, WriteFlags,
};
pub(crate) use install::InstallArgs;
pub(crate) use progress::ProgressArgs;

#[derive(Parser)]
#[command(
    name = "teamwire",
    version = teamwire_store::WRITER_VERSION,
    about = "Runs teams of coding agents: launch, messages, completions, watch, verify, close."
)]
pub(crate) struct Cli {
    #[command(flatten)]
    pub(crate) global: Global,
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// Flags every subcommand takes.
#[derive(Args)]
pub(crate) struct Global {
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        help = "State directory. Overrides $TEAMWIRE_HOME (default ~/.teamwire)."
    )]
    pub(crate) home: Option<PathBuf>,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Validate a team spec, then start its members.
    Launch(LaunchArgs),
    /// Resume the lead and the members of a team whose sessions are gone.
    Reopen(ReopenArgs),
    /// Give one member a fresh session in the same seat, or print the guide
    /// a member follows before one.
    Handoff(HandoffArgs),
    /// Print one line when something needs the lead, until the team completes.
    Watch(WatchArgs),
    /// Open an AFK run: a team with a time budget and no members yet.
    Afk(AfkArgs),
    /// Show teams, or one team's members, messages and results. Reads only.
    Status(StatusArgs),
    /// Select the live terminal pane of the lead or a member.
    Focus {
        team: String,
        /// Member role or 'lead'.
        #[arg(long)]
        role: String,
        /// Also activate the dashboard's terminal application on macOS.
        #[arg(long)]
        foreground: bool,
    },
    /// Run each member's check and the diff rules; print a verdict per member.
    Verify(VerifyArgs),
    /// Change one running member's check or owns, and tell it.
    Amend(AmendArgs),
    /// Show a member's dialog, or answer its permission dialog (lead).
    Dialog(DialogArgs),
    /// Close the team, or remove one member, in the fixed order.
    Close(CloseArgs),
    /// Send one message.
    Send(SendArgs),
    /// Retry one stored message to the recipients it did not reach.
    Resend(ResendArgs),
    /// Record that the lead read results it was not typed (lead).
    Received(ReceivedArgs),
    /// Every message with its delivery state.
    Log(LogArgs),
    /// Store a question for the user, or withdraw one (lead)
    Ask(AskArgs),
    /// The open questions for the user, of every open team or one. Reads only.
    Asks(AsksArgs),
    /// Store the user's answer to one ask and type it to the team's lead
    Answer(AnswerArgs),
    /// Save where the team's work stands (lead), or print the newest update
    Progress(ProgressArgs),
    /// The "Decisions I made" blocks of members' reports. Reads only.
    Decisions(DecisionsArgs),
    /// The fact sheet: graded facts and dated decisions, kept across teams.
    Facts(FactsArgs),
    /// Record this session as the team's lead, or hand this lead's teams to
    /// a fresh lead session.
    Lead(LeadArgs),
    /// Watch GitHub pull-request checks until every PR is done.
    #[command(name = "pr-watch")]
    PrWatch(PrWatchArgs),
    /// List the team shapes, or print one.
    Preset(PresetArgs),
    /// Spec-kit helpers. Read only.
    Speckit(SpeckitArgs),
    /// The models a harness reaches, and with `--for` the evidence for one
    /// task class. Reads only.
    Models(ModelsArgs),
    /// Your copy of the model evidence: check it, show it, or pull
    /// teamwire's newest.
    Evidence(EvidenceArgs),
    /// Record that you are done, blocked or failed (members).
    Done(DoneArgs),
    /// Print unread messages and mark them read (members).
    Inbox(InboxArgs),
    /// Mark messages read without printing them (members).
    Ack(AckArgs),
    /// The team roster, of your own team or any other.
    Members(MembersArgs),
    /// Every team on this machine with its state and members. Reads only.
    Teams(TeamsArgs),
    /// Hook entry points, started by a harness.
    Hook(HookArgs),
    /// The stdio MCP server, started by a harness.
    Mcp(McpArgs),
    /// Read-only checks of the state, the disk and the tools teamwire needs.
    Doctor(DoctorArgs),
    /// Install the lead setup: the plugin `teamwire@teamwire`, with the skill,
    /// the lead's MCP server and the Stop hook.
    Install(InstallArgs),
    /// Remove the plugin `teamwire@teamwire` that `install` wrote.
    Uninstall(UninstallArgs),
    /// Every record of a team as JSON lines.
    Export(ExportArgs),
    /// A team's event rows, oldest first, from its store or an archive. Reads only.
    Events(EventsArgs),
    /// Local metrics from the event rows, or the OpenTelemetry export.
    Metrics(MetricsArgs),
    /// Make the user key when it is missing and print its path. The key
    /// proves `teamwire send --from user` (ADR 0040).
    #[command(name = "user-key")]
    UserKey,
    /// Manage the background dashboard for this state directory.
    #[command(subcommand)]
    Ui(UiCommand),
    /// The binary's version and the schema version it writes.
    Version,
}

#[derive(Subcommand)]
pub(crate) enum UiCommand {
    /// Start the dashboard, or print the running dashboard URL.
    Start(UiOptions),
    /// Stop the managed dashboard if it is running.
    Stop,
    /// Stop the managed dashboard and start a fresh one.
    Restart(UiOptions),
}

#[derive(Args)]
pub(crate) struct UiOptions {
    /// Loopback port for a new server (default 7878).
    #[arg(long)]
    pub(crate) port: Option<std::num::NonZeroU16>,
}

#[derive(Args)]
pub(crate) struct AfkArgs {
    #[command(subcommand)]
    pub(crate) command: AfkCommand,
}

#[derive(Subcommand)]
pub(crate) enum AfkCommand {
    /// Create the run's team, copy the task into it and take the sleep hold (lead).
    Start(AfkStartArgs),
}

#[derive(Args)]
pub(crate) struct AfkStartArgs {
    /// The run's team name.
    #[arg(long, value_name = "NAME")]
    pub(crate) team: String,
    /// The team's title, at most 28 characters.
    #[arg(long, value_name = "TITLE")]
    pub(crate) title: String,
    /// The task file; the run keeps a copy as afk/task.md.
    #[arg(long, value_name = "FILE")]
    pub(crate) task: PathBuf,
    /// How long the run may start new implementers: a whole number and h or m.
    #[arg(long, value_name = "DURATION", default_value = "8h", value_parser = parse_budget)]
    pub(crate) budget: Duration,
}

/// `8h` or `90m`: a positive whole number, then `h` or `m`.
fn parse_budget(text: &str) -> Result<Duration, String> {
    let bad = || {
        format!(
            "{text:?} is not a budget: write a positive whole number and h or m, such as 8h or 90m"
        )
    };
    let (number, per) = if let Some(n) = text.strip_suffix('h') {
        (n, 3600)
    } else if let Some(n) = text.strip_suffix('m') {
        (n, 60)
    } else {
        return Err(bad());
    };
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let count: u64 = number.parse().map_err(|_| bad())?;
    match count.checked_mul(per) {
        Some(secs) if secs > 0 => Ok(Duration::from_secs(secs)),
        _ => Err(bad()),
    }
}

#[derive(Args)]
pub(crate) struct LaunchArgs {
    /// Add members to a running team.
    #[arg(long)]
    pub(crate) add: bool,
    /// Validate and print the plan; touch nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Read the spec from FILE instead of stdin.
    #[arg(long, value_name = "FILE")]
    pub(crate) spec: Option<PathBuf>,
}

#[derive(Args)]
pub(crate) struct ReopenArgs {
    pub(crate) team: String,
    /// Reopen only this member; the lead is left alone.
    #[arg(long, value_name = "R")]
    pub(crate) role: Option<String>,
    /// Print what would be reopened; open and write nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Bring back a team that `teamwire close` closed: from its kept state
    /// folder, else from its newest archive. The calling session becomes the
    /// team's lead.
    #[arg(long)]
    pub(crate) restore: bool,
    /// With --restore: the archive to restore, a folder name under
    /// `$TEAMWIRE_HOME/archive/`.
    #[arg(long, value_name = "DIR", requires = "restore")]
    pub(crate) archive: Option<String>,
    /// Add a worktree back even when its branch has commits after its
    /// recorded tip; `teamwire verify` then counts them as the member's own.
    #[arg(long)]
    pub(crate) accept_moved: bool,
    /// The setup command for a worktree added back, when the store records
    /// none for the member.
    #[arg(long, value_name = "CMD")]
    pub(crate) setup: Option<String>,
}

#[derive(Args)]
pub(crate) struct HandoffArgs {
    #[arg(required_unless_present = "guide")]
    pub(crate) team: Option<String>,
    /// The member that gets a fresh session.
    #[arg(long, value_name = "R", required_unless_present = "guide")]
    pub(crate) role: Option<String>,
    /// Print the steps; close, open and write nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Print the guide a member follows to write its handoff document. Needs
    /// no team.
    #[arg(long, conflicts_with_all = ["team", "role", "dry_run"])]
    pub(crate) guide: bool,
}

#[derive(Args)]
pub(crate) struct WatchArgs {
    pub(crate) team: String,
    /// Seconds between polls.
    #[arg(long, value_name = "SECONDS", default_value_t = 20)]
    pub(crate) interval: u64,
    /// Run one poll and exit.
    #[arg(long)]
    pub(crate) once: bool,
}

#[derive(Args)]
pub(crate) struct StatusArgs {
    pub(crate) team: Option<String>,
    /// Also print the command that resumes this member's session.
    #[arg(long, value_name = "R")]
    pub(crate) role: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct VerifyArgs {
    pub(crate) team: String,
    #[arg(long, value_name = "R")]
    pub(crate) role: Option<String>,
    /// Waive one flag of one member at its current HEAD.
    #[arg(long, value_name = "FLAG", requires_all = ["reason", "role"])]
    pub(crate) waive: Option<String>,
    /// Why the flag is waived.
    #[arg(long, value_name = "TEXT", requires = "waive")]
    pub(crate) reason: Option<String>,
    /// Also run the database integrity check and check every message hash.
    #[arg(long)]
    pub(crate) deep: bool,
    /// Rewrite missing or differing comms/ copies from the store; outbox/
    /// copies are reported, never rewritten.
    #[arg(long)]
    pub(crate) repair_files: bool,
    /// Run no check: say whether the clone at DIR is on the commit the
    /// newest verify of --role recorded, and that record is still the
    /// member's newest commit. A closer runs it before it takes evidence.
    #[arg(long, value_name = "DIR", requires = "role", conflicts_with_all = ["waive", "deep", "repair_files"])]
    pub(crate) pinned_in: Option<PathBuf>,
}

#[derive(Args)]
#[command(group(ArgGroup::new("change").required(true).multiple(true).args(["check", "owns"])))]
pub(crate) struct AmendArgs {
    pub(crate) team: String,
    /// The member to amend.
    #[arg(long, value_name = "R", required = true)]
    pub(crate) role: String,
    /// The new check command; it replaces the old one.
    #[arg(long, value_name = "CMD")]
    pub(crate) check: Option<String>,
    /// One owns pattern; repeat the flag for each. The patterns given replace
    /// the whole list. A value is never split on commas, so a brace glob
    /// stays whole.
    #[arg(long, value_name = "PATTERN")]
    pub(crate) owns: Vec<String>,
    /// Why. It starts the note the member gets.
    #[arg(long, value_name = "TEXT", required = true)]
    pub(crate) reason: String,
}

#[derive(Args)]
pub(crate) struct DialogArgs {
    #[command(subcommand)]
    pub(crate) command: DialogCommand,
}

#[derive(Subcommand)]
pub(crate) enum DialogCommand {
    /// Print a member's dialog, the whole call it asks for and its screen.
    /// Changes nothing.
    Show(DialogShowArgs),
    /// Answer a member's permission dialog: allow this one call, or deny it
    /// with a reason the member reads (lead).
    Answer(DialogAnswerArgs),
}

#[derive(Args)]
pub(crate) struct DialogShowArgs {
    pub(crate) team: String,
    /// The member whose dialog to show.
    #[arg(long, value_name = "R")]
    pub(crate) role: String,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
#[command(group(ArgGroup::new("verdict").required(true).args(["approve", "deny"])))]
pub(crate) struct DialogAnswerArgs {
    pub(crate) team: String,
    /// The member whose dialog to answer.
    #[arg(long, value_name = "R")]
    pub(crate) role: String,
    /// The dialog id from the watch line or `dialog show`.
    #[arg(long, value_name = "ID")]
    pub(crate) id: String,
    /// Allow this one call.
    #[arg(long)]
    pub(crate) approve: bool,
    /// Deny this call.
    #[arg(long)]
    pub(crate) deny: bool,
    /// Why. A denial's reason is what the member reads.
    #[arg(long, value_name = "TEXT")]
    pub(crate) reason: String,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one command-line flag of `teamwire close`"
)]
pub(crate) struct CloseArgs {
    pub(crate) team: String,
    /// Remove one member instead of closing the team.
    #[arg(long, value_name = "R")]
    pub(crate) role: Option<String>,
    /// Allow removing a busy member.
    #[arg(long)]
    pub(crate) stop: bool,
    /// Remove an implementer without a clean verify, and print why.
    #[arg(long)]
    pub(crate) unverified: bool,
    /// Print the plan; change nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Leave the team's state directory in place, marked closed.
    #[arg(long)]
    pub(crate) keep_state: bool,
    /// Put the archive in DIR.
    #[arg(long, value_name = "DIR")]
    pub(crate) archive_to: Option<PathBuf>,
    /// Clear a close lock whose owner pid is dead, and nothing else.
    #[arg(long)]
    pub(crate) clear_stale_lock: bool,
    /// A result the close requires, as ROLE:GEN:STATUS, such as api:4:done.
    /// Repeat it for each result. The close refuses unless the member is in
    /// that generation and its newest result there has that status.
    #[arg(long, value_name = "ROLE:GEN:STATUS", conflicts_with_all = ["role", "abandon", "clear_stale_lock"])]
    pub(crate) expect: Vec<String>,
    /// Close the team as it is, on purpose: past a member's blocked, failed
    /// or unfinished current generation and a refused newest send by the
    /// lead. WHY is recorded as a close step.
    #[arg(long, value_name = "WHY", conflicts_with_all = ["role", "clear_stale_lock"])]
    pub(crate) abandon: Option<String>,
}

#[derive(Args)]
#[command(group(ArgGroup::new("body").required(true).args(["text", "file"])))]
pub(crate) struct SendArgs {
    #[arg(
        env = "TEAMWIRE_TEAM",
        help = "The team. A member's defaults to $TEAMWIRE_TEAM."
    )]
    pub(crate) team: String,
    /// Recipients, separated by commas: a role or lead in this team, or
    /// role@team or lead@team in another team.
    #[arg(long, value_name = "ROLES", value_delimiter = ',', required = true)]
    pub(crate) to: Vec<String>,
    /// notice, finding, question, answer, reprompt or note.
    #[arg(long = "type", value_name = "TYPE")]
    pub(crate) kind: String,
    /// The message: at most 600 characters for a notice, 800 for a finding,
    /// question or answer.
    #[arg(long, value_name = "TEXT")]
    pub(crate) text: Option<String>,
    /// Read the message text from PATH.
    #[arg(long, value_name = "PATH")]
    pub(crate) file: Option<PathBuf>,
    /// Required for a notice: the commit it announces.
    #[arg(long, value_name = "SHA")]
    pub(crate) commit: Option<String>,
    /// Required for an answer: the question's id.
    #[arg(long, value_name = "ID")]
    pub(crate) re: Option<String>,
    /// Idempotency key: the same key never makes a second message.
    #[arg(long, value_name = "KEY")]
    pub(crate) key: Option<String>,
    #[arg(
        long,
        value_name = "ROLE|lead|user",
        env = "TEAMWIRE_ROLE",
        help = "The sender: your role, lead, or user (with $TEAMWIRE_USER_KEY). A member's defaults to $TEAMWIRE_ROLE."
    )]
    pub(crate) from: Option<String>,
}

#[derive(Args)]
pub(crate) struct ReceivedArgs {
    pub(crate) team: String,
    /// The members whose newest result, and the message ids (`m008`) of the
    /// messages to the lead, that the lead read from its file.
    #[arg(value_name = "ROLE|ID", required = true)]
    pub(crate) roles: Vec<String>,
}

#[derive(Args)]
pub(crate) struct ResendArgs {
    pub(crate) team: String,
    /// The message's display id, such as m014.
    pub(crate) id: String,
    /// Only these recipients, separated by commas.
    #[arg(long, value_name = "ROLES", value_delimiter = ',')]
    pub(crate) to: Option<Vec<String>>,
}

#[derive(Args)]
pub(crate) struct LogArgs {
    pub(crate) team: String,
    /// Only messages to or from this role.
    #[arg(long)]
    pub(crate) role: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct DecisionsArgs {
    /// The team: its running database, else its newest archive.
    pub(crate) team: Option<String>,
    /// Only this member.
    #[arg(long, value_name = "R")]
    pub(crate) role: Option<String>,
    /// Only blocks whose text contains TEXT, ignoring case; reaches every
    /// running team and every archive.
    #[arg(long, value_name = "TEXT")]
    pub(crate) grep: Option<String>,
    /// Only teams with this ticket ref: `provider:id`, or a bare id under any provider.
    #[arg(long = "ref", value_name = "REF")]
    pub(crate) reference: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one command-line flag of `teamwire lead`"
)]
#[command(group(
    ArgGroup::new("action")
        .required(true)
        .args(["adopt", "handoff", "handoff_guide", "missed"])
))]
pub(crate) struct LeadArgs {
    /// Record the calling session as this team's lead.
    #[arg(long, value_name = "TEAM")]
    pub(crate) adopt: Option<String>,
    /// Hand every open team this session leads to a fresh lead session in a
    /// pane beside this one (ADR 0051). Run it as the last action of a turn:
    /// it closes this pane.
    #[arg(long)]
    pub(crate) handoff: bool,
    /// Print what the handoff document holds and where to write it.
    #[arg(long)]
    pub(crate) handoff_guide: bool,
    /// For a new lead after a handoff: list each result and message that
    /// may have reached the old lead while it handed off. Reads only.
    #[arg(long)]
    pub(crate) missed: bool,
    /// With --handoff: print the teams, the panes and the new lead's command
    /// line, and change nothing.
    // `requires = "handoff"` would count the switch's default as given.
    #[arg(long, conflicts_with_all = ["adopt", "handoff_guide", "missed"])]
    pub(crate) dry_run: bool,
}

#[derive(Args)]
pub(crate) struct PrWatchArgs {
    #[arg(short = 'R', long = "repo", value_name = "OWNER/REPO")]
    pub(crate) repo: String,
    /// Seconds between polls.
    #[arg(short = 'i', long = "interval", value_name = "SECONDS")]
    pub(crate) interval: Option<u64>,
    #[arg(value_name = "PR", required = true)]
    pub(crate) prs: Vec<u64>,
}

#[derive(Args)]
pub(crate) struct DoctorArgs {
    /// The branch or commit members start from. The spec-kit lines read the
    /// files in this commit, since a worktree is cut from it.
    #[arg(long, value_name = "REF", default_value = "HEAD")]
    pub(crate) base: String,
}

#[derive(Args)]
pub(crate) struct UninstallArgs {
    /// Print the changes without making them.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Also remove a marketplace `teamwire` from another source, an edited old
    /// skill, or a foreign MCP entry.
    #[arg(long)]
    pub(crate) force: bool,
}

#[derive(Args)]
pub(crate) struct PresetArgs {
    pub(crate) name: Option<String>,
}

#[derive(Args)]
pub(crate) struct SpeckitArgs {
    #[command(subcommand)]
    pub(crate) command: SpeckitCommand,
}

#[derive(Subcommand)]
pub(crate) enum SpeckitCommand {
    /// Read a spec-kit `tasks.md`: the files phases and stories share, the
    /// tasks that can run apart, and a DRAFT `owns` list per story.
    Draft(SpeckitDraftArgs),
}

#[derive(Args)]
pub(crate) struct SpeckitDraftArgs {
    /// The feature's `tasks.md`.
    #[arg(value_name = "TASKS_MD")]
    pub(crate) tasks: PathBuf,
    /// The repository to search for files that name a task path. Default:
    /// the git top level of the folder that holds `tasks.md`.
    #[arg(long, value_name = "DIR")]
    pub(crate) repo: Option<PathBuf>,
    /// One glob of tracked files to leave out of the mention search, such
    /// as a folder of archived records; repeat the flag for each. Matched
    /// as verify matches `owns`. Task paths still resolve against every
    /// tracked file.
    #[arg(long, value_name = "PATTERN")]
    pub(crate) exclude: Vec<String>,
}

#[derive(Args)]
pub(crate) struct ModelsArgs {
    /// The harness whose models to list. Without it, the harness of the
    /// session that runs the command, as `launch` picks the lead's.
    #[arg(long, value_name = "ID")]
    pub(crate) harness: Option<String>,
    /// Also show the public evidence and the past teams' outcomes for this
    /// task class.
    #[arg(long = "for", value_name = "CLASS")]
    pub(crate) class: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct DoneArgs {
    /// done, blocked or failed.
    #[arg(long)]
    pub(crate) status: String,
    #[arg(long, value_name = "TEXT")]
    pub(crate) summary: String,
}

#[derive(Args)]
pub(crate) struct InboxArgs {
    /// Also show read messages, and mark nothing.
    #[arg(long)]
    pub(crate) all: bool,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct AckArgs {
    #[arg(value_name = "ID", required = true)]
    pub(crate) ids: Vec<String>,
}

#[derive(Args)]
pub(crate) struct MembersArgs {
    pub(crate) team: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct TeamsArgs {
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct HookArgs {
    #[command(subcommand)]
    pub(crate) hook: HookCommand,
}

/// The `claude-*` names do what the harness-neutral names do (ADR 0023
/// lines 133-136): settings written by an older launch spell them, and the
/// Claude adapter still writes them.
#[derive(Subcommand)]
pub(crate) enum HookCommand {
    /// A member's turn-end (Stop) hook, on the member's own harness.
    TurnEnd(HookTarget),
    #[command(about = "A member's PostToolUse hook, on the member's own harness.")]
    PostTool(HookTarget),
    #[command(
        about = "A member's PermissionRequest hook: record the call, wait for the lead's answer, print it."
    )]
    Permission(HookTarget),
    #[command(about = "The lead's Stop hook, on the named harness.")]
    LeadStop(LeadHookArgs),
    #[command(
        about = "The lead's tool hook, on the named harness: a note when the lead does a member's work."
    )]
    LeadTool(LeadHookArgs),
    /// A member's Stop hook: hold once for gaps or unread messages, else deliver the result.
    ClaudeStop(HookTarget),
    #[command(about = "A member's PostToolUse hook: remind it of unread message ids.")]
    ClaudePostTool(HookTarget),
    #[command(
        about = "The lead's Stop hook: hold once when a team has working members and no watch."
    )]
    ClaudeLeadStop,
}

/// Which harness's input a lead hook reads; `claude-code` when absent.
#[derive(Args)]
pub(crate) struct LeadHookArgs {
    #[arg(long)]
    pub(crate) harness: Option<String>,
}

/// Who the hook runs for. The per-run settings put both in the command.
#[derive(Args)]
pub(crate) struct HookTarget {
    #[arg(long)]
    pub(crate) team: Option<String>,
    #[arg(long)]
    pub(crate) role: Option<String>,
}

#[derive(Args)]
#[command(group(ArgGroup::new("caller").required(true).args(["team", "lead", "facts"])))]
pub(crate) struct McpArgs {
    #[arg(long, requires = "role")]
    pub(crate) team: Option<String>,
    #[arg(long)]
    pub(crate) role: Option<String>,
    /// The member's token. Never printed. Without it the server reads
    /// `TEAMWIRE_TOKEN`, which keeps the token out of the process list.
    #[arg(long)]
    pub(crate) token: Option<String>,
    /// Serve the lead, proven by its harness session.
    #[arg(long, conflicts_with_all = ["team", "role", "token"])]
    pub(crate) lead: bool,
    /// Serve only `team_facts` and `team_fact`, for the user, with no team.
    /// The working directory is the repository a call names no `repo` for.
    #[arg(long, conflicts_with_all = ["team", "role", "token", "lead"])]
    pub(crate) facts: bool,
}

#[derive(Args)]
pub(crate) struct ExportArgs {
    pub(crate) team: String,
    /// Write to FILE instead of stdout.
    #[arg(long, value_name = "FILE")]
    pub(crate) out: Option<PathBuf>,
}

#[derive(Args)]
pub(crate) struct EventsArgs {
    pub(crate) team: String,
    /// Read this directory of `$TEAMWIRE_HOME/archive/` instead of the live store.
    #[arg(long, value_name = "DIR")]
    pub(crate) archive: Option<String>,
    /// Only rows with a `seq` greater than this.
    #[arg(long, value_name = "SEQ", default_value_t = 0)]
    pub(crate) after: u64,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
pub(crate) struct MetricsArgs {
    pub(crate) team: Option<String>,
    /// Only events newer than this, such as 30m or 2h.
    #[arg(long, value_name = "DURATION")]
    pub(crate) since: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
    #[command(subcommand)]
    pub(crate) action: Option<MetricsCommand>,
}

#[derive(Subcommand)]
pub(crate) enum MetricsCommand {
    /// Send events after the export mark to the OTLP endpoint, then move the mark.
    Export {
        /// Export one pass and exit; without it, export every minute until stopped.
        #[arg(long)]
        once: bool,
    },
}
