import { expect, mock, spyOn, test } from "bun:test";
import { renderToStaticMarkup as render } from "react-dom/server";
import live from "../../fixtures/memory.json";
import archived from "../../fixtures/archive-memory.json";
import { FactSnapshot, FactsView, MemoryPage, type EntryStatus, type MemoryQuery, type MemoryQueryInput } from "../shared/memory.ts";
import { App } from "./App.tsx";
import { httpClient, mockClient, mockSnapshot } from "./api.ts";
import { Archive } from "./History.tsx";
import * as hooks from "./hooks.ts";
import { ClientContext } from "./hooks.ts";
import { joinAll } from "./model/teams.ts";
import { TeamDetail } from "./TeamDetail.tsx";
import { FactDetail } from "./FactDetail.tsx";
import { Memory, MemoryEntries, MemoryResults, Pager, parseMemoryFilters, SnapshotResults } from "./Memory.tsx";
import { mockPage } from "./mockMemory.ts";
import { href, memoryQueryOf } from "./model/route.ts";
import type { ReactElement, ReactNode } from "react";

const facts = FactsView.parse(live).entries;
const snapshot = FactSnapshot.parse(archived);
const repo = "/work/payments";
const archive = "payments-2026-11-01";
const ready = <T,>(data: T) => ({data,error:null,loading:false});

/** Renders with the hash set, as the browser would hold it. */
function atHash<T>(hash: string, run: () => T): T {
  const original = Object.getOwnPropertyDescriptor(globalThis, "location");
  Object.defineProperty(globalThis,"location",{value:{hash},configurable:true});
  try { return run(); }
  finally { if (original) Object.defineProperty(globalThis,"location",original); else Reflect.deleteProperty(globalThis,"location"); }
}
/** Answers each `useLoad` by its key, as the effect would once the request returned; the rest stay loading. */
function loadsBy(answers: Record<string, unknown>) {
  return spyOn(hooks, "useLoad").mockImplementation(((_load: unknown, key: string) =>
    key in answers ? ready(answers[key]) : {loading:true,error:null,data:null}) as typeof hooks.useLoad);
}
const pageOf = (q: MemoryQueryInput, limit?: number) => mockPage(q as MemoryQuery, limit);

test("top-level Memory opens before the first team poll", () => {
  const html = atHash("#/memory", () => render(<App client={mockClient} />));
  for (const text of ['href="#/memory"', "<h1>Memory</h1>", "Repository", "Originating team", "Stored state", "Grade", "Kind", "Scope", "All repositories", "Machine only", "retired", "purged", "newest-created first"]) expect(html).toContain(text);
  expect(html).not.toContain("Absolute path");
  expect(html).not.toMatch(/<input[^>]*name="(repo|team)"/);
});

test("the repository and team pickers list what the reader returned, with All repositories first and chosen", async () => {
  const repos = { store: "ok", machine: 1, total: 12, repos: [
    { key: "/work/payments/.git", name: "payments", checkout: "/work/payments", count: 9 },
    { key: "/work/gone/.git", name: "gone", checkout: null, count: 2 },
  ] };
  const teams = { store: "ok", teams: [{ name: "payments", count: 9 }, { name: "nightly", count: 3 }] };
  const loads = loadsBy({ repos, teams });
  try {
    const html = atHash("#/memory", () => render(<ClientContext.Provider value={mockClient}><Memory/></ClientContext.Provider>));
    const repoSelect = /<select name="repo">(.*?)<\/select>/.exec(html)?.[1] ?? "";
    expect([...repoSelect.matchAll(/<option value="([^"]*)"/g)].map(m => m[1])).toEqual(["all", "machine", "/work/payments/.git", "/work/gone/.git"]);
    expect(repoSelect).toMatch(/<option value="all" selected="">All repositories · 12 entries<\/option>/);
    expect(repoSelect).toContain("Machine only · 1 entries");
    expect(repoSelect).toContain("payments · /work/payments · 9 entries");
    expect(repoSelect).toContain("gone · checkout not found · 2 entries");
    const teamSelect = /<select name="team">(.*?)<\/select>/.exec(html)?.[1] ?? "";
    expect([...teamSelect.matchAll(/<option value="([^"]*)"/g)].map(m => m[1])).toEqual(["", "payments", "nightly"]);
    // The default states are active and proposed.
    expect(html).toMatch(/checked="" value="active"/);
    expect(html).toMatch(/checked="" value="proposed"/);
    expect(html).not.toMatch(/checked="" value="retired"/);
  } finally { loads.mockRestore(); }
});

test("filters and the page live in the URL hash, so a reload shows the same view", () => {
  const query: MemoryQuery = { repo: "/work/payments/.git", team: "payments", grep: "ledger & 100%", state: ["active", "retired"], grade: "read", after: "01KBG7EF2KMNT1H8QXBFC92D84" };
  const hash = href.memory(query);
  expect(memoryQueryOf(hash)).toEqual({ query, dropped: false });
  const client = { ...mockClient, memory: mock(mockClient.memory) };
  const loader = spyOn(hooks, "useLoad").mockImplementation(load => { void load(); return loading; });
  try {
    const html = atHash(hash, () => render(<App client={client} />));
    expect(client.memory.mock.calls).toEqual([[query]]);
    expect(html).toContain('value="ledger &amp; 100%"');
    expect(html).toMatch(/checked="" value="retired"/);
    expect(html).not.toMatch(/checked="" value="proposed"/);
    expect(html).toMatch(/<option value="read" selected="">/);
  } finally { loader.mockRestore(); }
  for (const bad of ["#/memory?state=current", "#/memory?repo=relative", "#/memory?state=active&state=retired", "#/memory?at=HEAD"]) {
    expect(memoryQueryOf(bad)).toEqual({ query: {}, dropped: true });
  }
  expect(memoryQueryOf("#/memory")).toEqual({ query: {}, dropped: false });
  expect(href.memory()).toBe("#/memory");
});

test("the next-page control asks for the page after the last entry shown", async () => {
  const query: MemoryQuery = { repo: "/work/payments/.git" };
  const first = pageOf(query, 2);
  expect(first.entries.map(r => r.entry.display_id)).toEqual(["f006", "f005"]);
  const setQuery = mock((_: MemoryQuery) => {});
  const tree = Pager({ page: first, query, setQuery });
  const buttons = findAll(tree, el => el.type === "button");
  expect(buttons.map(b => text(b.props.children))).toEqual(["Previous page", "Next page"]);
  expect(buttons[0]!.props.disabled).toBe(true);
  (buttons[1]!.props.onClick as () => void)();
  expect(setQuery.mock.calls).toEqual([[{ ...query, after: first.next! }]]);
  const second = await mockClient.memory(setQuery.mock.calls[0]![0]);
  expect(second.entries.map(r => r.entry.display_id)).toEqual(["f004", "f003", "f002", "f001"].slice(0, 30));
  expect(second).toMatchObject({ offset: 2, total: 6, prev: { after: null } });
  // Previous on the second page returns to the first.
  const back = findAll(Pager({ page: second, query: { ...query, after: first.next! }, setQuery }), el => el.type === "button")[0]!;
  (back.props.onClick as () => void)();
  expect(setQuery.mock.calls[1]).toEqual([{ ...query, after: undefined }]);
  expect(render(<>{tree}</>)).toContain("1–2 of 6");
});

test("an active entry shows the evaluated status once it arrives, in place of its stored state", () => {
  const page = pageOf({ repo: "/work/payments/.git" });
  const ids = page.entries.filter(r => r.entry.state === "active").map(r => r.entry.ulid).join(",");
  const props = { page, refresh: "", query: {}, setQuery: () => {} };
  const before = loadsBy({});
  let html: string;
  try { html = render(<ClientContext.Provider value={mockClient}><MemoryEntries {...props}/></ClientContext.Provider>); }
  finally { before.mockRestore(); }
  expect(html).toContain("checking status");
  expect(html).not.toContain(">suspect<");
  const statuses = new Map<string, EntryStatus>([
    ["01KBG7EF2KMNT1H8QXBFC92D81", { ulid: "01KBG7EF2KMNT1H8QXBFC92D81", status: "suspect", reason: null }],
    ["01KBG7EF2KMNT1H8QXBFC92D83", { ulid: "01KBG7EF2KMNT1H8QXBFC92D83", status: null, reason: "checkout not found" }],
  ]);
  const after = loadsBy({ [ids]: statuses });
  try { html = render(<ClientContext.Provider value={mockClient}><MemoryEntries {...props}/></ClientContext.Provider>); }
  finally { after.mockRestore(); }
  expect(html).toContain('<span class="chip">suspect</span>');
  // Each row shows when the entry last changed, since the list is in creation order.
  expect(html).toContain('changed <time dateTime="2026-11-02T11:10:00.000Z">2026-11-02</time>');
  expect(html).toContain("status unknown: checkout not found");
  expect(html).not.toContain("checking status");
  // The proposed entry keeps its stored state: no status is asked for it.
  expect(ids).not.toContain("01KBG7EF2KMNT1H8QXBFC92D84");
  expect(html).toContain("proposed · not accepted");
});

test("the status request names only the page's active entries", async () => {
  const page = pageOf({ state: "active,proposed,retired" });
  const client = { ...mockClient, memoryStatus: mock(mockClient.memoryStatus) };
  const loader = spyOn(hooks, "useLoad").mockImplementation(load => { void load(); return loading; });
  try {
    render(<ClientContext.Provider value={client}><MemoryEntries page={page} refresh="" query={{}} setQuery={() => {}}/></ClientContext.Provider>);
  } finally { loader.mockRestore(); }
  expect(client.memoryStatus.mock.calls.length).toBe(1);
  const asked = client.memoryStatus.mock.calls[0]![0];
  expect(asked.map(u => facts.find(f => f.entry.ulid === u)!.display_id).sort()).toEqual(["f001", "f002", "f003", "f004", "f006", "f007"]);
});

test("applying filters from the payments tab still finds team-scoped proposals", async () => {
  const snapshot = mockSnapshot(0);
  const team = joinAll(snapshot.status, snapshot.teams).find(t => t.name === "payments");
  const html = atHash("#/team/payments/memory", () => render(<ClientContext.Provider value={mockClient}>
    <TeamDetail team={team} tab="memory" member={null} snapshot={snapshot}/>
  </ClientContext.Provider>));
  expect(html).toContain("Entries written by <strong>payments</strong>, across all scopes");
  expect(html).toContain("excerpts from member reports");
  expect(html).not.toContain('<select name="team">');
  const submitted = new FormData();
  // Take the team from the actual rendered form, not from the fixture's name.
  await new HTMLRewriter().on("form.memory-filters input[name]", { element(input) {
    if (input.getAttribute("type") !== "checkbox") submitted.set(input.getAttribute("name")!, input.getAttribute("value") ?? "");
  } }).transform(new Response(html)).text();
  submitted.set("scope", "team");
  submitted.append("state", "proposed");
  const query = parseMemoryFilters(submitted);
  if (!query.success) throw query.error;
  expect(query.data).toEqual({ team: "payments", scope: "team", state: ["proposed"] });
  expect((await mockClient.memory(query.data)).entries.map(e=>e.entry.display_id)).toEqual(["f005"]);
});

for (const [id, words] of [
  ["f001", ["bun test ledger", "12 pass", "Exit code", "e102b64", "Recheck", "member", "api", "PAY-412"]],
  ["f002", ["suspect", "read", "Changed paths", "src/ledger.ts:48", "f6c12ea", "anchor changed"]],
  ["f003", ["Decided by", "user", "2026-11-01"]],
  ["f004", ["contradicted", "Revision 1", "Revision 2", "Initial result before settlement support.", "one pending row", "de211e6", "lead", "4 s"]],
  ["f005", ["proposed", "not accepted", "Payments maintainer"]],
  ["f008", ["Superseded by the settled schema", "f006"]],
  ["f010", ["Purged", "Removed private content", "user"]],
] as const) test(`history renders ${id} as evidence, not controls`, () => {
  const row = facts.find(f => f.display_id === id)!;
  const html = render(<FactDetail entry={row.entry} listed={row}/>);
  for (const word of words) expect(html).toContain(word);
  expect(html).not.toMatch(/<(button|form)\b/);
  if (id === "f003") expect(html).not.toContain("Grade");
});

test("the selected archive page includes its memory snapshot", async () => {
  const archives = await mockClient.archives();
  // Server rendering doesn't run effects; start the archive list in its loaded state.
  const list = spyOn(hooks, "useLoad").mockReturnValueOnce(ready(archives));
  try {
    const html = render(<ClientContext.Provider value={mockClient}>
      <Archive dir={archive} member={null}/>
    </ClientContext.Provider>);
    expect(html).toContain(`<h1>${archive}</h1>`);
    expect(html).toContain("<h2>Memory snapshot</h2>");
  } finally { list.mockRestore(); }
});

test("archive detail shows only recorded state, not evaluated status", () => {
  const e = snapshot.entries[0]!;
  const html = render(<FactDetail entry={{...e,revisions:e.revisions.map(r=>({...r,text:"<script>archived</script>"}))}}/>);
  for (const word of ["Recorded state", "active", "&lt;script&gt;archived&lt;/script&gt;"]) expect(html).toContain(word);
  expect(html).not.toContain("current");
});
const loading = {loading:true,error:null,data:null};

test("expanding a live entry reads history in the checkout the reader named", async () => {
  const page = pageOf({ repo: "/work/payments/.git" });
  const moved = { ...page, entries: page.entries.map(r => ({ ...r, checkout: "/work/second-checkout" })) };
  const client = { ...mockClient, memoryDetail: mock(mockClient.memoryDetail) };
  // Run the history request that the effect would start in a browser.
  const loader = spyOn(hooks, "useLoad").mockImplementation(load => { void load(); return loading; });
  try {
    render(<ClientContext.Provider value={client}>
      <MemoryEntries page={moved} refresh="" query={{}} setQuery={() => {}} open="f003"/>
    </ClientContext.Provider>);
    expect(client.memoryDetail.mock.calls).toEqual([["f003", "/work/second-checkout"]]);
  } finally { loader.mockRestore(); }
});
test("an entry whose checkout is gone shows its stored history and runs no teamwire call", () => {
  const page = pageOf({ grep: "f002" });
  const gone = { ...page, entries: page.entries.map(r => ({ ...r, checkout: null })) };
  const client = { ...mockClient, memoryDetail: mock(mockClient.memoryDetail) };
  const loader = spyOn(hooks, "useLoad").mockImplementation(load => { void load(); return loading; });
  try {
    const html = render(<ClientContext.Provider value={client}>
      <MemoryEntries page={gone} refresh="" query={{}} setQuery={() => {}} open="f002"/>
    </ClientContext.Provider>);
    expect(html).toContain("Checkout not found");
    expect(html).toContain("History of f002");
    expect(client.memoryDetail.mock.calls).toEqual([]);
  } finally { loader.mockRestore(); }
});
const emptyPage = MemoryPage.parse({ store: "ok", entries: [], total: 0, offset: 0, next: null, prev: null, errors: [] });
for (const [state,word] of [
  [loading,"Loading"],
  [{...loading,loading:false,error:"cli_failed: server error"},"server error"],
  [{...loading,loading:false,error:"store_refused: /h/facts/facts.db is at schema version 2, and this dashboard reads version 1 at most. Update the dashboard."},"The fact store cannot be read: /h/facts/facts.db is at schema version 2"],
  [ready({...emptyPage, store:"missing"}),"No fact store yet"],
  [ready(emptyPage),"No matching entries"],
  [ready({...pageOf({}), errors:["f011: a stored JSON column cannot be read"]}),"f011: a stored JSON column cannot be read"],
] as const) test(`live results: ${word}`, () => {
  const loads = loadsBy({});
  let html: string;
  try { html = render(<ClientContext.Provider value={mockClient}><MemoryResults load={state as hooks.Loaded<MemoryPage>} refresh="" query={{}} setQuery={() => {}}/></ClientContext.Provider>); }
  finally { loads.mockRestore(); }
  expect(html).toContain(word);
  if (word === "No fact store yet") expect(html).not.toContain("alert");
  if (word.startsWith("The fact store")) expect(html).toContain('role="alert"');
  if (word.startsWith("f011")) expect(html).toContain("four seconds");
});
for (const [state,word] of [[loading,"Loading"],[ready(null),"Snapshot unavailable"],[ready({entries:[],errors:[]}),"No entries in this snapshot"],[{...loading,loading:false,error:"facts.json is malformed"},"facts.json is malformed"],[ready(snapshot),"Keep archived balances"]] as const) test(`snapshot results: ${word}`, () => {
  expect(render(<SnapshotResults load={state}/>)).toContain(word);
});

for (const [q,ids] of [
  [{},["f001","f002","f003","f004","f005","f006","f007"]],
  [{grep:"LEDGER"},["f001","f002","f006"]], [{grep:"f003"},["f003"]],
  [{repo:"machine"},["f007"]], [{repo:"/different/.git"},[]],
  [{kind:"decision"},["f003"]], [{grade:"checked"},["f006"]],
  [{state:"proposed"},["f005"]], [{state:"retired,rejected,purged"},["f008","f009","f010"]],
  [{team:"payments",scope:"team",state:"proposed"},["f005"]], [{grep:"ledger",state:"purged"},[]],
] satisfies [MemoryQueryInput,string[]][]) test(`mock list matches the reader for ${JSON.stringify(q)}`, async () => {
  expect((await mockClient.memory(q as MemoryQuery)).entries.map(f => f.entry.display_id).sort()).toEqual(ids);
});
test("mock repositories, teams and status come from the same fixture", async () => {
  expect(await mockClient.memoryRepos()).toEqual({ store: "ok", machine: 1, total: 10, repos: [{ key: "/work/payments/.git", name: "payments", checkout: "/work/payments", count: 9 }] });
  expect(await mockClient.memoryTeams()).toEqual({ store: "ok", teams: [{ name: "payments", count: 9 }] });
  const { entries } = await mockClient.memoryStatus(facts.map(f => f.entry.ulid));
  expect(entries.map(e => e.status)).toEqual(["current", "suspect", "current", "contradicted", "current", "old"]);
});
test("mock detail is full history and echoes the read directory", async () => {
  const shown = await mockClient.memoryDetail("f004",repo);
  expect(shown.repo).toBe(repo);
  expect(shown.entries[0]!.entry.revisions.map(r=>r.n)).toEqual([1,2]);
});
test("mock archive uses the exact directory, including absent versus empty", async () => {
  expect(await mockClient.archiveMemory(archive)).toEqual(snapshot);
  expect(await mockClient.archiveMemory("payments-2026-12-01")).toEqual({entries:[],errors:[]});
  expect(await mockClient.archiveMemory("ads-2026-10-07")).toBeNull();
});
test("HTTP client reads the same page, lists, status, detail and archive contracts with encoded values", async () => {
  const previous = globalThis.fetch;
  const urls: string[] = [];
  const page = pageOf({});
  const answers: Record<string, unknown> = {
    "/api/memory": page, "/api/memory/repos": await mockClient.memoryRepos(), "/api/memory/teams": await mockClient.memoryTeams(),
    "/api/memory/status": { entries: [{ ulid: facts[1]!.entry.ulid, status: "suspect", reason: null }] }, "/api/memory/f002": {...live,repo},
  };
  try {
    globalThis.fetch = Object.assign(async (url: RequestInfo | URL) => {
      urls.push(String(url));
      const path = new URL(String(url), "http://localhost").pathname;
      return Response.json(path.includes("/archives/") ? archived : answers[path]);
    }, previous);
    const query: MemoryQuery = { grep: "? &", repo: "/work/payments/.git", state: ["active", "retired"], after: "01KBG7EF2KMNT1H8QXBFC92D84" };
    expect(await httpClient.memory(query)).toEqual(page);
    expect((await httpClient.memoryRepos()).repos[0]!.name).toBe("payments");
    expect((await httpClient.memoryTeams()).teams).toEqual([{ name: "payments", count: 9 }]);
    expect((await httpClient.memoryStatus([facts[1]!.entry.ulid, facts[2]!.entry.ulid])).entries[0]!.status).toBe("suspect");
    expect((await httpClient.memoryDetail("f002",repo)).entries[1]).toEqual(facts[1]);
    expect(await httpClient.archiveMemory(archive)).toEqual(snapshot);
    const [list, repos, teams, status, detail, arch] = urls.map(u=>new URL(u,"http://localhost"));
    expect(list!.pathname).toBe("/api/memory");
    expect(Object.fromEntries(list!.searchParams)).toEqual({ grep: "? &", repo: "/work/payments/.git", state: "active,retired", after: query.after! });
    expect(repos!.pathname).toBe("/api/memory/repos"); expect(teams!.pathname).toBe("/api/memory/teams");
    expect(status!.pathname).toBe("/api/memory/status"); expect(status!.searchParams.get("ids")).toBe(`${facts[1]!.entry.ulid},${facts[2]!.entry.ulid}`);
    expect(detail!.pathname).toBe("/api/memory/f002"); expect(detail!.searchParams.get("repo")).toBe(repo);
    expect(arch!.pathname).toBe(`/api/archives/${archive}/memory`);
  } finally { globalThis.fetch = previous; }
});

/** Every element in a tree built by calling a hook-free component as a function. */
function findAll(node: ReactNode, match: (el: ReactElement<Record<string, unknown>>) => boolean): ReactElement<Record<string, any>>[] {
  if (Array.isArray(node)) return node.flatMap(n => findAll(n, match));
  if (!node || typeof node !== "object" || !("props" in node)) return [];
  const el = node as ReactElement<Record<string, any>>;
  return [...(match(el) ? [el] : []), ...findAll(el.props.children as ReactNode, match)];
}
const text = (n: unknown): string => Array.isArray(n) ? n.map(text).join("") : typeof n === "string" || typeof n === "number" ? String(n) : "";
