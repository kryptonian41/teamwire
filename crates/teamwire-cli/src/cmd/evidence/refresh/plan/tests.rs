use std::path::Path;

use super::*;

/// Entries as (source, class, published, url).
fn evidence(entries: &[(&str, &str, &str, &str)]) -> Evidence {
    let entries: Vec<Value> = entries
        .iter()
        .enumerate()
        .map(|(i, (source, class, published, url))| {
            json!({
                "task_class": class,
                "model": format!("model-{i}"),
                "rank": 1,
                "claim": "A claim.",
                "source": source,
                "url": url,
                "published": published,
                "kind": "benchmark",
            })
        })
        .collect();
    serde_json::from_value(json!({"as_of": "2026-12-01", "entries": entries})).unwrap()
}

fn sample() -> Evidence {
    evidence(&[
        ("Board B", "judgement", "2026-10-01", "https://b/1"),
        ("Board A", "judgement", "2026-09-01", "https://a/1"),
        ("Board B", "root_cause", "2026-11-05", "https://b/2"),
        ("Board C", "root_cause", "2026-09-01", "https://c/1"),
        ("Board A", "root_cause", "2026-08-01", "https://a/2"),
    ])
}

fn facts<'a>(evidence: &'a Evidence, repo: &'a Path) -> Facts<'a> {
    Facts {
        team: "evref1204",
        today: "2026-12-04",
        evidence,
        repo,
        base: "main",
        briefs: Path::new("/h/evidence-work/evref1204/plan"),
        reports: Path::new("/h/teams/evref1204/reports"),
    }
}

#[test]
fn fill_replaces_every_named_placeholder() {
    let values = [("a", "1".to_owned()), ("bb", "two".to_owned())];
    assert_eq!(fill("{{a}}-{{bb}}-{{a}} {{c}}", &values), "1-two-1 {{c}}");
}

#[test]
fn the_oldest_sources_are_each_sources_newest_date_oldest_first() {
    let oldest = oldest_sources(&sample(), 10);
    assert_eq!(
        oldest,
        [
            (
                "Board A".to_owned(),
                "2026-09-01".to_owned(),
                "https://a/1".to_owned()
            ),
            (
                "Board C".to_owned(),
                "2026-09-01".to_owned(),
                "https://c/1".to_owned()
            ),
            (
                "Board B".to_owned(),
                "2026-11-05".to_owned(),
                "https://b/2".to_owned()
            ),
        ]
    );
    assert_eq!(oldest_sources(&sample(), 2).len(), 2);
}

#[test]
fn class_counts_list_every_class_fewest_first() {
    let counts = class_counts(&sample());
    assert_eq!(counts.len(), TaskClass::ALL.len());
    assert_eq!(counts.last(), Some(&("root_cause", 3)));
    assert!(counts.contains(&("judgement", 2)));
    assert_eq!(counts.first().map(|c| c.1), Some(0));
}

#[test]
fn every_brief_is_filled_and_points_only_into_the_users_folder() {
    let ev = sample();
    let repo = Path::new("/h/evidence");
    let briefs = briefs(&facts(&ev, repo));
    assert_eq!(briefs.len(), 6);
    for (role, text) in &briefs {
        assert!(!text.contains("{{"), "{role}: {text}");
        // A user may not have teamwire's repository, so no brief names it.
        for repo_path in ["docs/research", "examples/models", "crates/", "cargo "] {
            assert!(!text.contains(repo_path), "{role} names {repo_path}");
        }
    }
    let text = |role: &str| {
        briefs
            .iter()
            .find(|(r, _)| *r == role)
            .map(|(_, t)| t.clone())
            .unwrap()
    };
    let boards = text("srcboards");
    assert!(boards.contains("/h/evidence/AGENTS.md"), "{boards}");
    assert!(boards.contains("as of 2026-12-01, 5 entries"), "{boards}");
    assert!(boards.contains("today, 2026-12-04"), "{boards}");
    assert!(
        boards.contains("- Board A: newest entry published 2026-09-01, https://a/1\n- Board C"),
        "{boards}"
    );
    assert!(text("srcthin").contains("- `root_cause`: 3"));
    let data = text("evdata");
    assert!(data.contains("branch `evref1204/evdata`"), "{data}");
    assert!(
        data.contains("/h/teams/evref1204/reports/srcthin.md"),
        "{data}"
    );
    assert!(
        data.contains("notes/2026-12-04-evidence-refresh.md"),
        "{data}"
    );
    assert!(text("evrev").contains("diff main...evref1204/evdata"));
    let closer = text("closer");
    assert!(
        closer.contains("Local gate: `teamwire evidence check evidence.json`"),
        "{closer}"
    );
    assert!(closer.contains("Gates left to CI: none."), "{closer}");
    assert!(closer.contains("no fix revert to run"), "{closer}");
}

/// The value at a JSON pointer, or null.
fn at<'a>(value: &'a Value, pointer: &str) -> &'a Value {
    value.pointer(pointer).unwrap_or(&Value::Null)
}

#[test]
fn the_specs_are_four_waves_with_changeme_models() {
    let ev = sample();
    let repo = Path::new("/h/evidence");
    let specs = specs(&facts(&ev, repo));
    let children = |spec: &Value| at(spec, "/children").as_array().cloned().unwrap();
    let roles: Vec<(&str, Vec<String>)> = specs
        .iter()
        .map(|(name, spec)| {
            let roles = children(spec)
                .iter()
                .map(|c| at(c, "/role").as_str().unwrap().to_owned())
                .collect();
            (*name, roles)
        })
        .collect();
    let want = |roles: &[&str]| roles.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        roles,
        [
            ("wave1.json", want(&["srcboards", "srcmodels", "srcthin"])),
            ("wave2.json", want(&["evdata"])),
            ("wave3.json", want(&["evrev"])),
            ("wave4.json", want(&["closer"])),
        ]
    );
    for (_, spec) in &specs {
        assert_eq!(at(spec, "/team"), "evref1204");
        assert!(at(spec, "/setup").as_str().unwrap().ends_with("false"));
        for child in children(spec) {
            assert_eq!(at(&child, "/model"), CHANGEME);
            assert_eq!(at(&child, "/effort"), CHANGEME);
            let role = at(&child, "/role").as_str().unwrap();
            assert_eq!(
                at(&child, "/task_file"),
                &json!(format!("/h/evidence-work/evref1204/plan/{role}.md"))
            );
        }
    }
    let spec_of = |n: usize| specs.get(n).map(|(_, s)| s.clone()).unwrap();
    let evdata = at(&spec_of(1), "/children/0").clone();
    assert_eq!(at(&evdata, "/repo"), "/h/evidence");
    assert_eq!(at(&evdata, "/base"), "main");
    assert_eq!(at(&evdata, "/mode"), "worktree");
    assert_eq!(
        at(&evdata, "/check"),
        "teamwire evidence check evidence.json"
    );
    assert_eq!(at(&evdata, "/owns"), &json!(["evidence.json", "notes/"]));
    assert_eq!(at(&evdata, "/task_class"), "contained_feature");
    let first = at(&spec_of(0), "/children/0").clone();
    assert_eq!(at(&first, "/cwd"), "/h/evidence");
    assert_eq!(at(&first, "/task_class"), "read_only_survey");
    assert_eq!(at(&spec_of(2), "/children/0/task_class"), "judgement");
    assert_eq!(at(&spec_of(3), "/children/0/kind"), "closer");
}
