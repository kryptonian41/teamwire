//! Lifecycle commands share one lock per home, including both halves of restart.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use teamwire_core::Command;

use super::shared::{PARTIAL, REFUSED, fail, home_or_refuse, refuse_member, say};
use crate::Global;
use crate::args::UiCommand;
use crate::wiring::Wiring;

// Embed the controller so stop still works if the UI checkout has moved.
const MANAGER: &str = include_str!("../../../../ui/src/server/daemon-manager.ts");

pub(crate) fn run(action: &UiCommand, global: &Global, wiring: &Wiring) -> ExitCode {
    if let Some(code) = refuse_member("ui") {
        return code;
    }
    let home = match home_or_refuse("ui", global) {
        Ok(home) => home,
        Err(code) => return code,
    };
    let lock = match wiring
        .platform
        .lock_file(&home.join("ui.lock"), Duration::from_secs(30))
    {
        Ok(lock) => lock,
        Err(e) => return fail("ui", &e.to_string(), REFUSED),
    };
    let (action, options) = match action {
        UiCommand::Start(opts) => ("start", Some(opts)),
        UiCommand::Stop => ("stop", None),
        UiCommand::Restart(opts) => ("restart", Some(opts)),
    };
    let bin = match std::env::current_exe() {
        Ok(bin) => bin,
        Err(e) => return fail("ui", &e.to_string(), REFUSED),
    };
    let (Some(home), Some(bin)) = (home.to_str(), bin.to_str()) else {
        return fail("ui", "Bun needs UTF-8 paths", REFUSED);
    };
    let mut cmd = Command::new("bun")
        .cwd(home)
        .args(["--no-env-file", "--no-install", "-e", MANAGER, action])
        .args([home, bin]);
    // Only a new server needs the checkout, so stop works without one.
    if let Some(opts) = options {
        let ui = match ui_dir() {
            Ok(ui) => ui,
            Err(e) => return fail("ui", &e.to_string(), REFUSED),
        };
        let Some(ui) = ui.to_str() else {
            return fail("ui", "Bun needs UTF-8 paths", REFUSED);
        };
        cmd = cmd.arg(ui);
        if let Some(port) = opts.port {
            cmd = cmd.arg(port.to_string());
        }
    }
    // The controller and the server it launches inherit the lock, so the
    // lock stays held until a launched server is ready or gone, even if
    // this process is interrupted or the controller is killed.
    match wiring
        .platform
        .run_sharing_lock(&cmd, Duration::from_secs(30), &lock)
    {
        Ok(out) if out.success() => {
            say(&String::from_utf8_lossy(&out.stdout));
            ExitCode::SUCCESS
        }
        Ok(out) if out.timed_out => fail(
            "ui",
            "dashboard controller timed out; a dashboard may still be starting or stopping",
            PARTIAL,
        ),
        // The controller exits 1 only when nothing changed, and 2 when the
        // old dashboard may be gone. It says which in its message.
        Ok(out) if out.exit_code == 1 => {
            fail("ui", String::from_utf8_lossy(&out.stderr).trim(), REFUSED)
        }
        Ok(out) if out.exit_code == 2 => {
            fail("ui", String::from_utf8_lossy(&out.stderr).trim(), PARTIAL)
        }
        Ok(out) => fail(
            "ui",
            &format!(
                "dashboard controller failed (exit {}); the dashboard may have changed: {}",
                out.exit_code,
                String::from_utf8_lossy(&out.stderr).trim()
            ),
            PARTIAL,
        ),
        Err(e) => fail(
            "ui",
            &format!("cannot run the dashboard controller (Bun required): {e}"),
            REFUSED,
        ),
    }
}

/// `TEAMWIRE_UI_DIR`, else the `ui/` folder of the checkout this binary was
/// built from, made absolute.
fn ui_dir() -> std::io::Result<PathBuf> {
    let ui = std::env::var_os("TEAMWIRE_UI_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui"),
        PathBuf::from,
    );
    std::path::absolute(ui)
}
