//! The command lines of `teamwire ask`, `asks` and `answer` (ADR 0070).
//!
//! Never: hold logic. `cmd/ask.rs`, `cmd/asks.rs` and `cmd/answer.rs` read
//! these structs.

use clap::{ArgGroup, Args};

#[derive(Args)]
#[command(group(ArgGroup::new("what").required(true).args(["text", "withdraw"])))]
pub(crate) struct AskArgs {
    pub(crate) team: String,
    /// The question, in words the user can answer with no other context: at
    /// most 800 characters.
    #[arg(long, value_name = "TEXT", requires_all = ["recommend", "blocks"])]
    pub(crate) text: Option<String>,
    /// What you recommend: at most 300 characters.
    #[arg(long, value_name = "TEXT", conflicts_with = "withdraw")]
    pub(crate) recommend: Option<String>,
    /// What waits for the answer: at most 300 characters.
    #[arg(long, value_name = "TEXT", conflicts_with = "withdraw")]
    pub(crate) blocks: Option<String>,
    /// A pull request or a report the user can open.
    #[arg(long, value_name = "URL|PATH", conflicts_with = "withdraw")]
    pub(crate) link: Option<String>,
    /// Close this open ask without an answer.
    #[arg(long, value_name = "ID", requires = "reason")]
    pub(crate) withdraw: Option<String>,
    /// Why the ask no longer matters.
    #[arg(long, value_name = "WHY", requires = "withdraw")]
    pub(crate) reason: Option<String>,
}

#[derive(Args)]
pub(crate) struct AsksArgs {
    /// Only this team.
    pub(crate) team: Option<String>,
    /// Also the answered and withdrawn ones.
    #[arg(long)]
    pub(crate) all: bool,
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct AnswerArgs {
    pub(crate) team: String,
    /// The ask's id, such as a003.
    pub(crate) id: String,
    /// The user's own words: at most 2000 characters.
    #[arg(long, value_name = "TEXT")]
    pub(crate) text: String,
}
