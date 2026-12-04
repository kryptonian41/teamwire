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
}

#[derive(Args)]
pub(crate) struct EvidenceCheckArgs {
    /// The file to check. Without it, the copy `teamwire models --for`
    /// reads: yours when it exists, else the built-in one.
    #[arg(value_name = "FILE")]
    pub(crate) file: Option<PathBuf>,
}
