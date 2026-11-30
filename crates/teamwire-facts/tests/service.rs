//! The fact sheet's service against real git repositories: one test per
//! status row and per evidence refusal (ADR 0063 decisions 3 and 4), the
//! re-check, and the helpers close uses.
#![expect(
    clippy::redundant_closure_for_method_calls,
    reason = "`FactReadTx::events` as a path does not infer the transaction's lifetime for `FactStore::read`"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

#[path = "support/bed.rs"]
pub mod bed;

use std::time::Duration;

use bed::Bed;
use teamwire_core::fact::{
    DecidedBy, FactEventType, FactEvidence, Grade, Kind, Scope, State, Status,
};
use teamwire_core::{
    Actor, HarnessId, HostId, Member, MemberKind, MemberState, Mode, Role, TeamName, TeamState,
    Ulid,
};
use teamwire_facts::{
    AddRequest, Caller, CheckOutcome, CheckRequest, EntryChange, FactError, ListQuery, Select,
    TeamInfo, WriteReport, accept, add, check, export_team, list, proposals_of_team, purge, reject,
    retire, retire_team_entries, show, team_entries_to_retire, update,
};
use teamwire_store::FactStore;

const FILES: &[(&str, &str)] = &[
    ("src/lib.rs", "line one\nline two\nline three\n"),
    ("src/other.rs", "other\n"),
];

fn reported(text: &str) -> AddRequest {
    AddRequest {
        kind: Kind::Fact,
        scope: Scope::Repository,
        text: text.to_owned(),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the user said so on 2026-12-01".to_owned()),
            ..FactEvidence::default()
        },
        anchors: Vec::new(),
        recheck: None,
        propose: false,
        key: None,
    }
}

fn anchored(text: &str, recheck: Option<&str>) -> AddRequest {
    AddRequest {
        anchors: vec!["src/lib.rs".to_owned()],
        recheck: recheck.map(str::to_owned),
        ..reported(text)
    }
}

fn status_of(bed: &Bed, id: &str) -> Status {
    let view = show(&bed.env(), &bed.shell(), id, false, None);
    view.entries.first().unwrap().status
}

/// The refusal's `code: message`.
fn refusal(result: Result<WriteReport, FactError>) -> String {
    let err = result.unwrap_err();
    assert!(matches!(err, FactError::Refused(_)), "{err:?}");
    err.to_string()
}

fn team(name: &str) -> TeamInfo {
    TeamInfo {
        ulid: Ulid::from_parts(bed::start(), 5),
        name: TeamName::parse(name).unwrap(),
        state: TeamState::Open,
        created_at: bed::start(),
        refs: Vec::new(),
    }
}

// ---- status, one test per row ----

#[test]
fn the_state_decides_for_purged_retired_rejected_and_proposed() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let a = add(&env, &shell, &reported("a")).unwrap();
    let b = add(&env, &shell, &reported("b")).unwrap();
    let c = add(
        &env,
        &shell,
        &AddRequest {
            propose: true,
            ..reported("c")
        },
    )
    .unwrap();
    let d = add(
        &env,
        &shell,
        &AddRequest {
            propose: true,
            ..reported("d")
        },
    )
    .unwrap();
    purge(&env, &shell, &a.display_id, "a secret").unwrap();
    retire(&env, &shell, &b.display_id, "wrong", None).unwrap();
    reject(&env, &shell, &c.display_id, "not needed").unwrap();
    assert_eq!(status_of(&bed, &a.display_id), Status::Purged);
    assert_eq!(status_of(&bed, &b.display_id), Status::Retired);
    assert_eq!(status_of(&bed, &c.display_id), Status::Rejected);
    assert_eq!(status_of(&bed, &d.display_id), Status::Proposed);
    accept(&env, &shell, &d.display_id).unwrap();
    assert_eq!(status_of(&bed, &d.display_id), Status::Current);
}

#[test]
fn an_active_decision_is_current_even_when_old() {
    let bed = Bed::new(FILES);
    let decision = AddRequest {
        kind: Kind::Decision,
        grade: None,
        evidence: FactEvidence {
            decided_by: Some(DecidedBy::User),
            decided_on: Some("2026-12-01".to_owned()),
            ..FactEvidence::default()
        },
        ..reported("Teams run wire-worktree.sh as setup")
    };
    let d = add(&bed.env(), &bed.shell(), &decision).unwrap();
    bed.clock.advance(Duration::from_secs(90 * 24 * 3600));
    assert_eq!(status_of(&bed, &d.display_id), Status::Current);
}

#[test]
fn a_failing_check_at_or_after_the_newest_revision_is_contradicted() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(
        &env,
        &shell,
        &anchored("lib has three lines", Some("exit 3")),
    )
    .unwrap();
    let report = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    )
    .unwrap();
    assert_eq!(report.exit_code(), 2);
    assert_eq!(
        report.lines.first().unwrap().outcome,
        CheckOutcome::Failed { exit_code: 3 }
    );
    assert_eq!(status_of(&bed, &f.display_id), Status::Contradicted);
    // A new revision after the check makes the failed check count no more.
    bed.clock.advance(Duration::from_secs(1));
    update(
        &env,
        &shell,
        &f.display_id,
        &EntryChange {
            recheck: Some("true".to_owned()),
            ..EntryChange::default()
        },
    )
    .unwrap();
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
}

#[test]
fn a_changed_anchor_is_suspect_and_names_the_path() {
    let bed = Bed::new(FILES);
    let f = add(
        &bed.env(),
        &bed.shell(),
        &anchored("lib has three lines", None),
    )
    .unwrap();
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
    bed.repo
        .commit(&[("src/lib.rs", "changed\n")], "change lib");
    let view = show(&bed.env(), &bed.shell(), &f.display_id, false, None);
    let seen = view.entries.first().unwrap();
    assert_eq!(seen.status, Status::Suspect);
    assert_eq!(seen.changed, ["src/lib.rs"]);
    // Read at the first commit, the anchor is unchanged.
    let first = bed.repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
    let at_first = list(
        &bed.env(),
        &bed.shell(),
        &ListQuery {
            at: Some(first.clone()),
            ..ListQuery::default()
        },
    );
    assert_eq!(at_first.entries.len(), 1, "{:?}", at_first.errors);
    let one_at_first = show(&bed.env(), &bed.shell(), &f.display_id, false, Some(&first));
    let seen = one_at_first.entries.first().unwrap();
    assert_eq!(seen.status, Status::Current, "{:?}", one_at_first.errors);
}

#[test]
fn a_passing_check_moves_the_anchors_so_the_fact_is_current_again() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(
        &env,
        &shell,
        &anchored("lib exists", Some("test -f src/lib.rs")),
    )
    .unwrap();
    bed.repo
        .commit(&[("src/lib.rs", "changed\n")], "change lib");
    assert_eq!(status_of(&bed, &f.display_id), Status::Suspect);
    bed.clock.advance(Duration::from_secs(1));
    let report = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Repo(bed.repo.path().to_path_buf()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    )
    .unwrap();
    assert_eq!(report.exit_code(), 0);
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
    let shown = show(&env, &shell, &f.display_id, false, None);
    assert_eq!(shown.entries.first().unwrap().grade, Some(Grade::Checked));
}

#[test]
fn an_entry_of_a_repository_with_no_readable_checkout_is_suspect_with_the_reason() {
    let bed = Bed::new(FILES);
    let f = add(
        &bed.env(),
        &bed.shell(),
        &anchored("lib has three lines", None),
    )
    .unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let outside = Caller::Shell {
        team: None,
        dir: Some(elsewhere.path().to_path_buf()),
    };
    // The entry's checkout still reads: it is compared at that HEAD.
    let view = list(
        &bed.env(),
        &outside,
        &ListQuery {
            id: Some(f.display_id.clone()),
            ..ListQuery::default()
        },
    );
    assert_eq!(view.entries.first().unwrap().status, Status::Current);
    // With the checkout gone, git cannot answer, and the fact is suspect.
    let root = bed.repo.real();
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    let view = list(
        &bed.env(),
        &outside,
        &ListQuery {
            id: Some(f.display_id.clone()),
            ..ListQuery::default()
        },
    );
    let seen = view.entries.first().unwrap();
    assert_eq!(seen.status, Status::Suspect);
    assert!(
        seen.reason
            .as_deref()
            .unwrap_or("")
            .contains("no git checkout"),
        "{seen:?}"
    );
}

#[test]
fn an_unanchored_fact_with_no_revision_or_passing_check_in_30_days_is_old() {
    let bed = Bed::new(FILES);
    let f = add(&bed.env(), &bed.shell(), &reported("rtk wraps git output")).unwrap();
    bed.clock.advance(Duration::from_secs(30 * 24 * 3600));
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
    bed.clock.advance(Duration::from_secs(1));
    assert_eq!(status_of(&bed, &f.display_id), Status::Old);
    // The default list shows current entries only.
    assert!(
        list(&bed.env(), &bed.shell(), &ListQuery::default())
            .entries
            .is_empty()
    );
}

#[test]
fn any_other_active_fact_is_current() {
    let bed = Bed::new(FILES);
    let f = add(
        &bed.env(),
        &bed.shell(),
        &anchored("lib has three lines", None),
    )
    .unwrap();
    bed.repo
        .commit(&[("src/other.rs", "changed\n")], "an unanchored file");
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
    let listed = list(&bed.env(), &bed.shell(), &ListQuery::default());
    assert_eq!(listed.entries.len(), 1);
}

// ---- evidence, one test per refusal ----

fn refused_add(bed: &Bed, req: &AddRequest) -> String {
    refusal(add(&bed.env(), &bed.shell(), req))
}

fn observed(bed: &Bed) -> AddRequest {
    AddRequest {
        grade: Some(Grade::Observed),
        evidence: FactEvidence {
            command: Some("cargo test -p teamwire-store".to_owned()),
            exit_code: Some(0),
            commit: Some(bed.repo.head()),
            output: Some("test result: ok".to_owned()),
            ..FactEvidence::default()
        },
        ..reported("the store tests pass")
    }
}

fn read_fact(bed: &Bed, cite: &str) -> AddRequest {
    AddRequest {
        grade: Some(Grade::Read),
        evidence: FactEvidence {
            commit: Some(bed.repo.head()),
            cites: vec![cite.to_owned()],
            ..FactEvidence::default()
        },
        ..reported("lib.rs says line two")
    }
}

#[test]
fn a_machine_fact_with_a_commit_can_be_updated() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(
        &env,
        &shell,
        &AddRequest {
            scope: Scope::Machine,
            ..observed(&bed)
        },
    )
    .unwrap();
    let updated = update(
        &env,
        &shell,
        &f.display_id,
        &EntryChange {
            text: Some("the observation, reworded".to_owned()),
            ..EntryChange::default()
        },
    );
    assert!(
        matches!(&updated, Ok(r) if r.revision == Some(2)),
        "{updated:?}"
    );
}

#[test]
fn an_observed_fact_needs_its_command_exit_code_output_and_a_commit_that_resolves() {
    let bed = Bed::new(FILES);
    assert!(add(&bed.env(), &bed.shell(), &observed(&bed)).is_ok());
    let mut no_command = observed(&bed);
    no_command.evidence.command = None;
    assert!(refused_add(&bed, &no_command).contains("needs the command"));
    let mut no_exit = observed(&bed);
    no_exit.evidence.exit_code = None;
    assert!(refused_add(&bed, &no_exit).contains("needs the exit code"));
    let mut no_output = observed(&bed);
    no_output.evidence.output = None;
    assert!(refused_add(&bed, &no_output).contains("needs the output"));
    let mut no_commit = observed(&bed);
    no_commit.evidence.commit = None;
    assert!(refused_add(&bed, &no_commit).contains("needs the commit"));
    let mut bad_commit = observed(&bed);
    bad_commit.evidence.commit = Some("0123456789abcdef0123456789abcdef01234567".to_owned());
    let why = refused_add(&bed, &bad_commit);
    assert!(why.starts_with("invalid.fact_evidence"), "{why}");
    assert!(why.contains("names no commit"), "{why}");
    let mut machine = observed(&bed);
    machine.scope = Scope::Machine;
    machine.evidence.commit = None;
    assert!(add(&bed.env(), &bed.shell(), &machine).is_ok());
}

#[test]
fn a_path_with_a_control_character_is_refused_as_an_anchor_or_a_cite() {
    // A file that git holds under a name with a newline, which would print
    // as a second, forged line wherever the path is shown.
    let forged = "bad\nwarning: forged";
    let bed = Bed::new(&[("src/lib.rs", "one\n"), (forged, "x\n")]);
    let anchored = AddRequest {
        anchors: vec![forged.to_owned()],
        ..reported("anchored at a forged name")
    };
    let cited = read_fact(&bed, &format!("{forged}:1"));
    for req in [anchored, cited] {
        let refused = add(&bed.env(), &bed.shell(), &req);
        assert!(
            matches!(&refused, Err(e) if e.to_string().contains("control character")),
            "{refused:?}"
        );
    }
}

#[test]
fn a_read_fact_needs_cites_of_existing_lines_at_a_commit_and_no_machine_scope() {
    let bed = Bed::new(FILES);
    let ok = add(&bed.env(), &bed.shell(), &read_fact(&bed, "src/lib.rs:3")).unwrap();
    let shown = show(&bed.env(), &bed.shell(), &ok.display_id, false, None);
    let anchors = &shown
        .entries
        .first()
        .unwrap()
        .entry
        .revisions
        .first()
        .unwrap()
        .anchors;
    assert_eq!(anchors.first().unwrap().path, "src/lib.rs");

    assert!(refused_add(&bed, &read_fact(&bed, "src/lib.rs:4")).contains("has 3 lines"));
    assert!(refused_add(&bed, &read_fact(&bed, "src/gone.rs:1")).contains("is no file"));
    assert!(refused_add(&bed, &read_fact(&bed, "src/lib.rs")).contains("PATH:LINE"));
    let mut no_cites = read_fact(&bed, "src/lib.rs:1");
    no_cites.evidence.cites.clear();
    assert!(refused_add(&bed, &no_cites).contains("one or more"));
    let mut no_commit = read_fact(&bed, "src/lib.rs:1");
    no_commit.evidence.commit = None;
    assert!(refused_add(&bed, &no_commit).contains("needs the commit"));
    let mut machine = read_fact(&bed, "src/lib.rs:1");
    machine.scope = Scope::Machine;
    assert!(refused_add(&bed, &machine).contains("machine fact cannot be graded read"));
}

#[test]
fn a_reported_fact_needs_a_source_and_takes_no_other_field() {
    let bed = Bed::new(FILES);
    let mut no_source = reported("x");
    no_source.evidence.source = None;
    assert!(refused_add(&bed, &no_source).contains("needs its source"));
    let mut blank = reported("x");
    blank.evidence.source = Some("   ".to_owned());
    assert!(refused_add(&bed, &blank).contains("source is empty"));
    let mut stray = reported("x");
    stray.evidence.exit_code = Some(0);
    assert!(refused_add(&bed, &stray).contains("takes no exit_code"));
}

#[test]
fn a_decision_has_no_grade_and_needs_who_and_a_date() {
    let bed = Bed::new(FILES);
    let decision = |by: Option<DecidedBy>, on: Option<&str>, grade: Option<Grade>| AddRequest {
        kind: Kind::Decision,
        grade,
        evidence: FactEvidence {
            decided_by: by,
            decided_on: on.map(str::to_owned),
            ..FactEvidence::default()
        },
        ..reported("use develop")
    };
    assert!(refused_add(&bed, &decision(None, Some("2026-12-01"), None)).contains("decided_by"));
    assert!(
        refused_add(&bed, &decision(Some(DecidedBy::Lead), Some("1 Dec"), None))
            .contains("not YYYY-MM-DD")
    );
    assert!(
        refused_add(
            &bed,
            &decision(
                Some(DecidedBy::Lead),
                Some("2026-12-01"),
                Some(Grade::Reported)
            )
        )
        .contains("has no grade")
    );
}

#[test]
fn checked_is_never_written_and_an_anchor_must_exist_at_head() {
    let bed = Bed::new(FILES);
    let checked = AddRequest {
        grade: Some(Grade::Checked),
        ..reported("x")
    };
    assert!(refused_add(&bed, &checked).contains("set only by a passing check"));
    let missing = AddRequest {
        anchors: vec!["src/gone.rs".to_owned()],
        ..reported("x")
    };
    assert!(refused_add(&bed, &missing).contains("anchor src/gone.rs is no file at HEAD"));
    let machine = AddRequest {
        scope: Scope::Machine,
        anchors: vec!["src/lib.rs".to_owned()],
        ..reported("x")
    };
    assert!(refused_add(&bed, &machine).contains("machine fact takes no anchor"));
}

#[test]
fn text_over_the_cap_is_refused_whole() {
    let bed = Bed::new(FILES);
    let long = reported(&"x".repeat(301));
    assert!(refused_add(&bed, &long).starts_with("invalid.fact_text"));
}

#[test]
fn a_refusal_stores_only_its_event() {
    let bed = Bed::new(FILES);
    let _refused = refused_add(&bed, &reported(""));
    let store = FactStore::open_read_only(bed.home.path()).unwrap().unwrap();
    let events = store.read(|tx| tx.events()).unwrap();
    let kinds: Vec<FactEventType> = events.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [FactEventType::EntryRefused]);
    assert!(store.entries().unwrap().items.is_empty());
}

#[test]
fn a_second_add_with_the_same_key_returns_the_first_entry() {
    let bed = Bed::new(FILES);
    let req = AddRequest {
        key: Some("memwire:7".to_owned()),
        ..reported("a")
    };
    let first = add(&bed.env(), &bed.shell(), &req).unwrap();
    let again = add(&bed.env(), &bed.shell(), &req).unwrap();
    assert!(!first.duplicate_of_key);
    assert!(again.duplicate_of_key);
    assert_eq!(again.display_id, first.display_id);
    assert_eq!(again.ulid, first.ulid);
}

#[test]
fn a_keyed_retry_returns_the_first_entry_after_its_anchor_is_gone() {
    let bed = Bed::new(FILES);
    let req = AddRequest {
        key: Some("memwire:8".to_owned()),
        anchors: vec!["src/other.rs".to_owned()],
        ..reported("other exists")
    };
    let first = add(&bed.env(), &bed.shell(), &req).unwrap();
    bed.repo.git(&["rm", "--quiet", "src/other.rs"]);
    bed.repo.commit(&[], "remove other");
    let again = add(&bed.env(), &bed.shell(), &req).unwrap();
    assert!(again.duplicate_of_key);
    assert_eq!(again.ulid, first.ulid);
    assert_eq!(again.revision, None);
    let store = FactStore::open_read_only(bed.home.path()).unwrap().unwrap();
    let events = store.read(|tx| tx.events()).unwrap();
    let kinds: Vec<FactEventType> = events.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [FactEventType::EntryAdded]);
}

#[test]
fn a_write_that_names_a_closing_team_is_refused() {
    let bed = Bed::new(FILES);
    let mut closing = team("alpha");
    closing.state = TeamState::Closing;
    let caller = Caller::Shell {
        team: Some(closing),
        dir: Some(bed.repo.path().to_path_buf()),
    };
    let why = refusal(add(&bed.env(), &caller, &reported("x")));
    assert!(why.starts_with("refused.team_closed"), "{why}");
}

// ---- re-check ----

/// An implementer `api` of `team`, working in the bed's repository.
fn implementer(bed: &Bed, team: TeamInfo) -> Caller {
    Caller::Member {
        member: Box::new(Member {
            role: Role::parse("api").unwrap(),
            title: "t".to_owned(),
            kind: MemberKind::Implementer,
            mode: Mode::Pane,
            harness: HarnessId::from_static("pi"),
            host: HostId::from_static("herdr"),
            place: None,
            session_id: None,
            cwd: bed.repo.path().to_path_buf(),
            repo: Some(bed.repo.path().to_path_buf()),
            branch: None,
            base: None,
            base_sha: None,
            check: None,
            owns: Vec::new(),
            deadline_s: 1800,
            state: MemberState::Started,
            generation: 1,
            gen_started_at: bed::start(),
            gate_told_generation: None,
            removed_at: None,
            removed_note: None,
            quiet: false,
            set: None,
        }),
        team,
    }
}

#[test]
fn a_member_of_a_closing_team_may_not_store_a_check() {
    let bed = Bed::new(FILES);
    let f = add(&bed.env(), &bed.shell(), &anchored("lib", Some("true"))).unwrap();
    let mut closing = team("alpha");
    closing.state = TeamState::Closing;
    let member = implementer(&bed, closing);
    let result = check(
        &bed.env(),
        &member,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: None,
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    );
    let why = result.map(|r| r.lines).unwrap_err().to_string();
    assert!(why.starts_with("refused.team_closed"), "{why}");
    let entry = show(&bed.env(), &bed.shell(), &f.display_id, true, None);
    assert!(entry.entries.first().unwrap().entry.checks.is_empty());
    // The user's check stays allowed, even when it names that team.
    let mut closed = team("alpha");
    closed.state = TeamState::Closed;
    let user = Caller::Shell {
        team: Some(closed),
        dir: Some(bed.repo.path().to_path_buf()),
    };
    let by_user = check(
        &bed.env(),
        &user,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    );
    assert_eq!(by_user.unwrap().exit_code(), 0);
}

#[test]
fn a_passing_check_after_an_anchored_file_is_deleted_makes_the_fact_current() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let req = AddRequest {
        anchors: vec!["src/other.rs".to_owned()],
        recheck: Some("true".to_owned()),
        ..reported("other.rs is optional")
    };
    let f = add(&env, &shell, &req).unwrap();
    bed.repo.git(&["rm", "--quiet", "src/other.rs"]);
    bed.repo.commit(&[], "remove other");
    assert_eq!(status_of(&bed, &f.display_id), Status::Suspect);
    bed.clock.advance(Duration::from_secs(1));
    let report = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    )
    .unwrap();
    assert_eq!(report.exit_code(), 0);
    assert_eq!(status_of(&bed, &f.display_id), Status::Current);
}

#[test]
fn a_check_that_ends_after_a_purge_stores_no_output() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(&env, &shell, &anchored("leaky", Some("printf LEAK-555"))).unwrap();
    let home = bed.home.path().to_path_buf();
    let ulid = f.ulid;
    // The user purges the fact while its recheck runs.
    bed.platform.before_next_run("sh", move || {
        let mut store = FactStore::open(&home).unwrap();
        store
            .write(|tx| tx.purge(bed::start(), &ulid, "a leaked secret", &Actor::User))
            .unwrap();
    });
    let _report = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    )
    .unwrap();
    let view = show(&env, &shell, &f.display_id, true, None);
    let entry = &view.entries.first().unwrap().entry;
    assert_eq!(entry.state, State::Purged);
    let outputs: Vec<&str> = entry.checks.iter().map(|c| c.output.as_str()).collect();
    assert!(
        outputs.iter().all(|o| !o.contains("LEAK-555")),
        "a check stored its output after the purge: {outputs:?}"
    );
}

#[test]
fn a_check_skips_a_fact_with_no_recheck_and_refuses_it_by_id() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(&env, &shell, &reported("no recheck")).unwrap();
    let by_repo = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Repo(bed.repo.path().to_path_buf()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    )
    .unwrap();
    assert_eq!(
        by_repo.lines.first().unwrap().outcome,
        CheckOutcome::Skipped {
            reason: "no recheck command".to_owned()
        }
    );
    let by_id = check(
        &env,
        &shell,
        &CheckRequest {
            select: Select::Id(f.display_id.clone()),
            dir: Some(bed.repo.path().to_path_buf()),
            pinned: None,
            timeout: Duration::from_secs(10),
            worktrees: Vec::new(),
        },
    );
    assert_eq!(
        by_id.unwrap_err().to_string(),
        format!("invalid.argument: {} has no recheck command", f.display_id)
    );
}

#[test]
fn a_pinned_check_needs_a_detached_checkout_outside_every_worktree() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(
        &env,
        &shell,
        &anchored("lib exists", Some("test -f src/lib.rs")),
    )
    .unwrap();
    let pinned = |dir: &std::path::Path, worktrees: Vec<std::path::PathBuf>| CheckRequest {
        select: Select::Id(f.display_id.clone()),
        dir: None,
        pinned: Some(dir.to_path_buf()),
        timeout: Duration::from_secs(10),
        worktrees,
    };
    let on_branch = check(&env, &shell, &pinned(bed.repo.path(), Vec::new()));
    assert!(
        format!("{on_branch:?}").contains("detached HEAD"),
        "{on_branch:?}"
    );
    bed.repo.git(&["checkout", "--quiet", "--detach"]);
    let inside = check(
        &env,
        &shell,
        &pinned(bed.repo.path(), vec![bed.repo.real()]),
    );
    assert!(
        format!("{inside:?}").contains("inside the member worktree"),
        "{inside:?}"
    );
    let report = check(&env, &shell, &pinned(bed.repo.path(), Vec::new())).unwrap();
    assert_eq!(report.exit_code(), 0);
    assert_eq!(report.lines.first().unwrap().commit, Some(bed.repo.head()));
}

/// The anchor blobs of the entry's newest check.
fn checked_blobs(bed: &Bed, id: &str) -> Option<std::collections::BTreeMap<String, String>> {
    let store = FactStore::open_read_only(bed.home.path()).unwrap().unwrap();
    let entry = store.read(|tx| tx.entry(id)).unwrap().unwrap();
    entry.checks.last().map(|c| c.anchor_blobs.clone())
}

#[test]
fn a_pinned_check_accepts_a_clone_whose_origin_is_the_facts_local_repository() {
    let bed = Bed::new(FILES);
    let (env, shell) = (bed.env(), bed.shell());
    let f = add(
        &env,
        &shell,
        &anchored("lib exists", Some("test -f src/lib.rs")),
    )
    .unwrap();
    let clone = bed.home.path().join("clone");
    let clone_arg = clone.display().to_string();
    let origin = bed.repo.real().display().to_string();
    bed.repo.git(&["clone", "--quiet", &origin, &clone_arg]);
    bed.repo
        .git(&["-C", &clone_arg, "checkout", "--quiet", "--detach"]);
    let pinned = || CheckRequest {
        select: Select::Id(f.display_id.clone()),
        dir: None,
        pinned: Some(clone.clone()),
        timeout: Duration::from_secs(10),
        worktrees: Vec::new(),
    };
    let set_origin = |url: &str| {
        bed.repo
            .git(&["-C", &clone_arg, "remote", "set-url", "origin", url]);
    };
    for url in [origin.clone(), format!("file://{origin}")] {
        set_origin(&url);
        let report = check(&env, &shell, &pinned());
        assert!(
            matches!(&report, Ok(r) if r.exit_code() == 0),
            "{url}: {report:?}"
        );
        let blobs = checked_blobs(&bed, &f.display_id).unwrap_or_default();
        assert_eq!(
            blobs.keys().collect::<Vec<_>>(),
            ["src/lib.rs"],
            "{url}: the check records the anchor's blob in the clone"
        );
    }
    // A network URL never matches, even when the clone holds a folder at
    // the path the URL would name if it were read as a local path.
    let network = [
        "https://example.com/proj.git",
        "git@example.com:proj.git",
        "ssh://example.com/proj.git",
    ];
    for url in network {
        let lookalike = clone.join(url);
        std::fs::create_dir_all(lookalike.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(bed.repo.real(), &lookalike).unwrap();
    }
    let other = bed::Repo::init(FILES);
    for url in network
        .into_iter()
        .map(str::to_owned)
        .chain([other.real().display().to_string()])
    {
        set_origin(&url);
        let refused = check(&env, &shell, &pinned());
        assert!(
            format!("{refused:?}").contains("is not a checkout of its repository"),
            "{url}: {refused:?}"
        );
    }
}

// ---- close ----

#[test]
fn close_exports_the_teams_entries_and_retires_its_working_memory_once() {
    let bed = Bed::new(FILES);
    let env = bed.env();
    let alpha = team("alpha");
    let caller = Caller::Shell {
        team: Some(alpha.clone()),
        dir: Some(bed.repo.path().to_path_buf()),
    };
    let none = export_team(&env, &alpha.ulid).unwrap();
    assert_eq!(none.get("entries"), Some(&serde_json::json!([])));
    assert!(!bed.home.path().join("facts").exists());
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed::start()).unwrap(),
        0
    );
    assert!(!bed.home.path().join("facts").exists());

    let working = add(
        &env,
        &caller,
        &AddRequest {
            scope: Scope::Team,
            ..reported("w")
        },
    )
    .unwrap();
    let lasting = add(&env, &caller, &reported("r")).unwrap();
    let proposal = add(
        &env,
        &caller,
        &AddRequest {
            propose: true,
            ..reported("p")
        },
    )
    .unwrap();
    let other = add(&env, &bed.shell(), &reported("not this team")).unwrap();
    let exported = export_team(&env, &alpha.ulid).unwrap();
    let ids: Vec<&str> = exported
        .get("entries")
        .and_then(|e| e.as_array())
        .unwrap()
        .iter()
        .map(|e| e.get("display_id").and_then(|d| d.as_str()).unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            &working.display_id,
            &lasting.display_id,
            &proposal.display_id
        ]
    );
    assert!(!ids.contains(&other.display_id.as_str()));
    assert_eq!(
        proposals_of_team(&env, &alpha.ulid).unwrap(),
        std::slice::from_ref(&proposal.display_id)
    );

    assert_eq!(
        team_entries_to_retire(&env, &alpha.ulid).unwrap(),
        std::slice::from_ref(&working.display_id)
    );
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed::start()).unwrap(),
        1
    );
    assert_eq!(
        retire_team_entries(&env, &alpha.ulid, bed::start()).unwrap(),
        0
    );
    assert_eq!(
        team_entries_to_retire(&env, &alpha.ulid).unwrap(),
        Vec::<String>::new()
    );
    assert_eq!(status_of(&bed, &working.display_id), Status::Retired);
    assert_eq!(status_of(&bed, &lasting.display_id), Status::Current);
    assert_eq!(status_of(&bed, &proposal.display_id), Status::Proposed);
}
