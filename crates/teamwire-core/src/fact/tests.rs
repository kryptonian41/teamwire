use std::collections::BTreeMap;
use std::path::PathBuf;

use super::*;
use crate::member::{Member, MemberKind, MemberState, Mode};
use crate::names::{HarnessId, HostId, Role, Ulid};

fn at(secs: i64) -> Timestamp {
    Timestamp::from_unix_millis(1_790_000_000_000 + secs * 1000).unwrap()
}

fn team_a() -> Ulid {
    Ulid::from_parts(at(0), 1)
}

fn team_b() -> Ulid {
    Ulid::from_parts(at(0), 2)
}

fn member(role: &str, kind: MemberKind, quiet: bool) -> Member {
    Member {
        role: Role::parse(role).unwrap(),
        title: "t".to_owned(),
        kind,
        mode: Mode::Pane,
        harness: HarnessId::from_static("pi"),
        host: HostId::from_static("herdr"),
        place: None,
        session_id: None,
        cwd: PathBuf::from("/r"),
        repo: Some(PathBuf::from("/r")),
        branch: None,
        base: None,
        base_sha: None,
        check: None,
        owns: Vec::new(),
        deadline_s: 1800,
        state: MemberState::Started,
        generation: 1,
        gen_started_at: at(100),
        gate_told_generation: None,
        removed_at: None,
        removed_note: None,
        quiet,
        set: None,
    }
}

/// A member of team A, which was created at second 100.
fn seat(m: &Member) -> Seat<'_> {
    static TEAM: std::sync::OnceLock<Ulid> = std::sync::OnceLock::new();
    Seat::Member {
        member: m,
        team: TEAM.get_or_init(team_a),
        team_created_at: at(100),
    }
}

fn revision(n: u32, kind: AuthorKind, role: Option<&str>, secs: i64) -> Revision {
    Revision {
        n,
        text: format!("text {n}"),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the user said so".to_owned()),
            ..FactEvidence::default()
        },
        recheck: None,
        author_kind: kind,
        author_role: role.map(|r| Role::parse(r).unwrap()),
        author_team_ulid: (kind == AuthorKind::Member).then(team_a),
        author_generation: (kind == AuthorKind::Member).then_some(1),
        written_at: at(secs),
        anchors: Vec::new(),
    }
}

fn entry(scope: Scope, state: State, revisions: Vec<Revision>) -> Entry {
    Entry {
        ulid: Ulid::from_parts(at(1), 9),
        display_id: display_id(1),
        kind: Kind::Fact,
        scope,
        repo_key: None,
        repo_root: None,
        team_ulid: (scope == Scope::Team).then(team_a),
        team_name: None,
        refs: Vec::new(),
        state,
        client_key: None,
        created_at: revisions.first().unwrap().written_at,
        updated_at: revisions.first().unwrap().written_at,
        retired_reason: None,
        replaced_by: None,
        purge: None,
        revisions,
        checks: Vec::new(),
    }
}

fn check(kind: AuthorKind, role: Option<&str>, secs: i64, exit_code: i32) -> Check {
    Check {
        ulid: Ulid::from_parts(at(secs), 7),
        n: 1,
        commit_sha: None,
        exit_code,
        seconds: 1,
        output: String::new(),
        anchor_blobs: BTreeMap::new(),
        run_by_kind: kind,
        run_by_role: role.map(|r| Role::parse(r).unwrap()),
        run_by_team_ulid: None,
        at: at(secs),
    }
}

#[test]
fn display_ids_have_at_least_three_digits_and_parse_back() {
    assert_eq!(display_id(1), "f001");
    assert_eq!(display_id(1234), "f1234");
    assert_eq!(parse_display_id("f014"), Some(14));
    assert_eq!(parse_display_id("f14"), None);
    assert_eq!(parse_display_id("m014"), None);
    assert_eq!(parse_display_id("f01x"), None);
}

#[test]
fn an_actor_is_two_columns_and_a_role_named_user_stays_a_member() {
    let user_role = Actor::Member(Role::parse("user").unwrap());
    let (kind, role) = author_of(&user_role).unwrap();
    assert_eq!(kind, AuthorKind::Member);
    assert_eq!(actor_of(kind, role.as_ref()), Some(user_role));
    assert_eq!(author_of(&Actor::User), Some((AuthorKind::User, None)));
    assert_eq!(actor_of(AuthorKind::Member, None), None);
}

/// Every row of the "add" column of ADR 0063 decision 5.
#[test]
fn add_follows_the_write_table() {
    let implementer = member("api", MemberKind::Implementer, false);
    let investigator = member("inv", MemberKind::Investigator, false);
    let closer = member("closer", MemberKind::Closer, false);
    let reviewer = member("rev", MemberKind::Reviewer, false);
    let planner = member("plan", MemberKind::PlanReviewer, false);
    let reconciler = member("join", MemberKind::Reconciler, false);
    let quiet = member("q", MemberKind::Investigator, true);

    for kind in Kind::ALL {
        for scope in Scope::ALL {
            assert_eq!(
                add_state(&Seat::Shell, *kind, *scope, false),
                Ok(State::Active)
            );
            assert_eq!(
                add_state(&Seat::Shell, *kind, *scope, true),
                Ok(State::Proposed)
            );
            assert_eq!(
                add_state(&Seat::Lead, *kind, *scope, false),
                Ok(State::Active)
            );
            assert_eq!(
                add_state(&Seat::Lead, *kind, *scope, true)
                    .unwrap_err()
                    .code(),
                "invalid.argument"
            );
            for writer in [&implementer, &investigator] {
                let got = add_state(&seat(writer), *kind, *scope, false);
                let want = match (kind, scope) {
                    (Kind::Decision, _) => Err("refused.fact_lead_only"),
                    (Kind::Fact, Scope::Team) => Ok(State::Active),
                    (Kind::Fact, _) => Ok(State::Proposed),
                };
                assert_eq!(got.map_err(|e| e.code()), want, "{kind} {scope}");
            }
            for silent in [&closer, &reviewer, &planner, &reconciler, &quiet] {
                assert_eq!(
                    add_state(&seat(silent), *kind, *scope, false),
                    Err(FactRefusal::Quiet),
                    "{} {kind} {scope}",
                    silent.role
                );
            }
        }
    }
}

/// Every row of the update, accept, purge and check columns.
#[test]
fn changes_follow_the_write_table() {
    let implementer = member("api", MemberKind::Implementer, false);
    let other = member("web", MemberKind::Implementer, false);
    let closer = member("closer", MemberKind::Closer, false);
    let reviewer = member("rev", MemberKind::Reviewer, false);
    let quiet = member("q", MemberKind::Implementer, true);
    let mine = entry(
        Scope::Team,
        State::Active,
        vec![revision(1, AuthorKind::Member, Some("api"), 200)],
    );
    let lead_wrote = entry(
        Scope::Team,
        State::Active,
        vec![revision(1, AuthorKind::Lead, None, 200)],
    );
    let code = |r: Result<(), FactRefusal>| r.map_err(|e| e.code());

    for op in [
        WriteOp::Edit,
        WriteOp::Decide,
        WriteOp::Purge,
        WriteOp::Check { pinned: false },
        WriteOp::Check { pinned: true },
    ] {
        assert_eq!(may_change(&Seat::Shell, op, &lead_wrote), Ok(()), "{op:?}");
    }
    assert_eq!(may_change(&Seat::Lead, WriteOp::Edit, &mine), Ok(()));
    assert_eq!(may_change(&Seat::Lead, WriteOp::Decide, &mine), Ok(()));
    assert_eq!(
        code(may_change(&Seat::Lead, WriteOp::Purge, &mine)),
        Err("refused.fact_lead_only")
    );
    assert!(may_change(&Seat::Lead, WriteOp::Check { pinned: false }, &mine).is_err());

    let s = seat(&implementer);
    assert_eq!(may_change(&s, WriteOp::Edit, &mine), Ok(()));
    assert_eq!(
        code(may_change(&s, WriteOp::Edit, &lead_wrote)),
        Err("refused.fact_owner")
    );
    assert_eq!(
        code(may_change(&s, WriteOp::Decide, &mine)),
        Err("refused.fact_lead_only")
    );
    assert_eq!(
        code(may_change(&s, WriteOp::Purge, &mine)),
        Err("refused.fact_lead_only")
    );
    assert_eq!(
        may_change(&s, WriteOp::Check { pinned: false }, &lead_wrote),
        Ok(())
    );
    // An implementer re-checks in its own cwd; only the user and the closer
    // pin a check to another directory.
    assert_eq!(
        code(may_change(&s, WriteOp::Check { pinned: true }, &lead_wrote)),
        Err("invalid.argument")
    );
    assert_eq!(
        code(may_change(&seat(&other), WriteOp::Edit, &mine)),
        Err("refused.fact_owner")
    );

    let c = seat(&closer);
    assert_eq!(
        code(may_change(&c, WriteOp::Edit, &mine)),
        Err("refused.fact_quiet")
    );
    assert_eq!(
        code(may_change(&c, WriteOp::Decide, &mine)),
        Err("refused.fact_lead_only")
    );
    assert_eq!(
        may_change(&c, WriteOp::Check { pinned: true }, &mine),
        Ok(())
    );
    assert_eq!(
        code(may_change(&c, WriteOp::Check { pinned: false }, &mine)),
        Err("invalid.argument")
    );

    for silent in [&reviewer, &quiet] {
        for op in [
            WriteOp::Edit,
            WriteOp::Decide,
            WriteOp::Purge,
            WriteOp::Check { pinned: true },
        ] {
            assert_eq!(
                code(may_change(&seat(silent), op, &lead_wrote)),
                Err("refused.fact_quiet"),
                "{} {op:?}",
                silent.role
            );
        }
    }
}

#[test]
fn a_member_of_another_team_with_the_same_role_is_not_the_owner() {
    let implementer = member("api", MemberKind::Implementer, false);
    let mut theirs = entry(
        Scope::Repository,
        State::Proposed,
        vec![revision(1, AuthorKind::Member, Some("api"), 200)],
    );
    theirs.revisions.first_mut().unwrap().author_team_ulid = Some(team_b());
    assert_eq!(
        may_change(&seat(&implementer), WriteOp::Edit, &theirs),
        Err(FactRefusal::Owner)
    );
}

/// Every row of ADR 0063 decision 6.
#[test]
fn view_follows_the_read_table() {
    let implementer = member("api", MemberKind::Implementer, false);
    let closer = member("closer", MemberKind::Closer, false);
    let reviewer = member("rev", MemberKind::Reviewer, false);
    let planner = member("plan", MemberKind::PlanReviewer, false);
    let reconciler = member("join", MemberKind::Reconciler, false);
    let quiet = member("q", MemberKind::Implementer, true);

    let lead_entry = entry(
        Scope::Repository,
        State::Active,
        vec![revision(1, AuthorKind::Lead, None, 200)],
    );
    let before_launch = entry(
        Scope::Machine,
        State::Active,
        vec![revision(1, AuthorKind::Member, Some("old"), 50)],
    );
    let teammate = entry(
        Scope::Team,
        State::Active,
        vec![revision(1, AuthorKind::Member, Some("api"), 200)],
    );
    let proposed = entry(
        Scope::Repository,
        State::Proposed,
        vec![revision(1, AuthorKind::User, None, 200)],
    );
    let mut other_team = entry(
        Scope::Team,
        State::Active,
        vec![revision(1, AuthorKind::Lead, None, 200)],
    );
    other_team.team_ulid = Some(team_b());
    other_team.display_id = display_id(2);
    let mut purged = entry(
        Scope::Repository,
        State::Purged,
        vec![revision(1, AuthorKind::Lead, None, 200)],
    );
    purged.revisions.first_mut().unwrap().text = String::new();

    let all = [
        &lead_entry,
        &before_launch,
        &teammate,
        &proposed,
        &other_team,
        &purged,
    ];
    for e in all {
        assert_eq!(view(&Seat::Shell, e).as_ref(), Some(e));
        assert_eq!(view(&Seat::Lead, e).as_ref(), Some(e));
    }
    for talking in [&implementer, &closer] {
        for e in all {
            let want = if e.display_id == other_team.display_id {
                None
            } else {
                Some(e)
            };
            assert_eq!(view(&seat(talking), e).as_ref(), want, "{}", talking.role);
        }
    }
    for silent in [&reviewer, &planner, &reconciler, &quiet] {
        let s = seat(silent);
        assert!(view(&s, &lead_entry).is_some(), "{}", silent.role);
        assert!(view(&s, &before_launch).is_some(), "{}", silent.role);
        assert!(view(&s, &teammate).is_none(), "{}", silent.role);
        assert!(view(&s, &proposed).is_none(), "{}", silent.role);
        assert!(view(&s, &other_team).is_none(), "{}", silent.role);
        assert!(view(&s, &purged).is_none(), "{}", silent.role);
    }
}

#[test]
fn a_teammates_entry_that_the_lead_revised_after_launch_stays_hidden_from_a_quiet_reader() {
    let reviewer = member("rev", MemberKind::Reviewer, false);
    let revised = entry(
        Scope::Team,
        State::Active,
        vec![
            revision(1, AuthorKind::Member, Some("api"), 200),
            revision(2, AuthorKind::Lead, None, 300),
        ],
    );
    assert_eq!(view(&seat(&reviewer), &revised), None);
}

#[test]
fn a_quiet_reader_sees_the_newest_revision_and_checks_by_the_user_the_lead_or_before_launch() {
    let reviewer = member("rev", MemberKind::Reviewer, false);
    let mut e = entry(
        Scope::Repository,
        State::Active,
        vec![
            revision(1, AuthorKind::Member, Some("old"), 50),
            revision(2, AuthorKind::Lead, None, 150),
            revision(3, AuthorKind::Member, Some("api"), 200),
        ],
    );
    // Each check names the revision it checked.
    let of = |n: u32, c: Check| Check { n, ..c };
    e.checks = vec![
        of(1, check(AuthorKind::Member, Some("old"), 60, 0)),
        of(2, check(AuthorKind::User, None, 160, 0)),
        of(3, check(AuthorKind::Member, Some("api"), 210, 1)),
    ];
    let seen = view(&seat(&reviewer), &e).unwrap();
    let ns: Vec<u32> = seen.revisions.iter().map(|r| r.n).collect();
    assert_eq!(ns, [1, 2]);
    let checks: Vec<i64> = seen.checks.iter().map(|c| c.at.unix_millis()).collect();
    assert_eq!(checks, [at(60).unix_millis(), at(160).unix_millis()]);
    assert_eq!(seen.shown_grade(), Some(Grade::Checked));
}

#[test]
fn text_is_refused_whole_before_it_is_cleaned_and_output_keeps_its_end() {
    assert_eq!(clean_text("  a\nb  ").unwrap(), "a b");
    assert_eq!(clean_text("   ").unwrap_err().code(), "invalid.fact_text");
    let long = "x".repeat(301);
    assert_eq!(clean_text(&long).unwrap_err().code(), "invalid.fact_text");
    assert_eq!(clean_text(&"x".repeat(300)).unwrap().chars().count(), 300);
    assert_eq!(
        clean_field("recheck", &long).unwrap_err().code(),
        "invalid.fact_evidence"
    );
    let output = format!("{}END", "y".repeat(500));
    let kept = clean_output(&output);
    assert_eq!(kept.chars().count(), 400);
    assert!(kept.ends_with("END"));
    assert!(check_key("memwire:42").is_ok());
    assert!(check_key("has space").is_err());
    assert!(check_key(&"k".repeat(65)).is_err());
    assert_eq!(
        parse_cite("src/a:b.rs:12").unwrap(),
        ("src/a:b.rs".to_owned(), 12)
    );
    assert!(parse_cite("src/a.rs:0").is_err());
    assert!(parse_cite("src/a.rs").is_err());
}

#[test]
fn checked_shows_only_when_the_newest_check_passed_at_or_after_the_newest_revision() {
    let mut e = entry(
        Scope::Machine,
        State::Active,
        vec![revision(1, AuthorKind::User, None, 200)],
    );
    assert_eq!(e.shown_grade(), Some(Grade::Reported));
    e.checks.push(check(AuthorKind::User, None, 200, 0));
    assert_eq!(e.shown_grade(), Some(Grade::Checked));
    e.revisions.push(revision(2, AuthorKind::User, None, 201));
    assert_eq!(e.shown_grade(), Some(Grade::Reported));
}

fn anchor(path: &str, blob: &str) -> Anchor {
    Anchor {
        path: path.to_owned(),
        blob: blob.to_owned(),
        commit: "c0ffee".to_owned(),
    }
}

fn blobs(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(p, b)| ((*p).to_owned(), (*b).to_owned()))
        .collect()
}

#[test]
fn a_check_keeps_the_revisions_blob_for_an_anchor_it_could_not_read() {
    let mut first = revision(1, AuthorKind::User, None, 100);
    first.anchors = vec![anchor("a.rs", "a1"), anchor("b.rs", "b1")];
    let mut e = entry(Scope::Repository, State::Active, vec![first]);
    let mut passed = check(AuthorKind::User, None, 150, 0);
    // The blob of b.rs could not be read during the check.
    passed.anchor_blobs = blobs(&[("a.rs", "a2")]);
    e.checks.push(passed);
    assert_eq!(e.live_anchors(), blobs(&[("a.rs", "a2"), ("b.rs", "b1")]));
}

#[test]
fn a_check_of_an_older_revision_never_counts_for_the_newest() {
    let mut first = revision(1, AuthorKind::User, None, 100);
    first.anchors = vec![anchor("a.rs", "a1")];
    let mut second = revision(2, AuthorKind::User, None, 200);
    second.anchors = vec![anchor("a.rs", "a3")];
    let mut e = entry(Scope::Repository, State::Active, vec![first, second]);
    // A check of revision 1 that finished after revision 2 was written.
    let mut overlapping = check(AuthorKind::User, None, 250, 0);
    overlapping.anchor_blobs = blobs(&[("a.rs", "a-old")]);
    e.checks.push(overlapping);
    assert_eq!(e.shown_grade(), Some(Grade::Reported));
    assert_eq!(e.check_of_newest(), None);
    assert_eq!(e.live_anchors(), blobs(&[("a.rs", "a3")]));
    e.checks.push(check(AuthorKind::User, None, 260, 1));
    assert_eq!(e.check_of_newest(), None, "a failing check of revision 1");
}
