# Your model evidence

This folder holds your own copy of the public evidence on which model, at
which effort, suits which kind of task. `teamwire models --for <class>` reads
`evidence.json` here before the copy built into teamwire. Agents that edit
this folder follow every rule below.

## The file

`evidence.json` holds `as_of`, the date the entries were last checked, and
`entries`. Each entry is one claim from one source about one model on one
task class, with these fields:

| Field | Rule |
| --- | --- |
| `task_class` | One of the seven classes below. |
| `model` | The model as its vendor names it. |
| `effort` | The effort the source states, in the source's own words, such as `xhigh` or `32k thinking tokens`. Leave the field out when the source does not say. Never guess an effort, and never write an empty one. |
| `rank` | Ranks compare the entries of one source in one class only. Rank 1 is the best that source found among the entries kept here. Entries with the same score share a rank, and the next rank follows with no gap, so a group ranks 1, 2, 2, 3. |
| `claim` | What the source measured or reported, in one sentence, with its number when it has one. |
| `source` | The source's name, such as `SWE-bench Verified leaderboard`. |
| `url` | The `https` page the claim was read from. |
| `published` | The date of the source, written `YYYY-MM-DD`. A leaderboard row carries the date the board shows for that row. A paper or report carries its publication date. A page that shows no date carries the day it was read. No entry is dated after `as_of`. |
| `kind` | `benchmark` for a public leaderboard or a paper with a fixed task set. `vendor` for a vendor's docs, and for numbers a vendor ran and reported about its own models. `user_report` for a measured result from a user. |

One source can inform more than one class. It then appears once per class,
each time with its own ranks. A class the file covers has at least two
entries.

## The task classes

| Class | What it covers |
| --- | --- |
| `mechanical_edit` | A change a script could nearly make: a rename across files, a moved function, a dependency bump with call-site edits, a whole-program migration. |
| `contained_feature` | One feature or fix inside one module, with its test. |
| `cross_cutting` | A change to a shared interface and every caller of it. |
| `root_cause` | Finding why something fails, before any fix. |
| `concurrency_data_loss` | Reasoning about ordering, races, crashes or data loss. |
| `read_only_survey` | Reading code and data to map how something works, writing nothing. |
| `judgement` | Judging other agents' work: a review or a closer's checks. |

A source counts for `judgement` only when it measures or advises on judging
other work, such as review findings or verdicts on answers. A general coding
score does not count.

## Scope

A model is in scope when a harness reaches it: when
`teamwire models --harness <id>` lists it, for `claude-code` or `pi`. The
same model may appear there under another id. Record that id in each draft.

## Never cite from memory

Every entry comes from a page that was opened and read, and its claim
quotes the words or numbers on that page. An entry whose row a page no
longer shows is removed, and the note for that refresh lists it.

## The draft format

An agent that proposes changes writes them as one fenced `json` block
holding an array of objects. Each object has the shape of an entry, plus:

- `"read_on"`: the day the page was read.
- `"quote"`: the exact text or table row on the page that the claim rests on.
- `"action"`: `add`, `change` (also give `"old"`, the entry as the file holds
  it now), or `remove` (give the entry and why).

Rank each draft within its source group as the file would after the change.
Whoever applies the drafts re-ranks each group they touch.

## Notes

Each refresh writes a dated note under `notes/`, such as
`notes/2026-12-03-evidence-refresh.md`. The note says what changed and why:
every draft applied, changed before it went in, or left out, the old and new
entry totals, the count per class, every removed entry, and every re-ranked
group with its old and new ranks.

## The check

Before you finish, run:

```
teamwire evidence check evidence.json
```

It prints each broken rule and exits 1 when there is one. Fix every
problem it names.
