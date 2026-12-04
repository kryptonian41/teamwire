//! A restore that stopped between its rename and its store write. The copy
//! step runs on its own here, which leaves exactly the state a kill after
//! the rename leaves: a closed `teams/<team>` and the note beside it.
#![expect(
    clippy::disallowed_methods,
    reason = "a test writes an archive and stands in for a person who changes a copy"
)]

use std::sync::Arc;

use serde_json::json;
use teamwire_core::{
    Clock, EventType, Harness, HarnessId, HostId, LeadRoute, Pid, Registry, SessionId, SessionKind,
    TeamName,
};
use teamwire_fakes::{FakeClock, FakeHarness, FakeHost, FakePlatform, TestHome};
use teamwire_store::{ARCHIVE_SUMS, CloseEnd, NewTeam, Store, check_archive_files, sha256_hex};

use super::*;
use crate::restore_copy::copy_back;

struct Bed {
    home: TestHome,
    platform: FakePlatform,
    clock: FakeClock,
    registry: Registry,
    archive: PathBuf,
    sums: String,
}

fn alpha() -> TeamName {
    TeamName::parse("alpha").unwrap()
}

/// Team alpha, closed in full: its archive under `archive/`, and no
/// `teams/alpha`. The caller is the fake harness's interactive session.
fn bed() -> Bed {
    let home = TestHome::new().unwrap();
    let clock = FakeClock::new();
    let mut store = Store::open(home.path(), &alpha()).unwrap();
    let now = clock.now();
    store
        .write(|tx| {
            tx.create_team(
                now,
                &NewTeam {
                    name: alpha(),
                    title: "Alpha".to_owned(),
                    lead_harness: HarnessId::from_static(FakeHarness::ID),
                    lead_host: HostId::from_static(FakeHost::ID),
                    lead_route: LeadRoute::Sink,
                    lead_session: Some((
                        SessionId::parse("old-lead").unwrap(),
                        SessionKind::Interactive,
                    )),
                },
            )?;
            tx.begin_close(now, Pid::new(1))?;
            tx.finish_close(now, &CloseEnd::Completed)
        })
        .unwrap();
    let archive = home.path().join("archive/alpha-2026-12-01");
    std::fs::create_dir_all(&archive).unwrap();
    store.backup_to(&archive.join("team.db")).unwrap();
    drop(store);
    let db = std::fs::read(archive.join("team.db")).unwrap();
    let list = format!("{}  team.db\n", sha256_hex(&db));
    std::fs::write(archive.join(ARCHIVE_SUMS), &list).unwrap();
    std::fs::remove_dir_all(home.path().join("teams/alpha")).unwrap();
    let harness = Arc::new(FakeHarness::new());
    harness.set_interactive_caller(SessionId::parse("new-lead").unwrap());
    let mut registry = Registry::new();
    registry.add_harness(harness as Arc<dyn Harness>).unwrap();
    Bed {
        home,
        platform: FakePlatform::new(),
        clock,
        registry,
        archive,
        sums: sha256_hex(list.as_bytes()),
    }
}

impl Bed {
    /// The copy step alone: what a restore killed after its rename leaves.
    fn copied(&self) {
        let seen = check_archive_files(&self.archive).unwrap();
        copy_back(
            &self.platform,
            self.home.path(),
            &alpha(),
            &self.archive,
            (&self.sums, &seen),
        )
        .unwrap();
        assert!(self.home.path().join("teams/alpha/team.db").is_file());
    }

    fn restore(&self, archive: Option<&str>) -> Result<RestoreReport, RestoreError> {
        let nothing = |_: &str| None;
        let env = RestoreEnv {
            home: self.home.path(),
            registry: &self.registry,
            platform: &self.platform,
            clock: &self.clock as &dyn Clock,
            caller: &nothing,
        };
        let opts = RestoreOpts {
            archive: archive.map(str::to_owned),
            ..RestoreOpts::default()
        };
        restore(&env, &alpha(), &opts)
    }

    fn restored_event(&self) -> serde_json::Value {
        Store::open_read_only(self.home.path(), &alpha())
            .unwrap()
            .read(|tx| tx.latest_event(None, EventType::TeamRestored))
            .unwrap()
            .unwrap()
            .data
    }

    fn note(&self) -> PathBuf {
        restore_marker::marker_path(self.home.path(), &alpha())
    }
}

#[test]
fn a_copy_left_before_the_store_write_is_finished_as_an_archive_restore() {
    let bed = bed();
    bed.copied();
    assert!(bed.note().is_file(), "the copy step leaves its note");
    let report = bed.restore(None).unwrap();
    assert!(
        report
            .lines
            .iter()
            .any(|l| l.contains("that an earlier restore made and did not open")),
        "{report:?}"
    );
    assert_eq!(
        bed.restored_event(),
        json!({
            "source": "archive",
            "archive": bed.archive.to_string_lossy(),
            "sums_sha256": bed.sums,
        })
    );
    assert!(!bed.note().exists(), "the store write removes the note");
}

#[test]
fn archive_naming_another_archive_than_the_left_copy_is_refused_naming_both() {
    let bed = bed();
    bed.copied();
    let why = match bed.restore(Some("alpha-2026-11-30")) {
        Err(RestoreError::Refused(why)) => why,
        other => unreachable!("expected a refusal, got {other:?}"),
    };
    assert!(
        why.contains(&bed.archive.display().to_string())
            && why.contains("--archive alpha-2026-11-30 names another archive"),
        "{why}"
    );
    // The archive the copy came from finishes the restore.
    bed.restore(Some("alpha-2026-12-01")).unwrap();
    assert_eq!(bed.restored_event().get("source"), Some(&json!("archive")));
}

#[test]
fn a_note_the_folder_no_longer_matches_is_removed_and_the_folder_is_kept_state() {
    let bed = bed();
    bed.copied();
    // A write after the copy: the folder is no longer the archive's copy.
    let mut store = Store::open_existing(bed.home.path(), &alpha()).unwrap();
    let now = bed.clock.now();
    store
        .write(|tx| {
            tx.record_event(now, EventType::TeamClosed, None, None, &json!({}))
                .map(|_| ())
        })
        .unwrap();
    drop(store);
    bed.restore(None).unwrap();
    assert_eq!(bed.restored_event(), json!({ "source": "kept_state" }));
    assert!(!bed.note().exists());
}

/// An archive whose `team.db` holds another team is refused, even when its
/// folder carries the team's name and its list matches.
#[test]
fn an_archive_that_holds_another_team_is_refused() {
    let bed = bed();
    let beta = TeamName::parse("beta").unwrap();
    let mut store = Store::open(bed.home.path(), &beta).unwrap();
    let now = bed.clock.now();
    store
        .write(|tx| {
            tx.create_team(
                now,
                &NewTeam {
                    name: beta.clone(),
                    title: "Beta".to_owned(),
                    lead_harness: HarnessId::from_static(FakeHarness::ID),
                    lead_host: HostId::from_static(FakeHost::ID),
                    lead_route: LeadRoute::Sink,
                    lead_session: Some((
                        SessionId::parse("old-lead").unwrap(),
                        SessionKind::Interactive,
                    )),
                },
            )?;
            tx.begin_close(now, Pid::new(1))?;
            tx.finish_close(now, &CloseEnd::Completed)
        })
        .unwrap();
    std::fs::remove_file(bed.archive.join("team.db")).unwrap();
    store.backup_to(&bed.archive.join("team.db")).unwrap();
    drop(store);
    let db = std::fs::read(bed.archive.join("team.db")).unwrap();
    std::fs::write(
        bed.archive.join(ARCHIVE_SUMS),
        format!("{}  team.db\n", sha256_hex(&db)),
    )
    .unwrap();
    let why = refused(bed.restore(None));
    assert!(why.contains("holds team beta, not alpha"), "{why}");
    assert!(
        !bed.home.path().join("teams/alpha").exists(),
        "nothing was copied"
    );
}

/// Adds `brief.md` to the bed's archive and to its `SHA256SUMS`.
fn with_brief(bed: &mut Bed) {
    std::fs::write(bed.archive.join("brief.md"), "the brief\n").unwrap();
    let db = std::fs::read(bed.archive.join("team.db")).unwrap();
    let list = format!(
        "{}  brief.md\n{}  team.db\n",
        sha256_hex(b"the brief\n"),
        sha256_hex(&db)
    );
    std::fs::write(bed.archive.join(ARCHIVE_SUMS), &list).unwrap();
    bed.sums = sha256_hex(list.as_bytes());
}

/// The copy compares every file it copies with the hash the archive's check
/// saw. A file changed or removed after the check stops the copy, and no
/// `teams/alpha` appears.
#[test]
fn an_archive_that_changed_after_its_check_is_not_copied() {
    for change in ["brief.md", "team.db", "gone"] {
        let mut bed = bed();
        with_brief(&mut bed);
        let seen = check_archive_files(&bed.archive).unwrap();
        let (file, named) = match change {
            "brief.md" => {
                std::fs::write(bed.archive.join("brief.md"), "changed\n").unwrap();
                (
                    "brief.md",
                    "archived file brief.md is not what the check saw",
                )
            }
            "team.db" => {
                // Still alpha's database, with one more event.
                let teams = bed.home.path().join("teams/alpha");
                std::fs::create_dir_all(&teams).unwrap();
                std::fs::copy(bed.archive.join("team.db"), teams.join("team.db")).unwrap();
                let mut store = Store::open_existing(bed.home.path(), &alpha()).unwrap();
                let now = bed.clock.now();
                store
                    .write(|tx| {
                        tx.record_event(now, EventType::TeamClosed, None, None, &json!({}))
                            .map(|_| ())
                    })
                    .unwrap();
                std::fs::remove_file(bed.archive.join("team.db")).unwrap();
                store.backup_to(&bed.archive.join("team.db")).unwrap();
                drop(store);
                std::fs::remove_dir_all(&teams).unwrap();
                ("team.db", "archived file team.db is not what the check saw")
            }
            _ => {
                std::fs::remove_file(bed.archive.join("brief.md")).unwrap();
                ("brief.md", "a file the check saw is gone from the archive")
            }
        };
        let result = copy_back(
            &bed.platform,
            bed.home.path(),
            &alpha(),
            &bed.archive,
            (&bed.sums, &seen),
        );
        assert!(
            result.is_err(),
            "{change}: the copy went through: {result:?}"
        );
        let err = result.unwrap_err();
        assert!(
            err.starts_with(named) && err.contains("the archive changed during the restore"),
            "{file} {change}: {err}"
        );
        assert!(!bed.home.path().join("teams/alpha").exists(), "{change}");
    }
}

fn refused(result: Result<RestoreReport, RestoreError>) -> String {
    match result {
        Err(RestoreError::Refused(why)) => why,
        other => unreachable!("expected a refusal, got {other:?}"),
    }
}

/// An archive folder that is a symbolic link is refused: its target can be
/// another home's archive, whose per-run files name that other home.
#[test]
fn an_archive_folder_that_is_a_symbolic_link_is_refused() {
    let bed = bed();
    let elsewhere = bed.home.path().join("elsewhere");
    std::fs::rename(&bed.archive, &elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &bed.archive).unwrap();
    let why = refused(bed.restore(None));
    assert!(why.contains("is a symbolic link"), "{why}");
    assert!(!bed.home.path().join("teams/alpha").exists());
}

/// An archived `team.db` that is a symbolic link is refused, even when its
/// target has the same bytes, so its hash still matches.
#[test]
fn an_archived_team_db_that_is_a_symbolic_link_is_refused() {
    let bed = bed();
    let db = bed.archive.join("team.db");
    let copy = bed.home.path().join("team.db.copy");
    std::fs::rename(&db, &copy).unwrap();
    std::os::unix::fs::symlink(&copy, &db).unwrap();
    let why = refused(bed.restore(None));
    assert!(why.contains("team.db is not a regular file"), "{why}");
    assert!(!bed.home.path().join("teams/alpha").exists());
}

/// The newest archive by name is restore's source even when it is damaged:
/// its check names `team.db`, and an older run's archive is never used.
#[test]
fn a_damaged_newest_archive_is_refused_naming_team_db() {
    let bed = bed();
    let older = bed.home.path().join("archive/alpha-2026-11-30");
    std::fs::create_dir_all(&older).unwrap();
    for file in ["team.db", ARCHIVE_SUMS] {
        std::fs::copy(bed.archive.join(file), older.join(file)).unwrap();
    }
    let db = bed.archive.join("team.db");
    let mut bytes = std::fs::read(&db).unwrap();
    bytes.truncate(100);
    std::fs::write(&db, bytes).unwrap();
    for named in [None, Some("alpha-2026-12-01")] {
        let why = refused(bed.restore(named));
        assert!(
            why.contains(&bed.archive.display().to_string()) && why.contains("team.db"),
            "{named:?}: {why}"
        );
    }
    assert!(!bed.home.path().join("teams/alpha").exists());
}

/// Archive names order by day, then time (a bare day first), then number.
#[test]
fn the_newest_archive_is_the_newest_by_name() {
    let bed = bed();
    let root = bed.home.path().join("archive");
    for name in [
        "alpha-2026-12-02",
        "alpha-2026-12-02-093000",
        "alpha-2026-12-02-093000-2",
        "alpha-2026-12-02-093000-10",
        "beta-2026-12-03",
        "alpha-notes",
    ] {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
    assert_eq!(
        crate::restore_source::newest_archive_by_name(bed.home.path(), &alpha()),
        Some(root.join("alpha-2026-12-02-093000-10"))
    );
}
