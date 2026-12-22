# ADR 0070: Asks are the lead's stored questions for the user

Status: accepted, 2026-12-22. Supersedes one sentence of ADR 0040 decision 4,
"The user sends no `answer`, `question`, `finding` or `notice`", only as far
as an answer to an ask goes, and its consequence "Messages from the user
across teams are not built", only as far as `teamwire answer` names any team.
Builds on ADR 0008 (identity), ADR 0015 (older schemas) and ADR 0059 (close).

## Context

A user who runs several teams has several leads, and each lead's questions
for the user exist only in that lead's chat. On 2026-12-22 the user ran one
session as a manager over four teams. To learn what each team needed, the
manager messaged two leads and read the transcript file of a third. The
user's answers reached the leads through one harness's own session messages
and through the host's prompt command. No team's record held either the
question or the answer, and one question was asked three times and never
answered or dropped. The evidence is in
`docs/design/2026-12-22-manager-and-asks.md`.

## Decision

1. **An ask is a row in the team's own `team.db`**, table `asks`. It holds
   the question, what the lead recommends, what it blocks and an optional
   link. Its state is `open`, `answered` or `withdrawn`, and the last two are
   final. A `CHECK` keeps the three shapes apart. Its id is `a001`, from the
   counter `ask_id`.
   - Beaten: one database for the asks of every team. Listing them would read
     one file, but a team's record would then sit in two (STO-1), and close
     would have to move rows between them.
   - Beaten: the fact sheet. A fact has no open state and no delivery.
   - Beaten: a message to the user. Nobody sends to the user (ADR 0040), and a
     message has no state that says it still waits for a person.
2. **Only the team's lead opens or withdraws one**, proven by its session.
   An open ask with the same text is returned as it is, so a lead that
   repeats the command asks once.
3. **Three callers may answer**, and the row says which: the user, proven by
   the user key; the team's lead, which heard the answer in its own chat; and
   a manager, which is any other interactive harness session. A manager's
   proof shows only which session it is. The row keeps that session id. This
   fits ADR 0008's threat model, which is a confused agent and not a hostile
   one. Any member variable refuses, whatever else the caller holds. A wrong
   user key is refused and never falls back to the session.
4. **A relayed answer counts as the user's approval for the exact question
   asked**, and for nothing else. The user decided this on 2026-12-22. The
   answer holds the user's own words. It is never approval for a permission
   prompt.
   - Beaten: merges and production changes need the user's answer in the
     dashboard or in the lead's own chat. That guards against a manager's
     mistake, and costs the user a second step for every such answer.
5. **An answer from the user or a manager is also a message to the lead**, of
   type `note`. The answer and the message are one write, so no answer is
   stored that no message carries. The line is typed after the commit, by the
   delivery code every message uses, so it works for each harness and host.
   The lead's hook lists an answer that did not arrive. This adds to ADR 0043
   decision 1: the hook also lists an answer whose arrival is unknown, which
   is `unconfirmed`, or `pending` for over 60 seconds because its sender died.
   The lead may read such an answer twice, which does no harm, and would
   otherwise wait for one it already has.
   The lead's own answer sends nothing.
6. **The relayed message has its own sender, `user-relay`.** ADR 0040 decision
   7 says no tool speaks as the user, and a message from `user` is proven by
   the key. A role can never hold a hyphen, so no member of any team, archived
   ones included, has this name. The relay sends one type, to the lead only.
   No answer to an ask counts toward the burst and repeat limits, whoever
   gives it: each ask is answered once.
7. **The first answer stands.** A second answer, or a withdrawal after an
   answer, is refused with `refused.ask_closed` and prints the first. The
   write checks the state again, so of two answers at once one is refused as a
   whole, message included.
8. **A whole-team close refuses while an ask is open**, in the plan and again
   under the lock. The user decided this on 2026-12-22. The lead withdraws the
   ask with a reason, or the close takes `--abandon` with one.
9. **A member never reads asks through teamwire.** `teamwire asks` refuses a
   member's session, because the texts are the lead's view of members' work,
   and a reviewer must not read it. An export taken from a member's session
   leaves the asks out. The message that carries an answer is a message like
   any other there.
10. **Schema version 15** adds the table and three event types, `ask.opened`,
    `ask.answered` and `ask.withdrawn`. An event names the ask and who
    answered, and copies no text and no session id. A read-only open of an
    older database reads it as a team with no asks.

## Consequences

- A lead that asks only in its chat leaves the list looking complete when it
  is not. teamwire cannot see this. The manager skill logs each case it finds.
- An older binary refuses a version 15 database. Every watch and MCP server
  that an older binary started for a team stops with "schema newer" after the
  first write by this binary, as with each schema step. Install it while no
  team is running, or restart each team's watch afterwards.
- An answer, or a withdrawal, is refused once the team is closing or closed.
- An away run (`/teamwire:afk`) opens no ask, because it waits for nobody. If
  it did, its close would refuse until the lead withdrew the ask.
- A lead of one team can answer an ask of another team as a manager. The row
  names its session.
- The MCP servers have no ask tool. Both harnesses' leads run the command.
