//! Select only a pane whose current occupant matches the recorded session.

use std::process::ExitCode;
use std::time::Duration;

use teamwire_core::{Command, Platform, Role, TeamName, TeamState};
use teamwire_store::{Ctx, Party};

use super::shared::{REFUSED, fail, refuse_member, say, with_read_ctx};
use crate::wiring::Wiring;
use crate::{Global, USAGE};

pub(crate) fn run(
    team: &str,
    role: &str,
    foreground: bool,
    global: &Global,
    wiring: &Wiring,
) -> ExitCode {
    if let Some(code) = refuse_member("focus") {
        return code;
    }
    let team = match TeamName::parse(team) {
        Ok(name) => name,
        Err(e) => return fail("focus", &e.to_string(), USAGE),
    };
    let party = match role {
        "lead" => Party::Lead,
        _ => match Role::parse(role) {
            Ok(role) => Party::Member(role),
            Err(e) => return fail("focus", &e.to_string(), USAGE),
        },
    };
    match with_read_ctx(global, wiring, &team, |ctx| select(ctx, &party)) {
        Err(code) => return code,
        Ok(Err(e)) => return fail("focus", &e.to_string(), REFUSED),
        Ok(Ok(())) => {}
    }
    if foreground
        && cfg!(target_os = "macos")
        && !activate(
            wiring.platform.as_ref(),
            std::env::var("__CFBundleIdentifier")
                .as_deref()
                .unwrap_or_default(),
        )
    {
        say("Pane selected. Switch to your terminal to see it.");
    } else {
        say(&format!("Selected {team}/{role}."));
    }
    ExitCode::SUCCESS
}

fn select(ctx: &Ctx<'_>, party: &Party) -> Result<(), Box<dyn std::error::Error>> {
    let state = ctx
        .store
        .read(|tx| tx.team().map(|row| row.map(|t| t.state)))?;
    if state != Some(TeamState::Open) {
        return Err("team is not open".into());
    }
    let place = teamwire_deliver::locate(ctx, party)?;
    ctx.registry
        .host(&place.host)?
        .focus(&place, Duration::from_secs(3))?;
    Ok(())
}

// The launching terminal, not a browser-supplied application or a team setting.
fn activate(platform: &dyn Platform, bundle: &str) -> bool {
    if !matches!(
        bundle,
        "com.mitchellh.ghostty"
            | "com.googlecode.iterm2"
            | "com.apple.Terminal"
            | "org.alacritty"
            | "net.kovidgoyal.kitty"
            | "com.github.wez.wezterm"
    ) {
        return false;
    }
    let cmd = Command::new("/usr/bin/open").args(["-b", bundle]);
    platform
        .run(&cmd, Duration::from_secs(2))
        .is_ok_and(|out| out.success())
}

#[cfg(test)]
mod tests {
    use super::*;
    use teamwire_fakes::FakePlatform;

    #[test]
    fn activation_only_opens_a_known_terminal() {
        let platform = FakePlatform::new();
        assert!(!activate(&platform, "com.apple.Safari"));
        assert!(platform.runs().is_empty());
        platform.queue_run(Ok(teamwire_core::RunOutput {
            exit_code: 0,
            timed_out: false,
            stdout: vec![],
            stderr: vec![],
        }));
        assert!(activate(&platform, "com.mitchellh.ghostty"));
        assert_eq!(
            platform.runs().first().unwrap().0.args,
            ["-b", "com.mitchellh.ghostty"]
        );
    }
}
