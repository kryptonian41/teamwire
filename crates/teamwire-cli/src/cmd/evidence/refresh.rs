//! `teamwire evidence refresh`: write a team spec and six briefs that
//! refresh the user's evidence with a teamwire team, in the shape of the
//! team that refreshed teamwire's own copy (ADR 0068). It launches nothing;
//! the lead picks each member's model and launches.
//!
//! In a git folder, the members work on the user's folder itself. In a
//! folder without git, they work on a copy at
//! `<home>/evidence-work/<team>/repo/`, which `evidence apply` copies back.
//!
//! Never: overwrite a spec without `--force`, seed a work repository that
//! holds a team's commits, or change the user's folder beyond adding
//! `.worktrees/` to a git folder's `.gitignore`.

mod plan;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use teamwire_core::{Clock, Platform};

use super::COMMAND;
use super::git::{GIT_TIMEOUT, commit, git, git_state};
use super::store::{self, EvidenceSource};
use crate::EvidenceRefreshArgs;
use crate::USAGE;
use crate::cmd::shared::{REFUSED, fail, say};

/// The line `.gitignore` needs, so a worktree inside the folder is not a
/// change of the folder.
const WORKTREES: &str = ".worktrees/";

/// The folder a refresh works in, `<home>/evidence-work/<team>`.
pub(crate) fn work_dir(home: &Path, team: &str) -> PathBuf {
    home.join("evidence-work").join(team)
}

pub(super) fn run(
    platform: &dyn Platform,
    clock: &dyn Clock,
    home: &Path,
    args: &EvidenceRefreshArgs,
) -> ExitCode {
    let now = clock.now().as_datetime();
    let today = format!(
        "{:04}-{:02}-{:02}",
        now.year(),
        u8::from(now.month()),
        now.day()
    );
    let team = args
        .team
        .clone()
        .unwrap_or_else(|| format!("evref{:02}{:02}", u8::from(now.month()), now.day()));
    if let Err(e) = teamwire_core::TeamName::parse(&team) {
        return fail(COMMAND, &e.to_string(), USAGE);
    }
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| work_dir(home, &team).join("plan"));
    if let Err(why) = earlier_refresh(platform, &work_dir(home, &team), &team, args.force) {
        return fail(COMMAND, &why, REFUSED);
    }
    if out.join("wave1.json").exists() && !args.force {
        return fail(
            COMMAND,
            &format!(
                "{} already holds a spec; pass --force to write over it, or --out for another folder",
                out.display()
            ),
            REFUSED,
        );
    }
    match prepare(platform, home, &team, &today, &out) {
        Ok(text) => {
            say(&text);
            ExitCode::SUCCESS
        }
        Err(e) => fail(COMMAND, &e, REFUSED),
    }
}

/// Refuses when an earlier refresh of `team` left `work`, so a second run
/// never copies the user's older evidence over a team's work. `force`
/// lets the plan be written again, but a work repository that holds a
/// commit after its seed commit, on any branch, is never seeded again.
fn earlier_refresh(
    platform: &dyn Platform,
    work: &Path,
    team: &str,
    force: bool,
) -> Result<(), String> {
    if !work.exists() {
        return Ok(());
    }
    let repo = work.join("repo");
    if repo.exists() && !only_seeded(platform, &repo) {
        return Err(format!(
            "{} holds work of an earlier refresh of team {team}, commits after its seed \
             commit, and refresh never copies over it; run teamwire evidence apply --from {} \
             first, then remove {}, or pick another --team name",
            repo.display(),
            repo.display(),
            work.display()
        ));
    }
    if force {
        return Ok(());
    }
    Err(format!(
        "{} already exists from an earlier refresh of team {team}; pick another --team name, \
         remove the folder, or pass --force to write its plan again",
        work.display()
    ))
}

/// True when `repo` is a git repository whose every branch holds only the
/// seed commit `refresh` made. Anything else, a folder git cannot read
/// included, counts as work.
fn only_seeded(platform: &dyn Platform, repo: &Path) -> bool {
    platform
        .run(&git(repo, &["rev-list", "--all", "--count"]), GIT_TIMEOUT)
        .ok()
        .filter(teamwire_core::RunOutput::success)
        .is_some_and(|o| o.stdout_trimmed() == "1")
}

/// Reads the user's copy, makes the repository the members work on, and
/// writes the briefs and specs. Returns what to print.
fn prepare(
    platform: &dyn Platform,
    home: &Path,
    team: &str,
    today: &str,
    out: &Path,
) -> Result<String, String> {
    let EvidenceSource::User(file) = store::locate(home) else {
        return Err(format!(
            "you have no evidence at {}; run teamwire evidence pull or teamwire install first",
            store::user_file(home).display()
        ));
    };
    let bytes = std::fs::read(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let evidence = store::parse(&bytes, &file.display().to_string()).map_err(|e| e.to_string())?;
    let folder = store::folder(home);
    let mut lines = Vec::new();
    let (repo, seeded) = if git_state(platform, &folder).is_some() {
        if ignore_worktrees(platform, &folder)? {
            lines.push(format!(
                "added {WORKTREES} to {}/.gitignore and committed it",
                folder.display()
            ));
        }
        (folder.clone(), false)
    } else {
        let repo = work_dir(home, team).join("repo");
        seed(platform, &folder, &repo)?;
        lines.push(format!(
            "copied {} to {}, a git repository for the team",
            folder.display(),
            repo.display()
        ));
        (repo, true)
    };
    let base = current_branch(platform, &repo)?;
    let reports = home.join("teams").join(team).join("reports");
    let facts = plan::Facts {
        team,
        today,
        evidence: &evidence,
        repo: &repo,
        base: &base,
        briefs: out,
        reports: &reports,
    };
    let write = |name: &str, text: &str| -> Result<(), String> {
        let path = out.join(name);
        platform
            .write_atomic(&path, text.as_bytes())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    };
    platform
        .create_dir_all(out)
        .map_err(|e| format!("cannot make {}: {e}", out.display()))?;
    for (role, text) in plan::briefs(&facts) {
        write(&format!("{role}.md"), &text)?;
    }
    for (name, spec) in plan::specs(&facts) {
        write(name, &(crate::cmd::preset::pretty(&spec, 0) + "\n"))?;
    }
    let spec = |n: u8| out.join(format!("wave{n}.json")).display().to_string();
    lines.extend([
        format!(
            "wrote the team {team}'s specs and briefs to {}:",
            out.display()
        ),
        "  wave1.json: srcboards, srcmodels, srcthin (investigators)".to_owned(),
        "  wave2.json: evdata (implementer), once wave 1 is done".to_owned(),
        "  wave3.json: evrev (reviewer), once evdata is done".to_owned(),
        "  wave4.json: closer, once evrev is done".to_owned(),
        format!(
            "next: replace each {} (model, effort, setup), then run",
            plan::CHANGEME
        ),
        format!("  teamwire launch --dry-run --spec {}", spec(1)),
        format!("  teamwire launch --spec {}", spec(1)),
        format!(
            "  and each later wave with teamwire launch --add --spec {}",
            spec(2)
        ),
        format!(
            "after the closer: merge {}/evdata into {base} in {}",
            team,
            repo.display()
        ),
    ]);
    if seeded {
        lines.push(format!(
            "then: teamwire evidence apply --from {}",
            repo.display()
        ));
    }
    Ok(lines.join("\n") + "\n")
}

/// `git symbolic-ref --short HEAD` in `repo`.
fn current_branch(platform: &dyn Platform, repo: &Path) -> Result<String, String> {
    let out = platform
        .run(
            &git(repo, &["symbolic-ref", "--short", "HEAD"]),
            GIT_TIMEOUT,
        )
        .map_err(|e| format!("git did not run in {}: {e}", repo.display()))?;
    if !out.success() {
        return Err(format!(
            "{} is on no branch, so the implementer has no base: {}",
            repo.display(),
            out.failure_text()
        ));
    }
    Ok(out.stdout_trimmed())
}

/// Adds `.worktrees/` to the `.gitignore` of the git repository `folder`
/// when it is missing, and commits it. True when it changed the file.
fn ignore_worktrees(platform: &dyn Platform, folder: &Path) -> Result<bool, String> {
    if !ignore_file(platform, folder)? {
        return Ok(false);
    }
    commit(
        platform,
        folder,
        &[".gitignore"],
        "evidence: ignore the refresh team's worktrees",
    )?;
    Ok(true)
}

/// Copies the user's folder to `repo`, makes `repo` a git repository that
/// ignores `.worktrees/`, and commits what was copied. A `.git` and a
/// `.worktrees` folder are not copied. A file already in `repo` is
/// overwritten, so a second refresh starts from the user's newest copy.
fn seed(platform: &dyn Platform, folder: &Path, repo: &Path) -> Result<(), String> {
    let mut names = Vec::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let dir = folder.join(&rel);
        let entries =
            std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
            let name = entry.file_name();
            if name == ".git" || name == ".worktrees" {
                continue;
            }
            let rel = rel.join(&name);
            let from = entry.path();
            let to = repo.join(&rel);
            if from.is_dir() {
                platform
                    .create_dir_all(&to)
                    .map_err(|e| format!("cannot make {}: {e}", to.display()))?;
                todo.push(rel);
                continue;
            }
            let bytes =
                std::fs::read(&from).map_err(|e| format!("cannot read {}: {e}", from.display()))?;
            if let Some(parent) = to.parent() {
                platform
                    .create_dir_all(parent)
                    .map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
            }
            platform
                .write_atomic(&to, &bytes)
                .map_err(|e| format!("cannot write {}: {e}", to.display()))?;
            names.push(rel.display().to_string());
        }
    }
    if git_state(platform, repo).is_none() {
        let init = git(repo, &["-c", "init.defaultBranch=main", "init", "-q"]);
        let out = platform
            .run(&init, GIT_TIMEOUT)
            .map_err(|e| format!("git did not run in {}: {e}", repo.display()))?;
        if !out.success() {
            return Err(format!(
                "git init failed in {}: {}",
                repo.display(),
                out.failure_text()
            ));
        }
    }
    ignore_file(platform, repo)?;
    names.push(".gitignore".to_owned());
    let paths: Vec<&str> = names.iter().map(String::as_str).collect();
    commit(
        platform,
        repo,
        &paths,
        &format!("evidence: copy of {}", folder.display()),
    )?;
    Ok(())
}

/// Adds `.worktrees/` to `repo`'s `.gitignore` when it is missing, without
/// a commit. True when it changed the file.
fn ignore_file(platform: &dyn Platform, repo: &Path) -> Result<bool, String> {
    let path = repo.join(".gitignore");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    if old.lines().any(|line| line.trim() == WORKTREES) {
        return Ok(false);
    }
    let sep = if old.is_empty() || old.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    platform
        .write_atomic(&path, format!("{old}{sep}{WORKTREES}\n").as_bytes())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(true)
}
