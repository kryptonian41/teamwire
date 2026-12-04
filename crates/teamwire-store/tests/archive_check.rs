//! The check of an archive by its own content, which close runs before it
//! deletes anything and `reopen --restore` runs before it copies an archive
//! back (ADR 0065). The checks that compare the archive with a live team
//! folder stay in close and are tested there.
#![expect(
    clippy::disallowed_methods,
    reason = "a test stands in for a bad disk or a person who edits an archive"
)]
#![expect(
    clippy::unwrap_used,
    reason = "helper functions in an integration-test file unwrap; a failure there fails the test"
)]

use std::path::{Path, PathBuf};

use teamwire_core::{HarnessId, HostId, LeadRoute, TeamName, Timestamp};
use teamwire_fakes::TestHome;
use teamwire_store::{
    ARCHIVE_SUMS, ARCHIVE_SUMS_NEXT, NewTeam, Store, archive_tree, check_archive, check_archive_db,
    check_archive_files, read_archive_sums, sha256_hex,
};

/// An archive as close writes one: `team.db` from the backup API, two team
/// files, and `SHA256SUMS` over all three.
fn archive(home: &TestHome) -> PathBuf {
    let team = TeamName::parse("alpha").unwrap();
    let mut store = Store::open(home.path(), &team).unwrap();
    let at = Timestamp::from_unix_millis(1_790_000_000_000).unwrap();
    store
        .write(|tx| {
            tx.create_team(
                at,
                &NewTeam {
                    name: team.clone(),
                    title: "Alpha".to_owned(),
                    lead_harness: HarnessId::from_static("claude-code"),
                    lead_host: HostId::from_static("herdr"),
                    lead_route: LeadRoute::Sink,
                    lead_session: None,
                },
            )
            .map(|_| ())
        })
        .unwrap();
    let dest = home.path().join("archive").join("alpha-2026-12-01");
    std::fs::create_dir_all(dest.join("reports")).unwrap();
    store.backup_to(&dest.join("team.db")).unwrap();
    std::fs::write(dest.join("reports/api.md"), "- abc1234 did it\n").unwrap();
    std::fs::write(dest.join("brief.md"), "the brief\n").unwrap();
    write_sums(
        &dest,
        ARCHIVE_SUMS,
        &["brief.md", "reports/api.md", "team.db"],
    );
    dest
}

fn write_sums(dest: &Path, name: &str, files: &[&str]) {
    let mut text = String::new();
    for f in files {
        let bytes = std::fs::read(dest.join(f)).unwrap();
        text.push_str(&sha256_hex(&bytes));
        text.push_str("  ");
        text.push_str(f);
        text.push('\n');
    }
    std::fs::write(dest.join(name), text).unwrap();
}

#[test]
fn sha256_hex_is_lowercase_hex_of_the_digest() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(sha256_hex(b"").len(), 64);
}

#[test]
fn a_whole_archive_checks_out_and_its_list_is_returned() {
    let home = TestHome::new().unwrap();
    let dest = archive(&home);
    let sums = check_archive_files(&dest).unwrap();
    assert_eq!(
        sums.keys().map(String::as_str).collect::<Vec<_>>(),
        ["brief.md", "reports/api.md", "team.db"]
    );
    assert_eq!(sums, read_archive_sums(&dest, ARCHIVE_SUMS).unwrap());
    let db = check_archive(&dest).unwrap();
    assert_eq!(db.integrity_check().unwrap(), "ok");
}

#[test]
fn a_changed_missing_or_extra_file_is_refused_and_named() {
    type Damage = fn(&Path);
    let damage: [(&str, Damage, &str); 4] = [
        (
            "a changed file",
            |d| std::fs::write(d.join("reports/api.md"), "- abc1234 did it!\n").unwrap(),
            "archived file reports/api.md does not match SHA256SUMS",
        ),
        (
            "a missing file",
            |d| std::fs::remove_file(d.join("brief.md")).unwrap(),
            "archived file brief.md cannot be read",
        ),
        (
            "a file the list does not name",
            |d| std::fs::write(d.join("stray.txt"), "x\n").unwrap(),
            "the archive holds files SHA256SUMS does not list: stray.txt",
        ),
        (
            "a list that is not SHA256SUMS format",
            |d| std::fs::write(d.join(ARCHIVE_SUMS), "not a line\n").unwrap(),
            "SHA256SUMS has a line that is not",
        ),
    ];
    for (what, hurt, said) in damage {
        let home = TestHome::new().unwrap();
        let dest = archive(&home);
        hurt(&dest);
        let err = check_archive(&dest).err().unwrap();
        assert!(err.contains(said), "{what}: {err}");
    }
}

#[test]
fn a_damaged_database_is_refused_by_the_database_check() {
    let home = TestHome::new().unwrap();
    let dest = archive(&home);
    std::fs::write(dest.join("team.db"), b"not a database at all").unwrap();
    write_sums(
        &dest,
        ARCHIVE_SUMS,
        &["brief.md", "reports/api.md", "team.db"],
    );
    check_archive_files(&dest).unwrap();
    let err = check_archive_db(&dest).err().unwrap();
    assert!(err.contains("the archived database"), "{err}");
    assert!(check_archive(&dest).is_err());
}

#[test]
fn during_the_second_backup_team_db_may_match_either_list() {
    let home = TestHome::new().unwrap();
    let dest = archive(&home);
    // The second backup's sums are written first, then team.db is replaced.
    let path = dest.join("team.db");
    let old = std::fs::read(&path).unwrap();
    std::fs::write(&path, b"a newer database").unwrap();
    write_sums(
        &dest,
        ARCHIVE_SUMS_NEXT,
        &["brief.md", "reports/api.md", "team.db"],
    );
    let seen = check_archive_files(&dest).unwrap();
    assert_eq!(
        seen.get("team.db"),
        Some(&sha256_hex(b"a newer database")),
        "the hash team.db had, from the list it matched"
    );
    std::fs::write(&path, &old).unwrap();
    let seen = check_archive_files(&dest).unwrap();
    assert_eq!(seen.get("team.db"), Some(&sha256_hex(&old)));
    // A database that matches neither list is refused.
    std::fs::write(&path, b"damaged").unwrap();
    let err = check_archive_files(&dest).err().unwrap();
    assert!(
        err.contains("archived file team.db does not match"),
        "{err}"
    );
}

#[test]
fn the_tree_leaves_out_links_and_the_database_files_at_the_top() {
    let home = TestHome::new().unwrap();
    let dest = archive(&home);
    std::fs::write(dest.join("team.db-wal"), "").unwrap();
    std::os::unix::fs::symlink(dest.join("brief.md"), dest.join("link.md")).unwrap();
    let tree = archive_tree(&dest).unwrap();
    let files: Vec<&Path> = tree.files.iter().map(PathBuf::as_path).collect();
    assert_eq!(
        files,
        [
            Path::new("SHA256SUMS"),
            Path::new("brief.md"),
            Path::new("reports/api.md")
        ]
    );
    assert_eq!(tree.dirs, [PathBuf::from("reports")]);
    assert_eq!(tree.links, [PathBuf::from("link.md")]);
}

/// A list without a `team.db` line would let any whole database through:
/// the hash loop checks only the files the list names.
#[test]
fn a_list_without_team_db_is_refused() {
    let home = TestHome::new().unwrap();
    let dest = archive(&home);
    write_sums(&dest, ARCHIVE_SUMS, &["brief.md", "reports/api.md"]);
    let checked = check_archive_files(&dest);
    assert!(
        checked
            .as_ref()
            .is_err_and(|why| why.contains("lists no team.db")),
        "{checked:?}"
    );
    assert!(check_archive(&dest).is_err());
}
