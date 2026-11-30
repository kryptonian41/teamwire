//! `teamwire facts add`, `update`, `retire`, `accept`, `reject` and
//! `purge`. Each prints the entry's display id and state, or with `--json`
//! the service's `WriteReport`.

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use teamwire_core::fact::FactEvidence;
use teamwire_facts::{
    AddRequest, Caller, CheckRequest, EntryChange, FactError, Select, WriteReport,
};

use super::check::render;
use super::{Access, At, caller, failed};
use crate::cmd::shared::{PARTIAL, STORE, fail, say, warn};
use crate::{
    FactsAcceptArgs, FactsAddArgs, FactsReasonArgs, FactsRetireArgs, FactsUpdateArgs,
    RevisionFlags, WriteFlags,
};

/// The timeout of `--check-now`, the same default as `facts check`.
const CHECK_NOW_TIMEOUT: Duration = Duration::from_secs(120);

fn evidence(f: &RevisionFlags) -> FactEvidence {
    FactEvidence {
        command: f.command.clone(),
        exit_code: f.exit_code,
        commit: f.commit.clone(),
        output: f.output.clone(),
        cites: f.cite.clone(),
        source: f.source.clone(),
        decided_by: f.decided_by,
        decided_on: f.decided_on.clone(),
    }
}

/// Whether any evidence flag was given, so an update replaces the evidence.
fn evidence_given(f: &RevisionFlags) -> bool {
    evidence(f) != FactEvidence::default()
}

pub(super) fn add(at: &At<'_>, a: &FactsAddArgs) -> ExitCode {
    let w = &a.write;
    let who = match caller(at, Access::Write, w.team.as_deref(), w.repo.as_deref()) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    let req = AddRequest {
        kind: a.kind,
        scope: a.scope,
        text: a.text.clone(),
        grade: a.revision.grade,
        evidence: evidence(&a.revision),
        anchors: a.revision.anchor.clone(),
        recheck: a.revision.recheck.clone(),
        propose: a.propose,
        key: a.key.clone(),
    };
    let report = teamwire_facts::add(&at.env, &who, &req);
    finish(at, &who, w, report, |r| {
        if r.duplicate_of_key {
            format!(
                "{} already holds this key; nothing was written [{}] {}",
                r.display_id, r.ulid, r.state
            )
        } else {
            format!("added {} {} [{}]", r.display_id, r.state, r.ulid)
        }
    })
}

pub(super) fn update(at: &At<'_>, a: &FactsUpdateArgs) -> ExitCode {
    let w = &a.write;
    let who = match caller(at, Access::Write, w.team.as_deref(), w.repo.as_deref()) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    let f = &a.revision;
    let change = EntryChange {
        text: a.text.clone(),
        grade: f.grade,
        evidence: (f.grade.is_some() || evidence_given(f)).then(|| evidence(f)),
        anchors: (!f.anchor.is_empty()).then(|| f.anchor.clone()),
        recheck: f.recheck.clone(),
    };
    let report = teamwire_facts::update(&at.env, &who, &a.id, &change);
    finish(at, &who, w, report, |r| {
        format!(
            "revised {} to revision {} [{}]",
            r.display_id,
            r.revision.unwrap_or_default(),
            r.ulid
        )
    })
}

pub(super) fn retire(at: &At<'_>, a: &FactsRetireArgs) -> ExitCode {
    state_change(at, a.json, "retired", |env, who| {
        teamwire_facts::retire(env, who, &a.id, &a.reason, a.replaced_by.as_deref())
    })
}

pub(super) fn accept(at: &At<'_>, a: &FactsAcceptArgs) -> ExitCode {
    state_change(at, a.json, "accepted", |env, who| {
        teamwire_facts::accept(env, who, &a.id)
    })
}

pub(super) fn reject(at: &At<'_>, a: &FactsReasonArgs) -> ExitCode {
    state_change(at, a.json, "rejected", |env, who| {
        teamwire_facts::reject(env, who, &a.id, &a.reason)
    })
}

pub(super) fn purge(at: &At<'_>, a: &FactsReasonArgs) -> ExitCode {
    state_change(at, a.json, "purged", |env, who| {
        teamwire_facts::purge(env, who, &a.id, &a.reason)
    })
}

fn state_change(
    at: &At<'_>,
    json: bool,
    done: &str,
    write: impl FnOnce(&teamwire_facts::FactsEnv<'_>, &Caller) -> Result<WriteReport, FactError>,
) -> ExitCode {
    let who = match caller(at, Access::Write, None, None) {
        Ok(caller) => caller,
        Err(code) => return code,
    };
    match write(&at.env, &who) {
        Ok(report) => print(&report, json, None, |r| {
            format!("{done} {} [{}]", r.display_id, r.ulid)
        }),
        Err(e) => failed(&e),
    }
}

/// Prints an add's or an update's report, then runs `--check-now`. A failed
/// check keeps the entry and exits 0; a refused one exits 2, because the
/// write was stored.
fn finish(
    at: &At<'_>,
    who: &Caller,
    w: &WriteFlags,
    report: Result<WriteReport, FactError>,
    text: impl FnOnce(&WriteReport) -> String,
) -> ExitCode {
    let report = match report {
        Ok(report) => report,
        Err(e) => return failed(&e),
    };
    let checked = match (&w.in_dir, w.check_now) {
        (Some(dir), true) => Some(check_now(at, who, &report, dir)),
        _ => None,
    };
    match checked {
        None => print(&report, w.json, None, text),
        Some(Ok(lines)) => print(&report, w.json, Some(&lines), text),
        Some(Err(e)) => {
            let _printed = print(&report, w.json, None, text);
            warn(&format!("teamwire facts: the check did not run: {e}"));
            ExitCode::from(PARTIAL)
        }
    }
}

fn check_now(
    at: &At<'_>,
    who: &Caller,
    report: &WriteReport,
    dir: &Path,
) -> Result<teamwire_facts::CheckReport, FactError> {
    let req = CheckRequest {
        select: Select::Id(report.display_id.clone()),
        dir: Some(dir.to_path_buf()),
        pinned: None,
        timeout: CHECK_NOW_TIMEOUT,
        worktrees: Vec::new(),
    };
    teamwire_facts::check(&at.env, who, &req)
}

/// The report as one line of text, or as JSON with the check's report under
/// `check` when one ran.
fn print(
    report: &WriteReport,
    json: bool,
    check: Option<&teamwire_facts::CheckReport>,
    text: impl FnOnce(&WriteReport) -> String,
) -> ExitCode {
    if json {
        let mut value = match serde_json::to_value(report) {
            Ok(value) => value,
            Err(e) => return fail("facts", &e.to_string(), STORE),
        };
        if let (Some(check), Some(map)) = (check, value.as_object_mut()) {
            match serde_json::to_value(check) {
                Ok(c) => {
                    map.insert("check".to_owned(), c);
                }
                Err(e) => return fail("facts", &e.to_string(), STORE),
            }
        }
        say(&format!("{value}\n"));
    } else {
        let mut out = format!("{}\n", text(report));
        if let Some(check) = check {
            out.push_str(&render(check));
        }
        say(&out);
    }
    ExitCode::SUCCESS
}
