# Research: evidence for OpenAI's current GPT models

Written 2026-11-30. Every page below was opened and read on 2026-11-30. This
note adds to `docs/research/2026-11-24-gemini-neon-carbon-evidence.md` and
follows the rules of `docs/research/2026-11-03-model-evidence.md` for `rank`,
`published`, `effort` and `kind`. Where an older note describes an entry this
note changes, this note is the current account.

## What changed

`examples/models/evidence.json` now holds 439 entries. On 2026-11-24 it held
401. No entry was removed, and no existing claim was reworded. 32 existing
Terminal-Bench 4.1 rows changed only their `rank`, as the Terminal-Bench
section below explains.

| Change | Class | Entries |
| --- | --- | --- |
| "OpenAI API: Models", a new source | `contained_feature` 2, `mechanical_edit` 1 | 3 added |
| "OpenAI Codex models guide" | `root_cause` 1, `mechanical_edit` 1 | 2 added |
| "Terminal-Bench 4.1 leaderboard": 6.2 Astra and 6.2 Sol at `max` | `contained_feature` | 2 added |
| "Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0", a new source | `contained_feature` | 15 added |
| "Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA)", a new source | `contained_feature` | 15 added |
| "Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA": 6 Luna in pi | `read_only_survey` | 1 added |

So 401 + 38 = 439. By class: `contained_feature` 34, `mechanical_edit` 2,
`root_cause` 1, `read_only_survey` 1. No new entry is in `judgement` or
`cross_cutting`. The file's `as_of` moved to 2026-11-30. Only the entries
named here were read on 2026-11-30.

The 2026-11-03 note says a `judgement` source must "measure or advise on
judging other work: review findings and verdicts on answers". OpenAI's
pages read here give general advice on which model to start with. None of
them mentions review or judging, so none of their entries is in
`judgement`. The section "Pages and quotes that fit no class" lists the
advice the file leaves out for that reason.

## What a lead sees now

| Class | GPT-6.2 Astra | GPT-6.2 Sol |
| --- | --- | --- |
| `judgement` | Only the reasoning guide's `xhigh` for code review (entry from 2026-11-20). No review board has measured it. | Nothing new. No review board has measured it. |
| `contained_feature` | Terminal-Bench 4.1 `max` 62.1%, rank 4. AA Terminal-Bench 4.1 63.6% at `max`, 1st of the GPT rows. FrontierCode-AA 2.0 43.5% at `xhigh`, 1st of the GPT rows. OpenAI's models page: "flagship model for complex reasoning and coding" | Terminal-Bench 4.1 `max` 61.5%, rank 5, at about a fifth of Astra's cost. AA Terminal-Bench 4.1 58.1% at `max`. FrontierCode-AA 2.0 41.5% at `max`. OpenAI's models page: "go-to model for everyday work, from coding to powering agents at scale" |
| `cross_cutting` | none | none |
| `mechanical_edit` | none | Codex guide: "everyday tasks like editing code" |
| `root_cause` | Codex guide: "diagnosing a bug across services" | none |
| `read_only_survey` | SWE-Atlas-QnA-AA 55.1% at `max` (from 2026-11-20), below 6.1 Sol and 6 Astra | SWE-Atlas-QnA-AA 51.3% at `xhigh` (from 2026-11-20) |

Four findings matter for picking a seat:

- **For review, the newest measured GPT is still GPT-6.1 Sol.** It ranks 2nd
  of 13 on CodeReviewBench, and is the top GPT row there. No board has a GPT-6.2 review row.
- **6.2 Sol is close to 6.2 Astra on building code, for a quarter of the
  price.** 61.5% against 62.1% on Terminal-Bench 4.1, inside both
  intervals. 41.5% against 41.7% on FrontierCode-AA 2.0 at `max`.
- **6.2 does not beat 6.1 Sol or 6 Astra on reading code.** On
  SWE-Atlas-QnA-AA, 6.1 Sol at `max` (59.9%) and 6 Astra at `max` (59.1%)
  lead every 6.2 row.
- **GPT-6 Luna scored lower in pi than in Codex on all three parts of the
  Artificial Analysis index.** This is the one measured GPT result in pi.

## Claims this note could not verify

- **The alias targets.** No OpenRouter page or API field names the model
  behind a `~openai/...-latest` alias. The targets in the alias table come
  from matching prices and dates.
- **Sol above Terra in the tier order.** No OpenAI page says it in words.
  OpenRouter's model data does, but OpenRouter is not OpenAI.
- **What `-pro` does for GPT-6.2.** OpenRouter says a `-pro` id sets
  `reasoning.mode` to `pro`. OpenAI's reasoning guide describes pro mode for
  "GPT-5.6 and GPT-6 models" and does not name GPT-6.2. No source measured a
  `-pro` id.
- **OpenAI's default effort for GPT-6.2 Astra and Sol.** OpenAI's pages do
  not state one. OpenRouter lists `medium`.
- **OpenAI's launch posts for GPT-6.2 and GPT-6.1.** The guessed addresses
  (<https://openai.com/index/introducing-gpt-6-2/>,
  <https://openai.com/index/gpt-6-2/>,
  <https://openai.com/index/introducing-gpt-6-1/>) returned 404. This note
  found no OpenAI benchmark table for GPT-6.2, so the file has no vendor
  benchmark numbers for it.
- **GPT-6 Astra's OpenAI price.** See the price section.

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
- **Sol above Terra: stated by OpenRouter, not by OpenAI.** OpenRouter's
  model data (<https://openrouter.ai/api/v1/models>) describes
  `openai/gpt-6.1-terra` as "the mid-tier model in OpenAI's GPT-6.1 series,
  priced below GPT-6.1 Sol". It describes `openai/gpt-6-luna` as
  "positioned below GPT-6 Sol", and `openai/gpt-6.2-sol` as "positioned
  below the flagship GPT-6.2 Astra". No OpenAI page ranks Sol against Terra
  in words. Three facts from OpenAI's side point the same way. Sol costs twice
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

## Judgement and code review

No public code-review board has measured a GPT-6.2 model. On 2026-11-30 the
three boards the file already uses for `judgement` had these GPT rows:

| Board | Newest GPT rows | GPT-6.2 row? |
| --- | --- | --- |
| CodeReviewBench (Kodus), <https://www.codereviewbench.com/leaderboard> | GPT-6.1 Sol 2nd of 13 (F2 45.9), GPT-6 Luna 13th of 13 (F2 8.1) | No |
| IronBee raw review benchmark, <https://ironbee.ai/blog/the-honest-raw-llm-code-review-benchmark> (2026-10-19) | GPT-5.6 Terra, GPT-6.1 Sol, GPT-6 Luna at low, default and xhigh | No |
| Qodo, <https://www.qodo.ai/blog/which-llm-should-review-your-code/> (2026-10-12) | GPT-6 Sol, GPT-6 Astra, GPT-6 Luna | No |

Every GPT row on these boards is already in the file. So the measured
evidence for GPT on review is still GPT-6.1 Sol and older. On
CodeReviewBench, GPT-6.1 Sol is 2nd, behind only Kimi K3.1 Pro and ahead of
Opus 5.5 (43.9). On IronBee, GPT-5.6 Terra at `xhigh` (F2 48.9) is the top
GPT row, just above GPT-6.1 Sol at `xhigh` (47.5). GPT-6 Luna at its default effort
reasons very little on review (about 25 reasoning tokens a pull request, per
CodeReviewBench's footnote) and found 6.6% of the bugs. IronBee measured Luna
at `xhigh` at F2 44.2, level with GPT-6.1 Sol at its default. So Luna as a
reviewer depends on its effort being raised.

This note adds no `judgement` entry. The file already holds the reasoning
guide's advice to use `xhigh` for security and code review (entry for 6.2 Astra from 2026-11-20). The guide
still says so on 2026-11-30, and still adds "Only use when your evals show a
clear benefit that justifies the extra latency and cost."

One `root_cause` entry was added. "OpenAI Codex models guide"
(<https://learn.chatgpt.com/docs/models>) says "Choose GPT-6.2 Astra for
demanding projects, such as diagnosing a bug across services". Diagnosing a
bug is finding its cause, so the entry is in `root_cause`, rank 1 of that
source's group, which was empty. The guide says "For GPT-6.2 Astra or
GPT-6.2 Sol, start with the effort your client selects", so `effort` is
`client default`.

## Pages and quotes that fit no class

These quotes are OpenAI's general advice on which model to start with. None
names review, a kind of code change or a kind of investigation, so the file
holds no entry for them.

| Page | Quote | Why no class fits |
| --- | --- | --- |
| "Using GPT-6.2", <https://developers.openai.com/api/docs/guides/latest-model> | "Use GPT-6.2 Astra for the most demanding tasks or GPT-6.2 Sol for complex work at lower cost." "Start with `medium` for a new integration." | The page never mentions code, review or debugging. The `medium` advice is for moving an integration to 6.2. |
| OpenAI reasoning guide | "Start with `gpt-6.2-astra` for most reasoning workloads." | General reasoning advice. The guide's older `root_cause` entry quotes "complex debugging"; this line does not. |
| OpenAI Codex models guide | "For demanding work across code, apps, or research, choose GPT-6.2 Astra." | General demanding work, not changes across many files. |
| OpenAI Codex models guide | "Choose GPT-6.2 Sol for everyday coding, writing, and work across several sources." | "Several sources" means gathering information, not changing call sites across files. The guide's "editing code" line for Sol is in `mechanical_edit`. |

### OpenAI API: Models, a new source

<https://developers.openai.com/api/docs/models>. Undated, so the entries
carry 2026-11-30. The page ties no effort to its advice, so `effort` is
empty.

| Class | Model, rank | Quote |
| --- | --- | --- |
| `contained_feature` | 6.2 Astra, 1 | "our flagship model for complex reasoning and coding"; card: "Our most capable model for your hardest projects, from start to finish." |
| `contained_feature` | 6.2 Sol, 2 | "Choose GPT-6.2 Sol to balance intelligence and cost"; card: "Our go-to model for everyday work, from coding to powering agents at scale." |
| `mechanical_edit` | 6 Luna, 1 | "GPT-6 Luna for cost-sensitive, high-volume workloads"; card: "Our most efficient model for focused, high-volume tasks." |

The 2026-11-03 note maps a guide that names a model for routine,
high-volume work to `mechanical_edit`, as the Codex guide's Luna entry
already is. The page's Astra and Sol lines name coding, so they go to
`contained_feature`, ranked in the page's own order.

## Contained features and mechanical edits

### Terminal-Bench 4.1 leaderboard

<https://www.tbench.ai/>. Two rows added, both run in Codex:

| Model | Level | Score | Board's release date | Cost, as the board rounds it | Tokens |
| --- | --- | --- | --- | --- | --- |
| GPT-6.2 Astra | `max` | 62.1% ±2.3 | 2026-11-17 | $1.4k | 1.1B |
| GPT-6.2 Sol | `max` | 61.5% ±2.8 | 2026-11-17 | $0.3k | 1.1B |

Both rows sit between Sonnet 5.5 at `max` (63.94%, rank 3) and Gemini 4 Neon
at `xhigh` (61.2%). So 6.2 Astra takes rank 4 and 6.2 Sol rank 5. Every
existing Terminal-Bench 4.1 row in `contained_feature` from rank 4 down moved
down two places, from Neon (4 to 6) to GPT-5.4 Mini (34 to 36). Only the
`rank` field of those rows changed. Their claims are unchanged. The test that
checks ranks run 1 to n without gaps needs this.

The board measured only `max` for both models. The board has no `-pro` row.
GPT-6.2 Sol is the cheapest row above 60% that the file keeps: $0.3k for the
run, against $634.24 for GPT-6.1 Sol at 60.91% and $1.4k for 6.2 Astra.

### OpenAI Codex models guide

<https://learn.chatgpt.com/docs/models>. Undated, so the new entries carry
2026-11-30. The page is about ChatGPT Work and Codex, not the API. It says
"For GPT-6.2 Astra or GPT-6.2 Sol, start with the effort your client selects
and adjust it based on the task", so `effort` is `client default`.

| Class | Model, rank | Quote |
| --- | --- | --- |
| `mechanical_edit` | 6.2 Sol, 2 (shared with 6.1 Sol) | "Use GPT-6.2 Sol for everyday tasks like editing code, drafting a report, or turning project notes into a plan." |

6.2 Sol shares rank 2 in `mechanical_edit` with the 6.1 Sol entry from
2026-11-03. Luna keeps rank 1, since the guide names Luna for "focused,
high-volume tasks".

### Boards with no GPT-6.2 row on 2026-11-30

| Page | GPT rows it has |
| --- | --- |
| CursorBench 4.1, <https://cursor.com/cursorbench> | GPT-5.6 Sol only, already in the file |
| SWE-Bench Pro V2, <https://labs.scale.com/leaderboard/swe_bench_pro_public_v2> | GPT-6 Astra, GPT-5.6 Terra and Sol, already in the file |
| SWE Atlas Refactoring, <https://labs.scale.com/leaderboard/sweatlas-refactoring> | GPT-6 Astra and older, already in the file |

So the measured GPT-6.2 results for building code are Terminal-Bench 4.1
at `max` and the two Artificial Analysis parts below. The only measured
result for reading code is SWE-Atlas-QnA-AA (already in the file from
2026-11-20). On SWE-Atlas-QnA-AA, GPT-6.2 Astra and
Sol both rank below GPT-6.1 Sol and GPT-6 Astra at `max` (ranks 17 to 27
against 12 and 13).

### Artificial Analysis Coding Agent Index: two more parts, and a run in pi

<https://artificialanalysis.ai/agents/coding-agents>. The charts draw from
data embedded in the page. That data says it was materialized
2026-11-29T13:06 UTC, so every new entry carries 2026-11-29. The text a
fetch tool returns holds no chart values. The numbers below were read from
the embedded data in the page's HTML.

The index has three parts. The file already held one,
SWE-Atlas-QnA-AA, in `read_only_survey`. The 2026-11-24 note said a later
refresh could add the other two to `contained_feature`. This note adds them
for GPT rows only, as two new sources:

- "Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0". The page
  says "an attempt that fails any blocking check scores 0, and one that
  passes them all scores between 70% and 100%". 396 attempts a row.
- "Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA)". Each
  attempt passes or fails. 198 attempts a row. The page's tab and its index
  description name the part "Terminal-Bench 4.1" ("Artificial Analysis
  Coding Agent Index v2.1 incorporates 3 benchmarks: FrontierCode-AA 2.0,
  Terminal-Bench 4.1, and SWE-Atlas-QnA-AA"). Only the internal key of the
  embedded data reads `terminal-bench-v4`.

Rows kept: every GPT row run in Codex (6.2 Astra and 6.2 Sol at all five
levels, 6.1 Sol, 6.1 Terra, 6 Astra and 6 Luna at `max`), and 6 Luna at
`max` in pi. 15 rows a part. The ranks compare only these GPT rows, and each
claim says so. Other vendors' rows on the same parts are not in the file.
A rank 1 here means best of the kept GPT rows, not best on the board.

| Model | Level | FrontierCode-AA 2.0 | Terminal-Bench 4.1 (AA) | SWE-Atlas-QnA-AA (already in the file) |
| --- | --- | --- | --- | --- |
| 6.2 Astra | `max` | 41.7% | 63.6% | 55.1% |
| 6.2 Astra | `xhigh` | 43.5% | 62.1% | 53.8% |
| 6.2 Astra | `high` | 42.2% | 60.1% | 54.6% |
| 6.2 Astra | `medium` | 39.9% | 53.5% | 53.8% |
| 6.2 Astra | `low` | 26.5% | 43.9% | 36.3% |
| 6.2 Sol | `max` | 41.5% | 58.1% | 46.2% |
| 6.2 Sol | `xhigh` | 40.4% | 57.6% | 51.3% |
| 6.2 Sol | `high` | 38.3% | 53.5% | 50.5% |
| 6.2 Sol | `medium` | 36.3% | 49.5% | 50.3% |
| 6.2 Sol | `low` | 28.1% | 40.9% | 42.5% |
| 6.1 Sol | `max` | 42.5% | 54.0% | 59.9% |
| 6.1 Terra | `max` | 41.4% | 50.5% | 54.0% |
| 6 Astra | `max` | 42.6% | 57.6% | 59.1% |
| 6 Luna | `max`, Codex | 24.1% | 15.2% | 38.4% |
| 6 Luna | `max`, pi | 19.2% | 8.1% | 36.3% |

What the table shows:

- **On FrontierCode-AA 2.0, 6.2 is no better than 6.1 Sol or 6 Astra.** 6.2
  Astra at `xhigh` (43.5%) leads, but 6 Astra (42.6%), 6.1 Sol (42.5%), 6.2
  Astra `high` (42.2%), 6.2 Sol `max` (41.5%) and 6.1 Terra (41.4%) are within
  about two points. The page gives no interval.
- **On Terminal-Bench 4.1 (AA), 6.2 leads.** 6.2 Astra `max` 63.6% and `xhigh`
  62.1%, against 57.6% for 6 Astra and 54.0% for 6.1 Sol at `max`.
- **`low` costs a lot on every part.** 6.2 Astra drops from 39.9% at
  `medium` to 26.5% at `low` on FrontierCode-AA, and 6.2 Sol from 36.3% to
  28.1%.
- **`max` is not always best.** 6.2 Astra scored higher at `xhigh` than at
  `max` on FrontierCode-AA, and 6.2 Sol scored higher at `xhigh` than at
  `max` on SWE-Atlas-QnA-AA (51.3% against 46.2%). 25 of 6.2 Sol's 372
  attempts at `max` on SWE-Atlas-QnA-AA ended in a refusal, the most of
  any 6.2 Sol row in the file.
- **GPT-6 Luna in pi scored below Luna in Codex on all three parts.** The
  board ran Luna at `max` in thirteen harnesses with the same settings. In
  pi it scored 19.2%, 8.1% and 36.3%. In Codex it scored 24.1%, 15.2% and
  38.4%. This is the only measured GPT row in pi on any board read. The
  file adds the pi row to `read_only_survey` as well, at rank 27, level
  with 6.2 Astra at `low` (36.3%), so no existing rank moved.

## Pages opened and not used

| Page | Why not used |
| --- | --- |
| OpenRouter's HTML pages for each GPT id and alias | They show a price range with no labels and no alias target. The API data at <https://openrouter.ai/api/v1/models> gave the same facts in labelled fields. |
| <https://developers.openai.com/api/docs/models/gpt-6.2-astra> and `/gpt-6.2-sol` | Read for prices, context and the long-prompt surcharge, which the price section uses. They give no advice by task, so no entry. |
| OpenAI `-pro` model pages and the three guessed launch-post addresses | 404 |
| CursorBench 4.1, SWE-Bench Pro V2, SWE Atlas Refactoring, CodeReviewBench, IronBee, Qodo | No GPT-6.2 row on 2026-11-30 |

## Gaps

- **No GPT-6.2 code-review result.** The only `judgement` entry for 6.2 is
  the reasoning guide's `xhigh` advice from 2026-11-20.
- **No `-pro` result on any board.**
- **Only one GPT row run in pi**, GPT-6 Luna on the Artificial Analysis
  index. No board ran GPT-6.2 in pi.
- **GPT-6.1 Terra below `max`** appears on no board read here.
