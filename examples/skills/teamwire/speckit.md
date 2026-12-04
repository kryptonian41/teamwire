# teamwire with spec-kit

Read this file when the team builds a feature with GitHub's spec-kit: before you plan the team, and again at each step of "The flow" below.

## Spec-kit features

GitHub's spec-kit (https://github.com/github/spec-kit) writes a spec, a plan
and a task list before any code. Each spec-kit command is a prompt file that
one agent session follows. No spec-kit code reads `tasks.md`, and spec-kit
runs no task in parallel. teamwire reads it: `teamwire speckit draft
<tasks.md>` prints the files each pair of phases and stories shares, the
tasks that change no file, the tasks whose files no other task names, and a
DRAFT `owns` list per story (ADR 0044). A teamwire team runs a spec-kit feature with
spec-kit's own commands, each in the seat whose rules fit it, and spec-kit
stays unchanged. Start the team spec from `teamwire preset speckit`. These
facts come from spec-kit 1.3.3.dev0 at commit c438494, the version that
`.specify/integration.json` records and doctor's `spec-kit version` line
prints. Check them again after a spec-kit upgrade.

No run has tested one part of this section. Tell the user before you pick
it:

- A split per user story: the merge of tick lines from parallel members,
  the fix round on a branch cut from the integrator's branch, and the
  per-member `outside-owns` waivers. The pilot ran one implementer.

AFK runs a spec-kit feature only from a `spec.md`, `plan.md` and `tasks.md`
that the user already reviewed and committed. The spec stage needs the
user four times: the answers at both question stops, the review of
`spec.md` and `plan.md`, and the ticks on the `checklist` command's
checklists. An AFK lead answers every question itself, so the user would
come back to code built on a spec nobody reviewed. From a reviewed spec,
AFK runs the flow as for a finished `tasks.md` (below): the plan reviewer,
the build, the closer and the fix rounds.

### What the base branch must hold

A worktree holds only committed files, so commit these on the base branch
before launch:

- `.specify/`, from `specify init --here --force --integration claude`, or
  with the integration of your first member harness.
- The command folder of each member harness. Add pi's with
  `specify integration install pi`.
- A written `.specify/memory/constitution.md`. `init` leaves it as a
  template full of placeholders. Write it with the user, through spec-kit's
  `constitution` command, before the first feature.
- No git ignore rule for a command folder. `specify init` advises adding
  `.claude/` to `.gitignore`, but then no worktree member gets the spec-kit
  commands.

Then run `teamwire doctor --base <base>` from the repository, with the
branch the first member starts from, and read its nine `spec-kit ...`
lines. Without `--base`, doctor reads `HEAD`. Every line names the ref and
its commit, as `in <ref> (<sha7>)`, and reads files from that commit, the
one a worktree is cut from. Two lines also look at the disk:
`spec-kit committed` lists each spec-kit file on disk that is not in the
commit, and `spec-kit feature pointer` asks git whether it ignores
`.specify/feature.json`. Doctor prints the section when `.specify/` is in
that commit or on disk at the repository's root. A ref git cannot resolve
gives one warning and no other spec-kit line. Each line is `ok` or `warn`,
never `FAIL`, so none of them stops a launch, but doctor exits 2 on a
`warn`. A `warn` names the file and one action that fixes it. Fix each one
before launch:

| check | a `warn` means, and the action that fixes it |
| --- | --- |
| `spec-kit base` | Printed alone, in place of the nine lines, when git cannot resolve the `--base` ref to a commit. Pass `--base` a branch or commit that exists, or make the first commit. When git refuses for another reason, such as dubious ownership, the line quotes git's first stderr line: run `git status` in the repository to see why. |
| `spec-kit version` | `.specify/integration.json` in the commit records a version outside the 1.3 line, or none. The `ok` line prints the version and says the guidance was tested with 1.3.3.dev0 (spec-kit commit c438494). With spec-kit 1.3 installed (`specify --version`), run `specify integration upgrade <key>` for each integration, then commit on the ref. With no version recorded, fix `.specify/integration.json` as the `spec-kit integrations` line says. |
| `spec-kit committed` | A spec-kit file is on disk but not in the commit, so a worktree member does not get it: a file under `.specify/`, except `feature.json` and what `.specify/.gitignore` ignores, or a `speckit-` entry of `.claude/skills` or `.pi/prompts`. The line names each path as changed, new (in git's index but not in the commit), untracked or git-ignored, with the ignore rule and its file and line. Remove each ignore rule it names, such as the `.claude/` rule that `specify init` advises. Run the `git add` it prints, which also names each ignore file you edited, such as `git add .claude/skills/speckit-* .gitignore`, then commit on the ref. When the ref is not the checked-out branch, run `git switch <ref>` and commit there, or commit here and merge this branch into the ref, as the line says. |
| `spec-kit constitution` | `.specify/memory/constitution.md` in the commit still holds a template placeholder, such as `[PROJECT_NAME]`, or is not in the commit. A written copy on disk that is not committed does not count, and the `ok` line says when the copy on disk differs. Write it with spec-kit's `constitution` command, such as `/speckit-constitution`, then commit it on the ref. |
| `spec-kit integrations` | An integration listed in the committed `.specify/integration.json`, in its current or its older format, has no command folder with `speckit-` command files in the commit: `.claude/skills/speckit-*` for `claude`, `.pi/prompts/speckit.*.md` for `pi`. Run `specify integration upgrade <key>`, then commit the folder on the ref. A folder that is only on disk is committed as the `spec-kit committed` line says. When `integration.json` is missing, run `specify integration install <key>` for each integration members use, then commit. When it is broken, delete it first. The `ok` line lists the installed integrations. |
| `spec-kit git extension` | `.specify/extensions.yml` in the commit lists the `git` extension under `installed:`, but teamwire owns the branches and worktrees. Run `specify extension remove git`, then commit on the ref. |
| `spec-kit hooks` | `.specify/extensions.yml` in the commit has a hook that a member must run (`optional: false`), from an enabled extension other than `git`. The line names each extension, its command and its event. Read what each command runs, then run `specify extension remove <ext>` or set `optional: true` on the hook in `.specify/extensions.yml`, then commit on the ref. `specify extension disable <ext>` also clears it. A hook or extension with `enabled: false` does not count. |
| `spec-kit events` | A spec-kit runtime event is set up in the commit: `.claude/settings.json` holds a hook tagged `"__speckit_event__": true`, or `.specify/` holds the events script those hooks run. Each hook runs a spec-kit script in every member session. Run `specify extension remove <ids>` or `specify extension disable <ids>`, or `specify integration upgrade <key> --force --integration-options="--events false"` for each installed integration, then commit on the ref. A manifest that declares `events:` while spec-kit wrote no hook, such as a disabled extension or an integration with `--events false`, is `ok`, with a note. |
| `spec-kit feature pointer` | git does not ignore `.specify/feature.json`, so members would commit their pointer to the feature: add `feature.json` to `.specify/.gitignore`, then commit on the ref. When the file is tracked in the commit, the ignore rule does not apply, because git ignores only untracked files: run `git rm --cached .specify/feature.json`, then commit on the ref. |
| `spec-kit workflows` | Never a `warn`. The line lists the installed workflow ids and says teamwire starts none of them. |

`specify init` also installs a workflow,
`.specify/workflows/speckit/workflow.yml`, listed in
`.specify/workflows/workflow-registry.json`. Nothing runs it unless someone
runs `specify workflow run`, and no teamwire member does.

The `git` extension creates and switches branches, and teamwire owns the
branches. An extension with `events:` writes hooks into
`.claude/settings.json`, and those hooks run unreviewed with the member's
rights. Remove such an extension before launch. An
extension declares its `events:` in its own manifest,
`.specify/extensions/<id>/extension.yml`, not in `.specify/extensions.yml`,
and `.specify/integration-events.yml` overrides them. Doctor warns only on
the hooks spec-kit really wrote.

Any other extension can register hooks in `.specify/extensions.yml`. Every
spec-kit command tells the member to run each enabled hook that has
`optional: false`, before or after the command, and to wait for it. One
such hook demands a merged pull request before `tasks`, which a worktree
member cannot produce, and a hook can also commit, push or switch branches.
Doctor's `spec-kit hooks` line names each mandatory hook with its extension,
event and command. Clear each one before launch: read what it runs, then
remove the extension or make the hook optional, then commit.

### How each harness runs a spec-kit command

| harness | command files | how a member runs `implement` |
| --- | --- | --- |
| Claude Code | `.claude/skills/speckit-<cmd>/SKILL.md` | `/speckit-implement <scope>` |
| pi | `.pi/prompts/speckit.<cmd>.md` | teamwire starts pi with `--no-approve` (ADR 0029), which skips the folder's prompt files. The brief says: read `.pi/prompts/speckit.implement.md` and follow it, with `$ARGUMENTS` set to the scope. |

The other commands follow the same pattern, such as `/speckit-analyze`,
`$speckit-analyze` or `.pi/prompts/speckit.analyze.md`. A scope is plain
text, such as `Implement only Phase 3 (US1)`. The seat rules name no
spec-kit command, so write the form for the member's harness in its brief.

### The flow

1. **Spec.** A `spec` implementer in its own worktree owns
   `specs/NNN-name/`. Its brief names the folder and gives the feature
   description. It runs `specify`, then `clarify`, and stops after each
   one with its questions, which you bring to the user. It then runs `plan`
   and `tasks`, and commits after each command. The user reviews `spec.md`
   and `plan.md`.
2. **Check.** Add a plan reviewer with `teamwire launch --add`. Its `cwd`
   is the spec member's worktree, such as `<repo>/.worktrees/myteam-spec`
   for the branch `myteam/spec`. It runs `analyze`, which writes nothing, and reads the briefs.
   It also runs any task in `tasks.md` that claims "confirm the new tests
   fail", in its own scratch copy under `$TEAMWIRE_SCRATCH`, outside the
   repository, because a claim
   that is half false can lead the implementer to weaken tests.
   Reprompt the spec member once with the findings that hold. Run no second
   analyze on the same plan.
3. **Build.** One `impl` implementer runs `implement` phase by phase over
   the whole `tasks.md`. Its `base` is the spec member's branch, so the
   feature folder is in its worktree.
4. **Join.** Only when the stories split (below). The integrator merges the
   Foundational branch first, then the stories in priority order.
5. **Close.** The closer runs `converge` beside its usual checks. The
   owners fix what it finds.

**Remove spec-kit on the pull request branch (REMOVE SPEC-KIT).** When the
user wants spec-kit's files out of the pull request, cut the pull request
branch from the head that ships: the integrator's joined head when the
stories were split, else the implementer's last verified head, the head of
its newest `PASS`. Make the removal commit there, never on the implementer's own
branch. The implementer's check tests `specs/NNN-name/tasks.md`, so a
removal on its branch fails every later verify, a `FAIL` takes no waiver,
and `close --role` then refuses it. When the removal is already on the
implementer's branch, run
`teamwire amend <team> --role <role> --check CMD --reason TEXT` with a check
that does not test `tasks.md`, such as its test command alone, then
`teamwire verify <team> --role <role>` again. Amend's note starts the
member's next generation.

When the user brings a finished `tasks.md`, committed with its `spec.md` and
`plan.md`, leave out the spec member, but the plan reviewer still runs
`analyze` on it before any implementer starts, because no member has read
that spec yet. Its `cwd` is a checkout of the branch that holds the spec,
such as your own checkout. That checkout may have no
`.specify/feature.json`, so its task says to run analyze's scripts with
`SPECIFY_FEATURE_DIRECTORY=specs/NNN-name` and
`SPECIFY_FEATURE_NO_PERSIST=1` set. The user fixes what holds and commits
it. Then cut the implementer's branch from that branch.

### Rules for the briefs

- **One spec at a time.** `specify` picks the next folder number by
  scanning `specs/`. Each spec member scans `specs/` in its own worktree,
  so two spec members on branches cut from the same base pick the same
  number, even when they run one after the other. Run one spec member at a
  time, and name its folder, such as `specs/001-user-auth/`, in its brief.
  Spec-kit issue #4270 is the related upstream report.
- **Questions.** `specify`, `clarify` and `checklist` wait for an answer in
  chat, and the seat rules forbid that wait. So the spec member stops once
  per batch of questions:
  1. It runs `specify` and stops with its questions from `specify`, at
     most 3. `specify` ranks no option, so the member marks its own
     recommended option for each question and says the mark is its own.
  2. You ask the user and reprompt it with the answers. It writes them into
     `spec.md` the way `specify`'s own steps say: it replaces each
     `[NEEDS CLARIFICATION]` marker with its answer, re-runs `specify`'s
     validation, and ticks each item of `checklists/requirements.md` that
     now passes. Then it runs `clarify`'s scan, and stops again with
     clarify's questions, at most 5, each with clarify's recommended option.
  3. You ask the user and reprompt it again. `clarify` asks one question at
     a time in chat, so the member cannot run it with a batch of answers.
     It follows clarify's write steps by hand with your answers, then runs
     `plan` and `tasks`.

  Both batches go in clarify's `## Clarifications` section of `spec.md`,
  under `### Session YYYY-MM-DD`, one line per answer in clarify's format
  `- Q: <question> → A: <answer>`, so `spec.md` has one place for every
  answer.

  A stop with no questions records no stop. `specify` asks only when no
  reasonable default exists, so it often asks none, and `clarify`'s scan
  can report no critical ambiguities. Then the member goes on to the next
  command: from `specify` to `clarify`'s scan, and from the scan to `plan`.

  A further stop is allowed only when an answer raises a new question. The
  member never answers a spec-kit question itself, unless your reprompt
  says to take the recommended option: the member's own mark at stop 1 and
  clarify's at stop 2. Then it lists each such answer under Decisions I
  made, with whose mark it took, so the user can tell those answers from
  the user's own in `spec.md`.

  At each stop the member writes its questions under the heading
  `Questions for the parent` in its report and records
  `teamwire done --status blocked --summary "3 questions for the parent. ..."`,
  with its own count, or `1 question for the parent.` for one question.
  Its check fails at that stop, and its seat allows `blocked` with a
  failing check. A question round is a result with status `blocked` whose
  summary, after an optional leading `handoff: `, matches
  `^[1-9][0-9]* questions? for the parent\.`. Such a result is a question round, not a failure.
  The result reaches you once, like any result, and the watch keeps
  running: until your reprompt it counts the member as waiting for you,
  not as finished, so no `TEAM-COMPLETE`, `SILENT` or `LATE` line comes for
  it, and the same watch follows the member after the reprompt. Send the
  answers with
  `teamwire send <team> --to spec --type reprompt --file <answers>`. The
  member records `done` only after `tasks` is written and its check passes.

  The spec member is an implementer. Its seat rules say to ask by question
  message, keep working, and decide and finish when no answer comes. That
  rule would let it answer spec-kit's questions itself. So the spec
  member's brief carries this override line, word for word:

  > At spec-kit's question stops, this brief replaces your seat's rule on
  > questions. Send no question message, and never decide a spec-kit
  > question yourself, even when no answer has come. Write the questions
  > under the heading 'Questions for the parent' in your report, record
  > your completion with status `blocked` and the summary
  > `N questions for the parent. ...` with your count
  > (`1 question for the parent.` for one), and stop until
  > the lead reprompts you with the answers.
- **Checklists.** `specify` writes `checklists/requirements.md` itself and
  ticks each item that passes its validation. An item stays unticked while
  the spec holds a question, such as "No [NEEDS CLARIFICATION] markers
  remain", and after three failed rounds of validation, and `clarify` can
  untick an item that regresses. So after the first question round the
  spec member re-runs `specify`'s validation and ticks each item that now
  passes. `specify` can still leave an item unticked on purpose, or after
  three rounds, with the reason in the checklist's Notes. So before the
  implementer launches, read `checklists/requirements.md`. For each
  unticked item, either waive it in the implementer's brief (quote the item
  and say proceed) or reprompt the spec member to fix it and commit.
  Otherwise the implementer stops on it. `checklist` writes its items unticked, and spec-kit
  says only a reviewer ticks them. The reviewer-only rule is about the
  `checklist` command's checklists. So the user ticks those in
  `specs/NNN-name/checklists/*.md` at the review of `spec.md` and
  `plan.md`. Then reprompt the spec member to commit them before any implementer starts,
  because the implementer's worktree holds only commits. `implement` stops on a checklist with unticked items with
  "Do you want to proceed with implementation anyway? (yes/no)". So the
  stop fires only when a checklist has unticked items, such as one from
  `checklist` that the user left open, or an item of `specify`'s own
  `requirements.md` that is still unticked. The implementer's brief says to
  treat that stop as a question to you.
- **Ticks.** `implement` ticks `[X]` on each finished task in `tasks.md`.
  Put `specs/NNN-name/tasks.md` in each implementer's `owns`, and tell it
  to tick only the lines of its own phases. Lines in separate phases should
  merge cleanly. When they do not, the integrator stops on the conflict.
- **Ignore files.** `implement` writes `.gitignore`: its ignore-file step
  appends spec-kit's critical patterns for the technology it detects, 10 in
  the pilot, most of them unrelated to the feature. The step may also
  create `.dockerignore`, `.eslintignore` and similar files. The preset
  puts `.gitignore` in the implementer's `owns`. The brief says the
  implementer follows the ignore-file step for `.gitignore` only, appends
  only the patterns the step lists, lists each one it added in its report,
  and writes no other ignore file unless its brief owns that file.
- **Test claims.** A task such as "confirm the new tests fail" can be half
  false: in the pilot, three of six new cases passed before the code
  existed. The brief says a "confirm the tests fail" task is finished when
  the cases it names fail, and the implementer never changes a test to
  make it fail.
- **Check.** The implementer's `check` needs `tasks.md`, runs the tests
  and fails on any unticked task, such as
  `test -s specs/NNN-name/tasks.md && <test command> && ! grep -nE '^[[:space:]]*[-*+][[:space:]]+\[[[:space:]]*\][[:space:]]*T[0-9]+' specs/NNN-name/tasks.md`.
  Keep the `test -s`. Without it the check passes when the folder name is
  wrong, because `!` turns grep's missing-file error into success.
  The grep also catches an open task with extra spaces, a tab, an indent
  or a `*` or `+` bullet. The check still passes on a lowercase `[x]` or a deleted task line, so
  the closer counts the ticks (see Converge below).
  When the stories split, a member's `check` is
  `test -s specs/NNN-name/tasks.md && <its own tests>`, with no grep. Wave 1
  cannot pass a grep over the story tasks it does not build, and the tasks
  `converge` appends carry no story label. The integrator's `check` on the
  joined branch carries the whole-file grep instead, so it also catches
  converge's open tasks.
- **Commits.** `implement` has no commit step, and the seat rules ask for a
  commit after each unit. The brief says: commit at the end of every phase
  that has tasks. Each commit holds that phase's code and its ticks, with
  the task ids in the message, such as `T012-T018: US1 user model`.
  Spec-kit's `tasks.md` template writes a `**Checkpoint**` line after the
  Foundational phase and after each story phase, so Setup and Polish have
  none. A phase with no tasks, such as an
  empty Foundational phase, gets no commit. The brief overrides any commit
  line in the notes of `tasks.md`, such as the template's "Commit after
  each task or logical group" or a model's own "Commit after every
  checkpoint".
- **The feature file.** Spec-kit finds the feature through the variable
  `SPECIFY_FEATURE_DIRECTORY`, else `.specify/feature.json`. Spec-kit
  git-ignores `.specify/feature.json`, so a new worktree has none, and a
  team spec sets no environment variable. So the implementer's `setup`
  writes the file, as the preset shows:
  `printf '%s\n' '{"feature_directory": "specs/NNN-name"}' > "$1/.specify/feature.json"`.
  The spec member needs no such line, because `specify` writes the file.
  When a spec-kit script stops with "Feature directory not found", run that
  command with `SPECIFY_FEATURE_DIRECTORY=specs/NNN-name` and
  `SPECIFY_FEATURE_NO_PERSIST=1` set.
- **The constitution.** The seat rules send a member to `CLAUDE.md` or
  `AGENTS.md`, not to `.specify/memory/constitution.md`. Every brief says:
  read the constitution before the first change and follow it. `analyze`
  and `converge` report a conflict with it as CRITICAL.
- **Split per story.** One implementer per user story only when the stories
  after the Foundational phase touch disjoint files. Run
  `teamwire speckit draft specs/NNN-name/tasks.md` and decide from its
  `Stories that share files` line: split only stories it does not name
  together. Show the user that table, the tasks it lists as changing no
  file or touching only their own files, and the split you recommend,
  before you launch. Start each story member's `owns` from its DRAFT list:
  a file there names a task path by its exact path, a partial path such
  as `cmd/send.rs`, a dotted module name or a CI `paths:` glob. The
  draft does not search bare file names, so grep the repository for a
  changed file's name yourself when it is distinctive (ADR 0048). The
  draft finds a root file only through a relative link such as
  `../../AGENTS.md`, so grep for a changed root file's name yourself.
  Check its `Bare names read as root files` too: a bare name such as
  `AGENTS.md` may mean a file in a folder the task names earlier in the
  line (ADR 0049). Check
  each list, and grep for the names a draft cannot see, such as a changed
  function or message text. The command reads a path with a `:12-30` line suffix as the path,
  the indented lines under a task as that task's, and a `*` path as a glob
  over the tracked files. A path must resolve in the repository: a tracked
  file or folder, a new file in a tracked folder, a glob that matches a
  tracked file, or a partial path such as `cmd/send.rs` that ends exactly
  one tracked path. Code in backticks is no path (ADR 0047). Each word with
  a `/` that the command turns away is listed under `Names that are not
  repository paths`, with its task id, and is in no draft. Check each one:
  a new file in a new folder is listed there, and you add it to an `owns`
  list yourself. Such a file still counts in the overlap table, so two
  tasks that write it are not split apart. Pass `--exclude PATTERN`, once per glob, for each folder
  of archived records, which name paths but are not live files: in
  teamwire's own repository, `--exclude 'bench/**'`. Nothing is excluded
  by default. Wave 1 is one member for Setup and
  Foundational. Wave 2 has one member per story, each with wave 1's branch
  as its `base` and its own phase as its scope. Polish comes last, on a
  branch cut from the integrator's branch once the stories are merged.
  Each story member owns `specs/NNN-name/tasks.md`, so launch prints
  `roles <a> and <b> both own overlapping paths (specs/NNN-name/tasks.md and specs/NNN-name/tasks.md)`
  for each pair of them. Expect that warning, which does not refuse the
  launch, and keep `tasks.md` in every member's `owns`: without it each
  tick is flagged `outside-owns:specs/NNN-name/tasks.md`. Each member ticks
  only its own phase's lines, so the merge is clean.
  The integrator merges wave 1's branch, which is cut from the spec
  member's branch, so its diff from `main` holds every file the spec member
  committed, and verify flags each one as `outside-owns:specs/NNN-name/<file>`
  even with no amendment. Put `specs/NNN-name/` in the integrator's `owns`
  beside the merged members' paths, and no such flag comes.
- **Converge.** Start the closer from `teamwire preset closer`, and add two
  steps to its task. First, the closer counts the ticks at each of the
  implementer's commits and checks that no task line is missing, because
  the implementer's check still passes on a lowercase `[x]` or a deleted
  task line. Second, in its own clone, on each head that ships, the closer
  writes `.specify/feature.json` at the clone's root. It then reads the
  clone's `converge` command file of any installed harness, such as
  `.claude/skills/speckit-converge/SKILL.md`, and follows it, running every
  script that file names from the clone's root. The closer never invokes
  `/speckit-converge` from its own session, because its session starts in
  your checkout, so the command would read your checkout's files. It puts
  converge's findings table in the report. The section converge appends to
  `tasks.md` stays in the clone. Converge reads code and runs no tests, so
  its "Converged" is a model's judgement and the closer's other checks
  still run.
- **Spec changes.** Worktrees share no files. The implementer's branch is
  cut from the spec member's branch at launch, so it starts with the spec
  as committed then. After that only the spec member changes `spec.md`,
  `plan.md` and the design files, and it commits each change. Then the
  spec member itself announces the change to every running implementer
  and to you, with a notice that names the commit:
  `teamwire send <team> --to <implementers>,lead --type notice --commit <sha> --text "SPEC AMENDMENT: run 'git merge --no-ff --no-edit <sha>' now. <what changed and why>"`.
  `--no-ff` makes the merge a merge commit even before the implementer's
  first commit, so verify skips it. A fast-forward would make the spec
  member's commit look like the implementer's own, and verify and `done`
  would flag it. A notice must name a commit on the sender's branch, so it
  cannot point at uncommitted work. Uncommitted edits in the spec member's worktree
  never reach anyone. Each implementer's brief says: on a notice that
  starts with `SPEC AMENDMENT:`, merge that commit before your next unit,
  then go on. The lead sends nothing. The spec member's brief says to send
  the notice after every commit that changes `spec.md`, `plan.md` or a
  design file once an implementer has started. This is the same merge as
  the skill's `CONTRACT AMENDMENT`, sent by the owner of the change instead
  of you. verify does not flag the merged spec files for the one
  implementer or for a split's wave 1 member, because their `base` is the
  spec branch. Every other member of a split, such as a story member or the
  Polish or fix-round member, has a `base` that is not the spec branch, so
  verify flags each merged spec file as
  `outside-owns:specs/NNN-name/<file>`. The notice proves only that the
  spec member committed: waive such a flag only on the evidence "Verify
  flags" in `reference.md` asks for, for the final HEAD. The member names
  each such merge's sha in its report, and a file it also changed, in a
  commit or a conflict, is its own edit. Then waive, such as
  `teamwire verify <team> --role <role> --waive outside-owns:specs/NNN-name/spec.md --reason "brought in by merge <sha> of SPEC AMENDMENT m007"`.
- **One writer of `tasks.md`.** Once an implementer starts, only
  implementers write `tasks.md`: their ticks and the Convergence sections
  that converge appends. The spec member never edits `tasks.md` again, so
  an amendment merge cannot conflict on it.
- **The fix round.** A finding in the spec's own words goes to the spec
  member first, such as a wrong claim in `research.md` that the code
  follows. Converge compares the code with the spec's text, so it cannot
  find a gap that the spec itself carries. Then the fix round runs in
  this order: the spec member changes the spec and design files and
  commits, without touching `tasks.md`, and sends its SPEC AMENDMENT
  notice. The implementer merges that commit, then runs the loop below.
  With one implementer, send it the closer's findings.
  The closer's section is not in its `tasks.md`, so the implementer
  runs `converge` on its own branch, then `implement` on the new phase,
  then `converge` again. Its own `converge` appends the open work as a new
  phase. It stops at "Converged" or after two rounds. Converge makes no
  commit, so the implementer commits converge's appended section alone,
  before it implements it, with a message such as `converge round 1: ...`. In a per-story
  split, story owners run no `converge`, because converge compares the
  code with the whole spec and on a story branch reports every other story
  as `missing`. So in a split the fix round runs on a branch cut from the
  integrator's branch, by one implementer, such as the Polish member. It
  runs the same loop on the joined code and is the only writer of the
  Convergence phase. The integrator then merges its branch.
- **The ref.** The team carries the feature as a ref,
  `{"provider": "speckit", "id": "NNN-name"}`, with the folder name as the
  id. `teamwire decisions --ref speckit:NNN-name` then lists the decisions
  of every team that worked on the feature.
