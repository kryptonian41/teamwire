//! The pi lead package (ADR 0030): its files, whether pi lists it, and the
//! plan and order of `pi install` and `pi remove`.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "the test's helpers build fixtures from literals and index JSON they just read"
)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test writes pi's settings and the package files as pi and install would"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};
use teamwire_core::RunOutput;
use teamwire_fakes::FakePlatform;
use teamwire_harness_pi::lead_setup::{Change, LeadCommand, LeadStatus, package_dir};
use teamwire_harness_pi::{Pi, PiConfig};

const SHARED: &str = "---\nname: teamwire\ndescription: d\n---\n\n# Body\n";

struct Bed {
    tmp: tempfile::TempDir,
    platform: Arc<FakePlatform>,
}

impl Bed {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("agent")).unwrap();
        std::fs::create_dir_all(tmp.path().join("home")).unwrap();
        Self {
            tmp,
            platform: Arc::new(FakePlatform::new()),
        }
    }

    fn agent(&self) -> PathBuf {
        self.tmp.path().join("agent")
    }

    fn home(&self) -> PathBuf {
        self.tmp.path().join("home")
    }

    fn pi(&self) -> Pi {
        Pi::new(
            Arc::clone(&self.platform) as Arc<dyn teamwire_core::Platform>,
            PiConfig {
                agent_dir: self.agent(),
                pi_bin: "pi".into(),
                exclude_providers: Vec::new(),
            },
        )
    }

    /// pi's settings with these package sources.
    fn packages(&self, sources: &[Value]) {
        std::fs::write(
            self.agent().join("settings.json"),
            json!({ "packages": sources, "defaultModel": "m" }).to_string(),
        )
        .unwrap();
    }

    /// The `pi` argv of each run, without the program.
    fn pi_runs(&self) -> Vec<Vec<String>> {
        self.platform
            .runs()
            .into_iter()
            .map(|(cmd, _)| cmd.args)
            .collect()
    }

    /// The extension text `install` writes, read the way pi reads it.
    fn extension(&self) -> String {
        let files = self.pi().package_files(&want(), SHARED).unwrap();
        file(&files, "extensions/teamwire-lead.ts").to_owned()
    }

    fn write_files(&self) {
        let changes = self
            .pi()
            .plan_install(&want(), SHARED, &self.home())
            .unwrap();
        let writes: Vec<_> = changes
            .into_iter()
            .filter(|c| matches!(c, Change::WritePackage { .. }))
            .collect();
        self.pi().apply_lead_setup(&writes).unwrap();
    }
}

fn want() -> LeadCommand {
    LeadCommand {
        bin: PathBuf::from("/opt/bin/teamwire"),
        home: Some(PathBuf::from("/scratch tw/")),
    }
}

fn file<'a>(files: &'a [(PathBuf, String)], path: &str) -> &'a str {
    files
        .iter()
        .find(|(p, _)| p == Path::new(path))
        .map(|(_, text)| text.as_str())
        .unwrap()
}

#[test]
fn the_package_holds_the_extension_the_skills_and_a_manifest() {
    let bed = Bed::new();
    let files = bed.pi().package_files(&want(), SHARED).unwrap();
    let paths: Vec<_> = files.iter().map(|(p, _)| p.display().to_string()).collect();
    assert_eq!(
        paths,
        [
            "package.json",
            "extensions/teamwire-lead.ts",
            "skills/teamwire/SKILL.md",
            "skills/teamwire/reference.md",
            "skills/teamwire/recovery.md",
            "skills/teamwire/sets.md",
            "skills/teamwire/speckit.md",
            "skills/promptwire/SKILL.md",
            "skills/teamwire-evidence-refresh/SKILL.md",
            "skills/teamwire-manager/SKILL.md",
        ]
    );
    let manifest: Value = serde_json::from_str(file(&files, "package.json")).unwrap();
    assert_eq!(
        manifest["pi"]["extensions"],
        json!(["./extensions/teamwire-lead.ts"])
    );
    let extension = file(&files, "extensions/teamwire-lead.ts");
    assert!(
        extension.contains(r#""bin":"/opt/bin/teamwire""#),
        "{extension}"
    );
    assert!(
        extension.contains(r#""homeArgs":["--home","/scratch tw"]"#),
        "{extension}"
    );
    let state_dir = bed.agent().join("sessions/teamwire");
    assert!(extension.contains(&format!(r#""stateDir":"{}""#, state_dir.display())));
    let skill = file(&files, "skills/teamwire/SKILL.md");
    assert!(
        skill.starts_with("---\nname: teamwire\ndescription: d\n---\n\n## You are leading from pi")
    );
    assert!(skill.find("teamwire_watch").unwrap() < skill.find("# Body").unwrap());
}

#[test]
fn a_watch_line_is_steered_so_it_waits_only_for_the_turns_tool_calls() {
    let bed = Bed::new();
    let extension = bed.extension();
    // One `sendMessage` call carries every watch line and the extension's own
    // "the watch stopped" line, so one mode decides when all of them arrive.
    assert_eq!(
        extension.matches("pi.sendMessage(").count(),
        1,
        "{extension}"
    );
    assert!(
        extension.contains(r#"{ triggerTurn: true, deliverAs: "steer" }"#),
        "{extension}"
    );
    // A follow-up reaches the model only when the lead's whole run stops.
    assert!(!extension.contains("followUp"), "{extension}");
    // An idle lead needs the turn, or the line sits unread until it acts.
    assert!(extension.contains("triggerTurn: true"), "{extension}");
}

#[test]
fn a_fresh_install_writes_the_files_then_adds_the_package() {
    let bed = Bed::new();
    let dir = package_dir(&bed.home());
    let changes = bed.pi().plan_install(&want(), SHARED, &bed.home()).unwrap();
    assert!(matches!(&changes[0], Change::WritePackage { dir: d, .. } if *d == dir));
    assert_eq!(changes[1], Change::AddPackage(dir.clone()));
    assert_eq!(changes.len(), 2);
    // The plan ran `pi --version` and nothing else.
    assert_eq!(bed.pi_runs(), [vec!["--version".to_owned()]]);

    bed.pi().apply_lead_setup(&changes).unwrap();
    assert!(dir.join("extensions/teamwire-lead.ts").is_file());
    let runs = bed.platform.runs();
    let (install, _) = runs.last().unwrap();
    assert_eq!(install.args, ["install", &dir.display().to_string()]);
    let env: Vec<_> = install
        .env
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert!(env.contains(&("PI_CODING_AGENT_DIR", &*bed.agent().display().to_string())));
    assert!(env.contains(&("PI_OFFLINE", "1")));
}

#[test]
fn a_listed_package_with_current_files_needs_no_change_and_no_pi() {
    let bed = Bed::new();
    bed.write_files();
    // pi keeps a local path relative to its settings folder.
    bed.packages(&[json!("../home/pi-package"), json!("npm:other")]);
    let before = bed.pi_runs().len();
    let changes = bed.pi().plan_install(&want(), SHARED, &bed.home()).unwrap();
    assert_eq!(changes, []);
    assert_eq!(bed.pi_runs().len(), before, "no `pi` run");
    assert_eq!(
        bed.pi()
            .package_status(&want(), SHARED, &bed.home(), true)
            .unwrap(),
        LeadStatus::Current
    );
}

#[test]
fn the_status_is_missing_stale_or_current() {
    let bed = Bed::new();
    let status = |compare| {
        bed.pi()
            .package_status(&want(), SHARED, &bed.home(), compare)
            .unwrap()
    };
    assert_eq!(status(true), LeadStatus::Missing);
    // Listed in object form, files not written yet.
    let dir = package_dir(&bed.home());
    bed.packages(&[json!({ "source": dir.display().to_string() })]);
    assert!(matches!(status(true), LeadStatus::Stale(p) if p[0].contains("not this binary's")));
    assert!(matches!(status(false), LeadStatus::Stale(p) if p[0].contains("missing")));
    bed.write_files();
    assert_eq!(status(true), LeadStatus::Current);
    // Another binary's files: only a build skips the comparison.
    let other = LeadCommand {
        bin: PathBuf::from("/new/teamwire"),
        home: None,
    };
    let other_status = bed
        .pi()
        .package_status(&other, SHARED, &bed.home(), true)
        .unwrap();
    assert!(matches!(other_status, LeadStatus::Stale(_)));
    assert_eq!(
        bed.pi()
            .package_status(&other, SHARED, &bed.home(), false)
            .unwrap(),
        LeadStatus::Current
    );
}

#[test]
fn changed_files_are_written_again_without_a_second_pi_install() {
    let bed = Bed::new();
    bed.write_files();
    bed.packages(&[json!(package_dir(&bed.home()).display().to_string())]);
    let other = LeadCommand {
        bin: PathBuf::from("/new/teamwire"),
        home: None,
    };
    let changes = bed.pi().plan_install(&other, SHARED, &bed.home()).unwrap();
    assert_eq!(changes.len(), 1);
    assert!(matches!(changes[0], Change::WritePackage { .. }));
}

#[test]
fn a_pi_that_cannot_run_is_refused_before_anything_is_written() {
    let bed = Bed::new();
    bed.platform.queue_run(Ok(RunOutput {
        exit_code: 127,
        stdout: Vec::new(),
        stderr: b"pi: command not found".to_vec(),
        timed_out: false,
    }));
    let e = bed
        .pi()
        .plan_install(&want(), SHARED, &bed.home())
        .unwrap_err();
    assert!(e.to_string().contains("cannot run `pi`"), "{e}");
    assert!(!package_dir(&bed.home()).exists());
}

#[test]
fn unreadable_settings_are_a_refusal_that_names_the_file() {
    let bed = Bed::new();
    std::fs::write(bed.agent().join("settings.json"), "{ not json").unwrap();
    let e = bed
        .pi()
        .plan_install(&want(), SHARED, &bed.home())
        .unwrap_err();
    assert!(e.to_string().contains("settings.json"), "{e}");
}

#[test]
fn uninstall_removes_the_package_then_its_files() {
    let bed = Bed::new();
    bed.write_files();
    let dir = package_dir(&bed.home());
    bed.packages(&[json!(dir.display().to_string())]);
    let changes = bed.pi().plan_uninstall(&bed.home()).unwrap();
    assert_eq!(
        changes,
        [
            Change::RemovePackage(dir.clone()),
            Change::RemovePackageFiles(dir.clone())
        ]
    );
    bed.pi().apply_lead_setup(&changes).unwrap();
    assert!(!dir.exists());
    let runs = bed.pi_runs();
    assert_eq!(
        runs.last().unwrap(),
        &["remove", &dir.display().to_string()]
    );
}

#[test]
fn uninstall_with_nothing_installed_plans_nothing() {
    let bed = Bed::new();
    assert_eq!(bed.pi().plan_uninstall(&bed.home()).unwrap(), []);
}

#[test]
fn apply_stops_at_the_first_failure_and_names_what_was_done() {
    let bed = Bed::new();
    let dir = package_dir(&bed.home());
    bed.platform.queue_run(Ok(RunOutput {
        exit_code: 1,
        stdout: Vec::new(),
        stderr: b"no such package".to_vec(),
        timed_out: false,
    }));
    let changes = [
        Change::AddPackage(dir.clone()),
        Change::RemovePackageFiles(dir.clone()),
    ];
    let e = bed.pi().apply_lead_setup(&changes).unwrap_err();
    assert_eq!(e.failed, Change::AddPackage(dir));
    assert!(e.done.is_empty());
    assert!(e.to_string().contains("no such package"), "{e}");
}

#[test]
fn the_pi_skill_names_amend() {
    let bed = Bed::new();
    let shared = include_str!("../../../examples/skills/teamwire/SKILL.md");
    let files = bed.pi().package_files(&want(), shared).unwrap();
    let skill = file(&files, "skills/teamwire/SKILL.md");
    assert!(skill.contains("teamwire amend"), "{skill}");
}

#[test]
fn the_pi_skill_names_dialog_answer() {
    let bed = Bed::new();
    let shared = include_str!("../../../examples/skills/teamwire/SKILL.md");
    let files = bed.pi().package_files(&want(), shared).unwrap();
    let skill = file(&files, "skills/teamwire/SKILL.md");
    assert!(skill.contains("teamwire dialog answer"), "{skill}");
}

/// Every file beside the shared `SKILL.md` in `examples/skills/teamwire/`
/// reaches the pi package with its text unchanged, and a package that lacks
/// one of them is stale.
#[test]
fn every_file_beside_the_skill_is_in_the_package_and_a_missing_one_is_stale() {
    let bed = Bed::new();
    let files = bed.pi().package_files(&want(), SHARED).unwrap();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/skills/teamwire");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if !std::path::Path::new(&name)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
            || name == "SKILL.md"
        {
            continue;
        }
        let text = std::fs::read_to_string(dir.join(&name)).unwrap();
        let path = format!("skills/teamwire/{name}");
        let packaged = files
            .iter()
            .find(|(p, _)| p == Path::new(&path))
            .map(|(_, t)| t.as_str());
        assert_eq!(packaged, Some(text.as_str()), "{path}");
        names.push(name);
    }
    assert!(names.len() >= 4, "only {names:?} beside the skill");

    let pkg = package_dir(&bed.home());
    for (path, text) in &files {
        std::fs::create_dir_all(pkg.join(path).parent().unwrap()).unwrap();
        std::fs::write(pkg.join(path), text).unwrap();
    }
    bed.packages(&[json!(pkg.display().to_string())]);
    let status = |bed: &Bed| {
        bed.pi()
            .package_status(&want(), SHARED, &bed.home(), true)
            .unwrap()
    };
    assert_eq!(status(&bed), LeadStatus::Current);
    for name in &names {
        let path = pkg.join("skills/teamwire").join(name);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(
            matches!(status(&bed), LeadStatus::Stale(_)),
            "a package without {name} is not stale"
        );
        std::fs::write(&path, text).unwrap();
    }
}

/// The evidence-refresh skill ships from the one shared source. pi lists the
/// skills of every package together, so the pi copy's name says it is
/// teamwire's: `/skill:teamwire-evidence-refresh`. Only the name line
/// differs, and a missing or edited copy makes the package stale.
#[test]
fn the_evidence_refresh_skill_ships_under_a_teamwire_name_and_is_checked() {
    let bed = Bed::new();
    let files = bed.pi().package_files(&want(), SHARED).unwrap();
    let source = include_str!("../../../examples/skills/evidence-refresh/SKILL.md");
    let packaged = file(&files, "skills/teamwire-evidence-refresh/SKILL.md");
    assert_eq!(
        packaged.strip_prefix("---\nname: teamwire-evidence-refresh\n"),
        source.strip_prefix("---\nname: evidence-refresh\n"),
        "{packaged}"
    );
    assert!(
        packaged
            .strip_prefix("---\nname: teamwire-evidence-refresh\n")
            .is_some()
    );
    assert!(
        !files
            .iter()
            .any(|(p, _)| p.starts_with("skills/evidence-refresh"))
    );

    let pkg = package_dir(&bed.home());
    for (path, text) in &files {
        std::fs::create_dir_all(pkg.join(path).parent().unwrap()).unwrap();
        std::fs::write(pkg.join(path), text).unwrap();
    }
    bed.packages(&[json!(pkg.display().to_string())]);
    let status = |bed: &Bed| {
        bed.pi()
            .package_status(&want(), SHARED, &bed.home(), true)
            .unwrap()
    };
    assert_eq!(status(&bed), LeadStatus::Current);
    let installed = pkg.join("skills/teamwire-evidence-refresh/SKILL.md");
    std::fs::write(&installed, source).unwrap();
    assert!(
        matches!(status(&bed), LeadStatus::Stale(_)),
        "a copy under the shared name is not stale"
    );
    std::fs::remove_file(&installed).unwrap();
    assert!(
        matches!(status(&bed), LeadStatus::Stale(_)),
        "a package without the evidence-refresh skill is not stale"
    );
}

/// The manager skill ships from the one shared source, under a name that says
/// it is teamwire's: `/skill:teamwire-manager`. A package without it is stale.
#[test]
fn the_manager_skill_ships_under_a_teamwire_name_and_is_checked() {
    let bed = Bed::new();
    let files = bed.pi().package_files(&want(), SHARED).unwrap();
    let source = include_str!("../../../examples/skills/manager/SKILL.md");
    let body = source.strip_prefix("---\nname: manager\n").unwrap();
    assert_eq!(
        file(&files, "skills/teamwire-manager/SKILL.md")
            .strip_prefix("---\nname: teamwire-manager\n"),
        Some(body)
    );
    assert!(!files.iter().any(|(p, _)| p.starts_with("skills/manager")));

    let pkg = package_dir(&bed.home());
    for (path, text) in &files {
        std::fs::create_dir_all(pkg.join(path).parent().unwrap()).unwrap();
        std::fs::write(pkg.join(path), text).unwrap();
    }
    bed.packages(&[json!(pkg.display().to_string())]);
    let status = |bed: &Bed| {
        bed.pi()
            .package_status(&want(), SHARED, &bed.home(), true)
            .unwrap()
    };
    assert_eq!(status(&bed), LeadStatus::Current);
    std::fs::remove_file(pkg.join("skills/teamwire-manager/SKILL.md")).unwrap();
    assert!(
        matches!(status(&bed), LeadStatus::Stale(_)),
        "a package without the manager skill is not stale"
    );
}
