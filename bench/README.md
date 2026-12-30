# bench: tools for the gains study

Python 3.9, standard library only. Every script has `--help`, reads real data
read-only, and writes only under `bench/results/` (git ignores it) or the folder
a flag names. Run all commands from the repository root.

Check the tools: `python3 -m unittest discover -s bench`

## Compare one session and a team on a change of any repository

These tools replay a finished change in two setups: one Claude Code session with a
fresh reviewer, and a teamwire team. They run on macOS only. Nothing of the other
repository may enter this one, so the task file, the brief and every result stay outside.

**The task file** is JSON. `bench/taskfile.py` explains every field and refuses a wrong one.

```json
{"task": "cart", "repo": "~/src/shop", "base": "<start commit>", "target": "<end commit>",
 "test_files": ["tests/test_cart.py"], "tests": ["tests/test_cart.py::test_discount"],
 "setup": "uv sync", "test": "uv run pytest {tests} --junitxml={junit}", "size": "medium",
 "defect": "what the real change got wrong", "repair": "<the commit that repaired it>",
 "pull_request": 41, "start_patch": "~/bench-runs/tasks/cart.patch"}
```

Leave out `tests` and write `{files}` to run whole test files. `start_patch` is for a change that
the start code needs before a run can do honest work. Both setups get it as the same commit.

**The walls** (`bench/walls.py`) hold every process of a run. A macOS sandbox closes the home folder except
the run's clone, its box and the toolchains. For the other checkouts of the task's repository, `~/.teamwire`
and `~/.claude/projects` it also hides the size, the times and the existence of a file. The clipboard is
closed. A proxy lets it reach the model and the package registries, and no code host. Claude Code gets a
config folder of its own, with no MCP server, no plugin and no memory, and still signs in with the user's
login. The servers that the task's own `.mcp.json` names are switched off too. The run cannot change the
settings file with the denied tools. The setup command runs before that, outside the walls.

What the walls do not close:

- The run can read the keychain, because Claude Code's login is in it. No code host is in reach, so a
  GitHub token opens nothing, but a run could print one.
- `ps` runs outside the sandbox, because macOS refuses it inside. It shows the command lines of other programs.
- `lsof` names the files that other programs hold open. It shows paths, and no content.
- In the rest of the home folder, the content of a file is closed, and its size, times and existence are not.
- A local service that starts during a run is in reach. Start none that serves the task's repository.
- The tools that read the web or reach a cloud session (`DENIED_TOOLS` in `walls.py`) are denied by a Claude Code
  setting, not by the sandbox. `SendMessage` stays, because a session uses it for its own subagents. `leaks.py`
  calls a run invalid when a denied tool answered, or when a message went to a session outside the run.

**One model for every session.** Both setups run on the model named in `walls.py`, and `CLAUDE_CODE_SUBAGENT_MODEL_FORCE`
puts every subagent on it too. This costs the team more than the single session. The team's lead skill tells the lead to
give mechanical work to a cheaper subagent, and here that subagent costs the full price.

**One task from start to grade.** WARNING: steps 3, 4, 7 and 9 start real sessions and spend money. They
act without permission prompts, inside the walls. Keep the lid open and the power connected. `--rehearse`
on `runner.py`, `grader.py` and `prove.py` starts a stand-in that costs nothing.

```bash
T=~/bench-runs/tasks/cart.json; B=~/bench-runs/tasks/cart.md; OUT=~/bench-runs/results/cart
# 1. The walls hold for this task (needs a pull_request, see below; no session without --session)
python3 bench/walltest.py --task-file $T --root ~/bench-runs
# 2. The hidden tests that pass at the end commit
python3 bench/grade.py reference --task-file $T --out $OUT/reference
# 3. and 4. The two runs, one after the other, with one spending limit for both. Each prints its run folder.
CAP=45
python3 bench/runner.py session --task-file $T --brief $B --root ~/bench-runs --cap-usd $CAP --max-hours 6
python3 bench/runner.py team --task-file $T --brief $B --root ~/bench-runs --cap-usd $CAP --max-hours 6
# 5. For each run folder: the leak search first, then the price and the hidden tests.
#    The search prints an id for each hit. When the printed place is no leak, overrule that hit (see below):
#    echo '<id> yes: <reason>' >> $RUN/leaks-ruling.txt
RUN=~/bench-runs/bn...; S=session
python3 bench/leaks.py --run-dir $RUN --task-file $T --brief $B
python3 bench/cost.py --run-dir $RUN --out-dir $OUT/$S
python3 bench/grade.py score --task-file $T --run-dir $RUN --ref bench --expected $OUT/reference/expected.json --out $OUT/$S
# 6. The key, which gives each change a random id, and the diffs to read. pack.py and grade.py score refuse a run
#    that does not count. Read the diffs once: a comment can still give a setup away.
#    Leave out both --run flags for a task that nobody ran: the key then holds the real change alone.
python3 bench/pack.py --task-file $T --brief $B --run <session run> --run <team run> --out $OUT/pack --key-out $OUT/key.json
# 7. Two graders of different vendors read each change, one session per grader and change. ID is the id in the name of a
#    diff file. Run them one after the other. Exit 1: no answer, so call that one again.
ID=3f2a1
python3 bench/grader.py claude --task-file $T --brief $B --key $OUT/key.json --diff $ID --root ~/bench-runs --out $OUT/claims --cap-usd 5 --max-minutes 60
OPENROUTER_API_KEY="$(pi auth print-bearer-token --provider openrouter --min-expiry 1h)" \
python3 bench/grader.py pi --task-file $T --brief $B --key $OUT/key.json --diff $ID --root ~/bench-runs --out $OUT/claims --cap-usd 5 --max-minutes 60
# 8. Group the claims. The reader sees this list and not the key. Two claims of one diff are one defect
#    when one repair fixes both. Write [] when there is no such pair. Give one --claims per file of step 7.
python3 bench/prove.py --list --claims $OUT/claims/claude-$ID.json --claims $OUT/claims/pi-$ID.json
echo '[["claude-3f2a1-1", "pi-3f2a1-2"]]' > $OUT/groups.json
# 9. One session per defect: a failing test and a fix. Exit 1: a session gave no answer, so call it again.
python3 bench/prove.py --task-file $T --brief $B --key $OUT/key.json --claims $OUT/claims/claude-$ID.json \
  --claims $OUT/claims/pi-$ID.json --groups $OUT/groups.json --root ~/bench-runs --out $OUT/proofs --cap-usd 5
# 10. Read each proof that waits, and write one line, `yes: <reason>` or `no: <reason>`. Yes: the proof fails
#     for the claimed reason, and the brief asks for the behaviour. Then call step 9 again for the counts.
echo 'yes: <reason>' > $OUT/proofs/<defect>/ruling.txt
```

**The graders** (`bench/grader.py`) get the code, not a packed diff. Each session has a clone of its own, whose newest
commit is the graded change with neutral words. `claude` is Claude Code on the model named in `walls.py`, and `pi` runs
`openai/gpt-6.3-astra` through OpenRouter, both at the same effort. Both get the same words and the same four tools: read, write, edit
and shell. Neither gets a setting, rule, skill, extension or MCP server of yours or of the repository.

| The session | What the output and `<grader>-<id>.result.json` say | Exit |
| --- | --- | --- |
| Ended by itself and left a valid list | `finished` and the number of claims. An empty list is an answer: no serious defect found | 0 |
| Was stopped at its price or its time | `reached its limit`. The last valid list that it had saved counts, also an empty one. Without one it counts as 0 claims, and the output says "it had saved no list" | 0 |
| Died, was refused by its provider, was answered by another model, or ended without a valid list | `NO ANSWER` and the reason. The same call tries again, and `usd_all_tries` adds up | 1 |

- **One session at a time on this Mac.** The script takes a lock and refuses a second call. Two sessions would share `/tmp` and the local
  ports, so one could change what the other runs. And `ps` works inside the walls, so one could read the other's key. The lock goes
  when the script ends in any way. After `kill -9` the session itself can still run, so end it by hand.
- A claim without a file, a title, a state or a result is dropped. Then the first 6 count. The output says how many were dropped and cut.
- The price, the last message and the model come from the file of the session that the script started, and from no other file in the box.
- The prompt forbids to start a model or another agent, also through the product. The walls do not enforce it. Only the walls of `claude`
  hold a login, so a product that calls `claude` would work there and fail for `pi`.
- Every price is the list price, from the session's own file and `prices.json`. The script checks the limit every two seconds, and a
  session file gets the price of an answer when the answer is complete. So the last answer can pass the limit.
- When the change of a run adds a line or a file name that names its setup, such as a word of teamwire, no session starts, and the
  script prints the lines.
- The walls open more for `pi` alone: the folder of the installed pi release, `openrouter.ai` and the key. The rest of
  `~/.pi/agent` stays closed, and the keychain is closed too. The session can print its key. So the script replaces the key in
  every file that the session wrote below the run folder, and says in how many. Not searched: `/tmp`, and what the session committed to Git.

**A task without a pull request.** The wall test opens a page of the repository outside the walls, and the same page must
stay closed inside. Copy the task file, give the copy the number of any merged pull request of that repository, and use the
copy for step 1 only. In the real task file, `leaks.py` would search every run for that number. A private repository also
needs a login for the part outside the walls, for example `GH_TOKEN="$(gh auth token)"` before the command. The walls do
not pass it on.

**Which runs count.** `runner.py` writes `result.json` into the run folder: how the run ended, its models,
whether the reviewer reviewed, how many members the lead launched, time, price, fix rounds and the words the
user got. `leaks.py` writes `leaks.json` beside it. `bench/runcheck.py` reads both, for `pack.py` and `grade.py score`:

| The run | What happens |
| --- | --- |
| A session never started or died, the reviewer did no review, the lead launched no member, or `leaks.py` has not searched | Refused, with the reason. Repeat the run |
| The first screen of a session was a question | Stops before the brief is sent, and prints the screen. Repeat the run |
| Any session or subagent answered on another model | The runner stops it within a minute. Refused. Repeat the run |
| `leaks.py` found a mark of the real change | Refused, with each hit. Read the place in the transcript, and search the rest for the same words, because only the first place is printed. Write one line per hit into `leaks-ruling.txt` in the run folder: `<id> no: <reason>` for a leak, `<id> yes: <reason>` when it is none. The run counts when every hit has a yes, and both scripts print each overruled hit |
| Reached its spending or time limit, with no API or login error in any transcript | Counts as it stands. Both scripts print "did not finish", and the graders' files do not say it |
| Reached its limit with such errors | Refused, with the errors. Write `ruling.txt` as in the next row: `no` when the errors stopped the work, `yes` when the setup worked on after them |
| Went silent after two reminders | Refused, with its last screen and its API errors. Write `ruling.txt` into the run folder: `no: <reason>` after an API or login error, `yes: <reason>` when the setup gave up. A yes counts and "did not finish" |

Claude Code can move a session to another model, for one when a safeguard flags a message.
The lead's own check of the brief comes before step 3: it must hold no line, commit or test of the real change.

A run folder holds `clone/` and `box/`, which the run sees, and `run.json`, `proxy.log`, `walls.sb`,
`result.json`, `leaks.json` and the two ruling files, which it does not. `box/claude/projects` has the transcripts of the run. The
leak search and the price also take a transcript elsewhere in the box.

### What the first use showed

- The graders read packed diffs, with every tool blocked. They could not check whether the product can reach a state, and one of
  them missed a known defect. Since then each grader gets the code, runs what it needs, and says for each claim whether it ran something
  (`"checked": "ran"`) or only read (`"read"`). `rubric.md` of `pack.py` is for a reader without tools.
- Keep the lid open. When it closes, every session breaks off. Stop such a run and repeat it.
- In `prove.py`, a failing test alone proves little. 24 of 25 claims got one, and 8 counted after a blind reader had
  asked three questions. Does the test fail for the claimed reason? Does the brief ask for the behaviour? Is the
  defect serious in ordinary use?
- `leaks.py` gave one false hit in four runs. The run had written that line with doubled backslashes inside a script.
- The proxy prints a `BrokenPipeError` trace when a client hangs up early. The trace does no harm.

**The second use.** Both graders of `grader.py` read four finished changes, once each and with the code at hand. Later repairs had shown 8 faults in
those changes.

- The graders found 3 of the 8 known faults. Both graders, of two vendors, found the same three. In one change neither found any.
- They made 42 claims, 41 of them after the grader ran something.
- A session took 2 to 6 minutes and cost $0.76 to $2.31. All eight ended by themselves, before their limits.
- So test graders on changes with known faults before you trust a count of zero.

## Run a benchmark again

The October 2026 study ran three tasks. Its results are in
`bench/studies/2026-10-gains/`, and its reports in `docs/research/2026-10-2*-gains-*.md`.

| Task | Task flags (for `clone.py` and `grade.py`) | Brief |
| --- | --- | --- |
| `close-cache` | `--commit 32b8a283` | `bench/briefs/close-cache.md` |
| `three-fixes` | `--commit 9b05edc8 --commit 40eedcf2 --commit f0fe42ae` | `bench/briefs/three-fixes.md` |
| `afk` | `--base fb1fd8f --target ceff260` | `bench/briefs/afk.md`, and `bench/briefs/afk-subagents.md` for the subagents setup |

The scripts in `bench/run/` drive one run each. They read `BENCH_RUNS`, a
folder outside this repository for the run clones, and `BENCH_RESULTS`
(default `bench/results/`). Keep results out of `/private/tmp`: macOS deletes
files there that nobody touched for three days.

WARNING: the runs start real Claude Code sessions with
`--permission-mode bypassPermissions` and spend money. Each solo run is capped by
`--max-budget-usd`. A teamwire run is capped only by `teamwire-watch.sh`.

1. Build the task's reference once:

   ```bash
   export BENCH_RUNS=~/bench-runs
   CARGO_TARGET_DIR=$BENCH_RUNS/grade-target python3 bench/grade.py reference --base fb1fd8f --target ceff260 --out bench/results/afk/reference
   ```

2. Run the solo setups, one at a time:

   ```bash
   bench/run/solo.sh afk solo bench/briefs/afk.md 12 --base fb1fd8f --target ceff260
   bench/run/solo.sh afk subagents bench/briefs/afk-subagents.md 12 --base fb1fd8f --target ceff260
   ```

3. Run teamwire. Start the session, accept the folder-trust prompt in it
   (`tmux attach -t bn<random>`), send the first message, then watch the
   spend with no time limit:

   ```bash
   run=$(bench/run/teamwire-start.sh afk bench/briefs/afk.md 'Setup for this run: give every member spec "plugins": {"claude-mem@thedotmack": false}. Give every implementer "model": "sonnet"; every other member uses "model": "opus".' --base fb1fd8f --target ceff260)
   bench/run/teamwire-send.sh "$run"
   CAP=75 bench/run/teamwire-watch.sh "$run"
   ```

   Keep the lid open and the power connected: a closed lid sleeps the Mac, and
   each sleep kills the turn in progress.

4. Grade each run, naming the branch that holds its result (`afk-mode`, or the
   lead's `afk/<team>`):

   ```bash
   bench/run/grade-run.sh <run dir> afk <branch> --base fb1fd8f --target ceff260
   ```

5. Blind-grade the diffs with `grade.py blind` (below), and give the grader the
   brief and the diffs with every tool blocked.

The briefs are kept exactly as the study ran them. The close-cache and
three-fixes briefs say the checkout has no `main` branch; the run scripts now
add one, and the `TEAMWIRE_BASE` the briefs name still works.

## The tools one by one

The scripts in the order the lead uses them:

1. **Mine the archive** (plan section 4). One row per team, to `bench/results/mine.csv`.

   ```bash
   python3 bench/mine.py
   ```

2. **List candidate commits** (plan 5.1), to `bench/results/candidates.csv`.

   ```bash
   python3 bench/candidates.py
   ```

3. **Make a leak-free clone and the run's settings** (plan 5.2). Give the task's
   commits (oldest first); the clone ends at the first one's parent, and the tool
   refuses when a task commit is already in that history. Each run gets a random
   folder `bn<random>` under `--root`. Prints the clone path. Pass `settings.json`
   to `claude --settings`. `run.json` holds the commits and the start time.

   ```bash
   python3 bench/clone.py --commit <sha> [--commit <sha> ...] --task <task id> --setup <setup name> --root <runs folder>
   ```

   **Range mode** for a task given as a start and an end commit (merges allowed). The
   clone ends at the start commit itself; the tool refuses when the start is not an
   ancestor of the end. `run.json` holds `base`, `target` and `parent` (= base).
   Use `--base/--target` or `--commit`, never both.

   ```bash
   python3 bench/clone.py --base <start> --target <end> --task <task id> --setup <setup name> --root <runs folder>
   ```

4. **Grade.** First once per task: the reference applies the task commits to the
   first one's parent with `git cherry-pick`, in the order given, and runs the
   hidden tests there. It fails, naming the file, when a hidden file adds no
   passing test, a crate does not build, or `bun install` fails.

   ```bash
   python3 bench/grade.py reference --commit <sha> [--commit <sha> ...] --out bench/results/<task>/reference
   ```

   Then after each run. `score` reads the run's clone and never writes to it: the
   gate and the tests run in a throwaway copy that has the parent's `scripts/` and
   `xtask/`. Use `--ref <branch or sha>` when the result is not the clone's working
   tree (the teamwire lead's `afk/<team>` branch). Set `CARGO_TARGET_DIR` to a shared
   folder to avoid a full rebuild per score.

   ```bash
   python3 bench/grade.py score --commit <sha> [--commit <sha> ...] --run-dir <runs folder>/bn<random> \
     --expected bench/results/<task>/reference/expected.json --out bench/results/<task>/<setup> [--ref <branch>]
   ```

   Range mode: `reference` checks out the end commit (no cherry-picks). The hidden files
   are the test-only files added or changed between start and end; a file deleted in
   the range is not hidden. `score` compares with the start commit, and refuses when
   `expected.json` or `run.json` name another start or end.

   ```bash
   python3 bench/grade.py reference --base <start> --target <end> --out bench/results/<task>/reference
   python3 bench/grade.py score --base <start> --target <end> --run-dir <runs folder>/bn<random> \
     --expected bench/results/<task>/reference/expected.json --out bench/results/<task>/<setup> [--ref <branch>]
   ```

   Then once, for the blind grader (writes `diffs/`, `rubric.md`, `order.txt`; the key
   goes to `--key-out`, which must be outside the folder the grader reads):

   ```bash
   python3 bench/grade.py blind --runs bench/results/<task>/<setup> ... --brief <task>=<brief file> --seed 1 \
     --out bench/results/blind --key-out bench/results/blind-key.json
   ```

5. **Scan for leaks.** Lists every tool call in the run's transcripts that names the
   source checkout, `~/.teamwire/archive`, `~/.claude/projects` or the runs folder.
   Exit 1 on any hit: report that run and throw it out. `--allow` takes expected
   paths, such as the run's own `TEAMWIRE_HOME`.

   ```bash
   python3 bench/leaks.py --clone <clone> --source <source checkout> --runs-root <runs folder> [--allow <path>]
   ```

6. **Price a run** (plan 5.5), from every transcript under the clone path. A transcript
   that began before `run.json`'s `started_at` is left out. `--session <id>` adds a
   member whose cwd is elsewhere (a closer's cache clone).

   ```bash
   python3 bench/cost.py --clone <clone> [--claude-json out.json] [--session <id>]
   ```

Prices live in `bench/prices.json` with the date they were read. A model id that
is not in the table (or its alias list) stops the script with the id named.

## Rules the tools follow

- Tokens are counted once per `message.id` across all files of a run, from the
  last line of the id (subagent files hold a placeholder `output_tokens` on early
  lines). A line of model `<synthetic>` is skipped.
- A cache write without the 5m/1h split is priced at the 1h rate and shown as
  `cache_creation_unsplit`.
- The grade is the set of hidden tests that pass in the reference clone. A test
  missing from a run's output, or in a binary that did not compile, fails.
  Each hidden integration-test binary runs as its own `cargo test --test <name>`
  (`raw-cargo-<crate>-<name>.txt`), so one that does not compile fails only its own
  tests. Its `error` lines go to `compile_errors` in `score.json` and `expected.json`.
- `grade.py score` takes the outside-files list and the diff from the run's clone
  untouched, then copies it; the hidden tests go into the copy only. Running it
  twice gives the same `diff.patch`.
- `mine.csv` has a `lead_shared_with` column: teams whose time windows overlap on
  one lead session carry the same lead tokens, so do not add them up.
- Bun's per-test results come from its JUnit reporter, because bun prints no
  `(pass)` lines to a pipe.
