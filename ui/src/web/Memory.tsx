import { useState, type FormEvent } from "react";
import { FactGrade, FactKind, FactScope, FactStatus, MemoryQuery, type FactSnapshot, type MemoryView } from "../shared/memory.ts";
import { Empty, ErrorNote, Loading } from "./components.tsx";
import { FactDetail } from "./FactDetail.tsx";
import { REFRESH_MS, useClient, useLoad, useNow, type Loaded } from "./hooks.ts";

function Choices({ label, name, options, initial }: { label: string; name: string; options: readonly string[]; initial?: string }) {
  return <label>{label}<select name={name} defaultValue={initial ?? ""}>
    {!initial && <option value="">Any {name}</option>}
    {options.map(v => <option key={v} value={v}>{v}</option>)}
  </select></label>;
}

export function parseMemoryFilters(fields: FormData) {
  return MemoryQuery.safeParse(Object.fromEntries([...fields].filter(([,value]) => value !== "")));
}

export function Memory({ team }: { team?: string }) {
  const [query, setQuery] = useState<MemoryQuery>(team ? { team } : {});
  const [validation, setValidation] = useState("");
  const [serial, reload] = useState(0);
  const tick = useNow(REFRESH_MS);
  function apply(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const result = parseMemoryFilters(new FormData(e.currentTarget));
    if (!result.success) {
      setValidation(`Invalid ${String(result.error.issues[0]?.path[0] ?? "filter")}. Use an absolute checkout path, a team name or plain search text.`);
      return;
    }
    setValidation("");
    setQuery(result.data);
    reload(n=>n+1);
  }
  return <section className="memory" aria-label="Memory">
    <div className="page-head">
      {team ? <h2>Memory</h2> : <h1>Memory</h1>}
      <p className="lede">{team ? <>Entries written by <strong>{team}</strong>, across all scopes.</> : "Browse graded facts and stored decisions."}</p>
      {team && <p className="quiet">The Decisions tab shows excerpts from member reports, not these stored decisions.</p>}
    </div>
    <form className="memory-filters" role="search" onSubmit={apply}>
      <label className="memory-wide">Repository checkout<input name="repo" maxLength={4096} placeholder="Absolute path (default: server directory)" spellCheck={false}/></label>
      <label className="memory-wide">Search entry text<input name="grep" type="search" maxLength={200} placeholder="Words in the latest revision"/></label>
      {team ? <input type="hidden" name="team" value={team}/> :
        <label>Originating team<input name="team" maxLength={12} placeholder="Repository + machine" spellCheck={false}/></label>}
      <Choices name="status" label="Status" options={FactStatus.options} initial="current"/>
      <Choices name="scope" label="Scope" options={FactScope.options}/>
      <Choices name="grade" label="Grade" options={FactGrade.options}/>
      <Choices name="kind" label="Kind" options={FactKind.options}/>
      <button className="btn" type="submit">Apply filters</button>
    </form>
    {validation && <ErrorNote>{validation}</ErrorNote>}
    {!team && <p className="sub">Enter a team to list what it wrote across all scopes instead.</p>}
    <LiveList key={JSON.stringify(query)} query={query} refresh={`${tick}:${serial}`} onRefresh={()=>reload(n=>n+1)} />
  </section>;
}

function LiveList({query, refresh, onRefresh}: {query: MemoryQuery; refresh: string; onRefresh: () => void}) {
  const client = useClient();
  const load = useLoad(() => client.memory(query), JSON.stringify(query), refresh);
  return <>
    <div className="memory-context"><span>Read directory: <code>{load.data?.repo ?? query.repo ?? "server working directory"}</code></span>
      <button className="btn" onClick={onRefresh}>Refresh</button></div>
    {!query.repo && <p className="sub">No checkout selected. Memory uses the server directory shown above. {query.team
      ? "Enter a checkout to evaluate these entries there."
      : "If that directory is outside a Git checkout, the default list contains only machine entries. Enter a repository checkout above and apply the filters to include its entries."}</p>}
    <MemoryResults load={load} refresh={refresh}/>
  </>;
}
function Warnings({errors}: {errors: string[]}) {
  return errors.length ? <ErrorNote>Partial read: {errors.join("; ")}</ErrorNote> : null;
}
export function MemoryResults({load, refresh}: {load: Loaded<MemoryView>; refresh: string}) {
  const [picked, pick] = useState<string | null>(null);
  if (load.loading) return <Loading what="memory"/>;
  if (load.error) return <ErrorNote>{load.error}</ErrorNote>;
  if (!load.data) return null;
  return <MemoryEntries view={load.data} picked={picked} pick={pick} refresh={refresh}/>;
}
export function MemoryEntries({view, picked, pick, refresh}: {
  view: MemoryView; picked: string | null; pick: (id: string | null) => void; refresh: string;
}) {
  const {entries, errors, repo} = view;
  return <>
    <Warnings errors={errors}/>
    {!entries.length && !errors.length && <Empty title="No matching entries">Try another status, checkout or originating team.</Empty>}
    {entries.length > 0 && <><h2>Entries ({entries.length})</h2><ul className="memory-entries">
      {entries.map(row => <li key={row.entry.ulid}>
        <button className="memory-summary" aria-expanded={picked === row.display_id} onClick={()=>pick(picked === row.display_id ? null : row.display_id)}>
          <span className="memory-title"><code>{row.display_id}</code> {row.text || "(No stored text)"}</span>
          <span className="meta"><span className="chip">{row.status === "proposed" ? "proposed · not accepted" : row.status}</span>
            <span>{row.kind} · {row.scope}{row.grade && ` · ${row.grade}`}{row.entry.team_name && ` · ${row.entry.team_name}`}</span></span>
        </button>
        {picked === row.display_id && <LiveDetail key={row.entry.ulid} id={row.display_id} repo={repo} refresh={refresh}/>}
      </li>)}
    </ul></>}
  </>;
}
function LiveDetail({id, repo, refresh}: { id: string; repo: string; refresh: string }) {
  const client = useClient();
  const load = useLoad(() => client.memoryDetail(id, repo), JSON.stringify([id,repo]), refresh);
  if (load.loading) return <Loading what="entry history"/>;
  if (load.error) return <ErrorNote>{load.error}</ErrorNote>;
  const row = load.data?.entries.find(r=>r.display_id === id);
  return <><Warnings errors={load.data?.errors ?? []}/>{row ? <FactDetail entry={row.entry} listed={row}/> : <p>Entry unavailable.</p>}</>;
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
