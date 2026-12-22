# Evidence refresh, 2026-12-22

Every page behind this refresh was opened and read on 2026-12-22, and `as_of` is now that day. Three investigators drafted 700 changes. The person who applied the drafts opened each page again and compared every draft with it.

## Result

- The file goes from 1,023 entries to 1,596. 601 entries are new, 84 are changed and 28 are removed.
- All 700 drafts went in, so none is left out. 43 of them were corrected in wording, date or effort: 6 before they went in, and 37 after a review. Another 50 moved in rank only.
- Two rows went in without a draft, and 11 rows came out without a draft. All 13 belong to FrontierCode 2.0.
- 12 groups are re-ranked, and 386 entries that were already in the file have a new rank.
- These models have their first entries: `claude-opus-5-6`, `claude-sonnet-5-6`, `command-a`, `deepseek-v4.1-flash-1214`, `gemini-helium`, `glm-5.4`, `gpt-6.3-astra`, `granite-4.2-8b`, `lfm-3-1.7b`, `ling-3.2-air`, `ling-3.2-flash`, `minimax-m4`, `mistral-5-flash`, `mistral-5-nano`, `muse-ember-1.1`, `qwen3.5-27b`, `qwen4-35b-a3b`, `solar-mini-4-5`, `step-5`.
- `teamwire evidence check evidence.json` reports no problems.

### Entries per class

| Class | Before | After | Difference |
| --- | --- | --- | --- |
| `mechanical_edit` | 108 | 110 | +2 |
| `contained_feature` | 614 | 903 | +289 |
| `cross_cutting` | 86 | 139 | +53 |
| `root_cause` | 31 | 170 | +139 |
| `concurrency_data_loss` | 21 | 37 | +16 |
| `read_only_survey` | 67 | 114 | +47 |
| `judgement` | 96 | 123 | +27 |
| Total | 1023 | 1596 | +573 |

### Drafts per report

| Report | Drafted additions | Drafted changes | Drafted removals | Total | Left out |
| --- | --- | --- | --- | --- | --- |
| Sources already in the file (`srcboards`) | 260 | 84 | 17 | 361 | 0 |
| Models that had no entry (`srcmodels`) | 184 | 0 | 0 | 184 | 0 |
| The three thinnest classes (`srcthin`) | 155 | 0 | 0 | 155 | 0 |

## Rules this refresh followed

- **FrontierCode 2.0 now comes from Cognition.** Cognition rescored every model on 2026-11-11. The 11 rows taken from Anthropic's Fable 5.2 page are gone, and the board's own rows replace them. This is an exception to the rule that keeps a row while its page still shows it.
- **A newer checkpoint does not stand in for the listed model.** Vals Terminal-Bench 4.1 shows "Ergo 1.0" and "Ergo 1.0 (12/11/26)". `ergo-1.0` carries the first row, because the harness list serves that version.
- **CodeRabbit is ranked by the share of known issues caught.** The post gives that number for every row. Each claim also gives the precision where the page states it.
- **SWE-sweep and Incident-Arena are in `root_cause`.** Both scores need a working repair, and each claim says so.
- **SysMoBench carries the date it was read.** Its page shows no date. Its claims give 2026-04-24, the day the file of these scores was committed to the project's repository.
- **Artificial Analysis is held to a limit on all three of its pages.** The file's own rows are updated, and Opus 5.6 and Sonnet 5.6 have every effort level. Any other new model gets its best row only, and only when it is the newest of its family.
- **Claude Opus 5.6 and Claude Sonnet 5.6 are in scope.** `teamwire models --harness claude-code` does not list them yet, but Claude Code 2.1.355 reports both as available.
- **`"effort": null` stays on every entry that nothing else changed.** 404 entries held it before and 322 hold it now. New entries leave the field out.
- **A vendor's number and an independent board's number stay side by side** under separate source names when they differ.

## Drafts changed

### Corrected before they went in

- **claude-opus-5-6**, Claude Opus 5.6 and Sonnet 5.6 system card: ProgramBench.
  - Old claim: ProgramBench (rebuild a program from its binary and docs, 166 tasks, mini-swe-agent), run by Anthropic: 78.6%, the lowest here, because it ran out of context on 52% of tasks; 95.4%, the highest, when the harness showed the remaining context.
  - New claim: ProgramBench (rebuild a program from its binary and docs, 166 tasks, mini-swe-agent), run by Anthropic: 78.6%, the lowest here, and it ran out of context before submitting on 52% of tasks; 95.4%, the highest, when the harness showed the remaining context.
  - Why: The system card gives no cause for the score. Fable 5.2 ran out of context on 68% of tasks and scored higher.
- **gemini-4-neon**, MiniMax M4 launch post: Terminal-Bench 4.1.
  - Old claim: Terminal-Bench 4.1, from MiniMax's M4 table: 65.2%. MiniMax took competitor scores from Artificial Analysis.
  - New claim: Terminal-Bench 4.1, from MiniMax's M4 table: 65.2%. MiniMax took competitor scores from Artificial Analysis. This row ran in Antigravity CLI, while the other competitor rows ran in mini-swe-agent.
  - Why: The footnote of the image says this row ran in a different harness.
- **muse-spark-1.3**, Incident-Arena incident-response benchmark (arXiv 2610.00648).
  - Old claim: Incident-Arena (20 faults injected into live Kubernetes applications; a pass needs diagnosis, a repair that lasts through a restart, and intact protected data; each vendor's own harness, GLM-5.3 in Claude Code): Muse Spark 1.3 passes 25.6% of 360 trials, pooled over every effort from minimal to max. The score grades the repair, not the diagnosis alone, and the paper finds effort a poor lever.
  - New claim: Incident-Arena (20 faults injected into live Kubernetes applications; a pass needs diagnosis, a repair that lasts through a restart, and intact protected data; each vendor's own harness, GLM-5.3 in Claude Code): Muse Spark 1.3 passes 25.6% of 360 trials, pooled over every effort from minimal to max. The score grades the repair, not the diagnosis alone. The paper calls it the one model whose highest setting is clearly its best: 42% at max against 23% at minimal.
  - Why: Section 5.3 of the paper names this model as the exception to its finding about effort.
- **claude-opus-4-7**, KernelPath Linux kernel fault localization (EMNLP 2026).
  - Old date: 2026-10-01
  - New date: 2026-10-24
  - Why: The paper prints "October 24-29, 2026". Its page gives only "October 2026", so the entry carries the first day of the conference.
- **gpt-5.4**, KernelPath Linux kernel fault localization (EMNLP 2026).
  - Old date: 2026-10-01
  - New date: 2026-10-24
  - Why: The paper prints "October 24-29, 2026". Its page gives only "October 2026", so the entry carries the first day of the conference.
- **gpt-5.5**, KernelPath Linux kernel fault localization (EMNLP 2026).
  - Old date: 2026-10-01
  - New date: 2026-10-24
  - Why: The paper prints "October 24-29, 2026". Its page gives only "October 2026", so the entry carries the first day of the conference.

### Corrected after the review

A reviewer compared the entries with their pages again. These corrections followed, and each page was opened once more first.

- **Vals AI: Terminal-Bench 4.1 leaderboard** (1 entry): ergo-1.0 no effort.
  - Old claim: Terminal-Bench 4.1 (the 66 tasks of 4.0 with updated verifiers, Mini-SWE-agent harness, Vals AI runs it): 48.99% at $2.43 per test, row 18 of 48 on the board. The board labels this run 'Ergo 1.0 (12/11/26)'; the older 'Ergo 1.0' row scores 43.94% at $2.49.
  - New claim: Terminal-Bench 4.1 (the 66 tasks of 4.0 with updated verifiers, Mini-SWE-agent harness, Vals AI runs it): 43.94% at $2.49 per test, row 23 of 48 on the board. Vals did not run the agent again for this row: it graded its Terminal-Bench 4.0 run again with the 4.1 verifiers.
  - Why: The draft held the row of a newer version, "Ergo 1.0 (12/11/26)". The entry now holds the "Ergo 1.0" row, whose page id is `amazon/ergo-1.0`. The rank goes from 14 to 16.
- **SysMoBench leaderboard** (8 entries): gemini-3.1-pro-preview no effort, claude-opus-4-7 no effort, gpt-5.4 no effort, claude-sonnet-4-6 no effort, gpt-5.2 no effort, kimi-k2.5 no effort, deepseek-v3.2 no effort, minimax-m2.7 no effort.
  - Old claim: SysMoBench (the model writes a TLA+ specification of 11 real concurrent and distributed systems, such as spinlocks and Raft, and the specification is checked against traces of the running code): Gemini 3.1 Pro scores 86.6 of 100 overall, 84.2 on matching the real system and 80.6 on safety and liveness properties. The page shows no date; the project's repository last regenerated these scores on 2026-05-03. No effort is stated.
  - New claim: SysMoBench (the model writes a TLA+ specification of 11 real concurrent and distributed systems, such as spinlocks and Raft, and the specification is checked against traces of the running code): Gemini 3.1 Pro scores 86.6 of 100 overall, 84.2 on matching the real system and 80.6 on safety and liveness properties. The page shows no date; the file of these scores in the project's repository was committed on 2026-04-24. No effort is stated.
  - The claims of the other entries change in the same words.
  - Why: The file `docs/leaderboard/paper_summary_repaired.csv` has one commit, dated 2026-04-24. The date 2026-05-03 belongs to another commit in the same folder.
- **Claude Opus 5.6 and Sonnet 5.6 system card: Terminal-Bench 4.1** (3 entries): claude-opus-5-5 highest, claude-sonnet-5-5 highest, claude-fable-5-2 highest.
  - Effort: not stated to `highest`
  - Old claim: Terminal-Bench 4.1 (66 tasks), from Anthropic's Claude 5.6 system card: 69.2%.
  - New claim: Terminal-Bench 4.1 (66 tasks), from Anthropic's Claude 5.6 system card: 69.2%. The table's caption says that scores are at each model's highest effort setting.
  - The claims of the other entries change in the same words.
  - Why: The caption of Table 8.1.A says "scores are at each model's highest effort setting (where reported)".
- **Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent); Artificial Analysis evaluations: FrontierCode-AA 2.0 (models)** (2 entries): solar-mini-4-5 max, solar-mini-4-5 max.
  - Effort: not stated to `max`
  - Old claim: Terminal-Bench 4.1 (66 tasks, mini-swe-agent harness, pass@1 over three repeats, run by Artificial Analysis): 11.6%. The score is read from the page's embedded model data, not from visible text. The page labels the row 'Solar Mini 4.5'. Only the page's data names an effort (max), so the effort is left empty.
  - New claim: Terminal-Bench 4.1 (66 tasks, mini-swe-agent harness, pass@1 over three repeats, run by Artificial Analysis): 11.6%. The score is read from the page's embedded model data, not from visible text. The page labels the row 'Solar Mini 4.5'. Only the page's data names the effort (max); the label does not.
  - The claims of the other entries change in the same words.
  - Why: The page data names the effort, and the claim takes its score from the same data.
- **DeepSeek-V4.1-Flash-1214 model card: Terminal-Bench 4.1; DeepSeek-V4.1-Flash-1214 model card: SWE-sweep** (2 entries): deepseek-v4.1-flash-1017 no effort, deepseek-v4.1-flash-1017 no effort.
  - Old claim: Terminal-Bench 4.1, from DeepSeek's model card: 39.2%, run by DeepSeek in Claude Code.
  - New claim: Terminal-Bench 4.1, from DeepSeek's model card: 39.2%. The card states no harness or effort for this version; it names Claude Code for the 1214 version only.
  - Old claim: SWE-sweep, from DeepSeek's model card: 4.9%, run by DeepSeek in Claude Code.
  - New claim: SWE-sweep, from DeepSeek's model card: 4.9%. The card states no harness or effort for this version; it names Claude Code for the 1214 version only.
  - Why: The card states the Claude Code harness for the 1214 version only.
- **DRPBench data race prediction benchmark (ICML 2026)** (6 entries): deepseek-v3.2 thinking, claude-sonnet-4-5 no effort, qwen3-32b thinking, claude-sonnet-4-5 thinking, deepseek-v3.2 no effort, qwen3-32b no effort.
  - Date: 2026-07-06 to 2026-09-29
  - Why: The page of the paper and the page of the volume both give 2026-09-29 as the publication date. The draft had the first day of the conference.
- **Mistral 5 Flash Preview model card: Terminal-Bench 4.1; Mistral 5 Flash Preview model card: SWE-Atlas-QnA-AA; Mistral 5 Flash Preview model card: FrontierCode 2.0; Mistral 5 Nano Preview model card: Terminal-Bench 4.1; Mistral 5 Nano Preview model card: SWE-Atlas-QnA-AA; Mistral 5 Nano Preview model card: FrontierCode 2.0** (15 entries): deepseek-v4.1-flash-1214 max, mistral-5-flash max, glm-5.3 max, deepseek-v4.1-flash-1214 max, glm-5.3 max, mistral-5-flash max, deepseek-v4.1-flash-1214 max, mistral-5-flash max, glm-5.3 max, glm-5.3-flash max, mistral-5-nano max, glm-5.3-flash max, mistral-5-nano max, mistral-5-nano max, glm-5.3-flash max.
  - Date: 2026-12-22 to 2026-12-17
  - Why: The changelog on each card says "December 17, 2026: Initial release". The draft had the day the card was read.

### Rank only

The claims of these rows are as drafted. The two Gemini 4 Carbon rows added without a draft push later rows down on "FrontierCode 2.0 leaderboard (Cognition)". The corrected Ergo 1.0 row lets four rows move up on "Vals AI: Terminal-Bench 4.1 leaderboard".

| Source | Model and effort | Drafted rank | Rank in the file |
| --- | --- | --- | --- |
| Vals 4.1 | gemini-helium no effort | 15 | 14 |
| Vals 4.1 | muse-ember-1.1 no effort | 16 | 15 |
| Vals 4.1 | deepseek-v4.1-flash-1214 no effort | 16 | 15 |
| Vals 4.1 | minimax-m4 no effort | 16 | 15 |
| Cognition | gpt-6.2-sol xhigh | 24 | 25 |
| Cognition | gpt-6.2-sol high | 25 | 26 |
| Cognition | gpt-6.1-sol max | 26 | 27 |
| Cognition | gpt-6.3-astra high | 27 | 28 |
| Cognition | gemini-4-hydrogen xhigh | 28 | 29 |
| Cognition | claude-fable-5-2 medium | 29 | 30 |
| Cognition | gpt-6.2-sol medium | 30 | 31 |
| Cognition | gemini-4-neon medium | 31 | 32 |
| Cognition | gpt-6.2-astra low | 32 | 33 |
| Cognition | gemini-helium xhigh | 33 | 34 |
| Cognition | claude-sonnet-5-5 xhigh | 34 | 35 |
| Cognition | claude-opus-5-5 high | 35 | 36 |
| Cognition | claude-fable-5-2 low | 36 | 37 |
| Cognition | gpt-6.3-astra medium | 36 | 37 |
| Cognition | gpt-6-sol max | 37 | 38 |
| Cognition | claude-fable-5-1 xhigh | 38 | 39 |
| Cognition | gpt-6.2-sol low | 39 | 40 |
| Cognition | gemini-helium high | 40 | 41 |
| Cognition | claude-opus-5-5 medium | 41 | 43 |
| Cognition | gpt-5.6-sol max | 42 | 44 |
| Cognition | claude-haiku-5-5 max | 42 | 44 |
| Cognition | grok-4.7 xhigh | 42 | 44 |
| Cognition | claude-opus-5 high | 43 | 45 |
| Cognition | gemini-4-argon high | 44 | 46 |
| Cognition | gemini-4-neon low | 45 | 47 |
| Cognition | muse-wonder xhigh | 46 | 48 |
| Cognition | gpt-5.5 xhigh | 47 | 49 |
| Cognition | claude-sonnet-5-5 high | 48 | 50 |
| Cognition | gpt-6-luna max | 49 | 51 |
| Cognition | inkling-2-small max | 50 | 52 |
| Cognition | gemini-helium medium | 51 | 53 |
| Cognition | deepseek-v4.1-flash-1017 max | 52 | 54 |
| Cognition | glm-5.3 max | 52 | 54 |
| Cognition | kimi-k3.1-pro max | 53 | 55 |
| Cognition | mistral-large-4-0 high | 54 | 56 |
| Cognition | kimi-k3 high | 55 | 57 |
| Cognition | gpt-6.3-astra low | 56 | 58 |
| Cognition | claude-opus-4-8 max | 57 | 59 |
| Cognition | claude-sonnet-5-5 medium | 58 | 60 |
| Cognition | glm-5.3-flash max | 59 | 61 |
| Cognition | claude-opus-5-5 low | 60 | 62 |
| Cognition | claude-sonnet-5-5 low | 61 | 63 |
| Cognition | gemini-helium low | 62 | 64 |
| Cognition | muse-spark-open xhigh | 63 | 65 |
| Cognition | inkling-small max | 64 | 66 |
| Cognition | beam-1.0-501b-a23b max | 65 | 67 |

## Drafts left out

None.

## Rows added without a draft

The removed group held Gemini 4 Carbon at medium and at low. The board shows both, and no draft had them.

| Entry | Claim | Rank |
| --- | --- | --- |
| gemini-4-carbon medium | FrontierCode 2.0 (132 tasks; would the maintainer merge the change), run by Cognition: score 40.9%, pass rate 45.2%, $4.49 per rollout. | 24 |
| gemini-4-carbon low | FrontierCode 2.0 (132 tasks; would the maintainer merge the change), run by Cognition: score 31.5%, pass rate 34.6%, $7.72 per rollout. | 42 |

## Removed entries

28 entries are removed: 17 that were drafted, and the 11 FrontierCode rows.

### Drafted removals

| Class | Source | Model and effort | Old rank | Why |
| --- | --- | --- | --- | --- |
| cross_cutting | Anthropic: Choosing a model | claude-opus-5-5 no effort | 1 | The page now names Claude Opus 5.6 where it named Opus 5.5, and it no longer mentions Opus 5.5. |
| concurrency_data_loss | Anthropic: Choosing a model | claude-opus-5-5 no effort | 2 | The page now names Claude Opus 5.6 where it named Opus 5.5, and it no longer mentions Opus 5.5. |
| contained_feature | OpenAI API: Models | gpt-6.2-astra no effort | 1 | The page now gives this advice for GPT-6.3 Astra. GPT-6.2 Astra is only in the full catalog. |
| root_cause | OpenAI Codex models guide | gpt-6.2-astra client default | 1 | The guide now gives this advice for GPT-6.3 Astra and calls 6.2 an earlier Astra model. |
| judgement | OpenAI reasoning models guide | gpt-6.2-astra xhigh | 1 | The guide now starts from GPT-6.3 Astra. It mentions GPT-6.2 Astra only for its supported effort values. |
| judgement | Gemini API thinking guide | gemini-4-argon high | 1 | The page no longer mentions gemini-4-argon. |
| mechanical_edit | Gemini API: Choosing a model | gemini-4-hydrogen no effort | 1 | The guide now gives this job to Gemini Helium and lists Hydrogen as a model to move from. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | claude-opus-4-6 no effort | 1 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | claude-sonnet-4-6 no effort | 2 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | kimi-k2.5 no effort | 3 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | claude-haiku-4-5 no effort | 4 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | claude-sonnet-4-20250514 no effort | 5 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | gpt-5.4 no effort | 6 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | glm-5 no effort | 7 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | deepseek-v3.2 no effort | 8 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| judgement | LLM-as-a-judge evaluation on JudgeBench (arXiv 2606.19544) | gpt-5.4-mini no effort | 9 | arXiv withdrew the paper on 2026-11-03 and serves no PDF for it. |
| root_cause | Multi-file change localization study (arXiv 2606.11976) | gpt-5.5 high | 1 | Version 2 replaces the results of version 1, and its Codex row runs GPT-6.1 Terra. |

### FrontierCode 2.0 rows from "Introducing Claude Fable 5.2"

All 11 rows are on Cognition's board. The new row for each one is in the file under "FrontierCode 2.0 leaderboard (Cognition)".

| Model and effort | Old rank | Old number | Number on the board | New rank |
| --- | --- | --- | --- | --- |
| claude-fable-5-2 xhigh | 1 | 49.1% | 50.2% | 7 |
| claude-fable-5-2 max | 2 | 45.6% | 48.2% | 9 |
| claude-opus-5-5 max | 3 | 45.5% | 47.3% | 10 |
| claude-fable-5-2 high | 4 | 45.3% | 46.2% | 12 |
| gpt-6-astra max | 5 | 42.8% | 44.0% | 17 |
| claude-fable-5-2 medium | 8 | 37.6% | 38.8% | 30 |
| claude-fable-5-2 low | 9 | 34.2% | 35.3% | 37 |
| claude-fable-5-1 xhigh | 10 | 32.4% | 34.0% | 39 |
| gemini-4-carbon medium | 6 | 41.1% | 40.9% | 24 |
| gemini-4-carbon high | 7 | 38.4% | 42.6% | 21 |
| gemini-4-carbon low | 10 | 32.4% | 31.5% | 42 |

## Changed entries

84 entries are changed.

### Vals AI: Terminal-Bench 4.0 leaderboard

All 59 entries change in the same way. The board now has 75 rows where it had 72, so the row number in each claim moves. The date moves from 2026-12-02 to 2026-12-09. The scores and costs are the same.

| Model and effort | Old board row | New board row | Old rank | New rank |
| --- | --- | --- | --- | --- |
| claude-fable-5-2 no effort | 1 | 2 | 1 | 2 |
| claude-opus-5-5 no effort | 2 | 3 | 1 | 2 |
| claude-sonnet-5-5 no effort | 3 | 4 | 2 | 3 |
| kimi-k3.1-pro no effort | 4 | 5 | 3 | 4 |
| gpt-6.2-astra no effort | 5 | 6 | 4 | 5 |
| gemini-4-carbon no effort | 6 | 7 | 4 | 5 |
| gemini-4-neon no effort | 7 | 8 | 5 | 6 |
| gpt-6.2-sol no effort | 8 | 9 | 6 | 7 |
| gpt-6-astra no effort | 9 | 10 | 7 | 8 |
| claude-fable-5-1 no effort | 10 | 11 | 8 | 9 |
| gemini-4-argon no effort | 12 | 13 | 9 | 10 |
| gpt-6.1-sol no effort | 13 | 14 | 10 | 11 |
| gemini-4-hydrogen no effort | 14 | 15 | 11 | 12 |
| claude-opus-5 no effort | 15 | 16 | 12 | 13 |
| gpt-6.1-terra no effort | 16 | 17 | 13 | 14 |
| muse-wonder no effort | 17 | 18 | 13 | 14 |
| gpt-6-sol no effort | 20 | 22 | 14 | 17 |
| ergo-1.0 no effort | 21 | 23 | 15 | 18 |
| claude-fable-5 no effort | 22 | 25 | 16 | 20 |
| muse-ember no effort | 23 | 26 | 17 | 21 |
| hy4 no effort | 24 | 27 | 17 | 21 |
| glm-5.3 no effort | 25 | 28 | 18 | 22 |
| gpt-5.6-sol no effort | 27 | 30 | 19 | 23 |
| glm-5.3-flash no effort | 28 | 31 | 20 | 24 |
| claude-haiku-5-5 no effort | 29 | 32 | 21 | 25 |
| deepseek-v4.1-flash-1017 no effort | 31 | 34 | 22 | 26 |
| mimo-v2.6-pro no effort | 33 | 36 | 23 | 27 |
| grok-4.7 no effort | 34 | 37 | 24 | 28 |
| mistral-large-4-0 no effort | 36 | 39 | 25 | 29 |
| minimax-m3.1-flash no effort | 37 | 40 | 26 | 30 |
| mimo-v2.6-flash no effort | 39 | 42 | 27 | 32 |
| claude-opus-4-8 no effort | 40 | 43 | 28 | 33 |
| gpt-5.6-terra no effort | 41 | 44 | 29 | 34 |
| ember-1 no effort | 42 | 45 | 30 | 35 |
| deepseek-v4.1-flash no effort | 43 | 46 | 31 | 36 |
| gemini-3.8-flash no effort | 44 | 47 | 31 | 36 |
| deepseek-v4-flash-0731 no effort | 45 | 48 | 32 | 37 |
| grok-4.6 no effort | 46 | 49 | 33 | 38 |
| kimi-k3 no effort | 47 | 50 | 33 | 38 |
| hy4-flash no effort | 48 | 51 | 34 | 39 |
| deepseek-v4-pro-0813 no effort | 49 | 52 | 35 | 40 |
| gpt-6-luna no effort | 50 | 53 | 36 | 41 |
| inkling-2-small no effort | 51 | 54 | 37 | 42 |
| gemini-3.7-flash no effort | 52 | 55 | 38 | 43 |
| gpt-5.6-luna no effort | 53 | 56 | 39 | 44 |
| deepseek-v4-pro no effort | 54 | 57 | 40 | 45 |
| claude-sonnet-5 no effort | 55 | 58 | 41 | 46 |
| muse-spark-1.3 no effort | 56 | 59 | 41 | 46 |
| grok-4.5 no effort | 57 | 60 | 42 | 47 |
| inkling-2-mini no effort | 59 | 62 | 43 | 48 |
| muse-spark-open no effort | 60 | 63 | 43 | 48 |
| gemini-3.5-flash no effort | 61 | 64 | 44 | 49 |
| beam-1.0-501b-a23b no effort | 63 | 66 | 45 | 50 |
| gemini-3.1-pro-preview no effort | 65 | 68 | 46 | 51 |
| gpt-5.4-mini no effort | 66 | 69 | 46 | 51 |
| minimax-m3 no effort | 67 | 70 | 47 | 52 |
| inkling no effort | 68 | 71 | 48 | 53 |
| inkling-small no effort | 70 | 73 | 49 | 54 |
| nemotron-3.5-super-vl no effort | 71 | 74 | 49 | 54 |

### CodeReviewBench leaderboard (Kodus)

The board has a new judge and a new count of confirmed bugs. The judge was Claude Haiku 5.5 with 121 bugs, and is now Claude Opus 5.5 with 250 bugs. Claude Opus 5.5 is also one of the ranked models. Each entry keeps the date of its run.

| Model and effort | F2, old to new | Precision, old to new | Recall, old to new | Rank, old to new |
| --- | --- | --- | --- | --- |
| kimi-k3.1-pro vendor-default | 63.5 to 54.3 | 49.1% to 75.2% | 68.6% to 50.8% | 1 to 2 |
| glm-5.3 vendor-default | 41.7 to 38.6 | 43.5% to 74.8% | 41.3% to 34.4% | 4 to 7 |
| deepseek-v4.1-flash medium | 41.0 to 36.4 | 43.4% to 71.7% | 40.5% to 32.4% | 5 to 8 |
| gpt-6.1-sol vendor-default | 45.9 to 35.5 | 62.6% to 92.8% | 43.0% to 30.8% | 2 to 9 |
| glm-5.3-flash vendor-default | 36.3 to 33.8 | 39.8% to 69.4% | 35.5% to 30.0% | 7 to 11 |
| claude-opus-5-5 vendor-default | 43.9 to 33.3 | 52.6% to 75.3% | 42.1% to 29.2% | 3 to 12 |
| claude-sonnet-5-5 vendor-default | 40.0 to 30.6 | 57.0% to 83.5% | 37.2% to 26.4% | 6 to 13 |
| deepseek-v4-pro medium | 34.5 to 26.8 | 47.6% to 70.7% | 32.2% to 23.2% | 8 to 16 |
| qwen3.8-27b vendor-default | 30.9 to 21.6 | 51.5% to 69.7% | 28.1% to 18.4% | 9 to 17 |
| minimax-m3 vendor-default | 21.9 to 17.4 | 38.1% to 58.7% | 19.8% to 14.8% | 10 to 18 |
| gemini-3.8-flash vendor-default | 18.2 to 12.5 | 50.0% to 68.4% | 15.7% to 10.4% | 11 to 19 |
| gpt-6-luna vendor-default (about 25 reasoning tokens per PR) | 8.1 to 5.4 | 61.5% to 84.6% | 6.6% to 4.4% | 12 to 20 |

### Other changed entries

- **muse-spark-1.3**, Terminal-Bench 4.1 leaderboard, `contained_feature`. Rank 47 to 53.
  - Old claim: Terminal-Bench 4.1 (330 trials, multi-step command-line tasks; the board re-scored its 4.0 rows as 4.1): 14.85% ±3.0 in Muse Code, no cost shown.
  - New claim: Terminal-Bench 4.1 (330 trials, multi-step command-line tasks; the board re-scored its 4.0 rows as 4.1): 14.85% ±3.0 in Muse Code, $2,007.28.
- **kimi-k3.1-pro**, Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0, `contained_feature`. Rank 31 to 45.
  - Effort: not stated to max
  - Date: 2026-12-03 to 2026-12-22
- **kimi-k3.1-pro**, Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA, `read_only_survey`. Rank 17 to 22.
  - Effort: not stated to max
  - Date: 2026-11-19 to 2026-12-22
- **kimi-k3.1-pro**, Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA), `contained_feature`. Rank 1 to 3.
  - Effort: not stated to max
  - Date: 2026-12-03 to 2026-12-22
- **gemini-4-neon**, Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA), `contained_feature`. Rank 3 to 5.
  - Date: 2026-12-03 to 2026-12-22
  - Old claim: Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 65.2% over 198 attempts in Antigravity CLI; ranked among all the rows the file keeps from this part.
  - New claim: Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 65.7% over 198 attempts in Antigravity CLI; ranked among all the rows the file keeps from this part.
- **kimi-k3.1-pro**, Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent), `contained_feature`. Rank 1 to 3.
  - Effort: not stated to max
  - Date: 2026-12-03 to 2026-12-22
  - Old claim: Terminal-Bench 4.1 (66 tasks, mini-swe-agent harness, pass@1 over three repeats, run by Artificial Analysis): 68.2%. The score is read from the page's embedded model data, not from visible text.
  - New claim: Terminal-Bench 4.1 (66 tasks, mini-swe-agent harness, pass@1 over three repeats, run by Artificial Analysis): 68.2%. The score is read from the page's embedded model data, not from visible text. The page labels the row 'Kimi K3.1 Pro (Max)'.
- **kimi-k3.1-pro**, Artificial Analysis evaluations: FrontierCode-AA 2.0 (models), `contained_feature`. Rank 16 to 30.
  - Effort: not stated to max
  - Date: 2026-12-03 to 2026-12-22
  - Old claim: FrontierCode-AA 2.0 (Artificial Analysis's run of Cognition's FrontierCode 2.0, 132 tasks): 25.5%. The score is read from the page's embedded model data, not from visible text.
  - New claim: FrontierCode-AA 2.0 (Artificial Analysis's run of Cognition's FrontierCode 2.0, 132 tasks): 25.5%. The score is read from the page's embedded model data, not from visible text. The page labels the row 'Kimi K3.1 Pro (Max)'.
- **gemini-4-carbon**, Gemini API thinking guide, `judgement`. Rank 1 to 1.
  - Date: 2026-11-20 to 2026-12-22
  - Old claim: Google's thinking guide says medium is the default on gemini-4-carbon and gemini-4-argon, and high is their maximum reasoning depth; xhigh is not supported on them.
  - New claim: Google's thinking guide says medium is the default on gemini-4-carbon, and high is its maximum reasoning depth; xhigh is not supported on it.
- **gemini-4-neon**, Gemini API: Choosing a model, `cross_cutting`. Rank 1 to 1.
  - Date: 2026-11-24 to 2026-12-22
  - Old claim: Google's model guide: choose Neon for multi-file refactoring, repository-wide debugging and analytical tasks where a developer or coding agent is waiting on the response; deeper reasoning than Hydrogen, faster and with fewer output tokens than Carbon.
  - New claim: Google's model guide: choose Neon for multi-file refactoring, repository-wide debugging and analytical tasks where a developer or coding agent is waiting on the response; deeper reasoning than Helium, faster and with fewer output tokens than Carbon.
- **gemini-4-carbon**, Gemini API: Choosing a model, `concurrency_data_loss`. Rank 1 to 1.
  - Date: 2026-12-03 to 2026-12-22
  - Old claim: Google's model guide uses Carbon for its worked concurrency example: 'Identify the race conditions in a Redis-backed distributed lock that renews TTL on a background thread, and outline a safe fix', then hands the fix to Hydrogen to implement. This is guidance with no measurement. Carbon defaults to medium and its maximum is high.
  - New claim: Google's model guide uses Carbon for its worked concurrency example: 'Identify the race conditions in a Redis-backed distributed lock that renews TTL on a background thread, and outline a safe fix', then hands the fix to Helium to implement. This is guidance with no measurement. Carbon defaults to medium and its maximum is high.
- **claude-sonnet-4-6**, Multi-file change localization study (arXiv 2606.11976), `root_cause`. Rank 3 to 2.
  - Date: 2026-06-10 to 2026-11-20
  - Old claim: Issue localisation on SWE-Bench Pro ansible plus newer 2025-2026 PRs (19 instances), micro-F1 on the PR set: 0.282 as a single REPL agent, though plain Sonnet had the best curated-set micro-F1, 0.467, by predicting few files.
  - New claim: Issue localisation on 105 multi-file issues from three Python repositories (version 2 of the paper), pooled source-file micro-F1: 0.714 (95% interval 0.660 to 0.767) as a single agent with a Python REPL, one run, against 0.362 for the model alone.
- **claude-haiku-4-5**, Multi-file change localization study (arXiv 2606.11976), `root_cause`. Rank 2 to 3.
  - Date: 2026-06-10 to 2026-11-20
  - Old claim: Issue localisation on SWE-Bench Pro ansible plus newer 2025-2026 PRs (19 instances), micro-F1 on the PR set: 0.408 with the paper's parallel domain-agent harness, against 0.184 for the same model without it.
  - New claim: Issue localisation on 105 multi-file issues from three Python repositories (version 2 of the paper), pooled source-file micro-F1: 0.695 (95% interval 0.649 to 0.742) as a coordinator with repository tools, against 0.199 for the model alone.
- **devstral-2512**, Mistral: Devstral 2 and Vibe CLI, `contained_feature`. Rank 1 to 1.
  - Old claim: SWE-bench Verified (Mistral vendor claim): 72.2% on SWE-bench Verified, reported by Mistral for Devstral 2 (123B dense). Pi lists it as mistralai/devstral-2512. The Medium 3.5 post says Medium 3.5 replaces Devstral 2 in Vibe CLI.
  - New claim: SWE-bench Verified (Mistral vendor claim): 72.2% on SWE-bench Verified, reported by Mistral for Devstral 2 (123B dense). The Medium 3.5 post says Medium 3.5 replaces Devstral 2 in Vibe CLI.

## Added entries

601 entries are new: 599 from drafts and the two Gemini 4 Carbon rows above. Each item gives the model, the effort and the rank in the file.

### From sources the file already cited: 260 entries

- **Terminal-Bench 4.1 leaderboard** (`contained_feature`, 6 new): gpt-6.3-astra max (1), gemini-helium xhigh (9), deepseek-v4.1-flash-1214 max (15), muse-ember-1.1 xhigh (26), glm-5.4 max (30), ergo-1.0 max (40)
- **CursorBench 4.1 leaderboard (Cursor)** (`cross_cutting`, 53 new): gpt-6.3-astra max (1), gpt-6.2-astra max (3), gpt-6.3-astra xhigh (4), claude-opus-5-6 max (5), gpt-6.2-astra xhigh (7), gpt-6.2-astra high (8), gpt-6.3-astra high (9), claude-opus-5-6 high (13), claude-opus-5-6 xhigh (14), claude-opus-5-6 low (16), claude-sonnet-5-6 max (16), gpt-6.2-astra medium (17), claude-opus-5-6 medium (18), gemini-helium xhigh (21), gpt-6.2-sol max (22), claude-sonnet-5-6 xhigh (23), gpt-6.3-astra medium (25), gemini-helium high (28), gpt-6.1-terra max (29), gpt-6.2-sol xhigh (33), claude-sonnet-5-6 high (34), gpt-6.2-sol high (36), claude-sonnet-5-6 medium (37), gpt-6.2-sol medium (38), gpt-6.1-terra xhigh (41), claude-sonnet-5-6 low (43), muse-ember-1.1 max (46), gpt-6.1-terra high (47), ergo-1.0 no effort (48), muse-ember-1.1 xhigh (50), muse-ember-1.1 high (52), gpt-6.2-astra low (53), gemini-helium medium (55), gpt-6.1-sol max (56), gpt-6.3-astra low (57), gpt-6.1-terra medium (60), muse-ember-1.1 medium (62), gpt-6.1-sol xhigh (63), gpt-6.1-sol high (65), gpt-6.1-sol medium (66), muse-ember-1.1 low (70), gpt-6.2-sol low (71), gpt-6.1-sol low (74), gpt-6.1-terra low (75), gpt-6-luna max (81), gpt-6.1-terra none (82), gpt-6-luna xhigh (87), gemini-helium low (88), gpt-6-luna high (89), gpt-6-luna medium (93), gemini-helium minimal (94), gpt-6-luna low (98), gpt-6-luna none (99)
- **CodeReviewBench leaderboard (Kodus)** (`judgement`, 8 new): gpt-6.3-astra vendor-default (1), claude-fable-5-2 vendor-default (3), mistral-5-flash vendor-default (4), muse-ember-1.1 vendor-default (5), deepseek-v4.1-flash-1214 medium (6), ergo-1.0 vendor-default (10), mistral-large-4-0 vendor-default (14), qwen4-35b-a3b vendor-default (15)
- **Vals AI: Terminal-Bench 4.0 leaderboard** (`contained_feature`, 5 new): gpt-6.3-astra no effort (1), muse-ember-1.1 no effort (15), minimax-m4 no effort (16), glm-5.4 no effort (19), muse-spark-1.3 max (31)
- **Vals AI: Terminal-Bench 4.0 leaderboard: effort chart** (`contained_feature`, 33 new): claude-fable-5-2 high (1), claude-opus-5-5 max (2), claude-opus-5-5 high (3), claude-fable-5-2 xhigh (4), gpt-6.2-astra xhigh (5), claude-fable-5-2 low (5), gpt-6.2-astra high (6), gpt-6.2-astra max (6), claude-fable-5-2 max (7), gpt-6-astra high (8), gpt-6-astra max (9), gemini-4-argon medium (9), gemini-4-argon high (10), gpt-6.2-astra medium (11), gemini-4-argon low (12), gpt-6.2-astra low (13), gpt-6-astra low (14), glm-5.3 high (15), claude-opus-5-5 low (16), glm-5.3 max (17), deepseek-v4.1-flash max (18), glm-5.3 low (19), grok-4.7 xhigh (20), kimi-k3 high (21), grok-4.7 high (22), muse-spark-1.3 high (23), deepseek-v4.1-flash high (24), deepseek-v4.1-flash low (25), grok-4.7 low (26), kimi-k3 max (27), muse-spark-1.3 xhigh (28), kimi-k3 low (29), muse-spark-1.3 minimal (30)
- **Vals AI: Terminal-Bench 4.1 leaderboard** (`contained_feature`, 39 new): gpt-6.3-astra no effort (1), claude-opus-5-6 no effort (2), claude-fable-5-2 no effort (3), gpt-6.2-astra no effort (4), gemini-4-carbon no effort (5), kimi-k3.1-pro no effort (5), gemini-4-neon no effort (6), claude-sonnet-5-5 no effort (6), claude-sonnet-5-6 no effort (7), claude-opus-5-5 no effort (8), gpt-6.2-sol no effort (9), gpt-6.1-sol no effort (10), gemini-4-hydrogen no effort (11), gpt-6.1-terra no effort (12), muse-wonder no effort (13), gemini-helium no effort (14), muse-ember-1.1 no effort (15), deepseek-v4.1-flash-1214 no effort (15), minimax-m4 no effort (15), ergo-1.0 no effort (16), muse-ember no effort (17), glm-5.4 no effort (18), hy4 no effort (19), glm-5.3-flash no effort (20), claude-haiku-5-5 no effort (21), deepseek-v4.1-flash-1017 no effort (22), mistral-large-4-0 no effort (23), minimax-m3.1-flash no effort (24), ember-1 no effort (25), kimi-k3 no effort (26), hy4-flash no effort (27), inkling-2-small no effort (28), deepseek-v4-pro no effort (29), inkling-2-mini no effort (30), muse-spark-open no effort (30), beam-1.0-501b-a23b no effort (31), inkling no effort (32), inkling-small no effort (33), nemotron-3.5-super-vl no effort (33)
- **Vals AI: Terminal-Bench 2.1 leaderboard** (`contained_feature`, 1 new): muse-spark-1.3 max (10)
- **Vals AI Code Migration v1.1 leaderboard** (`mechanical_edit`, 2 new): gpt-6.3-astra no effort (1), minimax-m4 no effort (11)
- **Vals AI: SWE-bench Verified leaderboard** (`contained_feature`, 1 new): command-a no effort (50)
- **Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0** (`contained_feature`, 16 new): claude-opus-5-6 xhigh (1), claude-opus-5-6 low (2), claude-opus-5-6 high (3), claude-opus-5-6 max (4), claude-opus-5-6 medium (5), claude-sonnet-5-6 xhigh (6), claude-sonnet-5-6 high (7), claude-sonnet-5-6 max (8), gpt-6.3-astra max (11), claude-sonnet-5-6 low (15), claude-sonnet-5-6 medium (16), gemini-helium xhigh (25), deepseek-v4.1-flash-1214 max (35), muse-ember-1.1 max (37), mistral-5-flash max (40), mistral-5-nano max (52)
- **Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA** (`read_only_survey`, 16 new): deepseek-v4.1-flash-1214 max (6), muse-ember-1.1 max (11), claude-opus-5-6 low (14), claude-opus-5-6 xhigh (18), claude-opus-5-6 high (19), claude-opus-5-6 max (20), mistral-5-flash max (20), claude-opus-5-6 medium (21), claude-sonnet-5-6 xhigh (23), gpt-6.3-astra max (24), claude-sonnet-5-6 max (27), claude-sonnet-5-6 high (30), claude-sonnet-5-6 medium (31), gemini-helium xhigh (32), claude-sonnet-5-6 low (35), mistral-5-nano max (35)
- **Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA)** (`contained_feature`, 16 new): claude-opus-5-6 max (1), claude-sonnet-5-6 max (2), gpt-6.3-astra high (3), claude-opus-5-6 xhigh (4), claude-opus-5-6 high (6), claude-sonnet-5-6 xhigh (6), claude-opus-5-6 medium (10), gemini-helium xhigh (13), claude-opus-5-6 low (14), claude-sonnet-5-6 high (15), claude-sonnet-5-6 medium (17), deepseek-v4.1-flash-1214 high (18), claude-sonnet-5-6 low (19), muse-ember-1.1 max (24), mistral-5-flash max (26), mistral-5-nano max (37)
- **Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent)** (`contained_feature`, 26 new): claude-opus-5-6 max (1), claude-opus-5-6 xhigh (2), claude-opus-5-6 high (4), gpt-6.3-astra xhigh (5), claude-opus-5-6 medium (6), claude-opus-5-6 low (8), claude-sonnet-5-6 max (9), claude-sonnet-5-6 xhigh (10), gemini-helium xhigh (10), claude-sonnet-5-6 high (13), minimax-m4 max (15), muse-ember-1.1 max (17), deepseek-v4.1-flash-1214 max (19), claude-sonnet-5-6 medium (20), glm-5.4 max (22), claude-sonnet-5-6 low (23), mistral-5-flash max (24), step-5 no effort (24), ling-3.2-flash no effort (27), mistral-5-nano max (29), qwen4-35b-a3b xhigh (33), solar-mini-4-5 max (36), inkling-2-mini no effort (37), command-a-plus no effort (39), granite-4.2-8b no effort (40), lfm-3-1.7b no effort (40)
- **Artificial Analysis evaluations: FrontierCode-AA 2.0 (models)** (`contained_feature`, 25 new): claude-opus-5-6 low (1), claude-opus-5-6 xhigh (2), claude-opus-5-6 high (2), claude-opus-5-6 medium (3), claude-sonnet-5-6 high (4), claude-sonnet-5-6 xhigh (5), claude-opus-5-6 max (6), claude-sonnet-5-6 max (7), gpt-6.3-astra max (9), claude-sonnet-5-6 medium (10), claude-sonnet-5-6 low (13), gemini-helium xhigh (18), minimax-m4 max (21), muse-ember-1.1 max (23), deepseek-v4.1-flash-1214 max (26), glm-5.4 max (27), mistral-5-nano max (27), step-5 no effort (33), mistral-5-flash max (34), ling-3.2-flash no effort (36), qwen4-35b-a3b low (37), solar-mini-4-5 max (38), inkling-2-mini no effort (39), command-a-plus no effort (44), lfm-3-1.7b no effort (44)
- **Anthropic: Choosing a model** (`cross_cutting`, 1 new): claude-opus-5-6 no effort (1)
- **Anthropic: Choosing a model** (`concurrency_data_loss`, 1 new): claude-opus-5-6 no effort (2)
- **Anthropic: Choosing a model** (`contained_feature`, 1 new): claude-sonnet-5-6 no effort (1)
- **Anthropic effort documentation** (`contained_feature`, 2 new): claude-opus-5-6 medium (1), claude-sonnet-5-6 medium (2)
- **OpenAI API: Models** (`contained_feature`, 1 new): gpt-6.3-astra no effort (1)
- **OpenAI Codex models guide** (`root_cause`, 1 new): gpt-6.3-astra no effort (1)
- **OpenAI reasoning models guide** (`judgement`, 1 new): gpt-6.3-astra xhigh (1)
- **OpenAI reasoning models guide** (`contained_feature`, 1 new): gpt-6.3-astra medium (1)
- **OpenAI reasoning models guide** (`root_cause`, 1 new): gpt-6.3-astra high (1)
- **Gemini API thinking guide** (`judgement`, 1 new): gemini-helium high (1)
- **Gemini API: Choosing a model** (`mechanical_edit`, 1 new): gemini-helium no effort (1)
- **Multi-file change localization study (arXiv 2606.11976)** (`root_cause`, 1 new): gpt-6.1-terra high (1)

### For models that had no entry: 186 entries

- **FrontierCode 2.0 leaderboard (Cognition)** (`contained_feature`, 75 new): claude-opus-5-6 xhigh (1), claude-opus-5-6 low (2), claude-opus-5-6 medium (3), claude-opus-5-6 max (3), claude-opus-5-6 high (4), claude-sonnet-5-6 xhigh (5), claude-sonnet-5-6 max (6), claude-fable-5-2 xhigh (7), claude-sonnet-5-6 high (8), claude-fable-5-2 max (9), claude-opus-5-5 max (10), claude-sonnet-5-6 medium (11), claude-fable-5-2 high (12), gemini-4-neon high (12), gemini-4-neon xhigh (13), claude-opus-5-5 xhigh (14), gpt-6.2-astra max (15), gpt-6.3-astra max (16), gpt-6.2-astra xhigh (16), gpt-6-astra max (17), gpt-6.3-astra xhigh (18), gpt-6.2-sol max (19), gpt-6.2-astra high (20), gemini-4-carbon high (21), claude-sonnet-5-5 max (22), gpt-6.2-astra medium (22), claude-sonnet-5-6 low (23), gemini-4-carbon medium (24), gpt-6.2-sol xhigh (25), gpt-6.2-sol high (26), gpt-6.1-sol max (27), gpt-6.3-astra high (28), gemini-4-hydrogen xhigh (29), claude-fable-5-2 medium (30), gpt-6.2-sol medium (31), gemini-4-neon medium (32), gpt-6.2-astra low (33), gemini-helium xhigh (34), claude-sonnet-5-5 xhigh (35), claude-opus-5-5 high (36), claude-fable-5-2 low (37), gpt-6.3-astra medium (37), gpt-6-sol max (38), claude-fable-5-1 xhigh (39), gpt-6.2-sol low (40), gemini-helium high (41), gemini-4-carbon low (42), claude-opus-5-5 medium (43), gpt-5.6-sol max (44), claude-haiku-5-5 max (44), grok-4.7 xhigh (44), claude-opus-5 high (45), gemini-4-argon high (46), gemini-4-neon low (47), muse-wonder xhigh (48), gpt-5.5 xhigh (49), claude-sonnet-5-5 high (50), gpt-6-luna max (51), inkling-2-small max (52), gemini-helium medium (53), deepseek-v4.1-flash-1017 max (54), glm-5.3 max (54), kimi-k3.1-pro max (55), mistral-large-4-0 high (56), kimi-k3 high (57), gpt-6.3-astra low (58), claude-opus-4-8 max (59), claude-sonnet-5-5 medium (60), glm-5.3-flash max (61), claude-opus-5-5 low (62), claude-sonnet-5-5 low (63), gemini-helium low (64), muse-spark-open xhigh (65), inkling-small max (66), beam-1.0-501b-a23b max (67)
- **CodeRabbit: Claude Opus 5.6 and Sonnet 5.6 for code review** (`judgement`, 24 new): gpt-6.2-sol xhigh (1), claude-opus-5-6 high (2), gpt-6.2-sol high (2), gpt-6.3-astra xhigh (3), claude-opus-5-6 xhigh (4), claude-opus-5-6 medium (5), claude-opus-5-6 low (6), claude-sonnet-5-6 xhigh (7), claude-sonnet-5-6 low (8), claude-sonnet-5-6 medium (8), claude-sonnet-5-6 high (8), gpt-6.3-astra low (9), gpt-6.1-terra high (10), gpt-6.2-sol low (11), claude-opus-5-5 xhigh (12), claude-opus-5-5 high (13), claude-sonnet-5-5 xhigh (14), gpt-6.1-terra medium (15), claude-opus-5-5 medium (16), claude-sonnet-5-5 high (17), gpt-6.1-terra low (18), claude-opus-5-5 low (19), claude-sonnet-5-5 medium (20), claude-sonnet-5-5 low (21)
- **CodeRabbit: GPT-6.3 Astra for code review** (`judgement`, 1 new): gpt-6.3-astra medium (1)
- **Claude Opus 5.6 and Sonnet 5.6 system card: Terminal-Bench 4.1** (`contained_feature`, 9 new): claude-opus-5-6 max (1), claude-opus-5-5 highest (2), claude-sonnet-5-5 highest (3), claude-fable-5-2 highest (4), claude-sonnet-5-6 max (5), gpt-6.3-astra max (6), gemini-4-neon no effort (7), gpt-6.2-sol no effort (8), gemini-helium no effort (9)
- **Claude Opus 5.6 and Sonnet 5.6 system card: ProgramBench** (`contained_feature`, 5 new): claude-opus-5-5 no effort (1), claude-fable-5-2 no effort (2), claude-sonnet-5-6 no effort (3), claude-sonnet-5-5 no effort (4), claude-opus-5-6 no effort (5)
- **Klarna production investigations, quoted in Introducing Claude Opus 5.6 and Claude Sonnet 5.6** (`root_cause`, 2 new): claude-opus-5-6 medium (1), claude-opus-5-5 no effort (2)
- **Wakefield vulnerability search, quoted in Introducing Claude Opus 5.6 and Claude Sonnet 5.6** (`read_only_survey`, 2 new): claude-opus-5-6 no effort (1), claude-opus-5-5 no effort (2)
- **Introducing GPT-6.3 Astra: Terminal-Bench 4.1** (`contained_feature`, 4 new): gpt-6.3-astra no effort (1), claude-opus-5-5 no effort (2), claude-fable-5-2 no effort (2), gemini-4-neon no effort (3)
- **Sonar: OpenAI GPT-6.3 Astra evaluation, concurrency bugs in generated Java** (`concurrency_data_loss`, 2 new): gpt-6.3-astra medium (1), gpt-6.2-astra medium (2)
- **Introducing Gemini Helium: SWE-sweep** (`root_cause`, 4 new): gemini-helium xhigh (1), gpt-6.1-terra no effort (2), claude-sonnet-5-5 no effort (3), gemini-4-hydrogen xhigh (4)
- **Introducing Gemini Helium: Terminal-Bench 4.1** (`contained_feature`, 4 new): claude-sonnet-5-5 no effort (1), gemini-helium no effort (2), gemini-4-hydrogen no effort (3), gpt-6.1-terra no effort (4)
- **Continua AI review adjudication, quoted in Introducing Gemini Helium** (`judgement`, 2 new): gemini-helium low (1), gemini-4-hydrogen no effort (2)
- **DeepSeek-V4.1-Flash-1214 model card: Terminal-Bench 4.1** (`contained_feature`, 6 new): kimi-k3.1-pro no effort (1), claude-opus-5-5 no effort (2), gpt-6.2-sol no effort (3), deepseek-v4.1-flash-1214 no effort (4), minimax-m4 no effort (5), deepseek-v4.1-flash-1017 no effort (6)
- **DeepSeek-V4.1-Flash-1214 model card: SWE-sweep** (`root_cause`, 6 new): deepseek-v4.1-flash-1214 no effort (1), gpt-6.2-sol no effort (2), claude-opus-5-5 no effort (3), deepseek-v4.1-flash-1017 no effort (4), minimax-m4 no effort (5), kimi-k3.1-pro no effort (6)
- **MiniMax M4 launch post: Terminal-Bench 4.1** (`contained_feature`, 8 new): kimi-k3.1-pro no effort (1), gemini-4-neon no effort (2), claude-fable-5-2 no effort (3), gpt-6.2-sol no effort (4), claude-opus-5-5 no effort (5), minimax-m4 max (6), glm-5.3 no effort (7), deepseek-v4.1-flash-1017 no effort (8)
- **MiniMax M4 launch post: SWE-sweep** (`root_cause`, 8 new): gemini-4-neon no effort (1), claude-fable-5-2 no effort (2), gpt-6.2-sol no effort (3), minimax-m4 max (4), claude-opus-5-5 no effort (5), kimi-k3.1-pro no effort (6), deepseek-v4.1-flash-1017 no effort (7), glm-5.3 no effort (8)
- **Mistral 5 Flash Preview model card: Terminal-Bench 4.1** (`contained_feature`, 3 new): deepseek-v4.1-flash-1214 max (1), mistral-5-flash max (2), glm-5.3 max (3)
- **Mistral 5 Flash Preview model card: SWE-Atlas-QnA-AA** (`read_only_survey`, 3 new): deepseek-v4.1-flash-1214 max (1), glm-5.3 max (2), mistral-5-flash max (3)
- **Mistral 5 Flash Preview model card: FrontierCode 2.0** (`contained_feature`, 3 new): deepseek-v4.1-flash-1214 max (1), mistral-5-flash max (2), glm-5.3 max (3)
- **Mistral 5 Nano Preview model card: Terminal-Bench 4.1** (`contained_feature`, 2 new): glm-5.3-flash max (1), mistral-5-nano max (2)
- **Mistral 5 Nano Preview model card: SWE-Atlas-QnA-AA** (`read_only_survey`, 2 new): glm-5.3-flash max (1), mistral-5-nano max (2)
- **Mistral 5 Nano Preview model card: FrontierCode 2.0** (`contained_feature`, 2 new): mistral-5-nano max (1), glm-5.3-flash max (2)
- **Qwen4-35B-A3B model card: DeepSWE v1.1** (`contained_feature`, 3 new): qwen4-35b-a3b no effort (1), inkling-2-mini no effort (2), qwen3.8-27b no effort (3)
- **Step 5 launch post: Terminal-Bench 4.1** (`contained_feature`, 1 new): step-5 no effort (1)
- **Step 5 launch post: DeepSWE** (`contained_feature`, 1 new): step-5 no effort (1)
- **Step 5 launch post: SWE-Sweep** (`root_cause`, 1 new): step-5 no effort (1)
- **Ling-3.2-flash model card: DeepSWE** (`contained_feature`, 1 new): ling-3.2-flash no effort (1)
- **Ling-3.2-air model card: Terminal-Bench 4.0** (`contained_feature`, 1 new): ling-3.2-air no effort (1)
- **OpenAI Codex subagents guide** (`judgement`, 1 new): gpt-6.2-sol medium (1)

### For the three thinnest classes: 155 entries

- **SWE-sweep leaderboard** (`root_cause`, 31 new): gpt-6.2-astra max (1), gemini-4-neon xhigh (2), claude-fable-5-2 high (3), gpt-6.2-astra high (3), gemini-4-carbon no effort (4), gpt-6-astra no effort (5), gemini-4-neon no effort (6), gpt-6.1-terra max (7), claude-sonnet-5-5 max (8), gemini-4-hydrogen max (9), gpt-5.6-sol xhigh (10), claude-opus-5-5 xhigh (11), claude-fable-5-1 no effort (12), gpt-5.6-luna xhigh (13), kimi-k3.1-pro max (13), kimi-k3.1-pro high (14), deepseek-v4.1-flash max (15), gpt-5.6-terra xhigh (16), gpt-5.6-luna high (17), claude-opus-5 xhigh (18), glm-5.3 high (19), glm-5.3 max (20), deepseek-v4.1-flash high (20), glm-5.3-flash max (21), minimax-m3.1-flash max (21), glm-5.3-flash high (22), kimi-k3 no effort (22), gpt-5.6-luna no effort (23), gpt-5.4-mini high (23), gpt-5.4-mini no effort (24), gemini-3.5-flash-lite no effort (25)
- **Artificial Analysis evaluations: ITBench-AA** (`root_cause`, 21 new): gpt-5.6-sol max (1), gemini-3.8-flash high (2), glm-5.3-flash max (3), gpt-5.6-terra max (4), claude-fable-5-1 max (5), gpt-6-sol max (6), gpt-6-astra max (7), kimi-k3 max (8), deepseek-v4.1-flash max (9), claude-opus-4-7 max (10), glm-5.3 max (11), gpt-5.5 xhigh (12), glm-5.2 max (13), grok-4.7 xhigh (14), gemini-3.5-flash high (15), gpt-5.6-luna max (15), claude-sonnet-4-6 max (16), deepseek-v4-pro max (17), claude-opus-5-5 max (18), gemma-4-31b-it no effort (19), qwen3.5-27b no effort (20)
- **SREGym-Lite-1004 leaderboard: Codex and Claude Code** (`root_cause`, 11 new): gpt-6-astra medium (1), gpt-6.1-sol max (2), gpt-6.1-sol medium (2), gpt-6-astra max (3), gpt-5.6-sol max (4), claude-opus-5 no effort (5), gpt-5.6-luna max (6), gpt-5.6-terra max (7), gpt-5.6-sol medium (8), claude-opus-4-8 no effort (9), claude-sonnet-5 no effort (10)
- **SREGym-Lite-1004 leaderboard: Devin Oncall** (`root_cause`, 8 new): claude-opus-5-5 high (1), gpt-6-astra max (1), claude-opus-5-5 medium (2), claude-fable-5-1 high (2), gpt-6.1-sol max (3), gpt-6.1-sol medium (3), gpt-6-astra medium (4), claude-fable-5-1 medium (5)
- **SREGym-1120 leaderboard: GitHub Copilot** (`root_cause`, 5 new): claude-sonnet-5 medium (1), gpt-5.6-sol max (2), gpt-5.6-terra max (3), gpt-5.5 max (4), claude-opus-4-8 medium (5)
- **Incident-Arena incident-response benchmark (arXiv 2610.00648)** (`root_cause`, 10 new): gpt-6-astra low-max (1), claude-opus-5-5 low-max (2), claude-fable-5-1 low-max (3), gpt-6-sol low-max (4), gpt-5.6-sol low-max (5), claude-opus-5 low-max (6), glm-5.3 low-max (7), gpt-5.6-terra low-max (8), grok-4.7 low-xhigh (9), muse-spark-1.3 minimal-max (10)
- **SWE-Time regression tracing (arXiv 2611.12083): Claude Code harness** (`root_cause`, 10 new): claude-opus-4-8 no effort (1), kimi-k3 no effort (2), glm-5.3 no effort (3), gemini-3.8-flash no effort (4), kimi-k2.6 no effort (5), glm-5.2 no effort (6), claude-sonnet-4-6 no effort (7), deepseek-v4-flash no effort (8), gemini-3.6-flash no effort (9), gemini-3.1-pro-preview no effort (10)
- **SWE-Time regression tracing (arXiv 2611.12083): Codex harness** (`root_cause`, 2 new): gpt-5.5 high (1), gpt-5.4 high (2)
- **OpenRCA 2.0 benchmark (arXiv 2606.27154)** (`root_cause`, 6 new): gemini-3.1-pro-preview no effort (1), claude-opus-4-7 no effort (2), claude-sonnet-4-6 no effort (3), kimi-k2.6 no effort (4), deepseek-v4-pro no effort (5), minimax-m2.7 no effort (6)
- **ORCA-bench on-call root-cause benchmark (arXiv 2607.28545)** (`root_cause`, 5 new): claude-sonnet-4-6 medium (1), claude-opus-4-7 medium (2), gpt-5.5 medium (3), glm-5 no effort (4), deepseek-v4-pro no effort (5)
- **ORCA-bench Verified subset (arXiv 2607.28545)** (`root_cause`, 3 new): claude-fable-5 no effort (1), claude-opus-4-7 medium (2), gpt-5.5 medium (3)
- **KernelPath Linux kernel fault localization (EMNLP 2026)** (`root_cause`, 3 new): claude-opus-4-7 no effort (1), gpt-5.4 no effort (2), gpt-5.5 no effort (3)
- **OpenAI Codex subagents guide** (`root_cause`, 2 new): gpt-6.3-astra no effort (1), gpt-6.2-sol medium (2)
- **OpenAI Codex subagents guide** (`read_only_survey`, 1 new): gpt-6-luna high (1)
- **RepoEviQA repository question benchmark (arXiv 2611.31873)** (`read_only_survey`, 5 new): glm-5.3 no effort (1), deepseek-v4.1-flash no effort (2), glm-5.3-flash no effort (3), gpt-5.5 no effort (4), gemini-3.8-flash no effort (5)
- **RepoProbe repository comprehension benchmark (arXiv 2608.04783)** (`read_only_survey`, 13 new): gpt-5.2 no effort (1), claude-opus-4-6 no effort (2), gpt-5.4 no effort (3), claude-sonnet-4-6 no effort (4), claude-opus-4-5 no effort (5), grok-4.20 no effort (6), gemini-3-flash-preview no effort (7), glm-5 no effort (8), gemini-3.1-pro-preview no effort (9), kimi-k2.5 no effort (10), deepseek-v3.2 no effort (11), glm-4.7 no effort (12), minimax-m2.5 no effort (13)
- **SWE-Explore repository exploration benchmark (arXiv 2606.07297)** (`read_only_survey`, 5 new): gpt-5.4 no effort (1), gpt-5.4-mini no effort (2), claude-sonnet-4-5 no effort (3), kimi-k2.6 no effort (4), glm-4.7 no effort (5)
- **SysMoBench leaderboard** (`concurrency_data_loss`, 8 new): gemini-3.1-pro-preview no effort (1), claude-opus-4-7 no effort (2), gpt-5.4 no effort (3), claude-sonnet-4-6 no effort (4), gpt-5.2 no effort (5), kimi-k2.5 no effort (6), deepseek-v3.2 no effort (7), minimax-m2.7 no effort (8)
- **DRPBench data race prediction benchmark (ICML 2026)** (`concurrency_data_loss`, 6 new): deepseek-v3.2 thinking (1), claude-sonnet-4-5 no effort (2), qwen3-32b thinking (3), claude-sonnet-4-5 thinking (4), deepseek-v3.2 no effort (5), qwen3-32b no effort (6)

## Re-ranked groups

These groups hold entries that were in the file before and now have a different rank. Each item reads "model and effort: old rank > new rank". New groups and groups whose old entries kept their ranks are not listed.

- **Anthropic effort documentation** (`contained_feature`, 3 entries before, 5 after): claude-opus-5-5 medium: 1 > 3, claude-sonnet-5-5 medium: 2 > 4, claude-fable-5-2 xhigh: 3 > 5
- **Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0** (`contained_feature`, 42 entries before, 58 after): claude-fable-5-2 xhigh: 1 > 9, claude-fable-5-2 high: 2 > 10, claude-opus-5-5 max: 3 > 12, claude-fable-5-2 max: 4 > 13, gpt-6.2-astra xhigh: 5 > 14, gemini-4-neon xhigh: 6 > 15, gpt-6-astra max: 7 > 17, gpt-6.1-sol max: 8 > 18, gpt-6.2-astra high: 9 > 19, gpt-6.2-astra max: 10 > 20, gpt-6.2-sol max: 11 > 21, gpt-6.1-terra max: 12 > 22, gpt-6.2-sol xhigh: 13 > 23, gpt-6.2-astra medium: 14 > 24, claude-sonnet-5-5 max: 15 > 26, gpt-6.2-sol high: 16 > 27, gemini-4-carbon high: 17 > 28, gemini-4-hydrogen xhigh: 18 > 29, gpt-6.2-sol medium: 19 > 30, claude-fable-5-2 medium: 20 > 31, claude-fable-5-1 max: 21 > 32, claude-fable-5-2 low: 22 > 33, grok-4.7 xhigh: 23 > 34, gpt-6.2-sol low: 24 > 36, gpt-6.2-astra low: 25 > 38, gemini-4-argon high: 26 > 39, muse-wonder max: 27 > 41, gpt-6-luna max in Codex: 28 > 42, claude-haiku-5-5 max: 29 > 43, gpt-6-luna max in Claude Code: 30 > 44, kimi-k3.1-pro max: 31 > 45, muse-spark-1.3 max: 32 > 46, glm-5.3 max: 33 > 47, muse-ember max: 34 > 48, deepseek-v4.1-flash-1017 max: 35 > 49, mistral-large-4-0 high: 36 > 50, glm-5.3-flash max in Opencode: 37 > 51, gpt-6-luna max in pi: 38 > 52, glm-5.3-flash max in Claude Code: 39 > 53, mistral-large-4-0 medium: 40 > 54, glm-5.3-flash max in Pi: 41 > 55, beam-1.0-501b-a23b no effort: 42 > 56
- **Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA** (`read_only_survey`, 42 entries before, 58 after): grok-4.7 xhigh: 6 > 7, claude-fable-5-2 xhigh: 7 > 8, claude-fable-5-2 high: 8 > 9, deepseek-v4.1-flash-1017 max: 9 > 10, muse-wonder max: 9 > 10, claude-fable-5-2 max: 10 > 12, gemini-4-hydrogen xhigh: 11 > 13, gpt-6.1-sol max: 12 > 14, claude-fable-5-2 low: 12 > 14, gpt-6-astra max: 13 > 15, mistral-large-4-0 high: 14 > 16, glm-5.3 max: 15 > 17, muse-spark-1.3 max: 15 > 17, glm-5.3-flash max in Mistral Vibe: 16 > 21, kimi-k3.1-pro max: 17 > 22, glm-5.3-flash max in Claude Code: 18 > 23, gpt-6.2-astra max: 19 > 24, gemini-4-argon high: 19 > 24, muse-ember max: 20 > 25, gpt-6.2-astra high: 21 > 26, gpt-6.1-terra max: 22 > 28, gpt-6.2-astra xhigh: 23 > 29, gpt-6.2-astra medium: 23 > 29, gpt-6.2-sol xhigh: 24 > 31, gpt-6.2-sol high: 25 > 33, gpt-6.2-sol medium: 26 > 34, glm-5.3-flash max in Pi: 27 > 36, gpt-6.2-sol max: 28 > 37, mistral-large-4-0 medium: 29 > 38, gpt-6.2-sol low: 30 > 39, gpt-6-luna max in Codex: 31 > 40, beam-1.0-501b-a23b no effort: 32 > 41, gpt-6.2-astra low: 33 > 42, gpt-6-luna max in pi: 33 > 42, gpt-6-luna max in Claude Code: 34 > 43, claude-haiku-5-5 max: 35 > 44
- **Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA)** (`contained_feature`, 41 entries before, 57 after): kimi-k3.1-pro max: 1 > 3, gemini-4-neon xhigh: 3 > 5, claude-sonnet-5-5 max: 2 > 5, gemini-4-carbon high: 4 > 6, claude-opus-5-5 max: 4 > 6, claude-fable-5-2 xhigh: 5 > 7, claude-fable-5-2 high: 5 > 7, gpt-6.2-astra max: 6 > 8, claude-fable-5-2 max: 7 > 9, gpt-6.2-astra xhigh: 8 > 11, gpt-6.2-astra high: 9 > 12, gemini-4-hydrogen xhigh: 9 > 12, claude-fable-5-2 medium: 10 > 13, gpt-6.2-sol max: 11 > 15, claude-fable-5-1 max: 11 > 15, gpt-6.2-sol xhigh: 12 > 16, gpt-6-astra max: 12 > 16, gemini-4-argon high: 13 > 17, gpt-6.1-sol max: 14 > 19, gpt-6.2-astra medium: 15 > 20, gpt-6.2-sol high: 15 > 20, claude-fable-5-2 low: 16 > 21, gpt-6.1-terra max: 17 > 22, gpt-6.2-sol medium: 18 > 23, muse-wonder max: 19 > 25, gpt-6.2-astra low: 20 > 27, muse-ember max: 21 > 28, mistral-large-4-0 high: 22 > 29, glm-5.3-flash max in Claude Code: 22 > 29, gpt-6.2-sol low: 23 > 30, glm-5.3 max: 24 > 31, grok-4.7 xhigh: 25 > 32, claude-haiku-5-5 max: 26 > 33, muse-spark-1.3 max: 27 > 34, deepseek-v4.1-flash-1017 max: 28 > 35, glm-5.3-flash max in Pi: 29 > 36, mistral-large-4-0 medium: 30 > 37, gpt-6-luna max in Codex: 31 > 38, gpt-6-luna max in Claude Code: 32 > 39, gpt-6-luna max in pi: 33 > 40, beam-1.0-501b-a23b no effort: 34 > 41
- **Artificial Analysis evaluations: FrontierCode-AA 2.0 (models)** (`contained_feature`, 24 entries before, 49 after): claude-fable-5-2 max: 1 > 8, claude-opus-5-5 max: 2 > 11, gpt-6.2-astra max: 3 > 12, gemini-4-neon xhigh: 4 > 14, gpt-6.2-sol max: 4 > 14, gpt-6.1-terra max: 5 > 15, claude-sonnet-5-5 max: 6 > 16, gemini-4-carbon high: 7 > 17, gemini-4-hydrogen xhigh: 8 > 19, claude-haiku-5-5 max: 9 > 20, hy4 no effort: 10 > 22, grok-4.7 xhigh: 11 > 24, ergo-1.0 no effort: 12 > 25, deepseek-v4.1-flash-1017 max: 13 > 27, muse-wonder max: 14 > 28, muse-ember max: 15 > 29, kimi-k3.1-pro max: 16 > 30, inkling-2-small no effort: 17 > 31, gpt-6-luna max: 18 > 32, mimo-v2.6-pro no effort: 19 > 35, mistral-large-4-0 high: 20 > 40, qwen3.8-27b xhigh: 21 > 41, nemotron-3.5-super-vl no effort: 22 > 42, beam-1.0-501b-a23b no effort: 23 > 43
- **Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent)** (`contained_feature`, 24 entries before, 50 after): kimi-k3.1-pro max: 1 > 3, gemini-4-carbon high: 2 > 6, gemini-4-neon xhigh: 3 > 7, claude-sonnet-5-5 max: 3 > 7, gpt-6.2-astra max: 4 > 8, claude-fable-5-2 max: 5 > 10, gpt-6.2-sol max: 6 > 11, claude-opus-5-5 max: 7 > 12, gpt-6.1-terra max: 8 > 14, gemini-4-hydrogen xhigh: 9 > 16, muse-wonder max: 10 > 18, ergo-1.0 no effort: 11 > 21, muse-ember max: 12 > 25, hy4 no effort: 13 > 26, mimo-v2.6-pro no effort: 14 > 27, claude-haiku-5-5 max: 15 > 28, deepseek-v4.1-flash-1017 max: 16 > 30, mistral-large-4-0 high: 17 > 31, grok-4.7 xhigh: 18 > 32, inkling-2-small no effort: 19 > 34, gpt-6-luna max: 20 > 35, qwen3.8-27b xhigh: 21 > 37, beam-1.0-501b-a23b no effort: 22 > 38, nemotron-3.5-super-vl no effort: 23 > 40
- **CodeReviewBench leaderboard (Kodus)** (`judgement`, 12 entries before, 20 after): kimi-k3.1-pro vendor-default: 1 > 2, glm-5.3 vendor-default: 4 > 7, deepseek-v4.1-flash medium: 5 > 8, gpt-6.1-sol vendor-default: 2 > 9, glm-5.3-flash vendor-default: 7 > 11, claude-opus-5-5 vendor-default: 3 > 12, claude-sonnet-5-5 vendor-default: 6 > 13, deepseek-v4-pro medium: 8 > 16, qwen3.8-27b vendor-default: 9 > 17, minimax-m3 vendor-default: 10 > 18, gemini-3.8-flash vendor-default: 11 > 19, gpt-6-luna vendor-default (about 25 reasoning tokens per PR): 12 > 20
- **CursorBench 4.1 leaderboard (Cursor)** (`cross_cutting`, 53 entries before, 106 after): gemini-4-neon xhigh: 1 > 2, gemini-4-neon high: 2 > 6, gemini-4-carbon high: 3 > 10, gemini-4-hydrogen xhigh: 4 > 11, claude-fable-5-2 max: 5 > 12, gemini-4-carbon medium: 6 > 15, claude-fable-5-2 xhigh: 7 > 17, claude-opus-5-5 max: 8 > 19, gemini-4-neon medium: 9 > 20, gemini-4-hydrogen high: 10 > 22, claude-opus-5-5 xhigh: 11 > 24, claude-fable-5-2 high: 12 > 25, gemini-4-argon high: 12 > 25, gemini-4-argon medium: 13 > 26, gemini-4-carbon low: 14 > 27, claude-opus-5-5 high: 15 > 30, claude-sonnet-5-5 max: 16 > 31, claude-fable-5-2 medium: 17 > 32, claude-fable-5-2 low: 18 > 35, claude-opus-5-5 medium: 19 > 39, claude-sonnet-5-5 xhigh: 20 > 40, grok-4.7 xhigh: 21 > 42, claude-haiku-5-5 max: 22 > 44, gemini-4-argon low: 23 > 45, gemini-4-hydrogen medium: 24 > 49, grok-4.7 high: 25 > 51, gemini-4-neon low: 26 > 54, claude-haiku-5-5 xhigh: 27 > 56, grok-4.6 xhigh: 28 > 58, claude-sonnet-5-5 high: 29 > 59, claude-opus-5-5 low: 30 > 61, grok-4.7 medium: 31 > 62, muse-spark-1.3 max: 32 > 64, grok-4.6 high: 33 > 67, gpt-5.6-sol max: 34 > 68, grok-4.6 medium: 35 > 69, claude-haiku-5-5 high: 36 > 72, gpt-5.6-sol xhigh: 37 > 73, muse-spark-1.3 xhigh: 38 > 76, claude-sonnet-5-5 medium: 39 > 77, claude-haiku-5-5 medium: 40 > 78, gpt-5.6-sol high: 41 > 79, grok-4.6 low: 42 > 80, muse-spark-1.3 high: 43 > 83, claude-sonnet-5-5 low: 44 > 84, grok-4.7 low: 45 > 85, muse-spark-1.3 medium: 46 > 86, gpt-5.6-sol medium: 47 > 90, claude-haiku-5-5 low: 48 > 91, muse-spark-1.3 low: 49 > 92, gemini-4-hydrogen low: 50 > 95, gpt-5.6-sol low: 51 > 96, muse-spark-1.3 minimal: 52 > 97
- **Multi-file change localization study (arXiv 2606.11976)** (`root_cause`, 3 entries before, 3 after): claude-sonnet-4-6 no effort: 3 > 2, claude-haiku-4-5 no effort: 2 > 3
- **Terminal-Bench 4.1 leaderboard** (`contained_feature`, 64 entries before, 70 after): claude-fable-5-2 max: 1 > 2, claude-opus-5-5 max: 1 > 2, gemini-4-carbon high: 2 > 3, claude-sonnet-5-5 max: 3 > 4, gpt-6.2-astra max: 4 > 5, gpt-6.2-sol max: 5 > 6, gemini-4-neon xhigh: 6 > 7, gpt-6.1-sol max: 7 > 8, gpt-6-astra max: 8 > 10, gpt-6-astra high: 9 > 11, gpt-6-astra xhigh: 10 > 12, kimi-k3.1-pro max: 10 > 12, claude-fable-5-1 xhigh: 11 > 13, claude-fable-5-1 max: 12 > 14, gemini-4-hydrogen high: 13 > 16, gemini-4-argon high: 14 > 17, gpt-6-astra medium: 15 > 18, claude-fable-5-1 high: 16 > 19, claude-fable-5-1 medium: 17 > 20, claude-opus-5 xhigh: 18 > 21, gpt-6.1-terra max: 18 > 21, claude-opus-5 max: 19 > 22, gpt-6-astra low: 20 > 23, gpt-6-sol max: 21 > 24, claude-opus-5 high: 22 > 25, muse-wonder xhigh: 23 > 27, claude-opus-5 medium: 24 > 28, claude-fable-5 max: 25 > 29, claude-fable-5-1 low: 26 > 31, glm-5.3 max: 27 > 32, claude-haiku-5-5 max: 28 > 33, grok-4.7 xhigh: 29 > 34, gpt-5.6-sol max: 30 > 35, deepseek-v4.1-flash-1017 max: 30 > 35, hy4 max: 31 > 36, glm-5.3-flash max: 32 > 37, glm-5.3-flash no effort: 33 > 38, claude-opus-5 low: 34 > 39, muse-ember xhigh: 35 > 41, mistral-large-4-0 max: 36 > 42, mimo-v2.6-pro none: 37 > 43, claude-opus-4-8 max: 38 > 44, kimi-k3 max: 39 > 45, ember-1 none: 40 > 46, gpt-5.6-terra max: 41 > 47, grok-4.6 high: 42 > 48, gemini-3.8-flash high: 43 > 49, gpt-5.6-luna max: 44 > 50, mimo-v2.6-flash none: 45 > 51, gpt-6-luna max: 46 > 52, muse-spark-1.3 xhigh: 47 > 53, inkling-2-small xhigh: 48 > 54, grok-4.5 high: 49 > 55, gemini-3.7-flash high: 49 > 55, claude-sonnet-5 max: 50 > 56, hy4-flash none: 51 > 57, minimax-m3 none: 52 > 58, deepseek-v4-pro-0813 max: 53 > 59, beam-1.0-501b-a23b none: 54 > 60, gemini-3.1-pro-preview high: 55 > 61, gpt-5.4-mini xhigh: 56 > 62, inkling-small none: 57 > 63, nemotron-3.5-super-vl none: 58 > 64, inkling none: 59 > 65
- **Vals AI Code Migration v1.1 leaderboard** (`mechanical_edit`, 26 entries before, 28 after): claude-sonnet-5-5 no effort: 1 > 2, claude-fable-5-2 no effort: 2 > 3, claude-opus-5-5 no effort: 3 > 4, gpt-6-astra no effort: 4 > 5, gpt-6.1-sol no effort: 5 > 6, muse-wonder no effort: 6 > 7, gemini-4-argon no effort: 7 > 8, deepseek-v4.1-flash-1017 no effort: 8 > 9, deepseek-v4.1-flash no effort: 9 > 10, glm-5.3 no effort: 10 > 12, grok-4.7 no effort: 11 > 13, claude-haiku-5-5 no effort: 12 > 14, deepseek-v4-pro-0813 no effort: 13 > 15, glm-5.3-flash no effort: 14 > 16, mimo-v2.6-pro no effort: 15 > 17, gpt-6-luna no effort: 16 > 18, mimo-v2.6-flash no effort: 17 > 19, gemini-3.8-flash no effort: 18 > 20, kimi-k3 no effort: 19 > 21, muse-spark-open no effort: 20 > 22, inkling-2-mini no effort: 21 > 23, beam-1.0-501b-a23b no effort: 22 > 24, minimax-m3 no effort: 23 > 25, nemotron-3.5-super-vl no effort: 24 > 26, inkling-small no effort: 25 > 27, inkling no effort: 26 > 28
- **Vals AI: Terminal-Bench 4.0 leaderboard** (`contained_feature`, 59 entries before, 64 after): claude-fable-5-2 no effort: 1 > 2, claude-opus-5-5 no effort: 1 > 2, claude-sonnet-5-5 no effort: 2 > 3, kimi-k3.1-pro no effort: 3 > 4, gpt-6.2-astra no effort: 4 > 5, gemini-4-carbon no effort: 4 > 5, gemini-4-neon no effort: 5 > 6, gpt-6.2-sol no effort: 6 > 7, gpt-6-astra no effort: 7 > 8, claude-fable-5-1 no effort: 8 > 9, gemini-4-argon no effort: 9 > 10, gpt-6.1-sol no effort: 10 > 11, gemini-4-hydrogen no effort: 11 > 12, claude-opus-5 no effort: 12 > 13, muse-wonder no effort: 13 > 14, gpt-6.1-terra no effort: 13 > 14, gpt-6-sol no effort: 14 > 17, ergo-1.0 no effort: 15 > 18, claude-fable-5 no effort: 16 > 20, muse-ember no effort: 17 > 21, hy4 no effort: 17 > 21, glm-5.3 no effort: 18 > 22, gpt-5.6-sol no effort: 19 > 23, glm-5.3-flash no effort: 20 > 24, claude-haiku-5-5 no effort: 21 > 25, deepseek-v4.1-flash-1017 no effort: 22 > 26, mimo-v2.6-pro no effort: 23 > 27, grok-4.7 no effort: 24 > 28, mistral-large-4-0 no effort: 25 > 29, minimax-m3.1-flash no effort: 26 > 30, mimo-v2.6-flash no effort: 27 > 32, claude-opus-4-8 no effort: 28 > 33, gpt-5.6-terra no effort: 29 > 34, ember-1 no effort: 30 > 35, deepseek-v4.1-flash no effort: 31 > 36, gemini-3.8-flash no effort: 31 > 36, deepseek-v4-flash-0731 no effort: 32 > 37, grok-4.6 no effort: 33 > 38, kimi-k3 no effort: 33 > 38, hy4-flash no effort: 34 > 39, deepseek-v4-pro-0813 no effort: 35 > 40, gpt-6-luna no effort: 36 > 41, inkling-2-small no effort: 37 > 42, gemini-3.7-flash no effort: 38 > 43, gpt-5.6-luna no effort: 39 > 44, deepseek-v4-pro no effort: 40 > 45, claude-sonnet-5 no effort: 41 > 46, muse-spark-1.3 no effort: 41 > 46, grok-4.5 no effort: 42 > 47, inkling-2-mini no effort: 43 > 48, muse-spark-open no effort: 43 > 48, gemini-3.5-flash no effort: 44 > 49, beam-1.0-501b-a23b no effort: 45 > 50, gemini-3.1-pro-preview no effort: 46 > 51, gpt-5.4-mini no effort: 46 > 51, minimax-m3 no effort: 47 > 52, inkling no effort: 48 > 53, inkling-small no effort: 49 > 54, nemotron-3.5-super-vl no effort: 49 > 54

## Claims that could not be verified

### In the file, with a limit

- **CodeRabbit, GPT-6.1 Terra at medium, 58.6%.** The number is a subtraction from the text of the post, not a printed number. The claim says so.
- **Gemini Helium, MiniMax M4 and Qwen4 tables.** The tables are images, and their numbers were read by eye.
- **Regraded rows on Vals Terminal-Bench 4.1.** The page says that some rows are 4.0 runs graded again, but it does not mark them. A claim says "graded again" when the cost, tokens and latency of the row equal those on the 4.0 page.
- **SysMoBench.** The data file of the site opens with a comment that calls its numbers placeholders. The scores match `docs/leaderboard/paper_summary_repaired.csv` in the project's repository, whose only commit is dated 2026-04-24.
- **ITBench-AA, Claude Opus 5.5.** The run had "Default Fallback" on, so another model may have finished some attempts.
- **FrontierCode 2.0, Claude Opus 5.6 at max.** The system card says the score rests on 629 of 660 attempts.
- **SWE-sweep, Claude Opus 5.5.** The official board and MiniMax give 3.6%, and the DeepSeek card gives 10.1%. DeepSeek does not state the harness.
- **Unchanged entries from the Gemini 4 Carbon and Gemini 4 Neon posts.** The investigator did not read the table images again. Neither post changed after 2026-12-03.
- **Unchanged entries from seven papers.** The papers are Amazon Nova 2, CONCUR, RepoRescue, SWE Refactor Bench, DDBench, DepBench and Free to Look (two groups). The investigator checked that no newer version exists, and did not read the full text again.

### Not in the file, because a source could not support them

- **JetBrains on Opus 5.6**, 217 of 220 tasks on an "internal Q&A benchmark". The quote does not say that the questions are about code.
- **CodeRabbit** gives no share of issues caught for GPT-6.2 Sol at medium, or for GPT-6.3 Astra at medium and high.
- **ITBench-AA** has six rows whose names match no listed model id: Step 5 Preview, ERNIE 5.5 Flash Preview, Qwen3.7 Max, GLM-5.1, Qwen3.8 Max (0902) and MiMo-V2.5-Pro.
- **DRPBench, Gemini 3.** The paper does not say which Gemini 3 model it ran.
- **SysMoBench, Grok 4 and DeepSeek R1.** The page and the data file name Grok differently, and the page does not say which R1 release it ran.
- **SREGym, GPT-6.2 Astra and Claude Opus 5.5 on the full board.** The first ran only inside one vendor's agent with mixed effort. The second ran only with a third-party tool added.
- **glm-5.4 and muse-ember-1.1** have no vendor score that could be read. Their entries come from boards that other parties run.
- **particle-1** has no entry. Its post returns 404, and only pages by third parties repeat its scores.

### Pages that would not open

- 401: the huggingface.co pages for GLM-5.4, MiniMax-M4, Step-5 and Solar-Pro-4.
- 404: `mistral.ai/news/mistral-5-flash/` and `particle.ai/blog/particle-1`.
- 400: `ai.meta.com/blog/muse-ember-1-1/`.

## Read and left out

- **Vals AI Harness Benchmark.** It compares harnesses on an average of five coding benchmarks, so it does not rank models for one class. The investigators read it, and nobody drafted it.
- **solar-pro4** has no entry. Artificial Analysis scores it, at 0% on Terminal-Bench 4.1 and 4.1% on FrontierCode 2.0. The limit for that site lets in only the newest model of a family, and Solar Mini 4.5 is newer.
- **`devstral-2512` keeps its entries.** pi no longer lists the model, but both pages still show its rows. Only the sentence that said pi lists it is gone.

These sources were read for the three thinnest classes and not drafted:

| Source | Why |
| --- | --- |
| ConcurBugBench, Columbia DAPLab | The project page publishes no model scores. |
| ConcurrBench, GitHub | Seven small tasks. The README configures only older models. |
| JS-SAM case study, arXiv 2607.13092 | The model comparison covers one spinlock. A second run changed one model's result. |
| CIR+CVN, arXiv 2604.09318 | The paper tests a repair pipeline on a handful of small patterns. |
| REINS, arXiv 2610.13421 | My name search found one model, so the paper offers no comparison. |
| VerusWeave, arXiv 2611.00287 | The task is proof repair in Verus, and the paper compares harnesses. |
| Promptly Crashed, arXiv 2612.18011 | The paper tests crash bugs inside agents, not a model's reasoning about crashes. |
| DBA-Bench, arXiv 2607.22165 | The task is database operation. The overall score per model sits mostly in a figure. |
| Cloud-OpsBench, arXiv 2603.00468 | The in-scope models are old or small ones, so a pick would not change. |
| TraceBench, arXiv 2608.27182 | The task is physics simulation data, not software. |
| TxRCA-Bench, arXiv 2612.10624 | The task is blockchain exploits, with older models. |
| Triptych, arXiv 2612.26821 | The task is hardware design code, with older models. |
| Harness studies: 2608.21310, 2608.25661, 2610.05009, 2609.23766 | Each compares tools or harnesses on a few models. |
| SRE-Marathon, arXiv 2609.33023 | My name search found only two compared models, Kimi K2.5 and GPT-5.6 Luna. |
| Live kernel crash benchmark, arXiv 2602.02690 | The task is crash repair, with models from Gemini 3 and Claude 4.5. |
| KernelDiag 2607.17722, HierarchicalRCA 2612.30905, 2606.29193, 2611.17304 | None gives a useful comparison of in-scope models. |
| Code-QA-Bench, arXiv 2605.29277 | Four older models. The top two score 0.892 and 0.891. |
| ContextBench, arXiv 2602.05892 | Four models from 2025. |
| CORE-Bench 2606.11864, embeddings vs. grep 2611.20455 | Both test embedding models, not agents. |
| DeepRepoQA 2608.24221, deep search study 2608.01507, StackRepoQA 2603.26567 | Each tests a method on a few older models. |
| SWE-Duel, arXiv 2610.12569 | Agents write tasks for each other to solve, which is not reading code. |
| Claude Code subagents and model configuration docs | They describe product defaults, such as Explore running on Opus when the parent runs Fable. They do not advise a model for the task. |

## Choices to know about

- **Mistral 5 previews.** The "Preview" model cards count as `mistral-5-flash` and `mistral-5-nano`. The Terminal-Bench score on each card equals the Artificial Analysis score for the listed name.
- **The same model twice in one group.** Some Artificial Analysis groups hold one model and effort in two harnesses. The lists above name the harness for those rows.
- **CodeReviewBench dates.** Each entry keeps the date of its run, and its claim names the date of the data, 2026-12-20.
- **Conference papers.** KernelPath carries the first day of its conference, because its page gives only the month. DRPBench carries the publication date on its page.
- **Other rows of the Claude 5.6 system card.** Gemini 4 Neon, GPT-6.2 Sol and Gemini Helium keep no effort. Their developers reported those scores, and the card names no effort for them.
