// The Memory page's reader of $TEAMWIRE_HOME/facts/facts.db (ADR 0069). It
// answers list, search and filter queries from the stored rows, and works
// out no status: status needs Git and only teamwire computes it (ADR 0063
// decision 4). Every value from a request reaches SQL as a bound parameter;
// the SQL text is built only from this file's own fragments.

import { statSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import type { SQLQueryBindings } from "bun:sqlite";
import { FactEntry, FactGrade, PAGE_SIZE, type MemoryPage, type MemoryQuery, type MemoryRepo, type MemoryRow, type StoredState } from "../shared/memory.ts";
import { TEAM_NAME_RE } from "../shared/teamwire.ts";
import { readStore, type StoreQuery, type StoreRead, type StoreSchema } from "./store-reader.ts";

/** FACTS_APPLICATION_ID ("TWFT") and FACTS_SCHEMA_VERSION in crates/teamwire-store/src/facts.rs. */
export const FACTS_SCHEMA: StoreSchema = { name: "fact", applicationId: 0x54574654, maxVersion: 1 };

export const factsPath = (home: string) => join(home, "facts", "facts.db");

const DEFAULT_STATES: readonly StoredState[] = ["active", "proposed"];

/** Each entry with its newest revision's text and the grade teamwire shows:
 * `checked` when the newest check of the newest revision, run at or after
 * it, passed (`Entry::shown_grade`). Checks sort by `at, ulid` as teamwire reads them. */
const SHOWN = `WITH shown AS (
  SELECT e.*, r.n AS newest_n, r.text AS text,
    CASE WHEN r.grade IS NULL THEN NULL
      WHEN (SELECT c.exit_code FROM checks c WHERE c.entry_ulid = e.ulid AND c.n = r.n AND c.at >= r.written_at
            ORDER BY c.at DESC, c.ulid DESC LIMIT 1) = 0 THEN 'checked'
      ELSE r.grade END AS shown_grade
  FROM entries e
  LEFT JOIN revisions r ON r.entry_ulid = e.ulid AND r.n = (SELECT max(n) FROM revisions WHERE entry_ulid = e.ulid)
)`;

interface EntryRow {
  ulid: string; display_id: string; kind: string; scope: string; repo_key: string | null; repo_root: string | null;
  team_ulid: string | null; team_name: string | null; refs: string; state: string; created_at: string; updated_at: string;
  retired_reason: string | null; replaced_by: string | null; purged_by_kind: string | null; purged_by_role: string | null;
  purged_at: string | null; purged_reason: string | null; text: string | null; shown_grade: string | null;
}

/**
 * The entries a search matches: the newest revision's text, ignoring case
 * for every letter as `facts list --grep` does (Rust's `to_lowercase`), or an
 * exact display id. SQLite's LIKE folds ASCII letters only, so the text is
 * matched here and the hits go back to SQL as one bound JSON array. `%` and
 * `_` are plain characters this way. A purged entry's text was removed on
 * purpose, so it never matches.
 */
function searchHits(q: StoreQuery, grep: string): string {
  const needle = grep.toLowerCase();
  const rows = q.all<{ ulid: string; display_id: string; state: string; text: string | null }>(`${SHOWN} SELECT s.ulid, s.display_id, s.state, s.text FROM shown s`);
  return JSON.stringify(rows.filter((r) => r.display_id === needle || (r.state !== "purged" && (r.text ?? "").toLowerCase().includes(needle))).map((r) => r.ulid));
}

/** The WHERE clause for the page's filters, with its parameters in order. */
function filters(store: StoreQuery, q: MemoryQuery): { where: string; params: SQLQueryBindings[] } {
  const parts: string[] = [];
  const params: SQLQueryBindings[] = [];
  const add = (sql: string, ...values: SQLQueryBindings[]) => {
    parts.push(sql);
    params.push(...values);
  };
  if (q.repo === "machine") add("s.scope = 'machine'");
  else if (q.repo !== undefined && q.repo !== "all") add("s.repo_key = ?", q.repo);
  if (q.team) add("s.team_name = ?", q.team);
  if (q.kind) add("s.kind = ?", q.kind);
  if (q.scope) add("s.scope = ?", q.scope);
  if (q.grade) add("s.shown_grade = ?", q.grade);
  const states = q.state ?? DEFAULT_STATES;
  add(`s.state IN (${states.map(() => "?").join(", ")})`, ...states);
  if (q.grep) add("s.ulid IN (SELECT value FROM json_each(?))", searchHits(store, q.grep));
  return { where: parts.join(" AND "), params };
}

const cursorOf = (r: { updated_at: string; ulid: string }) => `${r.updated_at}~${r.ulid}`;
function splitCursor(c: string): [string, string] {
  const at = c.lastIndexOf("~");
  return [c.slice(0, at), c.slice(at + 1)];
}

const isDir = (p: string) => {
  try {
    return statSync(p).isDirectory();
  } catch {
    return false;
  }
};

/** A repository's main checkout: the parent of a `.git` key when both exist, else its newest checkout that still exists. */
function mainCheckout(q: StoreQuery, key: string): string | null {
  if (key.endsWith("/.git") && isDir(key) && isDir(dirname(key))) return dirname(key);
  const roots = q.all<{ repo_root: string }>(
    "SELECT repo_root FROM entries WHERE repo_key = ? AND repo_root IS NOT NULL GROUP BY repo_root ORDER BY max(updated_at) DESC, repo_root",
    [key],
  );
  return roots.find((r) => isDir(r.repo_root))?.repo_root ?? null;
}

/** The repositories in the store, one per `repo_key`, whatever checkout wrote their entries. */
export function listRepos(path: string): StoreRead<{ repos: MemoryRepo[]; machine: number; total: number }> {
  return readStore(path, FACTS_SCHEMA, (q) => {
    const keys = q.all<{ key: string; n: number }>("SELECT repo_key AS key, count(*) AS n FROM entries WHERE repo_key IS NOT NULL GROUP BY repo_key");
    const repos = keys.map(({ key, n }) => {
      const checkout = mainCheckout(q, key);
      const name = key.endsWith("/.git") ? basename(dirname(key)) : basename(checkout ?? key);
      return { key, name, checkout, count: n };
    });
    repos.sort((a, b) => a.name.localeCompare(b.name) || a.key.localeCompare(b.key));
    const count = (sql: string) => q.get<{ n: number }>(sql)?.n ?? 0;
    return { repos, machine: count("SELECT count(*) AS n FROM entries WHERE scope = 'machine'"), total: count("SELECT count(*) AS n FROM entries") };
  });
}

/** The originating teams in the store. teamwire names teams by `TEAM_NAME_RE`; any other value is left out, since the CLI could not take it. */
export function listTeams(path: string): StoreRead<{ name: string; count: number }[]> {
  return readStore(path, FACTS_SCHEMA, (q) =>
    q.all<{ name: string; count: number }>("SELECT team_name AS name, count(*) AS count FROM entries WHERE team_name IS NOT NULL GROUP BY team_name ORDER BY team_name")
      .filter((t) => TEAM_NAME_RE.test(t.name)),
  );
}

/**
 * One page of entries, newest first by `updated_at`, then `ulid`. The page
 * starts after the `after` cursor, never at an offset, so a write between two
 * page loads cannot repeat or skip a row. `fallback` is the directory for
 * entries that belong to no repository (the server's own).
 */
export function queryPage(path: string, query: MemoryQuery, fallback: string, limit = PAGE_SIZE): StoreRead<Omit<MemoryPage, "store">> {
  return readStore(path, FACTS_SCHEMA, (q) => {
    const { where, params } = filters(q, query);
    const total = q.get<{ n: number }>(`${SHOWN} SELECT count(*) AS n FROM shown s WHERE ${where}`, params)?.n ?? 0;
    let page = `${SHOWN} SELECT s.* FROM shown s WHERE ${where}`;
    const pageParams = [...params];
    let offset = 0;
    let prev: MemoryPage["prev"] = null;
    if (query.after) {
      const [at, ulid] = splitCursor(query.after);
      page += " AND (s.updated_at < ? OR (s.updated_at = ? AND s.ulid < ?))";
      pageParams.push(at, at, ulid);
      const newer = `${where} AND (s.updated_at > ? OR (s.updated_at = ? AND s.ulid >= ?))`;
      const newerParams = [...params, at, at, ulid];
      offset = q.get<{ n: number }>(`${SHOWN} SELECT count(*) AS n FROM shown s WHERE ${newer}`, newerParams)?.n ?? 0;
      // The previous page holds the `limit` entries just before this one; it starts after the entry before them.
      const back = q.all<{ updated_at: string; ulid: string }>(
        `${SHOWN} SELECT s.updated_at, s.ulid FROM shown s WHERE ${newer} ORDER BY s.updated_at ASC, s.ulid ASC LIMIT ?`,
        [...newerParams, limit + 1],
      );
      if (back.length > 0) prev = { after: back.length > limit ? cursorOf(back[limit]!) : null };
    }
    page += " ORDER BY s.updated_at DESC, s.ulid DESC LIMIT ?";
    const rows = q.all<EntryRow>(page, [...pageParams, limit + 1]);
    const more = rows.length > limit;
    const shown = rows.slice(0, limit);
    const errors: string[] = [];
    const entries = buildRows(q, shown, fallback, errors);
    return { entries, total, offset, next: more ? cursorOf(shown.at(-1)!) : null, prev, errors };
  });
}

/** The stored rows of the given entries, for the status step. */
export function readByUlid(path: string, ulids: string[], fallback: string): StoreRead<{ rows: MemoryRow[]; errors: string[] }> {
  return readStore(path, FACTS_SCHEMA, (q) => {
    if (!ulids.length) return { rows: [], errors: [] };
    const rows = q.all<EntryRow>(`${SHOWN} SELECT s.* FROM shown s WHERE s.ulid IN (${ulids.map(() => "?").join(", ")}) ORDER BY s.updated_at DESC, s.ulid DESC`, ulids);
    const errors: string[] = [];
    return { rows: buildRows(q, rows, fallback, errors), errors };
  });
}

interface RevisionRow {
  entry_ulid: string; n: number; text: string; grade: string | null; evidence: string; recheck: string | null;
  author_kind: string; author_role: string | null; author_team_ulid: string | null; author_generation: number | null; written_at: string;
}
interface AnchorRow { entry_ulid: string; n: number; path: string; blob: string; commit_sha: string }
interface CheckRow {
  ulid: string; entry_ulid: string; n: number; commit_sha: string | null; exit_code: number; seconds: number; output: string;
  anchor_blobs: string; run_by_kind: string; run_by_role: string | null; run_by_team_ulid: string | null; at: string;
}

/** Full entries (every revision and check) for the rows, parsed by `FactEntry`. A row that does not parse is left out and named in `errors`. */
function buildRows(q: StoreQuery, rows: EntryRow[], fallback: string, errors: string[]): MemoryRow[] {
  if (!rows.length) return [];
  const ids = rows.map((r) => r.ulid);
  const marks = ids.map(() => "?").join(", ");
  const group = <R extends { entry_ulid: string }>(list: R[]) => Map.groupBy(list, (r) => r.entry_ulid);
  const revisions = group(q.all<RevisionRow>(`SELECT * FROM revisions WHERE entry_ulid IN (${marks}) ORDER BY entry_ulid, n`, ids));
  const anchors = group(q.all<AnchorRow>(`SELECT * FROM anchors WHERE entry_ulid IN (${marks}) ORDER BY entry_ulid, n, path`, ids));
  const checks = group(q.all<CheckRow>(`SELECT * FROM checks WHERE entry_ulid IN (${marks}) ORDER BY at, ulid`, ids));
  const checkouts = new Map<string, string | null>();
  const checkoutOf = (r: EntryRow): string | null => {
    if (r.repo_root && isDir(r.repo_root)) return r.repo_root;
    if (!r.repo_key) return fallback;
    if (!checkouts.has(r.repo_key)) checkouts.set(r.repo_key, mainCheckout(q, r.repo_key));
    return checkouts.get(r.repo_key) ?? null;
  };
  return rows.flatMap((r) => {
    const purged = r.state === "purged";
    try {
      const raw = {
        display_id: r.display_id, ulid: r.ulid, kind: r.kind, scope: r.scope, repo_key: r.repo_key, repo_root: r.repo_root,
        team_name: r.team_name, team_ulid: r.team_ulid, refs: JSON.parse(r.refs), state: r.state,
        created_at: r.created_at, updated_at: r.updated_at, retired_reason: r.retired_reason, replaced_by: r.replaced_by,
        purge: r.purged_by_kind ? { by_kind: r.purged_by_kind, by_role: r.purged_by_role, at: r.purged_at, reason: r.purged_reason } : null,
        revisions: (revisions.get(r.ulid) ?? []).map((v) => ({
          n: v.n, grade: v.grade, author_kind: v.author_kind, author_role: v.author_role, author_team_ulid: v.author_team_ulid,
          author_generation: v.author_generation, written_at: v.written_at,
          // A purged entry shows no text, even where a revision row still holds some.
          text: purged ? "" : v.text, recheck: purged ? null : v.recheck, evidence: purged ? {} : JSON.parse(v.evidence),
          anchors: (anchors.get(r.ulid) ?? []).filter((a) => a.n === v.n).map((a) => ({ path: a.path, blob: a.blob, commit: a.commit_sha })),
        })),
        checks: (checks.get(r.ulid) ?? []).map((c) => ({
          ulid: c.ulid, n: c.n, commit_sha: c.commit_sha, exit_code: c.exit_code, seconds: c.seconds, output: purged ? "" : c.output,
          anchor_blobs: JSON.parse(c.anchor_blobs), run_by_kind: c.run_by_kind, run_by_role: c.run_by_role,
          run_by_team_ulid: c.run_by_team_ulid, at: c.at,
        })),
      };
      const entry = FactEntry.safeParse(raw);
      if (!entry.success) {
        const issue = entry.error.issues[0];
        errors.push(`${r.display_id}: stored row does not match the fact shape at ${issue?.path.join(".") || "(root)"}`);
        return [];
      }
      const grade = FactGrade.safeParse(r.shown_grade);
      return [{ entry: entry.data, text: purged ? "" : (r.text ?? ""), grade: grade.success ? grade.data : null, checkout: checkoutOf(r) }];
    } catch {
      // JSON.parse errors can quote the column; name the entry, never its bytes.
      errors.push(`${r.display_id}: a stored JSON column cannot be read`);
      return [];
    }
  });
}
