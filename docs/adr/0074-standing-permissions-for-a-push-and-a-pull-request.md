# ADR 0074: Standing permissions for a push and a pull request

Status: accepted, 2026-12-29. Builds on ADR 0008 (identity), ADR 0025 (AFK
runs) and ADR 0063 (the fact sheet's repository key).

## Context

A lead asks the user before each push and each new pull request. Of 361
messages the user sent to leads, 80 were a routine yes. The user decided on
2026-12-29 to give that yes in advance, per repository, for these two actions
only. A merge is still asked about every time.

## Decision

1. **Two keys in `$TEAMWIRE_HOME/config.toml` hold the permissions**, one per
   action: `TEAMWIRE_STANDING_PUSH` and `TEAMWIRE_STANDING_PULL_REQUEST`. Each
   is a comma-separated list of absolute checkout paths. An environment
   variable with one of these names is ignored, unlike teamwire's other
   settings, because a session can pass a variable on to the programs it
   starts without the user seeing it.
   - Beaten: a decision on the fact sheet. Leads and members write entries
     there as part of their normal work, and an entry is never an instruction.
   - Beaten: a table in the store with a command that grants. That is a schema
     step for two short lists.
   - Beaten: a general policy language. Two actions do not need one.
2. **`teamwire status <team>` prints one line per repository** of the team's
   members, such as
   `standing permission in /path/to/repo-a for api, web: push a branch, open a pull request`.
   The line names the members that work in the repository and covers no other
   member, because one team can work in several repositories.
   The command reads the file on every run, so a removed permission stops at
   once.
3. **Only the text for a lead or the user has the line.** A caller that
   carries a member identity never sees it. `--json` and `team_status` do not
   carry it, because members share them.
   - Beaten: a JSON field. Members share that type, and nothing reads the
     field yet.
4. **Two paths match when they share one `.git` folder**, the fact sheet's
   rule. A worktree matches, and another clone does not. The git call drops
   `GIT_DIR`, `GIT_WORK_TREE` and `GIT_COMMON_DIR`, which git sets inside a
   hook and which make every folder look like one repository.
5. **When it is not clear what the user allowed, teamwire allows nothing and
   prints one warning.** An entry must name the top folder of a checkout. An
   absolute path that does not exist, is no checkout, or is a folder inside
   one removes only itself. An item that is not an absolute path makes the
   whole key allow nothing, because it can be the rest of a path that holds a
   comma. An empty value allows nothing. A key on more than one line allows
   nothing for its action.
6. **The lead skill treats the line as the user's agreement, given in
   advance.** The lead reads the line right before the push. When it names the
   member that pushes, the lead goes on and tells the user in one line.
   Otherwise, the lead asks. Verify, the review round and a required closer
   still come first. The permission covers a push to `origin` and a pull
   request in the same project as `origin`. Another remote, or a pull request
   into the project a fork came from, still needs a yes.
7. **An AFK run never pushes** (ADR 0025), so `status` prints no line for one.
8. **An evidence refresh still asks.** The user decided that separately on
   2026-12-03, and a general permission does not replace a specific decision.

## Consequences

- teamwire cannot stop a push. Members run `git push` themselves, before this
  record and after it. The line tells a lead what the user allowed.
- A session could edit the file, because every session runs as the user. The
  keys give a session no power it lacked before. The skills say never to edit
  them unless the user asks for that exact change.
- A push or a pull request under a standing permission notifies colleagues and
  starts bots with no question first.
- A path that holds a comma cannot be named.
- No repository has a permission until the user names it.
