//! The fact sheet at launch (ADR 0063): the pointer line at the end of each
//! member's brief, the counts `member.creating` records, and the planning
//! warnings the lead reads before a launch. A fact store that cannot be read
//! gives a line and a warning; launch never fails because of it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use teamwire_core::fact::{Entry, Kind, Scope, Seat, State, Status};
use teamwire_core::{Clock, Member, MemberState, Platform, Role, Timestamp, Ulid};
use teamwire_facts::{FactsEnv, PointerCounts, ReadAt, Sheet, StatusReader, pointer_counts};
use teamwire_store::NewMember;
use teamwire_verify::Owns;

use crate::{PlannedMember, ValidateEnv};

/// How many `owns` patterns the pointer line names before "and N more".
const NAMED_OWNS: usize = 5;

/// What launch adds for one member: the line for its brief, the counts for
/// `member.creating` (none when the store could not be read), and the
/// warning to print then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pointer {
    pub(crate) line: String,
    pub(crate) seen: Option<PointerCounts>,
    pub(crate) warning: Option<String>,
}

/// The member as its row will read once recorded, so the read rule sees its
/// kind and its quiet mark before the row exists.
fn as_member(new: &NewMember, quiet: bool, at: Timestamp) -> Member {
    Member {
        role: new.role.clone(),
        title: new.title.clone(),
        kind: new.kind,
        mode: new.mode,
        harness: new.harness.clone(),
        host: new.host.clone(),
        place: None,
        session_id: None,
        cwd: new.cwd.clone(),
        repo: new.repo.clone(),
        branch: new.branch.clone(),
        base: new.base.clone(),
        base_sha: new.base_sha.clone(),
        check: new.check.clone(),
        owns: new.owns.clone(),
        deadline_s: new.deadline_s,
        state: MemberState::Creating,
        generation: 1,
        gen_started_at: at,
        gate_told_generation: None,
        removed_at: None,
        removed_note: None,
        quiet,
        set: None,
    }
}

/// The pointer for a member about to be recorded in `team`. Its counts are
/// worked out at its base commit in its repository, else at HEAD of its
/// directory's repository.
pub(crate) fn pointer(
    home: &Path,
    platform: &dyn Platform,
    clock: &dyn Clock,
    new: &NewMember,
    quiet: bool,
    (team, team_created_at): (&Ulid, Timestamp),
) -> Pointer {
    let member = as_member(new, quiet, clock.now());
    let seat = Seat::Member {
        member: &member,
        team,
        team_created_at,
    };
    let env = FactsEnv {
        home,
        platform,
        clock,
    };
    let dir = new.repo.as_deref().unwrap_or(&new.cwd);
    let owns = Owns::new(&new.owns);
    let touches = |path: &str| owns.matches(path);
    let touches: Option<&dyn Fn(&str) -> bool> = if new.owns.is_empty() {
        None
    } else {
        Some(&touches)
    };
    match pointer_counts(
        &env,
        &seat,
        Some(team),
        Some(dir),
        new.base_sha.as_deref(),
        touches,
    ) {
        Ok(counts) => Pointer {
            line: pointer_line(counts, &new.owns, member.is_quiet()),
            seen: Some(counts),
            warning: None,
        },
        Err(e) => unreadable(&new.role, &e.to_string()),
    }
}

/// The pointer when the sheet could not be read: the line says why, the
/// warning names the member, and nothing is counted.
pub(crate) fn unreadable(role: &Role, why: &str) -> Pointer {
    Pointer {
        line: format!("Facts: the fact store could not be read ({why})."),
        seen: None,
        warning: Some(format!(
            "member {role}: the fact store could not be read ({why})"
        )),
    }
}

/// The line itself (ADR 0063 decision 9). A member that records nothing
/// (a quiet member or a closer) is not told to record.
pub(crate) fn pointer_line(counts: PointerCounts, owns: &[String], records_none: bool) -> String {
    let PointerCounts { facts, decisions } = counts;
    if facts == 0 && decisions == 0 {
        return if records_none {
            "Facts: none recorded yet that you may read.".to_owned()
        } else {
            "Facts: none recorded yet for your files. Record what you verify with the \
             team_fact tool."
                .to_owned()
        };
    }
    if owns.is_empty() {
        return format!(
            "Facts: {facts} current facts and {decisions} decisions for this repository and \
             machine. Read them with the team_facts tool before a design choice that depends \
             on the code."
        );
    }
    let shown: Vec<&str> = owns.iter().take(NAMED_OWNS).map(String::as_str).collect();
    let more = owns.len().saturating_sub(NAMED_OWNS);
    let mut named = shown.join(", ");
    if more > 0 {
        named = format!("{named} and {more} more");
    }
    format!(
        "Facts: {facts} current facts and {decisions} decisions touch your files. Read them \
         with the team_facts tool, paths {named}, before a design choice that depends on the \
         code."
    )
}

/// The brief with the pointer line after its text.
pub(crate) fn with_pointer(brief: &str, line: &str) -> String {
    format!("{}\n\n{line}\n", brief.trim_end())
}

/// Where a planned member reads the sheet: its repository at its base, or
/// its directory at HEAD.
fn reader_of(platform: &dyn Platform, m: &PlannedMember) -> (ReadAt, PathBuf) {
    let (dir, at) = match &m.worktree {
        Some(w) => (w.repo.clone(), w.base.clone()),
        None => (m.cwd.clone(), None),
    };
    let reader = ReadAt::resolve(platform, Some(&dir), at.as_deref()).unwrap_or_default();
    (reader, dir)
}

fn warned(status: Status) -> bool {
    matches!(status, Status::Suspect | Status::Contradicted)
}

/// The first planned member, in plan order, whose `owns` matches one of
/// the fact's anchors in the fact's repository: the anchor, the member's
/// role and where it re-checks. Any member may own it, not only the first
/// one the fact concerns.
fn owner<'m>(
    entry: &Entry,
    members: &'m [PlannedMember],
    readers: &'m [(ReadAt, PathBuf)],
) -> Option<(String, &'m Role, &'m Path)> {
    let anchors = entry.live_anchors();
    members.iter().zip(readers).find_map(|(m, (reader, dir))| {
        let here = entry.repo_key.is_some() && entry.repo_key.as_deref() == reader.key();
        if !here || m.spec.owns.is_empty() {
            return None;
        }
        let owns = Owns::new(&m.spec.owns);
        let path = anchors.keys().find(|p| owns.matches(p))?;
        Some((path.clone(), &m.spec.role, dir.as_path()))
    })
}

/// The planning warnings of the fact sheet for the planned members of the
/// team whose ULID is `team` (ADR 0063 decision 9). `team` is `None` at a
/// first launch: no entry can be that team's yet, and an earlier team of
/// the same name is another team. The lead reads them, so every entry
/// counts. They never refuse a launch; an empty sheet runs no git.
pub fn fact_warnings(
    env: &ValidateEnv<'_>,
    members: &[PlannedMember],
    team: Option<&Ulid>,
) -> Vec<String> {
    let facts = FactsEnv {
        home: env.home,
        platform: env.platform,
        clock: env.clock,
    };
    let sheet = match Sheet::read(&facts) {
        Ok(sheet) => sheet,
        Err(e) => return vec![format!("the fact store could not be read ({e})")],
    };
    let live: Vec<&Entry> = sheet
        .entries
        .iter()
        .filter(|e| matches!(e.state, State::Active | State::Proposed))
        .collect();
    if live.is_empty() {
        return Vec::new();
    }
    let now = env.clock.now();
    let readers: Vec<(ReadAt, PathBuf)> =
        members.iter().map(|m| reader_of(env.platform, m)).collect();
    let mut lines = Vec::new();
    let mut said: BTreeSet<String> = BTreeSet::new();
    for (reader, dir) in &readers {
        let mut status_of = StatusReader::new(env.platform, reader);
        for entry in live.iter().filter(|e| e.kind == Kind::Fact) {
            let ours = entry.repo_key.is_some() && entry.repo_key.as_deref() == reader.key();
            let teams = team.is_some() && entry.team_ulid.as_ref() == team;
            if entry.state != State::Active || !(ours || teams) || said.contains(&entry.display_id)
            {
                continue;
            }
            let status = status_of.status(entry, now);
            if !warned(status.status) {
                continue;
            }
            let id = &entry.display_id;
            let line = if let Some((path, role, owner_dir)) = owner(entry, members, &readers) {
                format!(
                    "fact {id} is {} and touches {path}, which {role} owns: re-check it with \
                     teamwire facts check {id} --in {}, or retire it",
                    status.status,
                    owner_dir.display()
                )
            } else {
                // A team fact of another repository re-checks there.
                let root = entry.repo_root.as_deref().unwrap_or(dir);
                let check_in = if ours { dir.as_path() } else { root };
                format!(
                    "fact {id} is {} in {}: re-check it with teamwire facts check {id} --in {}, \
                     or retire it",
                    status.status,
                    root.display(),
                    check_in.display()
                )
            };
            said.insert(id.clone());
            lines.push(line);
        }
    }
    let keys: BTreeSet<&str> = readers.iter().filter_map(|(r, _)| r.key()).collect();
    let proposed = live
        .iter()
        .filter(|e| e.state == State::Proposed)
        .filter(|e| {
            e.scope == Scope::Machine || e.repo_key.as_deref().is_some_and(|k| keys.contains(k))
        })
        .count();
    if proposed > 0 {
        lines.push(format!(
            "{proposed} proposed facts wait for a lead to accept or reject: teamwire facts list \
             --status proposed"
        ));
    }
    lines
}
