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
/// loop over roles fails when any role fails, not only the last one. A pipe
/// into `tee` hides verify's status, and zsh does not split `$var` into
/// roles, so the skill names both where the lead writes the lines.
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
            "A line's status is its last command's, and so is a pipe's: `verify | tee` returns \
             `tee`'s 0",
            "zsh keeps `$var` whole, so loop over a literal list",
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
/// that file. A pointer that names several headings, such as "A" and "B" in
/// `file.md`, is checked for each one. Every pointer in a preset is checked
/// too.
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
            let titles = pointer_titles(&before[..open], &before[open + 1..]);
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
            {
                continue;
            }
            let file = file.rsplit('/').next().unwrap_or(file);
            for title in titles {
                if title.is_empty() || title.len() > 80 {
                    continue;
                }
                assert!(
                    headings(file).iter().any(|h| h == title),
                    "{place} points at \"{title}\" in {file}, which has no such heading"
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 10, "only {seen} pointers were checked");
    let mut in_presets = 0;
    for (preset, text) in preset_texts() {
        for (file, title) in preset_pointers(&text) {
            assert!(
                headings(&file).iter().any(|h| h == &title),
                "{preset} points at '{title}' in {file}, which has no such heading"
            );
            in_presets += 1;
        }
    }
    assert!(
        in_presets >= 20,
        "only {in_presets} preset pointers were checked"
    );
}

/// The titles of one pointer, last first. `last` is the title just before
/// the words "in" and the file name, and `head` is the text before its
/// opening quote. A pointer may name several sections of one file, as in
/// "A", "B" and "C" in one file, so each title joined by a comma or "and"
/// counts too.
fn pointer_titles<'a>(head: &'a str, last: &'a str) -> Vec<&'a str> {
    let mut titles = vec![last];
    let mut head = head;
    while let Some(rest) = [", and ", " and ", ", "]
        .iter()
        .find_map(|join| head.strip_suffix(join))
        .and_then(|rest| rest.strip_suffix('"'))
    {
        let Some(open) = rest.rfind('"') else {
            break;
        };
        titles.push(&rest[open + 1..]);
        head = &rest[..open];
    }
    titles
}

/// Every string of every preset, flattened, with the preset's file name.
fn preset_texts() -> Vec<(String, String)> {
    fn strings(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(items) => items.iter().for_each(|v| strings(v, out)),
            serde_json::Value::Object(map) => map.values().for_each(|v| strings(v, out)),
            serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {
            }
        }
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/presets");
    let mut texts = Vec::new();
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| unreachable!("no presets: {e}")) {
        let path = entry
            .unwrap_or_else(|e| unreachable!("cannot list the presets: {e}"))
            .path();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| unreachable!("cannot read {}: {e}", path.display()));
        let doc: serde_json::Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| unreachable!("{} is not JSON: {e}", path.display()));
        let mut out = Vec::new();
        strings(&doc, &mut out);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        texts.push((name.into_owned(), out.join(" ")));
    }
    texts
}

/// The section pointers in a preset's text, as (file, heading) pairs. A
/// preset writes "'Heading' in the skill's `file.md`", or "the skill's
/// 'Heading'" or "the skill's section 'Heading'" for a heading of
/// `SKILL.md`. A heading may hold an
/// apostrophe, so a title ends at a quote that no letter follows.
fn preset_pointers(text: &str) -> Vec<(String, String)> {
    fn title_end(rest: &str) -> Option<usize> {
        rest.char_indices()
            .find(|&(i, c)| {
                c == '\''
                    && !rest[i + 1..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
            })
            .map(|(i, _)| i)
    }
    let mut found = Vec::new();
    for (i, _) in text.match_indices("' in the skill's `") {
        let before = &text[..i];
        let Some(open) = before.rfind(" '") else {
            continue;
        };
        let title = &before[open + 2..];
        let rest = &text[i + "' in the skill's `".len()..];
        if let Some((file, _)) = rest.split_once('`') {
            found.push((file.to_owned(), title.to_owned()));
        }
    }
    for form in ["skill's '", "skill's section '"] {
        for (i, _) in text.match_indices(form) {
            let rest = &text[i + form.len()..];
            if let Some(end) = title_end(rest) {
                found.push(("SKILL.md".to_owned(), rest[..end].to_owned()));
            }
        }
    }
    found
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
            "Add the closer when needed",
            "once code exists, required on post-review commits, no reviewer, multiple branches, base drift, AFK runs or no CI gate",
            "teamwire close <team> --dry-run",
            "Open the pull requests once the user agrees",
            "`recovery.md`",
            "`sets.md`",
            "`speckit.md`",
        ],
    );
}

/// A Claude Code reader is kept apart from other members' findings by the
/// plugins map. A pi reader has no such map, so the skill, and every preset
/// member whose note names that map, asks the lead to check the pi harness
/// for a memory feature that would carry findings across.
#[test]
fn a_pi_reader_gets_the_memory_check_wherever_the_plugins_map_is_named() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Skills and plugins in members\"",
        &section(&skill, "## Skills and plugins in members"),
        &[
            "For a pi member",
            "check its harness for a memory feature that would carry one member's findings to \
             another",
        ],
    );
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/presets");
    let mut notes = 0;
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| unreachable!("no presets: {e}")) {
        let path = entry
            .unwrap_or_else(|e| unreachable!("cannot list the presets: {e}"))
            .path();
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| unreachable!("cannot read {}: {e}", path.display()));
        let doc: serde_json::Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| unreachable!("{} is not JSON: {e}", path.display()));
        let children = doc
            .get("children")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        for child in children {
            let note = child
                .get("_note")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            if note.contains("plugins map") {
                assert!(
                    note.contains("On pi, check its harness for a memory feature"),
                    "{} gives {} the plugins map and no pi memory check: {note}",
                    path.display(),
                    child
                        .get("role")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                );
                notes += 1;
            }
        }
    }
    assert!(
        notes >= 13,
        "only {notes} preset members name the plugins map"
    );
}

/// `amend --owns` replaces the whole list, so a lead that adds one pattern
/// must pass every pattern. Amend's note also starts a finished member's
/// next generation, which a later `close --expect` must name.
#[test]
fn amend_replaces_the_owns_list_and_starts_a_new_generation() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Changing the team while it runs\"",
        &section(&skill, "### Changing the team while it runs"),
        &[
            "`--owns PATTERN` once per pattern, which replaces the whole list",
            "Amend's note wakes a finished member into a new generation, which a later \
             `--expect` must name",
        ],
    );
}

/// The check for shared files uses data the lead can read before it has a
/// team: `teams --json` for each member's `owns`, and enough open pull
/// requests to cover a busy repository. A lead with no team yet asks the
/// user to settle an overlap instead of sending from a team it lacks.
#[test]
fn the_shared_file_check_works_before_the_first_launch() {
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
            "`teamwire teams --json` lists each member's `owns`",
            "`gh pr list` with `--limit 500` and `gh pr view <n> --json files`",
            "Before your first launch you have no team to send from: ask the user to settle it \
             with that lead, and launch no writer of those files until then",
        ],
    );
}

/// Every waiver of an ordinary flag names the message that approved it.
#[test]
fn a_waiver_names_the_message_that_approved_it() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Changing the team while it runs\"",
        &section(&skill, "### Changing the team while it runs"),
        &[
            "A finished implementer whose verify is `FLAGGED` gets a waiver per flag, with the \
             message that approved it as the reason",
        ],
    );
}

/// The lead meets the set's trigger before it chooses the shape, and again
/// when it resumes a team that already runs a set.
#[test]
fn a_set_is_recommended_on_its_predicates_and_found_again_on_resume() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Settle the open questions\"",
        &between(
            &skill,
            "**Settle the open questions.**",
            "Sort the questions",
        ),
        &[
            "Recommend one when the team has three or more implementers, or a member's class is \
             `cross_cutting` or `concurrency_data_loss`",
        ],
    );
    let table = section(&skill, "## Files beside this skill");
    let row = between(&table, "| `sets.md` |", "|");
    assert!(
        row.contains("a member of the team has a `set` (`teamwire teams --json`)"),
        "the sets.md row has no trigger for a team that already runs a set: {row}"
    );
}

/// A quiet member's questions are answered by the lead, in a reprompt to the
/// owner or in the plan, so no reader runs a second review round.
#[test]
fn a_quiet_members_questions_go_to_the_owner_not_to_a_second_review() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Your context holds the design\"",
        &section(&skill, "## Your context holds the design"),
        &[
            "Quiet members write their questions under `Questions for the parent`",
            "answer them in the owner's reprompt or in your plan, never by prompting a reader again",
        ],
    );
}

/// A member's question that reached the lead late is still answered as an
/// answer to that question, so the member's inbox ties the two together.
#[test]
fn a_missed_question_is_answered_with_its_id() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Messages\"",
        &section(&skill, "### Messages"),
        &[
            "run `teamwire received <team> <id>`",
            "Answer a member's question with `--type answer --re <id>`",
        ],
    );
}

/// The task classes moved out of the main skill; the main skill points at
/// them, and the reference keeps every class with its meaning.
#[test]
fn the_task_classes_keep_their_meanings_behind_a_pointer() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Roles: every member has one\"",
        &section(&skill, "## Roles: every member has one"),
        &["(\"Task classes\" in `reference.md` gives each one's meaning)"],
    );
    let reference = raw("skills/teamwire/reference.md");
    let (_, classes) = reference
        .split_once("\n## Task classes\n")
        .unwrap_or_else(|| unreachable!("reference.md has no \"Task classes\""));
    let (classes, _) = classes.split_once("\n## ").unwrap_or((classes, ""));
    let rows: Vec<&str> = classes
        .lines()
        .filter(|l| l.starts_with("| `") && !l.starts_with("| `task_class`"))
        .collect();
    assert_eq!(rows.len(), 7, "the class table: {rows:?}");
    for row in rows {
        assert!(
            row.split(" | ").count() >= 3,
            "a class row has no meaning or example: {row}"
        );
    }
}

/// The close block lists the checked close before the bare one, so a lead
/// copying from the top reaches `--expect` first.
#[test]
fn the_close_block_lists_the_checked_close_before_the_bare_one() {
    fn flags(line: &str) -> Option<&str> {
        line.strip_prefix("teamwire close <team>")
            .map(str::trim_start)
    }
    let skill = raw("skills/teamwire/SKILL.md");
    let (_, closing) = skill
        .split_once("\n## Closing a team down\n")
        .unwrap_or_else(|| unreachable!("the skill has no \"Closing a team down\""));
    let lines: Vec<&str> = closing.lines().map(str::trim).collect();
    let at = |what: &str, wanted: &dyn Fn(&str) -> bool| {
        lines
            .iter()
            .position(|l| wanted(l))
            .unwrap_or_else(|| unreachable!("Closing has no {what} line: {closing}"))
    };
    let dry = at("dry-run", &|l| {
        flags(l).is_some_and(|f| f.starts_with("--dry-run"))
    });
    let expect = at("--expect", &|l| {
        flags(l).is_some_and(|f| f.starts_with("--expect"))
    });
    let bare = at("bare close", &|l| {
        flags(l).is_some_and(|f| f.is_empty() || f.starts_with('#'))
    });
    assert!(
        dry < expect && expect < bare,
        "the close block has dry-run on line {dry}, --expect on line {expect}, the bare close \
         on line {bare}"
    );
    let bare_line = lines.get(bare).copied().unwrap_or_default();
    assert!(
        bare_line.contains("# only when you need no particular result"),
        "the bare close does not say when to use it: {bare_line}"
    );
}

/// An owner that finds nothing to do on a pull request checks again against
/// the newest HEAD, since a push may have moved it while the owner read.
#[test]
fn a_pull_request_owner_rechecks_a_moved_head_before_nothing_to_do() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "the pull request round",
        &between(
            &skill,
            "**Run one more round on the pull request.**",
            "**Done when**",
        ),
        &[
            "Name the pull request's current HEAD sha in the reprompt",
            "Before it records `nothing to do:`, the owner reads the HEAD again and checks the \
             comments against any newer HEAD",
        ],
    );
}

/// The CLI's receipt names the message and the role but no generation, so
/// the lead reads the new generation in `teamwire status`, in Messages and
/// before it closes.
#[test]
fn a_cli_receipt_is_checked_in_status_for_its_generation() {
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Messages\"",
        &section(&skill, "### Messages"),
        &[
            "The CLI prints the id and `api: handed_off`; read the new generation in `teamwire \
           status`",
        ],
    );
    assert_has(
        "\"Closing a team down\"",
        &section(&skill, "## Closing a team down"),
        &["check that `team_send` says `started generation N` or `teamwire status` shows it"],
    );
}

/// The presets and the files beside the skill agree with the main skill:
/// dependent tickets settle only what blocks wave 1, the set presets name
/// the file that holds the set's order, spec-kit's file is read at each step
/// of its own flow, and a removal branch starts from the head that ships.
#[test]
fn the_presets_and_resource_files_agree_with_the_main_skill() {
    assert_has(
        "the dependent-tickets rules",
        &example("presets/dependent-tickets.json"),
        &[
            "Settle each question that blocks wave 1 before it launches; a later-stage choice \
             waits for its stage, filled with no default the user did not give",
        ],
    );
    for preset in ["presets/review-set.json", "presets/plan-review-set.json"] {
        assert_has(
            preset,
            &example(preset),
            &["'Sets: several model families on one judging job' in the skill's `sets.md` holds"],
        );
    }
    let speckit = raw("skills/teamwire/speckit.md");
    let first = speckit
        .lines()
        .find(|l| l.starts_with("Read this file when"))
        .unwrap_or_default();
    assert!(
        first.contains("each step of \"The flow\" below") && speckit.contains("\n### The flow\n"),
        "speckit.md is not tied to its own flow: {first}"
    );
    assert_has(
        "speckit.md",
        &example("skills/teamwire/speckit.md"),
        &[
            "branch from the head that ships: the integrator's joined head when the stories were \
           split, else the implementer's last verified head",
        ],
    );
}

/// The two verify lines in the skill keep a failing verify's exit status.
/// The test runs each line in `sh` against a fake `teamwire` whose verify
/// fails for `api` and passes for `web`.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test writes a fake teamwire script and runs the skill's shell lines in sh"
)]
fn the_verify_lines_fail_when_any_verify_fails() {
    use std::os::unix::fs::PermissionsExt;
    let skill = raw("skills/teamwire/SKILL.md");
    let capture = skill
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("out=/abs/path/verify-api.txt;"))
        .unwrap_or_else(|| unreachable!("the skill has no capture line"));
    let flat = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, rest) = flat
        .split_once("`rc=0; for r in api web;")
        .map(|(a, b)| (a, format!("rc=0; for r in api web;{b}")))
        .or_else(|| {
            flat.split_once("`for r in api web;")
                .map(|(a, b)| (a, format!("for r in api web;{b}")))
        })
        .unwrap_or_else(|| unreachable!("the skill has no verify loop"));
    let (looped, _) = rest
        .split_once('`')
        .unwrap_or_else(|| unreachable!("the verify loop does not end"));
    let dir = tempfile::tempdir().unwrap_or_else(|e| unreachable!("no temp dir: {e}"));
    let fake = dir.path().join("teamwire");
    let run = |line: &str, fail_api: bool| -> i32 {
        let body = if fail_api {
            "#!/bin/sh\ncase \"$*\" in *'--role api'*) echo FLAGGED; exit 2;; esac\necho PASS\n"
        } else {
            "#!/bin/sh\necho PASS\n"
        };
        std::fs::write(&fake, body).unwrap_or_else(|e| unreachable!("cannot write fake: {e}"));
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| unreachable!("cannot chmod fake: {e}"));
        let out = dir.path().join("verify-api.txt");
        let line = line
            .replace("/abs/path/verify-api.txt", &out.to_string_lossy())
            .replace("<team>", "t");
        let path = format!(
            "{}:{}",
            dir.path().display(),
            std::env::var("PATH").unwrap_or_default()
        );
        std::process::Command::new("sh")
            .arg("-c")
            .arg(&line)
            .env("PATH", path)
            .output()
            .unwrap_or_else(|e| unreachable!("cannot run sh: {e}"))
            .status
            .code()
            .unwrap_or(-1)
    };
    assert_ne!(
        run(capture, true),
        0,
        "the capture line hides a failing verify: {capture}"
    );
    assert_eq!(
        run(capture, false),
        0,
        "the capture line fails a passing verify"
    );
    assert_ne!(
        run(looped, true),
        0,
        "the loop hides api's failure: {looped}"
    );
    assert_eq!(
        run(looped, false),
        0,
        "the loop fails when every verify passes"
    );
}

/// Keeping the user's evidence current (ADR 0068) is a skill of its own,
/// `evidence-refresh`: a user asks for it by name, and a lead that only picks
/// models never loads it. It says where the copy lives and that it wins, the
/// commands, the consent before a replace, who picks the models, and the
/// refresh closer's gate, and it hands the team itself to the teamwire skill.
/// The main skill keeps what model choice needs: the copy's path, that it
/// wins, and that a broken copy is an error. Neither the main skill nor the
/// reference keeps a copy of the refresh steps.
#[test]
fn the_skill_says_how_to_refresh_the_evidence() {
    let guide = raw("skills/evidence-refresh/SKILL.md");
    let head = guide
        .strip_prefix("---\nname: evidence-refresh\ndescription: ")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(description, _)| description)
        .unwrap_or_else(|| unreachable!("the evidence-refresh skill has no name or description"));
    assert_has(
        "the evidence-refresh description",
        head,
        &[
            "check, update, pull, refresh or apply the model evidence",
            "Not for picking a member's model",
        ],
    );
    let text = example("skills/evidence-refresh/SKILL.md");
    for needed in [
        "`$TEAMWIRE_HOME/evidence/evidence.json`",
        "That copy wins over the copy built into teamwire",
        "A copy that breaks a rule is an error, never a quiet fallback",
        "`teamwire evidence status`",
        "`teamwire evidence check <file>`",
        "`teamwire evidence pull`",
        "`teamwire evidence refresh`",
        "`teamwire evidence apply --from DIR`",
        "Pass `--replace` only when the user said yes to that replacement",
        "after a zip backup",
        "load it first, as `teamwire:teamwire` in Claude Code or with `/skill:teamwire` in pi",
        "You pick each member's model",
        "`teamwire evidence check evidence.json` as its local gate",
        "has no fix revert to run",
        "only after the user agrees",
        "## Done when",
    ] {
        assert!(
            text.contains(needed),
            "the evidence-refresh skill lacks: {needed}"
        );
    }
    let skill = example("skills/teamwire/SKILL.md");
    assert_has(
        "\"Choose each member's model\"",
        &section(&skill, "## Choose each member's model"),
        &["`--for` reads the user's copy of the evidence, \
             `$TEAMWIRE_HOME/evidence/evidence.json`, over the built-in one, and a copy that \
             breaks a rule is an error."],
    );
    let reference = example("skills/teamwire/reference.md");
    for (place, text) in [("the main skill", &skill), ("reference.md", &reference)] {
        for copy in [
            "## Refreshing the evidence",
            "`teamwire evidence apply --from DIR`",
            "`teamwire evidence check evidence.json`",
            "`evidence.md`",
            "evidence-refresh",
        ] {
            assert!(
                !text.contains(copy),
                "{place} keeps a copy of the refresh steps: {copy}"
            );
        }
    }
}

/// Each request the evidence-refresh skill takes has its own end: a check or
/// a status changes nothing, a pull that finds teamwire's copy or a replace
/// the user declines leaves the copy as it was, and only a replace brings a
/// new date. `refresh` and `apply` need the user's own copy and refuse
/// without one, while `status` and `check` also read the built-in copy. A
/// first pull writes a copy and asks no replace question, so the skill says
/// how the git choice is made.
#[test]
fn the_evidence_refresh_skill_states_each_requests_precondition_and_end() {
    let text = example("skills/evidence-refresh/SKILL.md");
    let start = section(&text, "## Start here");
    assert_has(
        "\"Start here\"",
        &start,
        &[
            "`status` and `check` also read the built-in copy",
            "`refresh` and `apply` need the user's own copy",
            "you have no evidence at",
            "With no user copy, `pull` writes one and replaces nothing",
            "pass `--git yes` or `--git no`",
            "Without the flag the answer is yes",
            "When the user says no, the copy stays as it was",
        ],
    );
    let done = section(&text, "## Done when");
    assert_has(
        "\"Done when\"",
        &done,
        &[
            "A check or a status changes nothing",
            "already teamwire's",
            "already the refreshed copy",
            "the user's copy is unchanged, and no new date is expected",
            "A first pull ends when `teamwire evidence status` shows the new copy",
            "A replace ends when",
            "Tell the user where the backup is",
        ],
    );
    let raw = raw("skills/evidence-refresh/SKILL.md");
    let raw_done = raw
        .split_once("## Done when")
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    for paragraph in raw_done.split("\n\n") {
        if paragraph.contains("new date") && !paragraph.contains("no new date") {
            assert!(
                paragraph.contains("A replace ends when"),
                "a new date is asked of more than a replace: {paragraph}"
            );
        }
    }
}

/// Conditional closer, narrowed closer focus, strict Fix Round 2 gating,
/// folding 1-2 line fixes into push/PR, and scoped closer check on
/// behavioral PR-comment fixes stay aligned across the skill, preset and
/// closer seat contract.
#[test]
fn the_closer_and_fix_round_rules_stay_conditional_and_focused() {
    let skill = example("skills/teamwire/SKILL.md");
    let after = section(&skill, "## After the last wave: integrate, then verify");
    assert_has(
        "\"After the last wave\"",
        &after,
        &[
            "skip for one non-AFK implementer verified before review with unchanged base and CI covering the gate",
            "skip report-wording nits and live-eval loops before E2E",
            "The closer pins each check to verify's sha",
            "Run standalone Fix Round 2 only for bugs, broken gates, conflicts or test gaps",
            "When the owner (not an integrator) opens the PR, fold trivial non-behavioral 1-2 line tweaks into push/PR (owner runs check first)",
            "scoped check (new role) on behavioral PR fixes",
            "run a scoped closer check on behavioral ones",
        ],
    );

    let closer_preset = example("presets/closer.json");
    assert_has(
        "closer.json",
        &closer_preset,
        &[
            "non-AFK single-implementer team whose HEAD passed `teamwire verify` at or before a completed review round",
            "fold trivial non-behavioral 1-2 line tweaks into the push/PR reprompt and have the owner run its check before pushing",
            "skip long live-eval loops when a dedicated E2E step follows",
        ],
    );

    let contract = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../teamwire-launch/contracts/kind_closer.md"),
    )
    .unwrap()
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ");
    assert_has(
        "kind_closer.md",
        &contract,
        &[
            "inspect post-review (Fix Round 1) commits for regressions",
            "Do not report report-wording, ADR-phrasing or drafted PR-body prose nitpicks",
            "Do not run long live-eval loops when a dedicated E2E step follows",
            "When your brief asks for a scoped check of a single post-PR commit on one member",
        ],
    );
}

/// The manager of several teams is a role of its own: a user asks for it by
/// name, and a lead never loads it. The skill keeps the manager out of the
/// leads' work, keeps each approval to its own question, and names no way to
/// answer a lead's dialog or to speak as the user.
#[test]
fn the_manager_skill_keeps_the_manager_out_of_the_leads_work() {
    let guide = raw("skills/manager/SKILL.md");
    let head = guide
        .strip_prefix("---\nname: manager\ndescription: ")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map(|(description, _)| description)
        .unwrap_or_else(|| unreachable!("the manager skill has no name or description"));
    assert_has(
        "the manager description",
        head,
        &[
            "an update from all teams",
            "Not for launching or leading a team",
        ],
    );
    assert_has(
        "the manager skill",
        &example("skills/manager/SKILL.md"),
        &[
            "Do not adopt a team, launch one, or message a member",
            "**Never research or build.**",
            "A yes covers the exact action you asked about",
            "**Never start a sign-in without asking.**",
            "`teamwire send --from user` is the user's own",
            "Read `lead.session_id` again before each message",
            "Never answer that dialog",
            "`teamwire asks` lists each question the leads have for the user",
            "`teamwire answer <team> <id> --text \"<the user's own words>\"`",
            "Quote the user's words. Never add an instruction of your own.",
            "the user's approval for that exact question",
            "Never answer an ask the user did not address",
            "`$TEAMWIRE_HOME/manager/friction-log.md`",
            "## Done when",
        ],
    );
}

/// A lead records each question for the user as an ask (ADR 0071): the main
/// skill says so where it talks about questions, and the reference holds the
/// commands and how far an answer reaches.
#[test]
fn a_lead_is_told_to_record_its_questions_for_the_user() {
    assert_has(
        "the main skill",
        &example("skills/teamwire/SKILL.md"),
        &["Record each question for the user with `teamwire ask`"],
    );
    assert_has(
        "\"Asks\"",
        &section(&example("skills/teamwire/reference.md"), "## Asks"),
        &[
            "teamwire answer <team> a001 --text",
            "--withdraw a001 --reason",
            "note from user-relay] ANSWER to a001",
            "the user's approval for the exact question in that ask, for nothing else",
            "A close refuses while an ask is open. An AFK run opens none.",
        ],
    );
}

/// Most of a lead's turns answer an event and not the user. A full report for
/// each one buries the state of the work, so the main skill keeps a routine
/// event to one line and gives the full update a fixed shape.
#[test]
fn a_routine_event_gets_one_line_and_a_full_update_has_one_shape() {
    let running = section(
        &example("skills/teamwire/SKILL.md"),
        "## While the team runs",
    );
    let told = section(&running, "### What you tell the user");
    assert_has(
        "\"What you tell the user\"",
        &told,
        &[
            "**A routine event gets one line**",
            "a stage ends, the plan or the expected result changes, work is stuck, you need the user, or the work is finished",
            "Goal:",
            "Now:",
            "Changed:",
            "Need you:",
            "Next:",
            "Ask each question in full once",
            "A message the user typed gets a normal answer",
            "Save each full update with `teamwire progress`",
        ],
    );
    assert_has(
        "\"Progress\"",
        &section(&example("skills/teamwire/reference.md"), "## Progress"),
        &[
            "teamwire progress <team> --goal",
            "What needs the user is an ask, not a part of the update",
            "save one update per team",
        ],
    );
}

/// A standing permission is the user's yes given in advance (ADR 0074), so
/// the step that opens the pull requests says what the line covers, what it
/// leaves to a question, and that the lead never writes one for itself. The
/// manager skill names it as the one exception to a yes per action.
#[test]
fn a_standing_permission_covers_a_push_and_a_pull_request_and_nothing_else() {
    let after = section(
        &example("skills/teamwire/SKILL.md"),
        "## After the last wave: integrate, then verify",
    );
    let step = between(
        &after,
        "5. **Open the pull requests once the user agrees.**",
        "6. **Run one more round on the pull request.**",
    );
    assert_has(
        "step 5",
        &step,
        &[
            "`standing permission in <path> for <members>: <actions>`",
            "The line covers only the members it names",
            "is that agreement, given in advance, for those actions",
            "right before the push",
            "When it names the member that pushes, go on and tell the user in one line. \
             Otherwise, ask",
            "Verify, the review round and a required closer still come first",
            "The line covers a push to `origin` and a pull request in the same project as `origin`",
            "Another remote, a pull request into the project a fork came from, a merge, force \
             push, tag, release, deploy, push to a branch the team did not create, reply to a \
             colleague or evidence refresh needs a yes",
            "Never edit its keys unless the user asks for that exact change",
        ],
    );
    assert_has(
        "\"Standing permissions\"",
        &section(
            &example("skills/teamwire/reference.md"),
            "## Standing permissions",
        ),
        &[
            "TEAMWIRE_STANDING_PUSH = \"/path/to/repo-a,/path/to/repo-b\"",
            "TEAMWIRE_STANDING_PULL_REQUEST = \"/path/to/repo-a\"",
            "another clone does not",
            "A member that no line names has no permission",
            "a push to `origin`, and a pull request in the same project as `origin`",
            "a push to another remote, a pull request into the project a fork came from",
            "An environment variable with a key's name allows nothing",
            "An AFK run never pushes",
        ],
    );
    assert_has(
        "the manager skill",
        &example("skills/manager/SKILL.md"),
        &[
            "A merge, a new pull request, a post and a flag change each need their own. \
             The one exception is a `standing permission` line",
        ],
    );
}
