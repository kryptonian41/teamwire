//! The command line of `teamwire progress` (ADR 0072).
//!
//! Never: hold logic. `cmd/progress.rs` reads this struct.

use clap::Args;

#[derive(Args)]
pub(crate) struct ProgressArgs {
    pub(crate) team: String,
    /// The end state the user asked for. Without it, the last goal holds.
    #[arg(
        long,
        value_name = "TEXT",
        requires = "now",
        allow_hyphen_values = true
    )]
    pub(crate) goal: Option<String>,
    /// Where the work stands. Each text is at most 300 characters.
    #[arg(long, value_name = "TEXT", requires_all = ["changed", "next"], allow_hyphen_values = true)]
    pub(crate) now: Option<String>,
    /// What changed since the last update, your own choices too.
    #[arg(
        long,
        value_name = "TEXT",
        requires = "now",
        allow_hyphen_values = true
    )]
    pub(crate) changed: Option<String>,
    /// What happens next without the user.
    #[arg(
        long,
        value_name = "TEXT",
        requires = "now",
        allow_hyphen_values = true
    )]
    pub(crate) next: Option<String>,
    /// Print every update, newest first, and not only the newest.
    #[arg(long, conflicts_with = "now")]
    pub(crate) all: bool,
    /// Read this directory of `$TEAMWIRE_HOME/archive/` instead of the live store.
    #[arg(long, value_name = "DIR", conflicts_with = "now")]
    pub(crate) archive: Option<String>,
    #[arg(long, conflicts_with = "now")]
    pub(crate) json: bool,
}
