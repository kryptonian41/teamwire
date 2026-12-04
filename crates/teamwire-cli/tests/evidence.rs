//! `teamwire evidence`: `check`, `status` and `pull`, run as the binary in
//! a `TestHome` (ADR 0067). `git` and `zip` are the real programs, in
//! temporary folders. The upstream URL is a `file://` fixture set through
//! `TEAMWIRE_EVIDENCE_URL`, so no test reaches the network.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use teamwire_core::{Command, Platform, RunOutput};
use teamwire_fakes::TestHome;

fn platform() -> std::sync::Arc<dyn Platform> {
    teamwire_platform::native()
}

/// The binary with a clean environment: no member variables, and a `PATH`
/// of the system directories only, where `git` and `zip` live. `stdin` is
/// not a terminal, so no question is asked.
fn teamwire(home: &Path, env: &[(&str, &str)], args: &[&str]) -> RunOutput {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_teamwire")).args(args.iter().copied());
    cmd.env_clear = true;
    cmd.env = [
        ("PATH", "/usr/bin:/bin".to_owned()),
        ("HOME", home.display().to_string()),
        ("TEAMWIRE_HOME", home.display().to_string()),
    ]
    .into_iter()
    .chain(env.iter().map(|(k, v)| (*k, (*v).to_owned())))
    .map(|(k, v)| (k.to_owned(), v))
    .collect();
    platform()
        .run(&cmd, Duration::from_secs(60))
        .unwrap_or_else(|e| unreachable!("the binary did not start: {e}"))
}

fn out(o: &RunOutput) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err(o: &RunOutput) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// `git -C dir <args>` with a fixed identity and no signing, as a test
/// sets up a folder; fails the test when git fails.
fn git(dir: &Path, args: &[&str]) -> String {
    let cmd = Command::new("/usr/bin/git")
        .args(["-C", &dir.display().to_string()])
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args.iter().copied());
    match platform().run(&cmd, Duration::from_secs(30)) {
        Ok(o) if o.success() => o.stdout_trimmed(),
        Ok(o) => unreachable!("git {args:?}: {}", o.failure_text()),
        Err(e) => unreachable!("git {args:?} did not start: {e}"),
    }
}

/// An evidence file: `entries` judgement entries from one source, ranked
/// 1..=n, as of `as_of`, every url `url`.
fn evidence_text(as_of: &str, entries: u32, url: &str) -> String {
    let entries: Vec<Value> = (1..=entries)
        .map(|rank| {
            serde_json::json!({
                "task_class": "judgement",
                "model": "claude-opus-5-5",
                "rank": rank,
                "claim": format!("Ranked {rank}."),
                "source": "My board",
                "url": url,
                "published": "2026-11-01",
                "kind": "user_report",
            })
        })
        .collect();
    serde_json::json!({ "as_of": as_of, "entries": entries }).to_string()
}

fn clean(as_of: &str, entries: u32) -> String {
    evidence_text(as_of, entries, "https://example.com/b")
}

fn write(path: &Path, text: &str) {
    let p = platform();
    let written = path
        .parent()
        .map_or(Ok(()), |dir| p.create_dir_all(dir))
        .and_then(|()| p.write_atomic(path, text.as_bytes()));
    assert_eq!(written, Ok(()), "{}", path.display());
}

fn user_file(home: &Path) -> PathBuf {
    home.join("evidence").join("evidence.json")
}

/// Every path under `dir`, relative, for a before-and-after comparison.
fn tree(dir: &Path) -> BTreeSet<PathBuf> {
    let mut found = BTreeSet::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(next) = todo.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path.clone());
            }
            found.insert(path.strip_prefix(dir).unwrap_or(&path).to_path_buf());
        }
    }
    found
}

// ---- check ----

#[test]
fn check_of_a_clean_file_exits_0_and_says_so() {
    let home = TestHome::new().unwrap();
    let file = home.path().join("e.json");
    write(&file, &clean("2026-12-01", 2));
    let o = teamwire(
        home.path(),
        &[],
        &["evidence", "check", file.to_str().unwrap()],
    );
    assert!(o.success(), "{}{}", out(&o), err(&o));
    assert_eq!(
        out(&o),
        format!(
            "{}: as_of 2026-12-01, 2 entries, no problems\n",
            file.display()
        )
    );
}

#[test]
fn check_prints_every_problem_and_exits_1() {
    let home = TestHome::new().unwrap();
    let file = home.path().join("e.json");
    // Seven entries over http: more problems than an error ever names.
    write(
        &file,
        &evidence_text("2026-12-01", 7, "http://example.com/b"),
    );
    let o = teamwire(
        home.path(),
        &[],
        &["evidence", "check", file.to_str().unwrap()],
    );
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        out(&o).starts_with(&format!("{}: 7 problems\n", file.display())),
        "{}",
        out(&o)
    );
    for n in 1..=7 {
        let line = format!("  entry {n} (My board, claude-opus-5-5): url \"http://example.com/b\"");
        assert!(out(&o).contains(&line), "{n}: {}", out(&o));
    }
}

#[test]
fn check_of_a_file_that_is_not_evidence_or_is_missing_exits_1() {
    let home = TestHome::new().unwrap();
    let file = home.path().join("e.json");
    write(&file, "{\"as_of\": 3}");
    let o = teamwire(
        home.path(),
        &[],
        &["evidence", "check", file.to_str().unwrap()],
    );
    assert_eq!(o.exit_code, 1);
    assert!(out(&o).contains("is not an evidence file"), "{}", out(&o));
    let missing = home.path().join("none.json");
    let o = teamwire(
        home.path(),
        &[],
        &["evidence", "check", missing.to_str().unwrap()],
    );
    assert_eq!(o.exit_code, 1);
    assert!(out(&o).contains("cannot read it"), "{}", out(&o));
}

#[test]
fn check_without_a_file_reads_the_copy_precedence_picks() {
    let home = TestHome::new().unwrap();
    let o = teamwire(home.path(), &[], &["evidence", "check"]);
    assert!(o.success(), "{}", out(&o));
    assert!(out(&o).starts_with("built in: as_of "), "{}", out(&o));

    write(
        &user_file(home.path()),
        &evidence_text("2026-12-01", 2, "ftp://x"),
    );
    let o = teamwire(home.path(), &[], &["evidence", "check"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    let name = format!(
        "your copy at {}: 2 problems",
        user_file(home.path()).display()
    );
    assert!(out(&o).starts_with(&name), "{}", out(&o));
}

#[test]
fn check_and_status_write_nothing() {
    let home = TestHome::new().unwrap();
    write(&user_file(home.path()), &clean("2026-12-01", 2));
    let before = tree(home.path());
    teamwire(home.path(), &[], &["evidence", "check"]);
    teamwire(home.path(), &[], &["evidence", "status"]);
    assert_eq!(tree(home.path()), before);
}

// ---- status ----

#[test]
fn status_without_a_user_copy_names_the_built_in_copy_and_the_upstream_url() {
    let home = TestHome::new().unwrap();
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert!(o.success(), "{}", err(&o));
    let text = out(&o);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.first().copied(),
        Some(
            format!(
                "evidence: built in; you have no copy at {}",
                user_file(home.path()).display()
            )
            .as_str()
        )
    );
    assert!(
        lines
            .get(1)
            .is_some_and(|l| l.starts_with("as_of ") && l.ends_with(" entries")),
        "{text}"
    );
    assert!(
        text.contains("file modified: none, the copy is compiled into teamwire\n"),
        "{text}"
    );
    assert!(
        text.contains("git repository: no, there is no folder "),
        "{text}"
    );
    assert!(
        text.contains("upstream: https://raw.githubusercontent.com/kryptonian41/teamwire/main/examples/models/evidence.json\n"),
        "{text}"
    );
    let o = teamwire(
        home.path(),
        &[("TEAMWIRE_EVIDENCE_URL", "file:///m/e.json")],
        &["evidence", "status"],
    );
    assert!(
        out(&o).contains("upstream: file:///m/e.json\n"),
        "{}",
        out(&o)
    );
}

#[test]
fn status_of_a_user_copy_without_git() {
    let home = TestHome::new().unwrap();
    write(&user_file(home.path()), &clean("2026-12-01", 2));
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert!(o.success(), "{}", err(&o));
    let text = out(&o);
    assert!(
        text.starts_with(&format!(
            "evidence: your copy at {}\nas_of 2026-12-01, 2 entries\nfile modified 20",
            user_file(home.path()).display()
        )),
        "{text}"
    );
    assert!(
        text.lines().nth(2).is_some_and(|l| l.ends_with('Z')),
        "{text}"
    );
    assert!(text.contains("git repository: no, "), "{text}");
    assert!(text.contains(" is not one\n"), "{text}");
}

#[test]
fn status_of_a_git_folder_gives_its_last_commit_and_uncommitted_changes() {
    let home = TestHome::new().unwrap();
    write(&user_file(home.path()), &clean("2026-12-01", 2));
    let folder = home.path().join("evidence");
    git(&folder, &["init", "-q"]);
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "first"]);
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert!(o.success(), "{}", err(&o));
    let line = out(&o)
        .lines()
        .find(|l| l.starts_with("git repository"))
        .unwrap_or_default()
        .to_owned();
    assert!(
        line.starts_with("git repository: yes, last commit 20"),
        "{line}"
    );
    assert!(line.ends_with("Z, uncommitted changes: none"), "{line}");

    write(&user_file(home.path()), &clean("2026-12-02", 2));
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert!(
        out(&o).contains(", uncommitted changes: yes\n"),
        "{}",
        out(&o)
    );
}

#[test]
fn an_evidence_folder_inside_another_repository_is_not_a_git_folder() {
    let home = TestHome::new().unwrap();
    write(&user_file(home.path()), &clean("2026-12-01", 2));
    git(home.path(), &["init", "-q"]);
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert!(out(&o).contains(" is not one\n"), "{}", out(&o));
}

#[test]
fn status_of_a_broken_user_copy_prints_the_rest_then_the_problems_and_exits_1() {
    let home = TestHome::new().unwrap();
    write(
        &user_file(home.path()),
        &evidence_text("2026-12-01", 2, "http://x"),
    );
    let o = teamwire(home.path(), &[], &["evidence", "status"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    let text = out(&o);
    assert!(text.contains("upstream: "), "{text}");
    assert!(
        text.contains("breaks the evidence rules (2 problems)"),
        "{text}"
    );
    assert!(
        text.find("upstream: ") < text.find("breaks the evidence rules"),
        "{text}"
    );
}
