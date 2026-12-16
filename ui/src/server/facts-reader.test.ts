import { afterAll, beforeAll, expect, test } from "bun:test";
import { Database, constants } from "bun:sqlite";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MemoryQuery, type MemoryQueryInput } from "../shared/memory.ts";
import { insertSeed, ulidOf, writeFactsStore, type Seed } from "./facts-fixture.ts";
import { FACTS_SCHEMA, factsPath, listRepos, listTeams, queryPage, readByUlid } from "./facts-reader.ts";
import { readStore, type StoreRead } from "./store-reader.ts";

let root: string, home: string, store: string;
let alpha: string, alphaWorktree: string, betaWorktree: string;
const T = (min: number) => `2026-12-01T10:${String(min).padStart(2, "0")}:00.000Z`;
const fallback = "/server/dir";

function seeds(): Seed[] {
  const alphaKey = join(alpha, ".git");
  const a = { scope: "repository" as const, repo_key: alphaKey };
  return [
    { i: 1, ...a, repo_root: alpha, updated_at: T(1), text: "Ledger totals reconcile" },
    { i: 2, ...a, repo_root: alphaWorktree, updated_at: T(2), text: "100% of rows load", grade: "observed" },
    // Three entries share one updated_at, so paging must break the tie by ulid.
    { i: 3, ...a, repo_root: alpha, updated_at: T(3), text: "100 rows load", kind: "decision" },
    { i: 4, scope: "repository", repo_key: join(root, "beta", ".git"), repo_root: join(root, "beta-old"), updated_at: T(3), text: "a_b names a column" },
    { i: 5, scope: "repository", repo_key: join(root, "beta", ".git"), repo_root: betaWorktree, updated_at: T(3), text: "axb is not a column" },
    { i: 6, scope: "machine", updated_at: T(4), text: "bun is on PATH", grade: "read", check: { exit_code: 0 } },
    { i: 7, scope: "team", team_name: "payments", repo_key: alphaKey, repo_root: alpha, updated_at: T(5), text: "Team note", state: "proposed" },
    { i: 8, scope: "repository", repo_key: join(root, "gone", ".git"), repo_root: join(root, "gone"), updated_at: T(6), text: "Repository without checkout" },
    { i: 9, ...a, repo_root: alpha, updated_at: T(7), text: "Old ledger rule", state: "retired" },
    { i: 10, ...a, repo_root: alpha, updated_at: T(8), text: "secret ledger text", state: "purged" },
    { i: 11, scope: "machine", updated_at: T(9), text: "failed check stays read", grade: "read", check: { exit_code: 1 } },
  ];
}

beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "twui-facts-")));
  home = join(root, "home");
  alpha = join(root, "alpha");
  alphaWorktree = join(alpha, ".worktrees", "w1");
  betaWorktree = join(root, "beta-wt");
  for (const d of [join(alpha, ".git"), alphaWorktree, betaWorktree]) mkdirSync(d, { recursive: true });
  store = factsPath(home);
  writeFactsStore(store, seeds());
});
afterAll(async () => { await rm(root, { recursive: true, force: true }); });

function ok<T>(r: StoreRead<T>): T {
  if (r.state !== "ok") throw new Error(`store read was ${r.state}${r.state === "refused" ? `: ${r.detail}` : ""}`);
  return r.data;
}
const page = (q: MemoryQueryInput, limit?: number) => ok(queryPage(store, MemoryQuery.parse(q), fallback, limit));
const ids = (q: MemoryQueryInput) => page(q, 100).entries.map((r) => r.entry.display_id);

test("the repository list groups every checkout of a repository under its repo_key", () => {
  const { repos, machine, total } = ok(listRepos(store));
  expect(repos).toEqual([
    { key: join(alpha, ".git"), name: "alpha", checkout: alpha, count: 6 },
    { key: join(root, "beta", ".git"), name: "beta", checkout: betaWorktree, count: 2 },
    { key: join(root, "gone", ".git"), name: "gone", checkout: null, count: 1 },
  ]);
  expect(machine).toBe(2);
  expect(total).toBe(11);
});

test("the team list holds each originating team once", () => {
  expect(ok(listTeams(store))).toEqual([{ name: "payments", count: 1 }]);
});

test("each row names the checkout its status and history are read in", () => {
  const rows = page({ state: "active,proposed,retired,purged" }, 100).entries;
  const checkout = (i: number) => rows.find((r) => r.entry.ulid === ulidOf(i))?.checkout;
  expect(checkout(2)).toBe(alphaWorktree);
  expect(checkout(4)).toBe(betaWorktree);
  expect(checkout(6)).toBe(fallback);
  expect(checkout(8)).toBeNull();
});

test("paging returns every row once, newest-created first, with no gap or repeat", () => {
  const all = ids({ state: "active,proposed,retired,rejected,purged" });
  expect(all).toEqual(["f011", "f010", "f009", "f008", "f007", "f006", "f005", "f004", "f003", "f002", "f001"]);
  const seen: string[] = [];
  const pages: ReturnType<typeof page>[] = [];
  let after: string | undefined;
  do {
    const p = page({ state: "active,proposed,retired,rejected,purged", ...(after ? { after } : {}) }, 2);
    expect(p.total).toBe(11);
    expect(p.offset).toBe(seen.length);
    pages.push(p);
    seen.push(...p.entries.map((r) => r.entry.display_id));
    after = p.next ?? undefined;
  } while (after);
  expect(seen).toEqual(all);
  expect(pages.length).toBe(6);
  // Walking back with `prev` gives the same pages.
  expect(pages[0]!.prev).toBeNull();
  expect(pages[1]!.prev).toEqual({ after: null });
  for (let n = 2; n < pages.length; n++) {
    const back = page({ state: "active,proposed,retired,rejected,purged", after: pages[n]!.prev!.after! }, 2);
    expect(back.entries.map((r) => r.entry.display_id)).toEqual(pages[n - 1]!.entries.map((r) => r.entry.display_id));
  }
});

test("an add or a revise between two page loads neither repeats nor skips a row", () => {
  const first = page({}, 3);
  expect(first.entries.map((r) => r.entry.display_id)).toEqual(["f011", "f008", "f007"]);
  const db = new Database(store, { readwrite: true });
  db.fileControl(constants.SQLITE_FCNTL_PERSIST_WAL, 0);
  insertSeed(db, { i: 50, scope: "machine", updated_at: T(30), text: "written between loads" });
  // teamwire sets updated_at on every revise and state change (facts/write.rs), so f002 is now the most recently changed.
  db.run("UPDATE entries SET updated_at = ? WHERE ulid = ?", [T(31), ulidOf(2)]);
  db.close(true);
  try {
    const rest = page({ after: first.next! }, 100);
    const shown = [...first.entries, ...rest.entries].map((r) => r.entry.display_id);
    expect(new Set(shown).size).toBe(shown.length);
    expect(shown).toEqual(["f011", "f008", "f007", "f006", "f005", "f004", "f003", "f002", "f001"]);
    // The added entry is newer than the cursor, so it counts before this page.
    expect(rest.offset).toBe(4);
    // The row still shows when the entry last changed.
    expect(rest.entries.find((r) => r.entry.ulid === ulidOf(2))?.entry.updated_at).toBe(T(31));
  } finally {
    const w = new Database(store, { readwrite: true });
    w.fileControl(constants.SQLITE_FCNTL_PERSIST_WAL, 0);
    for (const t of ["revisions", "entries"]) w.run(`DELETE FROM ${t} WHERE ${t === "entries" ? "ulid" : "entry_ulid"} = ?`, [ulidOf(50)]);
    w.run("UPDATE entries SET updated_at = ? WHERE ulid = ?", [T(2), ulidOf(2)]);
    w.close(true);
  }
});

test("the default lists active and proposed entries across every repository", () => {
  expect(ids({})).toEqual(["f011", "f008", "f007", "f006", "f005", "f004", "f003", "f002", "f001"]);
  expect(ids({ repo: "all" })).toEqual(ids({}));
});

for (const [q, want] of [
  [{ repo: "ALPHA" }, ["f007", "f003", "f002", "f001"]],
  [{ repo: "machine" }, ["f011", "f006"]],
  [{ team: "payments" }, ["f007"]],
  [{ kind: "decision" }, ["f003"]],
  [{ scope: "team" }, ["f007"]],
  [{ grade: "checked" }, ["f006"]],
  [{ grade: "read" }, ["f011"]],
  [{ grade: "observed" }, ["f002"]],
  [{ state: "retired" }, ["f009"]],
  [{ state: "proposed" }, ["f007"]],
  [{ repo: "ALPHA", state: "active", kind: "fact" }, ["f002", "f001"]],
] as const) test(`filter ${JSON.stringify(q)} narrows the list`, () => {
  const query = { ...q, ...("repo" in q && q.repo === "ALPHA" ? { repo: join(alpha, ".git") } : {}) };
  expect(ids(query)).toEqual([...want]);
  expect(page(query).total).toBe(want.length);
});

for (const [grep, want] of [
  ["LEDGER", ["f001"]],
  ["ledger", ["f001"]],
  ["100%", ["f002"]],
  ["100", ["f003", "f002"]],
  ["a_b", ["f004"]],
  ["_", ["f004"]],
  ["%", ["f002"]],
  ["\\", []],
  ["F006", ["f006"]],
  ["f006", ["f006"]],
] as const) test(`search ${JSON.stringify(grep)} ignores case and reads % and _ as text`, () => {
  expect(ids({ grep })).toEqual([...want]);
});

test("a purged entry shows no text, and its stored text is never searched", () => {
  expect(ids({ grep: "secret", state: "purged" })).toEqual([]);
  const [row] = page({ state: "purged" }).entries;
  expect(row!.entry.display_id).toBe("f010");
  expect(row!.text).toBe("");
  expect(row!.entry.revisions.map((r) => r.text)).toEqual([""]);
  expect(JSON.stringify(row)).not.toContain("secret");
});

test("rows carry every revision and check, in FactEntry's shape", () => {
  const [row] = page({ grade: "checked" }).entries;
  expect(row!.grade).toBe("checked");
  expect(row!.entry.revisions[0]).toMatchObject({ n: 1, text: "bun is on PATH", grade: "read", evidence: { source: "a test" } });
  expect(row!.entry.checks[0]).toMatchObject({ exit_code: 0, n: 1 });
});

test("the status step reads only the entries it names", () => {
  const { rows } = ok(readByUlid(store, [ulidOf(2), ulidOf(7), "01KZ9999999999999999999999"], fallback));
  expect(rows.map((r) => r.entry.display_id)).toEqual(["f007", "f002"]);
});

const fingerprint = (path: string) => ({ sha: createHash("sha256").update(readFileSync(path)).digest("hex"), mtime: statSync(path).mtimeMs });
const sides = (path: string) => [`${path}-wal`, `${path}-shm`].filter((p) => existsSync(p));

test("a read writes nothing of its own: alone on the store, its bytes, modified time and side files stay as they were", () => {
  const before = fingerprint(store);
  expect(sides(store)).toEqual([]);
  ok(listRepos(store));
  ok(listTeams(store));
  page({ grep: "ledger", state: "active,purged" });
  expect(fingerprint(store)).toEqual(before);
  expect(sides(store)).toEqual([]);
});

test("a write through the reader's connection fails", () => {
  const before = fingerprint(store);
  const tried = ok(readStore(store, FACTS_SCHEMA, (q) => {
    try {
      q.all("INSERT INTO counters (name, value) VALUES ('ui', 1)");
      return "wrote";
    } catch (e) {
      return (e as Error).message;
    }
  }));
  expect(tried).toContain("readonly");
  expect(fingerprint(store)).toEqual(before);
  expect(sides(store)).toEqual([]);
});

test("with a writer holding the store open, the reader sees its commits and leaves its side files alone", () => {
  const writer = new Database(store, { readwrite: true });
  writer.fileControl(constants.SQLITE_FCNTL_PERSIST_WAL, 0);
  try {
    insertSeed(writer, { i: 60, scope: "machine", updated_at: T(40), text: "written by an open writer" });
    const held = sides(store);
    expect(held.length).toBe(2);
    const before = { store: fingerprint(store), wal: fingerprint(`${store}-wal`) };
    expect(ids({ repo: "machine" })[0]).toBe("f060");
    const tried = ok(readStore(store, FACTS_SCHEMA, (q) => {
      try {
        q.all("INSERT INTO counters (name, value) VALUES ('ui', 1)");
        return "wrote";
      } catch (e) {
        return (e as Error).message;
      }
    }));
    expect(tried).toContain("readonly");
    expect(sides(store)).toEqual(held);
    // The reader neither wrote nor checkpointed: the writer's pages are still only in -wal.
    expect({ store: fingerprint(store), wal: fingerprint(`${store}-wal`) }).toEqual(before);
    // The writer still writes after the reader has come and gone.
    writer.run("DELETE FROM revisions WHERE entry_ulid = ?", [ulidOf(60)]);
    writer.run("DELETE FROM entries WHERE ulid = ?", [ulidOf(60)]);
  } finally {
    writer.close(true);
  }
  expect(sides(store)).toEqual([]);
  expect(ids({ repo: "machine" })).toEqual(["f011", "f006"]);
});

test("no facts.db is a missing store, not an error", () => {
  expect(queryPage(join(root, "nowhere", "facts.db"), {}, fallback)).toEqual({ state: "missing" });
  expect(listRepos(join(root, "nowhere", "facts.db"))).toEqual({ state: "missing" });
});

for (const [name, opts, words] of [
  ["a foreign application_id", { applicationId: 0x54574d53 }, ["not a teamwire fact store", "0x54574d53"]],
  ["a newer schema version", { userVersion: 2 }, ["schema version 2", "version 1 at most"]],
] as const) test(`the reader refuses ${name}, and leaves no side file`, () => {
  const path = join(root, name.replaceAll(" ", "-"), "facts.db");
  writeFactsStore(path, [], opts);
  const before = fingerprint(path);
  for (const read of [queryPage(path, {}, fallback), listRepos(path), listTeams(path)]) {
    expect(read.state).toBe("refused");
    for (const w of words) expect(read.state === "refused" && read.detail).toContain(w);
  }
  expect(fingerprint(path)).toEqual(before);
  expect(sides(path)).toEqual([]);
});

test("a file that is not a database is refused", () => {
  const path = join(root, "junk", "facts.db");
  mkdirSync(join(root, "junk"));
  writeFileSync(path, "not sqlite at all, just text that is long enough to be a header".repeat(4));
  const read = listRepos(path);
  expect(read.state).toBe("refused");
  expect(sides(path)).toEqual([]);
});

test("a repository's main checkout is the parent of its .git folder, even when only a worktree wrote entries", () => {
  const delta = join(root, "delta");
  const worktree = join(delta, ".worktrees", "only");
  mkdirSync(join(delta, ".git"), { recursive: true });
  mkdirSync(worktree, { recursive: true });
  const path = join(root, "delta-home", "facts.db");
  writeFactsStore(path, [{ i: 1, scope: "repository", repo_key: join(delta, ".git"), repo_root: worktree, updated_at: T(1), text: "x" }]);
  expect(ok(listRepos(path)).repos).toEqual([{ key: join(delta, ".git"), name: "delta", checkout: delta, count: 1 }]);
});

test("search lowers every letter, not only ASCII, as teamwire facts list --grep does", () => {
  const path = join(root, "unicode-home", "facts.db");
  writeFactsStore(path, [
    { i: 1, scope: "machine", updated_at: T(1), text: "Ärger über Straße" },
    { i: 2, scope: "machine", updated_at: T(2), text: "arger uber" },
  ]);
  const found = (grep: string) => ok(queryPage(path, MemoryQuery.parse({ grep }), fallback)).entries.map((r) => r.entry.display_id);
  expect(found("ärger")).toEqual(["f001"]);
  expect(found("ÄRGER ÜBER")).toEqual(["f001"]);
  expect(found("ARGER")).toEqual(["f002"]);
});

test("side files that vanish between the check and the first read cost one retry, not a refusal", () => {
  const path = join(root, "race-home", "facts.db");
  writeFactsStore(path, [{ i: 1, scope: "machine", updated_at: T(1), text: "x" }]);
  // The check sees a writer's side files; the writer closes before the read, and SQLite removes them.
  let checks = 0;
  const vanished = () => ++checks === 1;
  const read = readStore(path, FACTS_SCHEMA, (q) => q.get<{ n: number }>("SELECT count(*) AS n FROM entries")?.n, { sideFilesPresent: vanished });
  expect(read).toEqual({ state: "ok", data: 1 });
  expect(checks).toBe(2);
  expect(sides(path)).toEqual([]);
});

test("a second failure after the retry is still refused", () => {
  const path = join(root, "race-twice-home", "facts.db");
  writeFactsStore(path, [{ i: 1, scope: "machine", updated_at: T(1), text: "x" }]);
  let checks = 0;
  const read = readStore(path, FACTS_SCHEMA, () => 1, { sideFilesPresent: () => (++checks, true) });
  expect(read.state).toBe("refused");
  expect(checks).toBe(2);
});

for (const keep of ["-shm", "-wal"]) test(`a lone empty ${keep} file left by a crash does not refuse the store`, () => {
  const path = join(root, `lone${keep}-home`, "facts.db");
  writeFactsStore(path, [{ i: 1, scope: "machine", updated_at: T(1), text: "x" }]);
  writeFileSync(`${path}${keep}`, "");
  expect(readStore(path, FACTS_SCHEMA, (q) => q.get<{ n: number }>("SELECT count(*) AS n FROM entries")?.n)).toEqual({ state: "ok", data: 1 });
});
