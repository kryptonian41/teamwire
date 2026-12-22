import { Icon, ListSearch } from "./Navigation.tsx";
import { useMemo, useState } from "react";
import type { ArchiveEntry, FileRef } from "../shared/api.ts";
import { AfkFiles, Empty, ErrorNote, eventColumns, eventFacts, Loading, RolePlaceContext, type EventFacts } from "./components.tsx";
import { DataTable, type Column } from "./DataTable.tsx";
import { Drawer } from "./Drawer.tsx";
import { ArchiveMemory } from "./Memory.tsx";
import { FileView } from "./FileView.tsx";
import { useClient, useLoad, useTimeline } from "./hooks.ts";
import { groupArchives, groupFilesByRole } from "./model/history.ts";
import { removalText } from "./model/memberEvents.ts";
import { ArchiveProgress } from "./Progress.tsx";
import { Timeline } from "./Timeline.tsx";
import { href } from "./model/route.ts";
import { buildDetail, knownRoles, type DetailSource } from "./model/detail.ts";
import { formatDuration, summarizeMetrics, type TeamMetrics } from "./model/teams.ts";

export function History({ liveTeams }: { liveTeams: ReadonlySet<string> }) {
  const client = useClient();
  const archives = useLoad(() => client.archives(), "archives");
  const [search, setSearch] = useState("");
  const term = search.trim().toLowerCase();
  const matches = (archives.data ?? []).filter((a) => a.dir.toLowerCase().includes(term) || a.team.toLowerCase().includes(term));
  const metrics = useLoad(() => client.metrics(), "metrics");
  const summary = metrics.data ? summarizeMetrics(metrics.data.metrics) : new Map<string, TeamMetrics>();

  return (
    <>
      <div className="page-head list-head">
        <div><h1>History</h1>
          <p className="lede" role="status">{archives.data ? `${matches.length} ${matches.length === 1 ? "archive" : "archives"}` : "Closed teams"} · Newest first</p>
        </div>
        <ListSearch label="Search teams or archive dates" value={search} onChange={setSearch} />
      </div>
      {archives.loading && <Loading what="archives" />}
      {archives.error && <ErrorNote>{archives.error}</ErrorNote>}
      {metrics.error && <ErrorNote>Metrics: {metrics.error}</ErrorNote>}
      {archives.data && archives.data.length === 0 && (
        <Empty title="No closed teams yet">A team is archived here when its lead closes it.</Empty>
      )}
      {archives.data && archives.data.length > 0 && matches.length === 0 && <Empty title="No matching archives" />}
      {archives.data &&
        groupArchives(matches).map((g) => (
          <section key={g.team} className="history-team">
            <h2>
              <code>{g.team}</code>
            </h2>
            <SummaryLine m={summary.get(g.team)} live={liveTeams.has(g.team)} />
            <ul className="archive-list">
              {g.archives.map((a) => (
                <li key={a.dir}>
                  <a href={href.archive(a.dir)}>
                    <code>{a.dir}</code>
                    <span>{a.closedAt ? new Date(a.closedAt).toLocaleString() : a.date}</span>
                    <span>{a.files.length} {a.files.length === 1 ? "file" : "files"}</span>
                    <Icon name="next" />
                  </a>
                </li>
              ))}
            </ul>
          </section>
        ))}
    </>
  );
}

function SummaryLine({ m, live }: { m: TeamMetrics | undefined; live: boolean }) {
  if (!m) return <p className="summary">No metrics for this team. Totals cover all of its archives.</p>;
  const done = Object.entries(m.completions)
    .map(([status, n]) => `${n} ${status}`)
    .join(", ");
  const run = m.durations["teamwire.member.run.duration"];
  return (
    <p className="summary">
      Completions: {done || "none"} · {m.messagesSent} messages sent · {m.leadWakeups} lead wakeups · {m.verifyRuns} verify
      runs
      {run && run.count > 0 && ` · member runs averaged ${formatDuration(run.mean)} over ${run.count}`}
      {live && " · Totals include the live team of the same name."}
    </p>
  );
}

interface ArchiveRow {
  role: string;
  dir: string;
  facts: EventFacts | null;
  removed: string | null;
}

const ARCHIVE_COLUMNS: Column<ArchiveRow>[] = [
  { id: "role", header: "Role", size: 200, cardTitle: true, className: "member", sort: (r) => r.role, cell: (r) => <a href={href.archiveMember(r.dir, r.role)}>{r.role}</a> },
  ...eventColumns<ArchiveRow>(),
  { id: "removed", header: "Why removed", size: 220, grow: true, wrap: true, sort: (r) => r.removed, cell: (r) => r.removed ?? "—" },
];

export function Archive({ dir, member }: { dir: string; member: string | null }) {
  const client = useClient();
  const archives = useLoad(() => client.archives(), "archives");
  const [picked, setPicked] = useState<FileRef | null>(null);
  const entry: ArchiveEntry | undefined = archives.data?.find((a) => a.dir === dir);
  const timeline = useTimeline(() => client.archiveTimeline(dir), dir);
  const source: DetailSource = { page: "archive", rows: timeline.rows, files: entry?.files ?? [] };
  const roles = knownRoles(source);
  const go = (role: string) => {
    location.hash = href.archiveMember(dir, role);
  };
  // The lead has no verify, token or removal facts of its own, and stays the last row.
  const roleKey = [...roles].join(" ");
  const memberRows = useMemo(
    (): ArchiveRow[] => [
      ...roleKey.split(" ").filter((r) => r !== "" && r !== "lead").map((role) => ({ role, dir, facts: eventFacts(timeline.rows, role), removed: removalText(timeline.rows, role) })),
      { role: "lead", dir, facts: null, removed: null },
    ],
    [roleKey, dir, timeline.rows],
  );

  return (
    <RolePlaceContext.Provider value={{ page: "archive", dir, roles }}>
      <p className="crumbs">
        <a href={href.history()}>← History</a>
      </p>
      <div className="page-head">
        <h1>{dir}</h1>
        {entry && (
          <p className="lede">
            {entry.date} · {entry.closedAt ? `closed ${new Date(entry.closedAt).toLocaleString()}` : "close time unknown"}
          </p>
        )}
      </div>
      {archives.loading && <Loading what="archive" />}
      {archives.error && <ErrorNote>{archives.error}</ErrorNote>}
      {archives.data && !entry && (
        <Empty title="No archive with that name">
          The list of archives is on the <a href={href.history()}>History</a> page.
        </Empty>
      )}
      {entry && (
        <>
          <ArchiveProgress key={`progress ${dir}`} dir={dir} />
          <ArchiveMemory key={dir} dir={dir} />
          <h2>Members</h2>
          <DataTable
            name="archive-members"
            label="Members"
            className="archive-members"
            columns={ARCHIVE_COLUMNS}
            rows={memberRows}
            rowKey={(r) => r.role}
            pinnedBottom={["lead"]}
            rowAttrs={(r) => ({ onActivate: () => go(r.role) })}
          />
          <h2>Files</h2>
          {entry.files.length === 0 && <Empty title="This archive has no files" />}
          <AfkFiles id={dir} files={entry.files} load={(n) => client.archiveFile(dir, "afk", n)} />
          {/* Each member's own files are in its drawer; message files belong to no member. */}
          {groupFilesByRole(entry.files.filter((f) => f.kind === "comms")).map((g) => (
            <div key={g.role} className="file-group">
              <h3>
                <code>{g.role}</code>
              </h3>
              <div className="chips">
                {g.files.map((f) => (
                  <button
                    key={`${f.kind}/${f.name}`}
                    className="chip"
                    aria-pressed={picked?.kind === f.kind && picked.name === f.name}
                    onClick={() => setPicked(f)}
                  >
                    {f.name} <span className="num">{f.bytes} B</span>
                  </button>
                ))}
              </div>
            </div>
          ))}
          {picked && (
            <>
              <h2>
                {picked.kind} · {picked.name}
              </h2>
              <FileView id={`${dir}/${picked.kind}/${picked.name}`} load={() => client.archiveFile(dir, picked.kind, picked.name)} />
            </>
          )}
          <h2>Timeline</h2>
          <Timeline rows={timeline.rows} loading={timeline.loading} error={timeline.error} />
        </>
      )}
      {member !== null && (
        <Drawer
          role={member}
          detail={buildDetail(member, source)}
          loading={timeline.loading || archives.loading}
          error={timeline.error}
          scope={dir}
          team={null}
          loadFile={(f) => client.archiveFile(dir, f.kind, f.name)}
          onClose={() => {
            location.hash = href.archive(dir);
          }}
        />
      )}
    </RolePlaceContext.Provider>
  );
}
