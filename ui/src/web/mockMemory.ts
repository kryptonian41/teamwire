import live from "../../fixtures/memory.json";
import archived from "../../fixtures/archive-memory.json";
import {
  DEFAULT_STATES, FactsView, FactSnapshot, MemoryQuery, PAGE_SIZE,
  type EntryStatus, type MemoryPage, type MemoryRepos, type MemoryRow, type MemoryStatuses, type MemoryTeams, type MemoryView,
} from "../shared/memory.ts";
import type { ArchiveEntry } from "../shared/api.ts";

const rows = FactsView.parse(live).entries;
const repo = "/work/payments";
/** The fixture's entries as the server's facts.db reader returns them: stored state, no evaluated status. */
const stored: MemoryRow[] = rows.map((f) => ({
  entry: f.entry, text: f.entry.state === "purged" ? "" : f.text, grade: f.grade ?? null,
  checkout: f.entry.repo_key ? (f.entry.repo_root ?? null) : repo,
}));
export const memoryArchives: ArchiveEntry[] = ["2026-12-01", "2026-11-01"].map(date => ({
  dir: `payments-${date}`, team: "payments", date, closedAt: `${date}T18:00:00.000Z`, files: [],
}));

const newestFirst = (a: MemoryRow, b: MemoryRow) =>
  b.entry.updated_at.localeCompare(a.entry.updated_at) || b.entry.ulid.localeCompare(a.entry.ulid);
const key = (r: MemoryRow) => `${r.entry.updated_at}~${r.entry.ulid}`;
/** Cursor order compares `updated_at`, then `ulid`, as the server's SQL does. */
const older = (r: MemoryRow, cursor: string) => {
  const [at = "", ulid = ""] = cursor.split("~");
  return r.entry.updated_at < at || (r.entry.updated_at === at && r.entry.ulid < ulid);
};

/** The same filters and cursor paging as the server's reader, over the fixture. */
export function mockPage(query: MemoryQuery, limit = PAGE_SIZE): MemoryPage {
  const q = MemoryQuery.parse(query);
  const states = q.state ?? DEFAULT_STATES;
  const grep = q.grep?.toLowerCase();
  const found = stored.filter(({ entry: e, text, grade }) =>
    (q.repo === undefined || q.repo === "all" || (q.repo === "machine" ? e.scope === "machine" : e.repo_key === q.repo)) &&
    (!q.team || e.team_name === q.team) && (!q.kind || e.kind === q.kind) && (!q.scope || e.scope === q.scope) &&
    (!q.grade || grade === q.grade) && states.includes(e.state) &&
    (!grep || (e.state !== "purged" && text.toLowerCase().includes(grep)) || e.display_id === grep)).sort(newestFirst);
  const start = q.after ? found.findIndex((r) => older(r, q.after!)) : 0;
  const from = start < 0 ? found.length : start;
  const shown = found.slice(from, from + limit);
  const more = from + limit < found.length;
  return {
    store: "ok", entries: shown, total: found.length, offset: from, errors: [],
    next: more ? key(shown.at(-1)!) : null,
    prev: from === 0 ? null : { after: from - limit > 0 ? key(found[from - limit - 1]!) : null },
  };
}
export async function mockMemory(query: MemoryQuery): Promise<MemoryPage> {
  return mockPage(query);
}
export async function mockMemoryRepos(): Promise<MemoryRepos> {
  const keys = Map.groupBy(stored.filter((r) => r.entry.repo_key), (r) => r.entry.repo_key!);
  return {
    store: "ok", machine: stored.filter((r) => r.entry.scope === "machine").length, total: stored.length,
    repos: [...keys].map(([k, list]) => ({ key: k, name: k.replace(/\/\.git$/, "").split("/").at(-1) ?? k, checkout: list[0]!.checkout, count: list.length })),
  };
}
export async function mockMemoryTeams(): Promise<MemoryTeams> {
  const names = Map.groupBy(stored.filter((r) => r.entry.team_name), (r) => r.entry.team_name!);
  return { store: "ok", teams: [...names].map(([name, list]) => ({ name, count: list.length })).sort((a, b) => a.name.localeCompare(b.name)) };
}
/** The fixture's own evaluated status, for its active entries only. */
export async function mockMemoryStatus(ulids: string[]): Promise<MemoryStatuses> {
  const entries: EntryStatus[] = rows.filter((f) => ulids.includes(f.entry.ulid) && f.entry.state === "active")
    .map((f) => ({ ulid: f.entry.ulid, status: f.status, grade: f.grade ?? null, ...(f.changed ? { changed: f.changed } : {}), reason: f.reason ?? null }));
  return { entries };
}
export async function mockDetail(id: string, repo: string): Promise<MemoryView> {
  const f = rows.find(f => f.display_id === id);
  if (!f) throw new Error(`Fact ${id} not found`);
  return {repo, errors: [], entries: [f]};
}
export async function mockArchiveMemory(dir: string): Promise<FactSnapshot | null> {
  if (dir === "payments-2026-11-01") return FactSnapshot.parse(archived);
  if (dir === "payments-2026-12-01") return {entries:[], errors:[]};
  if (dir === "ads-2026-10-07" || dir === "ads-2026-10-07-153012") return null;
  throw new Error(`No archive named ${dir}`);
}
