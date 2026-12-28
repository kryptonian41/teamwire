# ADR 0073: A background session may relay an answer

Status: accepted, 2026-12-28. Supersedes ADR 0071 decision 3 only as far as a
manager must be an interactive session. Builds on ADR 0008 (identity).

## Context

ADR 0071 lets a manager answer an ask for the user, and took an interactive
session as the sign that the user talks to it. On 2026-12-28 the user ran
`/fork` in a manager session and carried on in the fork. Claude Code 2.1.358
records a fork as `"kind": "bg"` in its session file. teamwire refused every
answer the fork relayed, in four rounds over four hours, with "the caller's
identity does not match". The manager retried, and once told a lead that an
answer was stored before it read the refusal.

The kind does not separate the two cases it was meant to. Three scripted
sessions with no terminal, started through the SDK, were recorded as
`interactive` on the same day and passed the same check.
`CLAUDE_CODE_SESSION_ATTENDED` does not either: it was `0` in the fork.

## Decision

1. **Any harness session that is no member's may relay an answer**, a
   background one included. The row still keeps its session id. Members, a
   wrong user key and a caller with no harness session stay refused.
   - Beaten: accept a background session only when its transcript shows a
     prompt that a person typed. It rests on transcript fields that Claude
     Code does not document, and text that a host types looks the same.
   - Beaten: keep the refusal and explain it. The user would still have to
     move to another session for each answer.
2. **A refused answer says why, and that nothing was stored.** The code stays
   `refused.identity`.

Every other rule about background sessions stays. Such a session cannot
launch, lead or adopt a team, because reports are typed into the lead's pane.

## Consequences

- An unattended background job that is no team member can record an answer. A
  scripted session already could. The threat stays a confused agent (ADR
  0008), and the row names the session.
- A lead that Claude Code moved to the background is not proven as the lead.
  Its answer to its own team's ask is recorded as a manager's.
