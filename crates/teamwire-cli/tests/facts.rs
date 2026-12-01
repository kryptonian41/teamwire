//! `teamwire facts`, run as the real binary against a real git repository:
//! one test per subcommand, a member proven by its token, a quiet member
//! that never sees a teammate's entry written after launch, and purge
//! (ADR 0063).
#![expect(
    clippy::disallowed_methods,
    reason = "the test starts the teamwire binary as a user or a member would"
)]
#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "helper functions in an integration-test file unwrap, and a JSON index that is missing reads as null; a failure there fails the test"
)]

#[path = "../../teamwire-verify/tests/support/fixture.rs"]
pub mod fixture;

use std::path::Path;
use std::process::{Command, Stdio};

use fixture::{Fixture, MemberSetup, Repo, start_secs};
use serde_json::Value;
use teamwire_core::{MemberKind, Mode, Role};

const API_TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const REV_TOKEN: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

struct Run {
    code: i32,
    out: String,
    err: String,
}

impl Run {
    fn all(&self) -> String {
        format!("{}{}", self.out, self.err)
    }

    fn json(&self) -> Value {
        let parsed = serde_json::from_str(&self.out);
        assert!(parsed.is_ok(), "not JSON: {}", self.all());
        parsed.unwrap()
    }
}

/// Team `alpha` with an implementer `api` and a reviewer `rev`, both in
/// `repo`, each with its token.
struct Bed {
    fx: Fixture,
    repo: Repo,
}

fn bed() -> Bed {
    let repo = Repo::init(
        &[
            ("src/lib.rs", "one\ntwo\nthree\n"),
            ("README.md", "readme\n"),
        ],
        start_secs(),
    );
    let mut fx = Fixture::new();
    for (role, kind, token) in [
        ("api", MemberKind::Implementer, API_TOKEN),
        ("rev", MemberKind::Reviewer, REV_TOKEN),
    ] {
        fx.add_member(&MemberSetup {
            role,
            kind,
            mode: Mode::Pane,
            check: None,
            owns: &[],
            base_sha: None,
            cwd: repo.path().to_path_buf(),
        });
        let r = Role::parse(role).unwrap();
        fx.store
            .write(|tx| tx.set_member_token_hash(&r, &teamwire_report::hash_token(token)))
            .unwrap();
    }
    Bed { fx, repo }
}

impl Bed {
    fn run(&self, env: &[(&str, &str)], args: &[&str]) -> Run {
        run_in(self.fx.home.path(), self.repo.path(), env, args)
    }

    /// The user at a terminal in the repository.
    fn shell(&self, args: &[&str]) -> Run {
        self.run(&[], args)
    }

    fn api(&self, args: &[&str]) -> Run {
        self.run(&member("api", API_TOKEN), args)
    }

    fn rev(&self, args: &[&str]) -> Run {
        self.run(&member("rev", REV_TOKEN), args)
    }

    /// `facts list --json` as `who` runs it: the display ids it shows.
    fn ids(&self, env: &[(&str, &str)], extra: &[&str]) -> Vec<String> {
        let mut args = vec!["facts", "list", "--json"];
        args.extend_from_slice(extra);
        let run = self.run(env, &args);
        assert_eq!(run.code, 0, "{}", run.all());
        run.json()["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["display_id"].as_str().unwrap().to_owned())
            .collect()
    }

    /// `facts show <id> --json` as the user: the one entry's view.
    fn shown(&self, id: &str, extra: &[&str]) -> Value {
        let mut args = vec!["facts", "show", id, "--json"];
        args.extend_from_slice(extra);
        let run = self.shell(&args);
        assert_eq!(run.code, 0, "{}", run.all());
        let entry = run.json()["entries"]
            .as_array()
            .and_then(|entries| entries.first())
            .cloned();
        assert!(entry.is_some(), "{id} not shown: {}", run.all());
        entry.unwrap()
    }
}

fn member<'a>(role: &'a str, token: &'a str) -> [(&'a str, &'a str); 3] {
    [
        ("TEAMWIRE_TEAM", Fixture::TEAM),
        ("TEAMWIRE_ROLE", role),
        ("TEAMWIRE_TOKEN", token),
    ]
}

fn run_in(home: &Path, cwd: &Path, env: &[(&str, &str)], args: &[&str]) -> Run {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_teamwire"));
    cmd.arg("--home")
        .arg(home)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null());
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

/// A `reported` repository fact the user adds.
fn reported(text: &str) -> Vec<&str> {
    vec![
        "facts",
        "add",
        "--kind",
        "fact",
        "--scope",
        "repository",
        "--text",
        text,
        "--grade",
        "reported",
        "--source",
        "the user said so",
    ]
}

fn with<'a>(mut base: Vec<&'a str>, more: &[&'a str]) -> Vec<&'a str> {
    base.extend_from_slice(more);
    base
}

#[test]
fn add_stores_an_entry_and_prints_its_id() {
    let b = bed();
    let run = b.shell(&reported("the build needs bun"));
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(run.out.contains("added f001"), "{}", run.out);
    assert!(run.out.contains("active"), "{}", run.out);
    assert_eq!(b.shown("f001", &[])["text"], "the build needs bun");

    let json = b.shell(&with(reported("a second one"), &["--json"]));
    assert_eq!(json.code, 0, "{}", json.all());
    let report = json.json();
    assert_eq!(report["display_id"], "f002");
    assert_eq!(report["duplicate_of_key"], false);
    assert!(report["ulid"].as_str().is_some_and(|u| u.len() == 26));
}

#[test]
fn add_refuses_evidence_that_does_not_check_and_stores_nothing() {
    let b = bed();
    let run = b.shell(&[
        "facts",
        "add",
        "--kind",
        "fact",
        "--scope",
        "repository",
        "--text",
        "lib has four lines",
        "--grade",
        "read",
        "--commit",
        "HEAD",
        "--cite",
        "src/lib.rs:4",
    ]);
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(run.err.contains("invalid.fact_evidence"), "{}", run.err);
    assert!(b.ids(&[], &["--all", "--status", "current"]).is_empty());
}

#[test]
fn a_second_add_with_the_same_key_returns_the_first_entry() {
    let b = bed();
    let first = b.shell(&with(reported("keyed"), &["--key", "k1", "--json"]));
    assert_eq!(first.code, 0, "{}", first.all());
    let again = b.shell(&with(reported("keyed again"), &["--key", "k1", "--json"]));
    assert_eq!(again.code, 0, "{}", again.all());
    assert_eq!(again.json()["display_id"], "f001");
    assert_eq!(again.json()["duplicate_of_key"], true);
    assert_eq!(b.ids(&[], &[]), ["f001"]);
}

#[test]
fn list_shows_the_current_entries_of_this_repository_newest_first() {
    let b = bed();
    for text in ["first", "second"] {
        assert_eq!(b.shell(&reported(text)).code, 0);
    }
    let elsewhere = Repo::init(&[("x.txt", "x\n")], start_secs());
    let other = run_in(
        b.fx.home.path(),
        elsewhere.path(),
        &[],
        &reported("another repository"),
    );
    assert_eq!(other.code, 0, "{}", other.all());
    assert_eq!(b.ids(&[], &[]), ["f002", "f001"]);
    let named = b.ids(&[], &["--repo", elsewhere.path().to_str().unwrap()]);
    assert_eq!(named, ["f003"]);

    let text = b.shell(&["facts", "list"]);
    assert_eq!(text.code, 0, "{}", text.all());
    assert!(
        text.out
            .contains("f001 fact repository current reported: first"),
        "{}",
        text.out
    );
    assert!(!text.out.contains("another repository"), "{}", text.out);
}

#[test]
fn show_prints_one_entry_and_its_history() {
    let b = bed();
    assert_eq!(b.shell(&reported("v1")).code, 0);
    assert_eq!(
        b.shell(&["facts", "update", "f001", "--text", "v2"]).code,
        0
    );
    let run = b.shell(&["facts", "show", "f001", "--history"]);
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(
        run.out.contains("f001 fact repository current"),
        "{}",
        run.out
    );
    assert!(run.out.contains("revision 1"), "{}", run.out);
    assert!(run.out.contains("revision 2"), "{}", run.out);
    let missing = b.shell(&["facts", "show", "f009"]);
    assert_eq!(missing.code, 1, "{}", missing.all());
    assert!(missing.err.contains("not_found.fact"), "{}", missing.err);
}

#[test]
fn update_writes_a_new_revision() {
    let b = bed();
    assert_eq!(b.shell(&reported("old text")).code, 0);
    let run = b.shell(&["facts", "update", "f001", "--text", "new text", "--json"]);
    assert_eq!(run.code, 0, "{}", run.all());
    assert_eq!(run.json()["revision"], 2);
    let shown = b.shown("f001", &["--history"]);
    assert_eq!(shown["text"], "new text");
    assert_eq!(shown["entry"]["revisions"].as_array().unwrap().len(), 2);
}

#[test]
fn retire_hides_an_entry_from_the_default_list() {
    let b = bed();
    assert_eq!(b.shell(&reported("soon gone")).code, 0);
    assert_eq!(b.shell(&reported("its replacement")).code, 0);
    let run = b.shell(&[
        "facts",
        "retire",
        "f001",
        "--reason",
        "replaced",
        "--replaced-by",
        "f002",
    ]);
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(run.out.contains("retired f001"), "{}", run.out);
    assert_eq!(b.ids(&[], &[]), ["f002"]);
    assert_eq!(b.ids(&[], &["--status", "retired"]), ["f001"]);
    assert_eq!(b.shown("f001", &[])["entry"]["replaced_by"], "f002");
}

#[test]
fn accept_and_reject_decide_proposals() {
    let b = bed();
    for text in ["proposal one", "proposal two"] {
        let run = b.shell(&with(reported(text), &["--propose"]));
        assert_eq!(run.code, 0, "{}", run.all());
        assert!(run.out.contains("proposed"), "{}", run.out);
    }
    assert_eq!(b.ids(&[], &["--status", "proposed"]), ["f002", "f001"]);
    let accepted = b.shell(&["facts", "accept", "f001"]);
    assert_eq!(accepted.code, 0, "{}", accepted.all());
    let rejected = b.shell(&["facts", "reject", "f002", "--reason", "not so"]);
    assert_eq!(rejected.code, 0, "{}", rejected.all());
    assert_eq!(b.ids(&[], &[]), ["f001"]);
    assert_eq!(b.ids(&[], &["--status", "rejected"]), ["f002"]);
    let member_accepts = b.api(&["facts", "accept", "f002"]);
    assert_eq!(member_accepts.code, 1, "{}", member_accepts.all());
    assert!(
        member_accepts.err.contains("refused.fact_lead_only"),
        "{}",
        member_accepts.err
    );
}

#[test]
fn check_runs_the_recheck_and_exits_by_the_result() {
    let b = bed();
    let dir = b.repo.path().to_str().unwrap();
    let holds = with(
        reported("lib exists"),
        &["--recheck", "test -f src/lib.rs", "--anchor", "src/lib.rs"],
    );
    assert_eq!(b.shell(&holds).code, 0);
    let fails = with(
        reported("a missing file exists"),
        &["--recheck", "test -f nope"],
    );
    assert_eq!(b.shell(&fails).code, 0);
    assert_eq!(b.shell(&reported("no recheck here")).code, 0);

    let passed = b.shell(&["facts", "check", "f001", "--in", dir]);
    assert_eq!(passed.code, 0, "{}", passed.all());
    assert!(passed.out.contains("f001 passed"), "{}", passed.out);
    assert_eq!(b.shown("f001", &[])["grade"], "checked");

    let failed = b.shell(&["facts", "check", "f002", "--in", dir]);
    assert_eq!(failed.code, 2, "{}", failed.all());
    assert!(failed.out.contains("f002 failed"), "{}", failed.out);
    assert_eq!(b.shown("f002", &[])["status"], "contradicted");

    let none = b.shell(&["facts", "check", "f003", "--in", dir]);
    assert_eq!(none.code, 1, "{}", none.all());
    assert!(
        none.err.contains("f003 has no recheck command"),
        "{}",
        none.err
    );

    let repo = b.shell(&["facts", "check", "--repo", dir, "--in", dir]);
    assert_eq!(repo.code, 2, "{}", repo.all());
    assert!(
        repo.out.contains("f003 skipped: no recheck command"),
        "{}",
        repo.out
    );
}

#[test]
fn a_pinned_check_refuses_when_a_teams_worktrees_cannot_be_read() {
    let b = bed();
    let fact = with(
        reported("lib exists"),
        &["--recheck", "test -f src/lib.rs", "--anchor", "src/lib.rs"],
    );
    assert_eq!(b.shell(&fact).code, 0);
    let outside = tempfile::tempdir().unwrap();
    let pinned = outside.path().join("pinned");
    let git = |args: &[&str]| {
        let out = Command::new("git").args(args).output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&[
        "clone",
        "--quiet",
        b.repo.path().to_str().unwrap(),
        pinned.to_str().unwrap(),
    ]);
    git(&[
        "-C",
        pinned.to_str().unwrap(),
        "checkout",
        "--quiet",
        "--detach",
    ]);
    let check = [
        "facts",
        "check",
        "f001",
        "--pinned-in",
        pinned.to_str().unwrap(),
    ];
    let ok = b.shell(&check);
    assert_eq!(ok.code, 0, "{}", ok.all());
    // A team whose store cannot be read may have a worktree that holds
    // the pinned directory, so the check refuses to run.
    let broken = b.fx.home.path().join("teams").join("broken");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join("team.db"), b"not a database").unwrap();
    let refused = b.shell(&check);
    assert_eq!(refused.code, 1, "{}", refused.all());
    assert!(
        refused.err.contains("team broken could not be read"),
        "{}",
        refused.err
    );
}

#[test]
fn check_now_keeps_a_fact_whose_check_fails() {
    let b = bed();
    let dir = b.repo.path().to_str().unwrap();
    let run = b.shell(&with(
        reported("false holds"),
        &["--recheck", "false", "--check-now", "--in", dir],
    ));
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(run.out.contains("added f001"), "{}", run.out);
    assert!(run.out.contains("f001 failed"), "{}", run.out);
    assert_eq!(b.shown("f001", &[])["status"], "contradicted");
}

#[test]
fn purge_empties_the_text_and_only_the_user_may_purge() {
    let b = bed();
    assert_eq!(b.shell(&reported("the password is hunter2")).code, 0);
    let member = b.api(&["facts", "purge", "f001", "--reason", "secret"]);
    assert_eq!(member.code, 1, "{}", member.all());
    assert!(
        member.err.contains("refused.fact_lead_only"),
        "{}",
        member.err
    );

    let run = b.shell(&["facts", "purge", "f001", "--reason", "a secret"]);
    assert_eq!(run.code, 0, "{}", run.all());
    assert!(run.out.contains("purged f001"), "{}", run.out);
    let shown = b.shown("f001", &["--history"]);
    assert_eq!(shown["status"], "purged");
    assert_eq!(shown["text"], "");
    let db = std::fs::read(b.fx.home.path().join("facts").join("facts.db")).unwrap();
    assert!(
        !db.windows(7).any(|w| w == b"hunter2"),
        "the text is gone from facts.db"
    );
}

#[test]
fn a_member_writes_as_itself_and_a_wrong_token_is_refused() {
    let b = bed();
    let team = b.api(&[
        "facts",
        "add",
        "--kind",
        "fact",
        "--scope",
        "team",
        "--text",
        "api saw it",
        "--grade",
        "reported",
        "--source",
        "api's run",
    ]);
    assert_eq!(team.code, 0, "{}", team.all());
    assert!(team.out.contains("added f001 active"), "{}", team.out);
    let first = &b.shown("f001", &[])["entry"]["revisions"][0];
    assert_eq!(first["author_kind"], "member");
    assert_eq!(first["author_role"], "api");

    let repo = b.api(&reported("api thinks so"));
    assert_eq!(repo.code, 0, "{}", repo.all());
    assert!(repo.out.contains("added f002 proposed"), "{}", repo.out);

    let mut wrong = member("api", API_TOKEN);
    wrong[2] = ("TEAMWIRE_TOKEN", "not-the-token");
    let run = b.run(&wrong, &reported("forged"));
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(run.err.contains("refused.identity"), "{}", run.err);
    assert_eq!(b.ids(&[], &["--status", "proposed"]), ["f002"]);
}

#[test]
fn a_process_with_only_a_token_file_variable_is_not_the_user() {
    let b = bed();
    let missing = b.fx.home.path().join("no-such-token");
    let token_file = [("TEAMWIRE_TOKEN_FILE", missing.to_str().unwrap())];
    let run = b.run(&token_file, &reported("written as the user?"));
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(run.err.contains("refused.identity"), "{}", run.err);
    assert_eq!(b.ids(&[], &[]), Vec::<String>::new());
}

#[test]
fn a_quiet_member_never_sees_a_teammates_entry_written_after_launch() {
    let b = bed();
    let teammate = b.api(&[
        "facts",
        "add",
        "--kind",
        "fact",
        "--scope",
        "team",
        "--text",
        "api's finding",
        "--grade",
        "reported",
        "--source",
        "api's run",
    ]);
    assert_eq!(teammate.code, 0, "{}", teammate.all());
    // The user revises it; the entry stays the teammate's.
    let revised = b.shell(&["facts", "update", "f001", "--text", "the user's words"]);
    assert_eq!(revised.code, 0, "{}", revised.all());
    assert_eq!(b.shell(&reported("the user's fact")).code, 0);

    let team = ["--team", Fixture::TEAM];
    assert_eq!(b.ids(&member("api", API_TOKEN), &[]), ["f002", "f001"]);
    assert_eq!(b.ids(&member("rev", REV_TOKEN), &[]), ["f002"]);
    assert_eq!(
        b.ids(&member("rev", REV_TOKEN), &team),
        Vec::<String>::new()
    );
    let show = b.rev(&["facts", "show", "f001"]);
    assert_eq!(show.code, 1, "{}", show.all());
    assert!(show.err.contains("not_found.fact"), "{}", show.err);
    let write = b.rev(&reported("a reviewer's note"));
    assert_eq!(write.code, 1, "{}", write.all());
    assert!(write.err.contains("refused.fact_quiet"), "{}", write.err);
}

#[test]
fn a_write_for_a_team_that_is_not_open_is_refused() {
    let mut b = bed();
    let now = teamwire_core::Clock::now(&b.fx.clock);
    b.fx.store
        .write(|tx| tx.begin_close(now, teamwire_core::Pid::new(2_000_000_000)))
        .unwrap();
    let run = b.shell(&with(reported("late"), &["--team", Fixture::TEAM]));
    assert_eq!(run.code, 1, "{}", run.all());
    assert!(run.err.contains("refused.team_closed"), "{}", run.err);
    let unknown = b.shell(&with(reported("nowhere"), &["--team", "ghost"]));
    assert_eq!(unknown.code, 1, "{}", unknown.all());
    assert!(unknown.err.contains("ghost"), "{}", unknown.err);
}
