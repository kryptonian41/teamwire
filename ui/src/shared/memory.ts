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
const AbsolutePath = z.string().max(4096).startsWith("/").regex(/^[^\p{Cc}]+$/u);
export const ReadContext = z.strictObject({ repo: AbsolutePath.optional() });
const SearchText = z.string().min(1).max(200).regex(/^[^\p{Cc}]+$/u);

/** The stored state of an entry: the only thing a write changes (ADR 0063). */
export const StoredState = z.enum(["active", "proposed", "retired", "rejected", "purged"]);
export type StoredState = z.infer<typeof StoredState>;
/** The states the Memory page lists until the user picks others. */
export const DEFAULT_STATES: readonly StoredState[] = ["active", "proposed"];
/** The statuses only teamwire can work out, with Git, for an active entry. */
export const EVALUATED_STATUSES = ["current", "suspect", "contradicted", "old"] as const;
export const Ulid = z.string().regex(/^[0-9A-HJKMNP-TV-Z]{26}$/);
/** Where a page starts: strictly after this entry, `<updated_at>~<ulid>`. */
export const Cursor = z.string().regex(/^[0-9T:.+\-Z]{10,40}~[0-9A-HJKMNP-TV-Z]{26}$/);
/** Entries on one page of the Memory list. */
export const PAGE_SIZE = 30;

/** A comma list in a URL, an array in code; each state once. */
const StateList = z.preprocess(
  (v) => (typeof v === "string" ? v.split(",") : v),
  z.array(StoredState).min(1).max(StoredState.options.length).refine((a) => new Set(a).size === a.length, "a state is named twice"),
);

/**
 * The Memory page's filters, read by the server's facts.db reader. Every
 * value reaches SQL as a bound parameter. `repo` is `all`, `machine`, or a
 * repository key from the repository list (its shared `.git` folder).
 */
export const MemoryQuery = z.strictObject({
  repo: z.union([z.literal("all"), z.literal("machine"), AbsolutePath]).optional(),
  team: z.string().regex(TEAM_NAME_RE).optional(),
  grep: SearchText.optional(),
  kind: FactKind.optional(),
  scope: FactScope.optional(),
  grade: FactGrade.optional(),
  state: StateList.optional(),
  after: Cursor.optional(),
});
export type MemoryQueryInput = z.input<typeof MemoryQuery>;

/** The query as URL parameters, leaving out what is unset. */
export function memoryParams(q: MemoryQuery): URLSearchParams {
  const p = new URLSearchParams();
  for (const [k, v] of Object.entries(q)) {
    if (v === undefined) continue;
    p.set(k, Array.isArray(v) ? v.join(",") : String(v));
  }
  return p;
}

/**
 * One stored entry as the reader found it. `text` and `grade` are the newest
 * revision's, as teamwire shows them. `checkout` is the directory teamwire
 * runs in for this entry's status and history; null when the entry's
 * repository has no checkout left on this machine.
 */
export const MemoryRow = z.object({ entry: FactEntry, text: z.string(), grade: FactGrade.nullable(), checkout: z.string().nullable() });
/** `missing`: there is no facts.db yet, which is not an error. */
export const StoreState = z.enum(["ok", "missing"]);
export const MemoryPage = z.object({
  store: StoreState,
  entries: z.array(MemoryRow),
  /** Entries that match the filters, on every page. */
  total: count,
  /** Entries before this page. */
  offset: count,
  next: Cursor.nullable(),
  /** Null on the first page; `after: null` means the previous page is the first. */
  prev: z.object({ after: Cursor.nullable() }).nullable(),
  errors: z.array(z.string()),
});
export const MemoryRepo = z.object({
  key: z.string(), name: z.string(),
  /** The main checkout, else the newest checkout that still exists, else null. */
  checkout: z.string().nullable(), count,
});
export const MemoryRepos = z.object({ store: StoreState, repos: z.array(MemoryRepo), machine: count, total: count });
export const MemoryTeams = z.object({ store: StoreState, teams: z.array(z.object({ name: z.string().regex(TEAM_NAME_RE), count })) });
/** An active entry's evaluated status, or why there is none (`status` null). */
export const EntryStatus = z.object({
  ulid: z.string(), status: FactStatus.nullable(), grade: FactGrade.nullish(),
  changed: z.array(z.string()).optional(), reason: optionalText,
});
export const MemoryStatuses = z.object({ entries: z.array(EntryStatus) });
/** At most this many entries per status request: one page. */
export const MAX_STATUS_IDS = PAGE_SIZE;

/** The `teamwire facts list` filters the server passes; `status` may repeat. */
export const FactsListArgs = z.strictObject({
  repo: AbsolutePath, grep: SearchText.optional(), team: z.string().regex(TEAM_NAME_RE).optional(),
  kind: FactKind.optional(), scope: FactScope.optional(), grade: FactGrade.optional(),
  status: z.array(FactStatus).min(1).max(FactStatus.options.length).optional(),
});
export type MemoryQuery = z.infer<typeof MemoryQuery>;
export type FactEntry = z.infer<typeof FactEntry>;
export type ListedFact = z.infer<typeof ListedFact>;
export type MemoryView = z.infer<typeof MemoryView>;
export type MemoryRow = z.infer<typeof MemoryRow>;
export type MemoryPage = z.infer<typeof MemoryPage>;
export type MemoryRepo = z.infer<typeof MemoryRepo>;
export type MemoryRepos = z.infer<typeof MemoryRepos>;
export type MemoryTeams = z.infer<typeof MemoryTeams>;
export type EntryStatus = z.infer<typeof EntryStatus>;
export type MemoryStatuses = z.infer<typeof MemoryStatuses>;
export type FactsListArgs = z.infer<typeof FactsListArgs>;
export type FactSnapshot = z.infer<typeof FactSnapshot>;
