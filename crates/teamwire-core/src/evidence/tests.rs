use super::*;
use crate::models::{EvidenceEntry, EvidenceKind};

fn entry(source: &str, class: TaskClass, rank: u32) -> EvidenceEntry {
    EvidenceEntry {
        task_class: class,
        model: format!("m{rank}"),
        effort: None,
        rank,
        claim: "c".into(),
        source: source.into(),
        url: "https://example.com".into(),
        published: "2026-01-01".into(),
        kind: EvidenceKind::Benchmark,
    }
}

/// A file that keeps every rule: one source, two entries for one class.
fn clean() -> Evidence {
    Evidence {
        as_of: "2026-02-01".into(),
        entries: vec![
            entry("a", TaskClass::RootCause, 1),
            entry("a", TaskClass::RootCause, 2),
        ],
    }
}

/// `clean()` with its first entry changed by `change`.
fn with_first(change: impl FnOnce(&mut EvidenceEntry)) -> Evidence {
    let mut e = clean();
    if let Some(first) = e.entries.first_mut() {
        change(first);
    }
    e
}

fn texts(problems: &[EvidenceProblem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

/// The one problem `evidence` has; fails when it has none or several.
fn one(evidence: &Evidence) -> EvidenceProblem {
    let problems = check_evidence(evidence);
    assert_eq!(problems.len(), 1, "{:?}", texts(&problems));
    problems.into_iter().next().unwrap()
}

/// A change to one entry, for a table of cases.
type Change = fn(&mut EvidenceEntry);

#[test]
fn a_clean_file_has_no_problems() {
    assert_eq!(check_evidence(&clean()), vec![]);
}

#[test]
fn strict_date_accepts_only_real_zero_padded_days() {
    assert_eq!(
        strict_date("2026-11-03"),
        Date::from_calendar_date(2026, Month::November, 3).ok()
    );
    assert!(strict_date("2024-02-29").is_some());
    for bad in [
        "2026-1-03",
        "2026-11-3",
        "2026/11/03",
        "2026-13-01",
        "2026-02-30",
        "2025-02-29",
        "26-11-03",
        "2026-11-03T00:00",
        "+202-11-03",
        "",
    ] {
        assert!(strict_date(bad).is_none(), "{bad} was accepted");
    }
}

#[test]
fn an_as_of_that_is_not_a_strict_date_is_a_file_problem() {
    let mut e = clean();
    e.as_of = "2026-2-01".into();
    let problem = one(&e);
    assert_eq!(problem.entry, None);
    assert!(problem.text.contains("as_of"), "{}", problem);
}

#[test]
fn a_file_with_no_entries_is_a_problem() {
    let e = Evidence {
        as_of: "2026-02-01".into(),
        entries: vec![],
    };
    let problem = one(&e);
    assert!(problem.text.contains("no entries"), "{}", problem);
}

#[test]
fn a_url_that_is_not_https_names_the_entry() {
    let problem = one(&with_first(|e| e.url = "http://example.com".into()));
    assert_eq!(problem.entry, Some(1));
    let text = &problem.text;
    assert!(text.starts_with("entry 1 (a, m1): "), "{text}");
    assert!(text.contains("http://example.com"), "{text}");
}

#[test]
fn a_published_date_that_is_not_strict_is_a_problem() {
    let problem = one(&with_first(|e| e.published = "2026-01-1".into()));
    assert_eq!(problem.entry, Some(1));
    assert!(problem.text.contains("2026-01-1"), "{}", problem);
}

#[test]
fn a_source_dated_after_as_of_is_a_problem() {
    let problem = one(&with_first(|e| e.published = "2026-02-02".into()));
    assert_eq!(problem.entry, Some(1));
    assert!(problem.text.contains("after as_of"), "{}", problem);
    // The day of as_of itself is fine.
    assert_eq!(
        check_evidence(&with_first(|e| e.published = "2026-02-01".into())),
        vec![]
    );
}

#[test]
fn an_empty_model_claim_source_or_effort_is_a_problem() {
    let cases: [(&str, Change); 4] = [
        ("model", |e| e.model = " ".into()),
        ("claim", |e| e.claim = String::new()),
        ("source", |e| e.source = "\t".into()),
        ("effort", |e| e.effort = Some(" ".into())),
    ];
    for (field, change) in cases {
        let problems = check_evidence(&with_first(change));
        let named: Vec<_> = problems
            .iter()
            .filter(|p| p.entry == Some(1) && p.text.contains(field))
            .collect();
        assert_eq!(named.len(), 1, "{field}: {:?}", texts(&problems));
    }
    // No effort at all is fine: the source did not say.
    assert_eq!(check_evidence(&with_first(|e| e.effort = None)), vec![]);
}

#[test]
fn ranks_must_run_from_one_without_gaps_and_ties_share_a_rank() {
    use TaskClass::{Judgement, RootCause};
    let fine = Evidence {
        as_of: "2026-02-01".into(),
        entries: vec![
            entry("a", RootCause, 1),
            entry("a", RootCause, 2),
            entry("a", RootCause, 2),
            entry("a", RootCause, 3),
            entry("a", Judgement, 1),
            entry("b", Judgement, 1),
        ],
    };
    assert_eq!(check_evidence(&fine), vec![]);

    for (ranks, shown) in [([1, 3], "1, 3"), ([2, 3], "2, 3"), ([0, 1], "0, 1")] {
        let e = Evidence {
            as_of: "2026-02-01".into(),
            entries: ranks.iter().map(|r| entry("a", RootCause, *r)).collect(),
        };
        let problem = one(&e);
        assert_eq!(problem.entry, None);
        let text = &problem.text;
        assert!(text.contains("source a"), "{text}");
        assert!(text.contains("root_cause"), "{text}");
        assert!(text.contains(shown), "{text}");
    }
}

#[test]
fn a_covered_class_with_one_entry_is_a_problem() {
    let mut e = clean();
    e.entries.push(entry("b", TaskClass::Judgement, 1));
    let problem = one(&e);
    assert_eq!(problem.entry, None);
    assert!(problem.text.contains("judgement"), "{}", problem);
}

#[test]
fn entry_problems_come_first_in_file_order_then_the_file_problems() {
    let mut e = clean();
    e.entries.push(entry("b", TaskClass::Judgement, 2));
    if let Some(second) = e.entries.get_mut(1) {
        second.url = "ftp://x".into();
    }
    if let Some(first) = e.entries.first_mut() {
        first.published = "2027-01-01".into();
    }
    let entries: Vec<_> = check_evidence(&e).iter().map(|p| p.entry).collect();
    assert_eq!(entries, [Some(1), Some(2), None, None]);
}
