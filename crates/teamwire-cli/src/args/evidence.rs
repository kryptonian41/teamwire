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
