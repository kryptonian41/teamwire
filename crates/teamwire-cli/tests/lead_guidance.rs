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
/// copy, keeps the exit code through a pipe, and runs verify again only for
/// a new final verdict. A waiver runs no check.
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
             code=$?; cat \"$out\"; echo \"exit $code\"",
            "`--waive` runs no check: it works out the member's diff flags again at its current \
             HEAD and stores one waiver",
            "Run verify again for a new final verdict after",
            "does not forbid a justified retry or the closer's own runs",
            "for r in api web; do teamwire verify <team> --role \"$r\"; done",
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
