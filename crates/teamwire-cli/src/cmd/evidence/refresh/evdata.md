# Brief: apply the evidence refresh (team {{team}}, role evdata)

## 1. Who you are
You are the only implementer on team `{{team}}` and the only member that edits the evidence.

The team:
- `srcboards`, `srcmodels` and `srcthin` are investigators. They have finished, and each report holds drafts as one JSON block:
  - `srcboards`: changes to sources already in the file.
  - `srcmodels`: new sources for in-scope models that had no entry.
  - `srcthin`: new sources for the three thinnest task classes.
- After you, a reviewer `evrev` opens every page you used and checks your entries, and a `closer` runs `teamwire verify` and the check. Neither edits anything.

## 2. The end state
- `evidence.json` holds every draft you confirmed against its page, and none you could not confirm.
- Every group you touched is ranked 1..n with ties shared.
- `as_of` is the day you read the pages.
- The new note `notes/{{today}}-evidence-refresh.md` records what changed and why. If you read the pages on a later day, keep that file name and write the real read date inside the note.

## 3. Done when
- Every draft from all three reports is listed in the note as applied, changed before it went in (old and new, and why), or left out (and why).
- The note gives the old and new entry totals, a count per class, every removed entry, and every re-ranked group with its old and new ranks.
- It has a section for the claims it could not verify.
- Your check, `teamwire evidence check evidence.json`, exits 0.

## 4. Out of scope
- Every file but `evidence.json` and your note.
- Older notes. They are dated records, and your note supersedes what they say about the entries you change.
- Every existing entry that no draft names.

## 5. When to do nothing
If no draft holds up against its page, change nothing, and report `nothing to do:` with the reason.

## 6. Where you are
Your worktree is cut from `{{base}}` of `{{repo}}`, on branch `{{branch}}`. The evidence was as of {{as_of}}, with {{entries}} entries, when this brief was written on {{today}}. Put temporary files in `$TEAMWIRE_SCRATCH`, never in the worktree or `/tmp`.

## 7. Read first, in this order
1. `AGENTS.md` in your worktree: the rules for `rank`, `published`, `effort`, `kind`, the task classes, scope, the draft format, the notes and the check. Every rule there binds you.
2. The newest note under `notes/`, if any. Copy its structure.
3. The three reports:
   - `{{reports}}/srcboards.md`
   - `{{reports}}/srcmodels.md`
   - `{{reports}}/srcthin.md`

## 8. Decisions already made
- **Scope.** A model is in scope when `teamwire models --harness pi` or `--harness claude-code` lists it. Scope is what a harness reaches, nothing more.
- **Model ids.** Use the id form the file already uses for that model family.
- **Open every page yourself** before an entry goes in. A draft is a claim from another agent, not evidence. Never cite from memory.
- **Duplicates.** When two drafts carry the same (source, model, effort, class), keep the one that matches the page.
- **`judgement`** holds only sources that measure or advise on judging other work.
- **Vendor against independent numbers.** When a vendor's number and an independent board's number differ, keep both, under separate sources.
- **No effort on the page.** Leave `effort` out. Never guess an effort.
- **Stand-ins.** A row for a sibling model, such as a larger or a newer checkpoint, does not stand in for the model a harness lists. Leave such drafts out, and list them in the note.
- Nobody pushes or opens a pull request until the user agrees.

## 9. Units in order, commit after each
1. The `srcboards` drafts: changed rows, removed rows, then added rows, with groups re-ranked. Set `as_of`. Run the check, then commit.
2. The `srcmodels` drafts. Run the check, then commit.
3. The `srcthin` drafts. Run the check, then commit.
4. The note. Commit.

Write one progress line in your report per commit. This is a data change, so it adds no tests.

## 10. Files you own
- `evidence.json`
- `notes/` (your new note only)

If anything else must change, stop and ask with `teamwire send {{team}} --to lead --type question`. You may message an investigator with a question about its draft.

## 11. How to finish
Do not push, and do not open a pull request. Write your report to the report file launch named.
- Start it with a summary of at most ten lines: the entry totals, entries per class, and what the lead must decide.
- Then add a table of every entry you added, changed or removed.
- End with **Decisions I made**.

Then run `teamwire done`.

## 12. Open questions you must not answer
- Whether teamwire should treat any model as a default pick.
