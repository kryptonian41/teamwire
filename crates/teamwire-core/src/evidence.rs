//! The rules an evidence file must keep before `teamwire models` shows it to
//! a lead. `check_evidence` runs them on a parsed `Evidence` and lists every
//! problem it finds, so the compiled-in copy, the user's own copy and an
//! upstream copy are all judged by one function.
//!
//! Never: read a file or the clock. The caller parses the file and decides
//! what a problem means; this module only names them.
//!
//! Invariants: a file with no problems has a strict `as_of`, at least one
//! entry, and every entry dated, sourced from an `https` page, dated no
//! later than `as_of`, and ranked 1..n with ties shared inside its
//! (source, class) group. Each class it covers has at least two entries.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use time::{Date, Month};

use crate::models::{Evidence, TaskClass};

/// One broken rule. `entry` names the entry it is about, counted from 1 in
/// the file's order, or is `None` for a rule about the whole file, such as
/// `as_of` or a class with one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceProblem {
    pub entry: Option<usize>,
    /// The problem as one line, naming the entry's source and model.
    pub text: String,
}

impl fmt::Display for EvidenceProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Every problem in `evidence`: each entry's own problems in file order,
/// then the rank groups, then the classes. An empty list means the file
/// keeps every rule.
pub fn check_evidence(evidence: &Evidence) -> Vec<EvidenceProblem> {
    let mut problems = Vec::new();
    let as_of = strict_date(&evidence.as_of);
    if as_of.is_none() {
        problems.push(file_problem(format!(
            "as_of {:?} is not a date written YYYY-MM-DD",
            evidence.as_of
        )));
    }
    if evidence.entries.is_empty() {
        problems.push(file_problem("the file has no entries".to_owned()));
    }
    for (index, entry) in evidence.entries.iter().enumerate() {
        let n = index + 1;
        let name = format!("entry {n} ({}, {})", entry.source, entry.model);
        let mut say = |what: String| {
            problems.push(EvidenceProblem {
                entry: Some(n),
                text: format!("{name}: {what}"),
            });
        };
        if !entry.url.starts_with("https://") {
            say(format!("url {:?} is not an https page", entry.url));
        }
        match (strict_date(&entry.published), as_of) {
            (None, _) => say(format!(
                "published {:?} is not a date written YYYY-MM-DD",
                entry.published
            )),
            (Some(published), Some(as_of)) if published > as_of => say(format!(
                "published {} is after as_of {}",
                entry.published, evidence.as_of
            )),
            _ => {}
        }
        for (field, value) in [
            ("model", &entry.model),
            ("claim", &entry.claim),
            ("source", &entry.source),
        ] {
            if value.trim().is_empty() {
                say(format!("{field} is empty"));
            }
        }
        if entry.effort.as_deref().is_some_and(|x| x.trim().is_empty()) {
            say("effort is empty; leave it out when the source does not say".to_owned());
        }
    }
    problems.extend(rank_problems(evidence));
    problems.extend(class_problems(evidence));
    problems
}

fn file_problem(text: String) -> EvidenceProblem {
    EvidenceProblem { entry: None, text }
}

/// The (source, class) groups whose ranks are not exactly 1..=n. Ties share
/// a rank, so a group ranked 1, 2, 2, 3 passes.
fn rank_problems(evidence: &Evidence) -> Vec<EvidenceProblem> {
    let mut groups: BTreeMap<(&str, &'static str), BTreeSet<u32>> = BTreeMap::new();
    for e in &evidence.entries {
        groups
            .entry((e.source.as_str(), e.task_class.as_str()))
            .or_default()
            .insert(e.rank);
    }
    groups
        .into_iter()
        .filter(|(_, ranks)| {
            !u32::try_from(ranks.len()).is_ok_and(|n| ranks.iter().copied().eq(1..=n))
        })
        .map(|((source, class), ranks)| {
            let shown: Vec<String> = ranks.iter().map(u32::to_string).collect();
            file_problem(format!(
                "source {source}, class {class}: ranks {} do not run 1, 2, 3 and on without a gap",
                shown.join(", ")
            ))
        })
        .collect()
}

/// The classes with exactly one entry. A class the file covers needs at
/// least two, so a lead sees a comparison and not one model alone.
fn class_problems(evidence: &Evidence) -> Vec<EvidenceProblem> {
    TaskClass::ALL
        .iter()
        .filter(|class| {
            evidence
                .entries
                .iter()
                .filter(|e| e.task_class == **class)
                .count()
                == 1
        })
        .map(|class| {
            file_problem(format!(
                "class {} has only one entry; a covered class needs at least two",
                class.as_str()
            ))
        })
        .collect()
}

/// A strict `YYYY-MM-DD` reading: ten characters, zero-padded, and a day
/// that exists in its month.
pub fn strict_date(text: &str) -> Option<Date> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| -> Option<u32> {
        let part = text.get(range)?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    let year = i32::try_from(digits(0..4)?).ok()?;
    let month = Month::try_from(u8::try_from(digits(5..7)?).ok()?).ok()?;
    let day = u8::try_from(digits(8..10)?).ok()?;
    Date::from_calendar_date(year, month, day).ok()
}

#[cfg(test)]
mod tests;
