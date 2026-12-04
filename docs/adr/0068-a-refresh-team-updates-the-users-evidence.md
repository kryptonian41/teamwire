# ADR 0068: A refresh team updates the user's evidence

Status: accepted, 2026-12-04. Builds on ADR 0067, which made the user's copy
at `$TEAMWIRE_HOME/evidence/evidence.json` the one `teamwire models --for`
reads. This ADR records how that copy is made at install, and how the user
refreshes it with a teamwire team.

## Context

ADR 0067 gave the user a copy of the model evidence and a way to take
teamwire's newer copy (`teamwire evidence pull`). The user also wants to
refresh their own copy the way the team `evref` refreshed teamwire's on
2026-12-03: three investigators read pages and draft entries, one member
applies the drafts, a reviewer opens the pages, and a closer checks the
result. That team's briefs pointed into teamwire's repository, its research
notes and its cargo checks. A user may not have the repository at all.

## Decision

The user made these decisions on 2026-12-04 (fact sheet f042 to f047),
numbered as in the team's plan:

5. **Git is the user's choice.** When `teamwire install` makes the evidence
   folder, it asks `Keep your evidence folder as a git repository? [Y/n]`.
   Yes is the default. `--evidence-git yes|no` answers it for a script, and
   without a terminal and without the flag the answer is yes. A folder that
   already exists is never asked again. In a git folder, each pull, install
   replace and apply is a commit. When git is chosen but does not run, the
   step is refused before the folder is made.
7. **The commands.**
   - `teamwire install` runs an evidence step after the lead setup, on every
     install. `--evidence pull` (the default) fetches upstream's copy and,
     when the user has one, compares and asks with keep as the default.
     `replace` replaces without asking, `builtin` uses the compiled-in copy
     with no fetch, `builtin-replace` replaces with the compiled-in copy
     without asking, and `skip` leaves the evidence alone. Without a
     terminal, the step names the replace command for the source it
     compared, so a built-in comparison never points at a fetch. A failed fetch
     with no user copy writes the compiled-in copy and says so. `--dry-run`
     prints the plan and fetches nothing. An evidence step that fails after
     the lead setup changed is exit 2; one that fails with nothing else
     changed is exit 1.
   - `teamwire evidence refresh` writes the refresh team as four wave specs
     (`wave1.json` for the three investigators, then `evdata`, `evrev` and
     the `closer`) and six briefs, filled from the user's copy. It launches
     nothing. Each `model` and `effort` is `CHANGEME`, and the team `setup`
     fails until the lead edits it, so the lead picks every model.
   - `teamwire evidence apply --from DIR` checks `DIR/evidence.json`, shows
     it beside the user's copy, and replaces only on a yes or `--replace`,
     after the zip backup of ADR 0067. New and changed notes in
     `DIR/notes/` come with it.
   - The preset `evidence-refresh` is the seventh team shape. Its rules give
     the shape and why it has one writer, and point at
     `teamwire evidence refresh`.
   - The lead skill has a section "Refreshing the evidence".
   - `teamwire doctor` prints an `evidence` line: the copy in use, or a
     warning when the user's copy breaks a rule. A git folder with
     uncommitted changes adds an `evidence folder` warning. Neither is ever
     a FAIL, so the evidence never blocks `teamwire afk start`.
   - A user's refresh notes go in `$TEAMWIRE_HOME/evidence/notes/`.
     teamwire's `docs/research/` stays for upstream refreshes.
8. **A folder without git is refreshed in a copy.** `teamwire evidence
   refresh` copies it to `$TEAMWIRE_HOME/evidence-work/<team>/repo/`, makes
   that a git repository that ignores `.worktrees/`, and commits the copy.
   The team works there. After the team's branch is merged there,
   `teamwire evidence apply --from <that repo>` brings the result back. In a
   git folder the team works on the folder itself, the implementer in a
   worktree cut from the folder's current branch.

These follow from them:

- The briefs are templates compiled into the binary. They copy every rule a
  member needs, or point at `AGENTS.md` in the evidence folder, which
  ADR 0067's folder already holds. No brief names a file of teamwire's
  repository.
- The refresh closer's local gate is `teamwire evidence check
  evidence.json`, no gate is left to CI, and it has no fix revert to run,
  because the team adds no tests.
- A git folder whose `.gitignore` lacks `.worktrees/` gets the line and a
  commit from `refresh`, because launch refuses a worktree member otherwise.
- A second `refresh` of the same team refuses while
  `$TEAMWIRE_HOME/evidence-work/<team>/` exists (lead, 2026-12-04).
  `--force` writes the plan again, but a work repository that holds any
  commit after its seed commit is never seeded again, because that would
  put the user's older copy over the team's unapplied work. A work
  repository with no commit after its seed, or with no `.git` at all, holds
  no team's work, so `--force` starts it over. A copy that fails part way
  removes the folder it made, so it never blocks the next refresh.

## Alternatives considered

- **Let `refresh` launch the team.** The lead must pick each member's model
  from `teamwire models --for`, and must read the briefs before a launch.
  Whether `refresh` should ever launch is an open question.
- **Briefs that point into teamwire's repository**, as team `evref`'s did.
  They break for a user who installed only the binary.
- **Work on a folder without git in place.** A worktree needs a git
  repository, and making the user's folder one would undo their choice.
- **Install fails when the fetch fails.** A network outage would then fail
  an install whose lead setup worked. The compiled-in copy is a known
  starting point, and install says to pull later.

## Out of scope

- Whether `teamwire evidence refresh` should ever launch the team itself.
- The content of `examples/models/evidence.json`.

## Consequences

- `teamwire install` writes under `$TEAMWIRE_HOME/evidence/` and runs `git`
  there unless `--evidence skip`. Its tests pass `--evidence skip` or point
  `TEAMWIRE_EVIDENCE_URL` at a `file://` fixture, so none reaches the
  network.
- `teamwire evidence refresh` writes under
  `$TEAMWIRE_HOME/evidence-work/<team>/`. A test validates each wave spec
  with launch's own validation once its `CHANGEME`s are filled.
- `teamwire preset` lists twelve presets: seven team shapes and five steps.
