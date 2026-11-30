//! `teamwire facts list` and `show`. Both open every store read-only and
//! create nothing (WAT-11).

use std::process::ExitCode;

use teamwire_core::Role;
use teamwire_core::fact::{AuthorKind, Entry};
use teamwire_facts::{Caller, ListQuery, ListView, Listed};

use super::{Access, At, caller, refuse, team_info};
use crate::cmd::shared::{STORE, fail, say, warn};
use crate::{FactsListArgs, FactsShowArgs};

pub(super) fn list(at: &At<'_>, a: &FactsListArgs) -> ExitCode {
    let caller = match caller(at, Access::Read, a.team.as_deref(), a.repo.as_deref()) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    // The user's `--team` is already the caller's team; a member names
    // another team only to narrow what it reads.
    let team = match (&a.team, &caller) {
        (None, _) => None,
        (Some(_), Caller::Shell { team, .. }) => team.as_ref().map(|t| t.ulid),
        (Some(name), _) => match team_info(at.env.home, name) {
            Ok(info) => Some(info.ulid),
            Err(code) => return code,
        },
    };
    let query = ListQuery {
        scope: a.scope,
        kind: a.kind,
        repo: a.repo.clone(),
        team,
        reference: a.reference.clone(),
        grep: a.grep.clone(),
        grade: a.grade,
        statuses: a.status.clone(),
        paths: a.path.clone(),
        at: a.at.clone(),
        all: a.all,
        ..ListQuery::default()
    };
    let view = teamwire_facts::list(&at.env, &caller, &query);
    print(&view, a.json, || {
        if view.entries.is_empty() {
            "no facts or decisions match\n".to_owned()
        } else {
            let mut lines: Vec<String> = view.entries.iter().map(line).collect();
            lines.push(String::new());
            lines.join("\n")
        }
    })
}

pub(super) fn show(at: &At<'_>, a: &FactsShowArgs) -> ExitCode {
    let caller = match caller(at, Access::Read, None, None) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    let view = teamwire_facts::show(&at.env, &caller, &a.id, a.history, None);
    if view.entries.is_empty() && view.unreadable.is_none() {
        for error in &view.errors {
            warn(&format!("warning: {error}"));
        }
        return refuse(&format!(
            "not_found.fact: no fact or decision {} that you may see",
            a.id
        ));
    }
    print(&view, a.json, || view.entries.iter().map(detail).collect())
}

/// Prints the view as JSON or as text, the errors as warnings, and exits 6
/// when the store could not be read at all.
fn print(view: &ListView, json: bool, text: impl FnOnce() -> String) -> ExitCode {
    for error in &view.errors {
        warn(&format!("warning: {error}"));
    }
    if view.unreadable.is_some() {
        return fail("facts", "the fact store could not be read", STORE);
    }
    if json {
        match serde_json::to_string(view) {
            Ok(out) => say(&format!("{out}\n")),
            Err(e) => return fail("facts", &e.to_string(), STORE),
        }
    } else {
        say(&text());
    }
    ExitCode::SUCCESS
}

/// `f001 fact repository current reported: <text>`, with the changed paths
/// or the reason when there are any.
fn line(l: &Listed) -> String {
    let grade = l.grade.map(|g| format!(" {g}")).unwrap_or_default();
    let mut parts = vec![format!(
        "{} {} {} {}{grade}: {}",
        l.display_id, l.kind, l.scope, l.status, l.text
    )];
    if !l.changed.is_empty() {
        parts.push(format!("[changed: {}]", l.changed.join(", ")));
    }
    if let Some(reason) = &l.reason {
        parts.push(format!("({reason})"));
    }
    parts.join(" ")
}

fn who(kind: AuthorKind, role: Option<&Role>) -> String {
    match role {
        Some(role) => format!("{kind} {role}"),
        None => kind.to_string(),
    }
}

fn place(e: &Entry) -> String {
    let mut parts = vec![format!("  state {}", e.state)];
    if let Some(team) = &e.team_name {
        parts.push(format!("team {team}"));
    }
    if let Some(root) = &e.repo_root {
        parts.push(format!("repository {}", root.display()));
    }
    parts.join(", ")
}

/// One entry with its revisions and checks, as `listed` kept them: the
/// newest only, or every one with `--history`.
fn detail(l: &Listed) -> String {
    let e = &l.entry;
    let mut lines = vec![line(l), place(e)];
    if let Some(reason) = &e.retired_reason {
        lines.push(format!("  reason: {reason}"));
    }
    if let Some(by) = &e.replaced_by {
        lines.push(format!("  replaced by {by}"));
    }
    if let Some(p) = &e.purge {
        lines.push(format!(
            "  purged by {} at {}: {}",
            who(p.by_kind, p.by_role.as_ref()),
            p.at,
            p.reason
        ));
    }
    for r in &e.revisions {
        lines.push(format!(
            "  revision {} by {} at {}: {}",
            r.n,
            who(r.author_kind, r.author_role.as_ref()),
            r.written_at,
            r.text
        ));
        if let Ok(evidence) = serde_json::to_string(&r.evidence)
            && evidence != "{}"
        {
            lines.push(format!("    evidence {evidence}"));
        }
        for a in &r.anchors {
            lines.push(format!("    anchor {} (blob {})", a.path, a.blob));
        }
        if let Some(recheck) = &r.recheck {
            lines.push(format!("    recheck: {recheck}"));
        }
    }
    for c in &e.checks {
        lines.push(format!(
            "  check of revision {} by {} at {}: exit {} at {} in {} s: {}",
            c.n,
            who(c.run_by_kind, c.run_by_role.as_ref()),
            c.at,
            c.exit_code,
            c.commit_sha.as_deref().unwrap_or("no commit"),
            c.seconds,
            c.output
        ));
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
