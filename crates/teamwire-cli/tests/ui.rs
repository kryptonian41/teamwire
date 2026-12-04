//! `teamwire ui` through the real binary, the embedded controller and the
//! real dashboard server, in a scratch home. Startup is held back by
//! holding the user-key lock, which the server waits on while actions are
//! on, so each race below happens in the same order on every run.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "these tests run the real teamwire binary, Bun and kill"
)]

use std::fs::{File, OpenOptions};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use teamwire_fakes::TestHome;

fn ui_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui")
}

fn teamwire(home: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_teamwire"));
    cmd.args(["--home"])
        .arg(home)
        .args(args)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("TEAMWIRE_UI_DIR", ui_dir())
        .env("TW_UI_ACTIONS", "1")
        .stdin(Stdio::null());
    cmd
}

fn run(home: &Path, args: &[&str]) -> Output {
    teamwire(home, args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).trim().to_owned()
}

fn free_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port().to_string()
}

fn serving(port: &str) -> bool {
    TcpStream::connect(format!("127.0.0.1:{port}")).is_ok()
}

/// Holds `<home>/locks/user-key.lock`, so a dashboard with actions on
/// waits in startup until the returned file drops.
fn hold_user_key(home: &Path) -> File {
    std::fs::create_dir_all(home.join("locks")).unwrap();
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(home.join("locks/user-key.lock"))
        .unwrap();
    file.lock().unwrap();
    file
}

fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(20));
    }
}

/// Starts `ui start --port <port>` and returns once the controller has
/// launched the server, which is still waiting for the user key.
fn start_held(home: &Path, port: &str) -> Child {
    let start = teamwire(home, &["ui", "start", "--port", port])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let log = home.join("ui-daemon/server.log");
    wait_for("the controller to launch the server", || log.exists());
    start
}

/// Stops whatever a failed test left running in its scratch home.
struct StopOnDrop<'a>(&'a Path);

impl Drop for StopOnDrop<'_> {
    fn drop(&mut self) {
        drop(run(self.0, &["ui", "stop"]));
    }
}

/// Runs `ui stop` while startup is still held, then lets startup go on.
fn stop_while_starting(home: &Path, key: File) -> Output {
    let stop = teamwire(home, &["ui", "stop"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Let the stop look for a dashboard before the held start can finish.
    thread::sleep(Duration::from_secs(1));
    drop(key);
    stop.wait_with_output().unwrap()
}

fn assert_stopped_for_good(home: &Path, port: &str, stop: &Output) {
    assert!(stop.status.success(), "{}", text(&stop.stderr));
    assert_eq!(text(&stop.stdout), "Dashboard stopped.");
    assert!(!serving(port), "a dashboard is still serving after stop");
    let again = run(home, &["ui", "stop"]);
    assert_eq!(text(&again.stdout), "Dashboard is not running.");
    assert!(!serving(port), "a late start brought a dashboard up");
}

#[test]
fn ui_a_stop_after_an_interrupted_start_stops_the_dashboard_that_start_launched() {
    let home = TestHome::new().unwrap();
    let home = home.path();
    let _cleanup = StopOnDrop(home);
    let key = hold_user_key(home);
    let port = free_port();
    let mut start = start_held(home, &port);
    // Ctrl-C reaches the CLI's process group, never the controller's.
    start.kill().unwrap();
    start.wait().unwrap();

    let stop = stop_while_starting(home, key);
    assert_stopped_for_good(home, &port, &stop);
}

#[test]
fn ui_a_stop_after_the_controller_is_killed_stops_the_dashboard_it_launched() {
    let home = TestHome::new().unwrap();
    let home = home.path();
    let _cleanup = StopOnDrop(home);
    let key = hold_user_key(home);
    let port = free_port();
    let start = start_held(home, &port);
    // The CLI's timeout kills the controller's whole process group; do the same.
    let children = Command::new("pgrep")
        .args(["-P", &start.id().to_string()])
        .output()
        .unwrap();
    let controller = text(&children.stdout);
    assert!(!controller.is_empty(), "the CLI started no controller");
    let killed = Command::new("kill")
        .args(["-KILL", "--", &format!("-{controller}")])
        .status()
        .unwrap();
    assert!(killed.success());
    let failed = start.wait_with_output().unwrap();
    assert_eq!(
        failed.status.code(),
        Some(2),
        "a killed controller may have changed things"
    );

    let stop = stop_while_starting(home, key);
    assert_stopped_for_good(home, &port, &stop);
}

#[test]
fn stop_needs_no_ui_checkout_even_when_the_override_is_empty_or_missing() {
    let home = TestHome::new().unwrap();
    let home = home.path();
    let _cleanup = StopOnDrop(home);
    let port = free_port();
    let start = teamwire(home, &["ui", "start", "--port", &port])
        .env("TW_UI_ACTIONS", "0")
        .output()
        .unwrap();
    assert!(start.status.success(), "{}", text(&start.stderr));

    let missing = home.join("no-such-ui");
    let stop = teamwire(home, &["ui", "stop"])
        .env("TEAMWIRE_UI_DIR", "")
        .output()
        .unwrap();
    assert!(stop.status.success(), "{}", text(&stop.stderr));
    assert_eq!(text(&stop.stdout), "Dashboard stopped.");
    assert!(!serving(&port));
    let again = teamwire(home, &["ui", "stop"])
        .env("TEAMWIRE_UI_DIR", &missing)
        .output()
        .unwrap();
    assert_eq!(text(&again.stdout), "Dashboard is not running.");
}

/// A directory holding a `bun` that records each call and exits with
/// `FAKE_BUN_EXIT`, for the parts the CLI decides by itself.
fn fake_bun(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let bin = dir.join("fake-bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = bin.join("bun");
    std::fs::write(
        &script,
        "#!/bin/sh\necho called >> \"$FAKE_BUN_LOG\"\necho \"fake controller says no\" >&2\nexit \"${FAKE_BUN_EXIT:-0}\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

fn with_fake_bun(home: &Path, args: &[&str], exit: &str) -> Output {
    let bin = fake_bun(home);
    teamwire(home, args)
        .env("PATH", bin)
        .env("FAKE_BUN_LOG", home.join("bun.log"))
        .env("FAKE_BUN_EXIT", exit)
        .output()
        .unwrap()
}

#[test]
fn a_member_is_refused_every_ui_action_before_anything_runs() {
    for (args, var) in [
        (&["ui", "start"][..], "TEAMWIRE_ROLE"),
        (&["ui", "stop"][..], "TEAMWIRE_TEAM"),
        (&["ui", "restart", "--port", "8181"][..], "TEAMWIRE_TOKEN"),
        (&["ui", "start"][..], "TEAMWIRE_TOKEN_FILE"),
    ] {
        let home = TestHome::new().unwrap();
        let home = home.path();
        let bin = fake_bun(home);
        // The token file counts only when it holds a token.
        let token_file = home.join("member-token");
        std::fs::write(&token_file, "tok\n").unwrap();
        let value = if var == "TEAMWIRE_TOKEN_FILE" {
            token_file.into_os_string()
        } else {
            "x".into()
        };
        let out = teamwire(home, args)
            .env("PATH", bin)
            .env("FAKE_BUN_LOG", home.join("bun.log"))
            .env(var, value)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?} with {var}");
        assert!(text(&out.stderr).contains("refused.identity"), "{args:?}");
        assert!(
            !home.join("bun.log").exists(),
            "{args:?} ran the controller"
        );
        assert!(!home.join("ui.lock").exists(), "{args:?} took the lock");
        assert!(
            !home.join("ui-daemon").exists(),
            "{args:?} made the daemon folder"
        );
    }
}

#[test]
fn ui_the_controller_exit_decides_between_refused_and_partial() {
    for (exit, expected) in [("0", 0), ("1", 1), ("2", 2), ("3", 2)] {
        let home = TestHome::new().unwrap();
        let out = with_fake_bun(home.path(), &["ui", "restart"], exit);
        assert_eq!(out.status.code(), Some(expected), "controller exit {exit}");
        assert!(home.path().join("bun.log").exists());
        if expected != 0 {
            assert!(text(&out.stderr).contains("fake controller says no"));
        }
    }
}
