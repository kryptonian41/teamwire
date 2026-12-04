// teamwire-core::fact and teamwire-facts::read serialize two envelopes: live
// reads include evaluated status; facts.json at close contains only entries.
import { z } from "zod";
import { TEAM_NAME_RE, TicketRef } from "./teamwire.ts";

export const FactScope = z.enum(["team", "repository", "machine"]);
export const FactKind = z.enum(["fact", "decision"]);
export const FactStatus = z.enum(["current", "suspect", "contradicted", "proposed", "old", "retired", "rejected", "purged"]);
export const FactGrade = z.enum(["observed", "read", "reported", "checked"]);
const author = z.enum(["member", "lead", "user"]);
const optionalText = z.string().nullish();
const count = z.number().int().nonnegative();
export const FactId = z.string().regex(/^f\d{3,20}$/);
const evidence = z.object({
  command: optionalText, exit_code: z.number().int().nullish(), commit: optionalText, output: optionalText,
  cites: z.array(z.string()).optional(), source: optionalText,
  decided_by: z.enum(["user", "lead"]).nullish(), decided_on: optionalText,
});
const revision = z.object({
  n: count, text: z.string(), grade: FactGrade.nullish(), evidence, recheck: optionalText,
  author_kind: author, author_role: optionalText, author_team_ulid: optionalText,
  author_generation: count.nullish(), written_at: z.string(),
  anchors: z.array(z.object({ path: z.string(), blob: z.string(), commit: z.string() })),
});
const check = z.object({
  ulid: z.string(), n: count, commit_sha: optionalText, exit_code: z.number().int(), seconds: count,
  output: z.string(), anchor_blobs: z.record(z.string(), z.string()), run_by_kind: author,
  run_by_role: optionalText, run_by_team_ulid: optionalText, at: z.string(),
});
export const FactEntry = z.object({
  display_id: FactId, ulid: z.string(), kind: FactKind, scope: FactScope,
  repo_key: optionalText, repo_root: optionalText, team_name: optionalText, team_ulid: optionalText,
  refs: z.array(TicketRef), state: z.enum(["active", "proposed", "retired", "rejected", "purged"]),
  created_at: z.string(), updated_at: z.string(), retired_reason: optionalText, replaced_by: optionalText,
  purge: z.object({ by_kind: author, by_role: optionalText, at: z.string(), reason: z.string() }).nullish(),
  revisions: z.array(revision), checks: z.array(check),
});
export const ListedFact = z.object({
  display_id: FactId, kind: FactKind, scope: FactScope, status: FactStatus, grade: FactGrade.nullish(),
  text: z.string(), changed: z.array(z.string()).optional(), reason: optionalText, entry: FactEntry,
});
export const FactsView = z.object({ entries: z.array(ListedFact), errors: z.array(z.string()) });
export const FactSnapshot = z.object({ entries: z.array(FactEntry), errors: z.array(z.string()) });
export const MemoryView = FactsView.extend({ repo: z.string() });

// Only explicitly named filters become process arguments. A checkout is an
// absolute local directory, not a rev, URL, or shell expression to expand.
export const ReadContext = z.strictObject({ repo: z.string().max(4096).startsWith("/").regex(/^[^\p{Cc}]+$/u).optional() });
export const MemoryQuery = ReadContext.extend({
  grep: z.string().min(1).max(200).regex(/^[^\p{Cc}]+$/u).optional(), team: z.string().regex(TEAM_NAME_RE).optional(),
  kind: FactKind.optional(), scope: FactScope.optional(), grade: FactGrade.optional(), status: FactStatus.optional(),
});
export type MemoryQuery = z.infer<typeof MemoryQuery>;
export type FactEntry = z.infer<typeof FactEntry>;
export type ListedFact = z.infer<typeof ListedFact>;
export type MemoryView = z.infer<typeof MemoryView>;
export type FactSnapshot = z.infer<typeof FactSnapshot>;
