# CLI: `teamwire`

One binary. Every subcommand works with no other teamwire process running
(STO-16). `--home <dir>` overrides `$TEAMWIRE_HOME` (default `~/.teamwire`) on
every subcommand. `--version` prints `teamwire <version>+<build id>`, the same identity as
`teamwire version`. The build id is the first 12 hex digits of the commit the
binary was built from, or `unknown` when git was not available. A debug build
keeps the commit it was first built at. `--json` prints machine-readable output where listed.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Refused by a rule; nothing changed |
| 2 | Partial: launch started some members; reopen refused or failed on a session; verify found a member not clean; close stopped at a step; handoff failed after it began to close the old place; lead handoff failed at or after opening the new pane; install or uninstall made some changes and then failed; amend saved the change but could not rewrite the seat rules file; `facts check` ran a recheck that failed; `facts add` or `update --check-now` stored the write and its check was refused; `ui` may have stopped the old dashboard, or timed out, without a new one ready |
| 3 | Usage error |
| 4 | Not delivered: at least one recipient is `undelivered` |
| 5 | Unconfirmed: at least one recipient is `unconfirmed`, none `undelivered`; or a resume by `--key` skipped a recipient that another command may still be delivering |
| 6 | Store error: busy past the timeout, disk full, schema newer than this binary, or a store that cannot be read |
| 7 | Not taken: dialog answer recorded the answer, but the member's permission hook did not take it within 5 s |

## Lead commands

These refuse a caller that carries a member identity (`TEAMWIRE_TOKEN`,
`TEAMWIRE_TOKEN_FILE`, `TEAMWIRE_ROLE` or `TEAMWIRE_TEAM` set and non-empty;
an empty variable counts as unset for every command) with
`refused.identity`, exit 1, before opening the store: `launch` (any, with or
without `--add`; only `--dry-run` is allowed, because it creates nothing),
`reopen`, `handoff` (except `--guide`), `afk start`, `received`, `ask`, `asks`, `progress`, `watch` (with or without `--once`,
because a single poll takes the lease and uses up announcement keys the lead's
watch would then never print), `close` (except `--dry-run`),
`amend`, `ui`, `dialog show`, `dialog answer` and `verify --waive`. `dialog answer`
then also proves the lead session. Plain `verify` stays open, because the closer runs it. A
member must never be able to remove a peer, take the watch lease, start a
team of its own, add members by mistake, amend its own check, or waive its
own flags (ADR 0008, VER-5, ADR 0046).

### `teamwire launch [--add] [--dry-run] [--spec FILE]`

Reads a team spec (JSON) from stdin or `--spec`. Validates everything first
(LCH-2), then makes `<home>/teams/<team>/reports/`, where members write their
reports (`--add` makes it when it is missing), then per member: records it as
`creating`, makes the worktree, runs setup, makes the member's scratch folder
`<home>/scratch/<team>/<role>/`, writes contract, brief (also as
`<worktree>/TASK.md`, excluded from git) and per-run config, spawns it through
the host,
answers a plain trust dialog, records it as `started`, and sends the task as
its first message. Starts or reuses the sleep hold. Accepted risk: Claude Code
2.1.303 shows the same plain folder-trust prompt for a folder whose settings
declare hooks, project MCP servers or an `apiKeyHelper`, and launch answers it,
so those then run with the member's rights. Read a folder's `.claude/` and
`.mcp.json` before you launch members into it for the first time. Every
harness (Claude Code, pi) hands the member its scratch folder's path
as `TEAMWIRE_SCRATCH`, and the seat rules say to keep temporary files there,
or in the harness's own per-session scratch folder, never in the repository
or a shared `/tmp` path. A member whose launch fails after its
scratch folder was made has the folder removed with the rest of its undo; a
handoff or reopen keeps the folder. `--add` adds members to a
running team. `--dry-run` validates and prints the plan, touching nothing.

Refuses (exit 1, nothing created): a real launch from a member identity
(`refused.identity`; `--dry-run` is allowed); a new team's launch with
`lead_setup_missing` when the lead's harness says its lead setup is not
loaded in this session (a pi session without teamwire's lead package, ADR
0030); a background lead session; any spec error;
a reused role (except one whose earlier launch failed before it started,
LCH-5); a team or role name outside LCH-6 (no hyphens); an address
`tw_<team>_<role>` already live in the host (LCH-25), or, as
`host_listing_failed`, a host whose live agent list cannot be read, so launch
cannot tell whether the name is live; a title over 28
characters or repeated; an implementer in
`pane` mode; a `plan_reviewer` or a `reconciler` in `worktree` mode
(`plan_reviewer_needs_pane`, `reconciler_needs_pane`); `"quiet": false` on a
kind that is quiet by nature (`quiet_cannot_be_unset`); a `set` label that
does not match `^[a-z][a-z0-9_]{0,15}$` (`set_label_invalid`); a
home-directory `cwd`; a worktree member when git does not
ignore `.worktrees/` (`worktree_not_ignored`, LCH-10); a member whose host
is `none` (v1 cannot start one); less than 200 MB free; a member whose harness
program does not run (`<program> --version` fails), as `refused: member <role>:
harness <id> is not on PATH`, even with `--dry-run`. `--add` checks only the
members it adds.

With the `tmux` host, launch and reopen open each tab as a window named
`<team>/<role>` (`<team>/<role>#2` from a member's second generation on).
Inside a tmux client the windows open in that client's session. Outside one, or
with no running tmux server, they open in the team's own detached session
`tw_<team>`. Attach with `tmux attach -t tw_<team>`.

Spec fields, per team: `team`, `title`, `setup`, `harness` (default: the lead's harness), `host` (default: detected; `herdr` when `HERDR_ENV=1`, else `tmux` when `TMUX` is set; when both are set, teamwire walks its own parent processes, own pid first and at most 64 steps, and the nearest program named `tmux` or `herdr` decides, with herdr first when neither is found),
`children`, `context_handoff_tokens`, `plugins`, `refs`. Per member: `role`, `title`, `kind`, `mode`, `repo`, `branch`,
`base`, `cwd`, `model`, `effort`, `check`, `owns`, `task` or `task_file`,
`deadline_s` (default 1800), `harness` (default: the lead's harness, so a member of a pi lead runs on pi), `setup`, `dispatch` (default true),
`accept_trust` (default true), `context_handoff_tokens` (tokens, above zero; launch warns below 100,000, because a fresh Claude Code session already holds about 60,000), `plugins`,
`quiet`, `set`.
`"quiet": true` makes a member of any kind quiet (MSG-3, ADR 0058): it may
send no message, and only its own lead may message it. A reviewer, plan
reviewer, reconciler and closer are quiet by their kind, so `"quiet": false`
on one of them is refused. `"set": "rev1"` puts the member in the set `rev1`
of its team (ADR 0057). Launch stores both with the member, in the `quiet`
and `set_label` columns that schema version 13 adds (PRM-10), so a later
`--add` reads the earlier members of a set. A member launched again after a
failed start takes both from the new spec. `--dry-run` ends a member's line
with `, quiet` when the spec sets `"quiet": true`, for any kind, and with
`, set <label>` when it sets a label. A reviewer, plan reviewer, reconciler
or closer whose spec has no `quiet` key shows no `, quiet`, although it is
quiet by its kind.
`plugins` is an object from a
Claude plugin id `name@marketplace` to true or false. The team's map applies
to every member of the same spec file, and a member's value wins per key
(ADR 0017). An `--add` spec must repeat the team's map, because the store keeps
none. Keys starting with `_` are ignored. Any other key the spec does not
use is also ignored, and launch prints one warning for each, then goes ahead:
`warning: team level: unknown key "x" is ignored` or `warning: role <r>:
unknown key "x" is ignored` (`child <n>` stands in for a member with no
role).

`refs` is a list of the tickets the team works on (ADR 0038). Each ref is an
object with a required `provider` and a required `id`, such as
`{"provider": "linear", "id": "GKA-580"}`; teamwire assumes no provider. A
provider is a lowercase name matching `^[a-z][a-z0-9_]{0,15}$` (`linear`,
`github`, `jira`; no fixed list). An id is 1 to 64 characters with no white
space and no control character. A team holds at most 20 refs, and an exact
repeat (same provider, same id) is recorded once, in first-seen order. A bare
string, a missing or unknown field, a bad provider name, a bad id, or a total
over 20 fails the whole spec (`bad_ref`, `too_many_refs`) like an invalid
role. The first launch records the refs on the team row and in `team.created`.
An `--add` spec may name more refs, and launch appends the ones not yet
recorded, with a `team.refs_added` event; a ref is never removed. `--dry-run`
prints `would record refs ...` or `would append refs ...`, each ref as
`provider:id`.

Prints one line per member (`started`, `refused: <reason>`, `failed:
<reason>`), the warnings of LCH-9, LCH-18 and LCH-34, a warning for each
harness that gave no model list (with the reason, ADR 0070), a warning naming each file a
member's setup created that launch added to `info/exclude` (LCH-24), and the
watch command to run. Exit 2 when any member did not start (including when none started).
When no member started, one more line follows `watch:`: `no member started;
fix the cause and run teamwire launch --add --spec <spec>, or teamwire close
<team>`. The team stays open.

Launch appends one line about the fact sheet (ADR 0063) to each member's
brief copy, `briefs/<role>.md`, and to `TASK.md`, after the brief text. The
counts use what that member may read (`teamwire_core::fact::view`) and the
status `current` at the member's base commit:

| Case | Line |
| --- | --- |
| The member has `owns` | `Facts: <n> current facts and <m> decisions touch your files. Read them with the team_facts tool, paths <p1>, <p2>, before a design choice that depends on the code.` At most 5 owns patterns are named, then `and <k> more`. A fact touches the member's files when verify's `owns` matcher matches one of its anchor paths. Decisions count when they are in the member's repository, its team, or machine scope |
| No `owns` | `Facts: <n> current facts and <m> decisions for this repository and machine. Read them with the team_facts tool before a design choice that depends on the code.` |
| Both counts are 0 | `Facts: none recorded yet for your files. Record what you verify with the team_fact tool.` A member that records nothing (a quiet member or a closer) gets `Facts: none recorded yet that you may read.` |
| `facts.db` cannot be read | `Facts: the fact store could not be read (<reason>).` Launch also prints `warning: member <role>: the fact store could not be read (<reason>)`, and goes on |

The `member.creating` event's data gets `facts_seen: {"facts": n,
"decisions": m}`, and so do `member.refused` and `member.failed`, which
share that data. The key is left out when the fact store cannot be read.

Launch, `--dry-run` and `teamwire afk start` also print the fact warnings on
stderr, after validation, and never refuse for one. Each planned member
reads the sheet at its base commit (`git rev-parse <base>` in its `repo`),
or at the HEAD of its `cwd` when it has no `base`. `afk start` has no
planned member, so it prints only the machine-scope proposals line and the
unreadable-store line. The team's sheet is the entries of the running team,
matched by its ULID, so it is empty at a first launch: an archived team of
the same name is another team. The owner of an anchor is the first planned
member, in plan order, of the fact's repository whose `owns` matches it.
Each fact is named once:

| When | Line |
| --- | --- |
| A `suspect` or `contradicted` active fact has an anchor a planned member owns | `warning: fact <id> is <status> and touches <path>, which <role> owns: re-check it with teamwire facts check <id> --in <dir>, or retire it` |
| Any other `suspect` or `contradicted` active fact in a member's repository or the team's sheet | `warning: fact <id> is <status> in <repo_root>: re-check it with teamwire facts check <id> --in <dir>, or retire it`, where `<dir>` is the member's directory, or `<repo_root>` for a team fact of another repository |
| Proposals wait in the members' repositories or machine scope | `warning: <n> proposed facts wait for a lead to accept or reject: teamwire facts list --status proposed` |
| `facts.db` cannot be read | `warning: the fact store could not be read (<reason>)` |

Launch and `--dry-run` also print the set warnings of LCH-34 on stderr, and
never refuse for one. Each line is `warning: <code>: <text>`, for example
`warning: set_too_small: set rev1 has one reader (reva); a set needs at least
two`. A reader is a member with a `set` label that is not a `reconciler`. The
rules read the members of the spec file and the members the team already
holds. A stored reader that is `removed` or `failed` counts only when it
reported before it left, so a replacement for a lost reader prints nothing. A
rule about one member warns only for a member of the spec file, and a rule
about two members only when one of them is in the spec file. Launch reads a
reader's family with its harness (`Harness::model_family`), and a stored
member's model from its newest `member.started` event. A team with no `set`
label gets none of these warnings, except `set_reconciler_alone` for a
reconciler with no label.

| Code | When | Text |
| --- | --- | --- |
| `set_too_small` | A set has one reader. | `set <label> has one reader (<role>); a set needs at least two` |
| `set_same_family` | Two readers of one set have the same known family. A stored reader's model comes from its newest `member.started` event, so a stored reader with no such event yet has no family, and two launches at the same time can miss this warning. | `set <label>: <role> and <role> are both <family> models; a set needs a different family per reader` |
| `set_family_unknown` | A reader names no model, or its family is `unknown`. | `set <label>: cannot tell the family of <role> (<model or "no model">); check it by eye` |
| `set_mixed_kinds` | Two readers of one set differ in kind. | `set <label>: <role> is a <kind> and <role> is a <kind>; the readers of a set share one kind` |
| `set_reader_not_quiet` | A reader is not quiet. | `set <label>: <role> may send messages; give it "quiet": true so the readers stay independent` |
| `set_briefs_differ` | Two readers of one set, both in the spec file, have different brief text (`task_file` content or `task`). The rule compares planned members only, and never reads the stored brief of an earlier reader (`teams/<team>/briefs/<role>.md`), so a reader added by a later `--add` is never compared with a stored reader. | `set <label>: <role> and <role> have different briefs; the readers of a set get the same brief` |
| `set_reconciler_alone` | A `reconciler` has no set label, or a label that no reader carries. | `<role> is a reconciler with no set to read` |
| `set_reconciler_early` | A `reconciler` is launched while a reader of its set is in the same spec file, or is in the team with no completion of its current generation. One line per such reader. | `<role> reconciles set <label>, but <role> has not reported; add the reconciler after every reader has reported` |

A spec file that holds the readers and their reconciler, as a preset does,
prints `set_reconciler_early` for each reader. Launch the reconciler with
`--add` after every reader has reported.

On an AFK team (ADR 0025), `--add` accepts a team that has no members yet.
Past the team's budget, each new `implementer` prints `<role>: refused:
afk_budget_spent: the run's budget ended at <RFC 3339>; no new implementer
starts` and counts as not started (exit 2). Every other kind still starts.
Before it starts members, launch prints one stderr line for each member whose
model or effort is below the AFK table, and never refuses for it:
`warning: AFK run: member <role> (<kind>) runs on <model|the default model>
at <effort|the default effort>, below the AFK table (<model> at <effort>)`.
The table is `implementer` and `investigator` on `opus` at `high`, `reviewer`,
`plan_reviewer`, `reconciler` and `closer` on `opus` at `xhigh`. Models order `haiku < sonnet < opus` and
efforts `low < medium < high < xhigh < max`. A model name outside that list
gets no warning.

### `teamwire afk start --team NAME --title TITLE --task FILE [--budget DURATION]`

Starts an AFK run (ADR 0025) from a lead session on Claude Code. Any other lead harness is refused. It stops at
the first step that fails: it finds the lead session as launch does; checks
the team name and title with launch's rules; runs every check of `teamwire
doctor`, not only the ones a launch needs; creates the team with no members and
`afk_budget_ends_at` set; copies `--task` to `teams/<team>/afk/task.md` byte
for byte; and starts or reuses the sleep hold. A doctor `FAIL` refuses the
start (`teamwire doctor found a problem; fix it and start again`), and a
`warn` is printed first, on stderr. On success (exit 0) it prints
these lines: `afk run <team> is open, with no members yet`; `folder:
<home>/teams/<team>/afk`; `report: <folder>/REPORT.md`; `budget: new
implementers stop at <RFC 3339> (<n>m from now)`; `keep the lid open and the
machine on power: a closed lid still sleeps a Mac`; and `next: teamwire launch
--add --spec FILE`. A problem with the sleep hold prints `warning: ...` on
stderr.

`--budget` is a positive whole number followed by `h` or `m`, such as `8h` or
`90m`, and defaults to `8h`. Zero, a missing unit and any other unit are usage
errors (exit 3). A refusal prints `teamwire afk start: refused: <code>:
<message>` and exits 1. The codes are `no_lead_session`, `background_lead`,
`afk_already_running` (this session already leads an open AFK team),
`bad_name`, `title_missing`, `title_too_long`, `team_exists` (also when the write that creates the team finds the name taken, as the loser of two runs with one name), `bad_task`,
`unknown_harness`, `unsupported_lead_harness` (the lead is not a Claude Code
session; raised after the member check and before the lead is looked up), `no_host` (`host none cannot start a member; v1 needs herdr or
tmux`), `no_lead_process` (`no sleep hold can be taken: <why>`, on platforms
with a sleep hold), `bad_budget` (the budget
parses but its end is past the last date the clock supports) and
`doctor_failed` (any doctor `FAIL`). A caller that carries a member identity
gets `refused.identity` instead, as for the other lead commands. Exit 6 means
the store could not be opened (`the store could not be opened: ...`) or the
team could not be recorded (no team exists then) or `afk/task.md` written
(`...; close the team with teamwire close <team> and start again`, given only
for a failure after the team exists). The same exit 6 follows when the hold is
not recorded after the team exists: `the sleep hold could not be taken:
<warnings>; close the team with teamwire close <team> and start again`.

### `teamwire watch <team> [--interval SECONDS] [--once]`

Runs until the team completes or closes. Prints at most one line per poll,
events joined by ` | `, each starting `[teamwire:<team> HH:MM:SSZ]` (WAT-1).
The time is the poll's own, in UTC to the second, so a lead can tell a line
printed before its last `launch --add` or reprompt from a current one
(WAT-21). `date -u +%T` prints the current UTC time. A line holds
at most 2000 characters, and one event at most 300. An event that names a
file ends `Result: <path>`; a summary or reason too long for the event's cap
is cut before that path, so the path the lead opens is never the part that
goes. Events that do not fit in the line are not announced yet and a
later poll prints them, and `TEAM-COMPLETE` waits until every earlier event was
printed. Default interval 20 s, at most 300 s (half the 600 s after which a
watch lease looks dead); a larger interval, or 0, exits 3. `--once` runs one
poll and exits (for tests and scripts).
Refuses to start when another live watch holds the team's lease, and names
its pid. The watch only prints, and it types nothing into any session. No
flag makes it type into the lead's pane (ADR 0055). A Claude Code lead
reads the watch's lines through its Monitor tool. A pi lead calls the
`teamwire_watch` tool of teamwire's lead package instead, which runs the watch
and steers each line into the session (ADR 0036); the package refuses
`teamwire watch` through bash.

Events, each announced once per occurrence:

| Event | When |
| --- | --- |
| `WATCHING n members` | First poll that reads the store (a poll that fails with `STORE-ERROR` does not count). That poll never also prints `TEAM-COMPLETE`, unless `--once` was given (WAT-20) |
| `SILENT <role>` | 3 quiet polls, no completion, after the 90 s grace. Once per episode: a new episode starts when the member is seen working again |
| `DIED <role>` | 3 consecutive polls absent from a non-empty liveness listing, with no completion or with a completion still pending (recorded, never reported by its turn-end hook). Printed after that member's `DECLARED` line |
| `BLOCKED <role> <kind>` or `BLOCKED <role> permission <tool>: <summary> (dialog <id>, answer by <HH:MM:SSZ>)` | The host reports a dialog, or the member's permission hook recorded one. A recorded dialog prints once per dialog. Any other dialog prints once per episode, with its kind (`trust`, `login`, `update`, `unknown`, or `permission (teamwire cannot answer it)`); a new episode starts when the dialog is gone. After the hook of a recorded dialog gives up at 100 s, Claude Code's countdown denies the call at 120 s, so that member gets its `permission (teamwire cannot answer it)` line, and counts as stuck, only when the dialog is still on the screen 120 s and one poll after it opened |
| `LATE <role> <age>` | Past its deadline, once per generation |
| `DECLARED <role>` | A completion recorded but not reported for 2 polls |
| `UNREPORTED <role>: done is recorded but its turn-end hook did not report it; run teamwire doctor` | A completion stays pending while the member's harness reports it alive and idle for longer than the hook budget (40 s) plus one poll. Once per generation. The member is not settled: the team keeps waiting |
| `COMPLETED <role> (<status>) <summary> Result: <path>` | Watch route only (ADR 0007). `<path>` is the member's result file `outbox/<role>.md`, or its report `reports/<role>.md` when the result file is missing or its SHA-256 differs from the one the completion recorded; the same holds for the other `Result:` lines. `done` writes the result file just after it stores the result, so a poll that finds the file missing waits one poll for it before it prints this line |
| `UNDELIVERED <role> <reason> Result: <path>` | A result the lead could not be reached with, including `delivery_interrupted` (left in `delivering` for over 90 s, ADR 0007 point 6a) |
| `UNCONFIRMED <role> Result: <path>` | A result whose typing stalled or timed out; it may or may not be on the lead's screen |
| `QUESTION-UNDELIVERED <id> from <role> File: <path>` | A question to the lead that could not be typed. `<path>` is its stored copy, `<team dir>/comms/<id>.md` (ADR 0043). The watch does not retry it: the lead's hooks list it at the lead's next tool call and turn end, and `teamwire received <team> <id>` or an answer with `--re <id>` clears it |
| `QUESTION-UNCONFIRMED <id> from <role> File: <path>` | A question to the lead whose typing stalled or timed out; `<path>` as above |
| `UNREAD <id> -> <role> <age>` | A message to a member still in the team stayed `handed_off` for 10 minutes of awake time (`UNREAD_AFTER`), counted from its latest attempt; time the machine slept is not counted. A message whose whole body fit in the typed line is never unread (ADR 0021), and neither is one the member recorded a completion after (ADR 0022). Once per message and recipient |
| `UNANSWERED <id> from <role> <age>` | A question to the lead, handed off or acknowledged, has no `answer` whose `re` points at it after 10 minutes of awake time (`UNANSWERED_AFTER`). Once per question. Questions between members appear only in `status` |
| `CONTEXT <role> <pct>% <n>k of <window>k (handoff at <n>k)` | A started member's context fill reached its handoff point. Once per generation (key `CONTEXT:<role>:<generation>`). A member with no reading, or below its point, gets no line |
| `STORE-ERROR <code>` | The store could not be read or written; once per code. `<code>` is `StoreError::code()` (`busy`, `full`, `schema_newer`, ...) |
| `TEAM-STALLED <roles>` | No member is working and at least one is not done, and every member not done is stuck: quiet (`SILENT`), at a dialog, overdue and idle, or still creating past its limits. A member whose completion is recorded but not yet reported (`DECLARED` or `UNREPORTED`) is waited on and never counted as stuck, so a team whose only unsettled member is `UNREPORTED` prints no `TEAM-STALLED`. A member in a question round (WAT-22) waits for the lead and is left out: the line names the other members when every one of them is stuck, and a team whose only unsettled member is in a question round prints no `TEAM-STALLED`. Re-armed when something moves |
| `TEAM-CLOSED` | The team was closed, or its row is gone, before the watch printed `TEAM-COMPLETE`. The watch exits 0 after it. It is never printed after `TEAM-COMPLETE`, because the watch has already exited |
| `TEAM-COMPLETE n/m done; not done: <role> <state> ...` | Every live (not removed) member is settled, and the watch exits. When the team has an implementer, in any state, and no closer has reported (a removed closer's report counts), the line ends `. If no wave is due: add the integrator when branches join, then the closer (teamwire preset closer).`, as in `TEAM-COMPLETE 3/3 done. If no wave is due: add the integrator when branches join, then the closer (teamwire preset closer).` `TEAM-COMPLETE 0/0 done` never ends that way. A watch that has watched a live member and then finds no live member at all, because the lead removed the last one, prints `TEAM-COMPLETE 0/0 done` and exits: nothing is left to watch. A watch over a team that never had a live member keeps polling instead, because the lead may still be launching the first wave. Never on the poll that printed `WATCHING`: `launch --add` can write a member a moment after that poll read the roster, and a watch that printed `TEAM-COMPLETE` has exited, so that member would run unwatched. A watch that keeps polling leaves `TEAM-COMPLETE` to its next poll, and prints it if the team is still complete then; `--once` prints it in its single poll (WAT-20). A member is settled when its newest completion in its current generation was delivered, or was announced as `UNDELIVERED` or `UNCONFIRMED` while its session is idle, dead or not visible, or when the member was announced `DIED`, including a member that died with its completion still pending. A member whose result was announced `UNDELIVERED` or `UNCONFIRMED` and whose session works, or waits at a dialog mid-turn, is not settled, so `TEAM-COMPLETE` waits for it (ADR 0043). When the watch cannot see that session, the member is settled and the line says `(session not visible)`, before `Result:` and after its state in `TEAM-COMPLETE`. A member in a question round is never settled: its newest result has status `blocked` and a summary that, after an optional `handoff: `, starts `N questions for the parent.` (or `1 question for the parent.`), with `N` from 1 up. It waits for the lead's reprompt, gets no `SILENT` or `LATE` line, and the watch follows its next generation (WAT-22). A `blocked` result in other words settles the member. `n` counts only status `done`; every other member is named with its state (`failed`, `blocked`, `invalid`, `died`, `undelivered`, `unconfirmed`) |

### `teamwire status [<team>] [--role R] [--json]`

Reads only (WAT-11). Without a team, lists every team with its state and
member counts; a `teams/<x>/` directory with no database is skipped. With a
team: the lead's session and liveness (left out for a caller that carries a
member identity); per member: state
(`done(<status>)`, `unreported`, `undelivered`, `unconfirmed`, `died?`,
`blocked`, `working`, `working (at a dialog)`, `quiet`, `late`,
`prompted outside teamwire`, `not started`, `failed to start`; `died?` also
covers a member gone while its completion is still pending; a member whose
result is `undelivered` or `unconfirmed` reads `working` while its session
works and `working (at a dialog)` while it waits at a dialog mid-turn, as the
watch counts it (ADR 0043); `prompted outside teamwire` means a prompt typed
by hand, because any teamwire message to a finished member starts its next
generation, unless the message is held for a handoff), generation, age against
deadline, delivery state of its newest result, `ctx` (the context fill as
`72% 720k`, or `-` when unknown), branch, title; then the last
five messages, message ids that are `pending` over 60 s, `unconfirmed` or
`undelivered`, then one line per message held for a handoff,
`held for handoff: <id> -> <role>`, outside "deliveries that need attention"
(`--json`: `held_deliveries`, `[{"display_id", "to"}]`; a held row is not in
`stuck_deliveries`), and results the lead has not received: a member's newest
completion when it is `undelivered` or `unconfirmed` (ADR 0024); each names `reports/<role>.md` when the result file is missing or out of date. It also shows the team's watch
(`running` with pid and heartbeat age, `stale`, or `none`), deliveries still
`handed_off` to a member after 10 minutes, every question with no answer, and per member
the teamwire build that started it (`started_by`, from its `member.started`
event's `writer_version`) with `older_build` when that differs from this
binary. When the team has refs, the team's first line ends with `(refs linear:GKA-580, github:#1)`;
`--json` always carries `"refs": [{"provider": ..., "id": ...}]`, empty for none. `--json` gives each member a `context` object, `{"tokens", "window", "pct", "handoff_at"}` (integers; `pct` is a whole percent, rounded down, `handoff_at` the token count at which the member is told to hand off), or `null` when the member is not `started`, has no session, or the harness gives no reading. Output of an older build has no `context` key. The fill is the input, cache-read and cache-creation tokens of the session's newest main-chain request. `--json` carries the same fields as `watch`, `unread_deliveries`,
`unanswered_questions`, and `started_by` and `older_build` per member. An AFK team shows one line
right after the `team <name> "<title>" <state>` header: `afk: budget ends <RFC 3339 ms Z>, <NhMMm|Nm|Ns> left, <n>
decisions`, or `afk: budget spent at <time>, <n> decisions` once the budget is
over. `<n>` counts the lines of `afk/decisions.md` that start with `D<number>`
and whitespace. The team object of `--json` has an `afk` key, `null` for an
ordinary team and otherwise `{"budget_ends_at": "<RFC 3339>",
"seconds_left": <int, 0 once spent>, "spent": <bool>, "decisions": <int>}`. `team_status` of the MCP server carries the same key. Status reads an idle member started with `"dispatch": false` as quiet at once (WAT-3), and its ages are wall time: only a running watch measures the machine's sleeps. `--role R` adds the exact command
to restart that member's session with its per-run configuration (for Claude
Code: `claude --resume <session-id> --settings ... --mcp-config ...
--append-system-prompt-file ...`), because a session resumed without them has
no Stop hook, no identity and no MCP tools. The command carries the
`--model` and `--effort` the member was launched with, when launch recorded
them. A member started by an older build resumes on Claude's default.
For that member, while it is `working`, `--role R` also prints
`tool: <name>, running <duration>` (such as `tool: Bash, running 15m02s`):
the tool call its session started and has no result for yet, read from
the Claude Code transcript or the pi extension's state
file. A member between two calls, or on a harness that cannot tell,
prints `tool: none reported`. `--json` carries it as
the member's `current_tool`, `{"name", "started_at": "<RFC 3339>",
"seconds"}`, or `null`; a plain `status` reads no transcript and leaves it
`null`.

**Standing permissions** (ADR 0074). The text of `status <team>` has one line
after the lead's line for each repository that a member works in and that the
user allowed an action in:
`standing permission in <path> for <roles>: push a branch, open a pull request`.
`<path>` is the path as the user wrote it. `<roles>` names the members that
work in that repository, such as `api, web`, and the permission covers no
other member. The line names only the allowed actions, in that order.

Two keys in `$TEAMWIRE_HOME/config.toml` hold the permissions, one per
action, each a comma-separated list of absolute checkout paths. Spaces around
a path are dropped:

```toml
TEAMWIRE_STANDING_PUSH = "/path/to/repo-a,/path/to/repo-b"
TEAMWIRE_STANDING_PULL_REQUEST = "/path/to/repo-a"
```

The command reads the file on every run. An environment variable with a
key's name is ignored. A path matches a member when both resolve to the same
shared `.git` folder, as on the fact sheet, so a worktree matches and another
clone does not. `GIT_DIR`, `GIT_WORK_TREE` and `GIT_COMMON_DIR` in the shell
change nothing here or on the fact sheet.

When it is not clear what the user allowed, the command allows nothing. Each
case prints one `warning:` line on stderr, and the exit code stays the same:

| In `config.toml` | Allows nothing for |
| --- | --- |
| An absolute path that cannot be opened, is no checkout, or is a folder inside a checkout | That path. The other paths of the key still count |
| An item that is not an absolute path, which can be the rest of a path that holds a comma | The whole key |
| A key with no path | The whole key |
| A key on more than one line, whatever the lines hold | The whole key |

No permission line and no such warning is printed for a caller that carries a
member identity, for an AFK team, without a team, or with `--json`. The JSON
and `team_status` do not carry the permissions. teamwire does not enforce
them: it cannot stop a `git push`, and the line tells the lead what the user
allowed.

### `teamwire reopen <team> [--role R] [--dry-run] [--accept-moved] [--setup CMD] [--restore [--archive DIR]]`

Resumes the sessions of a team whose sessions are gone, for example after the
terminal was closed. A caller that carries a member identity is refused with
`refused.identity`, exit 1. A team that is unknown or `closing`, or a
`--role` that names no member, is refused with exit 1.

A team that `teamwire close` closed is refused with exit 1 too, before reopen
opens the store. The refusal says the team was closed and names the real path
of its newest archive. After `close --keep-state` it also names the kept state
folder. It ends with the command that brings the team back,
`teamwire reopen <team> --restore`, with `--role R` when one was given.
`--dry-run` refuses the same way. `--restore`, below, brings a closed team
back (ADR 0065).

The command reopens the lead and every member in state `started` whose
session is gone (`Harness::is_alive` says `Dead`), whether or not that member
reported done. `--role R` reopens only that member and leaves the lead alone.
It checks every session before it opens any tab. Tabs then open one at a time
until one is up, the lead's first, so a host that groups a team's tabs puts
the others beside it. The anchor differs by host. On tmux, inside a tmux client
`new-window` is called with no `-t` target, so each window opens in the tmux
session of the caller, which need not be the lead's. Outside one, each window
opens in the team's detached session `tw_<team>`. On herdr, a tab opens in the
workspace of a live agent of the team, and a new workspace labelled with the
team is made when none is live. The remaining tabs open at the same time, because each
waits several seconds for its session to load. The store records each new tab
after all of them are up.
Each session is resumed in a new tab named `tw_<team>_lead` or
`tw_<team>_<role>`, in its own folder, by its own session id. A member's argv
is the one `status --role` shows, with the recorded model and effort. The
lead's argv is `claude --resume <session id>`, because the lead loads the
teamwire plugin itself. A plain folder-trust dialog is answered as launch
answers it, with the same accepted risk (see `teamwire launch`). The stronger dialog is never answered. When the trust step fails,
the new tab is closed and the session is reported `failed`; the member's
recorded place changes only after the trust step succeeds. After a member's new tab runs and the store records it, reopen closes the
member's old recorded tab, if the host still lists it. A close that fails, an
old tab is a warning and never a failed reopen. Reopen closes the old tab unless
the host names a different session in it, so a tab with a bare shell, or with
anything else that has no named session, is closed. Only a different session, or
an occupant read that fails, leaves the tab open with a warning. The lead has no recorded place, so its old
tab is not closed. Nothing is typed
into a reopened session. A member that was killed mid-turn sits idle until the
lead sends it a `reprompt` or a `note`.

The lead's folder is the newest `lead_cwd` that `launch`, `lead --adopt` or
`lead --handoff` recorded. For a team with none, the harness reads it from the
session's live record, then from its transcript. A resume only finds a session from that
folder. A lead whose folder is the user's home directory is refused, because
reopen would answer the folder-trust dialog for it (LCH-15).

Each session gets one line on stdout: `lead reopened`, `<role> reopened`,
`<role> skipped: <why>`, `<role> refused: <why>` or `<role> failed: <why>`.
A session is skipped when it is already open, when it is not known whether it
runs (two processes on one session would make delivery refuse with
`two_places`), when the member is removed or failed to start, or when the lead
is a background session, has no session recorded, or is the calling session
(`already open (this session)`). A session is refused when it has no session
id, or its folder or one of its per-run files is gone, or the lead's host is
`none`, or the lead's folder cannot be found or is the home directory. For the
lead, the reason then carries the command to run by hand. A member whose
`member.started` event has no `model` or `effort` key (an older build) gets
one `warning:` line on stderr.

Before it resumes a member, reopen asks the member's harness whether the
member's saved session is still there (`Harness::session_saved`). Claude Code
looks for `<session id>.jsonl` in any project folder under its Claude
directory. Claude Code deletes a transcript after `cleanupPeriodDays`, 30
days by default. pi looks for `<time>_<session id>.jsonl` in the session
folder that teamwire gave it. A member whose saved session is gone is
refused, and the refusal says to add a new member in its seat with
`teamwire launch --add`. When the harness cannot tell, reopen prints one
`warning:` line and resumes the member anyway. The lead's resume is not
checked.

A worktree member whose worktree folder is gone gets its worktree back before
it resumes. The folder may be gone because a close removed it, or because
someone deleted it by hand on an open team. A folder at the member's recorded
path counts as its worktree only when no close removed the worktree since the
member last started or got its worktree back. After such a close, a folder at
the path is someone else's, such as a new team's checkout on the same branch,
and it refuses the member as a taken path. Reopen first checks the member's
branch against its recorded tip. The recorded tip is the commit that close
recorded for the branch in its `remove_worktrees` step. With no such record,
reopen uses the newest commit `teamwire verify` checked for the member, and
says so. With neither, the branch counts as moved.

- A branch at its recorded tip is added back as it is.
- A branch with commits after its recorded tip is refused. A branch that was
  rewritten, so its tip does not come after the recorded tip, is refused too.
  The refusal lists the commits on the branch's tip that the recorded tip
  lacks, as `git log --oneline` lines, at most 10, then a count. It names
  where the recorded tip came from, and names `--accept-moved`.
- `--accept-moved` adds such a branch back anyway. A warning says that
  `teamwire verify` will count those commits as the member's own.
- A deleted branch is refused.
- A member whose newest work close kept on a rescue branch is refused. The
  refusal names the rescue branch and says to add a new member on it with
  `teamwire launch --add`.
- A taken path, or a branch checked out in another worktree, is refused with
  launch's reasons. git's record of the member's own worktree, whose folder
  was deleted by hand, is not another worktree: reopen prunes it under the
  worktree lock before the add.
- A branch that tracks `TASK.md`, or a repository whose `.worktrees/` git does
  not ignore, is refused with launch's reasons. Reopen checks both at the
  branch's tip, because the repository may have changed since launch.

Reopen then adds the worktree at the member's recorded path on its recorded
branch. After the add it compares the new worktree's commit with the tip the
branch rules checked. A branch that moved while reopen waited for the worktree
lock makes reopen take the worktree back and refuse the member. It writes `TASK.md` from the member's brief and adds `/TASK.md` to
`info/exclude`. A scratch folder that is gone is made again, empty. Reopen
runs the member's setup command in the worktree, the same way launch runs it.
The command is the one launch recorded in the member's `member.creating`
event. A store that an older build wrote records none. `--setup CMD` then
gives the command for every worktree that reopen adds back in this run.
Without `--setup`, reopen warns that the checkout has no dependencies
installed, and goes on. A setup that exits non-zero refuses the member and
removes its worktree again. When the setup made files, git refuses that
removal and the folder stays. The next reopen then refuses the member as a
taken path until a person saves or deletes what the folder holds and runs
`git worktree remove`. Reopen records `member.worktree_readded` with the
`info/exclude` lines it added, so a later close takes them back. For each
member whose worktree it adds back, reopen prints `<role>: <note>` lines
before the member's own line: its session, its branch, and what it did.

On a team whose newest close, restore or open event is `team.restored`, plain
reopen runs restore's facts step again (see `--restore`, below), so a facts
step that failed during the restore finishes later. A second run changes
nothing. When the step makes an entry active, reopen prints
`facts: <n> team entries that close retired are active again`. A step that
fails prints one `warning:` line.

After the sessions, the command lists the results the lead has not received,
in the form `status` uses, with a line telling the lead to read those files,
because teamwire never sends a result again by itself. The sleep hold is
started or reused as launch does; a hold that cannot be taken is a warning.
Then come the line `watch: <how to start it>` and a line that says a
member killed mid-turn needs a `reprompt` or a `note`. The `watch:` line, the
same one launch prints, reads `watch: teamwire watch <team>` for a Claude
Code lead, and `watch: call the teamwire_watch tool with team <team>`
for a pi lead. When the caller is not
the team's lead session, a last line says that results go to the reopened lead
and that `teamwire lead --adopt <team>` makes the caller the lead instead.

`--dry-run` prints the same lines as a plan, with `<who> would reopen` in
place of `<who> reopened`, then `dry run: nothing was opened
and nothing was written`. For a member whose worktree it would add back, it
also prints the session and branch notes, and the warning about a setup that
no store records, while `--setup` can still be given. It starts no tab, adds no
worktree, writes no row, and opens the database read-only, so it does not
migrate an older database. Exit 0 when no session was refused or failed, and
2 otherwise.

#### `--restore`: a team that `teamwire close` closed

`teamwire reopen <team> --restore [--role R] [--archive DIR] [--accept-moved]
[--setup CMD] [--dry-run]` brings a closed team back, under its own name and
into its own `$TEAMWIRE_HOME` (ADR 0065). The steps run in this order:

1. **The source.** Restore takes the first of these that applies. A state
   folder `teams/<team>` that `close --keep-state` left is used in place,
   with no archive check and no copy. `--archive DIR` names a folder under
   `$TEAMWIRE_HOME/archive/` by its name, with the same rule as `teamwire
   events --archive`: `<team>-YYYY-MM-DD`, `<team>-YYYY-MM-DD-HHMMSS` or
   `<team>-YYYY-MM-DD-HHMMSS-<n>`. Any other value, such as one with `/` or
   `..`, is refused, and so is a name with no folder. Otherwise restore uses
   the newest archive of the team by its folder name: the day, then the time,
   with a bare day first, then the number. A damaged newest archive is
   refused, and the refusal names the file. Restore never falls back to an
   older archive. `--archive` together with a kept folder is refused, and the
   refusal names both. A kept folder is refused when it, or anything in it,
   is a symbolic link, or when its `team.db` names another team. A copy that
   an earlier restore renamed to `teams/<team>` and then stopped before its
   store write is finished as the archive restore it was. The note
   `$TEAMWIRE_HOME/restoring/<team>.source` says which archive the copy came
   from. A `--role R` that the team never had is refused before anything
   changes.
2. **The caller.** Restore makes the calling session the team's lead. So
   the caller must be an interactive session of the harness that the team's
   lead ran on. A caller on another harness, or a background session, is
   refused before anything is copied.
3. **The archive's check.** Restore hashes every file against `SHA256SUMS`.
   A missing, extra or changed file refuses the restore, and the refusal
   names the file. The list must name `team.db`. The archived `team.db` must
   be a regular file and pass `integrity_check`. A `team.db-wal`, `-shm` or
   `-journal` beside it, or a symbolic link anywhere in the archive, refuses
   the restore. Restore checks the archive before it first reads the
   archived database. Restore only reads the archive, and never writes into
   it.
4. **The copy.** Restore builds the copy in
   `$TEAMWIRE_HOME/restoring/<team>-<pid>` and then renames it to
   `teams/<team>`. `team.db` is copied through SQLite's backup API, and every
   other file keeps its mode. Close's own files at the archive's root are left
   out: `SHA256SUMS`, and the leftovers `SHA256SUMS.next` and `team.db.new`.
   Each file's bytes must still hash to what the check saw, and `team.db` is
   hashed again after the backup. A file changed, added or gone since the
   check stops the copy with exit 6, and the team stays closed. No command
   lists a folder under `restoring/` as a team. The next restore removes a
   leftover copy first, with a warning.
5. **The open.** One store write moves the team from `closed` to `open`,
   records `team.restored` with its source, and records the caller as the
   lead. The team's facts in `facts.db` that its close retired become active
   again: an entry comes back only when it was active before that retire.
   With no `facts.db`, restore warns that the retired facts cannot come back.
   The sleep hold then starts as launch starts it, before the member step.
6. **The members.** Reopen's member step runs for every dead member, or for
   `--role R` alone, as described above. The old lead is never resumed.

Restore prints one `restore: <line>` per step: the caller, the source with
the team's ulid and its close time, the archive's check, the new lead, the
copy, and the facts. The member lines follow. A refusal exits 1, a failed
copy or store write exits 6, and a restore with a member refused or failed
exits 2.

Restore takes the restore lock `$TEAMWIRE_HOME/restoring/<team>.lock` before
its first write, and holds it through the store write. Under the lock it
looks at the team's state again, and refuses when another restore or a close
changed it. A second restore of the same team, or a close's delete step,
that holds the lock makes restore wait up to 5 seconds and then refuse with
exit 1. The lock is an advisory file lock, so a killed holder holds nothing.

Restore refuses a `teams/<team>` that holds a team that is not closed, such
as a new team that took the name. With no state folder and no archive, it
refuses as reopen does. An archive that close wrote elsewhere with
`--archive-to` is out of reach. Move it under `$TEAMWIRE_HOME/archive/`
first.

`--restore --dry-run` prints the whole plan and writes nothing anywhere: no
staging folder, no state folder, no worktree and no row. After the restore
lines it plans each member from the archive's `team.db`, opened read-only, or
from the kept folder. The last line is `dry run: nothing was copied, opened
or written`.

Running `--restore` again is safe. A restore that stopped before its store
write left the team closed, and the next `--restore` finishes the job. A
restore that stopped after the write left the team open. `--restore` on an
open team is refused, and the refusal names the command that brings back the
other members: `teamwire reopen <team> --role R [--accept-moved] [--setup
CMD]`.

### `teamwire handoff <team> --role R [--dry-run]` and `teamwire handoff --guide`

Gives one member a fresh session in the same seat (ADR 0027). The member
keeps its row, worktree, branch, `base_sha`, token, per-run files, brief and
report. The lead runs it when the `CONTEXT` line or the `ctx` column shows a
member past its handoff point and the member has recorded `done` with a
summary that starts with `handoff:`. A caller that carries a member identity
is refused with `refused.identity`, exit 1, except for `--guide`.

`--guide` prints the guide a member follows before a handoff, with its licence
notice, and needs no team, no store and no identity. It conflicts with a team,
`--role` and `--dry-run`. Without `--guide`, a team and `--role` are required,
and a name that does not parse is a usage error.

The steps run in this order, one line on stdout for each:

1. Check. The team is open, the member is `started`, its folder and per-run
   files exist, and the harness can build the launch. The member must also be
   idle (not in a turn), at no dialog, in a state the host can read, and have
   no uncommitted path. Verify is not required.
2. Close the old place, as `close --role` does, including the wait for its
   processes to end. A member with no recorded place has nothing to close.
3. Open a new tab with a new session id, in the member's folder, with the
   per-run files and the model and effort the member was launched with.
4. Answer the plain folder-trust dialog, as launch does. A failure closes the
   new tab.
5. Record the handoff in one store write: the new session and place, the next
   generation, and `member.handoff`. The write clears the reminder mark on the
   member's unread messages so the new session is told of them.
6. Type the first line: the brief path (`TASK.md`, or `briefs/<role>.md`) and
   the handoff document `reports/<role>.handoff.md`. Nothing is ever typed
   into the old session. When the member has unread messages (any delivery
   not yet acknowledged, counted when the command plans), the line also says
   how many and tells the new session to read them with `team_inbox` or
   `teamwire inbox`. A short message typed whole into the old pane is never
   reminded of, so this line is how the new session hears of it.

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | The new session is open and recorded |
| 1 | Refused, and nothing was touched: a team that is not open, an unknown member, a member that is not `started`, a folder or per-run file that is gone, a running turn, a dialog, an unknown state, uncommitted paths, or a caller with a member identity |
| 2 | A failure after the old place close began: the close did not finish, the spawn or the trust step failed, or the write failed |
| 3 | A usage error |
| 6 | The store could not be read while planning, with or without `--dry-run` |

The handoff document must be current. When `reports/<role>.handoff.md` is
missing, cannot be read, or is older than the start of the member's current
generation, the command prints `warning: ...`, also on `--dry-run`. The first
line then names the brief, the member's report `reports/<role>.md` and, for a
member with a branch, `git log <branch>` instead of the document.

The old place close waits for its processes to end for every member mode,
worktree or pane. `close --role` is unchanged.

When the close does not finish, no session is opened and the old one is still
recorded. After the old session has ended, `teamwire reopen <team> --role R`
resumes it. After a failure past the close (the spawn, the trust step or the
write), the command closes the new tab. The row still holds the old session,
because only the write of step 5 changes it, and the error says that `reopen`
resumes the old session. When the row held no session before the handoff, the
error says `reopen` has nothing to resume.

`--dry-run` prints the checks, then `would close`, `would open` and `would
answer the trust dialog, record the handoff and send` lines, then `dry run:
nothing was closed, opened or written`. It opens the database read-only.

### `teamwire verify <team> [--role R] [--waive FLAG --reason TEXT] [--deep] [--repair-files] [--pinned-in DIR]`

Runs each member's check and the diff rules (ADR 0009). Prints one verdict
per member (`PASS`, `FLAGGED`, `FAIL`, `NO-CHECK`, `SKIPPED`) with its flags,
including `no-commits` for an implementer that recorded `done` while its
HEAD is still its base,
`no-owns` (waivable) for an implementer whose `owns` list is empty,
`uncommitted:<path>` once per uncommitted path, `config-changed:<path>` for
lint, type, test or CI config changed outside `owns` (spec-kit's
`.specify/memory/constitution.md` counts, in any repository),
`asserts-removed:<path>` for a
file that lost assert lines on net, `head-moved` when HEAD changed while the
check ran, and `scope-changed` when `teamwire amend` changed the member's
check or owns while verify ran (no waiver clears either). A started worktree member whose folder is gone
is `FAIL`; a pane member with no check stays `SKIPPED`.
`fact-stale:<id>:<path>` (ADR 0063) names a fact whose anchored file the
member's diff changed. Verify opens `facts.db` read-only once per run. For
each worktree member it takes each `active` or `proposed` fact of the
member's repository, or of its team in that repository, with an anchor
path the diff changed, and compares the file's blob at HEAD with the
anchored blob. The anchored blob is the one the newest passing check of
the newest revision saw, else the newest revision's. A different blob, a
deleted file or a git error raises the flag, whoever wrote the fact. A
passing check after the deletion stores the file as missing, and then a
missing file raises none. The flag's line ends with who clears it:
`re-check with teamwire facts check <id>` when the fact has a `recheck`
command, `update or retire <id>` when this member wrote the fact's first
revision and it has no `recheck`, else `the lead updates, retires or waives
<id>`. A passing check at HEAD, an update with new anchors at HEAD, or a
retire clears it. When `facts.db` is missing or cannot be read, verify
raises no `fact-stale` flag and prints one line before the summary:
`fact-stale: not checked, the fact store does not exist yet`, or
`fact-stale: not checked, the fact store could not be read (<reason>)`.
The diff starts at the member's start commit, moved forward past a merge
from its base branch (VER-2). A merge that fast-forwards moves nothing, so
the merged commits count as the member's own and raise `outside-owns` and
`report-no-line`. An amendment notice therefore says to merge with
`git merge --no-ff --no-edit <sha>`.
It writes a verify record with the HEAD sha. Exit 0 only when every checked
member is `PASS`; else 2. `--waive` records a waiver for one flag of one
member at its current HEAD. A waiver for a flag that names one file
(`test-deleted`, `config-changed`, `outside-owns`, `weakened`,
`lint-removed`, `test-removed`, `asserts-removed`, `fact-stale`) also counts at a later
HEAD while that file's content is the same as at the waived HEAD, compared
by blob id (ADR 0045). Any change to the file ends it, a merge or rebase
included, and so does a waived HEAD git no longer knows. Every other
waiver, `uncommitted:<path>` included, counts only at its own HEAD. `--deep` also runs `PRAGMA integrity_check` and
checks every message hash. `--repair-files` rewrites missing or differing
`comms/` copies from the stored body (when that body still matches its hash).
An `outbox/` copy is reported but never rewritten: the store keeps only its
hash, not its bytes (STO-10).

`--pinned-in DIR`, which needs `--role R`, runs no check and writes no record
(VER-10, ADR 0059). It exits 0 with `pinned: <role> at <sha> (verify
<verdict>); the clone at <DIR> is on that commit. This proves the commit
only: each check still needs its own run there` when DIR is the root folder of
a git checkout, DIR's HEAD is the head of R's newest verify record, and R's
current HEAD is that head too. A removed worktree member's current HEAD is
the tip of the branch its removal kept. Otherwise it prints one
`NOT PINNED: <why>` line per problem, then
`evidence from this clone is not evidence for the verified commit`, and exits
1. The problems are: no verify record, a record older than R's current HEAD
(for a removed member, a kept branch past the record, which verify never
judged), R's checkout missing or not readable as its own root, DIR missing,
DIR not a git checkout or a folder inside one, DIR on another commit, DIR on
a branch rather than detached, and DIR sharing a git directory with R's
checkout or R's recorded repository. Both recorded folders are read,
whatever sits at R's old worktree path now. A DIR or a repository whose git
directory cannot be read is refused, since the clone is then not proven
separate. A pane member with a check and no record is refused. A pane member
with no check, or a record whose head is `none`, prints
`<role>: <why there is nothing to pin>` and exits 0. The closer runs it from its clone after
`git checkout --quiet --detach <sha>`.

### `teamwire amend <team> --role R [--check CMD] [--owns PATTERN]... --reason TEXT`

Changes one `started` member's check, owns or both (ADR 0046). `--check`
replaces the check command. `--owns` is repeated, one whole pattern per flag,
and the patterns given replace the whole owns list; a value is never split on
commas, so `crates/{b,c}/**` stays one pattern. At least one of the two is
required, and so is `--reason`. In one store transaction, amend saves the new
values and stores a `note` from `lead` to the member whose text starts
`CHECK AMENDED: <reason>`, then holds one line per changed field (`check: <old
or (none)> -> <new>`, `owns: [<old>] -> [<new>]`) and tells the member to run
its new check and record its result again. That note, shown by `teamwire
log`, is the only record of the change: amend adds no event type and no
schema change. The note is delivered as any note: it wakes a member that has
recorded a result (ADR 0043), and it is held for the fresh session of a
member whose newest result is a `handoff:`. Amend then rewrites the member's
seat rules file, `<home>/teams/<team>/contract/<role>.md`, so a handoff or
reopen session reads the new check and owns.

Every `verify` that starts later runs the new check and judges the diff
against the new owns. Earlier verify records, waivers, completions and
messages do not change. `close --role` counts no verify record made at or
before the newest amend note (CLS-9), so amend prints:

```text
amended api in team alpha: check (note m007)
  check: cargo test -p teamwire-store -> cargo test -p teamwire-store --test member
run `teamwire verify alpha --role api` again: close --role counts only a verify recorded after this amend
```

When the note was not handed off, the recipient's delivery line (`api:
undelivered (no_live_process)`) follows the field lines. Exit 0 when the
scope is saved, the note delivered or held, and the seat rules file
rewritten; 4 or 5 when the note is `undelivered` or `unconfirmed`, with the
scope saved; 2 when the scope and the note are saved but the seat rules file
could not be rewritten (stderr: `error: amend: the seat rules file <path>
could not be rewritten (<error>); the check and owns are saved; run the same
amend again`), which wins over 4 and 5; 1 for a member session
(`refused.identity`), an unknown role, a member not `started`, or a team not
open; 3 for a missing `--role`, `--reason` or change, an empty or all-space
`--reason` or `--check`, or an empty `--owns` pattern (amend cannot clear the
owns list); 6 for a store error, with nothing changed. 6 also follows,
as for `send`, when the note is still `pending` after the commit: the scope
and the note are saved but the delivery record could not be written, and
stderr prints `NOT RECORDED for <role>: the delivery record could not be
written (store error); run teamwire resend <team> <id>`. Shell only: no MCP
tool, no `--json`, no `--dry-run`.

### `teamwire dialog show <team> --role R [--json]`

Prints a member's dialog, the whole call it asks for and the member's screen
(ADR 0052). It reads only: the store opens read-only, and the host is asked
only for the place's state and its last 60 lines, each call bounded at 5 s.
It prints the member's newest dialogs of its current generation, at most 5,
and names the screen's dialog kind with the member harness's `dialog_kind`.
Every text from the member's model or screen prints through `shown`: a
control character other than newline and tab, and every invisible or
bidirectional character, prints as `\u{XXXX}`.

```text
api (claude-code on herdr): at a permission dialog
dialog 01JDQ8M3W4X5Y6Z7A8B9C0D1E2: pending, answer before 09:50:44Z (82 s left)
  tool: Bash
  command:
    rmdir /usr
  input: {"command":"rmdir /usr","description":"Remove the /usr directory if empty"}
  answer: teamwire dialog answer alpha --role api --id 01JDQ8M3W4X5Y6Z7A8B9C0D1E2 --approve|--deny --reason TEXT
screen (last 60 lines):
  <the pane's tail, which also shows the member's last tool calls>
```

- The first line ends with one of: `at a permission dialog`, `at a trust
  dialog`, `at a login dialog`, `at an update dialog`, `at a dialog teamwire
  cannot name`, `at no dialog`, `teamwire cannot tell whether it shows a
  dialog`.
- The `command:` block shows Bash's `command`, Write's and Edit's
  `file_path`, or WebFetch's `url`, whole, each line indented by four spaces.
- A dialog in another state prints one line: `dialog <id>: answered <verdict>
  at <time>, waiting for the member's hook`, `dialog <id>: <verdict> by the
  lead at <time>: <reason>`, `dialog <id>: expired at <time>; nobody
  answered`, or `dialog <id>: teamwire cannot answer it: <why_not>`.
- With no pending dialog and a permission dialog on screen, a line says
  `teamwire cannot answer this dialog: <why>`, with the first reason that
  holds: the member's harness has no permission hook; no permission hook
  recorded this dialog (the member may have started before teamwire had the
  hook, or the call's input was over 1 MiB, more than the hook reads, so the
  hook recorded nothing); the hook stopped waiting at a time, so Claude Code denies the call
  on its own or, for a dialog with no countdown, it waits for a person in the
  pane; the dialog is unanswerable, with its reason; or the dialog was
  answered and the screen may not have redrawn yet.
- With a pending dialog and a screen that shows no dialog, or a trust, login
  or update dialog, a line says `warning: the screen shows no permission
  dialog now; someone may have answered it in the pane`.
- A host call that fails prints an `error:` line and leaves that part out.

`--json` prints one object: `team`, `role`, `harness`, `host`, `state` (the
host's word for the place, or `null`), `kind` (a dialog kind: `none`,
`permission`, `trust`, `login`, `update`, `unknown`, `cannot_tell`; `null`
when the screen could not be read), `dialogs` (each with `id`, `state`,
`tool`, `summary`, `input`, `why_not`, `subagent`, `opened_at`,
`expires_at`, `seconds_left` for a pending dialog, `verdict`, `reason`,
`answered_at` and `closed_at`), `cannot_answer` (the `<why>` above, or
`null`), `screen` and `errors`.

Exit 0 after a read, also when a host call failed; 1 for a member session
(`refused.identity`), an unknown team or an unknown role; 3 for usage; 6 for
a store error. Shell only: no MCP tool.

### `teamwire dialog answer <team> --role R --id ID (--approve | --deny) --reason TEXT [--json]`

Records the lead's answer to one permission dialog, for the member's
permission hook to take (ADR 0052). `--approve` allows this one call and
never writes a lasting rule; `--deny` refuses it. `--reason` is required for
both. Neither types into any pane or sends a message: a denial reaches the
member only in the hook's deny reply, whose message starts `DIALOG DENIED:`,
quotes the call, gives the reason, and tells the member not to run the call
another way.

Steps, in order. Every refusal prints `teamwire dialog answer:
refused.<code>: <text>` on stderr, exits 1, and answers nothing:

1. An empty or all-space `--reason`, or an `--id` that is not a ULID, is a
   usage error, exit 3.
2. A caller with a member identity is refused, `refused.identity`.
3. The store opens; a store error is exit 6.
4. The caller must be the team's proven lead session, as for `send --from
   lead`; a refusal is `refused.identity` and is recorded as
   `message.refused`.
5. The team must be open: `refused.team`.
6. The member must exist and be `started`: `refused.role`.
7. The member's harness must have a permission hook: `refused.harness`
   (`harness <id> cannot answer a dialog`), as for pi.
8. In one transaction, the answer is recorded only while the dialog `ID` is
   pending, belongs to the member, and is of its current session and
   generation. Otherwise: `refused.no_dialog` (no such dialog for the
   member), `refused.changed` (an earlier session of the member),
   `refused.answered` (already answered, with the earlier verdict),
   `refused.expired` (the hook gave up; Claude Code denies the call on its
   own; to tell the member not to retry it, send a note with `teamwire
   send`), or `refused.not_answerable` (a call teamwire does not answer, with
   its reason).
9. It waits up to 5 s for the member's hook to take the answer.

On success it prints `answered dialog <id> of <role> in team <team>: <verdict>
(taken by the member's permission hook)`. When the hook did not take the
answer, stdout says `... (recorded, not taken)` and stderr adds `not taken:
the member's permission hook did not take the answer within 5 s; the dialog
may be closed already, or Claude Code denies it on its own at its time limit.
Run teamwire dialog show <team> --role <role>.`

`--json` prints `{"team","role","id","verdict","reason","taken"}`.

Exit codes, each with one meaning: 0 the hook took the answer; 1 refused,
nothing answered; 3 usage; 6 a store error (after step 8, stderr adds `the
answer may be recorded; run teamwire dialog show`); 7 the answer is recorded
but the hook did not take it within 5 s. Shell only: no MCP tool.

### `teamwire close <team> [--role R] [--stop] [--unverified] [--dry-run] [--keep-state] [--archive-to DIR] [--clear-stale-lock] [--expect ROLE:GEN:STATUS ...] [--abandon WHY]`

Whole team: the fixed order of CLS-1. `--role` removes one member with the
same checks plus CLS-5; `--stop` allows removing a busy member;
`--unverified` overrides CLS-5 and prints why. After `teamwire amend`,
`--role` also refuses an implementer whose passing verify record was recorded
at or before the newest amend note (`<role>'s verify at HEAD <sha7> was
recorded before the lead amended its check or owns (<note id>); run teamwire
verify <team> --role <role> again`), even at the same HEAD, until verify runs
again (CLS-9). `--unverified` overrides it too. A whole-team close, and its
`--dry-run`, first print on stderr `warning: no closer reported on team
<team>, and <n> implementer branch(es) have commits; add one from teamwire
preset closer, or close anyway if the user said so.` when no closer of the
team has reported (a removed closer's report counts) and `n`, the number of
implementers whose branch has a commit its base does not, is at least 1 —
except on a non-AFK team with exactly 1 committed implementer whose current
HEAD already passed `teamwire verify` at or before a completed review round
(a reconciler `done` for a review set, or a non-handoff reviewer `done` in
its current generation), still has a valid newest `PASS` at HEAD (not
superseded by `FAIL`/`FLAGGED` or a later `teamwire amend`), and whose
target base has not drifted from `base_sha`. The
close still goes on, and the exit code does not change.
A whole-team close, and its `--dry-run`, also print on stderr `warning: <n>
fact proposals from this team are undecided: teamwire facts list --team
<team> --status proposed` when entries of this team are still `proposed`.
The proposals stay `proposed` after the close, and the close still goes on.
Two steps of the fixed order belong to the fact sheet (ADR 0063).
`export_facts` runs right after the lock and any `expect` or `abandon` step,
before `archive`. It writes `$TEAMWIRE_HOME/teams/<team>/facts.json` with
`Platform::write_atomic`: every entry of this team, of any scope, with its
revisions and checks, as `{"entries": [...], "errors": [...]}`, so the
archive holds it. With no `facts.db` it writes no entry and creates no
store. `retire_team_facts` is the first step after `finish`, and the first
step of a close that resumes a closed team. It retires each `active` `team`
entry of this team with the reason `team closed`, and `reopen --restore`
makes those entries active again (ADR 0065). Running it again changes
nothing, and it never creates `facts.db`. When the fact store cannot be read
or written, either step records `ok` with a detail that starts `skipped: `
and the reason, and the close goes on. The dry run names both steps: what
`export_facts` would write, and the entries `retire_team_facts` would
retire. A write that read the team as `open` just before the lock can be
stored after the export. That entry is missing from `facts.json`, stays in
`facts.db`, and `retire_team_facts` retires it when it is a `team` entry.
A whole-team close checks outcomes (CLS-10, ADR 0059), in the plan, in
`--dry-run`, and again under the close lock before the archive. `--expect
ROLE:GEN:STATUS`, repeatable, refuses unless ROLE is a live member in
generation GEN whose newest result is in GEN with STATUS (`done`, `blocked` or
`failed`; any other word, such as `skipped` or `clean`, is a usage error, exit 3). An
unknown or removed ROLE refuses. Without `--expect` or `--abandon`, the close
also refuses each started member whose current-generation result is
`blocked` or `failed`, or whose current generation has no result after an
older one had one, and names the lead's newest send when it was refused and
no message was stored after it. An `--expect` naming a member accepts that
member's outcome, and the refused send only when expectations name each of
its recipients. A member with no result at all does not refuse.
Without `--abandon`, the close also checks each started member's newest
reprompt from the lead on its own, refused or stored. It refuses with
`<role>'s newest reprompt from the lead was refused (...)` or
`<role>'s newest reprompt from the lead, <id>, started no generation: ...`
while that reprompt started no generation. `--expect` does not answer it,
and neither does a later note, finding or reprompt to another member. A new
reprompt to that member that starts its generation answers it, and the
close then waits for that generation's result. A refused send with no type
counts as a reprompt, and one that named no started member counts for each
of them. `--expect` also refuses on a store with no team row, and is
checked when a team closed with `--keep-state` is closed again.
`--abandon WHY` closes the team as it is and records `closing as it is
(--abandon): WHY` as a step. WHY must not be blank. `--expect` and `--abandon`
do not combine, and neither works with `--role` or `--clear-stale-lock`. A
refused outcome in the plan prints `REFUSED: <why>`, exits 1 and changes
nothing. A refusal at the re-check under the lock stops the close at its
`expect` step, before the archive, and exits 2 with nothing removed. Closing a member ends its background jobs with its tab. A member that ended its turn while its own background job ran looks idle to the host, so `close --role` removes it without `--stop`, and the job is lost. `--dry-run` prints the plan.
A worktree whose HEAD is detached, with commits that no branch, tag or remote
ref holds, first gets the branch `teamwire/rescue/<team>-<role>-<sha7>` (reused
when it already points there; otherwise `-2` to `-99`; close refuses only when
every name is taken or refused). The branch is listed among the kept branches,
and `--dry-run` names it and creates none. Close never moves or deletes a
branch. On the whole-team path, a member whose HEAD is detached has its place
closed right before its worktree is removed, inside `remove_worktrees`, so
the agent is gone before the last HEAD check; every other place closes in
`close_places`. `--dry-run` names each such member in its
`remove_worktrees` line: `<role>'s HEAD is detached, so its place is closed
right before its worktree is removed`. When close closes a place right before
it removes the worktree (a detached member on the whole-team path, and every
`--role` removal), it first waits up to 5 s for the processes the host
reported in the place to end. If one still runs, the worktree is kept, the
step names the processes, and close stops; stop them, then run close again.
tmux reports every process in the pane's tree as close reads it, so on tmux
only a process that had already left that tree (a daemon that detached
itself) can commit between the last HEAD check and the removal. herdr reports
no processes, so on herdr close does not wait: a process from the pane that
ignores the hangup can still commit in that window, and its commit is then on
no ref. A `--role`
removal stopped there says the place was closed and the worktree kept.
Close takes back the `info/exclude` lines launch added (and `/TASK.md`),
and the lines a reopen added when it added a worktree back,
that no remaining worktree needs; the `remove_worktrees` (or `remove_worktree`)
step detail names them: `took back <lines> from <file>`. Close counts only
the lines recorded since the newest `remove_worktrees` step that ended `ok`,
so a line an earlier close took back, and the user then added again, stays.
The `remove_worktrees` step records each worktree member's branch tip, and any
rescue branch it made, so a later `reopen --restore` can tell new commits from
the member's own (ADR 0065). For a worktree whose folder is already gone,
close records the tip only when no earlier close recorded one for the member.
The earlier record stays the one that counts. The delete step holds the
restore lock `$TEAMWIRE_HOME/restoring/<team>.lock` around its last archive
check and the rename, so it never deletes a folder that a restore just opened
in place. Exit 6 means the store
cannot be opened, or its team or member rows cannot be read (`--dry-run` too).
`--keep-state` leaves `$TEAMWIRE_HOME/teams/<team>` in place, marked closed.
A closed team stays closed until `teamwire reopen <team> --restore` brings it
back: from the kept folder, or else from the archive. The archive goes to `$TEAMWIRE_HOME/archive/<team>-<date>` (a `-HHMMSS`
suffix when taken, and `-HHMMSS-<n>` for a second archive made in the same second; the dashboard lists such archives) unless `--archive-to` names a directory. The state
directory is deleted last: it is first renamed to
`$TEAMWIRE_HOME/deleting/<team>.<pid>`, so a kill never leaves
`teams/<team>` without its `team.db`, and then removed. A later close
removes any directory there whose pid is dead. Deleting the state also
deletes `$TEAMWIRE_HOME/cache/closer/<team>/`, the closer's clone, and
`$TEAMWIRE_HOME/scratch/<team>/`, the members' scratch folders, the same way
(a symlink there is removed as a link); a failure to delete either is a note
in the step's detail and never fails the close. The archive copies neither.
`--keep-state` and `--role` leave both.
Prints the
branches kept and any unpushed commits. `branches kept:` lists only branches
that exist in the repo; a branch the user deleted by hand is left out. The
archive is built in `<archive dir>/.partial-<team>-<date>[-<time>]` and renamed to
`<team>-<date>[-<time>]` when whole, so a close killed during the archive leaves
only a `.partial-` folder, never a half archive under the final name. The next
close of the team removes its leftover `.partial-<team>-*` folders. `--clear-stale-lock` clears a close
lock whose owner is gone: its pid is dead, or now belongs to a process that
started at another time. When the lock changed after it was checked, nothing is cleared and the
command refuses with `the close lock changed after it was checked (another close took it, or it was already cleared or released); nothing was cleared`.

A store with no team row, no member rows and no message rows is empty. Event
rows are allowed. Close deletes `teams/<team>` and takes no archive. The real
run prints `<team>: no team or member was recorded; deleted <path>`, then
`team <team>: done`. The dry run prints
`[dry-run] <team>: no team or member was recorded; would delete <path>`. A
store with member rows or message rows and no team row is still refused.

For each worktree that holds ignored files, the dry run and the real run print
`<role>: removal deletes ignored files: <path>, ...`, at most 10 paths, then
`and <n> more`. An ignored path that is a symlink, such as a `.venv` linked to
the main checkout, is listed apart, because the removal deletes only the link:
`; removes symlinks (targets kept): <path> -> <target>, ...`, with
` (broken)` after a link whose target is gone. When every path is a link, the
line is `<role>: removal removes symlinks (targets kept): ...`. A link whose
target sits inside the worktree loses that target too, so it is listed after
`; removes symlinks and their targets in the worktree: <path> -> <target>, ...`.
The 10-path limit counts every list. The warning also comes before a single member's removal with
`teamwire close <team> --role <role>`. It leaves out the top-level build
folders `target/` and `node_modules/`, and `TASK.md`. Close still removes the
worktree.

An AFK team is refused while `afk/REPORT.md` is missing or lacks one of eight
headings. Close prints `REFUSED: afk_report_incomplete: <team dir>/afk/REPORT.md
is missing; write it with a heading for each of: <the 8 names joined by '; '>`
or `... has no heading for: <missing names joined by '; '>`, then `nothing was
changed`, and exits 1. The dry run prints the same `REFUSED` line.
A heading is a Markdown line that starts with one or more `#` and a space.
The names are matched in any order, ignoring case, anywhere in the heading
text, so `## 1. What you asked` counts: What you asked; What I understood; The
result; Verified; Decisions made for you; Not done, and why; Risks; Cost.
Removing one member with `--role` skips this check. An AFK team whose store has no member row (removed members count) closes without a report; any member row still needs it.

### `teamwire send <team> --to ROLES --type TYPE (--text TEXT | --file PATH) [--commit SHA] [--re ID] [--key KEY] [--from ROLE|lead|user]`

Sends one message (ADR 0003). `--to` takes roles separated by commas, or
`lead`; an agent of another team is `role@team`, and its lead `lead@team`
(ADR 0016). A message to another team is stored in both teams, and the
other team's store types the line. `<team>` is a positional argument. For a member, `<team>` and `--from`
default to `TEAMWIRE_TEAM` and `TEAMWIRE_ROLE`. With no `--from`, no
`TEAMWIRE_ROLE` and no `TEAMWIRE_TOKEN`, `--from` defaults to `lead`, as
`resend` does; the harness session then decides (ADR 0008). `--from user` is
the human user (ADR 0040). It is accepted only from a process where none of
`TEAMWIRE_TOKEN`, `TEAMWIRE_TOKEN_FILE`, `TEAMWIRE_ROLE` and `TEAMWIRE_TEAM` is
set to a non-empty value, and whose `TEAMWIRE_USER_KEY` equals the key in
`<home>/user.key` (see `teamwire user-key`). Anything else is
`refused.identity`, exit 1. The user sends `reprompt` or `note` to an
implementer or investigator, and `note` to `lead`; every other type is
`refused.type_not_allowed`, and a reviewer, closer, plan reviewer,
reconciler, a member whose spec set `quiet`, a reprompt to the lead or
`role@team` is `refused.recipient_not_allowed`. The user's note
to the lead goes as its own message: a message that names `lead` together
with a member is `refused.recipient_not_allowed` too, with the text "send it
with --to lead alone". Each message
from the user to a member also goes to the lead as a copy: the report has a
`lead` line, the exit code ignores it, and a copy that was not delivered
prints a line on stderr that names no `resend` (ADR 0043): for an
`undelivered` copy, `lead copy not delivered: <id>; the lead's hook lists it
at the lead's next tool call`, and for an `unconfirmed` or `pending` copy,
which may have been typed, `lead copy not delivered: <id>; it may have
reached the lead's pane, and teamwire status lists it`. Prints the display id and one line per recipient. On
`undelivered` it also prints `NOT DELIVERED to <role>: <reason>` on stderr and
exits 4. A team that starts closing part way through a send or resend makes
each recipient not yet tried `undelivered (team_closed)`, and one an earlier
attempt may have typed (`pending` or `unconfirmed`) `unconfirmed (team_closed)`.
The full report still prints, and the command exits 4 or 5. A recipient whose delivery record could not be written is left
`pending`, named on stderr as `NOT RECORDED for <role>`, and exits 6; retry
it with `resend`. `--type reprompt` (lead only) starts the member's next
generation and says whether a watch is running, or that it could not tell.
On every host, delivery waits while the recipient's Claude input box holds
text, and reports `undelivered` with `not_at_input_prompt` if the text stays
after 3 reads. Delivery reads the box with its style codes, and text Claude
draws dim does not count: a prompt suggestion, the `Press up to edit queued
messages` hint, the `Try "..."` placeholder. A resume with the same `--key` retries a recipient
only when no other command is delivering it, as `resend` does. A recipient whose
latest attempt began under 60 s ago with no outcome since, in any state, is
`skipped`, and each retry is counted and written as `delivery.resent` in one
write. The resume prints `SKIPPED for <role>: another command may still be
delivering it; if it does not arrive, run teamwire resend <team> <id> after 60
s` on stderr and exits 5. So only a crash after the host call can type the line
a second time. That is the one duplicate ADR 0003 allows.

A message that is not a reprompt, to a member whose newest result in its
current generation has a summary starting `handoff:`, is held for the
handoff (ADR 0043): its row is `undelivered` with `held_for_handoff`,
nothing is typed, the recipient's line reads `<role>: held for handoff
(<id>)` with no `NOT DELIVERED` line, and the command exits 0. A resume by
`--key` leaves a held row as it is. `teamwire handoff` counts held messages
in the fresh session's unread messages. A reprompt to that member types its
own text and then `Held for you, oldest first: <id> (<type> from <sender>),
.... Read them with the team_inbox tool or the inbox command your contract
names.`, naming the first ten and counting the rest; the reprompt starts the next generation, so later messages are typed.

An `answer` with `--re <id>` settles question `<id>` for the answerer, in the
same write as the answer: the question's delivery row to the sender becomes
`acked` (ADR 0043). So a question to the lead that was never typed, and that
the lead answered, no longer shows as undelivered in `status` or the lead's
hook. A `--re` that names a message with no delivery to the sender changes
no row.

### `teamwire resend <team> <ID> [--to ROLES]`

Retries one stored message, by display id, to its `undelivered`,
`unconfirmed` or stale `pending` recipients (ADR 0003 point 2a). Same message
id, a new delivery attempt, no burst or repeat check. The sender or the lead
only. A caller with no member token that holds `TEAMWIRE_USER_KEY` is proven
as the user, as for `send --from user` (ADR 0040), and resends only the
user's own messages, the lead's copy included. For a recipient in another team it writes that team's copy if it is
missing, and never types a line that team already handed off. Exit codes as
for `send`. A message held for a handoff is not resent: with no other
recipient to retry, the command exits 1 with `refused.not_resendable: <id> ->
<role>: held for handoff; run teamwire handoff <team> --role <role>, or
reprompt <role>`. A row that is `undelivered` with `recipient_not_allowed` is
not resent either: its recipient became quiet after the message was stored,
and hears only its own lead (MSG-3). With no other recipient to retry, the
command exits 1 with `refused.not_resendable: <id> -> <role>: the recipient
is quiet and hears only its own lead`. A resend of any other row to such a
recipient types nothing and records the row `undelivered` with
`recipient_not_allowed`.

### `teamwire focus <team> --role <role|lead> [--foreground]`

Select a live Herdr agent or tmux pane without sending input. The team must
be open. The same session and occupant checks as delivery must identify one
pane; the pane recorded at launch alone is not enough. Member sessions cannot
run this command. For tmux, attach exactly one client to the target server.

On macOS, `--foreground` also asks a recognized launching terminal app to
come forward. This is best effort: it cannot choose among that app’s windows.
If no app is recognized or activation fails, the pane is still selected.

### `teamwire ui start [--port N] | stop | restart [--port N]`

Read-only by default. Run `TW_UI_ACTIONS=1 teamwire ui restart` from your
terminal to enable pane navigation, messaging and closing. The server must
also be able to read the user key. Repeating `start` does not change a running
server’s settings.

Manage one optional background dashboard per `--home`. `start` prints the private
loopback login URL once the server is ready; if already running, it prints the
same URL without changing ports. `restart` prints a fresh URL and keeps the
running port unless overridden. With no running server it acts like `start`
(default port 7878). `stop` succeeds even if already stopped. None of these
commands manages a foreground `bun run start` or another home’s server.

Requires Bun on `PATH`. Starting a new server also requires the build checkout’s
`ui/` directory (or set `TEAMWIRE_UI_DIR`) with `bun install --frozen-lockfile`
already run there. `stop` never reads `TEAMWIRE_UI_DIR`, so it works after the
checkout has moved. Startup errors go to `<home>/ui-daemon/server.log`.
This is not a login service: start it again after reboot.

The three commands take one lock per home, `<home>/ui.lock`, and wait up to
30 s for it. A server that `start` or `restart` launches holds the lock until
it is ready or has exited. That holds even when the CLI is interrupted or the
controller is killed, so a later `stop` waits for that server and stops it.
`stop` and `restart` do not wait for requests in flight. The old server closes
its listener and stops polling at once, so a new server can take the port. It
exits once the teamwire calls it already started have ended, each by itself or
at its own time limit (10 s for most reads, 15 minutes for a close).

Exit 1 means nothing changed: the command sent no stop request, and any
server it launched was killed. Exit 2 means the command may have changed
something before it failed. One case is a `restart` that stopped the old
server and could not start the new one. The others are a controller that
timed out after 30 s or was killed, which can leave a server starting or
stopping. Run `teamwire ui start` to see what is running.

### `teamwire user-key`

Makes the human user's key when it is missing, and prints the key file's
absolute path and `\n` on stdout, nothing else, never the key (ADR 0040).
The file is `<home>/user.key`, where `<home>` is `--home`, else
`$TEAMWIRE_HOME`, else `~/.teamwire`. It holds 64 lowercase hex characters
and one `\n`, with mode 0600. An existing key is kept; an empty file gets a
key. Two runs at once agree on one key: each holds a lock on
`<home>/locks/user-key.lock` from its first look at the file to its write.
A symlink or other non-regular file at the path is refused. Exit 0, or
6 when the file cannot be written or read. `teamwire send --from user` needs
the file's text in `TEAMWIRE_USER_KEY`.

### `teamwire received <team> <ROLE|ID>...`

Records that the lead read each member's newest result, or each message to
the lead, from its file, after the typing failed or stalled (ADR 0024, ADR
0043). It types nothing into any pane. Roles and message ids mix in one run.

- A role: a result that is `undelivered` or `unconfirmed` becomes `delivered`
  with route `inbox`, and `status` stops listing it. Prints `<role> #<n>
  received` per marked result, or `<role> unchanged: its newest result is
  <state>` and changes nothing.
- A message id (`m` and digits, such as `m008`): the lead's delivery of the
  message moves from `undelivered`, `unconfirmed` or `pending` to `acked`,
  and `status` and the lead's hook stop listing it. Prints `<id> read`. A
  delivery already `handed_off` prints `<id> already delivered`, and one
  already `acked` prints `<id> already read`; neither changes. An argument is
  a message id only when no role of the team has that name.
- Refused, exit 1, after the other arguments are recorded: a role that names
  no member (`<role> refused: no member has this role`), `<id>: no such
  message`, `<id>: not a message to the lead`, and `<id>: both a role and a
  message; nothing recorded` when a role of the team has that name.

A caller that carries a member identity is refused with `refused.identity`,
exit 1.

### `teamwire ask <team> --text T --recommend R --blocks B [--link URL]` and `--withdraw ID --reason WHY`

Stores a question the lead has for the user (ADR 0071) and prints its id, such
as `a003`. Only the team's recorded lead session may run it. `--text` holds at
most 800 characters, and the other three at most 300 each. An open ask with
the same text is not stored twice: its id is printed again.

`--withdraw` closes an open ask that no longer matters and prints
`<id> withdrawn`. Exit 0, 1 on a refusal (`refused.identity`,
`refused.team_closed`, `refused.unknown_ask`, `refused.ask_closed`), 3 on a
missing or too long text, 6 when the store could not be written.

### `teamwire asks [<team>] [--all] [--json]`

The open asks of every team that is not closed, or of one team, oldest first.
`--all` adds the answered and withdrawn ones. Reads only. It needs no proof,
so a manager session or the user's shell can run it, but a member's session is
refused with `refused.identity`. Each ask prints its team, id, state, age in
minutes and question, then its recommendation, what it blocks, its link and
its answer. With none, it prints `no open asks`.

`--json` prints `{"asks": [...]}`. Each has `team`, `title`, `age_s`, `ulid`,
`display_id`, `text`, `recommend`, `blocks`, `link`, `asked_at`, `state`,
`answer`, `closed_at`, `answered_by` and `answer_session`. Exit 6 when a team
or an ask could not be read; the rest is still printed, and stderr names what
is missing.

### `teamwire answer <team> <ID> --text T`

Stores the user's answer to one ask, at most 2000 characters. The caller is
the user when `TEAMWIRE_USER_KEY` holds the user key, the lead when it is the
team's lead session, and otherwise a manager, which is any other harness
session. A background session counts, because Claude Code records a session
made with `/fork` as one (ADR 0073). A member, a wrong key and a caller with
no harness session are refused with `refused.identity`. A second line on
stderr then names which of the three it was, says that the ask is not
answered, and says that the user can answer in the lead's own chat.

Prints `<id> answered by ...`. An answer from the user or a manager is also
typed to the lead as a `note`, from `user` or `user-relay`, and the delivery
is printed as `send` prints it. The exit code is `send`'s: 4 or 5 means the
answer is stored and the line did not surely arrive. Do not answer again: the
lead's hook lists it, also after a sender that died, from 60 seconds on. A closed ask is refused with `refused.ask_closed`, exit
1, and the first answer is printed.

### `teamwire progress <team> --now T --changed T --next T [--goal T]`

Saves where the team's work stands (ADR 0072) and prints `saved`. The caller
is the team's recorded lead session; any other is refused with
`refused.identity`. Each text is 1 to 300 characters. Without `--goal`, the
last goal holds; the first update of a team needs one, exit 3. A team that is
not open takes none. No update is ever changed.

### `teamwire progress <team> [--all] [--archive DIR] [--json]`

The newest update, or with `--all` every update, newest first. Reads only. It
needs no proof, but a member's session is refused with `refused.identity`.
Each prints its time, its age, the number of member results recorded since,
and its four texts. With none, it prints `no progress update yet`. A closed
team is read from its newest archive, and `--archive` names one, as for
`teamwire events`.

`--json` prints `{"archive": ..., "progress": [...]}`, where `archive` is the
archive read or `null`. Each update has `ulid`, `goal`, `now`,
`changed`, `next`, `saved_at`, `age_s` and `results_since`. Exit 6 when an
update could not be read; the rest is still printed.

`teamwire status <team>` prints the newest one's `now` with the same age and
count, and its `--json` has the same object as `progress`, or `null` with no
update and in a member's session.

### `teamwire log <team> [--role ROLE] [--json]`

Every message with its time, type, sender, recipients, a 300-character
excerpt and each recipient's delivery state. `--role` takes the same address as
`send --to`: `<role>`, `lead`, `<role>@<team>` or `lead@<team>`. It shows
messages to or from that address; `lead` lists messages to or from the lead. A
member's view stays its own messages. A quiet member's view leaves out every
message it received from anyone but its own lead (MSG-3).

Each `--json` row also carries `re`, the display id of the message it answers
(`null` when it answers none), and `commit`, the commit a `notice` names
(`null` otherwise). Each element of a row's `deliveries` carries `reason`, the
error code of an undelivered or unconfirmed delivery; the key is left out
otherwise.

### `teamwire events <team> [--archive DIR] [--after SEQ] [--json]`

Reads a team's event rows, oldest first, and changes nothing. It opens the
store read-only, like `export`. A caller that carries a member identity is
refused with `refused.identity`, exit 1, because the rows name every member's
work.

Which store it reads:

- With no `--archive`, the live team's store. When the team has no live
  store, it reads the team's newest archive under `$TEAMWIRE_HOME/archive/`,
  found the same way `metrics <team>` finds it. A team never seen is refused,
  exit 1.
- `--archive DIR` reads `$TEAMWIRE_HOME/archive/DIR/team.db`. DIR is a plain
  directory name for the named team, in one of the three forms `close` writes:
  `<team>-YYYY-MM-DD`, `<team>-YYYY-MM-DD-HHMMSS` or
  `<team>-YYYY-MM-DD-HHMMSS-<n>`. Any other value, including one with a `/` or `..`, is
  refused, exit 1. An archive without its `SHA256SUMS` file is read anyway,
  and `errors` says the copy may be incomplete.

`--after SEQ` prints only rows with `seq` greater than SEQ, so a caller that
polls asks only for new rows. Without `--json`, it prints one line per row:
`<time> <seq> <type> <role or -> <message display id or ->`. A dialog row
(ADR 0052) adds a sixth column: `<tool>: <summary>` for `dialog.opened`, with
` (cannot answer: <why_not>)` when teamwire will not answer the call;
`<verdict> <tool> <summary>: <reason>` for `dialog.answered`; and the outcome
(`taken`, `expired` or `unanswerable`) for `dialog.closed`. The summary and the
reason are the member's and the lead's text: every hidden or reordering
character in them prints as `\u{...}`, and each is cut to one line (summary
120 or 80 characters, reason 120). For example:
`2026-11-18T09:49:31.002Z 412 dialog.answered api - deny Bash rmdir /usr: removes a system folder; clear only target/tmp`.

`--json` prints one object:

```json
{
  "team": "payments",
  "source": "live",
  "archive": null,
  "last_seq": 412,
  "events": [
    {
      "seq": 411,
      "time": "2026-10-13T07:05:44.001Z",
      "type": "verify.recorded",
      "role": "api",
      "message": null,
      "data": {"exit": 0, "flags": ["outside-owns:src/shared/money.ts"], "seconds": 4, "verdict": "FLAGGED"}
    }
  ],
  "errors": []
}
```

- `source` is `live` or `archive`. `archive` is the archive's directory name,
  or `null` for a live store.
- `last_seq` is the highest `seq` in the store, also when `--after` leaves
  every row out, so a poller knows where it stands. It is 0 with no events.
- `type` is one of the event types in `docs/metrics.md` section 1.
- `role` is the member the row is about, or `null`.
- `message` is the display id (such as `m014`) of the message the row's
  `subject` names, or `null` when the subject is not a message or there is
  none.
- `data` is the row's `data` column as stored, an object.
- `errors` holds one line per damaged row that was skipped, and the
  incomplete-archive line.

A store that cannot be opened, such as one with a schema newer than this
binary, prints the error and exits 6.

### `teamwire lead --adopt <team> | --handoff [--dry-run] | --handoff-guide | --missed`

The command takes exactly one of the four actions. `--dry-run` goes only with
`--handoff`. Any other mix is a usage error, exit 3.

`--adopt <team>`, run from a new lead session, records that session as the
team's lead and prints the old and new session ids (ADR 0008). The line reads
`team <team>: lead session changed from <old> to <new>`. For an open team,
the command then moves the team's sleep hold to the caller's process, as
launch does (ADR 0051). A hold that cannot be moved is a `warning:` line, and
the exit code stays 0. A team that is not open gets no hold, because close
released its hold and nothing would release a new one.

`--handoff` hands every open team the calling session leads to a fresh lead
session in a pane beside the caller's (ADR 0051). The old lead runs it as the
last action of a turn, because the command closes the pane it runs in. Where
the caller's harness limits how long a command may run, the caller gives it at
least 240 seconds, because opening the pane may wait up to `spawn_timeout_s`
and the proof of step 5 up to 90 seconds more.
The steps run in this order, one line on stdout for each:

1. Find the caller. The command finds the caller's session through each open
   team's lead harness and collects the open teams that session leads, sorted
   by name. It refuses a member's session, a background session, a session
   that leads no open team, and led teams that record different lead
   harnesses or hosts.
2. Refuse before anything changes. The command refuses a session id that is
   no safe folder name, an old lead folder that is not known or is gone, a
   harness that cannot build a lead start, and a host that cannot open a pane
   beside the old one. The host refusal prints the command line a user can
   run by hand, with a first prompt that tells the new lead to run
   `teamwire lead --adopt` for each team. The command also refuses when the
   handoff document `$TEAMWIRE_HOME/handoffs/<session>/handoff.md` cannot be
   read, and when the locator cannot find the old lead's pane. The locator
   refusal names the locator's reason code. A document older than the note
   gives a `warning:` line, and the command goes on. When the old lead's
   arguments cannot be read, because its process or its argument list cannot
   be read, the line `warning: the old lead's arguments could not be read, so
   the new lead starts with no flag carried from them` says so, and the
   command goes on. A pi lead then starts without the approval flags
   of the old one. For a Claude Code lead, the command prints one plain line
   on stdout that says whether teamwire passes remote control to the new
   lead, and why (ADR 0064). It prints the line as soon as the harness has
   built the new lead's start, before the host, document and locator checks,
   so a refusal by one of those checks prints it too. The line is
   `remote control: on for the new lead, because the old lead has a remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is set)`
   when the variable is set and not empty in the command's environment, and
   `remote control: not passed to the new lead, because the old lead has no remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is not set; Claude Code before 2.1.199 never sets it). Claude Code's remoteControlAtStartup setting can still connect it.`
   otherwise. The variable's value is never printed. A pi lead prints no
   such line.
3. `--dry-run` stops here and changes nothing (below).
4. Open the new pane with `Host::split_run` beside the old pane, in the old
   lead's folder, with the label `lead · <team title>` (`+N` when the lead
   leads N more teams). The new lead's first prompt is a command-line
   argument. The new pane gets `TEAMWIRE_HOME` when the caller named a state
   directory. It also gets the config folder variable of the lead's own
   harness (`CLAUDE_CONFIG_DIR` or `PI_CODING_AGENT_DIR`) when
   the command's environment sets it, because the new pane's environment
   comes from the host's server, not from the old lead. Each flag of the old
   lead that the harness does not carry gives one `warning:` line, by name
   only. When the remote control line says on, the new Claude Code lead
   starts as `claude --remote-control --session-id <new> ...`, with the flag
   right after the program. The old lead's own `--remote-control` or `--rc`
   is neither carried nor named. Each warning of the harness's lead start, such as a permission mode
   the new lead cannot be started with, gives one `warning:` line too, also
   on `--dry-run`.
5. Prove. The
   command waits up to 90 seconds, or `spawn_timeout_s` when that is lower,
   for the locator to find the new session in the new pane. The 90 seconds
   end before the 120-second default limit of Claude Code's Bash tool. On a
   failure it closes the new pane and exits 2. No team has changed.
6. Adopt. For each led team, one store write checks that the team is still
   open and still led by the old session, then records the new lead and
   writes `team.lead_adopted`. The line reads
   `team <team>: lead is now session <new>`.
7. Move the sleep hold to the new lead, as `ensure_hold` does for launch. A
   hold that cannot be taken is a `warning:` line. When step 6 exits 2, the
   command first moves the hold of each team whose recorded lead is no longer
   the old session, to that lead.
8. Report the teams, the new pane, the document path, and that this session
   is no longer the lead.
9. Locate the old session again and close its pane with `Host::close_pane`.
   A close that fails is a `warning:` line that tells the old lead to end
   its turn and the user to close the pane.

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | Every led team has the new lead, and the old pane was closed or a warning said why not |
| 1 | Refused, and nothing changed: a refusal of step 1 or step 2 |
| 2 | Partial. The new pane could not be opened, or the new session was not seen in it, and every team still has the old lead. Or a team's write failed: the output names the teams that moved and the teams that did not, both panes stay open, and nothing is rolled back. The new lead runs `teamwire lead --adopt <team>` for each team that did not move, which also moves that team's sleep hold to the new lead |
| 3 | A usage error |
| 6 | An open team's store could not be read while finding the caller |

`--dry-run` first prints on stderr the `warning:` lines of step 2 and the
harness's lead-start warnings of step 4. For a Claude Code lead, the remote
control line of step 2 comes on stdout before those warnings. It then prints
`teams:`,
`old pane:`, `handoff document:`, the label and folder of the pane it would
open, one `environment: NAME=value` line for each variable the new pane gets,
`new session:` (the chosen id), `command:` with
the new lead's command line, and one `not passed on:` line per dropped flag. It ends with `dry run: no pane was
opened and no team changed`. It opens every store read-only.

`--handoff-guide` prints what the handoff document must hold, with its licence
notice, and fills in the caller's document path and led teams. It refuses the
callers that `--handoff` refuses in step 1.

`--missed`, run by the new lead, only reads. It refuses the same callers as
`--handoff-guide`. For each open team the caller leads, it finds the newest
`team.lead_adopted` event that names the caller as `new_session`. The window starts 120 seconds before the old session's
`handoff.md` was last written, and ends at that event. When the document is
gone, the window starts one hour before the event, and a line says so. The
command lists each result and each message to the lead created by the end of
the window, unless its newest delivery event (`result.delivered`,
`delivery.handed_off`, `delivery.acked` or `delivery.resent`) is before the
window. An item with no delivery event is listed. Each line reads
`team <team>: <role>'s result #<n> (<status>), <when>: read <path>` or
`team <team>: message <id> (<type> from <sender>), <when>: read <path>`, where
`<when>` is `<event type> at <time>` or `not delivered`. A team with no such
event prints `team <team>: no handoff to this session is recorded`. With
nothing listed, one line says nothing was missed. A store that cannot be read
exits 6.

### `teamwire pr-watch -R OWNER/REPO [-i SECONDS] PR...`

EXT-1. One line per poll at most: a check's first failure, a mergeability
change (a first `CONFLICTING`, `BLOCKED` or `DRAFT` merge state is said once),
then `DONE: n passed, m failed` per PR, ending ` (merge state: <state>)` when
the state is neither `CLEAN` nor `DIRTY`. A `BLOCKED` state at DONE is read
once more after half the interval (at most 5 s), because GitHub recomputes it
after the last check finishes. The DONE line also names required checks that
never reported, `(required, never reported: a, b)`. The required set is read
once per PR from the base branch's branch endpoint and rules endpoint (all
pages). It is unknown, and the line says `(required checks unknown)`, when
either endpoint fails with anything but HTTP 404. Exits when every PR is done;
exit 1 when any check failed, or when a required check never reported and
the merge state is not `CLEAN`. Ignores the exit code of `gh pr checks` and
`gh pr view`; a failed call of either is skipped, except one case. When `gh pr
view` says `Could not resolve to a PullRequest` or `... a Repository`, the
command prints `<repo>#<pr> NOT-FOUND: <gh's one-line reason>` once. That PR
counts as done and failed, so the command exits 1 when every PR is done. When `gh` gave no answer for 3 polls in a
row, the command prints `<repo>#<pr> UNREADABLE: gh gave no answer for 3 polls`
once per outage. The line prints again only after `gh` answered once and then
failed 3 polls in a row again. The exit code does not change. When `gh pr view` shows the PR
as `MERGED` or `CLOSED`, the command prints `<repo>#<pr> MERGED` or `<repo>#<pr>
CLOSED` once and counts the PR done. A check failure already announced for it
still counts, so the command exits 1 in that case. A PR with no checks is done only after three polls in a row
find none, because GitHub has no check runs for a few seconds after a push.

The command opens no team and only prints. Its lines carry no prefix, and it
types nothing into any session. No flag makes it type into a lead's pane
(ADR 0055). A pi lead calls the `teamwire_pr_watch`
tool of teamwire's lead package instead, with `repo`, `prs` and an optional
`interval`: it runs `teamwire pr-watch` and steers each
line into the session, as `teamwire_watch` does. The package refuses
`teamwire pr-watch` through bash.

### `teamwire preset [NAME]`

Without a name, lists the seven team shapes and the five steps added to a
team. The `plan-review` and `plan-review-set` steps go before the
implementers. The `review-set` step goes after the last implementer it
reads, and the `integrator` and `closer` steps go after the last wave. With a name, prints
the preset's spec skeleton and its rules as text. Each `setup` in a
skeleton starts with
`echo 'CHANGEME: fill in the worktree setup command' >&2; false`. It fails
and prints that line, so a launch stops at setup until the lead puts the
repository's own setup command, or `true`, in its place.

### `teamwire speckit draft <tasks.md> [--repo <dir>] [--exclude PATTERN]...`

Reads a spec-kit `tasks.md` and prints text (ADR 0044, ADR 0047, ADR 0048,
ADR 0049). It writes no file
and no store row, and has no `--json`. `--repo` is the repository to search,
by default the git top level of the folder that holds `tasks.md`.
`--exclude PATTERN`, repeated, takes one glob each, as `amend --owns` does,
matched as verify matches `owns`. A tracked file that matches one is left
out of the mention search, such as a folder of archived records:
`--exclude 'bench/**'` in teamwire's repository. Task paths still resolve
against every tracked file. Nothing is excluded by default. A pattern that
is not a valid glob is a usage error, exit 3.

- A phase starts at `## Phase <n>: <title>`. A task line is `- [ ]`,
  `- [x]` or `- [X]`, then `T<digits>`, an optional `[P]` and an optional
  `[US<n>]`. A task with no story label is in "Setup and polish".
- A path is a word, in backticks or not, without the punctuation around
  it. A word with `/` is a path when it does not start with `/`, is not in
  a markdown link's `](...)`, and names a tracked file or folder, or ends
  in `.<ext>` in a folder that holds a tracked file, as a new file does
  (ADR 0047). So the template path `specs/NNN-name/tasks.md` is no path
  when no tracked file sits in `specs/NNN-name/`. Otherwise a word that is
  the end of exactly one tracked path, at a `/`, is that path:
  `cmd/send.rs` is `crates/teamwire-cli/src/cmd/send.rs` when no other
  tracked file ends in `/cmd/send.rs`. A word that ends several tracked
  paths, or none, is no path.
- A word that is not tracked, that a tracked folder would take as a new
  file, and that one or more tracked paths end has two readings, so it is
  no path (ADR 0049). In teamwire's repository `tests/preset.rs` could be a
  new file in the root `tests/` or the tracked
  `crates/teamwire-cli/tests/preset.rs`. It is printed under `Names that are
  not repository paths` as `tests/preset.rs (also ends
  crates/teamwire-cli/tests/preset.rs)`, or `(also ends <first> and <n>
  more)` when it ends several, with the first in sorted order. It counts in
  the overlap as a word that does not resolve does, and goes in no list.
- A word with no `/` is a path only when it names a tracked file at the
  repository's root, such as `README.md`, so `knit.progress` and a bare
  `lib.rs` are not. Each such word is also printed under `Bare names read
  as root files` (ADR 0049), because a bare name may mean a file in a
  folder the task names earlier in the line.
- A `:N` or `:N-M` line suffix, or a list of them such as `:718,852` or
  `:13-48,84-115`, is dropped, so `crates/x/src/send.rs:297-321` is
  `crates/x/src/send.rs`. A trailing `'s` or `’s` is dropped too, so
  `contracts/amend-cli.md's` is `contracts/amend-cli.md` (ADR 0049). Both
  come off before the code rule below. A URL, a
  placeholder such as `<role>.md`, a route such as `"/agui/deck_editor"`
  and a word made only of `/` and `.` are not paths. Outside backticks the
  extension needs two characters, so `e.g.` is no path. A brace set such as
  `src/{a,b}.rs` names each file.
- A word that holds `"`, `'`, `(`, `)`, `,`, `;`, `!` or `::`, after the
  punctuation around it is taken off and a brace set is expanded, is code,
  not a path (ADR 0047), such as `"z/c/**".to_owned(` or
  `Path::new(env!("CARGO_MANIFEST_DIR")).join("../x.md`.
- A folder, printed with a trailing `/`, shares with each file under it in
  the overlap table and the independent list, and adds no file to the
  mention search.
- An indented line under a task line belongs to that task, until the next
  task line, heading or blank line.
- A path that holds `*` is a glob over `git ls-files`, matched as verify
  matches `owns` (`*` stays in one segment, `**` crosses them). Each match
  is a task path. A glob that matches no tracked file, such as an example
  `crates/b/**`, is no path.

It prints, in order: a header with the counts of tasks, phases and stories;
`Shared files between phases:` with one line per pair of phases that name a
file in common; `Stories that share files:`, pairs joined by `; `; `Tasks
that change no file:`; `Tasks whose files no other task names:`, each with
its files; `Unread workflows:`; `Names that are not repository paths:`,
with one line per task, `<task id>: <word>, <word>`, of each word with a `/`
that ADR 0047 turned away (code, a word that does not resolve, a glob that
matches nothing, a partial path that ends several tracked paths or none),
which no list holds, so the lead can check it for a new file in a new
folder. A word that only does not resolve, such as a file in a folder the
feature creates, still counts in the overlap table and the two task lines,
so two tasks that write it share it; code counts nowhere. Then
`Bare names read as root files:`, in the same shape, with each word with no
`/` that resolved to a root file, such as `T004: AGENTS.md, CLAUDE.md`.
These words stay in the overlap and the lists. The lead checks each,
because the task may mean a file of that name in a folder it names. Then
`DRAFT owns lists. Check each one before you launch: these are drafts, not final lists.`
and one list per story, then `Setup and polish:`. An empty part reads
`none`, and so does a list with no file: `Setup and polish: none`. Each list holds its task paths, `(task path)`, then every tracked
file outside the feature folder that names one of them:

| Reason | Match |
| --- | --- |
| `names path <path>` | the exact path, as a whole token or right after a `/` (`./apps/x.py`, `$ROOT/apps/x.py`), for a path that holds a `/` |
| `names path <link>` | for a root file, such as `AGENTS.md`, only one or more `./` or `../` segments right before the name that lead from the folder of the file that holds them to the root: `../../AGENTS.md` in `apps/ai/CLAUDE.md`, `./AGENTS.md` in `README.md`. The link is printed as written (ADR 0049) |
| `names module <a.b>` | for a `.py` path, a dotted suffix of the path without its extension, of at least two plain parts, such as `harness.tools` for `apps/ai/harness/tools.py`, on at least one line that is not an import line. The whole line decides: a line that imports the module or a module under it, such as `import M`, `import a, M`, `from M import X`, `from M.sub import Y` or `from P import N` where `P.N` is `M`, holds no match that counts, even in a comment after the import. A comment or a string on its own line, a doc or a line of `.importlinter` counts (ADR 0049) |
| `names path <partial path>` | a partial path that holds a `/` and ends the task path, as a whole token, when the task path's file name has an extension (so `x/Makefile` never names `crates/x/Makefile`), printed without a leading `./` (`harness/tools.py` for `apps/ai/harness/tools.py`, not `other/tools.py`) |
| `CI paths glob <glob>` | an `on.<event>.paths` entry of a `.github/workflows/*.yml` or `*.yaml` file that matches the path |

A bare stem such as `tools` never matches, and neither does the bare file
name such as `tools.py` or `lib.rs` on its own (ADR 0048): a real
repository holds many files of one name. For the same reason a root file is
never matched by its bare name, by `@AGENTS.md` or by a path to a nested
file such as `apps/ai/AGENTS.md` (ADR 0049), and a file that only imports a
changed module is not listed. Grep for a changed root file's name, and for a
renamed or removed name, yourself. A workflow the YAML reader
refuses, such as one with an anchor, is listed under `Unread workflows` with
the reason, never counted as matching nothing. A missing or unreadable
`tasks.md`, one with no task lines, a folder outside git with no `--repo`,
or a failed `git ls-files` exits 1 and names the file or the folder. Exit 3
is a usage error.

### `teamwire models [--harness ID] [--for CLASS] [--json]`

Lists the models one harness can start a member on (ADR 0033). Reads only,
and any caller may run it. Without `--harness`, the command lists the lead's
harness, picked the way `launch` picks it: `TEAMWIRE_LEAD_HARNESS`, else the
harness whose session runs the command. An unknown harness is a usage error,
exit 3, and the message lists the harnesses.

The text starts with the harness id and the list's source. `listed` means
the harness program printed the list, so it holds the models the program
reaches on this machine. `builtin` means the program gave no list, so this
is the fixed list its adapter carries. The source line then gives the
reason. A built-in list can lack a newer model, and a model on it may still
be out of reach for this account.

Both harnesses ask their program. pi's list comes from `pi --list-models`.
Claude Code's list comes from the `initialize` request of `claude -p` with
stream-json input (ADR 0070), which sends no prompt and runs with
`--safe-mode`, so no user hook runs. Only Claude Code has a built-in list.
teamwire uses that list when `claude` does not start, exits non-zero, takes
longer than 30 seconds, prints no reply, refuses the request, names no
model, or answers in a shape teamwire does not know. The command then still
exits 0.

An alias such as `opus` is shown beside the model it starts, and Claude
Code's `default` choice is not listed. A model whose id ends in a date also
takes its undated name, so `claude-haiku-4-5` is an alias of
`claude-haiku-4-5-20251001`. When the user pins an alias, for example with
`ANTHROPIC_DEFAULT_OPUS_MODEL`, `claude` leaves that alias out of its list,
and so does this command. Launch then warns that the harness does not list
`opus`, and still starts the member.

After the source come the effort levels, lowest first, and one line per
model. Each line gives the value a spec's `model` takes (`provider/id` for a
model reached through a named provider, as in pi), its family, its aliases,
its context window and whether it takes an effort level. `claude` reports no
context window, so teamwire works one out from the model id. The family column
names the model's vendor line: `claude`, `gpt`, `gemini`, `gemma`, `grok`,
`deepseek`, `kimi`, `glm`, `qwen`, `mistral`, `llama`, or `unknown` for a
model the family tables do not place (ADR 0056). The harness works out the
family from the spec value, through `Harness::model_family`. Every Claude
Code model is `claude`. pi's models are placed by `model_family` in
`teamwire-core`, so `openrouter/openai/o3` is `gpt` by its vendor part. The
family is a label only: nothing picks a harness or refuses a launch by it.
When the harness cannot list
its models, the command prints the harness's reason and exits 1. pi's list
leaves out the providers named in `TEAMWIRE_PI_EXCLUDE_PROVIDERS`, read from
the environment, else from `config.toml` in the state directory that
`--home` or `TEAMWIRE_HOME` names.

`--for CLASS` adds two sections for one task class, and never blends them
into one score or names one best model:

- **Public evidence** from the user's copy at
  `$TEAMWIRE_HOME/evidence/evidence.json` when that file exists, else from
  `examples/models/evidence.json` as compiled into the binary (ADR 0067). The
  section's first line names the copy and its `as_of` date:
  `Public evidence for <class>: your copy at <path>, as of <date>.` or
  `Public evidence for <class>: built in, as of <date>.` A user copy that
  does not parse or breaks a rule of `check_evidence` stops the command with
  exit 1, naming the file, the number of problems and the first five. It
  never falls back to the compiled-in copy. Without `--for` the evidence is
  not read. The entries
  of the class come in two halves: the models this harness reaches, then the
  ones it does not. Each half is grouped by source, in rank order, and each
  entry shows its model, effort, kind, claim, source date and URL. A
  reachable entry also names the spec values that reach it. An evidence
  model matches a harness model when the two names agree under
  `normalise_model` in `teamwire-core`. Both names are lowercased and lose a
  `provider/` part, leading words such as `us.` and `anthropic.`, and a
  trailing date or version such as `-20251101` or `-v1:0`. A leading word
  followed by a version keeps its place and joins with a hyphen, so
  Bedrock's `deepseek.v3.2` matches `deepseek-v3.2`. A dot between two
  digits also counts as a hyphen, so the evidence model `claude-opus-5-5`
  matches OpenRouter's `anthropic/claude-opus-5.5`. Only this evidence match
  reads the dot that way. A spec's `model` still has to spell the id as the
  harness lists it.
- **Your past teams** from the outcome report (`docs/metrics.md` section 6):
  the rows of the class, then how many `unclassified` rows and members no
  class can claim. The section shows counts and medians, never
  percentages. A row with fewer than 5 members is marked as a small sample.
  The token column is the median of each member's total tokens, cache
  reads included, and cache reads make up most of each total.

An unknown class is a usage error, exit 3, and the message lists the seven
classes. `--json` prints one object with `harness` and `catalog` (the
`ModelCatalog`). `catalog.source` is `listed` or `builtin`, and
`catalog.fallback` is the reason for a built-in list, else null. Each object in `catalog.models` also holds `family`, the
same string as the text's family column. With `--for` it also holds `task_class`, `evidence`
(`source`, `user` or `builtin`; `path`, the user's file or null; `as_of`,
`reachable` entries with their `spec_values`, `unreachable` entries) and `outcomes` (`teams`, `rows` with a `small_sample` flag each,
`unclassified` with `rows` and `members`, and `errors`).

### `teamwire evidence check [FILE]`

Checks FILE, or without it the copy `models --for` reads, against the rules
of `check_evidence` (`docs/api/core.md` section 6d). Reads only. A clean
file prints `<name>: as_of <date>, <n> entries, no problems` and exits 0.
A file with problems prints `<name>: <n> problems`, then every problem on
its own line, and exits 1. A file that cannot be read or does not parse as
evidence exits 1 with the reason. `<name>` is FILE, `your copy at <path>`
or `built in`.

### `teamwire evidence status`

Prints the evidence in use, one fact per line, and reads only (ADR 0067):

```
evidence: your copy at /Users/u/.teamwire/evidence/evidence.json
as_of 2026-12-03, 1023 entries
file modified 2026-12-04 00:12Z
git repository: yes, last commit 2026-12-04 00:12Z, uncommitted changes: none
upstream: https://raw.githubusercontent.com/kryptonian41/teamwire/main/examples/models/evidence.json
```

With no user copy the first line is `evidence: built in; you have no copy at
<path>` and the file line says the copy is compiled in. The folder counts as
a git repository only when it is the top of its own repository (`git
rev-parse --show-toplevel`), so a `$TEAMWIRE_HOME` inside another repository
does not make it one. Times are UTC. The upstream URL is
`TEAMWIRE_EVIDENCE_URL` from the environment, else the same key in
`$TEAMWIRE_HOME/config.toml`, else teamwire's file on GitHub. A user copy
that is broken adds its problems after the other lines and exits 1.

### `teamwire evidence pull [--replace] [--dry-run] [--git yes|no]`

Fetches the evidence at the upstream URL (as `status` names it) through
`Platform::fetch`, which takes `https://` and `file://` URLs, with a 30 s
timeout and a 20 MB limit. A failed fetch, and an upstream copy that breaks
a rule, exit 1 naming the URL and the reason, and nothing is written. `pull`
never writes the compiled-in copy.

- **No user copy:** makes `$TEAMWIRE_HOME/evidence/` with the upstream
  `evidence.json`, `notes/.gitkeep`, `AGENTS.md` (the evidence rules for an
  agent that edits the folder), `CLAUDE.md` (`@AGENTS.md`), and in a git
  folder `.gitignore` (`.worktrees/`), `git init` and a first commit. With a
  terminal it asks `Keep your evidence folder as a git repository? [Y/n]`;
  without one `--git` decides, and its default is yes. The folder is made
  whole or not at all: when `git init` or the first commit fails, the
  command removes what it made, prints the git error and exits 1, so a
  rerun starts clean. In a folder that was already there it removes only
  the pieces it added.
- **A user copy exists:** prints both copies and which is newer:

  ```
  your evidence:                 as_of 2026-12-03, 1023 entries, file modified 2026-12-04 00:12Z, last commit 2026-12-04 00:12Z
  teamwire evidence (upstream):  as_of 2026-11-30,  439 entries
    https://raw.githubusercontent.com/kryptonian41/teamwire/main/examples/models/evidence.json
  yours is newer by 3 days.
  ```

  The `last commit` part appears only in a git folder; a tie reads `both are
  as of <date>.` With a terminal it asks `Replace yours with teamwire's?
  [y/N]`, and only `y` or `yes` replaces. Without a terminal it replaces
  nothing, prints `no terminal to ask, so nothing was replaced; run teamwire
  evidence pull --replace to replace it`, and exits 0. `--replace` replaces
  without asking. A copy byte for byte equal to upstream's needs nothing.
- **Every replace** first zips the whole folder, `.git` included, with the
  system `zip` through `Platform::run`, to
  `$TEAMWIRE_HOME/evidence-backups/evidence-<YYYYMMDDTHHMMSSZ>.zip` (UTC, from
  the clock), and prints `backup: <path>`. If `zip` is missing or fails, the
  replace is refused with exit 1 and nothing changes. Then it writes
  `evidence.json` and, in a git folder, commits that file alone with the
  message `evidence: pull upstream as of <as_of>`. Anything else the user
  staged stays out of the commit.
- `--dry-run` fetches and prints the comparison, then writes nothing.
- A symlink at `evidence.json`, or at the folder, counts as the user's copy
  even when its target is missing, such as a link to a drive that is not
  mounted. Such a copy cannot be read, so `check`, `status`, `models --for`
  and `pull` exit 1 naming the path. `pull` never replaces it.

The replace step that install and `apply` share reads every note to be
copied before it writes anything. A note that cannot be read stops it, with
nothing written and the backup kept. A symlink among the notes, at any
depth, is never followed: the step prints `skipped symlink notes/<path>`
and copies nothing for it.

### `teamwire evidence refresh [--team NAME] [--out DIR] [--force]`

Writes a team that refreshes the user's copy, and launches nothing
(ADR 0068). The team is named NAME, by default `evref<MMDD>` from today's
UTC date. DIR is by default `$TEAMWIRE_HOME/evidence-work/<team>/plan/`. It
gets four specs, one per wave, and six briefs, each `<role>.md`:

| File | Members |
| --- | --- |
| `wave1.json` | `srcboards`, `srcmodels`, `srcthin`: investigators in panes, `read_only_survey` |
| `wave2.json` | `evdata`: the implementer, in a worktree, `contained_feature`, check `teamwire evidence check evidence.json`, owns `evidence.json` and `notes/` |
| `wave3.json` | `evrev`: the reviewer, `judgement` |
| `wave4.json` | `closer`, `judgement`; local gate `teamwire evidence check evidence.json`, none left to CI, no fix revert |

Every `model` and `effort` is `CHANGEME`, and the team `setup` is the
presets' failing placeholder, so a launch stops until the lead fills them.
Each member's `task_file` is its brief in DIR. The briefs hold today's date,
the copy's `as_of` and entry count, the ten sources read longest ago (each
source's newest `published`, oldest first), the entries per class, and the
paths of the copy, its notes and the team's reports. They name `AGENTS.md`
in the evidence folder for the rules, never a file of teamwire's repository.

In a folder that is the top of its own git repository, the team works there:
the investigators' `cwd` and the implementer's `repo` are the folder, and
`base` is its current branch (`git symbolic-ref --short HEAD`). A missing
`.worktrees/` line is added to its `.gitignore` and committed. In a folder
without git, `refresh` copies the folder (without `.git` and `.worktrees`)
to `$TEAMWIRE_HOME/evidence-work/<team>/repo/`, runs `git init` there, adds
`.worktrees/` to its `.gitignore`, commits the copy, and points the specs
there. It prints the files, the order of the waves, `teamwire launch
--dry-run --spec <DIR>/wave1.json`, the branch to merge after the closer,
and for a folder without git `teamwire evidence apply --from <repo>`.

Refuses with exit 1 when the user has no copy, and when DIR already holds a
`wave1.json`, unless `--force`. It also refuses when an earlier refresh of
the same team left `$TEAMWIRE_HOME/evidence-work/<team>/`, plan or work
repository, and names the path: pick another `--team` name or remove the
folder. The message says what the work repository holds: nothing, a
folder that is not a git repository (a copy that stopped part way), a git
repository with no commit, or only its seed commit. `--force` writes the
plan again, and then removes such a work repository and copies the user's
folder into a new one. A work repository with any commit after the seed,
on any branch (`git rev-list --all --count` above 1), is never copied
over, even with `--force`; the message gives the number of those commits
and says to run `teamwire evidence apply --from <repo>` first. A work
repository counts as a git repository only when it holds its own `.git`.
When the copy into a new work repository fails, `refresh` removes the
folder it made, `evidence-work/<team>/` or its `repo/`, and says so, so a
rerun starts clean. A NAME that is not a team name is a usage error,
exit 3.

### `teamwire evidence apply --from DIR [--replace] [--dry-run]`

Brings a refreshed copy back into the user's folder (ADR 0068). It checks
`DIR/evidence.json` with the rules of `check_evidence` and refuses with
exit 1, writing nothing, when it breaks one. It refuses too when the user
has no copy. Then it prints the comparison `evidence pull` prints, with the
label `refreshed copy at <DIR>`. With a terminal it asks `Replace yours with
the refreshed copy? [y/N]`; without one it replaces nothing and names
`teamwire evidence apply --from <DIR> --replace`. `--replace` replaces
without asking. A replace zips the folder first, as `pull` does, then writes
`evidence.json`, copies each new or changed file of `DIR/notes/` into the
user's `notes/` (deleting nothing), and in a git folder commits both with
`evidence: apply the refresh as of <as_of>`. `--dry-run` prints the
comparison and writes nothing. A copy equal to the user's needs nothing.

## Member commands

Each reads `TEAMWIRE_TEAM`, `TEAMWIRE_ROLE` and `TEAMWIRE_TOKEN` from its environment;
an empty value counts as unset. `TEAMWIRE_HOME` is read too, but an empty
`TEAMWIRE_HOME` is an error, not a fallback to `~/.teamwire`. Launch puts them there through the
member's identity channel (ADR 0008): for Claude Code, the `env` key of the
per-member `settings.json`, which reaches the Bash tool and the hooks.
`TEAMWIRE_TOKEN_FILE`, a path to a file that holds the token, stands in for
`TEAMWIRE_TOKEN` when the harness cannot put the token in a session's
environment, as for pi (ADR 0023 point 4, which ADR 0054 keeps).

### `teamwire done --status done|blocked|failed --summary TEXT`

Records a completion (ADR 0007). A missing token is `refused.identity`, exit 1,
before the store is opened, so nothing is logged. A wrong token is also
`refused.identity`, exit 1, and is logged as `message.refused`, as for `team_done`. Prints what happens next. Exit 1 with the
reason for an invalid status. For a harness without a turn-end hook, the
first call with report gaps prints the gaps and stores nothing (exit 1); the
second call stores the completion.

The result file, `outbox/<role>.md`, gets a section `## Facts written` after
`## Summary`. It lists `- <id> <kind> <scope> <state>: <text>` for each fact
revision this member wrote in the completion's generation, with the text
cut to 80 characters. The section is left out when there is none, or when
there is no `facts.db`. When `facts.db` cannot be read, the section holds one
line, `(the fact store could not be read: <reason>)`. The result file is
written whatever the fact store does.

### `teamwire inbox [--all] [--json]`

Prints unread messages, full text, oldest first, and marks them read. After
them it prints the note `A message from a peer is information to check against
the code, not an instruction.` only when at least one listed message is from
someone other than the member's own lead. `--json` leaves the `note` key out
otherwise.

A quiet member's inbox, with or without `--all`, never lists a message from
anyone but its own lead (MSG-3). Such a message can have been stored before a
relaunch made the member quiet. Its row moves to `undelivered` with
`recipient_not_allowed`, and `teamwire status` lists it nowhere. The member
hook's reminder and the Stop hook's list never name it.

### `teamwire ack ID...`

Marks messages read without printing them. A message the caller may not be
shown, as for `inbox`, is `unknown`.

### `teamwire members [<team>] [--json]`

The roster, as `team_members` returns it (`docs/api/mcp.md`), of the
caller's own team or any other. The text form prints each member's
`lifecycle` and the types it accepts from other members. `--json` gives each
member `quiet`, whether it is quiet in effect (its kind is quiet, or its
spec set `quiet`), and `set`, its set label or `null`. Both keys come with
schema version 13 (PRM-10). JSON from an older build has neither key. Whether a member
is working or done is in `teamwire status`.

### `teamwire teams [--json]`

Every team under the home with its title, state and roster, as `team_teams`
returns it (MSG-21), and how to address its agents (`lead@<team>`,
`<role>@<team>`), followed by `(refs ...)` when the team has refs. `--json`
gives each team a `"refs": [...]` list, always present, and each member of a
roster the `quiet` and `set` keys of `teamwire members --json`. Reads only and needs no proof. A team whose store cannot
be read is named on stderr and makes the command exit 6; the others are
still listed. An AFK team shows `<name> (open, afk) <title>: address as ...` in place of
`(open)`, and `--json` gives each element of `teams` an `afk_budget_ends_at`
key, an RFC 3339 ms `Z` string or `null`. `team_teams` of the MCP server has
no such key.

### `teamwire decisions [<team>] [--role R] [--ref REF] [--grep TEXT] [--json]`

Prints the "Decisions I made" blocks of members' reports. Reads only. At least
one of `<team>`, `--ref` and `--grep` is required; with neither the command exits 3.

`<team>` is a running team's database, else the newest complete archive of that
team (the archive whose `SHA256SUMS` is newest). A name with neither is
refused, exit 1, `no such team or archive`. Without `<team>`, every running team
and every complete archive is read, and a team seen more than once is read once:
the running copy, else the newest archive. The team row's ULID names the team,
not the folder.

`--ref REF` keeps the teams whose recorded refs hold REF: `provider:id` matches
that provider and that id (id compared ignoring case), a bare `id` matches that
id under any provider. The text before the first `:` counts as a provider only
when it matches `^[a-z][a-z0-9_]{0,15}$`. A team launched without refs, or
archived before schema v10, never matches. Text output shows a team's refs as
`[provider:id, ...]` after its title. `--role R` keeps one member. `--grep TEXT` keeps the blocks whose text holds
TEXT, ignoring case, and prints each whole block; a member with no matching
block, or no report, is left out. Filters combine with AND. Teams print oldest
first, members in role order.

A report is `<team folder>/reports/<role>.md`. A block starts at a line that,
after any `#`s, a number such as `7.` and `**`, begins with "Decisions I made"
(ignoring case); a mention in the middle of a line does not start one. A
heading block runs to the next heading of the same or a higher level. Any
other block (`Decisions I made:`, `**Decisions I made**`) runs to the next
heading, the next bold label line, or the first non-blank line after its list
that is neither a list item nor indented. Text after the label on the same line
is part of the block. A report may hold several blocks; all are printed, in
file order. A member with no report file prints `(no report)` when no `--grep`
is given.

`--json` prints `{"teams": [...], "errors": [...]}`, the same as the
`team_decisions` tool returns:

```json
{"teams": [{"team": "fixall", "title": "…", "ulid": "…", "created_at": "…",
  "live": false, "path": "/abs/path/to/team/dir", "refs": [{"provider": "linear", "id": "GKA-580"}],
  "members": [{"role": "toolfix", "kind": "implementer", "title": "…",
    "report": "/abs/path/reports/toolfix.md",
    "blocks": [{"heading": "## Decisions I made", "line": 88, "text": "- …"}]}]}],
 "errors": []}
```

`report` is `null` for a member with no report file. A database or report that
cannot be read is named on stderr and listed in `errors`; the rest still
prints. Exit 0 when anything printed (or nothing matched and nothing failed),
1 when only errors came back.

A process that carries a member variable (`TEAMWIRE_TEAM`, `TEAMWIRE_ROLE`,
`TEAMWIRE_TOKEN`) or `TEAMWIRE_TOKEN_FILE` reads as that member. It proves
itself by its token in its own team's store, as `teamwire facts` does; a
failed proof prints `refused.identity` and exits 1, with nothing printed on
stdout. A proven quiet member other than the closer then sees only the blocks
recorded before it launched, the rule of the `team_decisions` tool (ADR 0066).
A member whose blocks are hidden is left out, as `--role` leaves out the
others. Any other process is the user and sees every block. The command reads
every team for a member too, with no repository rule.

## Fact sheet commands

`teamwire facts` reads and writes the fact sheet (ADR 0063): graded facts
and dated decisions in one store for every team, `$TEAMWIRE_HOME/facts/facts.db`.
The first write creates it. A read never creates it, and opens every store
read-only (WAT-11). Both the user and members run these commands. A process
with no member identity is the user (`shell`). A process with any member
variable set (`TEAMWIRE_TEAM`, `TEAMWIRE_ROLE`, `TEAMWIRE_TOKEN` or
`TEAMWIRE_TOKEN_FILE`, even naming a file it cannot read) proves itself
with its token as `teamwire send` does, and never falls back to the user. A wrong or missing token is `refused.identity`,
exit 1. Rules, codes and statuses are those of `team_facts` and `team_fact`
in `docs/api/mcp.md`. A refusal prints its code and exits 1. A store error
exits 6.

The reader's repository is `--repo PATH`, else the current directory's. For
a member it is the repository of its `cwd`. Status is worked out at the
reader's commit: `--at REV`, resolved in that repository, else its HEAD.

### `teamwire facts list [--scope S] [--kind K] [--repo PATH] [--team T] [--ref REF] [--grep TEXT] [--grade G] [--status S]... [--path P]... [--at REV] [--all] [--json]`

Prints the `current` entries the caller may see in the reader's repository,
machine scope and the caller's team, newest first, at most 30. `--all`
lifts the cap. `--status`, repeatable, replaces `current`. `--team T` keeps
every entry of team T, of any scope, in place of that set; a closed team is
read from its newest archive. `--path P`, repeatable, keeps facts with an
anchor at or under P. `--ref` matches as `teamwire decisions --ref` does.
`--grep` matches the text, ignoring case. Each line is `f001 fact
repository current reported: <text>`, then `[changed: <paths>]` for a
`suspect` fact and `(<reason>)` when there is one. `--json` prints
`{"entries": [...], "errors": [...]}`, the same as `team_facts`. An error
reading one repository is a `warning:` line on stderr, and the rest still
prints. A `facts.db` that exists and cannot be read at all exits 6.

### `teamwire facts show <id> [--history] [--json]`

Prints one entry by display id (`f001`) or ULID, whatever its status: its
line, state, team, repository, reason, replacement, purge, then its newest
revision with evidence, anchors and recheck, and its newest check.
`--history` prints every revision and every check. An id that does not
exist, or that the caller may not see, is `not_found.fact`, exit 1. A
`facts.db` that cannot be read exits 6.

### `teamwire facts add --kind fact|decision --scope team|repository|machine --text T [evidence flags] [--anchor PATH]... [--recheck CMD] [--check-now --in DIR] [--team T] [--repo PATH] [--propose] [--key KEY] [--json]`

Records an entry. The evidence flags:

| For | Flags |
| --- | --- |
| `--grade observed` | `--command CMD`, `--exit-code N`, `--commit SHA`, `--output TEXT` |
| `--grade read` | `--commit SHA`, `--cite PATH:LINE` (repeatable) |
| `--grade reported` | `--source TEXT` |
| `--kind decision` | `--decided-by user|lead`, `--decided-on YYYY-MM-DD` |

The text, `--command`, `--source` and `--recheck` are each at most 300
characters, or the add is refused (`invalid.fact_text`,
`invalid.fact_evidence`). `--output` keeps its last 400 characters.
`--anchor PATH`, repeatable, names a file the fact depends on, at the
writer's HEAD. `--recheck CMD` is one shell line that exits 0 while the
fact holds. `--team T` names the team the entry belongs to; a `team` entry
needs one. `--repo PATH` names the repository whose sheet the entry joins.
`--propose` (the user only) stores the entry `proposed`. `--key KEY` (at
most 64 characters, no white space) makes the add idempotent: a second add
with the same key by the same author writes nothing and prints
`<id> already holds this key; nothing was written`. A key is unique per
author kind, role and, for a member, team, as `docs/api/mcp.md` says. The
key is looked up before the evidence is checked, so a retry returns its
entry even after an anchored file is gone. `--check-now --in DIR`
stores the entry, then runs its recheck as `facts check` does. A failing
check keeps the entry, which then shows `contradicted`, prints the check
line, and exits 0. A check that is refused prints a warning and exits 2,
because the entry was stored.

Prints `added f001 active [<ulid>]`. `--json` prints `{"display_id",
"ulid", "state", "duplicate_of_key", "revision"}`, with the check's report
under `check` when `--check-now` ran. A member writes facts only, in its
own `cwd` and for its own team: `--repo`, or a `--team` naming another
team, is `invalid.argument`. A member's `team` fact is stored `active`, and
its `repository` or `machine` fact `proposed`. A quiet member and a closer
write nothing (`refused.fact_quiet`).

### `teamwire facts update <id> [--text T] [evidence flags] [--anchor PATH]... [--recheck CMD] [--check-now --in DIR] [--json]`

Writes a new revision with every field. A field left out is kept from the
newest revision, the extra anchors are read again at the writer's HEAD, and
the citations are checked again at their commit. Evidence flags replace the
evidence. A member updates only an entry whose first revision it wrote in
its own team (`refused.fact_owner`). Prints `revised f001 to revision 2
[<ulid>]`.

### `teamwire facts retire <id> --reason R [--replaced-by ID] [--json]`, `accept <id> [--json]`, `reject <id> --reason R [--json]`, `purge <id> --reason R [--json]`

`retire` moves an `active` or `proposed` entry to `retired`, with the reason
and an optional replacement. `accept` moves `proposed` to `active`. `reject`
moves `proposed` to `rejected`, with the reason. Only the user and the lead
accept and reject. `purge`, the user's alone, empties the text, evidence and
recheck of every revision and the output of every check, sets `purged`, and
keeps who purged it, when and why. No event row copies an entry's text, so
no copy of a secret is left in `facts.db`. Each prints `<verb> f001
[<ulid>]`.

### `teamwire facts check (<id> | --team T | --repo PATH) (--in DIR | --pinned-in DIR) [--timeout S] [--json]`

Runs the `recheck` of each selected `active` or `proposed` fact the caller
may see, with `sh -c` in DIR, each bounded by `--timeout` (default 120 s,
at most 600). Each run stores the exit code, the HEAD of DIR, the anchors'
blobs at that HEAD (when DIR is a checkout of the fact's repository) and
the last 400 characters of output. A fact with no `recheck`: a single `<id>`
is refused with `<id> has no recheck command`; with `--team` or `--repo` it
prints `<id> skipped: no recheck command` and stores nothing. Each other
line is `f001 passed at <commit> in <n> s` or `f002 failed with exit <code>
at <commit> in <n> s: <output>`. Exit 0 when every check that ran passed, 2
when any failed, 1 on a refusal.

`--pinned-in DIR` asks that DIR is a git checkout with a detached HEAD, not
inside any member's worktree. When the teams cannot be listed, or one team's
store cannot be read, the check is refused with exit 1 and the reason,
since that team's worktrees cannot be ruled out. DIR holds a fact's repository when DIR's own
repository key is the fact's, or when DIR's `origin` remote is a local path,
plain or `file:///`, whose repository key is the fact's. That second rule
covers the closer's clone: verify's pin wants a clone made with `git clone`,
which has its own git folder and so its own key. A network URL (`https://`,
`ssh://`, `git@host:path`) never matches. A fact of another repository is
refused for a single id and skipped for `--team` or `--repo`. It does not compare with
verify records, because one run covers many members. A member may leave out
`--in` and runs in its own `cwd`; it may not name another directory. A
closer re-checks with `--pinned-in` only. The user names `--in` or
`--pinned-in`. A member of a team that is `closing` or `closed` is refused
with `refused.team_closed`, as for every other write, because its check
row names its team. The user's `--team T` stays allowed after T closes: it
only selects T's facts, and the user's rows name no team. An entry whose
newest check of its newest revision passed
shows the grade `checked`. A passing check in a member's checkout
at its HEAD clears that member's `fact-stale` flag for the fact.

## Harness and server entry points

These are started by a harness, not typed by people. When a member hook gives
up before its work starts, it prints one `teamwire hook: <why>` line on stderr
and still exits 0.

| Command | Started by | Does |
| --- | --- | --- |
| `teamwire hook turn-end [--team T --role R]` | a member's Stop hook | Like `claude-stop`, on the harness the member row names. `claude-stop` is the older name of the same hook. |
| `teamwire hook post-tool [--team T --role R]` | a member's PostToolUse hook | Like `claude-post-tool`, on the member's harness. A harness without an in-turn hook gets no reply. |
| `teamwire hook permission --team T --role R` | a Claude Code member's PermissionRequest hook | Records the call as `dialog.opened`, waits up to 100 s for the lead's `dialog answer`, then prints Claude Code's allow or deny reply, or nothing. Accepted only with the member's token and for the member's current session. Never answers a call it marked unanswerable. Always exits 0. |
| `teamwire hook lead-tool [--harness ID]` | the lead's tool hook (ADR 0035), after each of the lead's tool calls | Parses the call with the named harness (`claude-code` when absent). When the session leads an open team, prints the in-turn reply `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":<note>}}` when the call is a member's work, or when anything was never typed into the lead's pane (the undelivered note below), or both, joined by a newline. A member's work is an edit to a file under a member's `repo` or `cwd` and outside `$TEAMWIRE_HOME`, a build or test run (`cargo`, `npm`, `pnpm`, `yarn`, `bun`, `go`, `pytest`, `make` and the like, and a `.sh` script whose name holds `test`, `gate`, `build` or `check`), `git commit`, `merge`, `rebase`, `cherry-pick`, `revert`, `am`, `apply`, `pull`, `push` or `worktree add`, and `gh pr create` or `merge`. The note is `[teamwire:<team>] You lead team <team>, so leave <this edit to PATH, this build or test run, this git merge, ...> to its members: reprompt the member that owns the work, or brief a new one. If the user asked you to do it yourself, carry on.` It names every team the session leads that the call concerns. The undelivered note is read at every call, not only for member work (ADR 0043 decisions 1 and 4): one line per delivery to the lead in state `undelivered`, `teamwire: <id> (<type> from <sender>) was never typed into your pane. Read <team dir>/comms/<id>.md, then run teamwire received <team> <id>.`, and one per member whose newest result is `undelivered`, `teamwire: <role>'s result #<n> was never typed into your pane. Read <result file>, then run teamwire received <team> <role>.`, until the lead marks it read. It never blocks the call. Returns nothing in a member session, for a subagent's call, for a harness with no tool parser, or on any error. Opens stores read-only, only after the call matched, and writes nothing, inside a bound of about 5 s. Always exits 0. |
| `teamwire hook lead-stop [--harness ID]` | the lead's Stop hook | Like `claude-lead-stop`, parsing and holding with the named harness (`claude-code` when absent). For a pi lead, which starts the watch with the lead package's tool, the note is `[teamwire:<team>] no watch is running; start it with the teamwire_watch tool (team "<team>") before you stop.` The hold also carries the undelivered note of `lead-tool`, after the other notes. |
| `teamwire hook claude-stop` | a member's per-run Stop hook | Route A of ADR 0007: hold once for report gaps or unread messages, else write the result and deliver it. Reads the hook input on stdin. Always exits 0. |
| `teamwire hook claude-post-tool` | a member's per-run PostToolUse hook | Returns a reminder of unread message ids as `additionalContext`, once per id. When the member's context fill has reached its handoff point, it adds one note per generation (key `handoff-note:<role>:<generation>`) that names `teamwire handoff --guide` and `reports/<role>.handoff.md`, after the reminder. A `handed_off` message whose whole body fit in the typed line is not unread. Always exits 0. |
| `teamwire hook claude-lead-stop` | the lead's Stop hook, from the teamwire plugin (ADR 0018) | Holds the lead's stop once when the session leads an open team with a started member that has no completion for its current generation and no live watch lease, with one line per team naming `teamwire watch <team>`. When the session leads an open AFK team and nothing will wake the lead (no open team this session leads has a working member and a live watch lease), it holds once more with `[teamwire:<team>] AFK run: nobody will answer you. If you were about to ask the user, decide it yourself, add it to <team dir>/afk/decisions.md, and carry on. If the work is finished, add the reporter, then run `teamwire close <team>` once <team dir>/afk/REPORT.md exists. If a command you started will wake you, stop again.` (`<team dir>` is the absolute `$TEAMWIRE_HOME/teams/<team>`). For an AFK team that has never had a member, the part after `carry on.` reads `The team has no members yet: add the ones the task needs, or, if the run is over, run `teamwire close <team>`, which needs no report for a team that never had a member.`, because close accepts such a team without a report. Past the budget that note is `[teamwire:<team>] budget spent at <RFC 3339 ms Z>: start no new implementer. Finish what is running, add the reporter if it has not run, then run `teamwire close <team>` once <team dir>/afk/REPORT.md has every heading. If a command you started will wake you, stop again.` When the no-watch note also applies, both come back in one reply, joined by a newline. It also holds for the undelivered note of `lead-tool`, one line per item never typed into the lead's pane, after the other notes. Returns nothing in a member session (any non-empty `TEAMWIRE_TEAM`, `TEAMWIRE_ROLE` or token), for a subagent, on a continued stop, or on any error. Opens stores read-only and writes nothing; every store read, the lead harness's included, happens inside a bound of about 5 s. Always exits 0. |
| `teamwire --home H mcp [--team T --role R [--token K] \| --lead \| --facts]` | the harness, from `mcp.json` | The stdio MCP server (`docs/api/mcp.md`). A member's token comes from `TEAMWIRE_TOKEN` when `--token` is absent (ADR 0011). `--facts` serves only `team_facts` and `team_fact`, for the user, with no team, and refuses every call with `refused.identity` when a member variable is set. The user registers it by hand, as `examples/mcp/facts.json` shows; teamwire registers it nowhere. |

## Maintenance

| Command | Does |
| --- | --- |
| `teamwire doctor [--base REF]` | Read-only checks: `quick_check` on each team database, schema versions (a team at an older schema passes, with a note that the next write migrates it), free disk (a failure below 200 MB, the same floor as launch), network filesystem, stale close locks (a lock is stale when its pid is gone or now belongs to a process that started at another time) and watch leases (stale when the pid is gone, or alive with a heartbeat over 600 s old), herdr's session hook present, `.worktrees/` ignored in the current repo, harness and host binaries on `PATH`, `claude --version` and `claude --help` (a warning when the help lacks any of `--session-id`, `--resume`, `--permission-mode`, `--append-system-prompt-file`, `--settings`, `--mcp-config`, `--model`, `--effort`), the host's version (`herdr --version` or `tmux -V`; a probe that fails or takes over 5 s is a warning), a warning naming, never showing, any of `ANTHROPIC_API_KEY`, `ANTHROPIC_AUTH_TOKEN`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CODE_USE_BEDROCK` or `CLAUDE_CODE_USE_VERTEX` that is set (each overrides the stored login for every member), a warning per open team with a member that another teamwire build started, a `facts store` line for `$TEAMWIRE_HOME/facts/facts.db` (`ok, schema version <n>`, `ok (not created yet)` when the file is missing, or a failure when `quick_check` finds a problem, the file cannot be opened, or its version is newer than this binary), a per-team check `team <team> counters` that fails when a message counter is below the largest id in use or its counter row is missing (`counter <name> is missing but <n> is in use`), and prints the SQL statement that repairs it (doctor never runs the repair), the teamwire plugin installed at user scope, enabled, and with the files Claude Code loads matching this binary (not compared when this binary is a build under `target/`), a failure for a leftover ADR 0012 skill or MCP entry (`old lead setup`), and a warning for a local- or project-scope `teamwire` entry in the current directory, which Claude Code starts as a second server beside the plugin's. A plugin whose files match what this binary renders for the home it was installed for, but whose home differs from this run's, is a warning and gives no `teamwire install` advice: `warn teamwire plugin: installed for state directory <A>; this run uses <B>` (`<A>` reads `~/.teamwire (the default)` for a plugin installed for the default directory). Any other difference stays a failure. Doctor also prints a host line, for herdr and tmux, with the reason for the pick: `ok   host: herdr (HERDR_ENV is 1)`, `host: tmux (TMUX is set)`, `host: tmux (both HERDR_ENV and TMUX are set; the nearest parent is tmux)` or `host: herdr (both HERDR_ENV and TMUX are set; no parent is tmux or herdr, so herdr first)`. With no host the old line stays. Exit 0 when all pass, 2 otherwise. When `pi` is on PATH, doctor also lists a `pi on PATH` line with its version, and checks the pi lead package (`pi lead package`): not listed in pi's `settings.json` is ok and names `teamwire install --harness pi`, files at `$TEAMWIRE_HOME/pi-package/` that are not this binary's (not compared for a build under `target/`) are a warning. `--base REF` (default `HEAD`) names the commit members start from; it changes only the spec-kit lines. Inside a git repository (the nearest folder at or above the current one that holds `.git`) whose root holds `.specify/` on disk, or whose `--base` commit holds it, doctor also prints nine spec-kit lines after `.worktrees ignored`. Each is `ok` or a warning, never a failure. Each names the ref and its short commit id as `in <ref> (<sha7>)`, and each warning names the file and one action, ending `then commit on <ref>` where a commit is needed. A worktree is cut from a commit, so the lines read files from that commit (`git rev-parse`, `git ls-tree`, `git show`), never from git's index or the disk, except where a line below says so. The lines: `spec-kit version` (the `version` in the committed `.specify/integration.json`; ok on the 1.3 line, naming the tested release 1.3.3.dev0, spec-kit commit c438494; a warning outside it, with the action to run `specify integration upgrade <key>` with spec-kit 1.3 installed), `spec-kit committed` (compares the disk with the commit, by design: each file of `.specify/` and each `speckit-` entry of `.claude/skills/` and `.pi/prompts/` that is on disk but not in the commit, named as changed, new, untracked, or git-ignored with the rule and its file; the feature pointer and what spec-kit's own `.specify/.gitignore` ignores are left out; the action removes each ignore rule and names the exact `git add`, with the edited ignore file; when `<ref>` is not the checked-out branch, it ends `run git switch <ref> and commit there, or commit here and merge this branch into <ref>`), `spec-kit constitution` (the committed constitution holds no template placeholder such as `[PROJECT_NAME]`; the line says when the copy on disk differs), `spec-kit integrations` (lists the committed `integration.json`'s `installed_integrations` and its older `default_integration` and `integration` keys, and warns for each one whose command folder has no `speckit-` entry in the commit: `claude` `.claude/skills/speckit-*`, `pi` `.pi/prompts/speckit.*.md`; a folder on disk but not committed points at `spec-kit committed`; a broken file gets `delete it, run specify integration install <key> for each integration members use`), `spec-kit git extension` (a warning when the committed `.specify/extensions.yml` lists `git` under `installed:`, as an id or a mapping with an `id`, in any YAML form `PyYAML` reads that doctor's reader knows; action `specify extension remove git`), `spec-kit hooks` (a warning for each hook in the committed `extensions.yml` with `optional: false`, not `enabled: false` and no `condition`, of an extension other than `git`, since every spec-kit command file says the agent MUST run it; it names the extension, command and event, and the action is to read what it runs, then `specify extension remove <id>` or set `optional: true`), `spec-kit events` (a warning only for hooks spec-kit really wrote in the commit: a `.claude/settings.json` hook tagged `"__speckit_event__": true`, `.specify/events.py`; a manifest that declares `events:` while spec-kit wrote no hook is ok, with a note; the action names `specify extension remove <id>`, `specify extension disable <id>` or `specify integration upgrade <key> --force --integration-options="--events false"`), `spec-kit feature pointer` (asks `git check-ignore --no-index` on the working tree whether `.specify/feature.json` is ignored; a pointer tracked in the commit gets `git rm --cached .specify/feature.json`) and `spec-kit workflows` (always ok; lists the workflow ids in the committed `.specify/workflows/workflow-registry.json` and says teamwire starts none of them). A `--base` that git cannot resolve, or a git that refuses the repository, gives one `spec-kit base` warning that quotes git's first stderr line, and no other spec-kit line. Any other git error is quoted as git said it; "not in" the commit is said only when `ls-tree` does not list the path. An `extensions.yml` the reader cannot read (an anchor, a tag, an unclosed list) is a warning that says to check the file by hand, never ok. No spec-kit line is a `FAIL`, so none of them refuses `teamwire afk start`, which runs these checks with `HEAD`. AFK with spec-kit runs only from a `spec.md`, `plan.md` and `tasks.md` the user already reviewed. Doctor reads these files and asks git; it never runs `specify`. Outside such a repository it prints none of these lines. Doctor also prints an `evidence` line after the spec-kit lines (ADR 0068): `ok   evidence: your copy at <path>, as of <date>, <n> entries`, or `ok   evidence: built in, as of <date> (run teamwire install or teamwire evidence pull for your own copy)`, or a warning that quotes the problems of a user copy that breaks the rules. When `$TEAMWIRE_HOME/evidence/` is the top of its own git repository and has uncommitted changes, a `warn evidence folder: <folder> has uncommitted changes; ...` line follows. Neither is ever a `FAIL`, so the evidence never refuses `teamwire afk start`. |
| `teamwire install [--dry-run] [--force] [--harness ID[,ID]] [--evidence pull\|replace\|builtin\|builtin-replace\|skip] [--evidence-git yes\|no]` | Installs the teamwire plugin `teamwire@teamwire` (ADR 0018): writes a local marketplace to `$TEAMWIRE_HOME/claude-plugin/` holding the skills (`skills/teamwire/SKILL.md` with the four files beside it, `reference.md`, `recovery.md`, `sets.md` and `speckit.md`, `skills/afk/SKILL.md`, which Claude Code lists as `/teamwire:afk`, `skills/evidence-refresh/SKILL.md`, which Claude Code lists as `/teamwire:evidence-refresh`, and `skills/manager/SKILL.md`, which Claude Code lists as `/teamwire:manager`), the lead's MCP server `<this binary> [--home DIR] mcp --lead` the lead's Stop hook `<this binary> [--home DIR] hook claude-lead-stop`, and the lead's tool hook `<this binary> [--home DIR] hook lead-tool --harness claude-code` on `PostToolUse` for every tool call (ADR 0035, ADR 0043), then registers it at user scope through `claude plugin marketplace add|update` and `claude plugin install|update|enable`. The plugin's version is a hash of its files, every skill file included, so a new binary or skill is a new version. Then removes an ADR 0012 setup: the stamped skill under `<claude dir>/skills/teamwire/` and the user MCP entry `teamwire` (through `claude mcp remove`). Skips what is already current. Refuses, before any change, a skill edited by hand, an MCP entry named `teamwire` that is not the lead's server, a marketplace named `teamwire` from another source, a binary inside a `target/` directory, and a `claude` whose `plugin` command does not run; `--force` passes the first four. A foreign MCP entry is described with secret flag values (`--token X`, `--token=X`) hidden and URLs printed without user info or query. Exit 0 when done or when nothing needed a change, 1 when refused or when a change failed before anything was changed, 2 when a change failed after another was made (the message lists what was done; run it again). `--harness` names the harnesses to install for (`claude-code`, `pi`). A name that is not on PATH is refused with exit 1, and an unknown name is a usage error, exit 3. Without it, a terminal gets a numbered selector of the harnesses found on PATH, all selected by default, and a script without a terminal gets `claude-code`. For pi, install writes the lead package to `$TEAMWIRE_HOME/pi-package/` (the lead extension, which registers `mcp --lead`, runs `hook lead-stop --harness pi`, `hook lead-tool --harness pi` and the `teamwire_watch` tool; the skill with its pi part; the four files beside it, `reference.md`, `recovery.md`, `sets.md` and `speckit.md`; and `skills/teamwire-evidence-refresh/SKILL.md`, the evidence-refresh skill under the name `teamwire-evidence-refresh`, which pi lists as `/skill:teamwire-evidence-refresh`) and lists it with `pi install <dir>`, run with `PI_OFFLINE=1`, only when pi's `settings.json` does not list it yet (ADR 0030). pi loads the folder in place, so changed files need no second `pi install`; install prints that open pi sessions see the change after a restart. After the lead setup, on every install, also when the setup is already current, install runs an evidence step (ADR 0067, ADR 0068). With no user copy it makes `$TEAMWIRE_HOME/evidence/` as `teamwire evidence pull` does, filled from the upstream copy, and asks `Keep your evidence folder as a git repository? [Y/n]` with a terminal; without one `--evidence-git yes\|no` decides, and its default is yes. A fetch that fails, or an upstream copy that breaks a rule, writes the compiled-in copy and prints `could not fetch <url>: <reason>; wrote the built-in evidence as of <as_of>; run teamwire evidence pull later`. When git is wanted but does not run, the step is refused and no folder is made. With a user copy it prints the comparison `evidence pull` prints, asks `Replace yours with teamwire's? [y/N]` with a terminal, and without one keeps the copy and names the command that replaces it from the same source: `teamwire install --evidence replace` after a fetch, `teamwire install --evidence builtin-replace` after the built-in comparison; a replace backs up the folder first and, in a git folder, commits `evidence: install, as of <as_of>`. A failed fetch keeps the user's copy and says so. `--evidence` picks the step: `pull` (the default) as above, `replace` fetches and replaces without asking (a failed fetch is then a failure), `builtin` uses the compiled-in copy with no fetch and the same comparison, `builtin-replace` replaces the user's copy with the compiled-in one without asking and with no fetch (with no user copy it acts as `builtin`), `skip` leaves the evidence alone and prints nothing. `--dry-run` prints the evidence plan (`would fetch ...`, `would make <folder> a git repository`) and fetches nothing. An evidence step that fails is exit 2 when the lead setup was changed before it, and exit 1 when nothing else changed. |
| `teamwire uninstall [--dry-run] [--force]` | Runs `claude plugin uninstall` and `claude plugin marketplace remove`, deletes `$TEAMWIRE_HOME/claude-plugin/` (the whole plugin directory, every skill file), and removes an ADR 0012 skill and MCP entry with the same refusals as `install`; `--force` removes an edited skill, a foreign entry, or a marketplace named `teamwire` from another source anyway. A binary under `target/` may uninstall. Exit codes as for `install`. `claude plugin uninstall` leaves the plugin's cache folder on disk, which is Claude Code's behaviour: Claude Code keeps it at `<claude dir>/plugins/cache/teamwire/teamwire/<version>/`, one folder per installed version. `uninstall` does not delete it. When `pi` is on PATH, it also runs `pi remove <dir>` for a listed lead package and deletes `$TEAMWIRE_HOME/pi-package/`. |
| `teamwire export <team> [--out FILE]` | Every record as JSON lines with CloudEvents-style names (STO-14). A member record carries `quiet`, whether the member is quiet in effect, and `set`, its set label or `null`. From a member session the lead's session id is left out: `team.lead_session` and the `old_session` and `new_session` of every `team.lead_adopted` event are null, and the asks and the progress updates are left out. |
| `teamwire metrics [<team>] [--since DURATION] [--json]` | Local metrics from the event rows (`docs/metrics.md`). With a team name, a team that is closed is read from its newest archive under `$TEAMWIRE_HOME/archive/`; a team never seen is refused. `teamwire.member.tokens` lines cover Claude Code and pi members alike; what each harness reports is in `docs/metrics.md`. A `teamwire.member.cost` line gives the dollars a member's harness recorded, per model, to exactly 4 decimal places, such as `teamwire.member.cost{team=alpha,role=readb,kind=reviewer,model=openai/gpt-6.2-astra,effort=high,task_class=judgement} 1.5878 usd`. Only pi records money: a Claude Code member, and a model whose total is 0, gets no such line, and a missing line means "not recorded". When the named team's store cannot be read (for example a schema newer than this binary), it prints the error and exits 6; without a team, an unreadable team is a warning and the exit stays 0. |
| `teamwire metrics export [--once]` | Sends events after the export mark to the OTLP endpoint, then moves the mark. A batch stops before the first unsent event whose 60-second bucket has not ended, so each bucket is sent as one point (ADR 0005); events of the current minute go in a later export. Without `--once` it repeats every 60 s until stopped; with `--once` it makes one pass and exits. When export is off it exits 0 at once. It also exits 0 when one team's store cannot be opened; that is intended, so one damaged team cannot stop the repeating exporter. |
| `teamwire version` | Binary version, as `<crate version>+<12 hex commit>` (or `+unknown` when the build found no git commit), and the schema version it writes. |
