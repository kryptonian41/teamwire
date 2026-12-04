//! The pure part of `teamwire evidence refresh`: the briefs, filled from
//! the user's copy, and the four wave specs (ADR 0068). The briefs are
//! templates compiled into the binary, so they hold every rule a member
//! needs and point into the user's folder, never into teamwire's own
//! repository, which the user may not have.
//!
//! Never: read a file, run a program or print. The caller passes in what
//! it read.

use std::path::Path;

use serde_json::{Value, json};
use teamwire_core::{Evidence, TaskClass};

/// The rules every investigator shares, put into each investigator's brief.
const INVESTIGATORS: &str = include_str!("investigators.md");

/// Each member's role and its brief template.
pub(super) const BRIEFS: [(&str, &str); 6] = [
    ("srcboards", include_str!("srcboards.md")),
    ("srcmodels", include_str!("srcmodels.md")),
    ("srcthin", include_str!("srcthin.md")),
    ("evdata", include_str!("evdata.md")),
    ("evrev", include_str!("evrev.md")),
    ("closer", include_str!("closer.md")),
];

/// How many oldest-read sources the `srcboards` brief lists.
pub(super) const OLDEST_SHOWN: usize = 10;

/// What a placeholder in `model`, `effort` and `setup` says, so a launch
/// fails until the lead picks.
pub(super) const CHANGEME: &str = "CHANGEME";

/// The team `setup`, which fails until the lead edits it, as a preset's.
const SETUP: &str = "echo 'CHANGEME: fill in the worktree setup command' >&2; false";

/// What the briefs and specs are filled with.
pub(super) struct Facts<'a> {
    pub(super) team: &'a str,
    /// Today, `YYYY-MM-DD`.
    pub(super) today: &'a str,
    pub(super) evidence: &'a Evidence,
    /// Where members read and the implementer's worktree is cut: the
    /// user's folder when it is a git repository, else the work copy.
    pub(super) repo: &'a Path,
    /// The branch of `repo` the implementer starts from.
    pub(super) base: &'a str,
    /// The folder the briefs are written to.
    pub(super) briefs: &'a Path,
    /// The team's reports folder, `<home>/teams/<team>/reports`.
    pub(super) reports: &'a Path,
}

impl Facts<'_> {
    /// The implementer's branch.
    pub(super) fn branch(&self) -> String {
        format!("{}/evdata", self.team)
    }
}

/// `template` with each `{{key}}` replaced by its value.
pub(super) fn fill(template: &str, values: &[(&str, String)]) -> String {
    values
        .iter()
        .fold(template.to_owned(), |text, (key, value)| {
            text.replace(&format!("{{{{{key}}}}}"), value)
        })
}

/// The sources read longest ago: each source with its newest `published`
/// and that entry's URL, oldest first, at most `n`.
pub(super) fn oldest_sources(evidence: &Evidence, n: usize) -> Vec<(String, String, String)> {
    let mut newest: Vec<(String, String, String)> = Vec::new();
    for entry in &evidence.entries {
        match newest
            .iter_mut()
            .find(|(source, _, _)| *source == entry.source)
        {
            Some(found) if found.1 < entry.published => {
                found.1.clone_from(&entry.published);
                found.2.clone_from(&entry.url);
            }
            Some(_) => {}
            None => newest.push((
                entry.source.clone(),
                entry.published.clone(),
                entry.url.clone(),
            )),
        }
    }
    newest.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    newest.truncate(n);
    newest
}

/// Each task class with its entry count, fewest first.
pub(super) fn class_counts(evidence: &Evidence) -> Vec<(&'static str, usize)> {
    let mut counts: Vec<(&'static str, usize)> = TaskClass::ALL
        .iter()
        .map(|class| {
            let n = evidence
                .entries
                .iter()
                .filter(|e| e.task_class == *class)
                .count();
            (class.as_str(), n)
        })
        .collect();
    counts.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)));
    counts
}

/// Each role's brief, filled.
pub(super) fn briefs(facts: &Facts<'_>) -> Vec<(&'static str, String)> {
    let oldest: Vec<String> = oldest_sources(facts.evidence, OLDEST_SHOWN)
        .into_iter()
        .map(|(source, published, url)| {
            format!("- {source}: newest entry published {published}, {url}")
        })
        .collect();
    let counts: Vec<String> = class_counts(facts.evidence)
        .into_iter()
        .map(|(class, n)| format!("- `{class}`: {n}"))
        .collect();
    let mut values = vec![
        ("team", facts.team.to_owned()),
        ("today", facts.today.to_owned()),
        ("as_of", facts.evidence.as_of.clone()),
        ("entries", facts.evidence.entries.len().to_string()),
        ("oldest", oldest.join("\n")),
        ("class_counts", counts.join("\n")),
        ("repo", facts.repo.display().to_string()),
        ("base", facts.base.to_owned()),
        ("branch", facts.branch()),
        ("briefs", facts.briefs.display().to_string()),
        ("reports", facts.reports.display().to_string()),
    ];
    let investigators = fill(INVESTIGATORS, &values);
    values.push(("investigators", investigators));
    BRIEFS
        .iter()
        .map(|(role, template)| (*role, fill(template, &values)))
        .collect()
}

/// One member of a spec, with `CHANGEME` for its model and effort.
fn member(facts: &Facts<'_>, role: &str, title: &str, kind: &str, class: &str) -> Value {
    let task_file = facts.briefs.join(format!("{role}.md"));
    let repo = facts.repo.display().to_string();
    let mut fields: Vec<(&str, Value)> = vec![
        ("role", json!(role)),
        ("title", json!(title)),
        ("kind", json!(kind)),
        ("task_class", json!(class)),
        ("model", json!(CHANGEME)),
        ("effort", json!(CHANGEME)),
        ("task_file", json!(task_file.display().to_string())),
    ];
    if kind == "implementer" {
        fields.extend([
            ("mode", json!("worktree")),
            ("repo", json!(repo)),
            ("branch", json!(facts.branch())),
            ("base", json!(facts.base)),
            ("deadline_s", json!(7200)),
            ("check", json!("teamwire evidence check evidence.json")),
            ("owns", json!(["evidence.json", "notes/"])),
        ]);
    } else {
        let deadline = if kind == "investigator" { 7200 } else { 3600 };
        fields.extend([
            ("mode", json!("pane")),
            ("cwd", json!(repo)),
            ("deadline_s", json!(deadline)),
        ]);
    }
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// The four specs, one per wave, as the file name and the spec: the three
/// investigators, then `evdata`, then `evrev`, then the `closer`.
pub(super) fn specs(facts: &Facts<'_>) -> Vec<(&'static str, Value)> {
    let spec = |children: Vec<Value>| {
        json!({
            "team": facts.team,
            "title": "Refresh the evidence",
            "setup": SETUP,
            "children": children,
        })
    };
    let investigator =
        |role: &str, title: &str| member(facts, role, title, "investigator", "read_only_survey");
    vec![
        (
            "wave1.json",
            spec(vec![
                investigator("srcboards", "Re-read the sources"),
                investigator("srcmodels", "Find unlisted models"),
                investigator("srcthin", "Fill the thin classes"),
            ]),
        ),
        (
            "wave2.json",
            spec(vec![member(
                facts,
                "evdata",
                "Apply the refresh",
                "implementer",
                "contained_feature",
            )]),
        ),
        (
            "wave3.json",
            spec(vec![member(
                facts,
                "evrev",
                "Review the refresh",
                "reviewer",
                "judgement",
            )]),
        ),
        (
            "wave4.json",
            spec(vec![member(
                facts,
                "closer",
                "Close out the refresh",
                "closer",
                "judgement",
            )]),
        ),
    ]
}

#[cfg(test)]
mod tests;
