# Shorter lead replies and a stored progress update: design and build plan

Written 2026-12-22. Status: accepted by the user on 2026-12-22. All of section
7 is built. ADR 0072 holds the decisions as built. This plan assumes no earlier conversation.

## 1. The goal

A user who opens a lead's chat wants to know two things:

1. Where do things stand now?
2. What happened while I was away?

Today the user has to read many replies to answer either one. Two changes fix that:

1. **A reply rule** in the lead skill: one line for a routine event, and a full
   update in a fixed shape at the moments that matter.
2. **A stored progress update**: the lead saves each full update in teamwire. The
   newest one answers question 1. The list of older ones answers question 2.

## 2. What the transcripts show

The count covers 53 Claude Code lead sessions from the 14 days before
2026-12-22. It takes the closing reply of each turn and sorts it by what
started the turn. pi leads were not counted.

| What the lead was replying to | Replies | Median words |
| --- | --- | --- |
| The user | 203 | 277 |
| A member finished | 460 | 192 |
| A background job ended | 207 | 76 |
| A line from `teamwire watch` | 135 | 27 |
| A message from a member | 89 | 132 |

- Events cause 81% of the replies and 72% of the words.
- 99 gaps between two user messages held event replies. 47 of them held 5 or
  more, and 23 held 10 or more.
- One session (`f5447e27`) led two teams. After the user's last message it wrote
  24 replies, about 3,700 words. It asked the same release question six times.
  The first table with the state of both teams came in the last reply.

The lead skill has no rule about the length or shape of a reply to an event.

## 3. Part 1: the reply rule

The rule goes into `examples/skills/teamwire/SKILL.md`, which both harnesses load.

**Routine event: one line.** The line says what happened and what the lead did
about it. The member's report holds the detail, so the lead does not repeat it.

**Full update: only when one of these is true.**

- A stage ended, such as a wave, a review round or the final check.
- The plan, the scope or the expected result changed.
- Something is stuck, or failed in a way that changes the outcome.
- The lead needs the user.
- The work is finished.

**The shape of a full update:**

```
Goal:      leads pick Opus 5.6, backed by current evidence
Now:       model list ready to merge; evidence in its final check
Changed:   the review found 8 errors in the evidence, and all are fixed
Need you:  release v0.44.0? I recommend yes
Next:      the evidence merge decision
```

A lead of several teams writes one update that covers all of them, with one
`Now` line per team. A decision that needs more explanation gets it below the
update.

**Three more rules:**

- Ask a question in full once. Later updates repeat it in one line under
  `Need you`, until the user answers.
- A choice the lead made alone goes under `Changed` when the user might want it
  done differently.
- A message the user typed gets a normal answer. The rule covers events only.

**Example from the session in section 2.** The reviewer passed its handoff point.

```
before:  The evidence reviewer (`evrev`) has used 42% of its context, which is
         past its handoff point, because it is reading many full web pages. It
         should now save its findings so far and write a handoff report. When
         that arrives, I'll start a fresh session to finish the review. You
         don't need to do anything.

after:   The evidence reviewer is running out of context; a fresh session will
         finish the review.
```

## 4. Part 2: the stored progress update

### 4.1 Commands

| Command | Who runs it | What it does |
| --- | --- | --- |
| `teamwire progress <team> --now T --changed T --next T [--goal T]` | that team's lead | Saves one update. Without `--goal`, the last goal carries over. The first update needs one. |
| `teamwire progress <team> [--all] [--json]` | anyone | Prints the newest update, or every update with its time. Reads only. |

Each field stops at 300 characters, so the update stays short. There is no MCP
tool: like `teamwire ask`, a lead on either harness runs the command.

`Need you` is not a field. The open asks of the team fill that line (see
`2026-12-22-manager-and-asks.md`), so a question has one stored copy.

### 4.2 Storage

A new table `progress` in each team's `team.db`. A save adds a row and never
changes an old one. The newest row is the current state. The older rows are the
history, and closing the team archives them with it.

The asks work takes schema version 15, so this takes the next one, 16.

### 4.3 How the reader sees that an update is out of date

Every place that shows an update shows its age and how many member results
arrived after it:

```
Now: evidence in its final check        (saved 40m ago, 2 results since)
```

teamwire works out both numbers from its own records. The lead cannot forget them.

### 4.4 Where the update shows

| Place | What it shows |
| --- | --- |
| Dashboard, team page | The newest update and the open asks at the top, with the older updates below |
| Dashboard, overview | The `Now` line of each team |
| `teamwire status <team>` | The `Now` line, with its age |
| The manager skill | Reads the updates before it messages a lead |
| A lead handoff | The new lead reads the newest update |

An away run (`/teamwire:afk`) saves updates too. It never waits for the user, so
the history is what the user reads on return.

## 5. Choices and what was rejected

| Question | Picked | Rejected, and why |
| --- | --- | --- |
| Keep old updates? | Keep every one | Overwriting one copy answers "where are we now" but loses "what happened while I was away". |
| Command name | `progress` | `update` reads like updating teamwire itself. `brief` already means a member's task. |
| Who writes the update? | The lead | teamwire could build it from events. Events hold no goal, plan change or meaning. |
| Force the lead to save one? | Not at first | A hold in the Stop hook costs an extra turn each time. Section 6 says when to add it. |
| Send events in batches? | No | Members that wait for an answer would sit idle. |

## 6. Risks

| Risk | What we do |
| --- | --- |
| Leads slip back to long replies. | Repeat the count in section 2 after one week of use. |
| A lead forgets to save an update. | The age and the result count show it. If updates are often 3 or more results behind, add a check to the lead's Stop hook. |
| One line hides something the user wanted to know. | A choice, a changed plan and a problem always call for a full update. The member's report keeps the rest. |
| The lead writes the update twice, in chat and in the command. | Accepted. An update is under about 100 words. |

## 7. Build order

Each step is one pull request that works alone.

1. **The reply rule.** Text only. Done when the skill tests in
   `crates/teamwire-cli/tests/preset.rs` pin the rule and `teamwire install`
   ships it to both harnesses. After one week, the median reply to a finished
   member should be under 60 words, against 192 today. That limit is a
   judgement, not a measured value.
2. **The store and commands**, after the asks branch is merged: an ADR, the
   schema change, `teamwire progress` and the `status` line. Done
   when tests show that:
   - an update saved by the lead prints from outside the team;
   - a member is refused;
   - an older update is still listed after a newer one;
   - the count of results since the update is right;
   - a version 15 database migrates and keeps every row.
3. **The guidance**: the lead, `afk` and manager skills use the command.
4. **The dashboard**: the newest update, the history and the overview line. The
   zod schemas in `ui/src/shared/teamwire.ts` change in the same commit as the
   JSON output.
