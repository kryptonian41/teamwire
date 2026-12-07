import { afterAll, beforeAll, expect, spyOn, test } from "bun:test";
import { chmod, link, mkdir, mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import live from "../../fixtures/memory.json";
import snapshot from "../../fixtures/archive-memory.json";
import { MAX_FILE_BYTES } from "../shared/api.ts";
import type { FactsListArgs } from "../shared/memory.ts";
import { createApp } from "./app.ts";
import { createRunner } from "./cli.ts";
import { readArchiveMemory } from "./files.ts";
import { createPoller } from "./poller.ts";
import { createSecurity } from "./security.ts";

const token = "bc".repeat(32), port = 7878;
let home: string, repo: string, app: ReturnType<typeof createApp>;
const archive = (day: number) => `payments-2026-11-${String(day).padStart(2, "0")}`;
const path = (day: number) => `/api/archives/${archive(day)}/memory`;
function get(path: string, cookie = true, method = "GET") {
  return app.handle(new Request(`http://127.0.0.1:${port}${path}`, { method, headers: { host: `127.0.0.1:${port}`, cookie: cookie ? `tw_ui_${port}=${token}` : "" } }));
}

beforeAll(async () => {
  home = await realpath(await mkdtemp(join(tmpdir(), "twui-memory-")));
  repo = join(home, "checkout with spaces");
  await mkdir(repo);
  const file = (day: number) => join(home, "archive", archive(day), "facts.json");
  for (let day = 1; day <= 9; day++) await mkdir(join(home, "archive", archive(day)), { recursive: true });
  await writeFile(file(1), JSON.stringify(snapshot));
  await writeFile(file(2), JSON.stringify({ entries: [], errors: [] }));
  await writeFile(file(4), "{\"entries\":");
  await mkdir(join(home, "archive", archive(11)));
  await writeFile(file(11), "{\"entries\":PRIVATE_SNAPSHOT_MARKER}");
  await writeFile(file(5), " ".repeat(MAX_FILE_BYTES) + JSON.stringify(snapshot));
  await symlink(file(1), file(6));
  await mkdir(join(home, "members"));
  await writeFile(join(home, "members", "token"), "token-not-for-a-response");
  await symlink(join(home, "members", "token"), file(7));
  await link(join(home, "members", "token"), file(8));
  await writeFile(file(9), JSON.stringify(live));
  await symlink(join(home, "archive", archive(1)), join(home, "archive", archive(10)));
  const bin = join(home, "reader");
  // Report actual argv and cwd through the CLI's partial-read warning channel.
  await writeFile(bin, `#!${process.execPath}\nconst entries = ${JSON.stringify(live.entries)};\nconst args = process.argv.slice(2);\nif (args.includes('--grep=malformed')) entries[0].entry.checks = null;\nif (args.includes('--grep=optional')) { delete entries[2].grade; delete entries[2].entry.purge; delete entries[2].entry.revisions[0].author_generation; entries[2].entry.revisions[0].evidence.source = null; }\nif (args.includes('--grep=partial')) { console.error('one store unavailable'); process.exitCode = 2; }\nconsole.log(JSON.stringify({ entries, errors: [JSON.stringify({args,cwd:process.cwd()})] }));`);
  await chmod(bin, 0o755);
  const run = createRunner({ bin, home });
  app = createApp({ security: createSecurity({ token, port }), run, home, poller: createPoller({ run, intervalMs: 5000 }) });
});
afterAll(async () => { await rm(home, { recursive: true, force: true }); });

const listArgs = (): FactsListArgs => ({ repo, grep: "--stop & <text>", scope: "repository", status: ["suspect", "current"], team: "payments", grade: "read", kind: "fact" });
const visibleEntries = () => live.entries.map(({entry, ...row}) => {
  const {client_key, ...visible} = entry;
  return {...row, entry: visible};
});
test("live detail: validated CLI shape, all warnings, one explicit checkout", async () => {
  const res = await get(`/api/memory/f002?${new URLSearchParams({ repo })}`);
  expect(res.status).toBe(200);
  const body = await res.json();
  expect(body.repo).toBe(repo);
  expect(body.entries).toEqual(visibleEntries());
  const {args, cwd} = JSON.parse(body.errors[0]);
  expect(cwd).toBe(repo);
  expect(args.slice(0,4)).toEqual(["--home", home, "facts", "show"]);
  expect(args.slice(4).sort()).toEqual(["f002", "--history", "--json"].sort());
});
test("facts list: every filter one item, --status repeated, run in the given checkout", async () => {
  const res = await createRunner({ bin: join(home, "reader"), home })({ cmd: "factsList", query: listArgs() });
  if (!res.ok) throw new Error(res.problems[0]?.detail);
  const entries: unknown = res.data.entries;
  expect(entries).toEqual(visibleEntries());
  const {args, cwd} = JSON.parse(res.data.errors[0]!);
  expect(cwd).toBe(repo);
  expect(args.slice(0,4)).toEqual(["--home", home, "facts", "list"]);
  expect(args.slice(4).sort()).toEqual(["--all", "--grep=--stop & <text>", "--scope=repository", "--status=suspect", "--status=current", "--team=payments", "--grade=read", "--kind=fact", "--json"].sort());
});
for (const [name, bad] of Object.entries({ relative: { repo: "relative" }, "no status": { status: [] }, "a stored state": { status: ["active"] }, "a dash team": { team: "-x" }, "an unknown filter": { at: "HEAD" } })) {
  test(`facts list refuses ${name}`, async () => {
    const res = await createRunner({ bin: join(home, "reader"), home })({ cmd: "factsList", query: { ...listArgs(), ...bad } as never });
    expect(res).toMatchObject({ ok: false, problems: [{ code: "bad_request" }] });
  });
}

test("default read context is explicit; omitted optional metadata stays readable", async () => {
  const res = await get("/api/memory/f002");
  expect(res.status).toBe(200);
  const body = await res.json();
  expect(body.repo).toBe(process.cwd());
  expect(JSON.parse(body.errors[0]).args).toContain("--history");
  expect(body.entries[2].entry.revisions[0].grade).toBeNull();
  expect(body.entries[2].entry.revisions[0].evidence).toEqual({decided_by:"user",decided_on:"2026-11-01"});
});
test("installed-style default uses the non-repo server directory without any running team", async () => {
  // ui start sets cwd to the Teamwire home. Our disposable home has neither
  // a Git checkout nor a teams/ directory. The child reports its actual cwd.
  const cwd = spyOn(process, "cwd").mockReturnValue(home);
  try {
    const res = await get("/api/memory/f002");
    expect(res.status).toBe(200);
    const body = await res.json();
    expect(body.repo).toBe(home);
    expect(JSON.parse(body.errors[0]).cwd).toBe(home);
  } finally { cwd.mockRestore(); }
});

test("absent optional fields and explicit null evidence parse without inventing a grade", async () => {
  const res = await createRunner({ bin: join(home, "reader"), home })({ cmd: "factsList", query: { repo, grep: "optional" } });
  if (!res.ok) throw new Error(res.problems[0]?.detail);
  const decision = res.data.entries[2]!;
  expect(decision.grade).toBeUndefined();
  expect(decision.entry.purge).toBeUndefined();
  expect(decision.entry.revisions[0]!.evidence.source).toBeNull();
});
for (const suffix of ["?repo=relative", "?repo=/%00", "?kind=check", "?grade=lead", "?status=active", "?scope=all", "?team=-x", "?grep=x%0Ay", "?grep=", "?at=HEAD", "?repo=/a&repo=/b", "/--help", "/f002?team=payments",
  "?state=current", "?state=active,active", "?state=", "?after=2026-12-01", "?after=x~01KZ0000000000000000000001", "?after=2026-12-01T10:00:00.000Z~01KZ0000000000000000000001", "?after=01kz0000000000000000000001", "?repo=machines", "/repos?repo=/a", "/teams?team=x",
  "/status", "/status?ids=", "/status?ids=f001", "/status?ids=01KZ0000000000000000000001&repo=/a", `/status?ids=${Array(31).fill("01KZ0000000000000000000001").join(",")}`]) test(`refuses memory query ${suffix}`, async () => {
  expect((await get(`/api/memory${suffix}`)).status).toBe(400);
});

for (const suffix of ["/f002"]) for (const [name, why] of [["wrong-checkout", "does not exist"], ["reader", "not a directory"]] as const) {
  test(`bad read directory on /api/memory${suffix}: ${why}`, async () => {
    const dir = join(home, name);
    const res = await get(`/api/memory${suffix}?${new URLSearchParams({ repo: dir })}`);
    expect(res.status).toBe(400);
    const { code, detail } = await res.json();
    expect(code).toBe("bad_request");
    expect(detail).toContain(dir);
    expect(detail).toContain(why);
  });
}

test("a bad binary in a usable checkout is still a CLI error", async () => {
  const res = await createRunner({ bin: join(home, "no-teamwire") })({ cmd: "factsShow", repo, id: "f002" });
  expect(res).toMatchObject({ok:false, problems:[{code:"cli_failed",detail:expect.stringContaining("could not start")}]});
});

test("two otherwise valid statuses cannot silently choose the last one", async () => {
  const res = await get("/api/memory?status=current&status=old");
  expect(res.status).toBe(400);
  expect(await res.json()).toMatchObject({code:"bad_request", detail:"duplicate memory filter"});
});

test("a partial CLI exit preserves entries, JSON warnings and the process warning", async () => {
  const res = await createRunner({ bin: join(home, "reader"), home })({ cmd: "factsList", query: { repo, grep: "partial" } });
  if (!res.ok) throw new Error(res.problems[0]?.detail);
  expect(res.data.entries[0]!.display_id).toBe("f001");
  expect(JSON.parse(res.data.errors[0]!).args).toContain("--grep=partial");
  expect(res.problems).toContainEqual(expect.objectContaining({ detail: expect.stringContaining("exited 2: one store unavailable") }));
});

test("malformed nested CLI shape is an error", async () => {
  const res = await createRunner({ bin: join(home, "reader"), home })({ cmd: "factsList", query: { repo, grep: "malformed" } });
  expect(res).toMatchObject({ ok: false, problems: [{ code: "shape_changed" }] });
});
for (const p of ["/api/memory", "/api/memory/f002", "/api/memory/repos", "/api/memory/teams", "/api/memory/status?ids=01KZ0000000000000000000001", path(1)]) test(`read-only authenticated ${p}`, async () => {
  expect((await get(p,false)).status).toBe(403);
  expect((await get(p,true,"POST")).status).toBe(405);
});
for (const [day, want] of [[1,snapshot],[2,{entries:[],errors:[]}],[3,null]] as const) test(`selected archive ${day}: present, empty or absent`, async () => {
  const res = await get(path(day));
  expect(res.status).toBe(200);
  const body = await res.json();
  if (want === snapshot) {
    const {client_key, ...entry} = snapshot.entries[0]!;
    expect(body).toEqual({entries:[entry],errors:[]});
  } else expect(body).toEqual(want);
});
for (const [day,code] of [[4,"shape_changed"],[5,"too_large"],[6,"forbidden"],[7,"forbidden"],[8,"forbidden"],[9,"shape_changed"]] as const) test(`unsafe or unreadable snapshot ${day} cannot masquerade as unavailable`, async () => {
  const res = await get(path(day));
  expect(await res.json()).toMatchObject({code});
  expect(res.ok).toBe(false);
});
test("a snapshot parse error never returns the offending file bytes", async () => {
  const res = await get(path(11));
  expect(res.status).toBe(422);
  const body = await res.text();
  expect(body).toContain("shape_changed");
  expect(body).not.toContain("PRIVATE_SNAPSHOT_MARKER");
});

test("a symlinked archive root keeps the selected snapshot and refuses a sibling alias", async () => {
  const linkedHome = join(home, "linked-home");
  await mkdir(linkedHome);
  await symlink(join(home, "archive"), join(linkedHome, "archive"));
  const saved = await readArchiveMemory(linkedHome, archive(1));
  expect(saved).toMatchObject({ok:true, snapshot:{entries:[{display_id:"f003"}]}});
  expect(await readArchiveMemory(linkedHome, archive(2))).toEqual({ok:true, snapshot:{entries:[],errors:[]}});
  expect(await readArchiveMemory(linkedHome, archive(10))).toMatchObject({ok:false, problem:{code:"not_found"}});
});

test("an archive alias or encoded path cannot read a sibling snapshot", async () => {
  for (const name of [archive(10),"..%2Fmembers",`${archive(1)}%2Fother`]) {
    const res = await get(`/api/archives/${name}/memory`);
    expect(res.status).toBe(404);
    expect(await res.json()).toMatchObject({detail:`no archive named ${decodeURIComponent(name)}`});
  }
});
