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
    let base = [
        ("PATH", "/usr/bin:/bin".to_owned()),
        ("HOME", home.display().to_string()),
        ("TEAMWIRE_HOME", home.display().to_string()),
    ];
    // A variable in `env` replaces the base one of the same name.
    cmd.env = base
        .into_iter()
        .filter(|(k, _)| !env.iter().any(|(e, _)| e == k))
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

// ---- pull ----

/// An upstream copy in its own folder, and the `TEAMWIRE_EVIDENCE_URL`
/// that points at it.
struct Upstream {
    _dir: tempfile::TempDir,
    file: PathBuf,
    url: String,
}

impl Upstream {
    fn new(text: &str) -> Self {
        let dir = tempfile::tempdir().unwrap_or_else(|e| unreachable!("no temp dir: {e}"));
        let file = dir.path().join("evidence.json");
        write(&file, text);
        let url = format!("file://{}", file.display());
        Self {
            _dir: dir,
            file,
            url,
        }
    }

    fn env(&self) -> [(&str, &str); 1] {
        [("TEAMWIRE_EVIDENCE_URL", self.url.as_str())]
    }

    fn text(&self) -> String {
        read(&self.file)
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// The zips under `<home>/evidence-backups`.
fn backups(home: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(home.join("evidence-backups"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    found.sort();
    found
}

/// `unzip` with `args`, as the test reads a backup back.
fn unzip(args: &[&str]) -> String {
    let cmd = Command::new("/usr/bin/unzip").args(args.iter().copied());
    match platform().run(&cmd, Duration::from_secs(30)) {
        Ok(o) if o.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
        Ok(o) => unreachable!("unzip {args:?}: {}", o.failure_text()),
        Err(e) => unreachable!("unzip did not start: {e}"),
    }
}

/// A user copy as of 2026-11-20 with 2 entries, in a git folder when
/// `git_folder`.
fn user_copy(home: &Path, git_folder: bool) -> String {
    let text = clean("2026-11-20", 2);
    write(&user_file(home), &text);
    if git_folder {
        let folder = home.join("evidence");
        git(&folder, &["init", "-q"]);
        git(&folder, &["add", "-A"]);
        git(&folder, &["commit", "-q", "-m", "mine"]);
    }
    text
}

#[test]
fn pull_with_no_user_copy_makes_a_git_folder_with_upstream_s_copy() {
    let home = TestHome::new().unwrap();
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull"]);
    assert!(o.success(), "{}{}", out(&o), err(&o));
    let file = user_file(home.path());
    assert_eq!(read(&file), up.text());
    assert!(
        out(&o).starts_with(&format!(
            "wrote {}: teamwire evidence as of 2026-12-01, 3 entries, from {}\n",
            file.display(),
            up.url
        )),
        "{}",
        out(&o)
    );
    let folder = home.path().join("evidence");
    assert!(read(&folder.join("AGENTS.md")).contains("teamwire evidence check evidence.json"));
    assert_eq!(read(&folder.join("CLAUDE.md")), "@AGENTS.md\n");
    assert!(folder.join("notes").join(".gitkeep").is_file());
    assert_eq!(read(&folder.join(".gitignore")), ".worktrees/\n");
    assert_eq!(
        git(&folder, &["log", "--format=%s"]),
        "evidence: start the evidence folder"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "");
    let tracked = git(&folder, &["ls-files"]);
    for name in [
        "evidence.json",
        "AGENTS.md",
        "CLAUDE.md",
        ".gitignore",
        "notes/.gitkeep",
    ] {
        assert!(tracked.lines().any(|l| l == name), "{name}: {tracked}");
    }
    assert!(backups(home.path()).is_empty());
}

#[test]
fn pull_with_git_no_makes_a_folder_without_git() {
    let home = TestHome::new().unwrap();
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--git", "no"]);
    assert!(o.success(), "{}", err(&o));
    let folder = home.path().join("evidence");
    assert_eq!(read(&user_file(home.path())), up.text());
    assert!(folder.join("AGENTS.md").is_file());
    assert!(folder.join("CLAUDE.md").is_file());
    assert!(folder.join("notes").join(".gitkeep").is_file());
    assert!(!folder.join(".git").exists());
    assert!(!folder.join(".gitignore").exists());
}

#[test]
fn without_a_terminal_pull_shows_both_copies_and_keeps_yours() {
    let home = TestHome::new().unwrap();
    let mine = user_copy(home.path(), false);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull"]);
    assert!(o.success(), "{}", err(&o));
    let text = out(&o);
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.first().copied().unwrap_or_default();
    assert!(
        first.starts_with(
            "your evidence:                 as_of 2026-11-20, 2 entries, file modified 20"
        ),
        "{text}"
    );
    assert!(!first.contains("last commit"), "{text}");
    assert_eq!(
        lines.get(1).copied(),
        Some("teamwire evidence (upstream):  as_of 2026-12-01, 3 entries")
    );
    assert_eq!(
        lines.get(2).copied(),
        Some(format!("  {}", up.url).as_str())
    );
    assert_eq!(
        lines.get(3).copied(),
        Some("teamwire's is newer by 11 days.")
    );
    assert_eq!(
        lines.get(4).copied(),
        Some(
            "no terminal to ask, so nothing was replaced; run teamwire evidence pull --replace to replace it"
        )
    );
    assert_eq!(read(&user_file(home.path())), mine);
    assert!(backups(home.path()).is_empty());
}

#[test]
fn pull_replace_in_a_folder_without_git_backs_up_then_writes() {
    let home = TestHome::new().unwrap();
    let mine = user_copy(home.path(), false);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--replace"]);
    assert!(o.success(), "{}{}", out(&o), err(&o));
    let zips = backups(home.path());
    assert_eq!(zips.len(), 1, "{zips:?}");
    let zip = zips.first().cloned().unwrap_or_default();
    let name = zip
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    assert!(
        name.starts_with("evidence-20") && name.ends_with("Z.zip") && name.len() == 29,
        "{name}"
    );
    let text = out(&o);
    let backup_line = format!("backup: {}\n", zip.display());
    let replaced = format!(
        "replaced {} with teamwire evidence as of 2026-12-01",
        user_file(home.path()).display()
    );
    assert!(text.contains(&backup_line), "{text}");
    assert!(text.find(&backup_line) < text.find(&replaced), "{text}");
    assert!(!text.contains("committed"), "{text}");
    assert_eq!(read(&user_file(home.path())), up.text());
    // The backup holds the copy as it was before.
    assert_eq!(unzip(&["-p", zip.to_str().unwrap(), "evidence.json"]), mine);
    assert!(!home.path().join("evidence").join(".git").exists());
}

#[test]
fn pull_replace_in_a_git_folder_zips_git_and_commits_only_the_evidence() {
    let home = TestHome::new().unwrap();
    user_copy(home.path(), true);
    let folder = home.path().join("evidence");
    // Work of the user's own, staged but not committed, stays out of the commit.
    write(&folder.join("mine.txt"), "draft");
    git(&folder, &["add", "mine.txt"]);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--replace"]);
    assert!(o.success(), "{}{}", out(&o), err(&o));
    assert!(
        out(&o).ends_with("committed: evidence: pull upstream as of 2026-12-01\n"),
        "{}",
        out(&o)
    );
    assert_eq!(
        git(&folder, &["log", "--format=%s"]),
        "evidence: pull upstream as of 2026-12-01\nmine"
    );
    assert_eq!(
        git(&folder, &["show", "--name-only", "--format=", "HEAD"]),
        "evidence.json"
    );
    assert_eq!(git(&folder, &["status", "--porcelain"]), "A  mine.txt");
    let zip = backups(home.path()).first().cloned().unwrap_or_default();
    let listed = unzip(&["-l", zip.to_str().unwrap()]);
    assert!(listed.contains(".git/HEAD"), "{listed}");
    assert!(listed.contains("mine.txt"), "{listed}");
}

#[test]
fn a_git_folder_shows_its_last_commit_in_the_comparison() {
    let home = TestHome::new().unwrap();
    user_copy(home.path(), true);
    let up = Upstream::new(&clean("2026-11-18", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull"]);
    let first = out(&o).lines().next().unwrap_or_default().to_owned();
    assert!(first.contains("Z, last commit 20"), "{first}");
    assert!(
        out(&o).contains("\nyours is newer by 2 days.\n"),
        "{}",
        out(&o)
    );
}

#[test]
fn an_upstream_copy_that_breaks_a_rule_is_refused_and_nothing_is_written() {
    let home = TestHome::new().unwrap();
    let up = Upstream::new(&evidence_text("2026-12-01", 2, "http://x"));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--replace"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        err(&o).contains(&format!(
            "the upstream copy at {} breaks the evidence rules",
            up.url
        )),
        "{}",
        err(&o)
    );
    assert!(err(&o).contains("nothing was written"), "{}", err(&o));
    assert!(!home.path().join("evidence").exists());

    let mine = user_copy(home.path(), false);
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--replace"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert_eq!(read(&user_file(home.path())), mine);
    assert!(backups(home.path()).is_empty());
}

#[test]
fn a_failed_fetch_names_the_url_and_writes_nothing() {
    let home = TestHome::new().unwrap();
    let gone = tempfile::tempdir().unwrap();
    let url = format!("file://{}", gone.path().join("evidence.json").display());
    let env = [("TEAMWIRE_EVIDENCE_URL", url.as_str())];
    let o = teamwire(home.path(), &env, &["evidence", "pull"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        err(&o).contains(&format!("cannot fetch the evidence from {url}: ")),
        "{}",
        err(&o)
    );
    assert!(!home.path().join("evidence").exists());
    // The compiled-in copy is install's fallback, never pull's.
    assert!(!user_file(home.path()).exists());
}

/// A folder holding a `zip` that fails, then the system folders.
fn failing_zip() -> tempfile::TempDir {
    let bin = tempfile::tempdir().unwrap_or_else(|e| unreachable!("no temp dir: {e}"));
    let zip = bin.path().join("zip");
    write(&zip, "#!/bin/sh\necho 'zip: disk full' >&2\nexit 15\n");
    let made = std::fs::set_permissions(&zip, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    assert!(made.is_ok(), "{made:?}");
    bin
}

#[test]
fn a_failed_or_missing_zip_refuses_the_replace_and_changes_nothing() {
    let home = TestHome::new().unwrap();
    let mine = user_copy(home.path(), true);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let bin = failing_zip();
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let env = [
        ("TEAMWIRE_EVIDENCE_URL", up.url.as_str()),
        ("PATH", path.as_str()),
    ];
    let o = teamwire(home.path(), &env, &["evidence", "pull", "--replace"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        err(&o).contains("the backup with zip failed, so nothing was replaced: zip: disk full"),
        "{}",
        err(&o)
    );
    assert!(!out(&o).contains("replaced "), "{}", out(&o));
    assert_eq!(read(&user_file(home.path())), mine);
    assert_eq!(
        git(&home.path().join("evidence"), &["log", "--format=%s"]),
        "mine"
    );

    // No zip on PATH at all.
    let empty = tempfile::tempdir().unwrap();
    let path = empty.path().display().to_string();
    let env = [
        ("TEAMWIRE_EVIDENCE_URL", up.url.as_str()),
        ("PATH", path.as_str()),
    ];
    let o = teamwire(home.path(), &env, &["evidence", "pull", "--replace"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(err(&o).contains("zip did not run"), "{}", err(&o));
    assert_eq!(read(&user_file(home.path())), mine);
}

#[test]
fn dry_run_fetches_and_compares_then_writes_nothing() {
    let home = TestHome::new().unwrap();
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--dry-run"]);
    assert!(o.success(), "{}", err(&o));
    assert!(
        out(&o).contains("pull would write teamwire evidence as of 2026-12-01"),
        "{}",
        out(&o)
    );
    assert!(
        out(&o).ends_with("dry run: nothing was written\n"),
        "{}",
        out(&o)
    );
    assert!(!home.path().join("evidence").exists());

    let mine = user_copy(home.path(), false);
    let o = teamwire(
        home.path(),
        &up.env(),
        &["evidence", "pull", "--dry-run", "--replace"],
    );
    assert!(o.success(), "{}", err(&o));
    assert!(
        out(&o).contains("teamwire's is newer by 11 days.\ndry run: nothing was written\n"),
        "{}",
        out(&o)
    );
    assert_eq!(read(&user_file(home.path())), mine);
    assert!(backups(home.path()).is_empty());
}

#[test]
fn a_user_copy_equal_to_upstream_s_needs_nothing() {
    let home = TestHome::new().unwrap();
    let up = Upstream::new(&clean("2026-12-01", 3));
    write(&user_file(home.path()), &up.text());
    let o = teamwire(home.path(), &up.env(), &["evidence", "pull", "--replace"]);
    assert!(o.success(), "{}", err(&o));
    assert!(
        out(&o).contains("is already teamwire's, as of 2026-12-01; nothing to do"),
        "{}",
        out(&o)
    );
    assert!(backups(home.path()).is_empty());
}

// ---- review round 1 ----

fn is_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink())
}

fn link(target: &Path, at: &Path) {
    if let Some(dir) = at.parent() {
        assert_eq!(platform().create_dir_all(dir), Ok(()));
    }
    let made = std::os::unix::fs::symlink(target, at);
    assert!(made.is_ok(), "{made:?}");
}

#[test]
fn a_dangling_link_at_evidence_json_is_a_copy_that_cannot_be_read() {
    let home = TestHome::new().unwrap();
    let file = user_file(home.path());
    link(&home.path().join("unmounted/evidence.json"), &file);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let named = file.display().to_string();

    let o = teamwire(home.path(), &up.env(), &["evidence", "check"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        out(&o).contains(&named) && out(&o).contains("cannot read"),
        "{}",
        out(&o)
    );
    let o = teamwire(home.path(), &up.env(), &["evidence", "status"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        out(&o).starts_with(&format!("evidence: your copy at {named}\n")),
        "{}",
        out(&o)
    );
    let o = teamwire(
        home.path(),
        &up.env(),
        &["models", "--harness", "claude-code", "--for", "judgement"],
    );
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(err(&o).contains(&named), "{}", err(&o));

    for args in [
        &["evidence", "pull"][..],
        &["evidence", "pull", "--replace", "--git", "no"],
    ] {
        let o = teamwire(home.path(), &up.env(), args);
        assert_eq!(o.exit_code, 1, "{args:?}: {}", out(&o));
        assert!(err(&o).contains(&named), "{}", err(&o));
        assert!(is_link(&file), "{args:?} replaced the link");
        assert!(backups(home.path()).is_empty());
    }
}

#[test]
fn a_dangling_link_at_the_folder_is_never_replaced() {
    let home = TestHome::new().unwrap();
    let folder = home.path().join("evidence");
    link(&home.path().join("unmounted"), &folder);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let o = teamwire(
        home.path(),
        &up.env(),
        &["evidence", "pull", "--replace", "--git", "no"],
    );
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(is_link(&folder));
    assert!(!home.path().join("unmounted").exists());
}

/// A folder holding `git` as `script`, for `PATH` ahead of the system's.
fn fake_git(script: &str) -> tempfile::TempDir {
    let bin = tempfile::tempdir().unwrap_or_else(|e| unreachable!("no temp dir: {e}"));
    let git = bin.path().join("git");
    write(&git, script);
    let made = std::fs::set_permissions(&git, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    assert!(made.is_ok(), "{made:?}");
    bin
}

const NO_GIT: &str = "#!/bin/sh\necho 'xcrun: error: invalid active developer path' >&2\nexit 1\n";
const NO_COMMIT: &str = "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = commit ] && { echo 'error: gpg failed to sign the data' >&2; exit 1; }; done\nexec /usr/bin/git \"$@\"\n";

#[test]
fn a_failed_git_leaves_no_half_made_folder_and_a_rerun_starts_clean() {
    for (script, said) in [
        (NO_GIT, "invalid active developer path"),
        (NO_COMMIT, "gpg failed"),
    ] {
        let home = TestHome::new().unwrap();
        let up = Upstream::new(&clean("2026-12-01", 3));
        let bin = fake_git(script);
        let path = format!("{}:/usr/bin:/bin", bin.path().display());
        let env = [
            ("TEAMWIRE_EVIDENCE_URL", up.url.as_str()),
            ("PATH", path.as_str()),
        ];
        let o = teamwire(home.path(), &env, &["evidence", "pull"]);
        assert_eq!(o.exit_code, 1, "{said}: {}", out(&o));
        assert!(err(&o).contains(said), "{}", err(&o));
        assert!(
            !home.path().join("evidence").exists(),
            "{said}: {:?}",
            tree(home.path())
        );

        // The real git: the rerun makes the whole folder.
        let o = teamwire(home.path(), &up.env(), &["evidence", "pull"]);
        assert!(o.success(), "{}", err(&o));
        let folder = home.path().join("evidence");
        assert_eq!(
            git(&folder, &["log", "--format=%s"]),
            "evidence: start the evidence folder"
        );
    }
}

#[test]
fn a_failed_git_in_an_existing_folder_removes_only_what_it_made() {
    let home = TestHome::new().unwrap();
    let folder = home.path().join("evidence");
    write(&folder.join("AGENTS.md"), "my rules");
    let up = Upstream::new(&clean("2026-12-01", 3));
    let bin = fake_git(NO_GIT);
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let env = [
        ("TEAMWIRE_EVIDENCE_URL", up.url.as_str()),
        ("PATH", path.as_str()),
    ];
    let o = teamwire(home.path(), &env, &["evidence", "pull"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert_eq!(read(&folder.join("AGENTS.md")), "my rules");
    let left: Vec<PathBuf> = tree(&folder).into_iter().collect();
    assert_eq!(left, [PathBuf::from("AGENTS.md")]);
}

#[test]
fn a_failed_git_never_removes_a_git_folder_that_was_there() {
    let home = TestHome::new().unwrap();
    let folder = home.path().join("evidence");
    write(&folder.join("notes").join("mine.md"), "my own note");
    git(&folder, &["init", "-q"]);
    git(&folder, &["add", "notes/mine.md"]);
    git(&folder, &["commit", "-q", "-m", "my history"]);
    let up = Upstream::new(&clean("2026-12-01", 3));
    let bin = fake_git(NO_GIT);
    let path = format!("{}:/usr/bin:/bin", bin.path().display());
    let env = [
        ("TEAMWIRE_EVIDENCE_URL", up.url.as_str()),
        ("PATH", path.as_str()),
    ];
    let o = teamwire(home.path(), &env, &["evidence", "pull"]);
    assert_eq!(o.exit_code, 1, "{}", out(&o));
    assert!(
        err(&o).contains("invalid active developer path"),
        "{}",
        err(&o)
    );
    assert!(folder.join(".git").is_dir(), "{:?}", tree(&folder));
    assert_eq!(git(&folder, &["log", "--format=%s"]), "my history");
    assert_eq!(read(&folder.join("notes").join("mine.md")), "my own note");
    // What the call made is gone; what was there stays.
    assert!(!folder.join("evidence.json").exists());
    assert!(!folder.join("AGENTS.md").exists());
}
