//! The command line of `teamwire install`: the lead setup's flags and the
//! evidence step's (ADR 0067, ADR 0068). It lives beside `args.rs` so that
//! file stays under the size tidy allows.
//!
//! Never: hold logic. `cmd/install.rs` reads this struct.

use clap::Args;

#[derive(Args)]
pub(crate) struct InstallArgs {
    /// Print the changes without making them. The evidence plan is printed
    /// too, and nothing is fetched.
    #[arg(long)]
    pub(crate) dry_run: bool,
    /// Replace a marketplace `teamwire` from another source, remove an edited
    /// old skill or a foreign MCP entry, and install from a binary inside a
    /// `target/` directory.
    #[arg(long)]
    pub(crate) force: bool,
    /// The harnesses to install the lead setup for, comma-separated
    /// (`claude-code`, `pi`). Without it, a terminal shows a selector of
    /// the harnesses found on PATH, and anything else installs `claude-code`.
    #[arg(long, value_delimiter = ',', value_name = "ID")]
    pub(crate) harness: Vec<String>,
    /// Your evidence folder, `$TEAMWIRE_HOME/evidence/`. `pull` fetches
    /// teamwire's newest copy and, when you have one, asks before it
    /// replaces yours. `replace` fetches and replaces without asking.
    /// `builtin` uses the copy built into teamwire, with no fetch, and asks
    /// the same way. `builtin-replace` replaces yours with the built-in copy
    /// without asking. `skip` leaves the evidence alone.
    #[arg(
        long,
        value_name = "MODE",
        default_value = "pull",
        value_parser = ["pull", "replace", "builtin", "builtin-replace", "skip"]
    )]
    pub(crate) evidence: String,
    /// With no evidence folder yet: keep the new folder as a git repository.
    /// Without it, a terminal is asked and a script gets yes.
    #[arg(long, value_name = "yes|no", value_parser = ["yes", "no"])]
    pub(crate) evidence_git: Option<String>,
}
