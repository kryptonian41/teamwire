# ADR 0063: A fact sheet of graded facts and decisions

Status: accepted, 2026-12-01. Changes STO-1: teamwire now keeps one store
that is not per team, `$TEAMWIRE_HOME/facts/facts.db`. Every team still has
its own `team.db`, and STO-1 stays true for what happened in a team.

## Context

A team's knowledge ends with its run. Close archives the team folder and
deletes it, and the only text a later team can read is the "Decisions I
made" blocks of old reports (`teamwire decisions`). Leads copy decisions by
hand into each brief's "Decisions already made". 129 of 257 archived teams
have that section. Members rediscover the same facts about the code, such
as which SQLite pragma is on or which wrapper a tool needs, team after team.
A copied fact also goes out of date without notice: file line numbers in
the archives broke within 1 to 11 days.

The user asked on 2026-11-30 for a store of verified facts with a grade for
how well each is backed, that agents can create, read, update and retire,
and that every step of a run reads or writes.

## Decision

1. **Entries.** An entry is a `fact` or a `decision`, in one of three
   scopes. `team` is one team's working memory: it needs a team, and close
   retires it. It records the writer's `repo_key` and `repo_root` when the
   writer has a repository, and its anchors are compared only in that
   repository. A team entry written with no repository takes no anchors and
   no `read` grade. `repository` is keyed by `repo_key`, the real path of
   `git rev-parse --git-common-dir` in the writer's directory, so every
   worktree of one repository shares the key. `repo_root` is the top-level
   path of the writer's checkout, which a read uses to find a checkout of
   that repository. `machine` is this machine: no `repo_key`, no anchors.
2. **Text.** Text is checked first, then cleaned: a trimmed text that is
   empty or longer than 300 characters is refused with `invalid.fact_text`.
   Then `sanitize::one_line` with a cap of 300 runs, and never cuts. The
   same rule, with `invalid.fact_evidence`, covers `command`, `source` and
   `recheck`. Only `output` is cut: its last 400 characters are kept. No
   entry is deleted from the database. An entry has a ULID and a display id
   `f` plus at least three digits, from a `counters` row.
3. **Grades.** A fact's revision carries one grade, and teamwire checks its
   evidence at write time. `observed`: a command, its exit code, a commit
   and an output excerpt; the commit must resolve in the writer's
   repository (machine scope may leave it out). `read`: a commit and one or
   more `path:line` citations; each path must be a file at that commit with
   at least that many lines, and becomes an anchor; not in machine scope.
   `reported`: a source in words. `checked` is never written: an entry shows
   it when its newest check passed at or after its newest revision. A
   decision has no grade; it records `decided_by` (`user` or `lead`) and
   `decided_on`. A fact may name extra anchors, each stored with its blob
   id at the writer's HEAD, and a `recheck` command that exits 0 while the
   fact holds.
4. **Status at read time.** `status_at(entry, reader_commit, now)` is
   worked out at every read and never stored: the state (`purged`,
   `retired`, `rejected`, `proposed`) first; then `current` for an active
   decision; `contradicted` when the newest check of the newest revision
   failed; `suspect` when an anchor's blob at the reader's
   commit differs from the stored one (a git error is `suspect` with the
   reason, as in ADR 0045); `old` for an unanchored fact whose newest
   revision and newest passing check are both more than 30 days old; else
   `current`. A check counts for a revision only when it checked that
   revision and ran at or after it was written. A passing check of the
   newest revision moves the anchors to the blobs it saw. It stores a file
   missing at its commit as an empty blob, which a missing file matches.
5. **Who writes.** The actor is `teamwire_core::Actor`. The CLI or the
   facts-only server with no member identity is the user (`shell`), the
   lead's tool is the lead, a member is proven by its token. A revision
   stores the actor as `author_kind` and `author_role`, so a role named
   `user` never passes for the user. The user writes any entry, `active` or
   `proposed` with `--propose`, accepts, rejects, purges from the CLI and
   runs checks. The lead writes any entry `active`, accepts and rejects. A
   non-quiet implementer or investigator writes facts only: `team` scope is
   stored `active`, `repository` and `machine` are stored `proposed`. It
   edits only entries whose first revision it wrote in its own team, and
   re-checks any fact it may read in its own `cwd`. A closer writes nothing
   and re-checks with `--pinned-in` only. A reviewer, plan reviewer,
   reconciler or quiet member writes nothing. A refused write stores only
   an `entry.refused` event (MCP-2). A write that names a team refuses once
   the team is `closing` or `closed`, with `refused.team_closed`.
6. **Who reads.** One function in `teamwire-core` answers it, for the CLI,
   the tool, the pointer line and the planning warnings. The user and the
   lead see everything. A non-quiet member and a closer see every entry but
   another team's `team` entries. A quiet member other than the closer sees
   only `active` entries whose first revision came from the user, the lead
   or before its team launched, and of each the newest such revision; only
   checks run by the user, the lead or before launch count. A teammate's
   entry stays hidden even after the lead revises it. The rule reads the
   member row at read time, as `ReadTx::hears` does.
7. **Delete.** Retire keeps every revision with a reason and an optional
   replacement id. Purge, for a secret, is the user's alone from the CLI:
   it empties the text, evidence and recheck of every revision and the
   output of every check, and keeps who purged it, when and why. Event data
   never copies text, evidence, recheck or output. The store sets
   `secure_delete`, and a purge checkpoints and empties the `-wal` file
   after it commits, so no old page keeps the bytes either.
8. **Idempotent adds.** `add` takes an optional `key`. A second add with
   the same key by the same author returns the first entry and writes
   nothing, as `teamwire send`'s client key does. A key is unique per
   author kind, role and, for a member, team: the user, the lead, and each
   member role of each team has its own keys. The key is looked up before
   the evidence is checked, so a retry gets its entry back after the
   repository moved on.
9. **The store.** `facts.db` has its own `application_id` (`0x54574654`,
   `TWFT`) and its own migration list, opened by the team store's code
   generalized to a path, an id and a list. Every write runs in one
   `BEGIN IMMEDIATE` transaction with its event row, and every git call runs
   before it. No command holds `team.db` and `facts.db` open for writing at
   once (ADR 0016 decision 5). A read-only open of a missing file creates
   nothing (WAT-11).
10. **The run.** Launch adds one pointer line with counts to each brief,
    and warns about suspect, contradicted and proposed facts. Verify raises
    `fact-stale:<id>:<path>` when a member's diff changes an anchor of a
    fact. Close exports the team's entries to `facts.json` in the archive,
    retires its `team` entries, and warns about undecided proposals.

## Rejected

- **mem0 or claude-mem as the store.** Both are outside services or
  plugins teamwire would depend on. teamwire must not depend on claude-mem,
  and mem0 grades nothing. The "mark invalid and keep history" idea is
  taken from Mem0's graph variant and Zep instead.
- **A table in each `team.db`.** Close deletes the team folder, so the
  facts would live only in archives, and every reader would have to join
  every archive and handle archives older than the table (ADR 0015 has no
  read path for an added table).
- **Fact text in briefs.** A brief is written once, so its facts go out of
  date during the run and through each handoff. Members read facts on
  demand through a tool, and the brief carries one pointer line with counts.
- **An `inferred` grade.** A guess stays in the member's report. A measured
  study found that adding every experience lowered agents' success and a
  strict rule for what gets added raised it.
- **Hard delete.** A deleted fact takes its history with it, and the
  history shows why a fact was retired. Purge empties the text of a secret
  and keeps the row.

## Consequences

- `team_facts` and `team_fact` make twelve MCP tools, and
  `teamwire mcp --facts` serves the two for a session outside teamwire.
- The fact events live in `facts.db`, not in a team's `events` table, so
  `team.db`'s event list and the dashboard do not change.
- A quiet member cannot read a teammate's fact. The existing
  `team_decisions` tool has no such check; that is a separate change.
- Close's step list gains `export_facts` and `retire_team_facts`.
