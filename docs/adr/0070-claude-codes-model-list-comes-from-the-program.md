# ADR 0070: Claude Code's model list comes from the claude program

Status: accepted, 2026-12-22. Supersedes no decision of an earlier ADR.
Decision 2 of ADR 0033 says that the lead picks from the models the member's
harness reaches on this machine. Until this ADR that held for pi only. This
ADR makes it hold for Claude Code.

## Context

`teamwire models` and launch's model check read a harness's list through
`Harness::models`. pi's adapter asked `pi --list-models`. Claude Code's
adapter returned a list typed into its source, because `claude` has no
command that prints its models.

The typed list went out of date. On 2026-12-22 Claude Code 2.1.355 offered
Opus 5.6 and Sonnet 5.6, and `teamwire models` still showed Opus 5.5 and
Sonnet 5.5 as the newest. Each new model needed a teamwire release.

The Agent SDK has a method that lists the models, `supportedModels()`. The
SDK gets the list from the `claude` program itself, in the reply to the
`initialize` request it writes on standard input. The lead ran that request
by hand on 2026-12-22. `claude` answered in 1.1 seconds, no prompt was sent
and no model ran.

## Decision

1. **teamwire asks the `claude` program.** `ClaudeCode::models` runs this
   command, writes one `initialize` request on its standard input, and closes
   the input:

   ```
   claude -p --input-format stream-json --output-format stream-json --verbose \
     --safe-mode --no-session-persistence --strict-mcp-config
   ```

   `--safe-mode` keeps the user's hooks out of the run, teamwire's own among
   them. `--no-session-persistence` leaves no session behind.
2. **A row's `resolvedModel` is the model's id, and its `value` is an
   alias** when the two differ. Several rows can name one model, and they
   become one entry. The row `default` stands for the account's default
   model, so the word `default` is neither a model nor an alias. A row
   without `resolvedModel`, which the SDK allows, is listed by its `value`.
   A model whose id ends in a date also gets the undated name as an alias,
   unless another row uses that name. `claude` reports
   `claude-haiku-4-5-20251001`, and Claude Code's docs write
   `claude-haiku-4-5`.
3. **The context window comes from the id**, through the same rule that
   reads a running session's window (`model_window`). The reply has none.
4. **The built-in list stays as the fallback, and a fallback says so.** When
   `claude` does not start, exits non-zero, runs out of time, prints no
   reply, refuses, names no model, or answers in an unknown shape,
   teamwire uses the built-in list. `ModelCatalog::fallback` holds the
   reason. `teamwire models` prints it, and launch prints it as a warning
   once per harness.
5. **Only the model rows leave the adapter.** The reply also holds details
   of the user's account. No value, error or log holds any other part of the
   reply, and no reason quotes what `claude` printed on either stream.

## Rejected

- **Keep the typed list and update it per release.** The list is wrong from
  the day a model ships until the user installs a new teamwire.
- **Read the list from pi.** pi lists the models of its own providers, which
  can differ from what this Claude Code account can pick. The user asked for
  pi only if Claude Code gave no list.
- **Save the list on disk.** A saved list can be out of date, and asking
  takes about a second.
- **Fail when `claude` gives no list.** A launch would lose its effort check,
  and `teamwire models` would show nothing, because of a program that may
  only be slow.

## Consequences

- teamwire lists a new model on the day the installed `claude` offers it.
- `teamwire models --harness claude-code` takes about a second, and so does
  a launch with a Claude Code member that sets a model or an effort. Launch
  waits at most 10 seconds for the list, and `teamwire models` 30.
- A model Claude Code no longer offers in its picker leaves the list, though
  `claude --model` may still start it. `claude-sonnet-4-6` is one. Launch
  only warns about a model that is not listed.
- An alias the user pins leaves the list. With
  `ANTHROPIC_DEFAULT_OPUS_MODEL` set, `claude` prints no row for `opus`, so
  `teamwire models` shows no such alias. Launch warns that `opus` is not
  listed, and still starts the member.
- The reply's shape is documented for the SDK's users, and nobody has
  checked whether the raw request line is. If Claude Code changes either
  one, teamwire falls back to the built-in list and says why.
- The effort levels stay a fixed list, the values of `claude --effort`.
- The built-in list still needs an update when a model ships, but only for
  users whose `claude` gives no list.
