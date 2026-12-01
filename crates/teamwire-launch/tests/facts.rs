//! The fact sheet at launch (ADR 0063 decisions 8 and 9): the pointer line
//! after each member's brief and in its `TASK.md`, the counts
//! `member.creating` records as `facts_seen`, and the planning warnings.
//! The facts are written through the service into a real repository.
#![expect(
    clippy::unwrap_used,
    reason = "an integration test unwraps; a failure there fails the test"
)]

#[cfg(test)]
#[path = "support/common.rs"]
#[expect(
    dead_code,
    reason = "each test binary uses a different part of the shared helpers"
)]
mod common;

use std::path::Path;
use std::time::Duration;

use common::{
    Rig, git, jget, member_row, pane_member, role_events, team_spec, with, worktree_member, write,
};
use serde_json::{Value, json};
use teamwire_core::fact::{DecidedBy, FactEvidence, Grade, Kind, Scope};
use teamwire_core::{TeamName, TeamState, Ulid};
use teamwire_facts::{AddRequest, Caller, FactsEnv, TeamInfo};

/// Adds an entry as the user at a terminal in `dir`.
fn add(
    rig: &Rig,
    dir: &Path,
    kind: Kind,
    scope: Scope,
    text: &str,
    anchors: &[&str],
    propose: bool,
) {
    let env = FactsEnv {
        home: rig.home.path(),
        platform: &*rig.platform,
        clock: &rig.clock,
    };
    let (grade, evidence) = match kind {
        Kind::Fact => (
            Some(Grade::Reported),
            FactEvidence {
                source: Some("the user".to_owned()),
                ..FactEvidence::default()
            },
        ),
        Kind::Decision => (
            None,
            FactEvidence {
                decided_by: Some(DecidedBy::User),
                decided_on: Some("2026-12-01".to_owned()),
                ..FactEvidence::default()
            },
        ),
    };
    let req = AddRequest {
        kind,
        scope,
        text: text.to_owned(),
        grade,
        evidence,
        anchors: anchors.iter().map(|a| (*a).to_owned()).collect(),
        recheck: None,
        propose,
        key: None,
    };
    let caller = Caller::Shell {
        team: None,
        dir: Some(dir.to_path_buf()),
    };
    teamwire_facts::add(&env, &caller, &req).unwrap();
    rig.clock.advance(Duration::from_secs(1));
}

/// Team `demo` as an earlier launch left it: a ULID of its own.
fn earlier_demo(rig: &Rig) -> TeamInfo {
    TeamInfo {
        ulid: Ulid::from_parts(teamwire_core::Clock::now(&rig.clock), 9),
        name: TeamName::parse("demo").unwrap(),
        state: TeamState::Closed,
        created_at: teamwire_core::Clock::now(&rig.clock),
        refs: Vec::new(),
    }
}

/// Adds a team fact as the user in `dir`, naming `team`, anchored at `anchor`.
fn add_team_fact(rig: &Rig, dir: &Path, team: TeamInfo, anchor: &str) {
    let env = FactsEnv {
        home: rig.home.path(),
        platform: &*rig.platform,
        clock: &rig.clock,
    };
    let req = AddRequest {
        kind: Kind::Fact,
        scope: Scope::Team,
        text: "the old repository's file".to_owned(),
        grade: Some(Grade::Reported),
        evidence: FactEvidence {
            source: Some("the user".to_owned()),
            ..FactEvidence::default()
        },
        anchors: vec![anchor.to_owned()],
        recheck: None,
        propose: false,
        key: None,
    };
    let mut open = team;
    open.state = TeamState::Open;
    let caller = Caller::Shell {
        team: Some(open),
        dir: Some(dir.to_path_buf()),
    };
    teamwire_facts::add(&env, &caller, &req).unwrap();
    rig.clock.advance(Duration::from_secs(1));
}

/// A repository whose `api/lib.rs` the worktree member `api` owns.
fn repo_with_api(rig: &Rig) -> std::path::PathBuf {
    let repo = rig.repo("app");
    std::fs::create_dir_all(repo.join("api")).unwrap();
    write(&repo.join("api/lib.rs"), "fn main() {}\n");
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "api"]);
    repo
}

fn last_line(path: &Path) -> String {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines().last().unwrap_or_default().to_owned()
}

fn creating(store: &teamwire_store::Store, role: &str) -> Value {
    role_events(store, role)
        .into_iter()
        .find(|(kind, _)| kind == "member.creating")
        .map(|(_, data)| data)
        .unwrap()
}

#[test]
fn each_brief_ends_with_the_pointer_and_member_creating_records_the_counts() {
    let rig = Rig::new();
    let repo = repo_with_api(&rig);
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "api has one fn",
        &["api/lib.rs"],
        false,
    );
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "readme greets",
        &["README.md"],
        false,
    );
    add(
        &rig,
        &repo,
        Kind::Decision,
        Scope::Machine,
        "use bun",
        &[],
        false,
    );
    let reviewer = with(pane_member("rev", "Rev", &repo), "kind", json!("reviewer"));
    let spec = team_spec("demo", &[worktree_member("api", "Api", &repo), reviewer]);
    let (report, store) = rig.launch("demo", rig.validate(&spec, false).unwrap());
    assert!(
        report.warnings.iter().all(|w| !w.contains("fact store")),
        "{report:?}"
    );

    let owns = "Facts: 1 current facts and 1 decisions touch your files. Read them with the \
                team_facts tool, paths api/, before a design choice that depends on the code.";
    let briefs = rig.home.path().join("teams/demo/briefs");
    assert_eq!(last_line(&briefs.join("api.md")), owns);
    let worktree = member_row(&store, "api").unwrap().cwd;
    assert_eq!(last_line(&worktree.join("TASK.md")), owns);
    assert_eq!(
        jget(&creating(&store, "api"), "/facts_seen"),
        &json!({"facts": 1, "decisions": 1})
    );

    let repo_wide = "Facts: 2 current facts and 1 decisions for this repository and machine. \
                     Read them with the team_facts tool before a design choice that depends on \
                     the code.";
    assert_eq!(last_line(&briefs.join("rev.md")), repo_wide);
    assert_eq!(
        jget(&creating(&store, "rev"), "/facts_seen"),
        &json!({"facts": 2, "decisions": 1})
    );
}

#[test]
fn an_empty_sheet_tells_a_writer_to_record_and_a_quiet_member_that_none_is_readable() {
    let rig = Rig::new();
    let repo = repo_with_api(&rig);
    let reviewer = with(pane_member("rev", "Rev", &repo), "kind", json!("reviewer"));
    let spec = team_spec("demo", &[worktree_member("api", "Api", &repo), reviewer]);
    let (_, store) = rig.launch("demo", rig.validate(&spec, false).unwrap());
    let briefs = rig.home.path().join("teams/demo/briefs");
    assert_eq!(
        last_line(&briefs.join("api.md")),
        "Facts: none recorded yet for your files. Record what you verify with the team_fact tool."
    );
    assert_eq!(
        last_line(&briefs.join("rev.md")),
        "Facts: none recorded yet that you may read."
    );
    assert_eq!(
        jget(&creating(&store, "api"), "/facts_seen"),
        &json!({"facts": 0, "decisions": 0})
    );
    assert!(
        !teamwire_store::facts_path(rig.home.path()).exists(),
        "a launch created the fact store"
    );
}

#[test]
fn an_unreadable_fact_store_is_named_in_the_brief_and_warned_about() {
    let rig = Rig::new();
    let repo = repo_with_api(&rig);
    let path = teamwire_store::facts_path(rig.home.path());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    write(
        &path,
        "not a database at all, and long enough to have a header....................................................\n",
    );
    let spec = team_spec("demo", &[worktree_member("api", "Api", &repo)]);
    let (report, store) = rig.launch("demo", rig.validate(&spec, false).unwrap());
    let line = last_line(&rig.home.path().join("teams/demo/briefs/api.md"));
    assert!(
        line.starts_with("Facts: the fact store could not be read ("),
        "{line}"
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("member api: the fact store could not be read")),
        "{report:?}"
    );
    assert!(creating(&store, "api").get("facts_seen").is_none());
    let row = member_row(&store, "api").unwrap();
    assert_eq!(row.state, teamwire_core::MemberState::Started);
}

#[test]
fn planning_warnings_name_stale_facts_and_waiting_proposals() {
    let rig = Rig::new();
    let repo = repo_with_api(&rig);
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "api has one fn",
        &["api/lib.rs"],
        false,
    );
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "readme greets",
        &["README.md"],
        false,
    );
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "maybe so",
        &[],
        true,
    );
    write(&repo.join("api/lib.rs"), "fn main() { changed() }\n");
    write(&repo.join("README.md"), "bye\n");
    git(&repo, &["commit", "-qam", "change both"]);

    let spec = team_spec("demo", &[worktree_member("api", "Api", &repo)]);
    let plan = rig.validate(&spec, false).unwrap();
    let warnings = teamwire_launch::fact_warnings(&rig.env(), &plan.members, None);
    let dir = repo.display();
    let root = std::fs::canonicalize(&repo).unwrap();
    assert_eq!(
        warnings,
        [
            format!(
                "fact f001 is suspect and touches api/lib.rs, which api owns: re-check it with \
                 teamwire facts check f001 --in {dir}, or retire it"
            ),
            format!(
                "fact f002 is suspect in {}: re-check it with teamwire facts check f002 --in \
                 {dir}, or retire it",
                root.display()
            ),
            "1 proposed facts wait for a lead to accept or reject: teamwire facts list --status \
             proposed"
                .to_owned(),
        ]
    );
}

#[test]
fn the_owner_of_a_stale_facts_anchor_is_named_whatever_the_member_order() {
    let rig = Rig::new();
    let repo = repo_with_api(&rig);
    add(
        &rig,
        &repo,
        Kind::Fact,
        Scope::Repository,
        "api has one fn",
        &["api/lib.rs"],
        false,
    );
    write(&repo.join("api/lib.rs"), "fn main() { changed() }\n");
    git(&repo, &["commit", "-qam", "change api"]);
    let spec = team_spec(
        "demo",
        &[
            worktree_member("web", "Web", &repo),
            worktree_member("api", "Api", &repo),
        ],
    );
    let plan = rig.validate(&spec, false).unwrap();
    let warnings = teamwire_launch::fact_warnings(&rig.env(), &plan.members, None);
    let dir = repo.display();
    assert_eq!(
        warnings,
        [format!(
            "fact f001 is suspect and touches api/lib.rs, which api owns: re-check it with \
             teamwire facts check f001 --in {dir}, or retire it"
        )]
    );
}

#[test]
fn an_earlier_team_with_the_same_name_is_not_this_teams_sheet() {
    let rig = Rig::new();
    let old = rig.repo("old");
    write(&old.join("old.rs"), "fn old() {}\n");
    git(&old, &["add", "-A"]);
    git(&old, &["commit", "-q", "-m", "old"]);
    let demo = earlier_demo(&rig);
    add_team_fact(&rig, &old, demo.clone(), "old.rs");
    write(&old.join("old.rs"), "fn old() { changed() }\n");
    git(&old, &["commit", "-qam", "change old"]);
    let app = repo_with_api(&rig);
    let spec = team_spec("demo", &[worktree_member("api", "Api", &app)]);
    let plan = rig.validate(&spec, false).unwrap();
    // A first launch: no entry is this team's yet.
    let warnings = teamwire_launch::fact_warnings(&rig.env(), &plan.members, None);
    assert_eq!(warnings, Vec::<String>::new());
    // A launch that adds members to that same team warns, and re-checks
    // the fact in its own repository.
    let this = teamwire_launch::fact_warnings(&rig.env(), &plan.members, Some(&demo.ulid));
    let root = std::fs::canonicalize(&old).unwrap();
    assert_eq!(
        this,
        [format!(
            "fact f001 is suspect in {0}: re-check it with teamwire facts check f001 --in {0}, \
             or retire it",
            root.display()
        )]
    );
}
