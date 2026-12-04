//! The text shown before a replace: one line per copy, then which is newer
//! (ADR 0067). Also the answer to `Replace yours with ...? [y/N]` and to
//! the git question, as pure functions of the input line, so a test can
//! give them any answer without a terminal.
//!
//! Never: read a file, print, or read the terminal. The caller passes in
//! what it read.

use teamwire_core::{Evidence, Timestamp, strict_date};

use super::snapshot::utc_minute;

/// The question `evidence pull` asks before it replaces the user's copy
/// with teamwire's.
pub(crate) const REPLACE_QUESTION: &str = "Replace yours with teamwire's? [y/N]";

/// The question asked before a new evidence folder is made.
pub(crate) const GIT_QUESTION: &str = "Keep your evidence folder as a git repository? [Y/n]";

/// One copy, as the comparison shows it.
#[derive(Debug, Clone)]
pub(crate) struct Side<'a> {
    /// What the line calls the copy, such as `your evidence` or
    /// `teamwire evidence (upstream)`.
    pub(crate) label: &'a str,
    /// The copy in the "newer" sentence, such as `yours` or `teamwire's`.
    pub(crate) owner: &'a str,
    /// `as_of` and the entry count, or why the copy could not be read.
    pub(crate) read: Result<(&'a str, usize), String>,
    /// When the copy's file was last modified, when it has one.
    pub(crate) modified: Option<Timestamp>,
    /// The newest commit of the copy's folder, when it is a git repository.
    pub(crate) last_commit: Option<Timestamp>,
    /// A line shown under the copy's line, such as the URL it came from.
    pub(crate) note: Option<String>,
}

impl<'a> Side<'a> {
    /// A side for `evidence`, with no file, commit or note yet.
    pub(crate) fn of(label: &'a str, owner: &'a str, evidence: &'a Evidence) -> Self {
        Self {
            label,
            owner,
            read: Ok((evidence.as_of.as_str(), evidence.entries.len())),
            modified: None,
            last_commit: None,
            note: None,
        }
    }
}

/// The comparison of `ours` and `theirs`: a line for each, each side's note
/// under its line, then which copy is newer by `as_of` and by how many
/// days, or `both are as of <date>.` on a tie.
pub(crate) fn compare(ours: &Side<'_>, theirs: &Side<'_>) -> String {
    let label_width = ours.label.len().max(theirs.label.len()) + 1;
    let count_width = [ours, theirs]
        .iter()
        .filter_map(|s| s.read.as_ref().ok().map(|(_, n)| n.to_string().len()))
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    for side in [ours, theirs] {
        let head = format!("{:<label_width$}  ", format!("{}:", side.label));
        let mut parts = match &side.read {
            Ok((as_of, n)) => vec![format!("as_of {as_of}, {n:>count_width$} entries")],
            Err(why) => vec![format!("cannot be read: {why}")],
        };
        if let Some(t) = side.modified {
            parts.push(format!("file modified {}", utc_minute(t)));
        }
        if let Some(t) = side.last_commit {
            parts.push(format!("last commit {}", utc_minute(t)));
        }
        lines.push(format!("{head}{}", parts.join(", ")));
        if let Some(note) = &side.note {
            lines.push(format!("  {note}"));
        }
    }
    lines.push(newer(ours, theirs));
    lines.join("\n") + "\n"
}

/// Which copy is newer by `as_of`, and by how many days.
fn newer(ours: &Side<'_>, theirs: &Side<'_>) -> String {
    let date = |side: &Side<'_>| {
        side.read
            .as_ref()
            .ok()
            .and_then(|(as_of, _)| strict_date(as_of))
    };
    let (Some(a), Some(b)) = (date(ours), date(theirs)) else {
        return "cannot tell which is newer.".to_owned();
    };
    let days = (a - b).whole_days();
    let span = |n: i64| {
        if n.abs() == 1 {
            "1 day".to_owned()
        } else {
            format!("{} days", n.abs())
        }
    };
    match days {
        0 => format!(
            "both are as of {}.",
            ours.read.as_ref().map(|(d, _)| *d).unwrap_or_default()
        ),
        d if d > 0 => format!("{} is newer by {}.", ours.owner, span(d)),
        d => format!("{} is newer by {}.", theirs.owner, span(d)),
    }
}

/// What to do with the user's copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Decision {
    Replace,
    /// Keep it, and print this line.
    Keep(String),
}

/// The answer to `[y/N]`. `replace_flag` replaces without a question.
/// Without a terminal nothing is replaced, and the line names
/// `replace_command`, such as `teamwire evidence pull --replace`, the
/// command that replaces. With a terminal, `input` is the line the user
/// typed: `y` or `yes` in any case replaces, and anything else keeps,
/// so a bare Enter keeps.
pub(crate) fn confirm(
    terminal: bool,
    input: &str,
    replace_flag: bool,
    replace_command: &str,
) -> Decision {
    if replace_flag {
        return Decision::Replace;
    }
    if !terminal {
        return Decision::Keep(format!(
            "no terminal to ask, so nothing was replaced; run {replace_command} to replace it"
        ));
    }
    match input.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Decision::Replace,
        _ => Decision::Keep("kept yours; nothing was replaced".to_owned()),
    }
}

/// The answer to `[Y/n]`: `n` or `no` in any case is no, and anything else,
/// a bare Enter included, is yes.
pub(crate) fn yes_by_default(input: &str) -> bool {
    !matches!(input.trim().to_ascii_lowercase().as_str(), "n" | "no")
}

#[cfg(test)]
mod tests;
