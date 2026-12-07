import { afterAll, beforeAll, expect, spyOn, test } from "bun:test";
import { mkdirSync } from "node:fs";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MemoryPage, MemoryRepos, MemoryStatuses, MemoryTeams, type FactsListArgs, type ListedFact } from "../shared/memory.ts";
import { createApp } from "./app.ts";
import type { CliCall, Runner } from "./cli.ts";
import { ulidOf, writeFactsStore, type Seed } from "./facts-fixture.ts";
import { factsPath } from "./facts-reader.ts";
import { createPoller } from "./poller.ts";
import { createSecurity } from "./security.ts";

const token = "cd".repeat(32), port = 7879;
let root: string, alpha: string, worktree: string;
const T = (min: number) => `2026-12-01T10:${String(min).padStart(2, "0")}:00.000Z`;

/** What the fake CLI answers, per `facts list` call; the default lists every asked-for entry as `current`. */
let answer: (args: FactsListArgs) => { ok: true; statuses: Record<string, ListedFact["status"]> } | { ok: false; detail: string } = () => ({ ok: true, statuses: {} });
const calls: FactsListArgs[] = [];

const fakeRun = (async (call: CliCall) => {
  if (call.cmd !== "factsList") return { ok: false, problems: [{ code: "cli_failed", detail: `unexpected ${call.cmd}` }] };
  calls.push(call.query);
  const a = answer(call.query);
  if (!a.ok) return { ok: false, problems: [{ code: "cli_failed", detail: a.detail }] };
  // Only the fields the join reads matter; the rest is the CLI's shape.
  const entries = Object.entries(a.statuses).map(([ulid, status]) => ({
    display_id: "f001", kind: "fact", scope: "repository", status, grade: "checked", text: "t",
    changed: status === "suspect" ? ["src/a.ts"] : undefined, reason: null,
    entry: { ulid },
  }));
  return { ok: true, data: { entries, errors: [] }, problems: [] };
}) as Runner;

function appFor(home: string) {
  return createApp({ security: createSecurity({ token, port }), run: fakeRun, home, poller: createPoller({ run: fakeRun, intervalMs: 5000 }) });
}
async function get(home: string, path: string) {
  const res = await appFor(home).handle(new Request(`http://127.0.0.1:${port}${path}`, { headers: { host: `127.0.0.1:${port}`, cookie: `tw_ui_${port}=${token}` } }));
  return { status: res.status, body: await res.json() };
}

let home: string;
beforeAll(async () => {
  root = await realpath(await mkdtemp(join(tmpdir(), "twui-memroutes-")));
  alpha = join(root, "alpha");
  worktree = join(alpha, ".worktrees", "w1");
  mkdirSync(join(alpha, ".git"), { recursive: true });
  mkdirSync(worktree, { recursive: true });
  home = join(root, "home");
  const key = join(alpha, ".git");
  const seeds: Seed[] = [
    { i: 1, scope: "repository", repo_key: key, repo_root: alpha, updated_at: T(1), text: "main checkout fact" },
    { i: 2, scope: "repository", repo_key: key, repo_root: worktree, updated_at: T(2), text: "worktree fact" },
    { i: 3, scope: "machine", updated_at: T(3), text: "machine fact" },
    { i: 4, scope: "team", team_name: "payments", repo_key: key, repo_root: alpha, updated_at: T(4), text: "team fact" },
    { i: 5, scope: "repository", repo_key: join(root, "gone", ".git"), repo_root: join(root, "gone"), updated_at: T(5), text: "no checkout" },
    { i: 6, scope: "repository", repo_key: key, repo_root: alpha, updated_at: T(6), text: "proposed fact", state: "proposed" },
    { i: 7, scope: "repository", repo_key: key, repo_root: alpha, updated_at: T(7), text: "old rule", state: "retired" },
  ];
  writeFactsStore(factsPath(home), seeds);
});
afterAll(async () => { await rm(root, { recursive: true, force: true }); });

test("GET /api/memory lists active and proposed entries across every repository, newest first", async () => {
  const { status, body } = await get(home, "/api/memory");
  expect(status).toBe(200);
  const page = MemoryPage.parse(body);
  expect(page.store).toBe("ok");
  expect(page.entries.map((r) => r.entry.display_id)).toEqual(["f006", "f005", "f004", "f003", "f002", "f001"]);
  expect(page).toMatchObject({ total: 6, offset: 0, next: null, prev: null, errors: [] });
});

test("GET /api/memory pages with the cursor and filters by stored state", async () => {
  const all = MemoryPage.parse((await get(home, "/api/memory?state=retired,active")).body);
  expect(all.entries.map((r) => r.entry.display_id)).toEqual(["f007", "f005", "f004", "f003", "f002", "f001"]);
  const after = all.entries[1]!;
  const rest = MemoryPage.parse((await get(home, `/api/memory?state=retired,active&after=${encodeURIComponent(`${after.entry.updated_at}~${after.entry.ulid}`)}`)).body);
  expect(rest.entries.map((r) => r.entry.display_id)).toEqual(["f004", "f003", "f002", "f001"]);
  expect(rest).toMatchObject({ offset: 2, total: 6, prev: { after: null } });
});

test("GET /api/memory/repos and /teams come from the store", async () => {
  expect(MemoryRepos.parse((await get(home, "/api/memory/repos")).body)).toEqual({
    store: "ok", machine: 1, total: 7,
    repos: [
      { key: join(alpha, ".git"), name: "alpha", checkout: alpha, count: 5 },
      { key: join(root, "gone", ".git"), name: "gone", checkout: null, count: 1 },
    ],
  });
  expect(MemoryTeams.parse((await get(home, "/api/memory/teams")).body)).toEqual({ store: "ok", teams: [{ name: "payments", count: 1 }] });
});

test("the status step runs one facts list per checkout and scope, and joins the answers by ULID", async () => {
  calls.length = 0;
  answer = (args) => args.team
    // The team call also lists the machine entry; only the machine call may answer for it.
    ? { ok: true, statuses: { [ulidOf(4)]: "contradicted", [ulidOf(3)]: "suspect" } }
    : args.scope === "machine" ? { ok: true, statuses: {} }
    : args.repo === worktree ? { ok: true, statuses: { [ulidOf(2)]: "suspect", [ulidOf(1)]: "old" } }
    : { ok: true, statuses: { [ulidOf(1)]: "current" } };
  const ids = [1, 2, 3, 4, 5, 6, 7].map(ulidOf).join(",");
  const cwd = spyOn(process, "cwd").mockReturnValue("/server/dir");
  let res;
  try { res = await get(home, `/api/memory/status?ids=${ids}`); } finally { cwd.mockRestore(); }
  expect(res.status).toBe(200);
  const { entries } = MemoryStatuses.parse(res.body);
  const by = new Map(entries.map((e) => [e.ulid, e]));
  const evaluated = ["current", "suspect", "contradicted", "old"];
  expect(calls).toEqual(expect.arrayContaining([
    { repo: alpha, scope: "repository", status: evaluated },
    { repo: worktree, scope: "repository", status: evaluated },
    { repo: "/server/dir", scope: "machine", status: evaluated },
    { repo: alpha, team: "payments", scope: "team", status: evaluated },
  ]));
  expect(calls.length).toBe(4);
  // Each entry takes the answer from its own checkout's call, not another's.
  expect(by.get(ulidOf(1))).toMatchObject({ status: "current", grade: "checked" });
  expect(by.get(ulidOf(2))).toMatchObject({ status: "suspect", changed: ["src/a.ts"] });
  expect(by.get(ulidOf(4))).toMatchObject({ status: "contradicted" });
  expect(by.get(ulidOf(3))).toMatchObject({ status: null, reason: expect.stringContaining("did not list") });
  expect(by.get(ulidOf(5))).toMatchObject({ status: null, reason: expect.stringContaining("checkout not found") });
  // Proposed and retired entries keep their stored state: no status line.
  expect(by.has(ulidOf(6))).toBe(false);
  expect(by.has(ulidOf(7))).toBe(false);
});

test("a failed facts list gives its reason to every entry of that checkout only", async () => {
  answer = (args) => args.repo === worktree ? { ok: false, detail: "teamwire facts list exited 6: store busy" } : { ok: true, statuses: { [ulidOf(1)]: "current" } };
  const { body } = await get(home, `/api/memory/status?ids=${ulidOf(1)},${ulidOf(2)}`);
  const by = new Map(MemoryStatuses.parse(body).entries.map((e) => [e.ulid, e]));
  expect(by.get(ulidOf(2))).toEqual({ ulid: ulidOf(2), status: null, reason: "teamwire facts list exited 6: store busy" });
  expect(by.get(ulidOf(1))).toMatchObject({ status: "current" });
});

test("no facts.db is an empty answer that says the store is missing", async () => {
  const empty = join(root, "empty-home");
  expect((await get(empty, "/api/memory")).body).toEqual({ store: "missing", entries: [], total: 0, offset: 0, next: null, prev: null, errors: [] });
  expect((await get(empty, "/api/memory/repos")).body).toEqual({ store: "missing", repos: [], machine: 0, total: 0 });
  expect((await get(empty, "/api/memory/teams")).body).toEqual({ store: "missing", teams: [] });
  expect((await get(empty, `/api/memory/status?ids=${ulidOf(1)}`)).body).toEqual({ entries: [] });
});

test("a store from a newer teamwire is refused on every route, with its version named", async () => {
  const newer = join(root, "newer-home");
  writeFactsStore(factsPath(newer), [], { userVersion: 2 });
  for (const path of ["/api/memory", "/api/memory/repos", "/api/memory/teams", `/api/memory/status?ids=${ulidOf(1)}`]) {
    const { status, body } = await get(newer, path);
    expect(status).toBe(422);
    expect(body.code).toBe("store_refused");
    expect(body.detail).toContain("schema version 2");
  }
});
