//! `session_saved`: whether pi would find a member's session file in the
//! folder teamwire passes with `--session-dir` (ADR 0065). Read only.

#![expect(
    clippy::unwrap_used,
    reason = "the test's helpers build fixtures from literals; a failure should fail the test"
)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test writes pi's files and folder modes as pi would, not through the platform"
)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;

use teamwire_core::{Harness, SessionId};
use teamwire_fakes::FakePlatform;
use teamwire_harness_pi::{Pi, PiConfig};

const ID: &str = "01a1725a-5528-728a-b86b-775340828a01";
const OTHER: &str = "01a1725a-5528-728a-b86b-775340828a02";

fn sid(text: &str) -> SessionId {
    SessionId::parse(text).unwrap()
}

fn config(agent_dir: &Path) -> PiConfig {
    PiConfig {
        agent_dir: agent_dir.to_path_buf(),
        pi_bin: "pi".into(),
        exclude_providers: Vec::new(),
    }
}

fn pi(agent_dir: &Path) -> Pi {
    Pi::new(
        Arc::new(FakePlatform::new()) as Arc<dyn teamwire_core::Platform>,
        config(agent_dir),
    )
}

#[test]
fn a_session_file_in_the_session_folder_is_saved_and_nothing_else_is() {
    let dir = tempfile::tempdir().unwrap();
    let h = pi(dir.path());
    assert_eq!(h.session_saved(&sid(ID)), Some(false), "no session folder");
    let sessions = config(dir.path()).sessions_dir();
    std::fs::create_dir_all(&sessions).unwrap();
    assert_eq!(h.session_saved(&sid(ID)), Some(false));
    std::fs::write(
        sessions.join(format!("2026-10-25T09-18-05-096Z_{ID}.jsonl")),
        "{}\n",
    )
    .unwrap();
    assert_eq!(h.session_saved(&sid(ID)), Some(true));
    assert_eq!(h.session_saved(&sid(OTHER)), Some(false));
}

#[test]
fn a_session_folder_that_cannot_be_read_cannot_tell() {
    let dir = tempfile::tempdir().unwrap();
    let h = pi(dir.path());
    let sessions = config(dir.path()).sessions_dir();
    std::fs::create_dir_all(&sessions).unwrap();
    std::fs::write(
        sessions.join(format!("2026-10-25T09-18-05-096Z_{ID}.jsonl")),
        "{}\n",
    )
    .unwrap();
    std::fs::set_permissions(&sessions, std::fs::Permissions::from_mode(0o000)).unwrap();
    let saved = h.session_saved(&sid(ID));
    std::fs::set_permissions(&sessions, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(saved, None);
}
