# ADR 0064: A Claude Code lead handoff keeps remote control when the old lead had it

Status: accepted, 2026-12-01. Adds to ADR 0051 and supersedes none of it.

## Context

The user runs teamwire leads in Claude Code with remote control on. Remote
control lets the user continue a session from a phone or from
claude.ai/code. The user turns it on by typing `/remote-control` (alias
`/rc`) in the lead's session.

`teamwire lead --handoff` (ADR 0051) starts a fresh lead with
`claude --session-id <new> <carried flags> <prompt>` in a pane beside the old
lead, then closes the old pane. Remote control lives only in the old process.
No teamwire code read it or passed it on, so the new lead started without
remote control, and the user lost the lead on the phone.

Claude Code documents three facts this decision rests on:

- The start flag `--remote-control [name]` (alias `--rc`) starts an
  interactive session with remote control on. The optional name means the
  word after the flag becomes the session's name when it is no flag.
- `CLAUDE_CODE_BRIDGE_SESSION_ID` is "set automatically in Bash tool and hook
  command subprocesses while the session has an active Remote Control
  connection, and removed when the connection ends" (Claude Code 2.1.199 or
  later). The old lead runs `teamwire lead --handoff` from its Bash tool, so
  the command inherits the variable. The old lead's own `claude` process does
  not hold it.
- A new conversation gets a new remote session. `claude --resume` reconnects
  the remote session of the conversation it resumes.

A live check on 2026-12-01 with Claude Code 2.1.333 ran
`claude --remote-control --session-id <uuid> "<prompt>"`. The prompt arrived
as the first user message, remote control connected within about one second,
the session kept the given id, and no dialog showed.

## Decision

1. **Only when the old lead had it.** The new lead starts with remote control
   on only when the old lead had a remote control connection at the handoff.
   teamwire has no setting for it, and never turns it on otherwise.

2. **The signal is the caller's environment.** The handoff command reads
   whether `CLAUDE_CODE_BRIDGE_SESSION_ID` is set and not empty in its own
   environment. Set means on. Absent or empty means off, and the new lead
   starts exactly as before. teamwire checks no Claude Code version and reads
   no other signal.

3. **The start flag, right after the program.** The new lead starts as
   `claude --remote-control --session-id <new> <carried flags> <prompt>`.
   The word after the flag is then a flag, so the prompt never becomes the
   remote session's name. Nothing is typed into the new pane.

4. **The old lead's own flag never decides.** An old `--remote-control` or
   `--rc`, with or without a name, is replaced like the session flags: it is
   neither carried nor named as a dropped flag. A user who started the old
   lead with the flag and turned remote control off later must not get it
   back.

5. **One plain line says what teamwire did**, on a handoff and on its dry
   run, for a Claude Code lead only. The second line says only that teamwire
   does not pass remote control on. Claude Code's own `remoteControlAtStartup`
   setting can still connect the new lead, and teamwire reads no setting, so
   the line names that setting instead of saying the new lead is off:
   - `remote control: on for the new lead, because the old lead has a remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is set)`
   - `remote control: not passed to the new lead, because the old lead has no remote control connection (CLAUDE_CODE_BRIDGE_SESSION_ID is not set; Claude Code before 2.1.199 never sets it). Claude Code's remoteControlAtStartup setting can still connect it.`

   The line is no `warning:` line. A pi lead prints no such line. Launch
   says the line as soon as the harness has built the start, so a handoff
   refused after that, such as on a host that cannot open a pane, says it
   beside the command to run by hand.

6. **The value is never read past the test.** The variable holds a remote
   session id. Launch tests whether it is set and passes the harness only its
   name. No output, store or argv holds the value.

7. **Behind the `Harness` trait.** `Harness::lead_start_env` names the caller
   variables whose presence a harness's `lead_start` reads; the default names
   none. Launch fills `LeadStart.caller_env_set` with the names that are set
   and not empty, and says each `LeadStartSpec.notes` line. The shared
   handoff code never checks which harness runs and never names remote
   control. pi keeps the defaults, so a pi lead's handoff is unchanged.

8. **`teamwire reopen` is unchanged.** It resumes with `claude --resume`,
   which reconnects remote control by itself.

## Options not taken

- **Type `/remote-control` into the new pane** once the new session runs.
  Beaten: teamwire would type into a session that has just started, where
  the input box can lag behind the keys, and a slash menu or a dialog can
  take the Enter. The start flag needs no typing.
- **Read `bridgeSessionId` from `~/.claude/sessions/<pid>.json`.** Beaten:
  the field is not documented and can change in any Claude Code release. The
  environment variable is documented and needs no file read.
- **Always start a Claude Code lead with remote control on.** Beaten: the
  user wants the new lead to match the old one.

## Consequences

- The user's phone gets a new remote session for the new lead, because a new
  conversation has a new remote session. The user picks it in the Claude app
  or at claude.ai/code. The old remote session ends with the old pane.
- Claude Code before 2.1.199 never sets the variable, so its new lead starts
  without remote control unless Claude Code's `remoteControlAtStartup`
  setting connects it, and the "not passed" line names that cause.
- Whether a short network drop with a reconnect clears the variable is not
  known. A handoff that runs during such a drop may start the new lead
  without remote control. The "not passed" line then says so, and the user
  can type
  `/remote-control` in the new lead.
- The Claude Code docs say a one-time confirmation dialog appears before
  `/remote-control` first connects. They do not say whether the
  `--remote-control` start flag shows it on a machine that never accepted it.
  The live check ran on a machine that had accepted it. This stays an open
  question.
- `--remote-control` starts the session with remote control off, without an
  error, when the login cannot use remote control (an API key, a custom base
  URL, or an organization that turned it off).
