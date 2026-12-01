//! The command line of `teamwire facts` (ADR 0063). It lives beside
//! `args.rs`, which holds every other subcommand, so neither file grows past
//! the size tidy allows.
//!
//! Never: hold logic. `cmd/facts.rs` reads these structs.

use std::path::PathBuf;

use clap::{ArgGroup, Args, Subcommand};
use teamwire_core::fact::{DecidedBy, Grade, Kind, Scope, Status};

#[derive(Args)]
pub(crate) struct FactsArgs {
    #[command(subcommand)]
    pub(crate) command: FactsCommand,
}

#[derive(Subcommand)]
pub(crate) enum FactsCommand {
    /// The entries you may see, with their status at your commit. Reads only.
    List(FactsListArgs),
    /// One entry, whatever its status. Reads only.
    Show(FactsShowArgs),
    /// Record a graded fact or a dated decision.
    Add(FactsAddArgs),
    /// Write a new revision of an entry.
    Update(FactsUpdateArgs),
    /// Retire an active or proposed entry.
    Retire(FactsRetireArgs),
    /// Move a proposal to active (the user and the lead).
    Accept(FactsAcceptArgs),
    /// Move a proposal to rejected (the user and the lead).
    Reject(FactsReasonArgs),
    /// Empty every text of an entry, keeping who purged it and why (the user).
    Purge(FactsReasonArgs),
    /// Run the recheck command of the selected facts and store the results.
    Check(FactsCheckArgs),
}

#[derive(Args)]
pub(crate) struct FactsListArgs {
    #[arg(long, value_name = "S")]
    pub(crate) scope: Option<Scope>,
    #[arg(long, value_name = "K")]
    pub(crate) kind: Option<Kind>,
    /// Read this repository in place of the current directory's.
    #[arg(long, value_name = "PATH")]
    pub(crate) repo: Option<PathBuf>,
    /// Only entries this team wrote, of any scope; a closed team is read
    /// from its newest archive.
    #[arg(long, value_name = "T")]
    pub(crate) team: Option<String>,
    /// Only entries whose team carried this ticket ref.
    #[arg(long = "ref", value_name = "REF")]
    pub(crate) reference: Option<String>,
    /// Only entries whose text contains TEXT, ignoring case.
    #[arg(long, value_name = "TEXT")]
    pub(crate) grep: Option<String>,
    #[arg(long, value_name = "G")]
    pub(crate) grade: Option<Grade>,
    /// Only entries with this status, in place of the default `current`.
    #[arg(long, value_name = "S")]
    pub(crate) status: Vec<Status>,
    /// Only facts with an anchor at or under P.
    #[arg(long, value_name = "P")]
    pub(crate) path: Vec<String>,
    /// Work out status at this commit of the reader's repository.
    #[arg(long, value_name = "REV")]
    pub(crate) at: Option<String>,
    /// Every match, not only the newest 30.
    #[arg(long)]
    pub(crate) all: bool,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct FactsShowArgs {
    /// A display id (`f001`) or a ULID.
    pub(crate) id: String,
    /// Every revision and check, not only the newest.
    #[arg(long)]
    pub(crate) history: bool,
    #[arg(long)]
    pub(crate) json: bool,
}

/// A revision's grade, evidence, anchors and recheck: the flags `add` and
/// `update` share.
#[derive(Args)]
pub(crate) struct RevisionFlags {
    #[arg(long, value_name = "G")]
    pub(crate) grade: Option<Grade>,
    /// `observed`: the command that showed it.
    #[arg(long, value_name = "CMD")]
    pub(crate) command: Option<String>,
    /// `observed`: that command's exit code.
    #[arg(long, value_name = "N", allow_negative_numbers = true)]
    pub(crate) exit_code: Option<i32>,
    /// `observed` and `read`: the commit it holds at.
    #[arg(long, value_name = "SHA")]
    pub(crate) commit: Option<String>,
    /// `observed`: the end of the command's output.
    #[arg(long, value_name = "TEXT")]
    pub(crate) output: Option<String>,
    /// `read`: a citation `path:line`; each cited path becomes an anchor.
    #[arg(long, value_name = "PATH:LINE")]
    pub(crate) cite: Vec<String>,
    /// `reported`: who or what said it.
    #[arg(long, value_name = "TEXT")]
    pub(crate) source: Option<String>,
    /// A decision: who made it.
    #[arg(long, value_name = "WHO")]
    pub(crate) decided_by: Option<DecidedBy>,
    /// A decision: the day it was made, `YYYY-MM-DD`.
    #[arg(long, value_name = "DATE")]
    pub(crate) decided_on: Option<String>,
    /// A repository path the fact depends on, at your HEAD.
    #[arg(long, value_name = "PATH")]
    pub(crate) anchor: Vec<String>,
    /// One shell command line that exits 0 while the fact holds.
    #[arg(long, value_name = "CMD")]
    pub(crate) recheck: Option<String>,
}

/// Where a write runs and what it prints, shared by `add` and `update`.
#[derive(Args)]
pub(crate) struct WriteFlags {
    /// Run the recheck right after the write, as `facts check` does.
    #[arg(long, requires = "in_dir")]
    pub(crate) check_now: bool,
    /// The directory `--check-now` runs the recheck in.
    #[arg(long = "in", value_name = "DIR")]
    pub(crate) in_dir: Option<PathBuf>,
    /// The team the entry belongs to (the user; a member writes for its own).
    #[arg(long, value_name = "T")]
    pub(crate) team: Option<String>,
    /// The repository whose sheet the entry joins, in place of the current
    /// directory's (the user).
    #[arg(long, value_name = "PATH")]
    pub(crate) repo: Option<PathBuf>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct FactsAddArgs {
    #[arg(long, value_name = "K")]
    pub(crate) kind: Kind,
    #[arg(long, value_name = "S")]
    pub(crate) scope: Scope,
    /// One line, at most 300 characters.
    #[arg(long, value_name = "T")]
    pub(crate) text: String,
    #[command(flatten)]
    pub(crate) revision: RevisionFlags,
    #[command(flatten)]
    pub(crate) write: WriteFlags,
    /// Store it as `proposed` (the user).
    #[arg(long)]
    pub(crate) propose: bool,
    /// An idempotency key: a second add with it returns the first entry.
    #[arg(long, value_name = "KEY")]
    pub(crate) key: Option<String>,
}

#[derive(Args)]
pub(crate) struct FactsUpdateArgs {
    pub(crate) id: String,
    #[arg(long, value_name = "T")]
    pub(crate) text: Option<String>,
    #[command(flatten)]
    pub(crate) revision: RevisionFlags,
    #[command(flatten)]
    pub(crate) write: WriteFlags,
}

#[derive(Args)]
pub(crate) struct FactsRetireArgs {
    pub(crate) id: String,
    #[arg(long, value_name = "R")]
    pub(crate) reason: String,
    /// The entry that takes its place.
    #[arg(long, value_name = "ID")]
    pub(crate) replaced_by: Option<String>,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct FactsAcceptArgs {
    pub(crate) id: String,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct FactsReasonArgs {
    pub(crate) id: String,
    #[arg(long, value_name = "R")]
    pub(crate) reason: String,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
#[command(group(
    ArgGroup::new("select").required(true).args(["id", "team", "repo"])
))]
pub(crate) struct FactsCheckArgs {
    /// One fact, by display id or ULID.
    pub(crate) id: Option<String>,
    /// Every fact this team wrote, of any scope.
    #[arg(long, value_name = "T")]
    pub(crate) team: Option<String>,
    /// Every fact of the repository this path is in.
    #[arg(long, value_name = "PATH")]
    pub(crate) repo: Option<PathBuf>,
    /// Run the rechecks in DIR. A member may leave it out to run in its cwd.
    #[arg(long = "in", value_name = "DIR", conflicts_with = "pinned_in")]
    pub(crate) in_dir: Option<PathBuf>,
    /// Run in DIR, a detached checkout of the fact's repository outside
    /// every member's worktree (the closer's way).
    #[arg(long, value_name = "DIR")]
    pub(crate) pinned_in: Option<PathBuf>,
    /// Seconds each recheck may run, at most 600.
    #[arg(long, value_name = "S", default_value_t = 120,
          value_parser = clap::value_parser!(u64).range(1..=600))]
    pub(crate) timeout: u64,
    #[arg(long)]
    pub(crate) json: bool,
}
