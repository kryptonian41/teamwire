//! `replace` and `init_folder` with the real platform, so `zip` and `git`
//! are the system programs, in temporary folders. The clock is fake, so
//! the backup's name is known.

use std::path::Path;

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

    let mut announced = Vec::new();
    let done = replace(
        platform().as_ref(),
        &clock(),
        home.path(),
        b"new",
        Some(from.path()),
        "evidence: apply",
        &mut |zip| announced.push(zip.to_path_buf()),
    )
    .unwrap();
    assert_eq!(announced, std::slice::from_ref(&done.backup));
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
