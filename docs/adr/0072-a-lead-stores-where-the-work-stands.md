# ADR 0072: A lead stores where the work stands

Status: accepted, 2026-12-22. Builds on ADR 0008 (identity), ADR 0015 (older
schemas) and ADR 0071 (asks).

## Context

A user who opens a lead's chat wants to know where the work stands and what
happened while they were away. In 53 lead sessions of the 14 days before
2026-12-22, 81% of the lead's closing replies answered an event and not the
user, so the state of the work sat somewhere among them. The lead skill now
keeps a routine event to one line and gives a full update a fixed shape. The
chat is still ordered by event, one lead may lead several teams, and a manager
or the dashboard cannot read it. The evidence is in
`docs/design/2026-12-22-lead-progress.md`.

## Decision

1. **An update is a row in the team's own `team.db`**, table `progress`: the
   goal, where the work stands now, what changed and what comes next. The
   newest row is the current state. The older rows are the history, and no row
   ever changes.
   - Beaten: one row, overwritten. It loses what happened while the user was
     away.
   - Beaten: an update built from the events. They hold no goal, no change of
     plan and no meaning.
2. **What needs the user is not part of it.** That is an ask, and a question
   has one stored copy.
3. **Only the team's lead saves one**, proven by its session. The goal holds
   until the lead gives a new one. A team that is not open takes none.
4. **Each text is at most 300 characters**, so an update stays short.
5. **Every reader sees how far behind an update may be**: its age, and the
   number of member results recorded after it. teamwire works both out at each
   read.
   - Beaten: the Stop hook holds a lead that saved none. Each hold costs a
     turn. Add it when updates are often 3 or more results behind.
6. **A member never reads an update through teamwire.** It is the lead's view
   of members' work, and a reviewer must not read it. `teamwire progress`
   refuses a member's session. `teamwire status`, `team_status` and an export
   leave it out for a member.
7. **Schema version 16 adds the table and no event type.** An update changes
   nothing about a member, a message or the team, and its row already holds
   its time. A read-only open of an older database finds no updates.

8. **A closed team's updates stay readable.** `teamwire progress` reads the
   newest archive when no live store is left, and the dashboard's archive page
   shows them. An away run ends with a close, so its user reads them there.

## Consequences

- A lead that saves nothing leaves an old update in place. The age and the
  count show it.
- An older binary refuses a version 16 database. Every watch and MCP server
  that an older binary started for a team stops with "schema newer" after the
  first write by this binary, as with each schema step.
- The timeline does not list updates.
- The MCP servers have no progress tool. Both harnesses' leads run the
  command.
