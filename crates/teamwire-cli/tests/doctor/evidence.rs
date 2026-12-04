//! The `evidence` lines of `teamwire doctor` (ADR 0068): which copy
//! `teamwire models --for` reads, a warning (never a failure) for a broken
//! copy, and a warning for a git folder with uncommitted changes. git is
//! the real program, in the test's own folders.

use super::*;

/// `n` judgement entries from one source, ranked 1..=n.
fn evidence_text(n: u32) -> String {
    let entries: Vec<serde_json::Value> = (1..=n)
        .map(|rank| {
            serde_json::json!({
                "task_class": "judgement",
                "model": "claude-opus-5-5",
                "rank": rank,
                "claim": "A claim.",
                "source": "My board",
                "url": "https://example.com/b",
                "published": "2026-11-01",
                "kind": "user_report",
            })
        })
        .collect();
    serde_json::json!({"as_of": "2026-12-01", "entries": entries}).to_string()
}

fn evidence_lines(checks: &[Check]) -> Vec<&Check> {
    checks
        .iter()
        .filter(|c| c.name.starts_with("evidence"))
        .collect()
}

fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("/usr/bin/git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

#[test]
fn without_a_copy_the_line_names_the_built_in_evidence() {
    let bed = Bed::healthy();
    let checks = bed.checks();
    let lines = evidence_lines(&checks);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].level, Level::Pass);
    assert!(
        lines[0].detail.starts_with("built in, as of ")
            && lines[0]
                .detail
                .ends_with(" (run teamwire install or teamwire evidence pull for your own copy)"),
        "{}",
        lines[0].detail
    );
    assert_eq!(exit_code(&checks), 0);
}

#[test]
fn a_users_copy_is_named_with_its_date_and_size() {
    let bed = Bed::healthy();
    let folder = bed.home.path().join("evidence");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("evidence.json"), evidence_text(2)).unwrap();
    let checks = bed.checks();
    let lines = evidence_lines(&checks);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].level, Level::Pass);
    assert_eq!(
        lines[0].detail,
        format!(
            "your copy at {}, as of 2026-12-01, 2 entries",
            folder.join("evidence.json").display()
        )
    );
}

#[test]
fn a_broken_copy_is_a_warning_never_a_failure() {
    let bed = Bed::healthy();
    let folder = bed.home.path().join("evidence");
    std::fs::create_dir_all(&folder).unwrap();
    // One entry in a class breaks the two-entry rule.
    std::fs::write(folder.join("evidence.json"), evidence_text(1)).unwrap();
    let checks = bed.checks();
    let lines = evidence_lines(&checks);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].level, Level::Warn);
    assert!(
        lines[0].detail.contains("breaks the evidence rules"),
        "{}",
        lines[0].detail
    );
    assert!(!lines[0].detail.contains('\n'), "{}", lines[0].detail);
    assert!(checks.iter().all(|c| c.level != Level::Fail), "{checks:?}");
}

#[test]
fn a_git_folder_with_uncommitted_changes_is_a_warning() {
    let bed = Bed::healthy();
    let folder = bed.home.path().join("evidence");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("evidence.json"), evidence_text(2)).unwrap();
    git(&folder, &["init", "-q"]);
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "first"]);
    assert_eq!(
        evidence_lines(&bed.checks()).len(),
        1,
        "committed: no warning"
    );

    std::fs::write(folder.join("evidence.json"), evidence_text(3)).unwrap();
    let checks = bed.checks();
    let lines = evidence_lines(&checks);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1].name, "evidence folder");
    assert_eq!(lines[1].level, Level::Warn);
    assert!(
        lines[1].detail.contains("has uncommitted changes"),
        "{}",
        lines[1].detail
    );
}
