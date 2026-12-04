use super::*;

fn evidence(as_of: &str, n: usize) -> Evidence {
    let entry: teamwire_core::EvidenceEntry = serde_json::from_value(serde_json::json!({
        "task_class": "judgement", "model": "m", "rank": 1, "claim": "c",
        "source": "s", "url": "https://x", "published": "2026-01-01", "kind": "benchmark",
    }))
    .unwrap();
    Evidence {
        as_of: as_of.to_owned(),
        entries: vec![entry; n],
    }
}

/// 2026-12-04T00:12:34Z.
fn at() -> Timestamp {
    Timestamp::from_unix_millis(1_796_343_154_000).unwrap()
}

#[test]
fn the_comparison_has_a_line_per_copy_and_says_which_is_newer() {
    let mine = evidence("2026-12-03", 1023);
    let theirs = evidence("2026-11-30", 439);
    let ours = Side {
        modified: Some(at()),
        last_commit: Some(at()),
        ..Side::of("your evidence", "yours", &mine)
    };
    let upstream = Side {
        note: Some("from https://example.com/e.json".to_owned()),
        ..Side::of("teamwire evidence (upstream)", "teamwire's", &theirs)
    };
    assert_eq!(
        compare(&ours, &upstream),
        "your evidence:                 as_of 2026-12-03, 1023 entries, \
         file modified 2026-12-04 00:12Z, last commit 2026-12-04 00:12Z\n\
         teamwire evidence (upstream):  as_of 2026-11-30,  439 entries\n  \
         from https://example.com/e.json\n\
         yours is newer by 3 days.\n"
    );
}

#[test]
fn the_newer_line_names_theirs_one_day_and_a_tie() {
    let old = evidence("2026-12-02", 2);
    let new = evidence("2026-12-03", 2);
    let line = |a: &Evidence, b: &Evidence| {
        let text = compare(
            &Side::of("your evidence", "yours", a),
            &Side::of("refreshed copy at /w", "the refreshed copy", b),
        );
        text.lines().last().unwrap_or_default().to_owned()
    };
    assert_eq!(line(&old, &new), "the refreshed copy is newer by 1 day.");
    assert_eq!(line(&new, &old), "yours is newer by 1 day.");
    assert_eq!(line(&new, &new), "both are as of 2026-12-03.");
}

#[test]
fn a_copy_that_cannot_be_read_is_shown_and_newer_is_unknown() {
    let theirs = evidence("2026-12-03", 2);
    let broken = Side {
        read: Err("expected value at line 1".to_owned()),
        ..Side::of("your evidence", "yours", &theirs)
    };
    let text = compare(
        &broken,
        &Side::of("teamwire evidence", "teamwire's", &theirs),
    );
    assert!(
        text.starts_with("your evidence:      cannot be read: expected value at line 1\n"),
        "{text}"
    );
    assert!(text.ends_with("cannot tell which is newer.\n"), "{text}");
}

#[test]
fn confirm_keeps_by_default_and_replaces_only_on_yes_or_the_flag() {
    let cmd = "teamwire evidence pull --replace";
    for yes in ["y", "Y", "yes", " YES\n"] {
        assert_eq!(confirm(true, yes, false, cmd), Decision::Replace, "{yes:?}");
    }
    for keep in ["", "\n", "n", "no", "yep", "replace"] {
        assert!(
            matches!(confirm(true, keep, false, cmd), Decision::Keep(_)),
            "{keep:?}"
        );
    }
    assert_eq!(confirm(true, "", true, cmd), Decision::Replace);
    assert_eq!(confirm(false, "", true, cmd), Decision::Replace);
}

#[test]
fn without_a_terminal_confirm_keeps_and_names_the_command_that_replaces() {
    let cmd = "teamwire install --evidence replace";
    // A typed "y" cannot reach a command with no terminal.
    let Decision::Keep(line) = confirm(false, "y", false, cmd) else {
        unreachable!("replaced without a terminal");
    };
    assert_eq!(
        line,
        "no terminal to ask, so nothing was replaced; \
         run teamwire install --evidence replace to replace it"
    );
}

#[test]
fn the_git_question_is_yes_unless_the_answer_is_no() {
    for yes in ["", "\n", "y", "yes", "sure"] {
        assert!(yes_by_default(yes), "{yes:?}");
    }
    for no in ["n", "N", "no", " No \n"] {
        assert!(!yes_by_default(no), "{no:?}");
    }
}
