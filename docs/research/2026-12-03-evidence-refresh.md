# Research: evidence refresh of stale boards, missing models and thin classes

Written 2026-12-03. Every page below was opened and read on 2026-12-03. This
note follows the rules of `docs/research/2026-11-03-model-evidence.md` for
`rank`, `published`, `effort` and `kind`, and copies the layout of
`docs/research/2026-11-30-gpt-evidence.md`. Where an older note describes an
entry this note changes, this note is the current account.

The new entries began as drafts from three investigators of the team that ran
this refresh. One report re-read the boards the file already cites and drafted
their new rows (the srcboards report). One drafted new sources for in-scope
models that had no entry (the srcmodels report). One drafted new sources for
the three classes with the fewest entries: `concurrency_data_loss`,
`root_cause` and `mechanical_edit` (the srcthin report). The reports live
outside this repository. So this note lists every draft itself, by report and
by number. A draft's number is its position in its report's JSON block,
counted from 0.

A draft is a claim from another agent, not evidence. Every page a draft cites
was opened again before its entry went in, and every number, name and date
was checked against that page.

A reviewer then opened every page again and reported seven findings. The
section "Changes after review" lists what changed in answer, on the same day.
Every count in this note is the count after those changes.

## What changed

`examples/models/evidence.json` now holds 1023 entries. Before this refresh it held 439. The refresh added 586 entries and removed 2. It changed 35 existing entries: it reworded two OpenAI Codex guide entries and 30 Artificial Analysis entries, and gave three entries the id pi lists. So 439 + 586 − 2 = 1023. Of the 586 added entries, 389 came from the three reports' drafts and 197 are board rows that the review found missing.

| Report | Drafts | Applied as drafted | Changed before they went in | Left out |
| --- | --- | --- | --- | --- |
| srcboards: new rows on boards the file cites, and changes to old entries | 164 | 144 | 20 | 0 |
| srcmodels: new sources for in-scope models with no entry | 133 | 91 | 32 | 10 |
| srcthin: new sources for the three thin classes | 105 | 77 | 28 | 0 |

The srcboards report's 164 drafts are 161 new rows, two changes to old entries and one removal. One more old entry was removed by a lead decision that no draft carried. The section "Every draft and what happened to it" lists each draft.

| Class | Before | After | Change |
| --- | --- | --- | --- |
| `concurrency_data_loss` | 6 | 21 | +15 |
| `contained_feature` | 201 | 614 | +413 |
| `cross_cutting` | 82 | 86 | +4 |
| `judgement` | 66 | 96 | +30 |
| `mechanical_edit` | 18 | 108 | +90 |
| `read_only_survey` | 55 | 67 | +12 |
| `root_cause` | 11 | 31 | +20 |
| total | 439 | 1023 | +584 |

The two removed entries were both in `judgement`. The 32 added `judgement` entries are IronBee and Qodo review rows, so the class gains 30 net.

A draft counts as changed when its entry in the file differs from the draft in model id, effort, url or claim. Rank is not counted, because the review re-ranked six groups.

The file's `as_of` moved from 2026-11-30 to 2026-12-03. Only the entries named in this note were read on 2026-12-03. Every other entry keeps the reading date its own note gives.

10 (source, model, effort, class) keys appear more than once. Each repeat is the same model in a different harness on one board, and each claim names its harness. The lead ruled on 2026-12-03 that such rows stay. The file held three repeated keys before this refresh, each twice.

| Source | Model | Effort | Class | Entries | Harnesses the claims name |
| --- | --- | --- | --- | --- | --- |
| Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `glm-5.3-flash` | `max` | `contained_feature` | 3 | Claude Code, Opencode, Pi |
| Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `gpt-6-luna` | `max` | `contained_feature` | 3 | Codex, Claude Code, pi |
| Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `glm-5.3-flash` | `max` | `read_only_survey` | 3 | Claude Code, Mistral Vibe, Pi |
| Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `gpt-6-luna` | `max` | `read_only_survey` | 3 | Codex, Claude Code, pi |
| Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `glm-5.3-flash` | `max` | `contained_feature` | 2 | Claude Code, Pi |
| Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `gpt-6-luna` | `max` | `contained_feature` | 3 | Codex, Claude Code, pi |
| Vals AI: SWE-bench Verified leaderboard | `claude-opus-4-8` | none stated | `contained_feature` | 2 | Mini-SWE-agent, Claude Code |
| Vals AI: SWE-bench Verified leaderboard | `gpt-5.5` | none stated | `contained_feature` | 3 | Mini-SWE-agent, Codex, Factory |
| Vals AI: Terminal-Bench 2.1 leaderboard | `claude-opus-4-8` | none stated | `contained_feature` | 2 | Terminus 2, Claude Code |
| Vals AI: Terminal-Bench 2.1 leaderboard | `gpt-5.5` | none stated | `contained_feature` | 3 | Terminus 2, Codex, Factory |

## Decisions this refresh followed

The user and the team lead made these decisions on 2026-12-03, before the
entries went in.

- **Scope.** A model is in scope when `teamwire models --harness pi` or
  `--harness claude-code` lists it. Older models that pi lists stay in scope,
  so the Aider and SWE-bench Verified drafts for GPT-4o, GPT-4.1 and o3 went
  in.
- **Model ids.** Each entry uses the id form the file already uses for that
  model family. Where the file had no form, the entry uses pi's id without
  its `openrouter/<vendor>/` prefix: `gemini-3.1-pro-preview`,
  `gemini-3-flash-preview` and `beam-1.0-501b-a23b`. After review, the lead
  had two ids renamed to the ids pi lists, because the old ids reached no
  harness: `mistral-large-4` became `mistral-large-4-0`, and
  `qwen3-coder-480b-a35b` became `qwen3-coder`.
- **A group holds every in-scope row its page shows (lead, after review).**
  A group of the board's rows is ranked 1..n across every row a harness
  reaches, with ties shared. A group may not keep only the drafted rows.
- **A paper's numbers come from the version its url serves today (lead,
  after review).** Each claim names the version.
- **A key may repeat (lead, after review)** when each row is the same model
  in a different harness and its claim names the harness.
- **Migration sources go in `mechanical_edit`.** Vals AI Code Migration v1.1,
  ScarfBench and SWE Refactor Bench each port or refactor a whole program or
  repository. The file already files the HAProxy C-to-Rust migration case
  study in `mechanical_edit`, so these three follow it.
- **RCAtlas goes in `root_cause`.** RCAtlas is the benchmark of the paper
  "Free to Look, Free to Reason" (arXiv 2610.35767). Its agents find the
  faulty service from telemetry, not from code. Each RCAtlas claim says so, and says the fit
  with `root_cause` is partial.
- **The two Artificial Analysis parts hold every vendor's rows.**
  "Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0" and
  "... Terminal-Bench 4.1 (AA)" held only GPT rows before. Each group is now
  ranked across all vendors. The 30 old claims that said "ranked among the
  GPT rows the file keeps from this part" now say "ranked among all the rows
  the file keeps from this part". The section "Existing entries reworded"
  lists each one.
- **`judgement` holds only sources that measure or advise on judging other
  work.** The OpenAI Codex guide no longer mentions review or judging, so its
  two `judgement` entries left the file.
- **A stand-in is not the model.** Vals AI's rows for "Qwen 3.8 Max" do not
  stand in for `qwen3.8-2.4t-a95b`. The Qwen3.8-Flash-Next card does not stand
  in for `qwen3.8-flash`. Those drafts stayed out. The Qwen3.8-2.4T-A95B
  Hugging Face card names the listed checkpoint itself, so its drafts went in.
- **A vendor's number and an independent board's number both stay.** Each
  sits under its own source, as the srcmodels report drafted them.
- **An effort the page does not state stays empty.** No entry guesses an
  effort. An effort that only a hidden data field gives, or that the page
  states for another model, counts as not stated.
- **A row a board no longer shows leaves the file.** The srcboards report
  found no old benchmark row missing from its board, so no benchmark entry
  left for that reason. The two removed entries quote the OpenAI Codex guide,
  whose words changed.

## What a lead sees now

`cargo run -q --locked -p teamwire-cli -- models --harness pi --for
judgement` now lists 95 entries for models pi reaches, from IronBee, Qodo,
CodeReviewBench, JudgeBench and the vendor guides. The same command with
`--for concurrency_data_loss` lists 21 entries pi reaches. Before this refresh
the file held 6 `concurrency_data_loss` entries. The new ones come from
Spaghetti Bench, the DDBench study and the Gemini model guide.

Every entry this refresh added or changed now names a model that pi or
Claude Code reaches. The review round renamed the two ids that did not
match, and the section "Changes after review" lists each renamed entry.
Twelve older entries still name a model no harness reaches, such as
`claude-opus-4-20250514` and `deepseek-v3.2-exp` on the Aider board. This
refresh did not add or change any of them.

## Claims this note could not verify

- **Three side facts in srcmodels drafts.** Draft 21 said "NVIDIA reports
  70.7 on its Hugging Face card". Draft 51 said Vals AI measures ProgramBench
  at 0.00% for Kimi K2.7 Code. Draft 115 said MiniMax M2.7 "reached
  OpenRouter on 2026-03-18". None of the pages for these facts was opened, so
  each sentence was cut from its claim. The main number of each claim is
  checked.
- **Which reasoning mode Mistral ran on FrontierCode 2.0.** The Mistral Large
  4 launch post's mode table marks High as the default. The chart itself
  names no mode, so the entry's effort is empty.
- **Board rows whose model is unclear.** The review added every in-scope row
  of six boards. Some rows stayed out because their name does not fix one
  listed model: "Muse Spark 1.3 Max" (a model, or Muse Spark 1.3 at max
  effort; its Vals link names its own page, `meta_muse_spark_1_3_max`), "Mistral Large 4 Preview", "Gemini 3
  Pro (11/25)", "Gemini 2.5 Pro", "Hy4 Preview" and "Wonder Full". The section
  "Changes after review" lists every row left out of each board.
- **Names matched through OpenRouter's display name.** OpenRouter names
  `mistralai/mistral-large-2512` "Mistral Large 3 2512", `cohere/command-a-plus`
  "Command A+", `mistralai/devstral-2512` "Devstral 2 2512" and
  `google/gemini-3-flash-preview` "Gemini 3 Flash Preview". The Vals rows
  "Mistral Large 3", "Command A+", "Devstral 2" and "Gemini 3 Flash (12/25)"
  use those ids. No Vals page names the id itself.
- **Two equal scores on FrontierCode-AA 2.0.** On the Artificial Analysis
  evaluation page, Gemini 4 Neon scores 44.41% and GPT-6.2 Sol 44.38%. The
  claims give one decimal, 44.4% for both, so the two share a rank.
- **Qwen 3 Coder 480B on Spaghetti Bench.** The blog's table gives 18.2% on
  the Kafka bugs without Fray. The leaderboard's data file gives 16.4%
  (`pass1_rate` 16.36 for "Qwen 3 Coder", `without_fray`). The entry, now
  `qwen3-coder`, keeps the blog's 18.2%. Both numbers give rank 4 of 5.
- **The Qwen3.8-2.4T-A95B card's own column.** The card labels its column
  "Qwen3.8-Max". The card is the checkpoint's own page, so the entries use
  `qwen3.8-2.4t-a95b`. Each of the three claims about the Qwen model says the
  column is labelled Qwen3.8-Max. No independent page confirms that the card's numbers come
  from the open checkpoint rather than the hosted model.
- **Vendor charts and tables.** Every entry from a model card or launch post
  is the vendor's own run. No independent page repeats those runs. The file
  marks each such entry with `kind` set to `vendor`.

## Entries removed

| Source | Class | Model | Effort | Old claim | Why |
| --- | --- | --- | --- | --- | --- |
| OpenAI Codex models guide | `judgement` | `gpt-6-astra` | `low` | OpenAI describes Astra as its model with stronger judgment, says to start it at Light (low) and raise effort for tasks that need more checking. | srcboards draft 163: 'stronger judgment' is no longer on the page; its 'start with Light' advice is, but that advice fits no class |
| OpenAI Codex models guide | `judgement` | `gpt-6.1-sol` | `medium` | OpenAI describes 6.1 Sol as near-Astra performance at lower cost, starting from the client's default effort. | lead decision: the page no longer mentions review or judging; its words ('Performance close to GPT-6 Astra for complex work at a lower cost. Consider it for repeated, long-running work across code, apps, and documents.') fit no other class |

The OpenAI Codex guide's page is <https://learn.chatgpt.com/docs/models>. Its words for 6.1 Sol now read "Performance close to GPT-6 Astra for complex work at a lower cost. Consider it for repeated, long-running work across code, apps, and documents." That sentence is general advice and fits no class, as the 2026-11-30 note found for OpenAI's other general advice.

## Existing entries reworded

### OpenAI Codex models guide, `mechanical_edit`

| Model | Effort, old → new | Old claim | New claim | Why |
| --- | --- | --- | --- | --- |
| `gpt-6-luna` | `high` → `high` | OpenAI names Luna for clear, repeatable, high-volume tasks such as transformation and focused coding; its guide says 'Start with High for Luna', and its Power presets include one named Luna High. | OpenAI's Codex guide calls Luna its 'most efficient model for focused, high-volume tasks, including summarization, extraction, and focused coding', and says to choose it 'for specific, high-volume tasks when you know what a good result looks like, such as extraction, classification, transformation, and structured summaries'. Its effort advice reads 'For Luna, start with High.' | srcboards draft 161 changed before it went in: the page still says 'For Luna, start with High.', so effort stays high; the 'Luna High' preset is no longer on the page |
| `gpt-6.1-sol` | `low` → `low` | OpenAI says Low effort in the Codex CLI suits quick, well-scoped tasks; Sol defaults to medium. | OpenAI says Light in the apps, or Low in the Codex CLI, suits quick, well-scoped tasks. | srcboards draft 162 applied |

The srcboards report drafted GPT-6 Luna's entry (draft 161) with effort `client default` and a sentence saying to start with the default. The page still says "For Luna, start with High.", so the entry keeps `high` and quotes that sentence.

### Artificial Analysis Coding Agent Index, the GPT rows

Each claim changed one phrase: "ranked among the GPT rows the file keeps from this part" became "ranked among all the rows the file keeps from this part". The rest of each claim is unchanged. The table gives each old and new claim in full.

| Part | Model | Effort | Old claim | New claim |
| --- | --- | --- | --- | --- |
| FrontierCode-AA 2.0 | `gpt-6.2-astra` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.7% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.7% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-sol` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.5% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.5% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-sol` | `xhigh` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 40.4% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 40.4% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-astra` | `low` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 26.5% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 26.5% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-astra` | `high` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.2% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.2% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-astra` | `medium` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 39.9% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 39.9% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6-astra` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.6% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.6% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-astra` | `xhigh` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 43.5% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 43.5% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.1-sol` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.5% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 42.5% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.1-terra` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.4% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 41.4% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-sol` | `low` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 28.1% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 28.1% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-sol` | `high` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 38.3% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 38.3% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6-luna` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 19.2% over 396 attempts in pi, the harness a teamwire member uses; ranked among the GPT rows the file keeps from this part. The same model at max scored higher in Codex on this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 19.2% over 396 attempts in pi, the harness a teamwire member uses; ranked among all the rows the file keeps from this part. The same model at max scored higher in Codex on this part. |
| FrontierCode-AA 2.0 | `gpt-6.2-sol` | `medium` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 36.3% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 36.3% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| FrontierCode-AA 2.0 | `gpt-6-luna` | `max` | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 24.1% over 396 attempts in Codex; ranked among the GPT rows the file keeps from this part. | FrontierCode-AA 2.0 (Cognition's FrontierCode 2.0 tasks run by Artificial Analysis; an attempt scores 0 if it fails any blocking check, else 70% to 100%): mean reward 24.1% over 396 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-astra` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 63.6% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 63.6% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-sol` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 58.1% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 58.1% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-sol` | `xhigh` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 57.6% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 57.6% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-astra` | `low` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 43.9% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 43.9% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-astra` | `high` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 60.1% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 60.1% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-astra` | `medium` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 53.5% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 53.5% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6-astra` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 57.6% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 57.6% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-astra` | `xhigh` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 62.1% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 62.1% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.1-sol` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 54.0% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 54.0% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.1-terra` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 50.5% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 50.5% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-sol` | `low` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 40.9% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 40.9% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-sol` | `high` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 53.5% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 53.5% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6-luna` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 8.1% over 198 attempts in pi, the harness a teamwire member uses; ranked among the GPT rows the file keeps from this part. The same model at max scored higher in Codex on this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 8.1% over 198 attempts in pi, the harness a teamwire member uses; ranked among all the rows the file keeps from this part. The same model at max scored higher in Codex on this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6.2-sol` | `medium` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 49.5% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 49.5% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |
| Terminal-Bench 4.1 (AA) | `gpt-6-luna` | `max` | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 15.2% over 198 attempts in Codex; ranked among the GPT rows the file keeps from this part. | Terminal-Bench 4.1 as Artificial Analysis runs it (each attempt passes or fails): mean reward 15.2% over 198 attempts in Codex; ranked among all the rows the file keeps from this part. |

### Three existing entries with a new model id

These entries kept their claims. Each model id changed to the id pi lists. The section "Changes after review" gives the reason.

| Source | Class | Effort | Old id | New id |
| --- | --- | --- | --- | --- |
| SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | none stated | `qwen3-coder-480b-a35b` | `qwen3-coder` |
| Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `high` | `mistral-large-4` | `mistral-large-4-0` |
| IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `no reasoning` | `mistral-large-4` | `mistral-large-4-0` |

## Groups re-ranked

A group is the entries of one source in one class. Ranks are dense: tied scores share a rank, and the next score takes the next number. Each table lists the old entries whose rank moved. New entries take the rank their score gives.

### Aider polyglot leaderboard, `mechanical_edit`

The group now holds 23 entries. 8 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-5` | `low` | 3 | 4 |
| `deepseek-v3.2-exp` | `reasoner (thinking mode)` | 4 | 6 |
| `claude-opus-4-20250514` | `32k thinking tokens` | 5 | 7 |
| `claude-opus-4-20250514` | `no thinking` | 6 | 9 |
| `deepseek-v3.2-exp` | `chat (no thinking)` | 7 | 10 |
| `claude-sonnet-4-20250514` | `32k thinking tokens` | 8 | 11 |
| `claude-sonnet-4-20250514` | `no thinking` | 9 | 12 |
| `qwen3-32b` | none stated | 10 | 15 |

### Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0, `contained_feature`

The group now holds 42 entries. 15 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-6.2-astra` | `max` | 5 | 10 |
| `gpt-6.2-sol` | `max` | 6 | 11 |
| `gpt-6.2-sol` | `xhigh` | 8 | 13 |
| `gpt-6.2-astra` | `low` | 13 | 25 |
| `gpt-6.2-astra` | `high` | 4 | 9 |
| `gpt-6.2-astra` | `medium` | 9 | 14 |
| `gpt-6-astra` | `max` | 2 | 7 |
| `gpt-6.2-astra` | `xhigh` | 1 | 5 |
| `gpt-6.1-sol` | `max` | 3 | 8 |
| `gpt-6.1-terra` | `max` | 7 | 12 |
| `gpt-6.2-sol` | `low` | 12 | 24 |
| `gpt-6.2-sol` | `high` | 10 | 16 |
| `gpt-6-luna` | `max` | 15 | 38 |
| `gpt-6.2-sol` | `medium` | 11 | 19 |
| `gpt-6-luna` | `max` | 14 | 28 |

### Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA, `read_only_survey`

The group now holds 42 entries. 16 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `kimi-k3.1-pro` | none stated | 16 | 17 |
| `gpt-6.2-astra` | `max` | 17 | 19 |
| `gemini-4-argon` | `high` | 17 | 19 |
| `gpt-6.2-astra` | `high` | 18 | 21 |
| `gpt-6.1-terra` | `max` | 19 | 22 |
| `gpt-6.2-astra` | `xhigh` | 20 | 23 |
| `gpt-6.2-astra` | `medium` | 20 | 23 |
| `gpt-6.2-sol` | `xhigh` | 21 | 24 |
| `gpt-6.2-sol` | `high` | 22 | 25 |
| `gpt-6.2-sol` | `medium` | 23 | 26 |
| `gpt-6.2-sol` | `max` | 24 | 28 |
| `gpt-6.2-sol` | `low` | 25 | 30 |
| `gpt-6-luna` | `max` | 26 | 31 |
| `gpt-6.2-astra` | `low` | 27 | 33 |
| `claude-haiku-5-5` | `max` | 28 | 35 |
| `gpt-6-luna` | `max` | 27 | 33 |

### Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA), `contained_feature`

The group now holds 41 entries. 15 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-6.2-astra` | `max` | 1 | 6 |
| `gpt-6.2-sol` | `max` | 4 | 11 |
| `gpt-6.2-sol` | `xhigh` | 5 | 12 |
| `gpt-6.2-astra` | `low` | 10 | 20 |
| `gpt-6.2-astra` | `high` | 3 | 9 |
| `gpt-6.2-astra` | `medium` | 7 | 15 |
| `gpt-6-astra` | `max` | 5 | 12 |
| `gpt-6.2-astra` | `xhigh` | 2 | 8 |
| `gpt-6.1-sol` | `max` | 6 | 14 |
| `gpt-6.1-terra` | `max` | 8 | 17 |
| `gpt-6.2-sol` | `low` | 11 | 23 |
| `gpt-6.2-sol` | `high` | 7 | 15 |
| `gpt-6-luna` | `max` | 13 | 33 |
| `gpt-6.2-sol` | `medium` | 9 | 18 |
| `gpt-6-luna` | `max` | 12 | 31 |

### IronBee raw LLM code review benchmark (Martian Code Review Bench offline set), `judgement`

The group now holds 49 entries. 15 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `claude-opus-5-5` | `xhigh` | 4 | 8 |
| `gemini-4-argon` | `high` | 5 | 14 |
| `deepseek-v4.1-flash` | `high` | 6 | 15 |
| `kimi-k3` | `xhigh` | 7 | 17 |
| `glm-5.3` | `high` | 8 | 18 |
| `gemini-4-argon` | `low` | 9 | 23 |
| `deepseek-v4-pro` | `high` | 10 | 24 |
| `claude-haiku-5-5` | `default (no effort parameter)` | 11 | 25 |
| `gemini-4-argon` | `default (no effort parameter)` | 12 | 26 |
| `gpt-6.1-sol` | `xhigh` | 13 | 32 |
| `minimax-m3` | `default (no effort parameter)` | 14 | 33 |
| `gpt-6.1-sol` | `default (no effort parameter)` | 15 | 38 |
| `gpt-6-luna` | `xhigh` | 15 | 38 |
| `gpt-6.1-sol` | `low` | 16 | 39 |
| `mistral-large-4` | `no reasoning` | 17 | 44 |

### Qodo: Which LLM should review your code?, `judgement`

The group now holds 12 entries. No old entry changed rank.

### SWE Atlas Codebase QnA leaderboard (Scale), `read_only_survey`

The group now holds 20 entries. 13 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gemini-3.8-flash` | none stated | 5 | 6 |
| `gpt-5.6-sol` | `xhigh` | 6 | 7 |
| `gpt-5.5` | `xhigh` | 7 | 8 |
| `gpt-5.4` | `xhigh` | 8 | 9 |
| `claude-opus-4-7` | none stated | 9 | 10 |
| `claude-fable-5` | `xhigh` | 10 | 11 |
| `claude-opus-4-6` | none stated | 11 | 12 |
| `gpt-5.3-codex` | `xhigh` | 12 | 13 |
| `claude-sonnet-4-6` | none stated | 13 | 14 |
| `deepseek-v4-pro` | none stated | 14 | 15 |
| `glm-5` | none stated | 15 | 16 |
| `kimi-k2.5` | none stated | 16 | 18 |
| `minimax-m2.5` | none stated | 17 | 19 |

### SWE Atlas Refactoring leaderboard (Scale), `cross_cutting`

The group now holds 17 entries. 7 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-5.4` | `xhigh` | 7 | 8 |
| `gpt-5.3-codex` | `xhigh` | 8 | 9 |
| `claude-opus-4-6` | none stated | 9 | 10 |
| `claude-sonnet-4-6` | none stated | 10 | 12 |
| `glm-5` | none stated | 11 | 13 |
| `kimi-k2.5` | none stated | 12 | 14 |
| `minimax-m2.5` | none stated | 13 | 15 |

### SWE-Bench Pro V2 Full leaderboard (Scale), `contained_feature`

The group now holds 18 entries. 10 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `claude-fable-5-1` | `high` | 2 | 3 |
| `kimi-k3` | `max` | 3 | 4 |
| `gpt-6-astra` | `high` | 4 | 6 |
| `gpt-6.1-sol` | `xhigh` | 5 | 9 |
| `claude-sonnet-5-5` | `xhigh` | 6 | 10 |
| `glm-5.3` | `max` | 7 | 11 |
| `gpt-5.6-sol` | `xhigh` | 8 | 12 |
| `claude-sonnet-5` | `xhigh` | 9 | 15 |
| `gpt-5.6-terra` | `xhigh` | 10 | 16 |
| `claude-haiku-5-5` | `high` | 11 | 18 |

### SWE-Bench Pro V2 HARD leaderboard (Scale), `contained_feature`

The group now holds 18 entries. 9 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-6-astra` | `high` | 3 | 4 |
| `claude-sonnet-5` | `xhigh` | 4 | 5 |
| `kimi-k3` | `max` | 4 | 5 |
| `gpt-5.6-terra` | `xhigh` | 5 | 6 |
| `glm-5.3` | `max` | 6 | 9 |
| `gpt-5.6-sol` | `xhigh` | 7 | 10 |
| `claude-sonnet-5-5` | `xhigh` | 8 | 12 |
| `claude-haiku-5-5` | `high` | 9 | 15 |
| `claude-haiku-4-5` | `xhigh` | 10 | 16 |

### SWE-Bench Pro public leaderboard (Scale), `contained_feature`

The group now holds 18 entries. 10 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `claude-opus-4-5` | none stated | 3 | 4 |
| `claude-sonnet-4-5` | none stated | 4 | 5 |
| `claude-sonnet-4-20250514` | none stated | 5 | 6 |
| `gpt-5` | `high` | 6 | 7 |
| `gpt-5.2-codex` | none stated | 7 | 8 |
| `claude-haiku-4-5` | none stated | 8 | 9 |
| `qwen3-coder-480b-a35b` | none stated | 9 | 10 |
| `minimax-m2.1` | none stated | 10 | 11 |
| `gpt-5.2` | none stated | 11 | 13 |
| `deepseek-v3.2` | none stated | 12 | 15 |

### SWE-bench Verified bash-only leaderboard, `contained_feature`

The group now holds 12 entries. No old entry changed rank.

### Terminal-Bench 4.1 leaderboard, `contained_feature`

The group now holds 64 entries. 25 old entries changed rank.

| Model | Effort | Old rank | New rank |
| --- | --- | --- | --- |
| `gpt-6-astra` | `medium` | 13 | 15 |
| `claude-fable-5-1` | `high` | 14 | 16 |
| `claude-fable-5-1` | `medium` | 15 | 17 |
| `claude-opus-5` | `xhigh` | 16 | 18 |
| `gpt-6.1-terra` | `max` | 16 | 18 |
| `claude-opus-5` | `max` | 17 | 19 |
| `gpt-6-astra` | `low` | 18 | 20 |
| `gpt-6-sol` | `max` | 19 | 21 |
| `claude-opus-5` | `high` | 20 | 22 |
| `claude-opus-5` | `medium` | 21 | 24 |
| `claude-fable-5` | `max` | 22 | 25 |
| `claude-fable-5-1` | `low` | 23 | 26 |
| `glm-5.3` | `max` | 24 | 27 |
| `claude-haiku-5-5` | `max` | 25 | 28 |
| `grok-4.7` | `xhigh` | 26 | 29 |
| `gpt-5.6-sol` | `max` | 27 | 30 |
| `claude-opus-5` | `low` | 28 | 34 |
| `claude-opus-4-8` | `max` | 29 | 38 |
| `kimi-k3` | `max` | 30 | 39 |
| `gpt-5.6-terra` | `max` | 31 | 41 |
| `grok-4.6` | `high` | 32 | 42 |
| `gpt-5.6-luna` | `max` | 33 | 44 |
| `gpt-6-luna` | `max` | 34 | 46 |
| `claude-sonnet-5` | `max` | 35 | 50 |
| `gpt-5.4-mini` | `xhigh` | 36 | 56 |

The six groups that the review found holding only part of their board are new sources. The section "Changes after review" gives their added rows and every rank that moved.

The "Qodo: Which LLM should review your code?" and "SWE-bench Verified bash-only leaderboard" groups gained rows, and no old entry in them changed rank. The OpenAI Codex guide's `judgement` group is empty now. Its `mechanical_edit` group keeps its ranks.

## Drafts changed before they went in

Each row compares the draft with its entry in the file now. Reasons marked "fix round 1" come from the review.

| Report | Draft | Model now | What changed | Why |
| --- | --- | --- | --- | --- |
| srcboards | 13 | `gemini-3-flash-preview` | model id `gemini-3-flash` → `gemini-3-flash-preview` | the file had no form for this model; pi lists `gemini-3-flash-preview` |
| srcboards | 14 | `gemini-3.1-pro-preview` | model id `gemini-3.1-pro` → `gemini-3.1-pro-preview` | the file had no form for this model; pi lists `gemini-3.1-pro-preview` |
| srcboards | 15 | `gemini-3-flash-preview` | model id `gemini-3-flash` → `gemini-3-flash-preview` | the file had no form for this model; pi lists `gemini-3-flash-preview` |
| srcboards | 35 | `gemini-3.1-pro-preview` | model id `gemini-3.1-pro` → `gemini-3.1-pro-preview` | the file had no form for this model; pi lists `gemini-3.1-pro-preview` |
| srcboards | 36 | `gemini-3-flash-preview` | model id `gemini-3-flash` → `gemini-3-flash-preview` | the file had no form for this model; pi lists `gemini-3-flash-preview` |
| srcboards | 39 | `gemini-3.1-pro-preview` | model id `gemini-3.1-pro` → `gemini-3.1-pro-preview` | the file had no form for this model; pi lists `gemini-3.1-pro-preview` |
| srcboards | 40 | `gemini-3-flash-preview` | model id `gemini-3-flash` → `gemini-3-flash-preview` | the file had no form for this model; pi lists `gemini-3-flash-preview` |
| srcboards | 45 | `glm-5.3-flash` | effort `none` → none stated; claim "Terminal-Bench 4.1 (330 trials, multi-step command-line tasks; the board re-scored its 4.0 rows as 4.1): 35.45% ±3.6 in Claude Code, $118.74." → "Terminal-Bench 4.1 (330 trials, multi-step command-line tasks; the board re-scored its 4.0 rows as 4.1): 35.45% ±3.6 in Claude Code, $118.74. The board's visible table shows only GLM-5.3-Flash at max. This row comes from the page's data, and only that data names an effort, so the effort is left empty." | fix round 2: only hidden page data names this row's effort |
| srcboards | 50 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 58 | `gemini-3.1-pro-preview` | model id `gemini-3.1-pro` → `gemini-3.1-pro-preview` | the file had no form for this model; pi lists `gemini-3.1-pro-preview` |
| srcboards | 65 | `beam-1.0-501b-a23b` | model id `beam-1.0` → `beam-1.0-501b-a23b` | the file had no form for this model; pi lists `beam-1.0-501b-a23b` |
| srcboards | 99 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 100 | `beam-1.0-501b-a23b` | model id `beam-1.0` → `beam-1.0-501b-a23b` | the file had no form for this model; pi lists `beam-1.0-501b-a23b` |
| srcboards | 109 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 114 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 115 | `beam-1.0-501b-a23b` | model id `beam-1.0` → `beam-1.0-501b-a23b` | the file had no form for this model; pi lists `beam-1.0-501b-a23b` |
| srcboards | 136 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 141 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcboards | 142 | `beam-1.0-501b-a23b` | model id `beam-1.0` → `beam-1.0-501b-a23b` | the file had no form for this model; pi lists `beam-1.0-501b-a23b` |
| srcmodels | 6 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0` | fix round 1: renamed to the id pi lists |
| srcmodels | 14 | `deepseek-v4-pro-0813` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 96.40% at $0.10 per test, row 2 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 96.40% at $0.10 per test, row 2 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 15 | `grok-4.5` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 86.60% at $0.54 per test, row 13 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 86.60% at $0.54 per test, row 13 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 17 | `glm-5.2` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 82.80% at $0.71 per test, row 18 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 82.80% at $0.71 per test, row 18 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 18 | `kimi-k2.7-code` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 78.20% at $0.27 per test, row 32 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 78.20% at $0.27 per test, row 32 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 19 | `inkling` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 77.60% at $0.59 per test, row 34 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 77.60% at $0.59 per test, row 34 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 20 | `minimax-m2.7` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 73.80% at $0.47 per test, row 51 of 84 on the board (the board lists 84 Mini-SWE-agent rows)." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 73.80% at $0.47 per test, row 51 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 21 | `nemotron-3-ultra-550b-a55b` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 69.00% at - per test, row 68 of 84 on the board (the board lists 84 Mini-SWE-agent rows). NVIDIA reports 70.7 on its Hugging Face card." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 69.00% at - per test, row 68 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent)." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent; the NVIDIA Hugging Face card was not opened, so the side fact is cut |
| srcmodels | 22 | `mistral-medium-3.5` | claim "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 66.40% at $4.00 per test, row 72 of 84 on the board (the board lists 84 Mini-SWE-agent rows). Mistral reports 77.6% on the same benchmark in its own launch post." → "SWE-bench Verified (Mini-SWE-agent harness, Vals AI runs it): 66.40% at $4.00 per test, row 72 of 88 on the board (84 of the 88 rows ran in Mini-SWE-agent). Mistral reports 77.6% on the same benchmark in its own launch post." | the board lists 88 rows, and 84 of them ran in Mini-SWE-agent |
| srcmodels | 23 | `grok-4.5` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.28 per test, row 32 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.28 per test, row 32 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 24 | `glm-5.2` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.43 per test, row 33 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.43 per test, row 33 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 25 | `mimo-v2.6-pro` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.07 per test, row 34 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.79% at $0.07 per test, row 34 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 27 | `kimi-k2.7-code` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.04% at $0.26 per test, row 37 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 67.04% at $0.26 per test, row 37 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 28 | `deepseek-v4-pro-0813` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 54.68% at $0.20 per test, row 52 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 54.68% at $0.20 per test, row 52 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 29 | `nemotron-3-ultra-550b-a55b` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 50.94% at - per test, row 58 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 50.94% at - per test, row 58 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 30 | `minimax-m2.7` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 48.69% at $0.07 per test, row 63 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 48.69% at $0.07 per test, row 63 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 31 | `inkling` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 47.57% at $0.63 per test, row 64 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 47.57% at $0.63 per test, row 64 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 32 | `mistral-medium-3.5` | claim "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 38.95% at $1.19 per test, row 70 of 72 on the board (the board lists 72 Terminus 2 rows)." → "Terminal-Bench 2.1 (89 tasks, Terminus 2 harness, Vals AI runs it): 38.95% at $1.19 per test, row 70 of 76 on the board (72 of the 76 rows ran in Terminus 2)." | the board lists 76 rows, and 72 of them ran in Terminus 2 |
| srcmodels | 47 | `kimi-k2.7-code` | claim "Kimi Code Bench v2 (Moonshot in-house coding-agent benchmark): Kimi K2.7 Code 62.0, up from K2.6 at 50.9. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. The benchmark is in-house and Moonshot says it covers 10+ languages and production-style tasks." → "Kimi Code Bench v2 (Moonshot in-house coding-agent benchmark): Kimi K2.7 Code 62.0, up from K2.6 at 50.9. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. The page says Kimi Code Bench v2 is an in-house benchmark developed by Moonshot AI." | fix round 1: the page does not hold the removed phrase |
| srcmodels | 49 | `gpt-5.5` | claim "Program Bench (recreate a program from its binary and docs; vendor-reported): GPT-5.5 69.1. Added for comparison with the target model(s) of this page." → "Program Bench (vendor-reported; the page does not describe the benchmark): GPT-5.5 69.1. Added for comparison with the target model(s) of this page." | fix round 1: the page does not hold the removed phrase |
| srcmodels | 50 | `claude-opus-4-8` | claim "Program Bench (recreate a program from its binary and docs; vendor-reported): Opus 4.8 63.8. Added for comparison with the target model(s) of this page." → "Program Bench (vendor-reported; the page does not describe the benchmark): Opus 4.8 63.8. Added for comparison with the target model(s) of this page." | fix round 1: the page does not hold the removed phrase |
| srcmodels | 51 | `kimi-k2.7-code` | claim "Program Bench (recreate a program from its binary and docs; vendor-reported): Kimi K2.7 Code 53.6, up from K2.6 at 48.3. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. Vals AI measures ProgramBench separately and gets 0.00% for Kimi K2.7 Code, so the two scales are not the same." → "Program Bench (vendor-reported; the page does not describe the benchmark): Kimi K2.7 Code 53.6, up from K2.6 at 48.3. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run." | the Vals ProgramBench page was not opened, so the side fact is cut; fix round 1: the page does not hold the removed phrase |
| srcmodels | 52 | `kimi-k2.6` | claim "Program Bench (recreate a program from its binary and docs; vendor-reported): Kimi K2.6 48.3. Added for comparison with the target model(s) of this page." → "Program Bench (vendor-reported; the page does not describe the benchmark): Kimi K2.6 48.3. Added for comparison with the target model(s) of this page." | fix round 1: the page does not hold the removed phrase |
| srcmodels | 69 | `deepseek-v4-flash-0731` | effort `max` → none stated | fix round 1: the card states max effort only for V4-Pro-0813 |
| srcmodels | 75 | `deepseek-v4-flash-0731` | effort `max` → none stated | fix round 1: the card states max effort only for V4-Pro-0813 |
| srcmodels | 115 | `minimax-m2.7` | claim "SWE-Pro (MiniMax vendor claim): 56.22% on SWE-Pro, which the card says matches GPT-5.3-Codex. MiniMax's own run. The page does not date the card; the model reached OpenRouter on 2026-03-18." → "SWE-Pro (MiniMax vendor claim): 56.22% on SWE-Pro, which the card says matches GPT-5.3-Codex. MiniMax's own run. The page does not date the card." | the OpenRouter date was not checked against a page cited here, so the side fact is cut |
| srcmodels | 120 | `mistral-large-4-0` | model id `mistral-large-4` → `mistral-large-4-0`; effort `high (default)` → none stated; claim "FrontierCode 2.0 (Mistral vendor chart): 19.7%, the top of a six-model chart that Mistral drew. The chart text lists the scores and the model names in separate runs, so the score-to-name pairing here follows the order of both lists." → "FrontierCode 2.0 (Mistral vendor chart): 19.7%, the top of a six-model chart that Mistral drew. The score is read from the chart's data, which pairs each model name with its value. The chart states no reasoning mode. The page's mode table marks High as the default." | the chart's data pairs each label with its value; the chart states no effort; the chart states no effort; 'High (default)' is the page's mode table, not the chart's run; fix round 1: renamed to the id pi lists |
| srcmodels | 121 | `deepseek-v4.1-flash` | claim "FrontierCode 2.0 (Mistral vendor chart): 19.3%. Pairing follows chart order. Added for comparison with the target model(s) of this page." → "FrontierCode 2.0 (Mistral vendor chart): 19.3%. Read from the chart's data, which pairs each model name with its value. Added for comparison with the target model(s) of this page." | the chart's data pairs each label with its value |
| srcmodels | 122 | `glm-5.3` | claim "FrontierCode 2.0 (Mistral vendor chart): 17.8%. Pairing follows chart order. Added for comparison with the target model(s) of this page." → "FrontierCode 2.0 (Mistral vendor chart): 17.8%. Read from the chart's data, which pairs each model name with its value. Added for comparison with the target model(s) of this page." | the chart's data pairs each label with its value |
| srcmodels | 123 | `kimi-k3` | claim "FrontierCode 2.0 (Mistral vendor chart): 17.3%. Pairing follows chart order. Added for comparison with the target model(s) of this page." → "FrontierCode 2.0 (Mistral vendor chart): 17.3%. Read from the chart's data, which pairs each model name with its value. Added for comparison with the target model(s) of this page." | the chart's data pairs each label with its value |
| srcmodels | 124 | `glm-5.3-flash` | claim "FrontierCode 2.0 (Mistral vendor chart): 14.2%. Pairing follows chart order. Added for comparison with the target model(s) of this page." → "FrontierCode 2.0 (Mistral vendor chart): 14.2%. Read from the chart's data, which pairs each model name with its value. Added for comparison with the target model(s) of this page." | the chart's data pairs each label with its value |
| srcmodels | 125 | `beam-1.0-501b-a23b` | claim "FrontierCode 2.0 (Mistral vendor chart): 2.9%. Pairing follows chart order. Added for comparison with the target model(s) of this page." → "FrontierCode 2.0 (Mistral vendor chart): 2.9%. Read from the chart's data, which pairs each model name with its value. Added for comparison with the target model(s) of this page." | the chart's data pairs each label with its value |
| srcthin | 63 | `gpt-5.5` | claim "DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): GPT-5.5 solves 104 of 203 (51.2%) in its best harness, Codex. Elsewhere it solves Claude Code 71 of 203. The paper says the harness moves GPT-5.5 by 33 tasks. The page states no effort." → "DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): GPT-5.5 solves 100 of 203 (49.3%) in its best harness, Copilot CLI. It solves 99 in Codex, 81 in OpenCode and 70 in Claude Code. The paper says the harness spread for GPT-5.5 is 30 tasks. The page states no effort." | the sentence read as broken English; the 33-task spread is GPT-5.5's own; fix round 1: the url serves version 3 of the paper |
| srcthin | 64 | `claude-opus-4-8` | claim "DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): Claude Opus 4.8 solves 83 of 203 (40.9%) in its best harness, Copilot CLI. Elsewhere it solves Claude Code 79 of 203. The paper says the harness moves GPT-5.5 by 33 tasks. The page states no effort." → "DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): Claude Opus 4.8 solves 88 of 203 (43.3%) in its best harness, Copilot CLI. It solves 84 in Claude Code and 79 in OpenCode. The paper says the harness spread for Claude Opus 4.8 is 9 tasks. The page states no effort." | the 33-task spread belongs to GPT-5.5; the paper gives 4 tasks for Opus 4.8; fix round 1: the url serves version 3 of the paper |
| srcthin | 65 | `gemini-3.5-flash` | claim "DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): Gemini 3.5 Flash solves 53 of 203 (26.1%) in its best harness, Claude Code. Elsewhere it solves OpenCode 51 and Copilot CLI 52. The paper says the harness moves GPT-5.5 by 33 tasks. The page states no effort." → "DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): Gemini 3.5 Flash solves 57 of 203 (28.1%) in its two best harnesses, Claude Code and Copilot CLI. It solves 53 in OpenCode. The paper says the harness spread for Gemini is 4 tasks. The page states no effort." | the 33-task spread belongs to GPT-5.5; the paper gives 2 tasks for Gemini; fix round 1: the url serves version 3 of the paper |
| srcthin | 74 | `qwen3-coder` | model id `qwen3-coder-480b-a35b` → `qwen3-coder` | fix round 1: renamed to the id pi lists |
| srcthin | 75 | `gemini-3-flash-preview` | url https://pastalab.org/spaghetti-bench/blog.html → https://pastalab.org/spaghetti-bench/leaderboard_data.json; claim "Spaghetti Bench (39 Java concurrency bugs, Fray as the final check, OpenHands scaffold, February 2026): Gemini 3 Flash Preview fixes 3.6% of the 11 real Kafka race bugs and 77.1% of the 28 small bugs on one try with default tools. The blog text has no row for this model, so the numbers come from the leaderboard data file." → "Spaghetti Bench (39 Java concurrency bugs, Fray as the final check, OpenHands scaffold, February 2026): Gemini 3 Flash Preview fixes 3.6% of the 11 real Kafka race bugs and 77.1% of the 28 small bugs on one try with default tools. The blog's tables have no row for this model. The numbers come from the leaderboard's data file, which this entry's url points to: 'Gemini 3.0 Flash', real-world pass1_rate 3.64 and sctbench 77.14." | fix round 1: the url now points at the file that holds the numbers |
| srcthin | 76 | `claude-opus-4-6` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Claude Opus 4.6 passes 67.7% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Claude Opus 4.6 passes 51.6% from the symptom alone and 64.5% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 77 | `gpt-5.4-mini` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-5.4 mini passes 45.2% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-5.4 mini passes 45.2% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 78 | `claude-sonnet-4-6` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Claude Sonnet 4.6 passes 41.9% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Claude Sonnet 4.6 passes 41.9% from the symptom alone and 58.1% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 79 | `gpt-5.4` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-5.4 passes 41.9% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-5.4 passes 41.9% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 80 | `kimi-k2.5` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Kimi K2.5 passes 32.3% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Kimi K2.5 passes 32.3% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 81 | `glm-5` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GLM-5 passes 29.0% from the symptom alone and 45.2% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GLM-5 passes 29.0% from the symptom alone and 45.2% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 82 | `gemma-4-31b-it` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Gemma 4 31B, self-hosted passes 19.4% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Gemma 4 31B, self-hosted passes 19.4% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 83 | `glm-4.7` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GLM-4.7 passes 9.7% from the symptom alone and 48.4% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GLM-4.7 passes 9.7% from the symptom alone and 48.4% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 84 | `gpt-oss-120b` | claim "DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-OSS 120B, self-hosted passes 6.5% from the symptom alone and 29.0% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." → "DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-OSS 120B, self-hosted passes 6.5% from the symptom alone and 29.0% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given." | fix round 1: the url serves version 2 of the paper |
| srcthin | 85 | `gpt-6-astra` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-6 Astra reaches 72.6% block coverage with 46.0% block precision and 130K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-6 Astra reaches 72.6% block coverage with 46.0% block precision and 130K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 86 | `claude-opus-5-5` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Claude Opus 5.5 reaches 71.8% block coverage with 49.0% block precision and 149K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Claude Opus 5.5 reaches 71.8% block coverage with 49.0% block precision and 149K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 87 | `gpt-5.5` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.5 reaches 70.0% block coverage with 37.3% block precision and 474K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.5 reaches 70.0% block coverage with 37.3% block precision and 474K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 88 | `gpt-5.4` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.4 reaches 66.6% block coverage with 41.6% block precision and 687K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.4 reaches 66.6% block coverage with 41.6% block precision and 687K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 89 | `inkling-2-small` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Inkling 2 Small reaches 65.6% block coverage with 40.0% block precision and 1,474K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Inkling 2 Small reaches 65.6% block coverage with 40.0% block precision and 1,474K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 90 | `gpt-5.3-codex` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.3-Codex reaches 63.2% block coverage with 42.7% block precision and 417K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.3-Codex reaches 63.2% block coverage with 42.7% block precision and 417K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 91 | `kimi-k2.6` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Kimi K2.6 reaches 62.0% block coverage with 49.2% block precision and 2,784K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Kimi K2.6 reaches 62.0% block coverage with 49.2% block precision and 2,784K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 92 | `gpt-5.2-codex` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.2-Codex reaches 59.5% block coverage with 45.5% block precision and 665K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): GPT-5.2-Codex reaches 59.5% block coverage with 45.5% block precision and 665K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 93 | `deepseek-v4-flash` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): DeepSeek V4 Flash reaches 59.2% block coverage with 34.6% block precision and 2,323K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): DeepSeek V4 Flash reaches 59.2% block coverage with 34.6% block precision and 2,323K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 94 | `gemini-3.5-flash` | claim "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Gemini 3.5 Flash reaches 50.8% block coverage with 54.5% block precision and 520K tokens a run. 23% of the incidents are concurrency bugs and the board gives no split by kind." → "DistDebug-Bench (120 real failures from 11 production distributed systems; the agent must name the code blocks that caused the failure, scored against human labels; 3 attempts each; Mini-SWE-Agent harness; the page says every configuration runs at medium effort): Gemini 3.5 Flash reaches 50.8% block coverage with 54.5% block precision and 520K tokens a run." | the paper says 23% of incidents span multiple files and never mentions concurrency |
| srcthin | 100 | `gpt-6.1-sol` | claim "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): GPT-6.1 Sol scores 84.1% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. This is the only run of Claude Haiku 5.5. It is incident diagnosis, so a partial fit for root_cause." → "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): GPT-6.1 Sol scores 84.1% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. It is incident diagnosis, so a partial fit for root_cause." | the sentence is true only of the Claude Haiku 5.5 row (draft 102) |
| srcthin | 101 | `deepseek-v4.1-flash-1017` | claim "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): DeepSeek V4.1 Flash (1017) scores 78.9% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. This is the only run of Claude Haiku 5.5. It is incident diagnosis, so a partial fit for root_cause." → "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): DeepSeek V4.1 Flash (1017) scores 78.9% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. It is incident diagnosis, so a partial fit for root_cause." | the sentence is true only of the Claude Haiku 5.5 row (draft 102) |
| srcthin | 103 | `gpt-6-luna` | claim "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): GPT-6 Luna scores 68.5% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. This is the only run of Claude Haiku 5.5. It is incident diagnosis, so a partial fit for root_cause." → "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): GPT-6 Luna scores 68.5% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. It is incident diagnosis, so a partial fit for root_cause." | the sentence is true only of the Claude Haiku 5.5 row (draft 102) |
| srcthin | 104 | `mimo-v2.6-pro` | claim "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): MiMo-V2.6-Pro scores 64.4% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. This is the only run of Claude Haiku 5.5. It is incident diagnosis, so a partial fit for root_cause." → "RCAtlas (90 validated microservice incidents; root-cause service from telemetry, not code): MiMo-V2.6-Pro scores 64.4% PR@1 with the paper's SQL-agent harness, where the model writes its own queries over the telemetry. It is incident diagnosis, so a partial fit for root_cause." | the sentence is true only of the Claude Haiku 5.5 row (draft 102) |
| srcboards | 161 | `gpt-6-luna` | effort `client default` → `high`; claim reworded | the page still says "For Luna, start with High." |

Unit 1 gave Kimi K3.1 Pro effort `max` on two Artificial Analysis parts (srcboards drafts 113 and 140). The review found that only a hidden data field says `max`, so fix round 1 set the effort back to none, as drafted.

## Drafts left out

| Report | Draft | Source | Model | Why |
| --- | --- | --- | --- | --- |
| srcmodels | 4 | Vals AI: Terminal-Bench 4.0 leaderboard | `qwen3.8-2.4t-a95b` | lead decision: the Vals row is 'Qwen 3.8 Max', a different model from qwen3.8-2.4t-a95b |
| srcmodels | 16 | Vals AI: SWE-bench Verified leaderboard | `qwen3.8-2.4t-a95b` | lead decision: the Vals row is 'Qwen 3.8 Max', a different model from qwen3.8-2.4t-a95b |
| srcmodels | 26 | Vals AI: Terminal-Bench 2.1 leaderboard | `qwen3.8-2.4t-a95b` | lead decision: the Vals row is 'Qwen 3.8 Max', a different model from qwen3.8-2.4t-a95b |
| srcmodels | 126 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `qwen3.8-flash` | lead decision: the card's subject is Qwen3.8-Flash-Next, which does not stand in for `qwen3.8-flash` |
| srcmodels | 127 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `qwen3.8-27b` | implementer's decision: the row is Qwen's re-report of another model, beside a subject that stayed out |
| srcmodels | 128 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `deepseek-v4-flash-0731` | implementer's decision: the row is Qwen's re-report of another model, beside a subject that stayed out |
| srcmodels | 129 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `claude-opus-4-6` | implementer's decision: the row is Qwen's re-report of another model, beside a subject that stayed out |
| srcmodels | 130 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `qwen3.8-flash` | lead decision: the card's subject is Qwen3.8-Flash-Next, which does not stand in for `qwen3.8-flash` |
| srcmodels | 131 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `deepseek-v4-flash-0731` | implementer's decision: the row is Qwen's re-report of another model, beside a subject that stayed out |
| srcmodels | 132 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `qwen3.8-27b` | implementer's decision: the row is Qwen's re-report of another model, beside a subject that stayed out |

The Qwen3.8-Flash-Next card measures Qwen3.8-Flash-Next. Pi lists `qwen3.8-flash`, a different model, and the lead ruled that the card does not stand in for it. The card's other rows, for `qwen3.8-27b`, `deepseek-v4-flash-0731` and `claude-opus-4-6`, are Qwen's numbers for other vendors' models, set beside Flash-Next for comparison. With Flash-Next left out, those rows are a vendor's numbers for models it does not make, with nothing of its own to compare. So the implementer left the whole card out.

## Changes after review

A reviewer opened every cited page again on 2026-12-03 and reported seven findings. The lead decided how to answer each one. Every finding held against its page, and each change below answers one.

### Six groups that held only part of their board

Six new groups ranked only the drafted rows, so in-scope rows that scored higher were missing. Each group now holds every row of its page whose model pi or Claude Code lists, ranked 1..n with ties shared. A row whose effort the page states in its label carries that effort. The claims keep their "row N of M" wording where they had it.

#### Artificial Analysis evaluations: FrontierCode-AA 2.0 (models)

The group now holds 24 entries: 18 rows were added in review, and 6 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `claude-fable-5-2` | `max` | 48.8% | – | 1 | yes |
| `claude-opus-5-5` | `max` | 46.9% | – | 2 | yes |
| `gpt-6.2-astra` | `max` | 45.4% | – | 3 | yes |
| `gemini-4-neon` | `xhigh` | 44.4% | – | 4 | yes |
| `gpt-6.2-sol` | `max` | 44.4% | – | 4 | yes |
| `gpt-6.1-terra` | `max` | 42.1% | – | 5 | yes |
| `claude-sonnet-5-5` | `max` | 41.9% | – | 6 | yes |
| `gemini-4-carbon` | `high` | 40.6% | – | 7 | yes |
| `gemini-4-hydrogen` | `xhigh` | 39.0% | – | 8 | yes |
| `claude-haiku-5-5` | `max` | 34.9% | – | 9 | yes |
| `hy4` | none stated | 31.2% | 1 | 10 | no |
| `grok-4.7` | `xhigh` | 28.9% | – | 11 | yes |
| `ergo-1.0` | none stated | 28.8% | 2 | 12 | no |
| `deepseek-v4.1-flash-1017` | `max` | 28.2% | – | 13 | yes |
| `muse-wonder` | `max` | 27.9% | 3 | 14 | no |
| `muse-ember` | `max` | 27.0% | 4 | 15 | no |
| `kimi-k3.1-pro` | none stated | 25.5% | – | 16 | yes |
| `inkling-2-small` | none stated | 25.4% | 5 | 17 | no |
| `gpt-6-luna` | `max` | 25.2% | – | 18 | yes |
| `mimo-v2.6-pro` | none stated | 24.0% | 6 | 19 | no |
| `mistral-large-4-0` | `high` | 15.0% | – | 20 | yes |
| `qwen3.8-27b` | `xhigh` | 14.9% | – | 21 | yes |
| `nemotron-3.5-super-vl` | none stated | 6.1% | – | 22 | yes |
| `beam-1.0-501b-a23b` | none stated | 5.1% | – | 23 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "Muse Wonder Full (Max)", "Qwen4 Max", "Step 5", "ERNIE 5.5 Flash Preview", "K2 Horizon 375B A23B".

#### Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent)

The group now holds 24 entries: 18 rows were added in review, and 6 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `kimi-k3.1-pro` | none stated | 68.2% | – | 1 | yes |
| `gemini-4-carbon` | `high` | 66.2% | – | 2 | yes |
| `claude-sonnet-5-5` | `max` | 65.2% | – | 3 | yes |
| `gemini-4-neon` | `xhigh` | 65.2% | – | 3 | yes |
| `gpt-6.2-astra` | `max` | 64.6% | – | 4 | yes |
| `claude-fable-5-2` | `max` | 61.6% | – | 5 | yes |
| `gpt-6.2-sol` | `max` | 60.1% | – | 6 | yes |
| `claude-opus-5-5` | `max` | 59.1% | – | 7 | yes |
| `gpt-6.1-terra` | `max` | 56.6% | – | 8 | yes |
| `gemini-4-hydrogen` | `xhigh` | 55.1% | – | 9 | yes |
| `muse-wonder` | `max` | 53.5% | 1 | 10 | no |
| `ergo-1.0` | none stated | 49.0% | 2 | 11 | no |
| `muse-ember` | `max` | 41.9% | 3 | 12 | no |
| `hy4` | none stated | 37.9% | 4 | 13 | no |
| `mimo-v2.6-pro` | none stated | 35.4% | 5 | 14 | no |
| `claude-haiku-5-5` | `max` | 33.3% | – | 15 | yes |
| `deepseek-v4.1-flash-1017` | `max` | 32.3% | – | 16 | yes |
| `mistral-large-4-0` | `high` | 24.7% | – | 17 | yes |
| `grok-4.7` | `xhigh` | 24.2% | – | 18 | yes |
| `inkling-2-small` | none stated | 13.6% | 6 | 19 | no |
| `gpt-6-luna` | `max` | 12.6% | – | 20 | yes |
| `qwen3.8-27b` | `xhigh` | 5.6% | – | 21 | yes |
| `beam-1.0-501b-a23b` | none stated | 3.0% | – | 22 | yes |
| `nemotron-3.5-super-vl` | none stated | 0.0% | – | 23 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "Muse Wonder Full (Max)", "Qwen4 Max", "Step 5", "ERNIE 5.5 Flash Preview", "K2 Horizon 375B A23B".

#### Vals AI: SWE-bench Verified leaderboard

The group now holds 65 entries: 57 rows were added in review, and 8 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `claude-opus-5` | none stated | 97.00% | – | 1 | yes |
| `deepseek-v4-pro-0813` | none stated | 96.40% | 1 | 2 | no |
| `gpt-5.6-sol` | none stated | 96.20% | – | 3 | yes |
| `grok-4.6` | none stated | 95.60% | – | 4 | yes |
| `glm-5.3` | none stated | 95.40% | – | 5 | yes |
| `gpt-5.6-terra` | none stated | 95.40% | – | 5 | yes |
| `claude-fable-5` | none stated | 95.00% | – | 6 | yes |
| `kimi-k3` | none stated | 93.40% | – | 7 | yes |
| `gpt-5.6-luna` | none stated | 93.00% | – | 8 | yes |
| `glm-5.3-flash` | none stated | 92.00% | – | 9 | yes |
| `deepseek-v4-flash-0731` | none stated | 88.80% | – | 10 | yes |
| `claude-opus-4-8` | none stated | 88.60% | – | 11 | yes |
| `grok-4.5` | none stated | 86.60% | 2 | 12 | no |
| `qwen3.8-27b` | none stated | 86.00% | – | 13 | yes |
| `claude-opus-4-8` | none stated | 85.80% | – | 14 | yes |
| `glm-5.2` | none stated | 82.80% | 3 | 15 | no |
| `gpt-5.5` | none stated | 82.60% | – | 16 | yes |
| `inkling-small` | none stated | 82.20% | – | 17 | yes |
| `claude-opus-4-7` | none stated | 82.00% | – | 18 | yes |
| `gemini-3.7-flash` | none stated | 80.80% | – | 19 | yes |
| `gemini-3.8-flash` | none stated | 80.00% | – | 20 | yes |
| `claude-sonnet-5` | none stated | 79.60% | – | 21 | yes |
| `gemini-3.6-flash` | none stated | 79.60% | – | 21 | yes |
| `gemini-3.1-pro-preview` | none stated | 78.80% | – | 22 | yes |
| `gemini-3.5-flash` | none stated | 78.80% | – | 22 | yes |
| `claude-opus-4-6` | `thinking` | 78.20% | – | 23 | yes |
| `gpt-5.4` | `xhigh` | 78.20% | – | 23 | yes |
| `kimi-k2.7-code` | none stated | 78.20% | 4 | 23 | no |
| `gpt-5.3-codex` | none stated | 78.00% | – | 24 | yes |
| `inkling` | none stated | 77.60% | 5 | 25 | no |
| `claude-sonnet-4-6` | none stated | 77.40% | – | 26 | yes |
| `deepseek-v4-pro` | none stated | 77.40% | – | 26 | yes |
| `claude-opus-4-5` | `thinking` | 76.40% | – | 27 | yes |
| `gpt-5.5` | none stated | 76.40% | – | 27 | yes |
| `gpt-5.5` | none stated | 76.20% | – | 28 | yes |
| `kimi-k2.6` | none stated | 76.20% | – | 28 | yes |
| `gpt-5.2` | none stated | 75.80% | – | 29 | yes |
| `gemini-3-flash-preview` | none stated | 75.00% | – | 30 | yes |
| `gemini-3.5-flash-lite` | none stated | 75.00% | – | 30 | yes |
| `minimax-m3` | none stated | 75.00% | – | 30 | yes |
| `minimax-m2.5` | none stated | 74.20% | – | 31 | yes |
| `minimax-m2.7` | none stated | 73.80% | 6 | 32 | no |
| `gpt-5.4-mini` | none stated | 73.00% | – | 33 | yes |
| `gpt-5.2-codex` | none stated | 72.40% | – | 34 | yes |
| `grok-4.20` | `reasoning` | 72.20% | – | 35 | yes |
| `glm-5` | none stated | 71.40% | – | 36 | yes |
| `grok-4.3` | none stated | 71.40% | – | 36 | yes |
| `claude-sonnet-4-5` | `thinking` | 70.00% | – | 37 | yes |
| `kimi-k2.5` | none stated | 70.00% | – | 37 | yes |
| `qwen3.6-27b` | none stated | 70.00% | – | 37 | yes |
| `gpt-5.1` | none stated | 69.80% | – | 38 | yes |
| `gpt-5.4-nano` | none stated | 69.80% | – | 38 | yes |
| `glm-4.7` | none stated | 69.40% | – | 39 | yes |
| `gpt-5` | none stated | 69.00% | – | 40 | yes |
| `nemotron-3-ultra-550b-a55b` | none stated | 69.00% | 7 | 40 | no |
| `deepseek-v3.2` | `thinking` | 67.60% | – | 41 | yes |
| `claude-haiku-4-5` | `thinking` | 66.60% | – | 42 | yes |
| `mistral-medium-3.5` | none stated | 66.40% | 8 | 43 | no |
| `ling-3.0-flash` | none stated | 65.20% | – | 44 | yes |
| `devstral-2512` | none stated | 62.80% | – | 45 | yes |
| `gemini-3.1-flash-lite-preview` | none stated | 62.80% | – | 45 | yes |
| `gpt-5-mini` | none stated | 60.80% | – | 46 | yes |
| `nemotron-3.5-lightning` | none stated | 52.80% | – | 47 | yes |
| `mistral-large-2512` | none stated | 41.40% | – | 48 | yes |
| `gpt-oss-120b` | none stated | 33.60% | – | 49 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "row 14 Muse Spark 1.2", "row 17 Qwen 3.8 Max", "row 21 Muse Spark 1.1", "row 25 Composer 2.5", "row 39 Gemini 3 Pro (11/25)", "row 40 GLM 5.1", "row 47 MiniMax-M2.1", "row 48 Muse Spark", "row 50 MiMo V2.5 Pro", "row 52 Qwen 3.6 Plus", "row 54 Qwen 3.6 Max Preview", "row 59 Qwen 3.5 Plus", "row 60 MiMo V2.5", "row 69 Qwen 3.7 Max", "row 74 Qwen 3.5 Flash", "row 78 Kimi K2 Thinking", "row 79 Grok 4", "row 80 Laguna M.1", "row 81 Laguna XS.2", "row 82 Gemini 2.5 Pro", "row 84 Grok 4 Fast (Reasoning)", "row 85 Grok 4.1 Fast (Reasoning)", "row 88 Command A".

#### Vals AI: Terminal-Bench 4.0 leaderboard

The group now holds 59 entries: 46 rows were added in review, and 13 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `claude-fable-5-2` | none stated | 65.15% | – | 1 | yes |
| `claude-opus-5-5` | none stated | 65.15% | – | 1 | yes |
| `claude-sonnet-5-5` | none stated | 64.14% | – | 2 | yes |
| `kimi-k3.1-pro` | none stated | 63.64% | – | 3 | yes |
| `gemini-4-carbon` | none stated | 63.13% | – | 4 | yes |
| `gpt-6.2-astra` | none stated | 63.13% | – | 4 | yes |
| `gemini-4-neon` | none stated | 61.62% | – | 5 | yes |
| `gpt-6.2-sol` | none stated | 60.61% | – | 6 | yes |
| `gpt-6-astra` | none stated | 59.60% | – | 7 | yes |
| `claude-fable-5-1` | none stated | 58.08% | – | 8 | yes |
| `gemini-4-argon` | none stated | 57.58% | – | 9 | yes |
| `gpt-6.1-sol` | none stated | 55.05% | – | 10 | yes |
| `gemini-4-hydrogen` | none stated | 54.04% | – | 11 | yes |
| `claude-opus-5` | none stated | 53.53% | – | 12 | yes |
| `gpt-6.1-terra` | none stated | 49.49% | – | 13 | yes |
| `muse-wonder` | none stated | 49.49% | 1 | 13 | no |
| `gpt-6-sol` | none stated | 44.44% | – | 14 | yes |
| `ergo-1.0` | none stated | 42.93% | 2 | 15 | no |
| `claude-fable-5` | none stated | 41.41% | – | 16 | yes |
| `hy4` | none stated | 39.39% | 3 | 17 | no |
| `muse-ember` | none stated | 39.39% | 3 | 17 | no |
| `glm-5.3` | none stated | 38.89% | – | 18 | yes |
| `gpt-5.6-sol` | none stated | 37.88% | – | 19 | yes |
| `glm-5.3-flash` | none stated | 37.37% | – | 20 | yes |
| `claude-haiku-5-5` | none stated | 36.36% | – | 21 | yes |
| `deepseek-v4.1-flash-1017` | none stated | 31.82% | – | 22 | yes |
| `mimo-v2.6-pro` | none stated | 31.31% | 4 | 23 | no |
| `grok-4.7` | none stated | 28.79% | – | 24 | yes |
| `mistral-large-4-0` | none stated | 26.26% | 5 | 25 | no |
| `minimax-m3.1-flash` | none stated | 25.25% | 6 | 26 | no |
| `mimo-v2.6-flash` | none stated | 24.24% | – | 27 | yes |
| `claude-opus-4-8` | none stated | 23.23% | – | 28 | yes |
| `gpt-5.6-terra` | none stated | 22.73% | – | 29 | yes |
| `ember-1` | none stated | 20.71% | – | 30 | yes |
| `deepseek-v4.1-flash` | none stated | 19.70% | – | 31 | yes |
| `gemini-3.8-flash` | none stated | 19.70% | – | 31 | yes |
| `deepseek-v4-flash-0731` | none stated | 18.69% | – | 32 | yes |
| `grok-4.6` | none stated | 17.17% | – | 33 | yes |
| `kimi-k3` | none stated | 17.17% | – | 33 | yes |
| `hy4-flash` | none stated | 15.15% | – | 34 | yes |
| `deepseek-v4-pro-0813` | none stated | 14.14% | 7 | 35 | no |
| `gpt-6-luna` | none stated | 13.64% | – | 36 | yes |
| `inkling-2-small` | none stated | 12.63% | 8 | 37 | no |
| `gemini-3.7-flash` | none stated | 12.12% | – | 38 | yes |
| `gpt-5.6-luna` | none stated | 11.62% | – | 39 | yes |
| `deepseek-v4-pro` | none stated | 11.11% | – | 40 | yes |
| `claude-sonnet-5` | none stated | 10.61% | – | 41 | yes |
| `muse-spark-1.3` | none stated | 10.61% | – | 41 | yes |
| `grok-4.5` | none stated | 8.59% | 9 | 42 | no |
| `inkling-2-mini` | none stated | 6.57% | 10 | 43 | no |
| `muse-spark-open` | none stated | 6.57% | 10 | 43 | no |
| `gemini-3.5-flash` | none stated | 6.06% | – | 44 | yes |
| `beam-1.0-501b-a23b` | none stated | 4.04% | – | 45 | yes |
| `gemini-3.1-pro-preview` | none stated | 2.52% | – | 46 | yes |
| `gpt-5.4-mini` | none stated | 2.52% | – | 46 | yes |
| `minimax-m3` | none stated | 1.01% | – | 47 | yes |
| `inkling` | none stated | 0.51% | 11 | 48 | no |
| `inkling-small` | none stated | 0.00% | – | 49 | yes |
| `nemotron-3.5-super-vl` | none stated | 0.00% | – | 49 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "row 11 Wonder Full", "row 18 Qwen 4 Max", "row 19 MiniMax-M4", "row 26 Qwen 3.8 Max 0902", "row 30 Qwen 3.8 Max", "row 32 Step 5 Preview", "row 35 Mistral Large 4 Preview", "row 38 Muse Spark 1.3 Max", "row 58 Hy4 Preview", "row 62 Muse Spark 1.2", "row 64 Mercury 3", "row 69 MiMo V2.5 Pro", "row 72 Mercury 2.5".

#### Vals AI: Terminal-Bench 2.1 leaderboard

The group now holds 60 entries: 51 rows were added in review, and 9 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `claude-opus-5-5` | none stated | 87.64% | – | 1 | yes |
| `gpt-6-astra` | none stated | 87.27% | – | 2 | yes |
| `gpt-5.6-sol` | none stated | 85.77% | – | 3 | yes |
| `claude-fable-5-1` | none stated | 85.02% | – | 4 | yes |
| `claude-opus-5` | none stated | 84.64% | – | 5 | yes |
| `claude-sonnet-5-5` | none stated | 83.15% | – | 6 | yes |
| `gpt-6-sol` | none stated | 83.15% | – | 6 | yes |
| `gemini-3.8-flash` | none stated | 81.27% | – | 7 | yes |
| `kimi-k3` | none stated | 80.90% | – | 8 | yes |
| `claude-fable-5` | none stated | 80.52% | – | 9 | yes |
| `gpt-5.6-luna` | none stated | 79.03% | – | 10 | yes |
| `grok-4.6` | none stated | 78.28% | – | 11 | yes |
| `gemini-3.7-flash` | none stated | 77.53% | – | 12 | yes |
| `gpt-5.6-terra` | none stated | 77.53% | – | 12 | yes |
| `gpt-5.5` | none stated | 76.40% | – | 13 | yes |
| `mimo-v2.6-flash` | none stated | 76.40% | – | 13 | yes |
| `claude-sonnet-5` | none stated | 74.53% | – | 14 | yes |
| `deepseek-v4.1-flash` | none stated | 74.53% | – | 14 | yes |
| `gemini-3.5-flash` | none stated | 74.16% | – | 15 | yes |
| `gemini-3.6-flash` | none stated | 73.78% | – | 16 | yes |
| `grok-4.7` | none stated | 73.41% | – | 17 | yes |
| `gpt-6-luna` | none stated | 73.03% | – | 18 | yes |
| `muse-spark-1.3` | none stated | 72.28% | – | 19 | yes |
| `claude-opus-4-8` | none stated | 71.91% | – | 20 | yes |
| `glm-5.3` | none stated | 71.54% | – | 21 | yes |
| `gemini-3.1-pro-preview` | none stated | 70.79% | – | 22 | yes |
| `claude-opus-4-8` | none stated | 69.66% | – | 23 | yes |
| `claude-opus-4-7` | none stated | 68.54% | – | 24 | yes |
| `glm-5.2` | none stated | 67.79% | 1 | 25 | no |
| `grok-4.5` | none stated | 67.79% | 1 | 25 | no |
| `mimo-v2.6-pro` | none stated | 67.79% | 1 | 25 | no |
| `deepseek-v4-flash-0731` | none stated | 67.04% | – | 26 | yes |
| `kimi-k2.7-code` | none stated | 67.04% | 2 | 26 | no |
| `glm-5.3-flash` | none stated | 62.92% | – | 27 | yes |
| `qwen3.8-27b` | none stated | 58.43% | – | 28 | yes |
| `gemini-4-argon` | none stated | 57.68% | – | 29 | yes |
| `claude-sonnet-4-6` | none stated | 57.30% | – | 30 | yes |
| `gpt-5.5` | none stated | 57.30% | – | 30 | yes |
| `gpt-5.5` | none stated | 57.30% | – | 30 | yes |
| `inkling-small` | none stated | 55.06% | – | 31 | yes |
| `deepseek-v4-pro-0813` | none stated | 54.68% | 3 | 32 | no |
| `gpt-5.4-mini` | none stated | 54.68% | – | 32 | yes |
| `gemini-3-flash-preview` | none stated | 53.93% | – | 33 | yes |
| `kimi-k2.6` | none stated | 53.56% | – | 34 | yes |
| `minimax-m3` | none stated | 53.56% | – | 34 | yes |
| `nemotron-3-ultra-550b-a55b` | none stated | 50.94% | 4 | 35 | no |
| `deepseek-v4-pro` | none stated | 50.19% | – | 36 | yes |
| `gemini-3.5-flash-lite` | none stated | 50.19% | – | 36 | yes |
| `ling-3.0-flash` | none stated | 50.19% | – | 36 | yes |
| `minimax-m2.7` | none stated | 48.69% | 5 | 37 | no |
| `inkling` | none stated | 47.57% | 6 | 38 | no |
| `grok-4.20` | `reasoning` | 44.20% | – | 39 | yes |
| `claude-haiku-4-5` | `thinking` | 43.82% | – | 40 | yes |
| `grok-4.3` | none stated | 41.95% | – | 41 | yes |
| `kimi-k2.5` | none stated | 41.95% | – | 41 | yes |
| `gpt-5.4-nano` | none stated | 41.57% | – | 42 | yes |
| `mistral-medium-3.5` | none stated | 38.95% | 7 | 43 | no |
| `gemini-3.1-flash-lite-preview` | none stated | 34.08% | – | 44 | yes |
| `command-a-plus` | none stated | 17.60% | – | 45 | yes |
| `nemotron-3.5-lightning` | none stated | 10.86% | – | 46 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "row 12 Muse Spark 1.3 Max", "row 29 Muse Spark 1.2", "row 30 Muse Spark 1.1", "row 35 Qwen 3.8 Max", "row 39 Qwen 3.7 Max", "row 40 MiMo V2.5", "row 41 Composer 2.5", "row 47 MiMo V2.5 Pro", "row 48 GLM 5.1", "row 50 Hy4 Preview", "row 56 Qwen 3.6 Plus", "row 57 Qwen 3.7 Plus", "row 61 Ling 3.0 Flash Fin", "row 71 Mercury 2.5", "row 73 Laguna M.1", "row 74 Laguna XS.2".

#### Vals AI Code Migration v1.1 leaderboard

The group now holds 26 entries: 7 rows were added in review, and 3 earlier rows changed rank.

| Model | Effort | Score | Rank before review | Rank now | Added in review |
| --- | --- | --- | --- | --- | --- |
| `claude-sonnet-5-5` | none stated | 86.88% | 1 | 1 | no |
| `claude-fable-5-2` | none stated | 83.27% | 2 | 2 | no |
| `claude-opus-5-5` | none stated | 81.01% | 3 | 3 | no |
| `gpt-6-astra` | none stated | 80.58% | 4 | 4 | no |
| `gpt-6.1-sol` | none stated | 77.32% | 5 | 5 | no |
| `muse-wonder` | none stated | 72.36% | 6 | 6 | no |
| `gemini-4-argon` | none stated | 70.80% | 7 | 7 | no |
| `deepseek-v4.1-flash-1017` | none stated | 67.52% | 8 | 8 | no |
| `deepseek-v4.1-flash` | none stated | 58.94% | 9 | 9 | no |
| `glm-5.3` | none stated | 55.07% | 10 | 10 | no |
| `grok-4.7` | none stated | 53.22% | 11 | 11 | no |
| `claude-haiku-5-5` | none stated | 52.36% | 12 | 12 | no |
| `deepseek-v4-pro-0813` | none stated | 51.99% | 13 | 13 | no |
| `glm-5.3-flash` | none stated | 51.65% | 14 | 14 | no |
| `mimo-v2.6-pro` | none stated | 48.79% | 15 | 15 | no |
| `gpt-6-luna` | none stated | 46.67% | 16 | 16 | no |
| `mimo-v2.6-flash` | none stated | 39.55% | – | 17 | yes |
| `gemini-3.8-flash` | none stated | 38.65% | 17 | 18 | no |
| `kimi-k3` | none stated | 28.59% | 18 | 19 | no |
| `muse-spark-open` | none stated | 26.89% | – | 20 | yes |
| `inkling-2-mini` | none stated | 23.16% | – | 21 | yes |
| `beam-1.0-501b-a23b` | none stated | 22.85% | – | 22 | yes |
| `minimax-m3` | none stated | 20.90% | 19 | 23 | no |
| `nemotron-3.5-super-vl` | none stated | 16.44% | – | 24 | yes |
| `inkling-small` | none stated | 10.43% | – | 25 | yes |
| `inkling` | none stated | 8.82% | – | 26 | yes |

Rows left out, because no harness lists the model or the name does not fix one model: "row 9 Wonder Full", "row 11 Qwen 3.8 Max 0902", "row 12 MiniMax-M4", "row 19 Step 5 Preview", "row 21 Hy4 Preview", "row 23 Mercury 3".

### Two papers that have newer versions

The DepBench entries cite <https://arxiv.org/abs/2608.30300>, which now serves version 3, revised 2026-11-23. The DDBench entries cite <https://arxiv.org/abs/2608.14863>, which now serves version 2, revised 2026-11-07. The drafts used version 1 of each. Every claim from the two papers now names its version, and each entry's `published` is its version's date. Five claims changed their numbers, and the DepBench time limit is 60 minutes in version 3. The ranks did not change.

| Source | Model | Rank | Old claim | New claim |
| --- | --- | --- | --- | --- |
| DepBench dependency-upgrade study (arXiv 2608.30300) | `gpt-5.5` | 1 | DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): GPT-5.5 solves 104 of 203 (51.2%) in its best harness, Codex. In Claude Code it solves 71 of 203. The paper says the spread between Codex and Claude Code is 33 tasks for GPT-5.5. The page states no effort. | DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): GPT-5.5 solves 100 of 203 (49.3%) in its best harness, Copilot CLI. It solves 99 in Codex, 81 in OpenCode and 70 in Claude Code. The paper says the harness spread for GPT-5.5 is 30 tasks. The page states no effort. |
| DepBench dependency-upgrade study (arXiv 2608.30300) | `claude-opus-4-8` | 2 | DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): Claude Opus 4.8 solves 83 of 203 (40.9%) in its best harness, Copilot CLI. In Claude Code it solves 79 of 203. The paper says the spread between Copilot CLI and Claude Code is 4 tasks for Claude Opus 4.8. The page states no effort. | DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): Claude Opus 4.8 solves 88 of 203 (43.3%) in its best harness, Copilot CLI. It solves 84 in Claude Code and 79 in OpenCode. The paper says the harness spread for Claude Opus 4.8 is 9 tasks. The page states no effort. |
| DepBench dependency-upgrade study (arXiv 2608.30300) | `gemini-3.5-flash` | 3 | DepBench (203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 30 minutes a task): Gemini 3.5 Flash solves 53 of 203 (26.1%) in its best harness, Claude Code. It solves 51 of 203 in OpenCode and 52 in Copilot CLI. The paper says the spread between OpenCode and Claude Code is 2 tasks for Gemini. The page states no effort. | DepBench, version 3 of the paper (revised 2026-11-23; 203 real dependency-upgrade tasks in npm, Maven, Go, Cargo and Python, graded by hidden tests, 60 minutes a task): Gemini 3.5 Flash solves 57 of 203 (28.1%) in its two best harnesses, Claude Code and Copilot CLI. It solves 53 in OpenCode. The paper says the harness spread for Gemini is 4 tasks. The page states no effort. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `claude-opus-4-6` | 1 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Claude Opus 4.6 passes 67.7% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Claude Opus 4.6 passes 51.6% from the symptom alone and 64.5% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `gpt-5.4-mini` | 2 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-5.4 mini passes 45.2% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-5.4 mini passes 45.2% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `claude-sonnet-4-6` | 3 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Claude Sonnet 4.6 passes 41.9% from the symptom alone and 61.3% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Claude Sonnet 4.6 passes 41.9% from the symptom alone and 58.1% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `gpt-5.4` | 3 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-5.4 passes 41.9% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-5.4 passes 41.9% from the symptom alone and 67.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `kimi-k2.5` | 4 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Kimi K2.5 passes 32.3% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Kimi K2.5 passes 32.3% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `glm-5` | 5 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GLM-5 passes 29.0% from the symptom alone and 45.2% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GLM-5 passes 29.0% from the symptom alone and 45.2% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `gemma-4-31b-it` | 6 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): Gemma 4 31B, self-hosted passes 19.4% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): Gemma 4 31B, self-hosted passes 19.4% from the symptom alone and 38.7% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `glm-4.7` | 7 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GLM-4.7 passes 9.7% from the symptom alone and 48.4% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GLM-4.7 passes 9.7% from the symptom alone and 48.4% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |
| DDBench distributed-system repair study (arXiv 2608.14863) | `gpt-oss-120b` | 8 | DDBench (tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent; models measured in August 2026): GPT-OSS 120B, self-hosted passes 6.5% from the symptom alone and 29.0% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. | DDBench, version 2 of the paper (revised 2026-11-07; tier 1: 31 bugs in distributed systems whose repair hinges on cross-process causality, concurrency and protocol invariants; hidden reproduction test; mini-swe-agent): GPT-OSS 120B, self-hosted passes 6.5% from the symptom alone and 29.0% when given extra debug context. The four concurrency-hazard bugs gain the most from debug context, but no per-model concurrency figure is given. |

### Efforts the page does not state

| Source | Model | Old effort | New effort | Why |
| --- | --- | --- | --- | --- |
| Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `kimi-k3.1-pro` | `max` | none stated | the row's label shows no effort; only a hidden data field says `max` |
| Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `kimi-k3.1-pro` | `max` | none stated | the row's label shows no effort; only a hidden data field says `max` |
| DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `deepseek-v4-flash-0731` | `max` | none stated | the card states max effort only for DeepSeek-V4-Pro-0813, not for this column |
| DeepSeek-V4-Pro-0813 model card: DeepSWE | `deepseek-v4-flash-0731` | `max` | none stated | the card states max effort only for DeepSeek-V4-Pro-0813, not for this column |
| Terminal-Bench 4.1 leaderboard | `glm-5.3-flash` | `none` | none stated | fix round 2: the visible table shows only GLM-5.3-Flash at max; only hidden page data names this row's effort |

The GLM-5.3-Flash entry also gained a sentence that says its row comes from the page's data. Its score and rank did not change.

### Phrases the page does not hold, and a url

| Source | Model | Old | New |
| --- | --- | --- | --- |
| Kimi K2.7 Code release page: Kimi Code Bench v2 | `kimi-k2.7-code` | Kimi Code Bench v2 (Moonshot in-house coding-agent benchmark): Kimi K2.7 Code 62.0, up from K2.6 at 50.9. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. The benchmark is in-house and Moonshot says it covers 10+ languages and production-style tasks. | Kimi Code Bench v2 (Moonshot in-house coding-agent benchmark): Kimi K2.7 Code 62.0, up from K2.6 at 50.9. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. The page says Kimi Code Bench v2 is an in-house benchmark developed by Moonshot AI. |
| Kimi K2.7 Code release page: Program Bench | `gpt-5.5` | Program Bench (recreate a program from its binary and docs; vendor-reported): GPT-5.5 69.1. Added for comparison with the target model(s) of this page. | Program Bench (vendor-reported; the page does not describe the benchmark): GPT-5.5 69.1. Added for comparison with the target model(s) of this page. |
| Kimi K2.7 Code release page: Program Bench | `claude-opus-4-8` | Program Bench (recreate a program from its binary and docs; vendor-reported): Opus 4.8 63.8. Added for comparison with the target model(s) of this page. | Program Bench (vendor-reported; the page does not describe the benchmark): Opus 4.8 63.8. Added for comparison with the target model(s) of this page. |
| Kimi K2.7 Code release page: Program Bench | `kimi-k2.7-code` | Program Bench (recreate a program from its binary and docs; vendor-reported): Kimi K2.7 Code 53.6, up from K2.6 at 48.3. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. | Program Bench (vendor-reported; the page does not describe the benchmark): Kimi K2.7 Code 53.6, up from K2.6 at 48.3. Kimi K2.7 Code and K2.6 ran in Kimi Code CLI with thinking on; GPT-5.5 ran in Codex at xhigh and Opus 4.8 in Claude Code at xhigh. Moonshot's own run. |
| Kimi K2.7 Code release page: Program Bench | `kimi-k2.6` | Program Bench (recreate a program from its binary and docs; vendor-reported): Kimi K2.6 48.3. Added for comparison with the target model(s) of this page. | Program Bench (vendor-reported; the page does not describe the benchmark): Kimi K2.6 48.3. Added for comparison with the target model(s) of this page. |
| Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `gemini-3-flash-preview` | Spaghetti Bench (39 Java concurrency bugs, Fray as the final check, OpenHands scaffold, February 2026): Gemini 3 Flash Preview fixes 3.6% of the 11 real Kafka race bugs and 77.1% of the 28 small bugs on one try with default tools. The blog text has no row for this model, so the numbers come from the leaderboard data file. (url https://pastalab.org/spaghetti-bench/blog.html) | Spaghetti Bench (39 Java concurrency bugs, Fray as the final check, OpenHands scaffold, February 2026): Gemini 3 Flash Preview fixes 3.6% of the 11 real Kafka race bugs and 77.1% of the 28 small bugs on one try with default tools. The blog's tables have no row for this model. The numbers come from the leaderboard's data file, which this entry's url points to: 'Gemini 3.0 Flash', real-world pass1_rate 3.64 and sctbench 77.14. (url https://pastalab.org/spaghetti-bench/leaderboard_data.json) |

### Model ids renamed to the ids pi lists

With the old ids, `teamwire models --harness pi --for contained_feature` showed these entries under "Models this harness does not reach". After the rename, the same command and the commands for `judgement`, `read_only_survey` and `concurrency_data_loss` show all of them as reached.

| Source | Class | Effort | Rank | Old id | New id |
| --- | --- | --- | --- | --- | --- |
| SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | none stated | 10 | `qwen3-coder-480b-a35b` | `qwen3-coder` |
| Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `high` | 14 | `mistral-large-4` | `mistral-large-4-0` |
| IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `no reasoning` | 44 | `mistral-large-4` | `mistral-large-4-0` |
| Terminal-Bench 4.1 leaderboard | `contained_feature` | `max` | 36 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `medium` | 29 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `high` | 36 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `medium` | 40 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `high` | 22 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `medium` | 30 | `mistral-large-4` | `mistral-large-4-0` |
| Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | none stated | 25 | `mistral-large-4` | `mistral-large-4-0` |
| Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | none stated | 1 | `mistral-large-4` | `mistral-large-4-0` |
| Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | none stated | 4 | `qwen3-coder-480b-a35b` | `qwen3-coder` |
| Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `high` | 20 | `mistral-large-4` | `mistral-large-4-0` |
| Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `high` | 17 | `mistral-large-4` | `mistral-large-4-0` |

### Second review round

A closer checked the first round's changes on 2026-12-04 and reported two more findings. Both held against their pages.

- On the three Vals boards, the row named "DeepSeek V4" links to Vals' model page `deepseek_deepseek-v4-pro`. The boards' other DeepSeek rows link to their own pages, such as `deepseek_deepseek-v4-pro-0813`. Pi lists `deepseek-v4-pro`, so the lead ruled that the three rows go in. They had been left out as "Pro or Flash".
- One Terminal-Bench 4.1 entry took effort `none` from hidden page data only. Its effort is now empty, by the rule this note states.

| Source | Board row | Score | Rank now |
| --- | --- | --- | --- |
| Vals AI: SWE-bench Verified leaderboard | 36 | 77.40% | 26 |
| Vals AI: Terminal-Bench 4.0 leaderboard | 54 | 11.11% | 40 |
| Vals AI: Terminal-Bench 2.1 leaderboard | 62 | 50.19% | 36 |

On SWE-bench Verified and Terminal-Bench 2.1 the new row ties an existing score, so no other rank moved. On Terminal-Bench 4.0, every entry below 11.11% moved down one rank. The table for each board above shows the ranks as they are now.

### Repeated keys

The note first said six keys appear twice. Ten keys repeat, as the section "What changed" lists. The lead ruled that they stay, because each claim names a different harness.

## Every draft and what happened to it

Each table covers one report. "Applied" means the draft went in as drafted. "Changed" means it went in after the change the section "Drafts changed before they went in" names. "Left out" means it did not go in. The rank is the entry's rank in the file now.

### The srcboards report

| Draft | Source | Class | Model | Effort | Rank | Outcome |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Aider polyglot leaderboard | `mechanical_edit` | `o3-pro` | `high` | 3 | applied |
| 1 | Aider polyglot leaderboard | `mechanical_edit` | `o3` | `high` | 4 | applied |
| 2 | Aider polyglot leaderboard | `mechanical_edit` | `o3` | none stated | 5 | applied |
| 3 | Aider polyglot leaderboard | `mechanical_edit` | `deepseek-r1-0528` | none stated | 8 | applied |
| 4 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4.1` | none stated | 13 | applied |
| 5 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4.1-mini` | none stated | 16 | applied |
| 6 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4.1-nano` | none stated | 20 | applied |
| 7 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4o-2024-08-06` | none stated | 17 | applied |
| 8 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4o-2024-11-20` | none stated | 18 | applied |
| 9 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-4o-mini-2024-07-18` | none stated | 22 | applied |
| 10 | Aider polyglot leaderboard | `mechanical_edit` | `gpt-oss-120b` | `high` | 14 | applied |
| 11 | Aider polyglot leaderboard | `mechanical_edit` | `llama-4-maverick` | none stated | 19 | applied |
| 12 | Aider polyglot leaderboard | `mechanical_edit` | `gemma-3-27b-it` | none stated | 21 | applied |
| 13 | SWE-bench Verified bash-only leaderboard | `contained_feature` | `gemini-3-flash-preview` | `high` | 2 | changed |
| 14 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `gemini-3.1-pro-preview` | `thinking` | 3 | changed |
| 15 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `gemini-3-flash-preview` | none stated | 12 | changed |
| 16 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `gpt-oss-120b` | none stated | 14 | applied |
| 17 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `gemma-3-27b-it` | none stated | 16 | applied |
| 18 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `glm-4.6` | none stated | 17 | applied |
| 19 | SWE-Bench Pro public leaderboard (Scale) | `contained_feature` | `llama-4-maverick` | none stated | 18 | applied |
| 20 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `gemini-4-argon` | `high` | 3 | applied |
| 21 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `muse-wonder` | `xhigh` | 4 | applied |
| 22 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `inkling-2-small` | `xhigh` | 7 | applied |
| 23 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `minimax-m3.1-flash` | `xhigh` | 8 | applied |
| 24 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `muse-spark-open` | `xhigh` | 11 | applied |
| 25 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `gemini-3.8-flash` | `high` | 13 | applied |
| 26 | SWE-Bench Pro V2 HARD leaderboard (Scale) | `contained_feature` | `inkling` | `xhigh` | 14 | applied |
| 27 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `gemini-4-argon` | `high` | 2 | applied |
| 28 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `muse-wonder` | `xhigh` | 7 | applied |
| 29 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `inkling-2-small` | `xhigh` | 5 | applied |
| 30 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `minimax-m3.1-flash` | `xhigh` | 8 | applied |
| 31 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `muse-spark-open` | `xhigh` | 13 | applied |
| 32 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `gemini-3.8-flash` | `high` | 14 | applied |
| 33 | SWE-Bench Pro V2 Full leaderboard (Scale) | `contained_feature` | `inkling` | `xhigh` | 17 | applied |
| 34 | SWE Atlas Codebase QnA leaderboard (Scale) | `read_only_survey` | `glm-5.2` | none stated | 5 | applied |
| 35 | SWE Atlas Codebase QnA leaderboard (Scale) | `read_only_survey` | `gemini-3.1-pro-preview` | none stated | 17 | changed |
| 36 | SWE Atlas Codebase QnA leaderboard (Scale) | `read_only_survey` | `gemini-3-flash-preview` | none stated | 20 | changed |
| 37 | SWE Atlas Refactoring leaderboard (Scale) | `cross_cutting` | `gemini-3.8-flash` | none stated | 7 | applied |
| 38 | SWE Atlas Refactoring leaderboard (Scale) | `cross_cutting` | `glm-5.2` | none stated | 9 | applied |
| 39 | SWE Atlas Refactoring leaderboard (Scale) | `cross_cutting` | `gemini-3.1-pro-preview` | none stated | 11 | changed |
| 40 | SWE Atlas Refactoring leaderboard (Scale) | `cross_cutting` | `gemini-3-flash-preview` | none stated | 16 | changed |
| 41 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `gemini-4-hydrogen` | `high` | 13 | applied |
| 42 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `gemini-4-argon` | `high` | 14 | applied |
| 43 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `muse-wonder` | `xhigh` | 23 | applied |
| 44 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `glm-5.3-flash` | `max` | 32 | applied |
| 45 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `glm-5.3-flash` | none stated | 33 | changed |
| 46 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `deepseek-v4.1-flash-1017` | `max` | 30 | applied |
| 47 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `hy4` | `max` | 31 | applied |
| 48 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `hy4-flash` | `none` | 51 | applied |
| 49 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `muse-ember` | `xhigh` | 35 | applied |
| 50 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `mistral-large-4-0` | `max` | 36 | changed |
| 51 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `mimo-v2.6-pro` | `none` | 37 | applied |
| 52 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `mimo-v2.6-flash` | `none` | 45 | applied |
| 53 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `kimi-k3.1-pro` | `max` | 10 | applied |
| 54 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `ember-1` | `none` | 40 | applied |
| 55 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `grok-4.5` | `high` | 49 | applied |
| 56 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `gemini-3.8-flash` | `high` | 43 | applied |
| 57 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `gemini-3.7-flash` | `high` | 49 | applied |
| 58 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `gemini-3.1-pro-preview` | `high` | 55 | changed |
| 59 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `muse-spark-1.3` | `xhigh` | 47 | applied |
| 60 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `inkling-2-small` | `xhigh` | 48 | applied |
| 61 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `inkling-small` | `none` | 57 | applied |
| 62 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `inkling` | `none` | 59 | applied |
| 63 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `minimax-m3` | `none` | 52 | applied |
| 64 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `deepseek-v4-pro-0813` | `max` | 53 | applied |
| 65 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `beam-1.0-501b-a23b` | `none` | 54 | changed |
| 66 | Terminal-Bench 4.1 leaderboard | `contained_feature` | `nemotron-3.5-super-vl` | `none` | 58 | applied |
| 67 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-opus-5` | `low` | 3 | applied |
| 68 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-sonnet-5-5` | `default (no effort parameter)` | 4 | applied |
| 69 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-sonnet-5-5` | `xhigh` | 5 | applied |
| 70 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-spark-1.3` | `default (no effort parameter)` | 6 | applied |
| 71 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `grok-4.7` | `default (no effort parameter)` | 7 | applied |
| 72 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-spark-1.3` | `low` | 9 | applied |
| 73 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-spark-1.3` | `xhigh` | 9 | applied |
| 74 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-opus-5` | `xhigh` | 10 | applied |
| 75 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `grok-4.7` | `xhigh` | 11 | applied |
| 76 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-opus-5` | `default (no effort parameter)` | 12 | applied |
| 77 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-wonder` | `low` | 13 | applied |
| 78 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-wonder` | `default (no effort parameter)` | 16 | applied |
| 79 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `kimi-k3` | `default (no effort parameter)` | 19 | applied |
| 80 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `kimi-k3` | `low` | 20 | applied |
| 81 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `muse-wonder` | `xhigh` | 21 | applied |
| 82 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `deepseek-v4.1-flash` | `low` | 22 | applied |
| 83 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-haiku-5-5` | `xhigh` | 27 | applied |
| 84 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `deepseek-v4-pro` | `low` | 28 | applied |
| 85 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-sonnet-5` | `xhigh` | 29 | applied |
| 86 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `glm-5.3` | `low` | 30 | applied |
| 87 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `gpt-5.6-terra` | `xhigh` | 31 | applied |
| 88 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `minimax-m3` | `low` | 34 | applied |
| 89 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-haiku-5-5` | `low` | 35 | applied |
| 90 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-sonnet-5` | `default (no effort parameter)` | 36 | applied |
| 91 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `minimax-m3` | `xhigh` | 37 | applied |
| 92 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `gpt-5.6-terra` | `default (no effort parameter)` | 40 | applied |
| 93 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `gpt-5.6-terra` | `low` | 41 | applied |
| 94 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `gpt-6-luna` | `default (no effort parameter)` | 42 | applied |
| 95 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `gpt-6-luna` | `low` | 43 | applied |
| 96 | IronBee raw LLM code review benchmark (Martian Code Review Bench offline set) | `judgement` | `claude-sonnet-5` | `low` | 45 | applied |
| 97 | Qodo: Which LLM should review your code? | `judgement` | `claude-haiku-4-5` | `high` | 11 | applied |
| 98 | Qodo: Which LLM should review your code? | `judgement` | `mistral-medium-3.5` | `medium (as sent)` | 12 | applied |
| 99 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `mistral-large-4-0` | `medium` | 29 | changed |
| 100 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `beam-1.0-501b-a23b` | none stated | 32 | changed |
| 101 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `glm-5.3-flash` | `max` | 18 | applied |
| 102 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `glm-5.3-flash` | `max` | 16 | applied |
| 103 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `muse-ember` | `max` | 20 | applied |
| 104 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `gpt-6-luna` | `max` | 34 | applied |
| 105 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `glm-5.3-flash` | `max` | 27 | applied |
| 106 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `muse-spark-1.3` | `max` | 15 | applied |
| 107 | Artificial Analysis Coding Agent Index: SWE-Atlas-QnA-AA | `read_only_survey` | `muse-wonder` | `max` | 9 | applied |
| 108 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `gemini-4-neon` | `xhigh` | 6 | applied |
| 109 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `mistral-large-4-0` | `high` | 36 | changed |
| 110 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `grok-4.7` | `xhigh` | 23 | applied |
| 111 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-2` | `xhigh` | 1 | applied |
| 112 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `glm-5.3` | `max` | 33 | applied |
| 113 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `kimi-k3.1-pro` | none stated | 31 | applied |
| 114 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `mistral-large-4-0` | `medium` | 40 | changed |
| 115 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `beam-1.0-501b-a23b` | none stated | 42 | changed |
| 116 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `glm-5.3-flash` | `max` | 39 | applied |
| 117 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `gemini-4-hydrogen` | `xhigh` | 18 | applied |
| 118 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-2` | `max` | 4 | applied |
| 119 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-2` | `medium` | 20 | applied |
| 120 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `muse-ember` | `max` | 34 | applied |
| 121 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-2` | `low` | 22 | applied |
| 122 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-2` | `high` | 2 | applied |
| 123 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `gemini-4-argon` | `high` | 26 | applied |
| 124 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `gemini-4-carbon` | `high` | 17 | applied |
| 125 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `glm-5.3-flash` | `max` | 37 | applied |
| 126 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `gpt-6-luna` | `max` | 30 | applied |
| 127 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `glm-5.3-flash` | `max` | 41 | applied |
| 128 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-fable-5-1` | `max` | 21 | applied |
| 129 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-haiku-5-5` | `max` | 29 | applied |
| 130 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-opus-5-5` | `max` | 3 | applied |
| 131 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `claude-sonnet-5-5` | `max` | 15 | applied |
| 132 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `deepseek-v4.1-flash-1017` | `max` | 35 | applied |
| 133 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `muse-spark-1.3` | `max` | 32 | applied |
| 134 | Artificial Analysis Coding Agent Index: FrontierCode-AA 2.0 | `contained_feature` | `muse-wonder` | `max` | 27 | applied |
| 135 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `gemini-4-neon` | `xhigh` | 3 | applied |
| 136 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `mistral-large-4-0` | `high` | 22 | changed |
| 137 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `grok-4.7` | `xhigh` | 25 | applied |
| 138 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-2` | `xhigh` | 5 | applied |
| 139 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `glm-5.3` | `max` | 24 | applied |
| 140 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `kimi-k3.1-pro` | none stated | 1 | applied |
| 141 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `mistral-large-4-0` | `medium` | 30 | changed |
| 142 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `beam-1.0-501b-a23b` | none stated | 34 | changed |
| 143 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `glm-5.3-flash` | `max` | 22 | applied |
| 144 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `gemini-4-hydrogen` | `xhigh` | 9 | applied |
| 145 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-2` | `max` | 7 | applied |
| 146 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-2` | `medium` | 10 | applied |
| 147 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `muse-ember` | `max` | 21 | applied |
| 148 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-2` | `low` | 16 | applied |
| 149 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-2` | `high` | 5 | applied |
| 150 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `gemini-4-argon` | `high` | 13 | applied |
| 151 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `gemini-4-carbon` | `high` | 4 | applied |
| 152 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `gpt-6-luna` | `max` | 32 | applied |
| 153 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `glm-5.3-flash` | `max` | 29 | applied |
| 154 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-fable-5-1` | `max` | 11 | applied |
| 155 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-haiku-5-5` | `max` | 26 | applied |
| 156 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-opus-5-5` | `max` | 4 | applied |
| 157 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `claude-sonnet-5-5` | `max` | 2 | applied |
| 158 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `deepseek-v4.1-flash-1017` | `max` | 28 | applied |
| 159 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `muse-spark-1.3` | `max` | 27 | applied |
| 160 | Artificial Analysis Coding Agent Index: Terminal-Bench 4.1 (AA) | `contained_feature` | `muse-wonder` | `max` | 19 | applied |
| 161 | OpenAI Codex models guide | `mechanical_edit` | `gpt-6-luna` | `high` | 1 | changed: rewords an old entry |
| 162 | OpenAI Codex models guide | `mechanical_edit` | `gpt-6.1-sol` | `low` | 2 | applied: rewords an old entry |
| 163 | OpenAI Codex models guide | `judgement` | `gpt-6-astra` | `low` | – | applied: removes an old entry |

### The srcmodels report

| Draft | Source | Class | Model | Effort | Rank | Outcome |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `muse-wonder` | none stated | 13 | applied |
| 1 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `ergo-1.0` | none stated | 15 | applied |
| 2 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `muse-ember` | none stated | 17 | applied |
| 3 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `hy4` | none stated | 17 | applied |
| 4 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | – | left out |
| 5 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `mimo-v2.6-pro` | none stated | 23 | applied |
| 6 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `mistral-large-4-0` | none stated | 25 | changed |
| 7 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `minimax-m3.1-flash` | none stated | 26 | applied |
| 8 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `deepseek-v4-pro-0813` | none stated | 35 | applied |
| 9 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `inkling-2-small` | none stated | 37 | applied |
| 10 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `grok-4.5` | none stated | 42 | applied |
| 11 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `inkling-2-mini` | none stated | 43 | applied |
| 12 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `muse-spark-open` | none stated | 43 | applied |
| 13 | Vals AI: Terminal-Bench 4.0 leaderboard | `contained_feature` | `inkling` | none stated | 48 | applied |
| 14 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `deepseek-v4-pro-0813` | none stated | 2 | changed |
| 15 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `grok-4.5` | none stated | 12 | changed |
| 16 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | – | left out |
| 17 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `glm-5.2` | none stated | 15 | changed |
| 18 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `kimi-k2.7-code` | none stated | 23 | changed |
| 19 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `inkling` | none stated | 25 | changed |
| 20 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `minimax-m2.7` | none stated | 32 | changed |
| 21 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `nemotron-3-ultra-550b-a55b` | none stated | 40 | changed |
| 22 | Vals AI: SWE-bench Verified leaderboard | `contained_feature` | `mistral-medium-3.5` | none stated | 43 | changed |
| 23 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `grok-4.5` | none stated | 25 | changed |
| 24 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `glm-5.2` | none stated | 25 | changed |
| 25 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `mimo-v2.6-pro` | none stated | 25 | changed |
| 26 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | – | left out |
| 27 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `kimi-k2.7-code` | none stated | 26 | changed |
| 28 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `deepseek-v4-pro-0813` | none stated | 32 | changed |
| 29 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `nemotron-3-ultra-550b-a55b` | none stated | 35 | changed |
| 30 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `minimax-m2.7` | none stated | 37 | changed |
| 31 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `inkling` | none stated | 38 | changed |
| 32 | Vals AI: Terminal-Bench 2.1 leaderboard | `contained_feature` | `mistral-medium-3.5` | none stated | 43 | changed |
| 33 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `muse-wonder` | `max` | 10 | applied |
| 34 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `muse-wonder` | `max` | 14 | applied |
| 35 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `muse-ember` | `max` | 12 | applied |
| 36 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `muse-ember` | `max` | 15 | applied |
| 37 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `mimo-v2.6-pro` | none stated | 14 | applied |
| 38 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `mimo-v2.6-pro` | none stated | 19 | applied |
| 39 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `inkling-2-small` | none stated | 19 | applied |
| 40 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `inkling-2-small` | none stated | 17 | applied |
| 41 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `ergo-1.0` | none stated | 11 | applied |
| 42 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `ergo-1.0` | none stated | 12 | applied |
| 43 | Artificial Analysis evaluations: Terminal-Bench 4.1 (models run in mini-swe-agent) | `contained_feature` | `hy4` | none stated | 13 | applied |
| 44 | Artificial Analysis evaluations: FrontierCode-AA 2.0 (models) | `contained_feature` | `hy4` | none stated | 10 | applied |
| 45 | Kimi K2.7 Code release page: Kimi Code Bench v2 | `contained_feature` | `gpt-5.5` | `xhigh` | 1 | applied |
| 46 | Kimi K2.7 Code release page: Kimi Code Bench v2 | `contained_feature` | `claude-opus-4-8` | `xhigh` | 2 | applied |
| 47 | Kimi K2.7 Code release page: Kimi Code Bench v2 | `contained_feature` | `kimi-k2.7-code` | `thinking on (always)` | 3 | changed |
| 48 | Kimi K2.7 Code release page: Kimi Code Bench v2 | `contained_feature` | `kimi-k2.6` | `thinking on` | 4 | applied |
| 49 | Kimi K2.7 Code release page: Program Bench | `contained_feature` | `gpt-5.5` | `xhigh` | 1 | changed |
| 50 | Kimi K2.7 Code release page: Program Bench | `contained_feature` | `claude-opus-4-8` | `xhigh` | 2 | changed |
| 51 | Kimi K2.7 Code release page: Program Bench | `contained_feature` | `kimi-k2.7-code` | `thinking on (always)` | 3 | changed |
| 52 | Kimi K2.7 Code release page: Program Bench | `contained_feature` | `kimi-k2.6` | `thinking on` | 4 | changed |
| 53 | Qwen3.8-2.4T-A95B model card: Terminal Bench 2.1 | `contained_feature` | `gpt-5.6-sol` | `max` | 1 | applied |
| 54 | Qwen3.8-2.4T-A95B model card: Terminal Bench 2.1 | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | 2 | applied |
| 55 | Qwen3.8-2.4T-A95B model card: Terminal Bench 2.1 | `contained_feature` | `claude-opus-4-8` | none stated | 3 | applied |
| 56 | Qwen3.8-2.4T-A95B model card: Terminal Bench 2.1 | `contained_feature` | `claude-fable-5` | none stated | 3 | applied |
| 57 | Qwen3.8-2.4T-A95B model card: SWE-bench Pro | `contained_feature` | `claude-fable-5` | none stated | 1 | applied |
| 58 | Qwen3.8-2.4T-A95B model card: SWE-bench Pro | `contained_feature` | `claude-opus-4-8` | none stated | 2 | applied |
| 59 | Qwen3.8-2.4T-A95B model card: SWE-bench Pro | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | 3 | applied |
| 60 | Qwen3.8-2.4T-A95B model card: SWE-bench Pro | `contained_feature` | `gpt-5.6-sol` | `max` | 4 | applied |
| 61 | Qwen3.8-2.4T-A95B model card: DeepSWE 1.1 | `contained_feature` | `gpt-5.6-sol` | `max` | 1 | applied |
| 62 | Qwen3.8-2.4T-A95B model card: DeepSWE 1.1 | `contained_feature` | `claude-fable-5` | none stated | 2 | applied |
| 63 | Qwen3.8-2.4T-A95B model card: DeepSWE 1.1 | `contained_feature` | `claude-opus-4-8` | none stated | 3 | applied |
| 64 | Qwen3.8-2.4T-A95B model card: DeepSWE 1.1 | `contained_feature` | `qwen3.8-2.4t-a95b` | none stated | 4 | applied |
| 65 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `kimi-k3` | none stated | 1 | applied |
| 66 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `claude-fable-5` | none stated | 2 | applied |
| 67 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `deepseek-v4-pro-0813` | `max` | 3 | applied |
| 68 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `claude-opus-4-8` | none stated | 4 | applied |
| 69 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `deepseek-v4-flash-0731` | none stated | 5 | changed |
| 70 | DeepSeek-V4-Pro-0813 model card: Terminal Bench 2.1 | `contained_feature` | `glm-5.2` | none stated | 6 | applied |
| 71 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `claude-fable-5` | none stated | 1 | applied |
| 72 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `kimi-k3` | none stated | 2 | applied |
| 73 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `deepseek-v4-pro-0813` | `max` | 3 | applied |
| 74 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `claude-opus-4-8` | none stated | 4 | applied |
| 75 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `deepseek-v4-flash-0731` | none stated | 5 | changed |
| 76 | DeepSeek-V4-Pro-0813 model card: DeepSWE | `contained_feature` | `glm-5.2` | none stated | 6 | applied |
| 77 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `claude-opus-4-8` | none stated | 1 | applied |
| 78 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `glm-5.2` | none stated | 2 | applied |
| 79 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `minimax-m3` | none stated | 3 | applied |
| 80 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `gpt-5.5` | none stated | 4 | applied |
| 81 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `deepseek-v4-pro` | none stated | 5 | applied |
| 82 | GLM-5.2 model card: SWE-bench Pro | `contained_feature` | `gemini-3.1-pro-preview` | none stated | 6 | applied |
| 83 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `claude-opus-4-8` | none stated | 1 | applied |
| 84 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `gpt-5.5` | none stated | 2 | applied |
| 85 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `glm-5.2` | none stated | 3 | applied |
| 86 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `gemini-3.1-pro-preview` | none stated | 4 | applied |
| 87 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `minimax-m3` | none stated | 5 | applied |
| 88 | GLM-5.2 model card: Terminal Bench 2.1 (Terminus 2) | `contained_feature` | `deepseek-v4-pro` | none stated | 6 | applied |
| 89 | GLM-5.2 model card: DeepSWE | `contained_feature` | `gpt-5.5` | none stated | 1 | applied |
| 90 | GLM-5.2 model card: DeepSWE | `contained_feature` | `claude-opus-4-8` | none stated | 2 | applied |
| 91 | GLM-5.2 model card: DeepSWE | `contained_feature` | `glm-5.2` | none stated | 3 | applied |
| 92 | GLM-5.2 model card: DeepSWE | `contained_feature` | `minimax-m3` | none stated | 4 | applied |
| 93 | GLM-5.2 model card: DeepSWE | `contained_feature` | `gemini-3.1-pro-preview` | none stated | 5 | applied |
| 94 | GLM-5.2 model card: DeepSWE | `contained_feature` | `deepseek-v4-pro` | none stated | 6 | applied |
| 95 | Grok 4.5 launch post: Terminal Bench 2.1 | `contained_feature` | `claude-fable-5` | `max` | 1 | applied |
| 96 | Grok 4.5 launch post: Terminal Bench 2.1 | `contained_feature` | `gpt-5.5` | `xhigh` | 2 | applied |
| 97 | Grok 4.5 launch post: Terminal Bench 2.1 | `contained_feature` | `grok-4.5` | none stated | 3 | applied |
| 98 | Grok 4.5 launch post: Terminal Bench 2.1 | `contained_feature` | `claude-opus-4-8` | `max` | 4 | applied |
| 99 | Grok 4.5 launch post: Terminal Bench 2.1 | `contained_feature` | `claude-opus-4-7` | `max` | 4 | applied |
| 100 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `claude-fable-5` | `max` | 1 | applied |
| 101 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `claude-opus-4-8` | `max` | 2 | applied |
| 102 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `grok-4.5` | none stated | 3 | applied |
| 103 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `claude-opus-4-7` | `max` | 4 | applied |
| 104 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `glm-5.2` | none stated | 5 | applied |
| 105 | Grok 4.5 launch post: SWE Bench Pro | `contained_feature` | `gpt-5.5` | `xhigh` | 6 | applied |
| 106 | Grok 4.5 launch post: DeepSWE 1.1 | `contained_feature` | `claude-fable-5` | `max` | 1 | applied |
| 107 | Grok 4.5 launch post: DeepSWE 1.1 | `contained_feature` | `gpt-5.5` | `xhigh` | 2 | applied |
| 108 | Grok 4.5 launch post: DeepSWE 1.1 | `contained_feature` | `claude-opus-4-8` | `max` | 3 | applied |
| 109 | Grok 4.5 launch post: DeepSWE 1.1 | `contained_feature` | `grok-4.5` | none stated | 4 | applied |
| 110 | Grok 4.5 launch post: DeepSWE 1.1 | `contained_feature` | `glm-5.2` | none stated | 5 | applied |
| 111 | Artificial Analysis: Grok 4.5 launch article | `contained_feature` | `grok-4.5` | none stated | 1 | applied |
| 112 | Mistral: Remote agents in Vibe, powered by Mistral Medium 3.5 | `contained_feature` | `mistral-medium-3.5` | none stated | 1 | applied |
| 113 | Mistral: Devstral 2 and Vibe CLI | `contained_feature` | `devstral-2512` | none stated | 1 | applied |
| 114 | MiniMax M3.1 Flash launch post: DeepSWE v1.1 | `contained_feature` | `minimax-m3.1-flash` | none stated | 1 | applied |
| 115 | MiniMax M2.7 model card: SWE-Pro | `contained_feature` | `minimax-m2.7` | none stated | 1 | changed |
| 116 | MiniMax M2.7 model card: Terminal Bench 2 | `contained_feature` | `minimax-m2.7` | none stated | 1 | applied |
| 117 | NVIDIA Nemotron 3 Ultra launch post: Terminal-Bench 2.0 | `contained_feature` | `kimi-k2.6` | none stated | 1 | applied |
| 118 | NVIDIA Nemotron 3 Ultra launch post: Terminal-Bench 2.0 | `contained_feature` | `nemotron-3-ultra-550b-a55b` | none stated | 2 | applied |
| 119 | NVIDIA Nemotron 3 Ultra launch post: Terminal-Bench 2.0 | `contained_feature` | `qwen3.5-397b-a17b` | none stated | 3 | applied |
| 120 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `mistral-large-4-0` | none stated | 1 | changed |
| 121 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `deepseek-v4.1-flash` | none stated | 2 | changed |
| 122 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `glm-5.3` | none stated | 3 | changed |
| 123 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `kimi-k3` | none stated | 4 | changed |
| 124 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `glm-5.3-flash` | none stated | 5 | changed |
| 125 | Mistral Large 4 launch post: FrontierCode 2.0 | `contained_feature` | `beam-1.0-501b-a23b` | none stated | 6 | changed |
| 126 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `contained_feature` | `qwen3.8-flash` | none stated | – | left out |
| 127 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `contained_feature` | `qwen3.8-27b` | none stated | – | left out |
| 128 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `contained_feature` | `deepseek-v4-flash-0731` | none stated | – | left out |
| 129 | Qwen3.8-Flash-Next model card: SWE-bench Pro | `contained_feature` | `claude-opus-4-6` | `max` | – | left out |
| 130 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `contained_feature` | `qwen3.8-flash` | none stated | – | left out |
| 131 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `contained_feature` | `deepseek-v4-flash-0731` | none stated | – | left out |
| 132 | Qwen3.8-Flash-Next model card: DeepSWE 1.1 | `contained_feature` | `qwen3.8-27b` | none stated | – | left out |

### The srcthin report

| Draft | Source | Class | Model | Effort | Rank | Outcome |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `claude-sonnet-5-5` | none stated | 1 | applied |
| 1 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `claude-fable-5-2` | none stated | 2 | applied |
| 2 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `claude-opus-5-5` | none stated | 3 | applied |
| 3 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `gpt-6-astra` | none stated | 4 | applied |
| 4 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `gpt-6.1-sol` | none stated | 5 | applied |
| 5 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `muse-wonder` | none stated | 6 | applied |
| 6 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `gemini-4-argon` | none stated | 7 | applied |
| 7 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `deepseek-v4.1-flash-1017` | none stated | 8 | applied |
| 8 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `deepseek-v4.1-flash` | none stated | 9 | applied |
| 9 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `glm-5.3` | none stated | 10 | applied |
| 10 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `grok-4.7` | none stated | 11 | applied |
| 11 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `claude-haiku-5-5` | none stated | 12 | applied |
| 12 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `deepseek-v4-pro-0813` | none stated | 13 | applied |
| 13 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `glm-5.3-flash` | none stated | 14 | applied |
| 14 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `mimo-v2.6-pro` | none stated | 15 | applied |
| 15 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `gpt-6-luna` | none stated | 16 | applied |
| 16 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `gemini-3.8-flash` | none stated | 18 | applied |
| 17 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `kimi-k3` | none stated | 19 | applied |
| 18 | Vals AI Code Migration v1.1 leaderboard | `mechanical_edit` | `minimax-m3` | none stated | 23 | applied |
| 19 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6.2-astra` | `low` | 13 | applied |
| 20 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6.2-astra` | `medium` | 8 | applied |
| 21 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6.2-astra` | `high` | 7 | applied |
| 22 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6.2-astra` | `xhigh` | 4 | applied |
| 23 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6.2-astra` | `max` | 1 | applied |
| 24 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `claude-fable-5-2` | `high` | 2 | applied |
| 25 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `claude-fable-5-2` | `max` | 3 | applied |
| 26 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `claude-opus-5-5` | `low` | 16 | applied |
| 27 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `claude-opus-5-5` | `high` | 10 | applied |
| 28 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `claude-opus-5-5` | `max` | 5 | applied |
| 29 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6-astra` | `low` | 22 | applied |
| 30 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6-astra` | `high` | 14 | applied |
| 31 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gpt-6-astra` | `max` | 9 | applied |
| 32 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gemini-4-argon` | `low` | 6 | applied |
| 33 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gemini-4-argon` | `medium` | 12 | applied |
| 34 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `gemini-4-argon` | `high` | 11 | applied |
| 35 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `glm-5.3` | `low` | 23 | applied |
| 36 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `glm-5.3` | `high` | 20 | applied |
| 37 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `glm-5.3` | `max` | 17 | applied |
| 38 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `deepseek-v4.1-flash` | `low` | 15 | applied |
| 39 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `deepseek-v4.1-flash` | `high` | 18 | applied |
| 40 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `deepseek-v4.1-flash` | `max` | 19 | applied |
| 41 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `grok-4.7` | `low` | 27 | applied |
| 42 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `grok-4.7` | `high` | 24 | applied |
| 43 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `grok-4.7` | `xhigh` | 21 | applied |
| 44 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `muse-spark-1.3` | `minimal` | 28 | applied |
| 45 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `muse-spark-1.3` | `high` | 25 | applied |
| 46 | Vals AI Code Migration v1.1 leaderboard: effort chart | `mechanical_edit` | `muse-spark-1.3` | `xhigh` | 26 | applied |
| 47 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gemini-4-argon` | none stated | 1 | applied |
| 48 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `claude-opus-5-5` | none stated | 2 | applied |
| 49 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `claude-opus-5` | none stated | 3 | applied |
| 50 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gpt-6.1-sol` | none stated | 4 | applied |
| 51 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gemini-3.8-flash` | none stated | 5 | applied |
| 52 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gpt-6-astra` | none stated | 6 | applied |
| 53 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `kimi-k3` | none stated | 7 | applied |
| 54 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gemini-3.1-pro-preview` | none stated | 8 | applied |
| 55 | IBM and Kaggle: ScarfBench Java framework migration leaderboard | `mechanical_edit` | `gemma-4-26b-a4b-it` | none stated | 9 | applied |
| 56 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `claude-opus-5` | `xhigh` | 1 | applied |
| 57 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `gpt-5.6-sol` | `max` | 2 | applied |
| 58 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `kimi-k3` | `max` | 3 | applied |
| 59 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `claude-sonnet-5` | `medium` | 4 | applied |
| 60 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `gpt-5.6-luna` | `max` | 5 | applied |
| 61 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `deepseek-v4-flash` | `max` | 6 | applied |
| 62 | SWE Refactor Bench (arXiv 2608.23564) | `mechanical_edit` | `glm-5.2` | `max` | 7 | applied |
| 63 | DepBench dependency-upgrade study (arXiv 2608.30300) | `mechanical_edit` | `gpt-5.5` | none stated | 1 | changed |
| 64 | DepBench dependency-upgrade study (arXiv 2608.30300) | `mechanical_edit` | `claude-opus-4-8` | none stated | 2 | changed |
| 65 | DepBench dependency-upgrade study (arXiv 2608.30300) | `mechanical_edit` | `gemini-3.5-flash` | none stated | 3 | changed |
| 66 | RepoRescue compatibility-rescue study (arXiv 2607.01213), Java track | `mechanical_edit` | `gpt-5.2` | none stated | 1 | applied |
| 67 | RepoRescue compatibility-rescue study (arXiv 2607.01213), Java track | `mechanical_edit` | `kimi-k2.5` | none stated | 2 | applied |
| 68 | RepoRescue compatibility-rescue study (arXiv 2607.01213), Java track | `mechanical_edit` | `glm-5` | none stated | 3 | applied |
| 69 | Gemini API: Choosing a model | `mechanical_edit` | `gemini-4-hydrogen` | none stated | 1 | applied |
| 70 | Gemini API: Choosing a model | `concurrency_data_loss` | `gemini-4-carbon` | none stated | 1 | applied |
| 71 | Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | `claude-sonnet-4-5` | none stated | 1 | applied |
| 72 | Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | `claude-opus-4-5` | none stated | 2 | applied |
| 73 | Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | `gpt-5.2` | none stated | 3 | applied |
| 74 | Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | `qwen3-coder` | none stated | 4 | changed |
| 75 | Spaghetti Bench concurrency bug fixing (CMU PASTA Lab) | `concurrency_data_loss` | `gemini-3-flash-preview` | none stated | 5 | changed |
| 76 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `claude-opus-4-6` | `Adaptive High` | 1 | changed |
| 77 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `gpt-5.4-mini` | `High` | 2 | changed |
| 78 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `claude-sonnet-4-6` | `Adaptive High` | 3 | changed |
| 79 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `gpt-5.4` | `High` | 3 | changed |
| 80 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `kimi-k2.5` | none stated | 4 | changed |
| 81 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `glm-5` | `Enabled` | 5 | changed |
| 82 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `gemma-4-31b-it` | `Enabled` | 6 | changed |
| 83 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `glm-4.7` | `Enabled` | 7 | changed |
| 84 | DDBench distributed-system repair study (arXiv 2608.14863) | `concurrency_data_loss` | `gpt-oss-120b` | `Enabled` | 8 | changed |
| 85 | DistDebug-Bench leaderboard | `root_cause` | `gpt-6-astra` | `medium` | 1 | changed |
| 86 | DistDebug-Bench leaderboard | `root_cause` | `claude-opus-5-5` | `medium` | 2 | changed |
| 87 | DistDebug-Bench leaderboard | `root_cause` | `gpt-5.5` | `medium` | 3 | changed |
| 88 | DistDebug-Bench leaderboard | `root_cause` | `gpt-5.4` | `medium` | 4 | changed |
| 89 | DistDebug-Bench leaderboard | `root_cause` | `inkling-2-small` | `medium` | 5 | changed |
| 90 | DistDebug-Bench leaderboard | `root_cause` | `gpt-5.3-codex` | `medium` | 6 | changed |
| 91 | DistDebug-Bench leaderboard | `root_cause` | `kimi-k2.6` | `medium` | 7 | changed |
| 92 | DistDebug-Bench leaderboard | `root_cause` | `gpt-5.2-codex` | `medium` | 8 | changed |
| 93 | DistDebug-Bench leaderboard | `root_cause` | `deepseek-v4-flash` | `medium` | 9 | changed |
| 94 | DistDebug-Bench leaderboard | `root_cause` | `gemini-3.5-flash` | `medium` | 10 | changed |
| 95 | Free to Look, Free to Reason (arXiv 2610.35767): Codex harness | `root_cause` | `gpt-6.1-sol` | `medium` | 1 | applied |
| 96 | Free to Look, Free to Reason (arXiv 2610.35767): Codex harness | `root_cause` | `gpt-6-astra` | `xhigh` | 2 | applied |
| 97 | Free to Look, Free to Reason (arXiv 2610.35767): Codex harness | `root_cause` | `deepseek-v4.1-flash-1017` | `default` | 3 | applied |
| 98 | Free to Look, Free to Reason (arXiv 2610.35767): Codex harness | `root_cause` | `mimo-v2.6-pro` | none stated | 4 | applied |
| 99 | Free to Look, Free to Reason (arXiv 2610.35767): Codex harness | `root_cause` | `gpt-6-luna` | `medium` | 5 | applied |
| 100 | Free to Look, Free to Reason (arXiv 2610.35767): SQL agent harness | `root_cause` | `gpt-6.1-sol` | `medium` | 1 | changed |
| 101 | Free to Look, Free to Reason (arXiv 2610.35767): SQL agent harness | `root_cause` | `deepseek-v4.1-flash-1017` | `default` | 2 | changed |
| 102 | Free to Look, Free to Reason (arXiv 2610.35767): SQL agent harness | `root_cause` | `claude-haiku-5-5` | `medium` | 3 | applied |
| 103 | Free to Look, Free to Reason (arXiv 2610.35767): SQL agent harness | `root_cause` | `gpt-6-luna` | `medium` | 4 | changed |
| 104 | Free to Look, Free to Reason (arXiv 2610.35767): SQL agent harness | `root_cause` | `mimo-v2.6-pro` | none stated | 5 | changed |

## Gaps

- No benchmark in the file measures a Claude 5, GPT-6 or Gemini 4 model on
  races or data loss. Spaghetti Bench measured models in February 2026. The
  DDBench paper first appeared in August 2026, and its version 2 keeps the
  same models. The newest rows there are Claude Opus 4.6 and GPT-5.4. The Gemini guide's concurrency entry for
  Gemini 4 Carbon is advice, not a measurement.
- The RCAtlas entries diagnose incidents from telemetry, not from code. The
  `root_cause` sources that read code are DistDebug-Bench, which is new, and
  the multi-file change localization study the file already cites.
- Most new `contained_feature` sources are vendor model cards. Each is the
  vendor's own run, and the file keeps it beside the independent boards
  rather than in place of them.
