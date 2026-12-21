import { useState, type FormEvent } from "react";
import {
  DEFAULT_STATES, FactGrade, FactKind, FactScope, MemoryQuery, StoredState,
  type EntryStatus, type FactSnapshot, type MemoryPage, type MemoryRepos, type MemoryRow, type MemoryTeams,
} from "../shared/memory.ts";
import { Empty, ErrorNote, Loading } from "./components.tsx";
import { FactDetail } from "./FactDetail.tsx";
import { REFRESH_MS, useClient, useHash, useLoad, useNow, type Loaded } from "./hooks.ts";
import { href, memoryQueryOf } from "./model/route.ts";

function Choices({ label, name, options, initial, any }: {
  label: string; name: string; options: readonly (string | { value: string; label: string })[]; initial?: string; any?: string;
}) {
  return <label>{label}<select name={name} defaultValue={initial ?? ""}>
    {any !== undefined && <option value="">{any}</option>}
    {options.map(o => typeof o === "string" ? <option key={o} value={o}>{o}</option> : <option key={o.value} value={o.value}>{o.label}</option>)}
  </select></label>;
}

/** The form's filters as a query. Checked states are a list; a blank field is no filter; a new filter starts at page one. */
export function parseMemoryFilters(fields: FormData) {
  const states = fields.getAll("state").map(String);
  const rest = [...fields].filter(([name, value]) => name !== "state" && value !== "");
  return MemoryQuery.safeParse({ ...Object.fromEntries(rest), ...(states.length ? { state: states } : {}) });
}

const repoLabel = (r: MemoryRepos["repos"][number]) =>
  `${r.name} · ${r.checkout ?? "checkout not found"} · ${r.count} ${r.count === 1 ? "entry" : "entries"}`;

/** The repositories and teams to pick from. Until they load, or if they fail, the fixed choices still work. */
function Pickers({ query, team, repos, teams }: { query: MemoryQuery; team?: string; repos: Loaded<MemoryRepos>; teams: Loaded<MemoryTeams> }) {
  const repoOptions = [
    { value: "all", label: `All repositories${repos.data ? ` · ${repos.data.total} entries` : ""}` },
    { value: "machine", label: `Machine only${repos.data ? ` · ${repos.data.machine} entries` : ""}` },
    ...(repos.data?.repos ?? []).map(r => ({ value: r.key, label: repoLabel(r) })),
  ];
  // A repository named in a link but gone from the store still shows, so the form says what is applied.
  if (query.repo && !repoOptions.some(o => o.value === query.repo)) repoOptions.push({ value: query.repo, label: `${query.repo} (not in the store)` });
  return <>
    <Choices name="repo" label="Repository" options={repoOptions} initial={query.repo ?? "all"}/>
    {team ? <input type="hidden" name="team" value={team}/> :
      <Choices name="team" label="Originating team" any="Any team" initial={query.team}
        options={[...(teams.data?.teams ?? []).map(t => ({ value: t.name, label: `${t.name} · ${t.count}` })),
          ...(query.team && !teams.data?.teams.some(t => t.name === query.team) ? [query.team] : [])]}/>}
  </>;
}

export function Memory({ team }: { team?: string }) {
  const hash = useHash();
  const [local, setLocal] = useState<MemoryQuery>({});
  // The top-level page keeps its view in the URL hash; a team tab keeps it here, fixed to the team.
  const fromHash = team ? { query: local, dropped: false } : memoryQueryOf(hash);
  const query: MemoryQuery = team ? { ...fromHash.query, team } : fromHash.query;
  const setQuery = (q: MemoryQuery) => team ? setLocal(q) : void (location.hash = href.memory(q));
  const [validation, setValidation] = useState("");
  const [serial, reload] = useState(0);
  const tick = useNow(REFRESH_MS);
  const client = useClient();
  const repos = useLoad(() => client.memoryRepos(), "repos", String(serial));
  const teams = useLoad(() => client.memoryTeams(), "teams", String(serial));
  function apply(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const result = parseMemoryFilters(new FormData(e.currentTarget));
    if (!result.success) {
      setValidation(`Invalid ${String(result.error.issues[0]?.path[0] ?? "filter")}. Use plain search text and at least one state.`);
      return;
    }
    setValidation("");
    setQuery(result.data);
    reload(n=>n+1);
  }
  const states = query.state ?? DEFAULT_STATES;
  return <section className="memory" aria-label="Memory">
    <div className="page-head">
      {team ? <h2>Memory</h2> : <h1>Memory</h1>}
      <p className="lede">{team ? <>Entries written by <strong>{team}</strong>, across all scopes.</> : "Browse graded facts and stored decisions across every repository."}</p>
      {team && <p className="quiet">The Decisions tab shows excerpts from member reports, not these stored decisions.</p>}
    </div>
    <form key={`filters:${JSON.stringify(query)}`} className="memory-filters" role="search" onSubmit={apply}>
      <Pickers query={query} team={team} repos={repos} teams={teams}/>
      <label className="memory-wide">Search entry text<input name="grep" type="search" maxLength={200} defaultValue={query.grep} placeholder="Words in the latest revision, or an ID such as f042"/></label>
      <Choices name="scope" label="Scope" any="Any scope" options={FactScope.options} initial={query.scope}/>
      <Choices name="grade" label="Grade" any="Any grade" options={FactGrade.options} initial={query.grade}/>
      <Choices name="kind" label="Kind" any="Any kind" options={FactKind.options} initial={query.kind}/>
      <fieldset className="memory-states"><legend>Stored state</legend>
        {StoredState.options.map(s => <label key={s}><input type="checkbox" name="state" value={s} defaultChecked={states.includes(s)}/>{s}</label>)}
      </fieldset>
      <button className="btn primary" type="submit">Apply filters</button>
      <button className="btn" type="button" onClick={(event) => {
        event.currentTarget.form?.reset();
        setValidation("");
        setQuery({});
      }}>Clear filters</button>
    </form>
    {validation && <ErrorNote>{validation}</ErrorNote>}
    {fromHash.dropped && <ErrorNote>This link's filters could not be read, so the page shows the default view.</ErrorNote>}
    <LivePage key={`page:${JSON.stringify(query)}`} query={query} setQuery={setQuery} refresh={`${tick}:${serial}`} onRefresh={()=>reload(n=>n+1)}/>
  </section>;
}

function LivePage({query, setQuery, refresh, onRefresh}: {query: MemoryQuery; setQuery: (q: MemoryQuery) => void; refresh: string; onRefresh: () => void}) {
  const client = useClient();
  const load = useLoad(() => client.memory(query), JSON.stringify(query), refresh);
  return <>
    <div className="memory-context"><span className="sub">Stored entries from facts.db, newest-created first. Status appears for active entries once teamwire has checked them.</span>
      <button className="btn" onClick={onRefresh}>Refresh</button></div>
    <MemoryResults load={load} refresh={refresh} query={query} setQuery={setQuery}/>
  </>;
}

function Warnings({errors}: {errors: string[]}) {
  return errors.length ? <ErrorNote>Partial read: {errors.join("; ")}</ErrorNote> : null;
}

/** A store teamwire wrote in a newer schema, or that is not a fact store at all, is said plainly. */
function loadError(error: string): string {
  return error.startsWith("store_refused: ") ? `The fact store cannot be read: ${error.slice("store_refused: ".length)}` : error;
}

interface Paging { query: MemoryQuery; setQuery: (q: MemoryQuery) => void }

export function MemoryResults({load, refresh, query, setQuery}: {load: Loaded<MemoryPage>; refresh: string} & Paging) {
  if (load.loading) return <Loading what="memory"/>;
  if (load.error) return <ErrorNote>{loadError(load.error)}</ErrorNote>;
  if (!load.data) return null;
  if (load.data.store === "missing") return <Empty title="No fact store yet">teamwire creates facts.db when the first fact or decision is recorded.</Empty>;
  return <MemoryEntries page={load.data} refresh={refresh} query={query} setQuery={setQuery}/>;
}

/** Loads the evaluated status of the page's active entries, after the page itself is on screen. */
function useStatuses(page: MemoryPage, refresh: string): Loaded<Map<string, EntryStatus>> {
  const client = useClient();
  const ids = page.entries.filter(r => r.entry.state === "active").map(r => r.entry.ulid);
  return useLoad(async () => ids.length ? new Map((await client.memoryStatus(ids)).entries.map(s => [s.ulid, s])) : new Map(), ids.join(","), refresh);
}

/** Previous and next move the cursor in the query; the page number shows as the entries' place in the total. */
export function Pager({page, query, setQuery}: {page: MemoryPage} & Paging) {
  const {entries, total, offset} = page;
  if (total <= entries.length && offset === 0) return null;
  return <nav className="memory-pager" aria-label="Pages">
    <button className="btn" disabled={!page.prev} onClick={() => page.prev && setQuery({ ...query, after: page.prev.after ?? undefined })}>Previous page</button>
    <span>{entries.length ? `${offset + 1}–${offset + entries.length}` : "none"} of {total}</span>
    <button className="btn" disabled={!page.next} onClick={() => page.next && setQuery({ ...query, after: page.next })}>Next page</button>
  </nav>;
}

/** `open` names an entry whose history starts expanded. */
export function MemoryEntries({page, refresh, query, setQuery, open}: {page: MemoryPage; refresh: string; open?: string} & Paging) {
  const [picked, pick] = useState<string | null>(open ?? null);
  const statuses = useStatuses(page, refresh);
  const {entries, errors, total} = page;
  const pager = <Pager page={page} query={query} setQuery={setQuery}/>;
  return <>
    <Warnings errors={errors}/>
    {statuses.error && <ErrorNote>Status unavailable: {statuses.error}</ErrorNote>}
    {!entries.length && !errors.length && <Empty title="No matching entries">Try another repository, team, state or search.</Empty>}
    {entries.length > 0 && <><h2>Entries ({total})</h2>{pager}<ul className="memory-entries">
      {entries.map(row => <li key={row.entry.ulid}>
        <button className="memory-summary" aria-expanded={picked === row.entry.display_id} onClick={()=>pick(picked === row.entry.display_id ? null : row.entry.display_id)}>
          <span className="memory-title"><code>{row.entry.display_id}</code> {row.text || "(No stored text)"}</span>
          <span className="meta"><StateChip row={row} status={statuses.data?.get(row.entry.ulid)} checking={statuses.loading}/>
            <span>{row.entry.kind} · {row.entry.scope}{row.grade && ` · ${row.grade}`}{row.entry.team_name && ` · ${row.entry.team_name}`}</span>
            <span className="quiet">changed <time dateTime={row.entry.updated_at}>{row.entry.updated_at.slice(0, 10)}</time></span></span>
        </button>
        {picked === row.entry.display_id && <LiveDetail key={row.entry.ulid} row={row} status={statuses.data?.get(row.entry.ulid)} refresh={refresh}/>}
      </li>)}
    </ul>{pager}</>}
  </>;
}

/** An active entry shows its evaluated status once teamwire answers; until then, or when it cannot, its stored state and why. */
function StateChip({row, status, checking}: {row: MemoryRow; status: EntryStatus | undefined; checking: boolean}) {
  const state = row.entry.state;
  if (state !== "active") return <span className="chip">{state === "proposed" ? "proposed · not accepted" : state}</span>;
  if (status?.status) return <span className="chip">{status.status}</span>;
  return <><span className="chip">active</span>
    <span className="quiet">{checking ? "checking status…" : `status unknown${status?.reason ? `: ${status.reason}` : ""}`}</span></>;
}

function LiveDetail({row, status, refresh}: { row: MemoryRow; status: EntryStatus | undefined; refresh: string }) {
  const client = useClient();
  const id = row.entry.display_id;
  const checkout = row.checkout;
  const load = useLoad(() => checkout ? client.memoryDetail(id, checkout) : Promise.resolve(null), JSON.stringify([id, checkout]), refresh);
  if (!checkout) return <><p className="quiet">Checkout not found: no checkout of this repository exists on this machine, so this is the stored history, without a status.</p>
    <FactDetail entry={row.entry}/></>;
  if (load.loading) return <Loading what="entry history"/>;
  if (load.error) return <><ErrorNote>{load.error}</ErrorNote><FactDetail entry={row.entry}/></>;
  const listed = load.data?.entries.find(r => r.display_id === id);
  return <><Warnings errors={load.data?.errors ?? []}/>
    {listed ? <FactDetail entry={listed.entry} listed={listed}/> : <FactDetail entry={row.entry} listed={undefined}/>}
    {!listed && status?.reason && <p className="quiet">{status.reason}</p>}</>;
}

export function ArchiveMemory({ dir }: { dir: string }) {
  const client = useClient();
  const load = useLoad(() => client.archiveMemory(dir), dir);
  return <section className="memory" aria-label="Archived memory"><h2>Memory snapshot</h2>
    <p className="sub">Stored in this archive at close. Recorded state is not today’s evaluated status.</p>
    <SnapshotResults load={load}/>
  </section>;
}
export function SnapshotResults({load}: {load: Loaded<FactSnapshot | null>}) {
  if (load.loading) return <Loading what="memory snapshot"/>;
  if (load.error) return <ErrorNote>{load.error}</ErrorNote>;
  if (!load.data) return <p className="quiet">Snapshot unavailable: this archive has no facts.json.</p>;
  const { entries, errors } = load.data;
  return <><Warnings errors={errors}/>
    {!entries.length && !errors.length && <p className="quiet">No entries in this snapshot.</p>}
    {entries.map(e=><details className="memory-record" key={e.ulid}>
      <summary><code>{e.display_id}</code> {e.revisions.at(-1)?.text || "(No stored text)"} <span className="sub"> · {e.kind} · {e.scope} · recorded {e.state}</span></summary>
      <FactDetail entry={e}/>
    </details>)}
  </>;
}
