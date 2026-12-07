// The evaluated status of a page's active entries. Only teamwire can work
// it out: it compares each entry's anchors with Git at the reader's commit
// (ADR 0063 decision 4), so the server asks `teamwire facts list` once per
// checkout and joins the answers by ULID. Stored rows say where to run;
// nothing from the request becomes a directory.

import { EVALUATED_STATUSES, type EntryStatus, type FactsListArgs, type MemoryRow } from "../shared/memory.ts";
import { TEAM_NAME_RE } from "../shared/teamwire.ts";
import type { Runner } from "./cli.ts";

interface Group {
  args: FactsListArgs;
  ulids: string[];
}

/**
 * One `facts list` per checkout and scope. A repository entry is visible
 * from any checkout of its repository; a team entry only through
 * `--team <name>` (docs/api/cli.md, `facts list`); a machine entry from
 * any directory, so it runs in the server's own.
 */
function groupOf(row: MemoryRow): { key: string; args: FactsListArgs } | { reason: string } {
  const { entry, checkout } = row;
  if (checkout === null) return { reason: "checkout not found: no checkout of this repository exists on this machine" };
  const status = [...EVALUATED_STATUSES];
  if (entry.scope === "team") {
    if (!entry.team_name || !TEAM_NAME_RE.test(entry.team_name)) return { reason: "the entry's team has no usable name" };
    return { key: `team\0${entry.team_name}\0${checkout}`, args: { repo: checkout, team: entry.team_name, scope: "team", status } };
  }
  return { key: `${entry.scope}\0${checkout}`, args: { repo: checkout, scope: entry.scope, status } };
}

/** Status for each active row; other rows keep their stored state and get no line. */
export async function evaluateStatus(run: Runner, rows: MemoryRow[]): Promise<EntryStatus[]> {
  const out: EntryStatus[] = [];
  const groups = new Map<string, Group>();
  for (const row of rows) {
    if (row.entry.state !== "active") continue;
    const g = groupOf(row);
    if ("reason" in g) {
      out.push({ ulid: row.entry.ulid, status: null, reason: g.reason });
      continue;
    }
    const held = groups.get(g.key) ?? { args: g.args, ulids: [] };
    held.ulids.push(row.entry.ulid);
    groups.set(g.key, held);
  }
  const answers = await Promise.all([...groups.values()].map(async (g) => ({ g, res: await run({ cmd: "factsList", query: g.args }) })));
  for (const { g, res } of answers) {
    if (!res.ok) {
      const why = res.problems[0]?.detail ?? "teamwire facts list failed";
      for (const ulid of g.ulids) out.push({ ulid, status: null, reason: why });
      continue;
    }
    const found = new Map(res.data.entries.map((e) => [e.entry.ulid, e]));
    for (const ulid of g.ulids) {
      const e = found.get(ulid);
      out.push(
        e
          ? { ulid, status: e.status, grade: e.grade ?? null, ...(e.changed ? { changed: e.changed } : {}), reason: e.reason ?? null }
          : { ulid, status: null, reason: `teamwire did not list this entry when run in ${g.args.repo}` },
      );
    }
  }
  return out;
}
