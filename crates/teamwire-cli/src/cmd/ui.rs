//! Lifecycle commands share one lock per home, including both halves of restart.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use teamwire_core::Command;

use super::shared::{REFUSED, fail, home_or_refuse, refuse_member, say};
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
    let _lock = match wiring
        .platform
        .lock_file(&home.join("ui.lock"), Duration::from_secs(30))
    {
        Ok(lock) => lock,
        Err(e) => return fail("ui", &e.to_string(), REFUSED),
    };
    let ui = std::env::var_os("TEAMWIRE_UI_DIR").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui"),
        PathBuf::from,
    );
    let (action, options) = match action {
        UiCommand::Start(opts) => ("start", Some(opts)),
        UiCommand::Stop => ("stop", None),
        UiCommand::Restart(opts) => ("restart", Some(opts)),
    };
    let bin = match std::env::current_exe() {
        Ok(bin) => bin,
        Err(e) => return fail("ui", &e.to_string(), REFUSED),
    };
    let ui = match std::path::absolute(ui) {
        Ok(ui) => ui,
        Err(e) => return fail("ui", &e.to_string(), REFUSED),
    };
    let (Some(home), Some(ui), Some(bin)) = (home.to_str(), ui.to_str(), bin.to_str()) else {
        return fail("ui", "Bun needs UTF-8 paths", REFUSED);
    };
    let mut cmd = Command::new("bun")
        .cwd(home)
        .args(["--no-env-file", "--no-install", "-e", MANAGER, action])
        .args([home, ui, bin]);
    if let Some(port) = options.and_then(|opts| opts.port) {
        cmd = cmd.arg(port.to_string());
    }
    match wiring.platform.run(&cmd, Duration::from_secs(30)) {
        Ok(out) if out.success() => {
            say(&String::from_utf8_lossy(&out.stdout));
            ExitCode::SUCCESS
        }
        Ok(out) if out.timed_out => fail("ui", "dashboard controller timed out", REFUSED),
        Ok(out) => fail("ui", String::from_utf8_lossy(&out.stderr).trim(), REFUSED),
        Err(e) => fail(
            "ui",
            &format!("cannot run the dashboard controller (Bun required): {e}"),
            REFUSED,
        ),
    }
}
