//! `teamwire evidence apply --from DIR`, run as the binary in a `TestHome`
//! (ADR 0068). `git` and `zip` are the real programs, in temporary folders.
//! The upstream URL is a `file://` fixture, so no test reaches the network.
#![expect(
    clippy::disallowed_methods,
    reason = "the test starts the teamwire binary and runs git in throwaway folders"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use std::path::{Path, PathBuf};

use teamwire_fakes::TestHome;

struct Run {
    code: i32,
    out: String,
    err: String,
}

/// The binary with a clean environment and the system `PATH`, where `git`
/// and `zip` live. `stdin` is not a terminal, so no question is asked.
fn teamwire(home: &Path, env: &[(&str, &str)], args: &[&str]) -> Run {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_teamwire"));
    cmd.env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("TEAMWIRE_HOME", home)
        .args(args)
        .stdin(std::process::Stdio::null());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    Run {
        code: out.status.code().unwrap(),
        out: String::from_utf8(out.stdout).unwrap(),
        err: String::from_utf8(out.stderr).unwrap(),
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("/usr/bin/git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// `n` judgement entries from one source, ranked 1..=n, as of `as_of`.
fn evidence_text(as_of: &str, n: u32) -> String {
    let entries: Vec<serde_json::Value> = (1..=n)
        .map(|rank| {
            serde_json::json!({
                "task_class": "judgement",
                "model": "claude-opus-5-5",
                "rank": rank,
                "claim": format!("Ranked {rank}."),
                "source": "My board",
                "url": "https://example.com/b",
                "published": "2026-11-01",
                "kind": "user_report",
            })
        })
        .collect();
    serde_json::json!({ "as_of": as_of, "entries": entries }).to_string()
}

/// A home whose evidence folder `evidence pull` made, with git or without.
fn home_with_evidence(git_folder: bool) -> TestHome {
    let home = TestHome::new().unwrap();
    let upstream = home.path().join("upstream.json");
    std::fs::write(&upstream, evidence_text("2026-12-01", 2)).unwrap();
    let url = format!("file://{}", upstream.display());
    let answer = if git_folder { "yes" } else { "no" };
    let run = teamwire(
        home.path(),
        &[("TEAMWIRE_EVIDENCE_URL", &url)],
        &["evidence", "pull", "--git", answer],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    home
}

fn user_copy(home: &Path) -> String {
    std::fs::read_to_string(home.join("evidence/evidence.json")).unwrap()
}

fn backups(home: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(home.join("evidence-backups"))
        .map(|d| d.flatten().map(|e| e.path()).collect())
        .unwrap_or_default()
}

/// A refreshed copy in a folder of its own, with one new note.
fn refreshed(home: &Path) -> PathBuf {
    let dir = home.join("refreshed");
    std::fs::create_dir_all(dir.join("notes")).unwrap();
    std::fs::write(dir.join("evidence.json"), evidence_text("2026-12-04", 3)).unwrap();
    std::fs::write(
        dir.join("notes/2026-12-04-evidence-refresh.md"),
        "what changed\n",
    )
    .unwrap();
    dir
}

#[test]
fn apply_with_replace_backs_up_replaces_copies_notes_and_commits() {
    let home = home_with_evidence(true);
    let from = refreshed(home.path());
    let dir = from.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "apply", "--from", &dir, "--replace"],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-04", 3));
    let note = home
        .path()
        .join("evidence/notes/2026-12-04-evidence-refresh.md");
    assert_eq!(std::fs::read_to_string(note).unwrap(), "what changed\n");
    let zips = backups(home.path());
    assert_eq!(zips.len(), 1, "{zips:?}");
    assert!(
        run.out.contains(&format!(
            "refreshed copy at {dir}:  as_of 2026-12-04, 3 entries"
        )),
        "{}",
        run.out
    );
    assert!(
        run.out.contains("the refreshed copy is newer by 3 days."),
        "{}",
        run.out
    );
    assert!(
        run.out
            .contains("copied notes/2026-12-04-evidence-refresh.md"),
        "{}",
        run.out
    );
    let folder = home.path().join("evidence");
    assert_eq!(
        git(&folder, &["log", "-1", "--format=%s"]),
        "evidence: apply the refresh as of 2026-12-04"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "");
}

#[test]
fn apply_never_copies_a_symlinked_note_and_says_so() {
    let home = home_with_evidence(false);
    let from = refreshed(home.path());
    let secret = home.path().join("secret.txt");
    std::fs::write(&secret, "not a note\n").unwrap();
    std::os::unix::fs::symlink(&secret, from.join("notes/leak.md")).unwrap();
    let dir = from.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "apply", "--from", &dir, "--replace"],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert!(
        run.out.contains("skipped symlink notes/leak.md"),
        "{}",
        run.out
    );
    assert!(run.out.contains("backup: "), "{}", run.out);
    let leak = home.path().join("evidence/notes/leak.md");
    assert!(std::fs::symlink_metadata(&leak).is_err(), "{leak:?}");
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-04", 3));
}

#[test]
fn without_a_terminal_apply_keeps_yours_and_names_the_command() {
    let home = home_with_evidence(false);
    let from = refreshed(home.path());
    let dir = from.display().to_string();
    let run = teamwire(home.path(), &[], &["evidence", "apply", "--from", &dir]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert!(
        run.out.contains(&format!(
            "nothing was replaced; run teamwire evidence apply --from {dir} --replace"
        )),
        "{}",
        run.out
    );
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-01", 2));
    assert!(backups(home.path()).is_empty());
    assert!(
        !home
            .path()
            .join("evidence/notes/2026-12-04-evidence-refresh.md")
            .exists()
    );
}

#[test]
fn a_dry_run_shows_the_comparison_and_writes_nothing() {
    let home = home_with_evidence(false);
    let from = refreshed(home.path());
    let dir = from.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &[
            "evidence",
            "apply",
            "--from",
            &dir,
            "--replace",
            "--dry-run",
        ],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert!(
        run.out.contains("dry run: nothing was written"),
        "{}",
        run.out
    );
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-01", 2));
    assert!(backups(home.path()).is_empty());
}

#[test]
fn a_refreshed_copy_that_breaks_a_rule_is_refused() {
    let home = home_with_evidence(false);
    let from = refreshed(home.path());
    // One entry in a class breaks the two-entry rule.
    std::fs::write(from.join("evidence.json"), evidence_text("2026-12-04", 1)).unwrap();
    let dir = from.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "apply", "--from", &dir, "--replace"],
    );
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(run.err.contains("breaks the evidence rules"), "{}", run.err);
    assert!(run.err.contains("nothing was applied"), "{}", run.err);
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-01", 2));
    assert!(backups(home.path()).is_empty());
}

#[test]
fn without_a_copy_of_yours_apply_refuses() {
    let home = TestHome::new().unwrap();
    let from = refreshed(home.path());
    let dir = from.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "apply", "--from", &dir, "--replace"],
    );
    assert_eq!(run.code, 1, "{}{}", run.out, run.err);
    assert!(run.err.contains("teamwire evidence pull"), "{}", run.err);
    assert!(!home.path().join("evidence").exists());
}

#[test]
fn a_refresh_of_a_folder_without_git_comes_back_with_apply() {
    let home = home_with_evidence(false);
    let run = teamwire(home.path(), &[], &["evidence", "refresh", "--team", "evr"]);
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    // The team's merged result, in the work repository.
    let repo = home.path().join("evidence-work/evr/repo");
    std::fs::write(repo.join("evidence.json"), evidence_text("2026-12-04", 3)).unwrap();
    std::fs::write(repo.join("notes/2026-12-04-evidence-refresh.md"), "note\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "refresh"]);
    let dir = repo.display().to_string();
    let run = teamwire(
        home.path(),
        &[],
        &["evidence", "apply", "--from", &dir, "--replace"],
    );
    assert_eq!(run.code, 0, "{}{}", run.out, run.err);
    assert_eq!(user_copy(home.path()), evidence_text("2026-12-04", 3));
    assert!(
        home.path()
            .join("evidence/notes/2026-12-04-evidence-refresh.md")
            .is_file()
    );
    assert!(
        !home.path().join("evidence/.git").exists(),
        "git was not added"
    );
    assert!(!home.path().join("evidence/.gitignore").exists());
}
