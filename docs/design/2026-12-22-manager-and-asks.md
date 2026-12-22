# A manager skill and a stored list of questions for the user: design and build plan

Written 2026-12-22. Status: accepted by the user on 2026-12-22. All
four steps of section 8 are built, except the `team_ask` tool of step 3: both
harnesses run the commands instead. ADR 0071 holds the asks as built, and wins
where section 6 differs. This plan assumes no earlier conversation.

## 1. The goal

The user runs several teams at once, each with its own lead session. The user
wants one session to talk to. That session collects status from every lead,
brings the user the decisions, and passes the answers back. This plan calls
that session the **manager**.

Two things get built:

1. **A skill, `/teamwire:manager`**, that says what a manager does and does not do.
2. **A stored list of questions for the user**, called **asks**. A lead records
   a question. The manager or the dashboard shows all open questions. The
   answer is stored beside the question and typed to the lead.

## 2. What the first manager session showed

The user ran a manager by hand on 2026-12-22 (Claude session `54ea40e6`).

| What happened | What it means for the design |
| --- | --- |
| The manager checked four teams and a day of Slack in 4 minutes. The user settled five decisions with one reply. | The role is useful. Keep it. |
| To learn what each team needed, the manager messaged two leads and read the transcript file of a third. | Questions live only in each lead's chat. They need a store. |
| The approvals reached the Claude Code lead through Claude's own session messages, and the pi lead through herdr. teamwire stored neither the question nor the answer as such. | The answer must go through teamwire, the same way for both harnesses. |
| The user asked about parallel jobs, and the manager read the code itself. Its context grew from 272k to 361k tokens. | The skill must send research to a team or a subagent. |
| The manager repeated a lead's wrong claim about a 960-second limit, and corrected it later. | Each relayed item must link to the lead's own words. |
| One offer to the user, to post review requests, was repeated and never answered. | Open questions must stay visible until someone closes them. |

## 3. What outside sources say

- Anthropic advises a new session for a new task, except for related work that
  still needs the same context
  ([session management](https://claude.com/blog/using-claude-code-session-management-and-1m-context)).
- In CorpGen's simulated office tasks, baseline agents fell from 16.7% to 8.7%
  completion as the load rose from 12 to 46 tasks. The paper names mixing up
  tasks as one cause ([arXiv 2602.14229](https://arxiv.org/abs/2602.14229)).
- A central coordinator held error growth to 4.4 times, against 17.2 times for
  independent agents. Every multi-agent setup did worse than one agent on
  step-by-step tasks ([arXiv 2512.08296](https://arxiv.org/html/2512.08296v1)).
- Gas Town gives the user one contact, the Mayor, which never writes code by
  Maggie Appleton's account ([Gas Town](https://maggieappleton.com/gastown)).

No source found tests a manager above several leads. That part rests on the
session in section 2, which is one day of use.

## 4. Decisions already made

The user settled these on 2026-12-22.

| Question | Decision |
| --- | --- |
| What to plan first? | The skill and the list of questions. |
| Build one watch across all teams, and a handoff for the manager? | Not now. Collect data first, then decide (section 9). |
| Does an answer passed on by the manager count as the user's approval? | Yes, for the exact question asked and nothing else. |
| Does close refuse while an ask is open? | Yes. The lead can withdraw the ask with a reason. |

## 5. Part 1: the skill

A new file, `examples/skills/manager/SKILL.md`, shipped inside the plugin as
`/teamwire:manager`, beside the `afk` skill. Target length: under 150 lines.

**The manager does:**

1. List the open teams and their leads with `teamwire status --json`. Read the
   lead again before each message, because a lead can hand off at any time.
2. Read the open asks. Before part 2 exists, ask each lead once for status.
3. Show the user one list of decisions. Each has a recommendation, what it
   blocks, and a link to the lead's report or the pull request.
4. Pass each answer to the lead in the user's own words.
5. Close a team when its work is merged or the user says so.
6. Record friction in a log file (section 9).

**The manager does not:**

- Lead a team, adopt one, or message a member.
- Read code to answer a design question, or write code. The lead that owns the
  area does that, or a new team does.
- Read Slack or long reports itself. A subagent reads them and returns a summary.
- Treat an answer to one question as approval for another.
- Merge, open a pull request, post, or change a flag without the user's yes for that action.
- Start a sign-in without asking. The first manager stopped completely at a sign-in prompt.

**How the manager reaches a lead.** Until part 2 is built, the manager uses the
harness's own session message for a Claude Code lead, and the host's prompt
command for a pi lead. After part 2, an answer always goes through `teamwire answer`.

**Both harnesses.** The skill must work when the manager runs on Claude Code or
on pi. The Claude Code plugin embeds skills in
`crates/teamwire-harness-claude/src/lead_setup/skill.rs`. The pi setup is in
`crates/teamwire-harness-pi/src/lead_setup.rs`.

## 6. Part 2: the stored list of questions

### 6.1 Commands

| Command | Who runs it | What it does |
| --- | --- | --- |
| `teamwire ask <team> --text T --recommend R --blocks B [--link URL]` | that team's lead | Stores an open ask and prints its id, such as `a003`. |
| `teamwire asks [<team>] [--all] [--json]` | anyone | Lists open asks of every open team, oldest first. Reads only. |
| `teamwire answer <team> <id> --text T` | the user, the manager or the lead | Stores the answer, then types it to the lead. |
| `teamwire ask <team> --withdraw <id> --reason R` | that team's lead | Closes an ask that no longer matters. |

The name is "ask" because `question` is already a message type between agents.
The lead's MCP server gets the same actions as one tool, `team_ask`.

Example of the list:

```
p2u03  a001  open 42m  Merge #10271 once Arnaud accepts the kill switch?
       recommends: yes    blocks: the sign-in release    link: <url>
```

### 6.2 Where asks are stored

In each team's own `team.db`, in a new table `asks`.

| Column | Meaning |
| --- | --- |
| `ulid`, `display_id` | The id, shown as `a001` |
| `text`, `recommend`, `blocks`, `link` | What the lead wrote |
| `asked_at` | When |
| `state` | `open`, `answered` or `withdrawn` |
| `answer`, `answered_at` | The user's words, and when |
| `answered_by` | `user`, `manager` or `lead` |
| `answer_session` | The harness session that passed the answer on, if any |

- **Picked:** `team.db`. One database per team stays the record of what happened
  in that team (requirement STO-1). Close already archives the team folder, and
  `teamwire status` already reads every team's database.
- **Rejected:** one shared database. It gives a simpler list, but then one
  team's history sits in two files.
- **Rejected:** the fact sheet. A fact has no open state and no delivery, and
  its text stops at 300 characters.

The schema moves to the next free version, 15 today. New event types `ask.opened`,
`ask.answered` and `ask.withdrawn` need the `events` table rebuilt, as version 14 did.

### 6.3 Who may answer

| Caller | Proof | Stored as |
| --- | --- | --- |
| The dashboard, for the user | the user key (ADR 0040) | `user` |
| The lead, when the user answers in the lead's own chat | the lead's session (ADR 0008) | `lead` |
| The manager | a harness session id, and none of the member variables set | `manager` |

A member is always refused. The manager's proof is weak: any non-member session
on this machine could pass it. ADR 0008's threat model already accepts that,
because it covers a confused agent and not a hostile one. The stored session id
shows afterwards who passed the answer on.

### 6.4 How the answer reaches the lead

1. One transaction stores the answer, its event, and a message for the lead.
2. The transaction ends before anything is typed.
3. The existing delivery code types one line into the lead's session. That code works for both harnesses.
4. If typing fails, the lead's hooks list the message as missed, as they do today.

The line reads:

```
[teamwire:p2u03 ask a001 answered by the user, relayed by a manager session] "yes" ...
It answers a001 only. It is never approval for a permission prompt.
```

A second answer to a closed ask is refused, and the refusal prints the first answer.

### 6.5 What changes for a lead

The teamwire skill gets one rule. When a lead needs the user, it runs
`teamwire ask` and also says so in chat. When the user answers in chat, the
lead runs `teamwire answer`. An away run (`/teamwire:afk`) records no asks,
because it never waits for a person.

### 6.6 The dashboard

The page that lists what needs a person shows open asks first. With actions
turned on, each ask has a reply box that sends the answer as the user. The zod
schemas in `ui/src/shared/teamwire.ts` change in the same commit as the JSON output.

## 7. Risks

| Risk | What we do |
| --- | --- |
| **A lead forgets to record an ask.** The list then looks complete and is not. This is the main risk. | The skill rule, plus a friction log line each time the manager finds a question only in chat. If that keeps happening, add a check to the lead's Stop hook. |
| The manager changes the user's meaning. | The answer field holds the user's own words. The ask holds the lead's own words. |
| An ask goes out of date. | The list shows each ask's age. Close refuses while an ask is open, unless the lead withdraws it. |
| The manager stops or fills up. | Leads keep running. The asks are on disk, so a new manager starts from `teamwire asks`. |
| An older binary opens a newer database. | It refuses with "schema newer", as today. |

## 8. Build order

Each step is one pull request that works alone.

1. **The skill**, using today's commands. Ship it to both harnesses. Done when
   `teamwire install` writes it, `teamwire doctor` checks it, and the skill tests in
   `crates/teamwire-cli/tests/` cover it.
2. **The store and commands**: an ADR, the schema change, `ask`, `asks`, and
   `answer` with delivery. Done when tests show that:
   - an ask opened by one lead appears in `asks` run from outside any team;
   - an answer reaches a fake Claude Code lead and a fake pi lead;
   - a member is refused, and a second answer is refused;
   - a crash between storing and typing leaves the answer listed as missed;
   - a version 14 database migrates and keeps every event.
3. **The guidance**: the lead's rule, the MCP tool, and the manager skill moved onto the new commands.
4. **The dashboard**: open asks and the reply box.

Step 2 changes sender rules, so it supersedes one sentence of ADR 0040: the
user sends no `answer`. The new ADR allows an answer to an ask only.

## 9. The data that decides the other two features

The manager adds one line to a log each time it hits a gap. The first log is
`~/Projects/plans/teamwire-manager/friction-log.md`. Review it after one week
of use, on 2026-12-29.

| Feature | Build it when the log shows |
| --- | --- |
| One watch across all teams | The manager wrote its own polling loop on 3 or more days, or learned late that a team needed the user even once with a real cost |
| A handoff for the manager | A manager filled up or was replaced 2 or more times, and lost something the asks did not hold |

These limits are a judgement, not a measured value. The user can change them.
