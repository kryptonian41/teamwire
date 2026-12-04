//! The lead skill states what counts as a sent reprompt and a finished
//! generation (ADR 0059). A lead that read a refused send as a receipt, then
//! closed the team with a bare `teamwire close`, archived a blocked
//! generation as a success. The skill is the lead's only copy of these
//! rules, for a Claude Code lead and a pi lead alike.

use std::path::Path;

fn example(path: &str) -> String {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(path),
    )
    .unwrap_or_else(|e| unreachable!("cannot read examples/{path}: {e}"));
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The part of `text` from the heading `from` to the next heading at the
/// same depth.
fn section(text: &str, from: &str) -> String {
    let start = text
        .find(from)
        .unwrap_or_else(|| unreachable!("no section {from}"));
    let depth = from.split(' ').next().unwrap_or_default();
    let rest = &text[start + from.len()..];
    let end = rest.find(&format!(" {depth} ")).unwrap_or(rest.len());
    rest[..end].to_owned()
}

#[test]
fn the_messages_section_says_what_a_receipt_is_and_what_a_long_reprompt_looks_like() {
    let messages = section(&example("skills/teamwire/SKILL.md"), "### Messages");
    for needed in [
        "A reprompt from you or the user that is longer than 300 characters gets no excerpt",
        "Read the full instruction first, before you act",
        "A send succeeded only when its receipt names a message id and the target role",
        "`NOT SENT`",
        "no message id",
        "A reminder after a member's tool call is not reading",
        "`m012 reprompt sent: api: handed_off, started generation 4`",
        "`no generation started: api stays in generation 3`",
    ] {
        assert!(
            messages.contains(needed),
            "Messages lacks {needed}: {messages}"
        );
    }
}

#[test]
fn the_skill_says_counts_and_a_clean_verify_are_not_task_success() {
    let skill = example("skills/teamwire/SKILL.md");
    for needed in [
        "A generation succeeded only when `teamwire status` shows the member's result in that generation with the status you need",
        "A message count, a clean `teamwire verify` or a `SKIPPED` check is not task success",
        "An answer in chat or a finding is not a result",
    ] {
        assert!(skill.contains(needed), "the skill lacks {needed}");
    }
}

#[test]
fn the_closer_step_pins_each_check_to_the_verified_sha() {
    let after = section(
        &example("skills/teamwire/SKILL.md"),
        "## After the last wave: integrate, then verify",
    );
    for needed in [
        "teamwire verify <team> --role <role> --pinned-in <clone path>",
        "A branch name is not a commit",
    ] {
        assert!(
            after.contains(needed),
            "the closer step lacks {needed}: {after}"
        );
    }
}

#[test]
fn closing_names_the_checked_close_the_abandon_and_the_bare_close_refusal() {
    let closing = section(
        &example("skills/teamwire/SKILL.md"),
        "## Closing a team down",
    );
    for needed in [
        "teamwire close <team> --expect <role>:<generation>:<status>",
        "teamwire close <team> --abandon \"<why>\"",
        "A bare close refuses while a started member's current result is `blocked` or `failed`",
        "or its current generation has no result after an older one had one",
        "A refused reprompt starts no generation",
        "`skipped` and `clean` are not results",
        "Never use `--abandon` to get past a refused send",
        "Each member is checked on its own",
        "an `--expect` of the member's older result does not answer that reprompt",
    ] {
        assert!(
            closing.contains(needed),
            "Closing lacks {needed}: {closing}"
        );
    }
}

#[test]
fn the_reference_close_steps_hold_the_outcome_check() {
    let close = section(&example("skills/teamwire/reference.md"), "## Close");
    for needed in [
        "It refuses an outcome you have not accepted",
        "`--expect role:generation:status`",
        "`--abandon WHY`",
        "re-checks the outcomes under the close lock",
    ] {
        assert!(close.contains(needed), "Close lacks {needed}: {close}");
    }
}

/// The flat text of `text` between `start` and the first `end` after it.
fn between(text: &str, start: &str, end: &str) -> String {
    let (_, rest) = text
        .split_once(start)
        .unwrap_or_else(|| unreachable!("no {start}"));
    let (inside, _) = rest
        .split_once(end)
        .unwrap_or_else(|| unreachable!("no {end} after {start}"));
    inside.to_owned()
}

fn assert_has(place: &str, text: &str, needed: &[&str]) {
    for phrase in needed {
        assert!(text.contains(phrase), "{place} lacks {phrase}: {text}");
    }
}

/// A question that blocks a wave is settled before that wave; a choice for a
/// later stage waits for its stage, with no answer invented for it. Once
/// members run, a question dialog left open holds back the lead's decisions,
/// so the lead reads what it missed after one.
#[test]
fn a_blocking_question_is_settled_first_and_a_later_choice_waits() {
    let skill = example("skills/teamwire/SKILL.md");
    let settle = between(
        &skill,
        "**Settle the open questions.**",
        "**Plan in one session, lead from a fresh one.**",
    );
    assert_has(
        "Settle the open questions",
        &settle,
        &[
            "A blocking question decides the scope, the acceptance criteria, the implementation, \
             safety or an approval that a wave needs",
            "settle it before that wave launches",
            "A later-stage choice",
            "ask it when that stage comes",
            "Never record a deferred choice as consent",
            "never fill it with a default the user did not give",
        ],
    );
    let messages = section(&skill, "### Messages");
    assert_has(
        "Messages",
        &messages,
        &[
            "Keep a question dialog to the user short while members run",
            "After any question to the user, run `teamwire status <team>`",
            "read each item your hooks list as missed",
        ],
    );
}

/// A normal verify runs the member's check. The lead reads one captured
/// copy, keeps a failing exit status as the line's own status, and runs
/// verify again only for a new final verdict. A waiver runs no check. The
/// loop over roles fails when any role fails, not only the last one.
#[test]
fn a_normal_verify_runs_the_check_and_its_output_is_read_once() {
    let skill = example("skills/teamwire/SKILL.md");
    let step = between(
        &skill,
        "**Run the check that judges the branches**",
        "**Open the pull requests once the user agrees.**",
    );
    assert_has(
        "the verify step",
        &step,
        &[
            "A normal `teamwire verify` runs each member's `check` itself",
            "Capture its whole output once: the verdict, the `head` line, every flag and the exit \
             code",
            "instead of running verify again to filter or count",
            "out=/abs/path/verify-api.txt; teamwire verify <team> --role api > \"$out\" 2>&1; \
             code=$?; cat \"$out\"; echo \"exit $code\"; test \"$code\" -eq 0",
            "`--waive` runs no check: it works out the member's diff flags again at its current \
             HEAD and stores one waiver",
            "Run verify again for a new final verdict after",
            "does not forbid a justified retry or the closer's own runs",
            "rc=0; for r in api web; do teamwire verify <team> --role \"$r\" || rc=1; done; \
             test \"$rc\" -eq 0",
            "A line's status is its last command's",
        ],
    );
}

/// A base merge's flags are waived only on evidence that tells inherited
/// content from the owner's own and conflict edits. Comparing a file with the
/// merge's incoming parent proves that merge only.
#[test]
fn a_base_merge_waiver_needs_evidence_that_separates_inherited_edits() {
    let reference = example("skills/teamwire/reference.md");
    let flags = section(&reference, "## Verify flags");
    assert_has(
        "Verify flags",
        &flags,
        &[
            "make that merge a separate merge commit",
            "name the merge's sha in its report",
            "separates the files the merge brought in unchanged from the files the member changed \
             in its own commits and the files it changed while it resolved a conflict",
            "A file's name on the merge's file list is never evidence on its own",
            "`git diff <merge sha>^2 <merge sha> -- <path>`",
            "covers neither a conflict resolution nor any later commit that changed the file",
            "Read the evidence in the report, and leave the code review to the reviewer",
            "A flag that verify still raises at the final HEAD needs evidence for that HEAD",
            "Never widen `owns` or weaken a test to silence a flag",
            "brought in by merge <sha> of <branch>",
        ],
    );
    let skill = example("skills/teamwire/SKILL.md");
    let step = between(
        &skill,
        "**Run the check that judges the branches**",
        "**Open the pull requests once the user agrees.**",
    );
    assert!(
        step.contains("A flag that a base merge raised"),
        "the verify step does not point at the merge evidence: {step}"
    );
}

/// Before the lead hands out a shared file or a numbered artifact, it looks
/// at the other teams and the open pull requests of the repository.
#[test]
fn shared_files_and_numbered_artifacts_are_agreed_across_teams_first() {
    let skill = example("skills/teamwire/SKILL.md");
    let check = between(
        &skill,
        "**The planning check.**",
        "**Read what earlier teams decided.**",
    );
    assert_has(
        "the planning check",
        &check,
        &[
            "a new numbered artifact, such as an ADR or a migration",
            "the open pull requests of the same repository",
            "`gh pr list`",
            "A local directory listing does not prove a number is free",
            "Agree the owner, the reserved number and the merge order with the lead of each team \
             whose work touches those files",
            "Ask only the teams whose work touches those files",
        ],
    );
}

/// `setup` is a shell snippet: its directory is `$1` and
/// `TEAMWIRE_CHILD_CWD`, a script it calls needs the directory passed, and a
/// dry run runs none of it. The spec example must parse as JSON.
#[test]
fn setup_is_a_shell_snippet_whose_directory_a_called_script_must_be_given() {
    let skill = example("skills/teamwire/SKILL.md");
    let setup = between(
        &skill,
        "**Every coding member needs `setup`.**",
        "## Write the brief as a file",
    );
    assert_has(
        "the setup paragraph",
        &setup,
        &[
            "`setup` is a shell snippet",
            "`sh -c <setup> teamwire-setup <dir>`",
            "`$1` is that directory, and so is `$TEAMWIRE_CHILD_CWD`",
            "A script the snippet calls gets no argument on its own",
            "`launch --dry-run` does not run `setup`",
        ],
    );
    let (_, rest) = setup.split_once("`\"setup\": ").unwrap();
    let (value, _) = rest.split_once('`').unwrap();
    let parsed: serde_json::Value = serde_json::from_str(value)
        .unwrap_or_else(|e| unreachable!("the setup example is not JSON: {value}: {e}"));
    assert_eq!(
        parsed.as_str(),
        Some("/abs/path/setup.sh \"$TEAMWIRE_CHILD_CWD\"")
    );
}

/// A claim a member would build on names its evidence and when it held, or
/// says it is unchecked, in a brief and in a reprompt alike.
#[test]
fn claims_in_briefs_and_reprompts_name_their_evidence() {
    let skill = example("skills/teamwire/SKILL.md");
    let brief = section(&skill, "## Write the brief as a file");
    assert_has(
        "Write the brief as a file",
        &brief,
        &[
            "**Claims in briefs and reprompts.**",
            "Keep what the member must make true apart from what the code does today",
            "names its evidence: a command with its output, or a `path:line`, with the commit or \
             the time it held at",
            "A fact sheet entry counts, by its id",
            "says `unchecked`",
            "a member checks it before any work depends on it",
            "with `teamwire facts add`, never in a second notes file",
        ],
    );
    let triage = between(
        &skill,
        "**Triage, then run the fix round.**",
        "**Run the check that judges the branches**",
    );
    assert!(
        triage.contains("A reprompt follows the claim rule of a brief"),
        "the fix round does not hold reprompts to the claim rule: {triage}"
    );
}

/// Every member removed with `--unverified` gets an exception entry in the
/// lead's final summary, and a deadline authorizes none.
#[test]
fn every_unverified_close_gets_an_exception_entry() {
    let skill = example("skills/teamwire/SKILL.md");
    let changing = section(&skill, "### Changing the team while it runs");
    assert_has(
        "Changing the team while it runs",
        &changing,
        &[
            "Every `--unverified` close gets an exception entry in your final summary",
            "the member, its final HEAD, its last verified HEAD and that verdict, the reason, and \
             the gap that remains",
            "A deadline alone never authorizes `--unverified`",
            "never lets you skip a check or say that one ran",
        ],
    );
    let wrong = section(&skill, "### When a member goes wrong");
    assert!(
        wrong.contains("exception entry"),
        "replacing a member does not name the exception entry: {wrong}"
    );
    let closing = section(&skill, "## Closing a team down");
    assert!(
        closing.contains("each `--unverified` exception entry"),
        "closing does not list the exception entries: {closing}"
    );
}

/// A pull request fix round starts from the pull request's current HEAD, so
/// a comment already addressed gets no new commit, and a round with nothing
/// left records `nothing to do:`.
#[test]
fn a_pull_request_fix_round_starts_from_the_current_head() {
    let skill = example("skills/teamwire/SKILL.md");
    let round = between(
        &skill,
        "**Run one more round on the pull request.**",
        "Give mechanical work over the reports",
    );
    assert_has(
        "the pull request round",
        &round,
        &[
            "Name the pull request's current HEAD sha in the reprompt",
            "`gh pr view <n> --json headRefOid`",
            "checks each comment against that HEAD",
            "A comment a commit already addressed gets no new change",
            "names that commit",
            "`nothing to do:`",
            "`no-commits`",
        ],
    );
    let brief = section(&skill, "## Write the brief as a file");
    assert!(
        brief.contains(
            "every comment of a pull request fix round is already addressed at its current HEAD"
        ),
        "\"When to do nothing\" lacks the pull request case: {brief}"
    );
}

/// The folder of the lead skill and the files beside `SKILL.md` in it.
fn skill_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/skills/teamwire")
}

fn resource_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(skill_dir())
        .unwrap_or_else(|e| unreachable!("cannot list the skill folder: {e}"))
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && name != "SKILL.md"
        })
        .collect();
    names.sort();
    names
}

/// The raw text of a file in `examples/`.
fn raw(path: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(path),
    )
    .unwrap_or_else(|e| unreachable!("cannot read examples/{path}: {e}"))
}

/// The main skill names each file beside it in one table, with the case
/// that sends the lead there, so no file is reached by luck and none is
/// loaded on every route.
#[test]
fn every_file_beside_the_skill_has_a_trigger_in_the_main_skill() {
    let skill = raw("skills/teamwire/SKILL.md");
    let names = resource_files();
    for name in ["recovery.md", "reference.md", "sets.md", "speckit.md"] {
        assert!(names.iter().any(|n| n == name), "no {name}: {names:?}");
    }
    let (_, table) = skill
        .split_once("## Files beside this skill")
        .unwrap_or_else(|| unreachable!("the skill has no table of its files"));
    let (table, _) = table.split_once("\n## ").unwrap_or((table, ""));
    for name in &names {
        let row = table
            .lines()
            .find(|l| l.starts_with(&format!("| `{name}` | ")))
            .unwrap_or_else(|| unreachable!("the table has no row for {name}: {table}"));
        let trigger = row.split(" | ").nth(1).unwrap_or_default();
        assert!(trigger.len() > 20, "{name} has no trigger: {row}");
        let first = raw(&format!("skills/teamwire/{name}"));
        assert!(
            first.lines().any(|l| l.starts_with("Read this file when")),
            "{name} does not say when to read it"
        );
    }
}

/// Every pointer of the form "Heading" in `file.md`, in the lead skill,
/// its files, the pi part and the AFK skill, names a heading that exists in
/// that file.
#[test]
fn every_section_pointer_names_a_heading_that_exists() {
    let mut places: Vec<(String, String)> = vec![
        ("SKILL.md".to_owned(), raw("skills/teamwire/SKILL.md")),
        ("pi-lead.md".to_owned(), raw("skills/pi-lead.md")),
        ("afk".to_owned(), raw("skills/afk/SKILL.md")),
    ];
    for name in resource_files() {
        let text = raw(&format!("skills/teamwire/{name}"));
        places.push((name, text));
    }
    let headings = |file: &str| -> Vec<String> {
        raw(&format!("skills/teamwire/{file}"))
            .lines()
            .filter(|l| l.starts_with('#'))
            .map(|l| l.trim_start_matches('#').trim().to_owned())
            .collect()
    };
    let mut seen = 0;
    for (place, text) in &places {
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        for (i, _) in flat.match_indices("\" in ") {
            let before = &flat[..i];
            let Some(open) = before.rfind('"') else {
                continue;
            };
            let title = &before[open + 1..];
            let rest = &flat[i + "\" in ".len()..];
            let rest = rest.strip_prefix("the teamwire skill's ").unwrap_or(rest);
            let Some(file) = rest
                .strip_prefix('`')
                .and_then(|r| r.split_once('`'))
                .map(|(f, _)| f)
            else {
                continue;
            };
            if !std::path::Path::new(file)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                || title.is_empty()
                || title.len() > 80
            {
                continue;
            }
            let file = file.rsplit('/').next().unwrap_or(file);
            assert!(
                headings(file).iter().any(|h| h == title),
                "{place} points at \"{title}\" in {file}, which has no such heading"
            );
            seen += 1;
        }
    }
    assert!(seen >= 10, "only {seen} pointers were checked");
}

/// The main skill and the pi part stay within 6,282 words, the agreed budget
/// for the route that needs no extra file. The rules the other tests pin at
/// their decision points take the main skill past a 6,000-word target, so a
/// rule added here must replace words, not add them.
#[test]
fn the_main_skill_and_the_pi_part_stay_within_the_agreed_budget() {
    let words = raw("skills/teamwire/SKILL.md").split_whitespace().count()
        + raw("skills/pi-lead.md").split_whitespace().count();
    assert!(
        words <= 6282,
        "the main skill and the pi part hold {words} words"
    );
}

/// The safeguards each lifecycle step needs sit in the main skill, which
/// every route loads, not only in a file a route may skip.
#[test]
fn the_main_skill_keeps_each_lifecycle_safeguard() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "the main skill",
        &skill,
        &[
            "Read the folder's `.claude/` and `.mcp.json` before you launch members into it",
            "teamwire watch <team>",
            "`teamwire dialog answer`",
            "Never replace or close a member whose dialog is pending",
            "teamwire handoff <team> --role <role>",
            "teamwire lead --handoff",
            "Closer, always once code exists",
            "teamwire close <team> --dry-run",
            "Open the pull requests once the user agrees",
            "`recovery.md`",
            "`sets.md`",
            "`speckit.md`",
        ],
    );
}
