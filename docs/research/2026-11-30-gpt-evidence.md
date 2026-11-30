# Research: evidence for OpenAI's current GPT models

Written 2026-11-30. Every page below was opened and read on 2026-11-30. This
note adds to `docs/research/2026-11-24-gemini-neon-carbon-evidence.md` and
follows the rules of `docs/research/2026-11-03-model-evidence.md` for `rank`,
`published`, `effort` and `kind`. Where an older note describes an entry this
note changes, this note is the current account.

## The tier order: Astra, then Sol, then Terra, then Luna

OpenAI sells four tiers of GPT model. Each tier name is a family that gets a
new version over time, so `gpt-6.2-astra` is the newest Astra and
`gpt-6-luna` is still the newest Luna.

OpenAI's models page, <https://developers.openai.com/api/docs/models>, gives
the order in its own words for three of the four tiers:

> If you're not sure where to start, use GPT-6.2 Astra, our flagship model
> for complex reasoning and coding. Choose GPT-6.2 Sol to balance
> intelligence and cost, or GPT-6 Luna for cost-sensitive, high-volume
> workloads.

The same page describes each tier on its card:

| Tier | Newest model | OpenAI's card text | OpenAI price, input / output per 1M tokens | Effort levels on the card |
| --- | --- | --- | --- | --- |
| Astra | `gpt-6.2-astra` | "Our most capable model for your hardest projects, from start to finish." | $8 / $40 | low, medium, high, xhigh, max |
| Sol | `gpt-6.2-sol` | "Our go-to model for everyday work, from coding to powering agents at scale." | $2 / $10 | low, medium, high, xhigh, max |
| Terra | `gpt-6.1-terra` | "A fast, efficient model for visual reasoning, precise computer use, and clear, natural writing." | $1 / $5 | none, low, medium, high, xhigh, max |
| Luna | `gpt-6-luna` | "Our most efficient model for focused, high-volume tasks." | $0.10 / $0.50 | none, low, medium, high, xhigh, max |

How sure the order is:

- **Astra first and Luna last: stated.** The quote above says so in words.
- **Sol above Terra: inferred, fairly sure.** No OpenAI page ranks Sol
  against Terra in words. Three facts point the same way. Sol costs twice
  Terra's price. OpenAI's reasoning guide offers Terra as the "lower cost"
  choice after Astra ("For lower cost, consider `gpt-6.1-terra`, or
  `gpt-6-luna` for the lowest cost and latency"). On the Terminal-Bench 4.1
  board, GPT-6.1 Sol at `max` scored 60.9% and GPT-6.1 Terra at `max` 53.3%.
  Terra is pitched at writing, vision and computer use, so it may not be a
  pure step down from Sol for other work.

The measured boards agree with the order where they hold more than one tier.
On Terminal-Bench 4.1 at `max`: GPT-6.2 Astra 62.1%, GPT-6.2 Sol 61.5%,
GPT-6.1 Terra 53.3%, GPT-6 Luna 15.2%. The gap between Astra and Sol there is
0.6 points, well inside the board's ±2.3 to ±2.8 interval, at about a fifth of
Astra's cost ($0.3k against $1.4k for the run).

## What a `-pro` variant adds

OpenRouter lists a `-pro` id beside every GPT-6.x and GPT-5.6 model, such as
`openai/gpt-6.2-astra-pro`. OpenRouter's model data
(<https://openrouter.ai/api/v1/models>) describes each one the same way:

> GPT-6.2 Astra Pro is the same underlying model as GPT-6.2 Astra, served
> with `reasoning.mode` set to `pro` for higher-quality responses on complex
> tasks. **Cost note:** pro mode spends far more...

The text is cut off there in OpenRouter's own data. OpenAI's reasoning guide,
<https://developers.openai.com/api/docs/guides/reasoning>, describes the mode:

> GPT-5.6 and GPT-6 models support `standard` and `pro` reasoning modes in
> the Responses API. `standard` is the default. Set `reasoning.mode` to `pro`
> for difficult tasks that need more model work and can tolerate higher
> latency and token usage.

> Pro mode aggregates the model work performed to produce the final answer
> and bills those tokens at the selected model's standard token rates.

So a `-pro` id is the same model at the same price per token. It spends more
tokens on each answer, so each call costs more. OpenAI has no `-pro` model
page: <https://developers.openai.com/api/docs/models/gpt-6.2-astra-pro> and
the Sol one return 404. No benchmark in this note measured a `-pro` id or
`reasoning.mode` set to `pro`, so the file has no `-pro` entry.

## What each `~openai/...-latest` alias points to

OpenRouter's alias pages and its model data say only that each alias "always
redirects to the latest model in the GPT Astra family" (and so on for each
family). Neither the page nor the API names the model behind the alias. The
endpoint list for each alias (`/api/v1/models/~openai/gpt-astra-latest/endpoints`)
is empty.

The table gives the model each alias most likely points to today. The match
rests on two facts: the alias's price equals that model's price, and that
model is the newest of its family on OpenRouter's list. This is an
inference, not a statement from OpenRouter.

| Alias | OpenRouter price, input / output per 1M | Most likely target | Sure? |
| --- | --- | --- | --- |
| `~openai/gpt-astra-latest` | $8 / $40 | `openai/gpt-6.2-astra` (added 2026-11-17) | Price matches only 6.2 Astra; GPT-6 Astra is $10 / $50 on OpenRouter |
| `~openai/gpt-sol-latest` | $2 / $10 | `openai/gpt-6.2-sol` (added 2026-11-17) | Price also matches 6.1 Sol and 6 Sol; newest by date |
| `~openai/gpt-terra-latest` | $1 / $5 | `openai/gpt-6.1-terra` (added 2026-10-26) | Price matches only 6.1 Terra; 5.6 Terra is $2 / $12 |
| `~openai/gpt-luna-latest` | $0.10 / $0.50 | `openai/gpt-6-luna` (added 2026-09-22) | Price matches only 6 Luna; 5.6 Luna is $0.20 / $1.20 |
| `~openai/gpt-mini-latest` | $0.75 / $4.50 | `openai/gpt-5.4-mini` | Price matches only 5.4 Mini, the one Mini on the list |

The alias pages also say each alias is "billed at that model's current
price". A member on an alias can move to a new model, with a new price and
new behaviour, on the day OpenAI ships one, without any change in teamwire.

## OpenRouter list prices

Read from <https://openrouter.ai/api/v1/models> on 2026-11-30. The price is
OpenRouter's main listed price for the id, in US dollars per 1M tokens. For
the GPT-6.2 models, OpenRouter's endpoint data adds a higher price for
prompts over 272,000 tokens ($16 / $60 for 6.2 Astra Pro), which OpenAI's
model page also states. The "Added" column is OpenRouter's `created` date.

| Id | Input | Output | Default effort | Added |
| --- | --- | --- | --- | --- |
| `openai/gpt-6.2-astra` | $8 | $40 | medium | 2026-11-17 |
| `openai/gpt-6.2-astra-pro` | $8 | $40 | medium | 2026-11-17 |
| `openai/gpt-6.2-sol` | $2 | $10 | medium | 2026-11-17 |
| `openai/gpt-6.2-sol-pro` | $2 | $10 | medium | 2026-11-17 |
| `openai/gpt-6.1-sol` | $2 | $10 | medium | 2026-09-29 |
| `openai/gpt-6.1-sol-pro` | $2 | $10 | medium | 2026-09-29 |
| `openai/gpt-6.1-terra` | $1 | $5 | medium | 2026-10-26 |
| `openai/gpt-6.1-terra-pro` | $1 | $5 | medium | 2026-10-26 |
| `openai/gpt-6-astra` | $10 | $50 | medium | 2026-09-04 |
| `openai/gpt-6-astra-pro` | $10 | $50 | medium | 2026-09-04 |
| `openai/gpt-6-sol` | $2 | $10 | medium | 2026-09-22 |
| `openai/gpt-6-sol-pro` | $2 | $10 | medium | 2026-09-22 |
| `openai/gpt-6-luna` | $0.10 | $0.50 | medium | 2026-09-22 |
| `openai/gpt-6-luna-pro` | $0.10 | $0.50 | medium | 2026-09-22 |
| `openai/gpt-5.6-sol` | $4 | $20 | medium | 2026-07-09 |
| `openai/gpt-5.6-terra` | $2 | $12 | medium | 2026-07-09 |
| `openai/gpt-5.6-luna` | $0.20 | $1.20 | medium | 2026-07-09 |
| `~openai/gpt-astra-latest` | $8 | $40 | medium | 2026-09-11 |
| `~openai/gpt-sol-latest` | $2 | $10 | medium | 2026-09-11 |
| `~openai/gpt-terra-latest` | $1 | $5 | medium | 2026-09-11 |
| `~openai/gpt-luna-latest` | $0.10 | $0.50 | medium | 2026-09-11 |
| `~openai/gpt-mini-latest` | $0.75 | $4.50 | medium | 2026-04-27 |

OpenRouter's "Default effort" column is OpenRouter's own field. OpenAI's
pages do not state a default for GPT-6.2 Astra or Sol. OpenAI's reasoning
guide gives `medium` as the default for GPT-6.1 Sol, GPT-6 Sol and GPT-6
Luna, and its "Using GPT-6.2" guide says "Start with `medium` for a new
integration."

OpenRouter's HTML model pages show a price range across several price
levels for each id (for example $2 to $6 input for 6.2 Sol), with no label
in the page text for what each level is. The table keeps the main price from
OpenRouter's data, which matches OpenAI's own model page for every GPT-6.2
model.

GPT-6 Astra is the one unclear price. OpenRouter's page for it shows levels
from $5 / $25 up to $60 / $300, and OpenRouter's data gives $10 / $50 as the
main price. This note did not read OpenAI's own page for GPT-6 Astra, so it
cannot say which level is OpenAI's standard price.
