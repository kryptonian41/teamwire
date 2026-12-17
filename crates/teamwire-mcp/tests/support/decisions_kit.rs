//! What both `team_decisions` test files share: the report a member writes,
//! a second team, a stored completion, a second on the clock, and the roles
//! a result lists with blocks.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use teamwire_core::{
    Clock as _, CompletionStatus, FinalSource, HarnessId, HostId, LeadRoute, MemberKind, Mode,
    Role, TeamName, Timestamp,
};
use teamwire_store::{NewCompletion, NewMember, NewTeam, Store};

use crate::rig::Rig;

pub(crate) fn report(dir: &Path, role: &str, text: &str) {
    let reports = dir.join("reports");
    std::fs::create_dir_all(&reports).unwrap();
    std::fs::write(reports.join(format!("{role}.md")), text).unwrap();
}

/// `role` finishes its current generation at `at`: its completion is stored.
pub(crate) fn complete(store: &mut Store, role: &str, at: Timestamp) {
    let role = Role::parse(role).unwrap();
    let generation = store
        .read(|tx| tx.member(&role))
        .unwrap()
        .unwrap()
        .generation;
    store
        .write(|tx| {
            tx.insert_completion(
                at,
                &NewCompletion {
                    role: role.clone(),
                    generation,
                    status: CompletionStatus::Done,
                    summary: "done".to_owned(),
                    final_message: None,
                    final_source: FinalSource::None,
                },
            )
        })
        .unwrap();
}

/// A second passes, so what happens next is after what came before.
pub(crate) fn tick(rig: &Rig) {
    rig.clock.advance(Duration::from_secs(1));
}

/// The roles `team` lists with at least one block, in `out`'s order.
pub(crate) fn with_blocks(out: &Value, team: &str) -> Vec<String> {
    out["teams"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["team"] == team)
        .flat_map(|t| t["members"].as_array().unwrap())
        .filter(|m| !m["blocks"].as_array().unwrap().is_empty())
        .map(|m| m["role"].as_str().unwrap().to_owned())
        .collect()
}

/// A second team `beta` with one member working in `repo`.
pub(crate) fn add_team(rig: &Rig, name: &str, repo: &std::path::Path) -> Store {
    let team = TeamName::parse(name).unwrap();
    let at = rig.clock.now();
    let mut store = Store::open(rig.home.path(), &team).unwrap();
    store
        .write(|tx| {
            tx.create_team(
                at,
                &NewTeam {
                    name: team.clone(),
                    title: name.to_owned(),
                    lead_harness: HarnessId::from_static("fake"),
                    lead_host: HostId::from_static("fake"),
                    lead_route: LeadRoute::Sink,
                    lead_session: None,
                },
            )?;
            tx.insert_member(
                at,
                &NewMember {
                    role: Role::parse("db").unwrap(),
                    title: "the database".to_owned(),
                    kind: MemberKind::Implementer,
                    mode: Mode::Pane,
                    harness: HarnessId::from_static("fake"),
                    host: HostId::from_static("fake"),
                    cwd: repo.to_path_buf(),
                    repo: None,
                    branch: None,
                    base: None,
                    base_sha: None,
                    check: None,
                    owns: vec![],
                    deadline_s: 1800,
                },
            )
        })
        .unwrap();
    store
}
