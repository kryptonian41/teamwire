# ADR 0062: The pi reader counts the lines pi counts, and keys a reply by the model that answered

Status: accepted, 2026-11-30. Supersedes the last sentence of ADR 0060's
decision point 2 ("In real pi files only `message` lines hold a `cost`, and
the reader skips every line of another type."). The rest of ADR 0060
stands.

## Context

ADR 0060 made the pi reader add the money of each assistant reply, and
said that the reader skips every line of another type. That sentence is
false now, in both halves.

pi counts four kinds of line toward a session's totals. The rule is
`getUsageCostBreakdown` in pi 1.7.0 `dist/core/usage-totals.js`, lines
46-74:

| Line | pi's key |
| --- | --- |
| a `message` line whose `message.role` is `assistant` | `provider/(responseModel ?? model)` |
| a `usage` line, which pi writes for work such as cache warming | `provider/model`, from the line's top level |
| a `message` line whose `message.role` is `toolResult` and that holds a `usage` | `Tools/summaries` |
| a `compaction` or `branch_summary` line that holds a `usage` | `Tools/summaries` |

A `usage` line holds a `cost`, as a reply does. pi's cache warmer writes
one after it warms the prompt cache for a reply, with its `model` set to
the reply's `responseModel ?? model` (pi 1.7.0 `dist/core/cache-warmer.js`,
line 188).

pi records a reply's `responseModel` when the model that answered differs
from the model the request named (pi-ai 1.7.0
`dist/api/openai-completions.js`, lines 290-291). A request to an
OpenRouter alias such as `~openai/gpt-astra-latest` gets the answer from
`openai/gpt-6.2-astra`, and pi records both strings on the reply.

The reader already counted the four kinds of line. It keyed a reply by
`message.model` alone. So for an aliased reply, the reply's money showed
under the alias, and the cache warming of the same prompt showed under the
resolved model. pi shows both under one key.

On this machine, on 2026-11-30, 19 of 175 pi session files held a
`responseModel`, from two aliases: `~openai/gpt-astra-latest` and
`~google/gemini-pro-latest`. No session file held a `usage` line yet.

## Decision

1. **The pi reader counts the four kinds of line that pi 1.7.0
   `usage-totals.js` lines 46-74 count, each line once.** An assistant
   message counts under its model key, as point 2 says. A `usage` line
   counts under its own top-level `model`. A tool result, a compaction or
   a branch summary that holds a `usage` counts under the fixed key
   `summaries`, because pi records no model for that work. A line of any
   other type adds nothing. Each counted line adds its `usage.cost.total`,
   rounded to whole millionths of a dollar, as ADR 0060 set.
2. **An assistant message counts under its `responseModel` when that is a
   string, and under its `model` otherwise.** This is pi's own
   `responseModel ?? model`. A missing field and a JSON `null` both fall
   back to `model`. The reader keeps the string exactly as pi recorded it,
   with no trimming. teamwire leaves out pi's `provider/` prefix on every
   key, as it did before, so a label stays a model string.

## Consequences

- A reply and the cache warming of its prompt count under one `model`
  label, the model that answered, as in pi's own totals.
- The per-model label of a pi session that holds a `responseModel` changes
  from the alias to the resolved model. Per-model history from before this
  change and from after it does not line up. A member's total is the same
  under either rule, for a session that one teamwire build reads from start
  to end.
- teamwire rewrites no old metric or event. The rule applies to readings
  taken from now on.
- A session that runs across the upgrade counts some usage twice. The
  metrics code, `tokens` in `crates/teamwire-otel/src/observe.rs`, counts
  each `result.delivering` event as what it adds to the previous event of
  the same session, per `model` key. The last event from the old build
  holds the session's usage under the alias. The first event from the new
  build holds the whole session under the resolved model, so the earlier
  tokens and money count again under the new label. This touches only a pi
  session that holds a `responseModel` and is still running when the new
  build is installed. To avoid it, install the new build while no pi member
  runs.
- OpenRouter's `auto` router is no longer an example of a `model` label in
  the skill and the reference. pi records the model that answered it as the
  reply's `responseModel`, so the label is that model.
