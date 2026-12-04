//! The command line of `teamwire evidence` (ADR 0067). It lives beside
//! `args.rs`, which holds most other subcommands, so neither file grows past
//! the size tidy allows.
//!
//! Never: hold logic. `cmd/evidence.rs` reads these structs.

use std::path::PathBuf;

use clap::{Args, Subcommand};

#[derive(Args)]
pub(crate) struct EvidenceArgs {
    #[command(subcommand)]
    pub(crate) command: EvidenceCommand,
}

#[derive(Subcommand)]
pub(crate) enum EvidenceCommand {
    /// Check an evidence file against the rules and print each problem.
    /// Reads only.
    Check(EvidenceCheckArgs),
    /// The evidence in use: its file, date, entries, git state and upstream
    /// URL. Reads only.
    Status,
    /// Fetch teamwire's newest evidence. With no copy of yours, write it;
    /// with one, show both and replace yours only after a yes or
    /// `--replace`, and after a zip backup.
    Pull(EvidencePullArgs),
    /// Write a team spec and briefs that refresh your evidence with a
    /// teamwire team. Launches nothing: fill in each CHANGEME, then launch.
    Refresh(EvidenceRefreshArgs),
    /// Check a refreshed copy in DIR, show it beside yours, and replace
    /// yours with it only after a yes or `--replace`, and after a zip
    /// backup. New notes are copied too.
    Apply(EvidenceApplyArgs),
}

#[derive(Args)]
pub(crate) struct EvidenceRefreshArgs {
    /// The team's name. Default: `evref<MMDD>`, today's month and day.
    #[arg(long, value_name = "NAME")]
    pub(crate) team: Option<String>,
    /// Where the specs and briefs go. Default:
    /// `$TEAMWIRE_HOME/evidence-work/<team>/plan/`.
    #[arg(long, value_name = "DIR")]
    pub(crate) out: Option<PathBuf>,
    /// Write over a spec already in the folder.
    #[arg(long)]
    pub(crate) force: bool,
}

#[derive(Args)]
pub(crate) struct EvidenceApplyArgs {
    /// The folder that holds the refreshed `evidence.json` and `notes/`,
    /// such as the work repository `evidence refresh` made.
    #[arg(long, value_name = "DIR")]
    pub(crate) from: PathBuf,
    /// Replace your copy without asking. The zip backup still comes first.
    #[arg(long)]
    pub(crate) replace: bool,
    /// Check and show the comparison, then write nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
}

#[derive(Args)]
pub(crate) struct EvidencePullArgs {
    /// Replace your copy without asking. The zip backup still comes first.
    #[arg(long)]
    pub(crate) replace: bool,
    /// Fetch and show the comparison, then write nothing.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// With no copy of yours yet: keep the new folder as a git repository.
    /// Without it, a terminal is asked and a script gets yes.
    #[arg(long, value_name = "yes|no", value_parser = ["yes", "no"])]
    pub(crate) git: Option<String>,
}

#[derive(Args)]
pub(crate) struct EvidenceCheckArgs {
    /// The file to check. Without it, the copy `teamwire models --for`
    /// reads: yours when it exists, else the built-in one.
    #[arg(value_name = "FILE")]
    pub(crate) file: Option<PathBuf>,
}
