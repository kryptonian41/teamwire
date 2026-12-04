//! `replace` and `init_folder` with the real platform, so `zip` and `git`
//! are the system programs, in temporary folders. The clock is fake, so
//! the backup's name is known.

use std::path::{Path, PathBuf};

use teamwire_core::Timestamp;
use teamwire_fakes::FakeClock;

use super::*;

fn platform() -> std::sync::Arc<dyn Platform> {
    teamwire_platform::native()
}

/// 2026-12-04T00:12:34Z.
fn clock() -> FakeClock {
    FakeClock::starting_at(Timestamp::from_unix_millis(1_796_343_154_000).unwrap())
}

fn write(path: &Path, text: &str) {
    let p = platform();
    if let Some(dir) = path.parent() {
        p.create_dir_all(dir).unwrap();
    }
    p.write_atomic(path, text.as_bytes()).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn backups_are_named_by_the_clock_and_never_overwrite_each_other() {
    let home = tempfile::tempdir().unwrap();
    write(&user_file(home.path()), "{}");
    let first = backup(platform().as_ref(), &clock(), home.path()).unwrap();
    let second = backup(platform().as_ref(), &clock(), home.path()).unwrap();
    let dir = home.path().join("evidence-backups");
    assert_eq!(first, dir.join("evidence-20261204T001234Z.zip"));
    assert_eq!(second, dir.join("evidence-20261204T001234Z-2.zip"));
    assert!(first.is_file() && second.is_file());
}

#[test]
fn backup_refuses_a_missing_folder() {
    let home = tempfile::tempdir().unwrap();
    let err = backup(platform().as_ref(), &clock(), home.path()).unwrap_err();
    assert!(err.0.contains("there is no folder"), "{err}");
    assert!(!home.path().join("evidence-backups").exists());
}

#[test]
fn replace_copies_new_and_changed_notes_and_keeps_the_rest() {
    let home = tempfile::tempdir().unwrap();
    let notes = home.path().join("evidence").join("notes");
    write(&user_file(home.path()), "old");
    write(&notes.join("same.md"), "same");
    write(&notes.join("changed.md"), "before");
    write(&notes.join("only-mine.md"), "mine");
    let from = tempfile::tempdir().unwrap();
    write(&from.path().join("same.md"), "same");
    write(&from.path().join("changed.md"), "after");
    write(&from.path().join("deep").join("new.md"), "new");
    write(&from.path().join(".git").join("HEAD"), "ref");

    let (done, lines) = replace_from(home.path(), from.path());
    let done = done.unwrap();
    assert_eq!(lines, [format!("backup: {}", done.backup.display())]);
    assert_eq!(
        done.notes,
        [Path::new("changed.md"), Path::new("deep/new.md")]
    );
    assert!(!done.committed);
    assert_eq!(read(&user_file(home.path())), "new");
    assert_eq!(read(&notes.join("changed.md")), "after");
    assert_eq!(read(&notes.join("deep").join("new.md")), "new");
    assert_eq!(read(&notes.join("only-mine.md")), "mine");
    assert!(!notes.join(".git").exists());
}

#[test]
fn init_folder_adds_only_missing_pieces_and_never_touches_evidence_json() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("evidence");
    write(&dir.join("evidence.json"), "mine");
    write(&dir.join("AGENTS.md"), "my rules");
    let done = init_folder(platform().as_ref(), home.path(), false, b"theirs").unwrap();
    assert_eq!(
        done.created,
        [Path::new("notes/.gitkeep"), Path::new("CLAUDE.md")]
    );
    assert!(!done.git_init && !done.committed);
    assert_eq!(read(&dir.join("evidence.json")), "mine");
    assert_eq!(read(&dir.join("AGENTS.md")), "my rules");
    assert_eq!(read(&dir.join("CLAUDE.md")), "@AGENTS.md\n");
}

#[test]
fn init_folder_with_git_commits_every_piece_of_a_new_repository() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("evidence");
    write(&dir.join("evidence.json"), "mine");
    let done = init_folder(platform().as_ref(), home.path(), true, b"theirs").unwrap();
    assert!(done.git_init && done.committed);
    let ls = platform()
        .run(&git(&dir, &["ls-files"]), GIT_TIMEOUT)
        .unwrap()
        .stdout_trimmed();
    assert_eq!(
        ls,
        ".gitignore\nAGENTS.md\nCLAUDE.md\nevidence.json\nnotes/.gitkeep"
    );
    assert_eq!(read(&dir.join("evidence.json")), "mine");
    // Run again: nothing is missing, so nothing is written or committed.
    let again = init_folder(platform().as_ref(), home.path(), true, b"theirs").unwrap();
    assert!(again.created.is_empty() && !again.git_init && !again.committed);
}

/// `replace` with `notes_from`, its report lines collected.
fn replace_from(home: &Path, from: &Path) -> (Result<Replaced, EvidenceError>, Vec<String>) {
    let mut lines = Vec::new();
    let done = replace(
        platform().as_ref(),
        &clock(),
        home,
        b"new",
        Some(from),
        "evidence: apply",
        &mut |line| lines.push(line.to_owned()),
    );
    (done, lines)
}

#[test]
fn replace_reports_the_backup_before_anything_else() {
    let home = tempfile::tempdir().unwrap();
    write(&user_file(home.path()), "old");
    let from = tempfile::tempdir().unwrap();
    let (done, lines) = replace_from(home.path(), from.path());
    let done = done.unwrap();
    assert_eq!(lines, [format!("backup: {}", done.backup.display())]);
}

#[test]
fn replace_never_follows_a_symlink_in_the_notes_at_any_depth() {
    let home = tempfile::tempdir().unwrap();
    write(&user_file(home.path()), "old");
    let outside = tempfile::tempdir().unwrap();
    write(&outside.path().join("secret"), "TOPSECRET");
    let from = tempfile::tempdir().unwrap();
    write(&from.path().join("real.md"), "real");
    std::fs::create_dir_all(from.path().join("deep")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("secret"), from.path().join("link.md")).unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("secret"),
        from.path().join("deep/link.md"),
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.path(), from.path().join("dir")).unwrap();

    let (done, lines) = replace_from(home.path(), from.path());
    let done = done.unwrap();
    assert_eq!(done.notes, [Path::new("real.md")]);
    for skipped in ["deep/link.md", "dir", "link.md"] {
        let line = format!("skipped symlink notes/{skipped}");
        assert!(lines.contains(&line), "{line}: {lines:?}");
    }
    let notes = home.path().join("evidence").join("notes");
    assert!(!notes.join("link.md").exists());
    assert!(!notes.join("deep").exists());
    assert!(!notes.join("dir").exists());

    // A notes folder that is itself a link is skipped whole.
    let linked = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), linked.path().join("notes")).unwrap();
    let (done, lines) = replace_from(home.path(), &linked.path().join("notes"));
    assert!(done.unwrap().notes.is_empty());
    assert!(
        lines.contains(&"skipped symlink notes/".to_owned()),
        "{lines:?}"
    );
    assert!(!notes.join("secret").exists());
}

#[test]
fn a_note_that_cannot_be_read_stops_the_replace_before_any_write() {
    use std::os::unix::fs::PermissionsExt as _;
    let home = tempfile::tempdir().unwrap();
    write(&user_file(home.path()), "old");
    let from = tempfile::tempdir().unwrap();
    write(&from.path().join("a-new.md"), "new");
    let locked = from.path().join("locked.md");
    write(&locked, "locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let (done, lines) = replace_from(home.path(), from.path());
    let err = done.unwrap_err();
    assert!(err.0.contains("notes/locked.md"), "{err}");
    assert!(err.0.contains("nothing was written"), "{err}");
    let zip = home
        .path()
        .join("evidence-backups/evidence-20261204T001234Z.zip");
    assert!(err.0.contains(&zip.display().to_string()), "{err}");
    assert!(zip.is_file());
    assert_eq!(lines, [format!("backup: {}", zip.display())]);
    assert_eq!(read(&user_file(home.path())), "old");
    assert!(!home.path().join("evidence/notes/a-new.md").exists());
}

#[test]
fn a_dangling_link_at_a_piece_counts_as_present() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("evidence");
    std::fs::create_dir_all(&dir).unwrap();
    std::os::unix::fs::symlink(home.path().join("gone.json"), dir.join("evidence.json")).unwrap();
    let done = init_folder(platform().as_ref(), home.path(), false, b"theirs").unwrap();
    assert!(!done.created.contains(&PathBuf::from("evidence.json")));
    assert!(
        std::fs::symlink_metadata(dir.join("evidence.json"))
            .unwrap()
            .is_symlink()
    );
}
