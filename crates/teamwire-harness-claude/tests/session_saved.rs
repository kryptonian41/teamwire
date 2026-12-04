//! `session_saved`: whether Claude's own resume would find a member's
//! transcript, in any project folder under `<claude_dir>/projects` (ADR
//! 0065). Read only.

#![expect(
    clippy::unwrap_used,
    reason = "tests build fixtures from literals; a failure should fail the test"
)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test writes Claude's files and folder modes as Claude would, not through the platform"
)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;

use teamwire_core::{Harness, SessionId};
use teamwire_fakes::FakePlatform;
use teamwire_harness_claude::{ClaudeCode, ClaudeConfig};

fn sid(text: &str) -> SessionId {
    SessionId::parse(text).unwrap()
}

fn claude(dir: &Path) -> ClaudeCode {
    ClaudeCode::new(
        Arc::new(FakePlatform::new()),
        ClaudeConfig {
            claude_dir: dir.to_path_buf(),
            claude_json: dir.join("claude.json"),
            claude_bin: "claude".to_owned(),
        },
    )
}

#[test]
fn a_transcript_in_any_project_folder_is_saved_and_nothing_else_is() {
    let dir = tempfile::tempdir().unwrap();
    let h = claude(dir.path());
    assert_eq!(
        h.session_saved(&sid("s-1")),
        Some(false),
        "no projects folder"
    );
    let folder = dir.path().join("projects/-work-proj--worktrees-api");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::create_dir_all(dir.path().join("projects/-elsewhere")).unwrap();
    assert_eq!(h.session_saved(&sid("s-1")), Some(false));
    // A file straight under `projects` is not where Claude looks.
    std::fs::write(dir.path().join("projects/s-1.jsonl"), "{}\n").unwrap();
    assert_eq!(h.session_saved(&sid("s-1")), Some(false));
    std::fs::write(folder.join("s-1.jsonl"), "{}\n").unwrap();
    assert_eq!(h.session_saved(&sid("s-1")), Some(true));
    assert_eq!(h.session_saved(&sid("s-2")), Some(false));
}

#[test]
fn a_projects_folder_that_cannot_be_read_cannot_tell() {
    let dir = tempfile::tempdir().unwrap();
    let projects = dir.path().join("projects");
    std::fs::create_dir_all(projects.join("-work")).unwrap();
    std::fs::write(projects.join("-work/s-1.jsonl"), "{}\n").unwrap();
    std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(0o000)).unwrap();
    let saved = claude(dir.path()).session_saved(&sid("s-1"));
    std::fs::set_permissions(&projects, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(saved, None);
}
