//! The evidence check of ADR 0063 decision 3, run before `facts.db` is
//! opened for writing. A failed check refuses with `invalid.fact_evidence`
//! and the reason; nothing of the entry is stored.

use std::path::Path;

use teamwire_core::Platform;
use teamwire_core::fact::{
    Anchor, FactEvidence, FactRefusal, Grade, Kind, Scope, clean_field, clean_output, parse_cite,
};

use crate::git::Git;

/// What a revision stores once its evidence passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Checked {
    pub(crate) grade: Option<Grade>,
    pub(crate) evidence: FactEvidence,
    pub(crate) anchors: Vec<Anchor>,
    pub(crate) recheck: Option<String>,
}

/// What a write asks to store, before its evidence is checked.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Claim<'a> {
    pub(crate) kind: Kind,
    pub(crate) scope: Scope,
    pub(crate) grade: Option<Grade>,
    pub(crate) evidence: &'a FactEvidence,
    pub(crate) anchors: &'a [String],
    pub(crate) recheck: Option<&'a str>,
}

fn refuse(why: impl Into<String>) -> FactRefusal {
    FactRefusal::Evidence(why.into())
}

/// A repository path as stored: relative, with no `.` or `..` part, and
/// no control character. A path is printed as written wherever a fact is
/// shown, so a newline in it would print a second, forged line (INV-20).
pub(crate) fn clean_path(path: &str) -> Result<String, FactRefusal> {
    let trimmed = path.trim().trim_start_matches("./").trim_end_matches('/');
    if trimmed.chars().any(char::is_control) {
        return Err(refuse(format!("{path:?} holds a control character")));
    }
    let bad = trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..");
    if bad {
        return Err(refuse(format!(
            "{path:?} is not a path inside the repository"
        )));
    }
    Ok(trimmed.to_owned())
}

/// `YYYY-MM-DD` with a month of 1 to 12 and a day of 1 to 31.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |s: &str, len: usize| {
        (s.len() == len && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<u32>().ok())
            .flatten()
    };
    match parts.as_slice() {
        [y, m, d] => {
            number(y, 4).is_some()
                && number(m, 2).is_some_and(|m| (1..=12).contains(&m))
                && number(d, 2).is_some_and(|d| (1..=31).contains(&d))
        }
        _ => false,
    }
}

/// Fields of `evidence` that `grade` does not use, by name.
fn stray(evidence: &FactEvidence, uses: &[&str]) -> Option<&'static str> {
    let given = [
        ("command", evidence.command.is_some()),
        ("exit_code", evidence.exit_code.is_some()),
        ("commit", evidence.commit.is_some()),
        ("output", evidence.output.is_some()),
        ("cites", !evidence.cites.is_empty()),
        ("source", evidence.source.is_some()),
        ("decided_by", evidence.decided_by.is_some()),
        ("decided_on", evidence.decided_on.is_some()),
    ];
    given
        .into_iter()
        .find(|(name, set)| *set && !uses.contains(name))
        .map(|(name, _)| name)
}

/// Checks `claim` against git in `dir`, the writer's checkout (`None` when
/// the entry has no repository), and returns what to store.
pub(crate) fn check(
    platform: &dyn Platform,
    dir: Option<&Path>,
    claim: Claim<'_>,
) -> Result<Checked, FactRefusal> {
    let git = dir.map(|d| Git::new(platform, d));
    let ev = claim.evidence;
    let mut out = FactEvidence::default();
    let mut anchors: Vec<Anchor> = Vec::new();
    let resolve = |commit: &str| -> Result<String, FactRefusal> {
        let git = git
            .as_ref()
            .ok_or_else(|| refuse("a commit needs a repository to resolve in"))?;
        git.commit(commit).map_err(refuse)
    };
    let grade = match claim.kind {
        Kind::Decision => {
            if claim.grade.is_some() {
                return Err(refuse("a decision has no grade"));
            }
            if let Some(name) = stray(ev, &["decided_by", "decided_on"]) {
                return Err(refuse(format!("a decision takes no {name}")));
            }
            if !claim.anchors.is_empty() || claim.recheck.is_some() {
                return Err(refuse("a decision takes no anchor and no recheck"));
            }
            let by = ev
                .decided_by
                .ok_or_else(|| refuse("a decision needs decided_by: user or lead"))?;
            let on = ev
                .decided_on
                .as_deref()
                .ok_or_else(|| refuse("a decision needs decided_on: YYYY-MM-DD"))?;
            if !is_date(on) {
                return Err(refuse(format!("decided_on {on:?} is not YYYY-MM-DD")));
            }
            out.decided_by = Some(by);
            out.decided_on = Some(on.to_owned());
            None
        }
        Kind::Fact => {
            let grade = claim
                .grade
                .ok_or_else(|| refuse("a fact needs a grade: observed, read or reported"))?;
            match grade {
                Grade::Checked => {
                    return Err(refuse(
                        "checked is set only by a passing check; write observed, read or reported",
                    ));
                }
                Grade::Observed => {
                    if let Some(name) = stray(ev, &["command", "exit_code", "commit", "output"]) {
                        return Err(refuse(format!("an observed fact takes no {name}")));
                    }
                    let command = ev
                        .command
                        .as_deref()
                        .ok_or_else(|| refuse("an observed fact needs the command"))?;
                    out.command = Some(clean_field("command", command)?);
                    out.exit_code = Some(
                        ev.exit_code
                            .ok_or_else(|| refuse("an observed fact needs the exit code"))?,
                    );
                    out.output =
                        Some(clean_output(ev.output.as_deref().ok_or_else(|| {
                            refuse("an observed fact needs the output")
                        })?));
                    out.commit = match (&ev.commit, claim.scope) {
                        (Some(commit), _) => Some(resolve(commit)?),
                        (None, Scope::Machine) => None,
                        (None, _) => {
                            return Err(refuse("an observed fact needs the commit it ran at"));
                        }
                    };
                }
                Grade::Read => {
                    if claim.scope == Scope::Machine {
                        return Err(refuse("a machine fact cannot be graded read"));
                    }
                    if let Some(name) = stray(ev, &["commit", "cites"]) {
                        return Err(refuse(format!("a read fact takes no {name}")));
                    }
                    let git = git
                        .as_ref()
                        .ok_or_else(|| refuse("a read fact needs a repository"))?;
                    let commit = resolve(
                        ev.commit
                            .as_deref()
                            .ok_or_else(|| refuse("a read fact needs the commit it read"))?,
                    )?;
                    if ev.cites.is_empty() {
                        return Err(refuse("a read fact needs one or more PATH:LINE cites"));
                    }
                    for cite in &ev.cites {
                        let (path, line) = parse_cite(cite)?;
                        let path = clean_path(&path)?;
                        let blob = git
                            .blob(&commit, &path)
                            .map_err(refuse)?
                            .ok_or_else(|| refuse(format!("{path} is no file at {commit}")))?;
                        let lines = git.line_count(&blob).map_err(refuse)?;
                        if usize::try_from(line).unwrap_or(usize::MAX) > lines {
                            return Err(refuse(format!(
                                "{path} has {lines} lines at {commit}; the cite names line {line}"
                            )));
                        }
                        out.cites.push(format!("{path}:{line}"));
                        if !anchors.iter().any(|a| a.path == path) {
                            anchors.push(Anchor {
                                path,
                                blob,
                                commit: commit.clone(),
                            });
                        }
                    }
                    out.commit = Some(commit);
                }
                Grade::Reported => {
                    if let Some(name) = stray(ev, &["source"]) {
                        return Err(refuse(format!("a reported fact takes no {name}")));
                    }
                    let source = ev
                        .source
                        .as_deref()
                        .ok_or_else(|| refuse("a reported fact needs its source"))?;
                    out.source = Some(clean_field("source", source)?);
                }
            }
            Some(grade)
        }
    };
    if !claim.anchors.is_empty() {
        if claim.scope == Scope::Machine {
            return Err(refuse("a machine fact takes no anchor"));
        }
        let git = git
            .as_ref()
            .ok_or_else(|| refuse("an anchor needs a repository"))?;
        let head = git.head().map_err(refuse)?;
        for path in claim.anchors {
            let path = clean_path(path)?;
            if anchors.iter().any(|a| a.path == path) {
                continue;
            }
            let blob = git
                .blob(&head, &path)
                .map_err(refuse)?
                .ok_or_else(|| refuse(format!("anchor {path} is no file at HEAD")))?;
            anchors.push(Anchor {
                path,
                blob,
                commit: head.clone(),
            });
        }
    }
    let recheck = claim
        .recheck
        .map(|r| clean_field("recheck", r))
        .transpose()?;
    Ok(Checked {
        grade,
        evidence: out,
        anchors,
        recheck,
    })
}

#[cfg(test)]
mod tests {
    use super::{clean_path, is_date};

    #[test]
    fn dates_and_paths() {
        assert!(is_date("2026-12-01"));
        assert!(!is_date("2026-13-01"));
        assert!(!is_date("26-12-01"));
        assert_eq!(clean_path("./src/lib.rs").unwrap(), "src/lib.rs");
        assert_eq!(clean_path("crates/").unwrap(), "crates");
        assert!(clean_path("/etc/passwd").is_err());
        assert!(clean_path("src/../x").is_err());
    }
}
