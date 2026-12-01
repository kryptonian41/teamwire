# ADR 0064: A quiet member reads only decisions recorded before it launched

Status: accepted, 2026-12-01. Closes the gap that the consequences of ADR
0063 name: "The existing `team_decisions` tool has no such check; that is
a separate change." ADR 0063 stands as it is, its decision 6 included.

## Context

The tool `team_decisions` and the command `teamwire decisions` read the
"Decisions I made" blocks of members' reports. Until this change any
member could read every member's blocks, quiet reviewers included. The
test `every_kind_of_member_and_the_lead_may_read` in
`crates/teamwire-mcp/tests/decisions.rs` said so on purpose.

A set of readers is several reviewers that judge the same brief on their
own (ADR 0061). One reader could read another reader's findings through the
tool before it wrote its own. The readers then stop being independent, and
the set's point is lost. ADR 0063 decision 6 already keeps a quiet member
from reading a teammate's facts.

## Decision

1. **One rule.** `teamwire_core::sees_decisions` decides which blocks a
   reader sees. The tool and the command both call it, through
   `teamwire_report::read_decisions`.
   - The user and the lead see every block.
   - A member that is not quiet sees every block. The tool's repository
     rule (`refused.other_repo`) still limits which teams it reads.
   - The closer sees every block, as a member that is not quiet does. It
     compares every member's decisions list, as its preset asks. ADR 0063
     makes the same exception for the closer.
   - Any other quiet member sees a block only when the block was recorded
     before that member launched. Quiet means quiet in effect: a reviewer,
     plan reviewer or reconciler by kind, or any member whose spec set
     `"quiet": true`. The rule reads the member row at read time, as
     `ReadTx::hears` does.
   - The rule covers the quiet member's own team, other running teams and
     archives alike.
2. **The launch.** A member launches when its first generation begins.
   teamwire reads that time from the member's newest `member.creating`
   event. A reprompt, a wake, a handoff and a reopen write no such event,
   so none of them moves the launch. A relaunch after a failed start writes
   a new one, which is right, because the failed attempt never started. A
   member with no such event sees no block.
3. **When a block is recorded.** A block is recorded when the completion
   that delivered the report holding it was stored. teamwire reads that as
   the author's newest completion, when that completion is in the author's
   current generation. A reprompt, a wake or a handoff starts a new
   generation, and in it the author may rewrite its report. Until that
   generation has a completion, nothing ties the report to a time, so its
   blocks count as not recorded.
   - teamwire keeps no copy of an older report. So an author that reported
     before the quiet member launched and works again afterwards shows
     nothing to that member, before and after its next result.
   - A completion row that the store cannot read may be any member's
     newest. A quiet reader then sees no block of that team, and the
     damaged row is listed in `errors`.
   - Completions, and the reader's own launch, are read only for a reader
     that the rule limits. The user, the lead, a closer and a member that is
     not quiet read what they read before, and a damaged completion row or
     launch event does not fail their call. A limited reader whose launch
     event cannot be read gets an error, never every block.
4. **What a hidden block looks like.** A member whose blocks are hidden is
   left out of the result, as `role` leaves out the other members. The JSON
   shape does not change, so `ui/` does not change.
5. **The command.** `teamwire decisions` reads as a member when the process
   carries a member variable (`TEAMWIRE_TEAM`, `TEAMWIRE_ROLE`,
   `TEAMWIRE_TOKEN`) or `TEAMWIRE_TOKEN_FILE`. The member proves itself by
   its token, as for `teamwire facts`, and a failed proof is
   `refused.identity`, exit 1. Any other process is the user and sees every
   block. The command still reads every team, with no repository rule.

### Why this counts from the member's own launch

The fact sheet counts from the team's launch (ADR 0063 decision 6). This
rule counts from the member's own launch, because the two hold different
things.

A fact is a shared claim about the code. A quiet reader needs none of its
teammates' facts to do its work, and a teammate's fact could steer what
the reader looks for. So every teammate's fact stays hidden.

A decisions block is a member's own output, and judging that output is
often the quiet member's job. A reviewer launched after the implementer
finished must see the implementer's finished decisions. A reconciler
launched after its readers reported must see their reports. Counting from
the team's launch would hide both. Counting from the member's own launch
shows them, and still hides everything a reader in the same set writes,
because the readers of one set launch together.

## Rejected

- **Count from the team's launch, as the fact sheet does.** A reviewer and
  a reconciler would lose the blocks they are launched to judge.
- **Use the report file's change time.** Close copies every report into the
  archive, so an archived report has the time of the close. That time
  cannot tie an archived block to a completion. The store's times also come
  from the `Clock` trait, and a file's time does not. The change time would
  catch one more case, an author that edits its report after its result in
  the same generation with no message in between. That case is left open
  (see Consequences).
- **Store a copy of the report with each completion.** That needs a new
  column and a write on every `done`. It would let a quiet reader see an
  older block of an author that works again. Nothing in the runs so far
  needs that.

## Consequences

- The test `every_kind_of_member_and_the_lead_may_read` keeps its name and
  still calls the tool as every kind and as the lead. It now also shows
  that the reviewer does not see a block recorded after it launched.
- A quiet member does not see its own blocks through the tool or the
  command either, since they were recorded after it launched. It reads its
  report file.
- `team_log`, `team_status` and the report files on disk do not change. A
  quiet member can still read a report file. This rule covers the tool and
  the command only.
- An author that edits its report after its result, in the same generation
  and with no message that starts a new one, is not seen by the rule. A
  person typing in the author's session is the known way this happens.
- The tests of `teamwire decisions` start the binary without the member
  variables, because the tests also run inside member sessions.
