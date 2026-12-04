import { expect, mock, spyOn, test } from "bun:test";
import { renderToStaticMarkup as render } from "react-dom/server";
import live from "../../fixtures/memory.json";
import archived from "../../fixtures/archive-memory.json";
import { FactSnapshot, FactsView, type MemoryQuery } from "../shared/memory.ts";
import { App } from "./App.tsx";
import { httpClient, mockClient, mockSnapshot } from "./api.ts";
import { Archive } from "./History.tsx";
import * as hooks from "./hooks.ts";
import { ClientContext } from "./hooks.ts";
import { joinAll } from "./model/teams.ts";
import { TeamDetail } from "./TeamDetail.tsx";
import { FactDetail } from "./FactDetail.tsx";
import { MemoryEntries, MemoryResults, parseMemoryFilters, SnapshotResults } from "./Memory.tsx";

const facts = FactsView.parse(live).entries;
const snapshot = FactSnapshot.parse(archived);
const repo = "/work/payments";
const archive = "payments-2026-11-01";
const ready = <T,>(data: T) => ({data,error:null,loading:false});

test("top-level Memory opens before the first team poll", () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, "location");
  Object.defineProperty(globalThis,"location",{value:{hash:"#/memory"},configurable:true});
  try {
    const html = render(<App client={mockClient} />);
    for (const text of ['href="#/memory"', "<h1>Memory</h1>", "Repository", "Originating team", "Status", "Grade", "Kind", "Scope", "suspect", "contradicted", "proposed", "purged"]) expect(html).toContain(text);
    expect(html).toContain("No checkout selected");
    expect(html).toContain("outside a Git checkout");
    expect(html).toContain("only machine entries");
  } finally { if (original) Object.defineProperty(globalThis,"location",original); else Reflect.deleteProperty(globalThis,"location"); }
});

test("applying filters from the payments tab still finds team-scoped proposals", async () => {
  const snapshot = mockSnapshot(0);
  const team = joinAll(snapshot.status, snapshot.teams).find(t => t.name === "payments");
  const html = render(<ClientContext.Provider value={mockClient}>
    <TeamDetail team={team} tab="memory" member={null} snapshot={snapshot}/>
  </ClientContext.Provider>);
  expect(html).toContain("Entries written by <strong>payments</strong>, across all scopes");
  expect(html).toContain("excerpts from member reports");
  const submitted = new FormData();
  // Take the team from the actual rendered form, not from the fixture's name.
  await new HTMLRewriter().on("form.memory-filters input[name]", { element(input) {
    submitted.set(input.getAttribute("name")!, input.getAttribute("value") ?? "");
  } }).transform(new Response(html)).text();
  submitted.set("scope", "team");
  submitted.set("status", "proposed");
  const query = parseMemoryFilters(submitted);
  if (!query.success) throw query.error;
  expect((await mockClient.memory(query.data)).entries.map(e=>e.display_id)).toEqual(["f005"]);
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

test("expanding a live entry reads history in the directory returned by its list", async () => {
  const view = await mockClient.memory({ team: "payments", repo: "/work/second-checkout" });
  const client = { ...mockClient, memoryDetail: mock(mockClient.memoryDetail) };
  // Run the history request that the effect would start in a browser.
  const loader = spyOn(hooks, "useLoad").mockImplementation(load => { void load(); return loading; });
  try {
    render(<ClientContext.Provider value={client}>
      <MemoryEntries view={view} picked="f003" pick={() => {}} refresh=""/>
    </ClientContext.Provider>);
    expect(client.memoryDetail.mock.calls).toEqual([["f003", "/work/second-checkout"]]);
  } finally { loader.mockRestore(); }
});
for (const [state,word] of [[loading,"Loading"],[{...loading,loading:false,error:"store unavailable"},"store unavailable"],[ready({repo,entries:[],errors:[]}),"No matching entries"],[ready({repo,entries:facts.slice(0,1),errors:["one row unreadable"]}),"one row unreadable"]] as const) test(`live results: ${word}`, () => {
  const html = render(<MemoryResults load={state} refresh=""/>);
  expect(html).toContain(word);
  if (word === "one row unreadable") expect(html).toContain("four seconds");
});
for (const [state,word] of [[loading,"Loading"],[ready(null),"Snapshot unavailable"],[ready({entries:[],errors:[]}),"No entries in this snapshot"],[{...loading,loading:false,error:"facts.json is malformed"},"facts.json is malformed"],[ready(snapshot),"Keep archived balances"]] as const) test(`snapshot results: ${word}`, () => {
  expect(render(<SnapshotResults load={state}/>)).toContain(word);
});

for (const [q,ids] of [
  [{},["f001","f003","f006"]], [{grep:"LEDGER",status:"suspect",scope:"repository",kind:"fact",grade:"read",team:"payments"},["f002"]],
  [{repo:"/different",scope:"repository"},[]], [{repo:"/different",scope:"machine",status:"old"},["f007"]],
  [{status:"proposed"},[]], [{status:"proposed",team:"payments",scope:"team"},["f005"]],
  [{kind:"decision"},["f003"]], [{grade:"checked"},["f006"]], [{status:"current",grep:"no match"},[]],
] satisfies [MemoryQuery,string[]][]) test(`mock list matches CLI visibility for ${JSON.stringify(q)}`, async () => {
  expect((await mockClient.memory(q)).entries.map(f => f.display_id).sort()).toEqual(ids);
});
test("mock list is newest revision only, detail is full history and echoes the read directory", async () => {
  const list = await mockClient.memory({status:"contradicted"});
  expect(list.repo).toBe(repo);
  expect(list.entries[0]!.entry.revisions.map(r=>r.n)).toEqual([2]);
  const shown = await mockClient.memoryDetail("f004",repo);
  expect(shown.repo).toBe(repo);
  expect(shown.entries[0]!.entry.revisions.map(r=>r.n)).toEqual([1,2]);
});
test("mock archive uses the exact directory, including absent versus empty", async () => {
  expect(await mockClient.archiveMemory(archive)).toEqual(snapshot);
  expect(await mockClient.archiveMemory("payments-2026-12-01")).toEqual({entries:[],errors:[]});
  expect(await mockClient.archiveMemory("ads-2026-10-07")).toBeNull();
});
test("HTTP client reads the same list, detail and archive contracts with encoded values", async () => {
  const previous = globalThis.fetch;
  const urls: string[] = [];
  try {
    globalThis.fetch = Object.assign(async (url: RequestInfo | URL) => {
      urls.push(String(url));
      return Response.json(String(url).includes("/archives/") ? archived : {...live,repo});
    }, previous);
    expect((await httpClient.memory({grep:"? &",repo})).entries).toEqual(facts);
    expect((await httpClient.memoryDetail("f002",repo)).entries[1]).toEqual(facts[1]);
    expect(await httpClient.archiveMemory(archive)).toEqual(snapshot);
    const [list, detail, arch] = urls.map(u=>new URL(u,"http://localhost"));
    expect(list!.pathname).toBe("/api/memory"); expect(list!.searchParams.get("grep")).toBe("? &");
    expect(detail!.pathname).toBe("/api/memory/f002"); expect(detail!.searchParams.get("repo")).toBe(repo);
    expect(arch!.pathname).toBe(`/api/archives/${archive}/memory`);
  } finally { globalThis.fetch = previous; }
});
