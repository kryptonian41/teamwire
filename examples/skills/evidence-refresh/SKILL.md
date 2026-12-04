---
name: evidence-refresh
description: Maintain the user's teamwire model evidence, the file `teamwire models --for` reads. Check it, pull teamwire's newest copy, refresh it with a teamwire team, or apply a refreshed copy. Use when the user asks to check, update, pull, refresh or apply the model evidence. Not for picking a member's model, which the teamwire skill does on its own.
---

# Maintaining the model evidence

This skill keeps the user's copy of teamwire's model evidence current. To
pick models for a team, use the teamwire skill: it reads the evidence and
needs nothing from this file.

## What the evidence is

`teamwire models --for` reads the user's own copy of the evidence,
`$TEAMWIRE_HOME/evidence/evidence.json`, when it exists. That copy wins over
the copy built into teamwire, and `teamwire install` makes it. A copy that
breaks a rule is an error, never a quiet fallback. `teamwire doctor` names
the copy in use on its `evidence` line.

## Start here

Run `teamwire evidence status` first and tell the user what it shows. It
reads only. Then use the command that fits the request:

- `teamwire evidence status` shows the copy in use: its date, its entries,
  its git state and the upstream URL.
- `teamwire evidence check <file>` checks an evidence file against the rules
  and prints each problem. It reads only.
- `teamwire evidence pull` fetches teamwire's newest copy. When the user has
  a copy, it shows both and replaces only after a yes or `--replace`, and
  after a zip backup in `$TEAMWIRE_HOME/evidence-backups/`.
- `teamwire evidence refresh` writes a team that refreshes the user's copy:
  four wave specs and six briefs, filled from that copy. It launches
  nothing. The shape is the `evidence-refresh` preset.
- `teamwire evidence apply --from DIR` brings a refreshed copy back. It
  shows the copy beside the user's and replaces it only after a yes or
  `--replace`, and after a zip backup. A refresh of a folder without git
  works in a copy under `$TEAMWIRE_HOME/evidence-work/<team>/repo/`. Once
  the team's branch is merged there, `apply` copies the result and its notes
  back.

Pass `--replace` only when the user said yes to that replacement. When the
user says no, the copy stays as it was: without `--replace` and without a
terminal, `pull` and `apply` print "nothing was replaced" and the command
that would replace it.

`status` and `check` also read the built-in copy, when the user has none.
`refresh` and `apply` need the user's own copy. Without one, each refuses
with "you have no evidence at ..." and names `teamwire evidence pull`. With
no user copy, `pull` writes one and replaces nothing, so it makes no backup.
It also makes the copy's folder a git repository. Ask the user whether they
want that, then pass `--git yes` or `--git no`. Without the flag the answer
is yes, because a script has no terminal to ask.

## Running a refresh team

Lead the team with the teamwire skill: load it first, as `teamwire:teamwire`
in Claude Code or with `/skill:teamwire` in pi. It holds the planning,
launch, watch, verify and close steps. This file adds only what a refresh
team changes.

Every `model` and `effort` in the refresh specs is `CHANGEME`, and each
`setup` fails until you edit it. You pick each member's model, as "Choose
each member's model" in the teamwire skill says: the investigators are
`read_only_survey`, `evdata` is `contained_feature`, and the reviewer and
the closer are `judgement`. Launch `wave1.json` first, and add each later
wave with `teamwire launch --add` once the wave before it is done. The
refresh closer runs `teamwire evidence check evidence.json` as its local
gate, leaves no gate to CI, and has no fix revert to run, because the team
adds no tests. In a git folder, merge `evdata`'s branch into the folder's
branch only after the user agrees.

## Done when

A check or a status changes nothing. It ends when you have told the user
what `status` showed and each problem `check` printed.

A pull or an apply can find nothing to change: it prints that the user's
copy is already teamwire's, or already the refreshed copy. When that
happens, or when the user says no to a replace, the user's copy is
unchanged, and no new date is expected. Tell the user the copy was kept.

A first pull ends when `teamwire evidence status` shows the new copy and
`teamwire evidence check` passes on it.

A replace ends when `teamwire evidence status` shows the copy the user
agreed to, with its new date, and `teamwire evidence check` passes on it.
Tell the user where the backup is.

A refresh team ends when its result has been applied, or the user said no
to it, as above.
