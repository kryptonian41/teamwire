//! The lead's text about sets of readers on several model families: the
//! skill's section, the rules a set meets elsewhere in the skill, the
//! reference file and the away-from-keyboard skill. A lead on Claude Code or
//! on pi runs a set from this text and a preset alone, so each rule the
//! section states is pinned here, one phrase per rule.

use super::{example, flat};

/// The skill's section on sets, flat, between its heading and the next.
fn set_section() -> String {
    let skill = flat(&example("skills/teamwire/SKILL.md"));
    let (_, rest) = skill
        .split_once("## Sets: several model families on one judging job")
        .unwrap();
    let (section, _) = rest.split_once("## Skills and plugins in members").unwrap();
    section.to_owned()
}

/// The section sits after "Choose each member's model", because a set's
/// picks follow that section's harness rule, and it states the twelve rules.
#[test]
fn the_skill_states_the_twelve_rules_of_a_set() {
    let skill = example("skills/teamwire/SKILL.md");
    let model = skill.find("## Choose each member's model").unwrap();
    let sets = skill
        .find("## Sets: several model families on one judging job")
        .unwrap();
    let plugins = skill.find("## Skills and plugins in members").unwrap();
    assert!(model < sets && sets < plugins);

    let section = set_section();
    for phrase in [
        "1. A set is opt-in.",
        "Recommend a set when the team has three or more implementers, or when any \
         member's class is `cross_cutting` or `concurrency_data_loss`.",
        "In an away-from-keyboard run, use a set only when the user's task text asks for one.",
        "2. Pick one model per family: the newest top-tier model of each family",
        "The `family` column says which family a model is.",
        "Use at least two families, and three when a third is reachable.",
        "A set has at most three readers.",
        "3. Say in the plan when a pick has no measured result for its seat",
        "The user confirms or swaps each pick.",
        "4. Set each reader's `harness` from its model's family",
        "set `effort` on every reader.",
        "5. Show the user the estimated money",
        "teamwire has no command that gives a model's tier, release date or price.",
        "6. Give every reader the same brief, and no reader a special focus.",
        "7. Launch the reconciler only after every reader has reported.",
        "8. The reconciler reads the reports under role names.",
        "9. Read the reconciler's summary",
        "\"Findings for <role>\"",
        "\"Findings for the lead\" and the \"Paraphrases\" section",
        "Do not read the readers' reports yourself.",
        "10. A set reads once. Never run a set, or a single reviewer, a second time on \
         the same diff or the same plan.",
        "11. When a reader cannot reach its model, carry on if two families remain.",
        "add no reconciler.",
        "12. For a reader on Claude Code, give the plugins map",
        "no memory feature that carries one reader's findings to another.",
        "`teamwire preset plan-review-set`",
        "`teamwire preset review-set`",
        "**The order of work for a plan-reviewer set.**",
        "**The order of work for a reviewer set.**",
        "renames the `set` label, all four roles and the report paths",
        "A planner set is a later step",
    ] {
        assert!(section.contains(phrase), "the set section lacks: {phrase}");
    }
}

/// The worked example is a spec for a reviewer set whose model ids are
/// placeholders: teamwire names no model for a set (ADR 0033).
#[test]
fn the_set_example_names_no_real_model() {
    let section = set_section();
    for placeholder in [
        "\"model\": \"<newest Claude model>\"",
        "\"model\": \"<pi id of the newest GPT model>\"",
        "\"model\": \"<pi id of the newest Gemini model>\"",
        "\"set\": \"revset\"",
        "\"harness\": \"claude-code\"",
        "\"harness\": \"pi\"",
    ] {
        assert!(
            section.contains(placeholder),
            "the example lacks {placeholder}"
        );
    }
    let lower = section.to_lowercase();
    for name in ["opus", "sonnet", "haiku", "fable", "gpt-", "gemini-"] {
        assert!(!lower.contains(name), "the set section names {name}");
    }
}

/// Each rule that allowed one reviewer, one review or no second review keeps
/// its meaning and gains the set: one review round, which may be one reader
/// or one set, and never a second round. Each place a single reader runs
/// says where a set takes its place.
#[test]
fn the_rules_of_one_review_round_gain_the_set() {
    let skill = flat(&example("skills/teamwire/SKILL.md"));
    for phrase in [
        // The shapes table.
        "one review round reads the finished diff: one fresh reviewer, or one reviewer set.",
        "Never a second review round on the same diff.",
        // "The run in order".
        "2. Plan reviewer, or a plan-reviewer set the user chose,",
        "One review round reads each finished diff: one reviewer, or a reviewer set the user chose.",
        // "Have a fresh member read the plan", "Once per plan".
        "the set takes the place of the plan reviewer, from `teamwire preset plan-review-set`",
        "One review round reads each plan: one plan reviewer, or one plan-reviewer set.",
        "Never review the same plan twice, with one reviewer or with a set.",
        // "Settle the open questions".
        "Ask whether the team uses a plan-reviewer set or a reviewer set",
        // "After the last wave", the start and step 3.
        "That round is one reviewer, or one reviewer set and its reconciler.",
        "Allow one review round, by one fresh reviewer or one reviewer set, then at most \
         two fix rounds by the owner, and never a second review round on the same diff.",
    ] {
        assert!(skill.contains(phrase), "the skill lacks: {phrase}");
    }
    for gone in [
        "one fresh reviewer reads the finished diff, then",
        "Allow one fresh review, then",
    ] {
        assert!(!skill.contains(gone), "the skill still says: {gone}");
    }
}

/// The spec fields and the roles name `set` and `quiet`. The setting is
/// `quiet`, never `silent`: the watch already prints `SILENT <role>` for a
/// member that stopped answering.
#[test]
fn the_skill_describes_set_and_quiet() {
    let raw = example("skills/teamwire/SKILL.md");
    let skill = flat(&raw);
    for phrase in [
        "- `set` puts a member in a set of readers",
        "- `quiet`: `\"quiet\": true` makes a member of any kind send no message",
        "The `quiet` setting makes a member of any kind quiet",
        "launch refuses `\"quiet\": false` on one of them.",
        "A planner in a later planner set is an `investigator` with `\"quiet\": true`",
        "Reviewers, plan reviewers, reconcilers, closers and every member with \
         `\"quiet\": true` send nothing",
        "every Claude Code reviewer, plan reviewer, reconciler, closer and investigator this map",
        "| reader of a set | Once the set's reconciler has reported.",
        "| reconciler | Once you have read its report and sent each owner its section. |",
        "The `family` column names each model's family",
    ] {
        assert!(skill.contains(phrase), "the skill lacks: {phrase}");
    }
    // The watch line `SILENT` is upper case, so the setting's name is
    // matched as written and the phrase in any case.
    for setting in ["`silent`", "\"silent\""] {
        assert!(!raw.contains(setting), "the skill names {setting}");
    }
    assert!(!raw.to_lowercase().contains("silent setting"));
}

/// The closing section and the reference show the money line, with a
/// made-up role and the model as `<vendor>/<model>`, and say that the
/// `model` label is pi's string unchanged, picked as pi picks it, with
/// examples only.
#[test]
fn the_skill_and_the_reference_show_the_money_line() {
    let line = "teamwire.member.cost{team=myteam,role=revb,kind=reviewer,\
                model=<vendor>/<model>,effort=high,task_class=judgement} 1.5878 usd";
    let skill = example("skills/teamwire/SKILL.md");
    let reference = example("skills/teamwire/reference.md");
    let (_, closing) = skill.split_once("## Closing a team down").unwrap();
    assert!(closing.contains(line), "{closing}");
    assert!(flat(closing).contains("read a missing line as not recorded, never as zero"));
    assert!(reference.contains(line));
    // The `model` label is pi's string unchanged. For a reply it is the
    // `responseModel` when that is a string, else the `model`, as pi keys
    // its own totals. Its shape does not tell the provider: the Amazon
    // Bedrock provider records `us.anthropic.claude-opus-5-5`, and an
    // OpenRouter reply to the alias `~openai/gpt-astra-latest` records
    // `openai/gpt-6.2-astra`. So the docs give shapes as examples only, and
    // the lead finds money by the role. The pi reader counts every line pi
    // counts toward its session totals, and puts the work of tools and
    // summaries under the fixed key `summaries`. OpenRouter's `auto` router
    // is gone as an example, because pi records the model that answered it
    // as the reply's `responseModel`.
    for phrase in [
        "The `model` label is the model string exactly as pi's session file records it, \
         unchanged.",
        "The `<vendor>/<model>` in the line above is only an example of that string.",
        "An assistant message counts under its `responseModel` when that is a string, and \
         under its `model` otherwise.",
        "The `responseModel` is the model that answered, such as `openai/gpt-6.2-astra` for a \
         reply that asked for the alias `~openai/gpt-astra-latest`.",
        "Another example is `us.anthropic.claude-opus-5-5` from the Amazon Bedrock provider.",
        "Find a member's money by its `role` label, not by a `model` label you guessed.",
        "A pi member's money and tokens include every line that pi counts toward its own \
         session totals.",
        "Those lines are pi's replies, pi's `usage` lines such as cache warming, and the model \
         work of tools and summaries.",
        "Money and tokens from a tool result or a summary appear under `model=summaries`, \
         because pi records no model for that work.",
    ] {
        assert!(
            flat(closing).contains(phrase),
            "the closing section lacks: {phrase}"
        );
    }
    let reference_flat = flat(&reference);
    for phrase in [
        "its `model` is the model string exactly as pi's session file records it, unchanged, \
         such as `us.anthropic.claude-opus-5-5` from the Amazon Bedrock provider or \
         `openai/gpt-6.2-astra` from OpenRouter.",
        "An assistant message counts under its `responseModel` when that is a string, and \
         under its `model` otherwise.",
        "The `responseModel` is the model that answered, such as `openai/gpt-6.2-astra` for a \
         reply that asked for the alias `~openai/gpt-astra-latest`.",
        "Find a member's money by its `role` label, not by a guessed `model` label.",
        "A pi member's money and tokens include pi's `usage` lines, such as cache warming.",
        "Money and tokens from a tool result or a summary appear under `model=summaries`, \
         because pi records no model for that work.",
    ] {
        assert!(
            reference_flat.contains(phrase),
            "the reference lacks: {phrase}"
        );
    }
    for (place, text) in [("SKILL.md", flat(&skill)), ("reference.md", reference_flat)] {
        for gone in [
            "A direct provider records a bare name",
            "a bare name such as `gpt-5` for a direct provider",
            "For an OpenRouter model that string is",
            "`<vendor>/<model>` for an OpenRouter model",
            "`auto` from OpenRouter",
            "`openai/gpt-oss-120b` from the direct Groq provider",
        ] {
            assert!(
                !text.contains(gone),
                "{place} still ties the label to a provider: {gone}"
            );
        }
    }
    assert!(flat(&skill).contains(
        "A pi id is the whole id that `teamwire models --harness pi` prints, with its provider \
         first, such as `openrouter/<vendor>/<model>`."
    ));
    // The old placeholder `<provider>` meant two strings. The ban covers
    // the places that used it: the set example with the sentence before
    // it, and the money line with its sentence in each file. A later,
    // unrelated `<provider>` elsewhere in the two files is allowed.
    let set_example = between(
        &skill,
        "This spec adds a reviewer set to the team `myteam`.",
        "\n```\n",
    );
    let skill_money = between(closing, "Read each member's token use", "never as zero.");
    let reference_money = between(
        &reference,
        "The counter `teamwire.member.cost`",
        "not by a guessed `model` label.",
    );
    for (place, text) in [
        ("the set example", set_example),
        ("the skill's money line", skill_money),
        ("the reference's money line", reference_money),
    ] {
        assert!(
            !text.contains("<provider>"),
            "a placeholder in {place} still reads <provider>"
        );
    }
    assert!(reference.contains("The counter `teamwire.member.cost`, unit `usd`"));
}

/// The text of `text` between `start` and the first `end` after it.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text.split_once(start).unwrap();
    let (inside, _) = rest.split_once(end).unwrap();
    inside
}

/// The reference lists every set warning launch prints, as the interface
/// doc names them, so a lead that meets one knows what to do.
#[test]
fn the_reference_lists_every_set_warning() {
    let cli = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/api/cli.md"),
    )
    .unwrap();
    let codes: Vec<&str> = cli
        .lines()
        .filter_map(|l| l.strip_prefix("| `set_"))
        .filter_map(|rest| rest.split('`').next())
        .collect();
    assert_eq!(codes.len(), 8, "{codes:?}");
    let reference = example("skills/teamwire/reference.md");
    let (_, section) = reference
        .split_once("## Launch warnings for a set")
        .unwrap();
    let (section, _) = section.split_once("\n## ").unwrap();
    for code in codes {
        assert!(
            section.contains(&format!("| `set_{code}` |")),
            "the reference lacks set_{code}"
        );
    }
    assert!(
        reference
            .contains("- launch prints a `warning: set_` line: \"Launch warnings for a set\";")
    );
}

/// An away-from-keyboard run uses a set only when the task text asks, and
/// the seat table covers every member of a set.
#[test]
fn the_afk_skill_keeps_a_set_off_unless_the_task_asks() {
    let afk = flat(&example("skills/afk/SKILL.md"));
    for phrase in [
        "A set of plan reviewers or of reviewers is off in an AFK run, unless the user's \
         task text asks for one.",
        "the plan reviewer or reviewer row covers each reader of the set, and the \
         reconciler row covers the member that joins their reports.",
        "| reconciler | reconciler, opus, xhigh |",
        "write each pick, whether it has a measured result for its seat, and its \
         estimated money into `afk/decisions.md`",
    ] {
        assert!(afk.contains(phrase), "the AFK skill lacks: {phrase}");
    }
}

/// Every place that counts the presets says seven shapes and five steps, and
/// the README's table names every preset.
#[test]
fn every_count_of_the_presets_says_seven_shapes_and_five_steps() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |path: &str| flat(&std::fs::read_to_string(root.join(path)).unwrap());
    for path in [
        "examples/README.md",
        "docs/requirements.md",
        "docs/conventions.md",
        "docs/api/cli.md",
    ] {
        let text = read(path);
        assert!(
            text.contains("seven team shapes and the five steps")
                || text.contains("seven team shapes and five steps"),
            "{path} does not count five steps"
        );
        assert!(
            !text.contains("three steps"),
            "{path} still counts three steps"
        );
    }
    let readme = read("README.md");
    for name in super::NAMES {
        assert!(
            readme.contains(&format!("| `{name}` |")),
            "README.md does not list {name}"
        );
    }
}

fn repo_doc(path: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

/// The research note quotes, word for word, each sentence of the older note
/// that is no longer true, and leaves the older note as it was.
#[test]
fn the_research_note_quotes_the_older_note_word_for_word() {
    let note = repo_doc("docs/research/2026-11-19-model-family-sets.md");
    let older = flat(&repo_doc(
        "docs/research/2026-11-03-elephant-goldfish-model.md",
    ));
    let (_, section) = note
        .split_once(
            "## 7. Sentences in the 2026-11-03 elephant-goldfish note that are no longer true",
        )
        .unwrap();
    let quotes: Vec<&str> = section
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("> "))
        .collect();
    assert!(quotes.len() >= 10, "{} quotes", quotes.len());
    for quote in quotes {
        assert!(
            older.contains(&flat(quote)),
            "not in the older note: {quote}"
        );
    }
}

/// The decision record states the twelve rules, adds to ADR 0034 and ADR
/// 0053, and supersedes nothing.
#[test]
fn the_decision_record_states_the_rules_of_a_set() {
    let adr = flat(&repo_doc(
        "docs/adr/0061-sets-of-readers-on-several-model-families.md",
    ));
    for phrase in [
        "Supersedes no record. Adds to ADR 0034",
        "and to ADR 0053",
        "A set is one review round, not a second review.",
        "The repository names no model for a set.",
        "No source measured a third reader",
        "No source built and tested a joined plan.",
        "A planner set is a later step",
        "docs/research/2026-11-19-model-family-sets.md",
    ] {
        assert!(adr.contains(phrase), "ADR 0061 lacks: {phrase}");
    }
    for rule in 1..=12 {
        assert!(
            adr.contains(&format!(" {rule}. ")),
            "ADR 0061 lacks rule {rule}"
        );
    }
}

/// Each figure the note takes from Song and from Greptile says what the
/// source measured, and the note keeps the paper's caveat on its own count.
#[test]
fn the_research_note_states_what_song_and_greptile_measured() {
    let note = flat(&repo_doc("docs/research/2026-11-19-model-family-sets.md"));
    for phrase in [
        "The mixed pair's gain over the two Claude reviews has a Holm-adjusted p of .006.",
        "Two GPT-5.4 reviews that saw only the artifact were compared with the mixed pair \
         on the 29 artifacts with no failed session.",
        "\"the classification is keyword-based and was not validated\"",
        "measured the recall of high-severity bugs",
        // Greptile's first figure: each value with the model and the group
        // the post gives it, the two gaps on the same pull requests, and the
        // fact that the post itself states no gap.
        "The post's first figure, \"Recall of high severity bugs\", sits under the heading \
         \"Each model finds more bugs in the other model's code\".",
        "On \"Claude Authored PRs\", \"Claude Opus 4.7\" scored 60.0% and \"GPT 5.5\" scored \
         62.0%. On \"Codex Authored PRs\", \"Claude Opus 4.7\" scored 53.7% and \"GPT 5.5\" \
         scored 50.5%.",
        "GPT 5.5 scored 2.0 points higher on Claude Code's pull requests, and Claude Opus 4.7 \
         scored 3.2 points higher on Codex's.",
        "The post itself states no gap in percentage points.",
        "On \"Claude Authored PRs\", \"Claude Opus 4.7\" scored 60.0% and \"GPT 5.5\" 62.0%.",
        // Song's mixed pair against two GPT-5.4 reviews: a gain that is not
        // significant, in the words and numbers of section 5.2.
        "The mixed pair scored 4.1 points higher, 82 of 145 planted errors against 76. The \
         paper finds that gain not significant, with a 95% confidence interval of -2.1 to \
         10.3 points and an adjusted p of .184.",
    ] {
        assert!(note.contains(phrase), "the note lacks: {phrase}");
    }
    // The old text tied Greptile's 2.0 and 3.2 to one model's recall on
    // the other model's pull requests. The ban covers that pairing only, so
    // a correct sentence may still give the two gaps.
    for gone in [
        "2 to 3 points more",
        "higher in the other model's pull requests",
        "gives no number for that claim",
        "did not beat them",
    ] {
        assert!(!note.contains(gone), "the note still says: {gone}");
    }
}

/// Launch compares briefs only between planned readers, and reads an
/// earlier reader's model from the record of its start. The set section
/// tells the lead to launch the readers together, gives the true reason for
/// the brief limit and where each brief is kept, and each list of the
/// warnings says the limit beside its code. Launch does keep every brief, so
/// no file may say that it stores none.
#[test]
fn the_two_limits_of_the_set_warnings_are_written_beside_them() {
    let section = flat(&set_section());
    for phrase in [
        "Launch every reader of one set from one spec file.",
        "Launch compares the briefs of planned readers only, the readers of the spec file \
         it launches. It never reads the stored brief of an earlier reader.",
        "never compares a reader added later with `--add` with an earlier one (`set_briefs_differ`)",
        "Launch keeps a copy of every member's brief at \
         `$TEAMWIRE_HOME/teams/<team>/briefs/<role>.md`, and the team's archive keeps the \
         copy after a close.",
        "run `diff` on their two brief files",
        "Launch pairs each reader of the spec file with the set's other readers, earlier \
         readers included. Launch skips an earlier reader that was removed or failed before \
         it reported.",
        "two launches at the same time can miss two readers of one family (`set_same_family`)",
    ] {
        assert!(section.contains(phrase), "the set section lacks: {phrase}");
    }
    assert!(
        !section.contains("with every other reader of the set"),
        "the set section still pairs a new reader with every earlier reader"
    );
    assert!(
        !section.contains("only between readers of the spec file"),
        "the set section still says the family check sees only the spec file"
    );
    let row = |text: &str, code: &str| -> String {
        text.lines()
            .find(|l| l.starts_with(&format!("| `{code}` |")))
            .unwrap_or_default()
            .to_owned()
    };
    let reference = example("skills/teamwire/reference.md");
    let cli = repo_doc("docs/api/cli.md");
    for (place, text) in [("reference.md", &reference), ("cli.md", &cli)] {
        let briefs = row(text, "set_briefs_differ");
        assert!(
            briefs.contains("never reads the stored brief of an earlier reader"),
            "{place}: {briefs}"
        );
        let family = row(text, "set_same_family");
        assert!(
            family.contains("two launches at the same time can miss this warning"),
            "{place}: {family}"
        );
    }
    let skill = example("skills/teamwire/SKILL.md");
    for (place, text) in [
        ("SKILL.md", &skill),
        ("reference.md", &reference),
        ("cli.md", &cli),
    ] {
        assert!(
            !flat(text).contains("stores no brief text"),
            "{place} still says that no brief text is stored"
        );
    }
}

/// The metrics doc states the pi reader's rule: every line pi counts toward
/// its own session totals counts once, and the work of tools and summaries
/// sits under `model=summaries`. The old rule, assistant messages only, is
/// gone from both rows.
#[test]
fn the_metrics_doc_states_which_pi_lines_count() {
    let metrics = repo_doc("docs/metrics.md");
    let row = |name: &str| {
        flat(
            metrics
                .lines()
                .find(|l| l.starts_with(&format!("| `{name}` |")))
                .unwrap_or_default(),
        )
    };
    let tokens = row("teamwire.member.tokens");
    for phrase in [
        "The reading counts each line that pi counts toward its own session totals, once.",
        "An assistant message counts under its `responseModel` when that is a string, and \
         under its `model` otherwise.",
        "The `responseModel` is the model that answered, such as `openai/gpt-6.2-astra` for a \
         reply that asked for the alias `~openai/gpt-astra-latest`.",
        "A `usage` line, which pi writes for work such as cache warming, counts under its own \
         model.",
        "A tool result, a compaction or a branch summary that holds a `usage` counts under \
         `model=summaries`, because pi records no model for that work.",
    ] {
        assert!(tokens.contains(phrase), "the tokens row lacks: {phrase}");
    }
    let cost = row("teamwire.member.cost");
    for phrase in [
        "A pi member's money is `usage.cost.total` of each line that its pi session file \
         counts, the same lines as for tokens, rounded per line to the nearest millionth.",
        "Money from a tool result or a summary appears under `model=summaries`.",
        "Each line's money counts under the same `model` as its tokens.",
        "The reader skips a line of any other type.",
    ] {
        assert!(cost.contains(phrase), "the cost row lacks: {phrase}");
    }
    for (place, text) in [("tokens row", &tokens), ("cost row", &cost)] {
        for gone in [
            "every assistant message once",
            "of each assistant message in its pi session file",
            "Only `message` lines hold a `cost` in real pi files",
            "An assistant message counts under its model.",
        ] {
            assert!(!text.contains(gone), "the {place} still says: {gone}");
        }
    }
}
