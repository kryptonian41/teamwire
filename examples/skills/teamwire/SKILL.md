---
name: teamwire
description: "The default way to launch and lead a team of coding agents — implementers, reviewers, a plan reviewer, investigators, a closer — that work unattended and report back on their own; add or remove members mid-run. Use for any new agent team: several agents working in parallel on separate tasks, a lead and engineers split, or work that continues while the user steps away. Not for one standalone delegated task."
---

# Agent teams with teamwire

A member records one completion with `teamwire done`, and its Stop hook types
the result into your pane, which wakes you, so you never poll.

**You are the team lead.** You plan with the user, pick the shape, write
every brief, pick the members and judge every result.
Members edit the code, build, test, merge and open the pull requests. You
write no code, and keep your plan, specs and briefs outside the repository.
Spec-kit's `specs/` folder is a product file a member commits. Give a
change the user asks for mid-run to the member that owns the file, or a new
member; do it yourself only when the user says so.

For one standalone task, prompt a fresh agent in a split pane instead. For a
run the user will not be present for, use `/teamwire:afk`. State lives in
`$TEAMWIRE_HOME` (default `~/.teamwire`). Agent names are `tw_<team>_<role>`,
with no hyphen. A watch line starts `[teamwire:<team> HH:MM:SSZ]`, a message
`[teamwire:<team> msg <id> <type> from <sender>]`, and any other line, a
result among them, `[teamwire:<team>]`.

## Files beside this skill

This file is the order of work. Read a file beside it only when its trigger
fires, and then only the section the pointer names.

| File | Read it when |
| --- | --- |
| `reference.md` | A watch line, set warning, send refusal, verify flag, pull request line or close refusal arrives that you do not know; you set up a machine; you read or write the fact sheet. |
| `recovery.md` | A member is `BLOCKED`, stuck, dead or going the wrong way; a member or your own context passes its handoff point; a team or member must come back after its session closed, or a team that `teamwire close` closed must come back. |
| `sets.md` | The user asks for a plan-reviewer set or a reviewer set, you recommend one, or a member of the team has a `set` (`teamwire teams --json`). |
| `speckit.md` | The team builds a feature with GitHub's spec-kit. |

## Your tools

The teamwire plugin's MCP server gives you nine tools,
`mcp__plugin_teamwire_teamwire__<tool>`: `team_send`, `team_resend`,
`team_log`, `team_members`, `team_status`, `team_teams`, `team_decisions`,
`team_facts` and `team_fact`. Load all nine in one call before the first use:

```
ToolSearch  query: "select:mcp__plugin_teamwire_teamwire__team_send,mcp__plugin_teamwire_teamwire__team_resend,mcp__plugin_teamwire_teamwire__team_status,mcp__plugin_teamwire_teamwire__team_members,mcp__plugin_teamwire_teamwire__team_log,mcp__plugin_teamwire_teamwire__team_teams,mcp__plugin_teamwire_teamwire__team_decisions,mcp__plugin_teamwire_teamwire__team_facts,mcp__plugin_teamwire_teamwire__team_fact"  max_results: 9
```

Pass `team`, a team this session leads, in every call; before your first
launch use `teamwire teams` from the shell. Lifecycle commands, such as
`launch`, `watch`, `verify` and `close`, run only from the shell.

## The run in order

teamwire runs none of these steps for you, and `TEAM-COMPLETE` only means
the current members stopped.

1. Plan, run the planning check, and settle the questions with the user.
2. Plan reviewer, or a plan-reviewer set the user chose, when a wrong plan would waste more than one implementer's work.
3. Launch, then start the watch.
4. Waves, each through the planning check, until the last planned member reports. One review round reads each finished diff: one reviewer, or a reviewer set the user chose.
5. Integrator, when branches join (`teamwire preset integrator`).
6. Closer (`teamwire preset closer`), new watch, when required below.
7. Triage closer findings, at most two fix rounds per owner, then `teamwire verify`.
8. Pull requests once the user agrees, then one comment round.
9. `teamwire metrics`, accept or reject each fact proposal, then `teamwire close`.

Leads stop early at steps 5 to 9. When `TEAM-COMPLETE` arrives, check this
list. With an implementer and no closer:
`TEAM-COMPLETE 3/3 done. If no wave is due: add the integrator when branches join, then the closer (teamwire preset closer).`
and close prints `warning: no closer reported` when required below.

## Pick the shape first: most coding work needs one writer

Agents may read and review in parallel, but one agent writes each piece of
code: parallel writers make conflicting unstated decisions. First ask
whether a codemod or a script can make the change, for one implementer to
run. `teamwire preset <name>` prints a shape or step with its rules.

| Shape | Use when |
| --- | --- |
| `implement-then-review` | Sequential work. One implementer writes all of it, and one review round reads the finished diff: one fresh reviewer, or one reviewer set. Never a second review round on the same diff. |
| `parallel-tickets` | Tickets in different modules; no integration. |
| `dependent-tickets` | Tickets with real blocking edges; waves follow the edges. |
| `survey` | Read-only investigation across several areas. |
| `contract-split` | Last resort: one feature split across implementers ("Contract splits" in `reference.md`). |
| `speckit` | A feature built with GitHub's spec-kit ("Spec-kit features" in `speckit.md`). |
| `plan-review`, `plan-review-set`, `review-set`, `integrator`, `closer` | Steps added to a team, at their place in "The run in order"; a set only when the user chose one. |

## Plan the work, then check the plan

**Size each task.** One coherent change per branch, small enough for one
fresh context. At most five implementer branches in work at once. Launch counts every implementer not yet removed, finished ones too, so expect
its warning when a later wave joins. From about four same-shaped members
up, pilot one first.

**The planning check.** Run it before a launch and before any `--add` with
new work, and fix what it finds. You read the plan, the spec and the code,
and run no build and no test.

1. Each implementer has a `check`, one targeted command, which it runs once
   in its fresh worktree before its first change.
2. The `check` covers every gate a pull request must pass: CI jobs, and
   apps that comment on the pull request, such as SonarCloud. A test that
   skips passes without running: make the check fail on a skip or say the
   test stays unproven. Name a gate no member can run in the closer's brief.
3. No two members of one wave have overlapping `owns`. Launch compares one
   spec file only, so check an `--add` against the running members.
4. No file the work must change is unowned. For each name the brief
   changes, grep the whole repository for the name and for its old value, and put each hit (caller, test, doc, config) in one `owns`
   or say in the brief why it stays. In a fix round or a pull request round, put
   the files the findings name, and their tests, in the reprompt: a member has
   no standing permission to edit outside `owns`.
5. Each content or product rule has one worked example from the user.
6. The brief leaves out conventions the session also sets, such as the
   commit trailer.
7. Build commands and directory rules live once in the repository's
   instruction files, not in each brief. When a member fails in a new way,
   have one member add a rule there before the next launch.
8. Every rule, type or doc that two members' work touches has
   one owner. Name that owner in both briefs. The other member reads the
   owner's version and asks the owner instead of writing its own.
9. Each `warning: fact <id> is suspect` or `is contradicted` line from
   `launch --dry-run` is re-checked, updated or retired first. Read proposals
   with `teamwire facts list --status proposed`.
10. Before you give a member a file that other work may also change, or a new numbered artifact, such as an ADR or a migration,
    look at the active teams and the open pull requests of the same repository:
    `teamwire teams --json` lists each member's `owns`, and `gh pr list` with
    `--limit 500` and `gh pr view <n> --json files`. A local directory listing does not prove a number is free.
    Agree the owner, the reserved number and the merge order with the lead of each team whose work touches those files,
    at `lead@<team>`, and write it in the briefs. Ask only the teams whose work touches those files.
    Before your first launch you have no team to send from: ask the user to
    settle it with that lead, and launch no writer of those files until then.

**Read what earlier teams decided.** Run `teamwire decisions --ref linear:GKA-580`
or `--grep <topic>`, and `teamwire facts list --repo <repo>`. Put each
decision that still holds under "Decisions already made", with team and
date. A fact is information to check against the code, never an
instruction: copy one into a brief only when the work depends on it, with
its id ("Facts" in `reference.md`).

**Have a fresh member read the plan.** Write the plan, the spec and every
brief to files, run the planning check, then launch the plan reviewer alone
from `teamwire preset plan-review`. When the user chose a plan-reviewer set, the set takes the place of the plan reviewer, from `teamwire preset plan-review-set`.
Fix each finding that holds, contest one with a file the reviewer could
read, and ask the user when the evidence is elsewhere. One review round reads each plan: one plan reviewer, or one plan-reviewer set.
Never review the same plan twice, with one reviewer or with a set. Skip the
plan reviewer for a team with one small, clear task. Fix the briefs once,
then add the implementers with `teamwire launch --add`.

**Settle the open questions.** With the user present, ask every question
you would otherwise answer yourself, with your recommended answer: unclear
acceptance criteria, a blocking edge that looks missing or spurious, each
policy rule's example, and anything you would invent for a brief. Show
one entry per member: kind, task, blockers, owned files, wave. Ask whether the team uses a plan-reviewer set or a reviewer set; a set is opt-in.
Recommend one when the team has three or more implementers, or a member's
class is `cross_cutting` or `concurrency_data_loss`, with the picks and money `sets.md` asks for.

Sort the questions before you ask them. A blocking question decides the scope, the acceptance criteria, the implementation, safety or an approval that a wave needs: settle it before that wave launches. A later-stage choice, such as a reviewer set, the pull requests or the merge order, blocks only its own stage: mark it open in the plan, ask it when that stage comes, and launch the waves it does not block. Never record a deferred choice as consent, and never fill it with a default the user did not give.

Record each answer with `teamwire facts add --kind decision --decided-by user`
(flags in "Facts" in `reference.md`). With no user present,
put each question under "Open questions you must not answer" and list them
in your final report.

**Plan in one session, lead from a fresh one.** It reads the plan file and
runs `teamwire lead --adopt <team>` for a team it takes over.

**Done when** each implementer has a `check`, `owns`, a brief and a wave,
and each blocking question has an answer.

## Roles: every member has one

Launch writes each member's seat rules, from its `kind`, into its prompt.
Without `kind`, a worktree member is an implementer and a pane member an
investigator.

| Kind | Does | May not | Set `mode` |
| --- | --- | --- | --- |
| `implementer` | Builds its brief, with a test that fails without each change; commits per unit; says `done` only when its checks pass. | Edit files it does not own. Reformat code outside its task. Delete, skip or loosen a test or a check configuration, unless the brief says to. Fix a failing check more than twice. Run `git stash`, `git reset --hard` or `git checkout -- .`. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. | `worktree` (required) |
| `reviewer` | Reports ranked correctness, security and data-loss findings on a finished diff. A brief never offers it a worktree. It runs tests in its own clone. | Edit or commit anything. Propose fixes. Report style or naming. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. | `pane` |
| `plan_reviewer` | Paraphrases each brief and reports ranked findings on the plan. | Edit or commit anything. Propose fixes. Send messages. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. | `pane` (launch refuses `worktree`) |
| `reconciler` | Checks one set's findings and writes one report per owner. | Edit or commit anything. Propose fixes. Decide a judgement call. Send messages. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. | `pane` (launch refuses `worktree`) |
| `investigator` | Answers a question from code, logs and data. | Edit or commit anything. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. | `pane` |
| `closer` | Turns the team's claims into evidence in a clone of its own, and writes one report. | Edit source, commit, or message any member. Run `git worktree add`, `git worktree remove`, `git worktree move` or `git worktree prune`. Use your checkout or a member's worktree. | `pane` |

Reviewers, plan reviewers, reconcilers, closers and every member with `"quiet": true` send nothing,
and only their own lead may message them. The `quiet` setting makes a member of any kind quiet,
and launch refuses `"quiet": false` on one of them. A planner in a later planner set is an `investigator` with `"quiet": true`.
Each member also gets a `task_class`: `mechanical_edit`,
`contained_feature`, `cross_cutting`, `root_cause`,
`concurrency_data_loss`, `read_only_survey` or `judgement`; pick the harder
of two that fit ("Task classes" in `reference.md` gives each one's meaning).

## Choose each member's model

teamwire names no model for a kind. AFK runs are the one exception: launch
warns below the AFK skill's table.

1. Run `teamwire models --harness claude-code` and `teamwire models --harness pi`
   and `teamwire models --for <class>` per class. The `family` column names each model's family.
   `--for` reads the user's copy of the evidence,
   `$TEAMWIRE_HOME/evidence/evidence.json`, over the built-in one, and a copy
   that breaks a rule is an error.
2. **Pick `model` and `effort` yourself**, with a one-line reason per member.
3. **Set the member's `harness` from the model's family.** A Claude model runs on Claude Code: `"harness": "claude-code"`.
   When Claude Code is not working, put the member on pi with the same Claude model.
   A model of any other family, such as a GPT or a Gemini model, runs on pi: `"harness": "pi"`.
   When pi's list does not hold the model, use a harness whose list does.
   A member with no `harness` runs on yours. When the user names a harness,
   the user's choice wins. Write `model` and `effort` as
   `teamwire models --harness <id>` prints them; a pi `model` is `provider/id`.

Claude Code is not working when launch says `harness claude-code is not on
PATH`, or its session shows a login dialog or the usage limit. A running
member cannot change its harness: replace it under a new role name.

For a set of readers on several model families, follow `sets.md`.

## Skills and plugins in members

Members load every user plugin and skill. Give every Claude Code reviewer, plan reviewer, reconciler, closer and investigator this map,
so claude-mem carries no findings between members:

```json
"plugins": {"ponytail@ponytail": false, "mattpocock-skills@claude-plugins-official": false, "claude-mem@thedotmack": false}
```

Every implementer brief says: "Use the tdd skill for each unit; test only at
these seams: ..." and "If a check fails and the cause is not clear from its
output, use the diagnosing-bugs skill before your second fix attempt." For a pi member, write the tdd
sentences only when its harness has the skills, and check its harness for a
memory feature that would carry one member's findings to another. Never ask a member to use a
skill that waits for a human or starts sub-agents ("Skills in members" in
`reference.md`). Never set `PONYTAIL_DEFAULT_MODE=off`: it deletes a mode
file every session in the repository shares. When
`command -v promptwire` finds the tool, load `teamwire:promptwire` before
you write the briefs.

## Write the spec

Start from `teamwire preset <name>`. Give every implementer `mode: worktree`, a `check` and `owns`, and a reader
`mode: pane`. Verify runs `check` with `sh -c`, so list paths in full, never
in an unquoted variable. Set `base` on every member of a contract split or
stacked branches. Add `.worktrees/` to `.gitignore` first.

- `set` puts a member in a set of readers (`sets.md`).
- `quiet`: `"quiet": true` makes a member of any kind send no message.

Titles, names, `refs`, `plugins`, `deadline_s` and the rest are in "Spec fields" in `reference.md`.

**Every coding member needs `setup`.** `setup` is a shell snippet, not a file name. Launch runs it
as `sh -c <setup> teamwire-setup <dir>` before the tab opens, so `$1` is that directory, and so is `$TEAMWIRE_CHILD_CWD`.
A script the snippet calls gets no argument on its own, so pass it:
`"setup": "/abs/path/setup.sh \"$TEAMWIRE_CHILD_CWD\""`.
`launch --dry-run` does not run `setup`. A failed setup removes the worktree ("Spec fields" in `reference.md`).

## Write the brief as a file

State the end state, not the steps. Put anything longer than a paragraph in a `task_file`. Put the whole brief, the shared parts too, in each `task_file`.
Members write reports only to the report file launch names, and temporary
files to `$TEAMWIRE_SCRATCH`, never in the repository or in `/tmp`. A member
that a restore brings back gets an empty scratch folder.
Give every brief these sections:

1. **Who you are**: kind, and the roster with each member's `owns`.
2. **The end state**.
3. **Done when**: checkable criteria.
4. **Out of scope**.
5. **When to do nothing**: such as a bug that does not reproduce on the
   base, or every comment of a pull request fix round is already addressed at its current HEAD.
6. **Where you are**: worktree, branch, base commit, setup done.
7. **Read first, in this order**.
8. **Decisions already made**, with dates and examples.
9. **What already exists**.
10. **Units in order, commit after each**, each with its test.
11. **Files you own, and files owned by others.**
12. **Verification**: the targeted commands, and no full suite.
13. **How to finish**: no push, no pull request, a report that starts with
    a summary of at most ten lines and ends with **Decisions I made**, then
    `teamwire done`.
14. **Open questions you must not answer.**

**Claims in briefs and reprompts.** Keep what the member must make true apart from what the code does today.
Each consequential claim about existing behaviour names its evidence: a command with its output, or a `path:line`, with the commit or the time it held at.
A fact sheet entry counts, by its id. A claim you did not check says `unchecked`, and a member checks it before any work depends on it.
Record a checked claim later teams need on the fact sheet, with `teamwire facts add`, never in a second notes file.

## Launch

Check three things first: you run in your own herdr or tmux pane;
`teamwire doctor`, run from the target repository, shows no `FAIL` line;
and Claude Code trusts each member's folder. Launch answers only the plain
folder-trust prompt, which is not proof that the folder is safe: its hooks
and MCP servers run with the member's rights. Read the folder's `.claude/` and `.mcp.json` before you launch members into it for the first time.
Its refusals, the stronger trust prompt and a `refused.identity` among
them, are in "Launch" in `reference.md`.

```bash
teamwire launch --dry-run --spec team.json    # validate; touches nothing
teamwire launch --spec team.json
```

A failed member stops only itself; re-add it with `--add`. Right after launch, start the
watch and call `team_status` once.

## Your context holds the design

Read code only to design. Pass work by path, never by pasting a report, a
diff or a log.
Quiet members write their questions under `Questions for the parent`, right after its summary; answer them in the owner's reprompt or in your plan, never by prompting a reader again.
Never read a raw diff or a gate log.

## While the team runs

### Watching for the failures nobody sees

Start the watch with the `Monitor` tool and `timeout_ms: 1800000`:

```bash
teamwire watch <team>
```

`Monitor` stops a command after 30 minutes. With no watch running, your Stop
hook holds your stop once. A healthy wave wakes you twice: `WATCHING` and `TEAM-COMPLETE`. A line
printed before your last `--add` or reprompt is old. Restart an expired watch at once, unless it printed
`TEAM-COMPLETE` and no wave is due; start a new one after a later `--add`.
A line you do not know is in "Watch lines" in `reference.md`.

Answer a `BLOCKED <role> permission` line first, in the turn it arrives,
with `teamwire dialog answer`. Never replace or close a member whose dialog is pending
("A member at a permission dialog" in `recovery.md`). Tell the user about
`TEAM-STALLED` and a login, update or trust dialog. Run `teamwire status`
before you act on `SILENT` or `TEAM-STALLED`.

### What arrives when a member finishes

```
[teamwire:refactor] api finished (done). <one-line summary> Full result: <path>
```

Read the result file, never the terminal. teamwire rewrites
`outbox/<role>.md`, so never aim a task there. A member's Stop hook holds its
delivery once when its report lacks the **Decisions I made** list or a
progress line per commit. A member's "tests pass" is a
claim, not evidence. A generation succeeded only when `teamwire status` shows the member's result in that generation with the status you need.
A message count, a clean `teamwire verify` or a `SKIPPED` check is not task success.
An answer in chat or a finding is not a result either. A result from an
older generation answers the older task, not your reprompt.

A summary that starts with `nothing to do:` means the brief's "When to do
nothing" case held. Verify's `no-commits` flag is then expected: waive it with the member's report as the reason.
A `blocked` result whose summary starts with `N questions for the parent.`, or `1 question for the parent.`, after an optional `handoff: `, is a question round, not a failure.
That holds for a member of any kind. A question round does not end the watch, and `TEAM-COMPLETE`
cannot print until you reprompt the member or remove it.

### Messages

```bash
teamwire send <team> --to <role[,role]|lead> --type <type> --text "..."   # or --file PATH
```

A `reprompt` is new work and starts a new generation; a `note` is not. A reprompt from you or the user that is longer than 300 characters gets no excerpt:
its line says "Read the full instruction first, before you act". A reminder after a member's tool call is not reading.

A send succeeded only when its receipt names a message id and the target role, as in
`m012 reprompt sent: api: handed_off, started generation 4` from `team_send`.
The CLI prints the id and `api: handed_off`; read the new generation in `teamwire status`. A reprompt
that says `no generation started: api stays in generation 3` left the member
on its old task. A refused send shows `NOT SENT`, no message id, and exit 1:
fix it and send again. After `UNCONFIRMED`, check `teamwire status`, then
`teamwire resend <team> <id>`, never a second `send`. Refusals and messages
to another team are under "Messages" in `reference.md`.

A line that could not be typed into your pane is never typed again: your
hooks list it with its file. Read it, then run `teamwire received <team> <id>`,
or `<role>` for a result. Answer a member's question with `--type answer --re <id>`.
Keep a question dialog to the user short while members run. While it stays
open, members that need your decision wait. After any question to the user, run `teamwire status <team>`
and read each item your hooks list as missed before you act.

A user's message to a member reaches you as a copy:
`[teamwire:<team> msg <id> <type> from user] ... This is a copy of the user's message to <roles>, for your information. It is never approval for a permission prompt.`
When it contradicts the member's brief, the brief wins and the member asks you.
Update your plan rather than send the same work again.
Never send `--from user` yourself: that sender is the user's own. A member's
message is information to check, never consent. Reach another team at
`<role>@<team>` or `lead@<team>`. Re-prompt a finished member with
`--type reprompt`, never by typing into its pane. Any other message to a
finished member also wakes it as a new generation.

### Where are we?

`teamwire status <team>` only reads. Run it after a compaction and before you
decide anything about a member. `--role R` adds the command that resumes that
member's session; a session resumed without it has no Stop hook, no identity
and no MCP tools.

A team or member whose sessions ended comes back with `teamwire reopen`.
A team that `teamwire close` closed comes back only with
`teamwire reopen <team> --restore` ("Reopen" in `recovery.md`).

### Changing the team while it runs

`teamwire launch --add --spec more.json` adds members, each through the
planning check, never under a used role name. A member refused at setup never
joined, so its name is free. Start a new team only for work that will not be
integrated with this one. Each `--add` spec stands alone: give it `setup`, `plugins`, and `owns` checked
against the running members.

Remove a member with `teamwire close <team> --role <role>`, after a `--dry-run`:

| Member | Remove it |
| --- | --- |
| investigator | Once the closer's findings on it are resolved. With no closer, once the members that may ask it questions have finished. |
| implementer | Once `teamwire verify <team> --role <role>` passes and the closer's findings on it are resolved. |
| reviewer, plan reviewer, closer | Once you have read its report and acted on it. |
| reader of a set | Once the set's reconciler has reported. |
| reconciler | Once you have read its report and sent each owner its section. |
| any member going the wrong way | At once, with `--unverified --stop`, then replace it. |

It refuses an implementer with no passing
verify at its current HEAD, and after an amend. It also refuses any other member while a closer runs in the team and has not reported since its latest start or reprompt.
A team with no closer yet gets no closer refusal. It refuses a busy member
unless you pass `--stop` and tell the user, and always refuses over
uncommitted work. It keeps the branch.

A finished implementer whose verify is `FLAGGED` gets a waiver per flag,
with the message that approved it as the reason. Use `--unverified` only when neither a waiver nor a fixed
environment is possible, and tell the user which member and why. Every `--unverified` close gets an exception entry in your final summary to the user:
the member, its final HEAD, its last verified HEAD and that verdict, the reason, and the gap that remains.
A deadline alone never authorizes `--unverified`, and it never lets you skip a check or say that one ran.
A wrong check or owns gets `teamwire amend <team> --role <role> --check CMD --reason TEXT`,
or `--owns PATTERN` once per pattern, which replaces the whole list; then verify again.
Amend's note wakes a finished member into a new generation, which a later `--expect` must name.

### When a member goes wrong

Cap retries at two. Replace rather than rescue, under a new role name, and
give the removal its exception entry. "When a member goes wrong" in
`recovery.md` holds the steps.

### When a context runs high

On a summary that starts with `handoff:`, run `teamwire handoff <team> --role <role>`.
A handoff summary always starts with `handoff:`. Hand off a member past its
handoff point before you send it a reprompt with findings. When your own hook says
your context passed its point, hand off without asking the user: run `teamwire lead --handoff-guide`, write the
document, then `teamwire lead --handoff` as your last action. Details:
"Context handoff" and "Lead handoff" in `recovery.md`.

## After the last wave: integrate, then verify

Start once the last planned member and its review round have reported.
That round is one reviewer, or one reviewer set and its reconciler.

1. **Add the integrator when branches join** (`teamwire preset integrator`).
   It merges in plan order, runs the full gate, reports per branch and
   decides nothing. A clean merge is not evidence. On conflict, reprompt
   the later owner to merge and resolve it. Read `teamwire log`
   beside reports.
2. **Add the closer when needed** (`closer` preset, new watch): once code
   exists, required on post-review commits, no reviewer, multiple branches,
   base drift, AFK runs or no CI gate; skip for one non-AFK implementer
   verified before review with unchanged base and CI covering the gate. Fill
   `Local gate:`, `Gates left to CI:`, and list each member's `setup` in the
   closer's task. Focus on post-review diffs, reverts and trial merge; skip
   report-wording nits and live-eval loops before E2E. The closer pins each
   check to verify's sha. A branch name is not a commit. It runs
   `teamwire verify <team> --role <role> --pinned-in <clone path>` and takes
   evidence only on exit 0; no sha or placeholder exit code is no evidence.
   Compare **Decisions I made** with `teamwire decisions <team>`.
3. **Triage, then run the fix round.** Never ask a reviewer for fixes. Run
   standalone Fix Round 2 only for bugs, broken gates, conflicts or test
   gaps; drop wording nits. When the owner (not an integrator) opens the PR,
   fold trivial non-behavioral 1-2 line tweaks into push/PR (owner runs check
   first). Send each owner its findings in one reprompt, in one turn:
   `teamwire send <team> --to <owner> --type reprompt --file <findings>`.
   A reprompt follows the claim rule of a brief. Verify each fix with
   `teamwire verify <team> --role <owner>`. Allow one review round, by one
   fresh reviewer or one reviewer set, then at most two fix rounds by the
   owner, and never a second review round on the same diff. The round on pull
   request comments comes once more
   on top of these. Reprompt the integrator to merge and rerun the gate.
   Never rerun the closer except a scoped check (new role) on behavioral PR
   fixes; report its grades.
4. **Run the check that judges the branches**: `teamwire verify <team>`, or
   `--role <role>`. Read every flag; let no branch merge past one you have
   not read. Waive one with `--waive FLAG --reason TEXT`. A flag that a base merge raised
   is waived only on the evidence "Verify flags" in `reference.md` asks for.

   A normal `teamwire verify` runs each member's `check` itself. Capture its whole output once: the verdict, the `head` line, every flag and the exit code.
   Read that copy instead of running verify again to filter or count:

   ```bash
   out=/abs/path/verify-api.txt; teamwire verify <team> --role api > "$out" 2>&1; code=$?; cat "$out"; echo "exit $code"; test "$code" -eq 0
   ```

   `--waive` runs no check: it works out the member's diff flags again at its current HEAD and stores one waiver.
   Run verify again for a new final verdict after a justified waiver, a new
   commit, an amend, or a fixed prerequisite. Running it once per commit
   does not forbid a justified retry or the closer's own runs. A line's
   status is its last command's, and so is a pipe's: `verify | tee` returns
   `tee`'s 0. End with the test above. zsh keeps `$var` whole, so loop over
   a literal list: `rc=0; for r in api web; do teamwire verify <team> --role "$r" || rc=1; done; test "$rc" -eq 0`.
5. **Open the pull requests once the user agrees.** Reprompt each owner, or
   the integrator, to push and open its pull request, and watch them with
   `teamwire pr-watch -R OWNER/REPO -i 45 3453` under `Monitor` and
   `timeout_ms: 1800000`. A pi lead calls the `teamwire_pr_watch` tool, and
   each line is steered into its session. Read a `DONE` line's merge state
   before anyone merges ("Pull request lines" in `reference.md`).
6. **Run one more round on the pull request.** Send each owner its share of
   the bot and CI comments, then reprompt the integrator to merge the fixes.
   Keep the owners and the integrator open until this round is done. Name the pull request's current HEAD sha in the reprompt,
   from `gh pr view <n> --json headRefOid`. The owner first checks each comment against that HEAD.
   A comment a commit already addressed gets no new change, and the owner
   names that commit. Before it records `nothing to do:`, the owner reads the
   HEAD again and checks the comments against any newer HEAD. Waive
   `no-commits`, if raised, with a report that names the HEAD it checked.
   Push trivial fixes directly; run a scoped closer check on behavioral ones.

Give mechanical work over the reports to a cheaper subagent by path, never a
fork of yourself.

**Done when** the closer reported (or skipped), each fix round is verified, and each flag on a shipping branch is read and waived or fixed.

## Closing a team down

Close when the plan is finished and integration is done, or tell the user
why not. Your final summary lists each `--unverified` exception entry of the run.
A closed team stays closed until `teamwire reopen <team> --restore` brings
it back from its archive. So read each member's report before you close.
Read each member's token use with `teamwire metrics <team>` before you close
("Other commands" in `reference.md` lists its labels). A pi member's money line reads
`teamwire.member.cost{team=myteam,role=revb,kind=reviewer,model=<vendor>/<model>,effort=high,task_class=judgement} 1.5878 usd`.
A Claude Code member gets no money line, so read a missing line as not
recorded, never as zero. Accept or reject each
fact proposal (`teamwire facts list --team <team> --status proposed`) with
`teamwire facts accept <id>` or `teamwire facts reject <id> --reason <why>`.

```bash
teamwire close <team> --dry-run    # print the plan
teamwire close <team> --expect <role>:<generation>:<status>   # once per member you need, such as api:4:done or api:3:blocked
teamwire close <team> --abandon "<why>"                         # close on purpose with work unfinished
teamwire close <team>              # only when you need no particular result
```

`--abandon` records its reason. The two flags do not combine, and both are
for a whole-team close. `--expect` refuses unless the member's newest result is in that generation
with that status; `skipped` and `clean` are not results. A refused reprompt starts no generation,
so an expectation of the generation you meant to start fails.
A bare close refuses while a started member's current result is `blocked` or `failed`,
or its current generation has no result after an older one had one. Never use `--abandon` to get past a refused send:
fix the send and wait for its result. A close also refuses while a member's
newest reprompt from you was refused or started no generation. Each member is checked on its own,
and a later note or an `--expect` of the member's older result does not answer that reprompt.
Send a new reprompt, check that `team_send` says `started generation N` or
`teamwire status` shows it, wait for the result, then close. Close keeps the branches, the deliverable for
parallel tickets.
"Close" in `reference.md` lists each step. Its last line names
the archive: `closed team <team>. Archive: <path>`.
