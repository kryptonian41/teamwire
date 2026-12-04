import live from "../../fixtures/memory.json";
import archived from "../../fixtures/archive-memory.json";
import { FactsView, FactSnapshot, MemoryQuery, type MemoryView } from "../shared/memory.ts";
import type { ArchiveEntry } from "../shared/api.ts";

const rows = FactsView.parse(live).entries;
const repo = "/work/payments";
export const memoryArchives: ArchiveEntry[] = ["2026-12-01", "2026-11-01"].map(date => ({
  dir: `payments-${date}`, team: "payments", date, closedAt: `${date}T18:00:00.000Z`, files: [],
}));
export async function mockMemory(query: MemoryQuery): Promise<MemoryView> {
  const q = MemoryQuery.parse(query);
  const readRepo = q.repo ?? repo;
  if (q.team && !["payments","docs","nightly","ads"].includes(q.team)) throw new Error(`No team named ${q.team}`);
  const found = rows.filter(f =>
    (q.team ? f.entry.team_name === q.team : f.scope === "machine" || (f.scope === "repository" && readRepo === f.entry.repo_root)) &&
    f.status === (q.status ?? "current") && (!q.grade || q.grade === f.grade) && (!q.kind || q.kind === f.kind) &&
    (!q.scope || q.scope === f.scope) && (!q.grep || f.text.toLowerCase().includes(q.grep.toLowerCase())));
  return { repo: readRepo, errors: [], entries: found.toReversed().map(f => ({ ...f, entry: { ...f.entry, revisions: f.entry.revisions.slice(-1), checks: f.entry.checks.slice(-1) } })) };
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
