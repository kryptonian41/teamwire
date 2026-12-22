import { useEffect, useMemo, useRef, useState } from "react";
import type { Snapshot } from "../shared/api.ts";
import { AfkFiles, Empty, RefChips, RoleLink, RolePlaceContext, StateChip } from "./components.tsx";
import { DataTable, type Column } from "./DataTable.tsx";
import { Drawer } from "./Drawer.tsx";
import { CloseMemberDialog, CloseTeamDialog, FocusButton, MessageButton } from "./Actions.tsx";
import { REFRESH_MS, useClient, useLoad, useNow, useTimeline } from "./hooks.ts";
import { MemberTable } from "./MemberTable.tsx";
import { MessageSection } from "./Messages.tsx";
import { Asks } from "./Asks.tsx";
import { NeedsLook } from "./NeedsLook.tsx";
import { href, TABS, type Tab } from "./model/route.ts";
import { afkLine, refText, watchLine } from "./model/status.ts";
import { livenessInfo, paneUnavailable, refreshKey, type TeamModel } from "./model/teams.ts";
import { removalText } from "./model/memberEvents.ts";
import { buildDetail, knownRoles, type DetailSource } from "./model/detail.ts";
import { Progress } from "./Progress.tsx";
import { Timeline } from "./Timeline.tsx";
import { Memory } from "./Memory.tsx";
import { Decisions } from "./Decisions.tsx";
import { Tokens } from "./Tokens.tsx";
import type { DecisionQuery } from "../shared/api.ts";

type Removed = TeamModel["removed"][number];
interface RemovedRow {
  m: Removed;
  why: string;
}

const REMOVED_COLUMNS: Column<RemovedRow>[] = [
  {
    id: "role",
    header: "Role",
    size: 160,
    sort: (r) => r.m.role,
    cell: (r) => (
      <RoleLink role={r.m.role}>
        <code>{r.m.role}</code>
      </RoleLink>
    ),
  },
  { id: "title", header: "Title", size: 260, wrap: true, sort: (r) => r.m.title, cell: (r) => r.m.title },
  { id: "kind", header: "Kind", size: 140, sort: (r) => r.m.kind, cell: (r) => r.m.kind },
  { id: "generation", header: "Generation", size: 124, numeric: true, sort: (r) => r.m.generation, cell: (r) => r.m.generation },
  { id: "why", header: "Why removed", size: 260, grow: true, wrap: true, sort: (r) => r.why, cell: (r) => r.why },
];

const TAB_LABELS: Record<Tab, string> = { overview: "Overview", messages: "Messages", decisions: "Decisions", memory: "Memory", tokens: "Tokens", timeline: "Timeline" };

export function TeamDetail({
  team,
  tab,
  member,
  snapshot,
}: {
  team: TeamModel | undefined;
  tab: Tab;
  member: string | null;
  snapshot: Snapshot | null;
}) {
  const client = useClient();
  const name = team?.name ?? "";
  const tick = useNow(REFRESH_MS);
  const refresh = team ? `${refreshKey(team.status)}|${tick}` : "";
  const files = useLoad(() => client.teamFiles(name), name, refresh);
  const timeline = useTimeline((after) => client.teamTimeline(name, after), name, refresh);
  const [pick, setPick] = useState<{ id: string; n: number } | null>(null);
  // The decision search lives above the tabs, so it is kept across tab changes.
  const [query, setQuery] = useState<DecisionQuery | null>(null);
  // Kept here, not in the drawer, so the result stays on screen after the member is gone.
  const [closing, setClosing] = useState<{ team: string; role: string | null } | null>(null);
  const closeDialog =
    closing &&
    (closing.role === null ? (
      <CloseTeamDialog team={closing.team} onClose={() => setClosing(null)} />
    ) : (
      <CloseMemberDialog team={closing.team} role={closing.role} onClose={() => setClosing(null)} />
    ));
  const head = useRef<HTMLDivElement>(null);
  // Focus scrolls the page only until the element is in the viewport, where the sticky header would cover it.
  useEffect(() => {
    const el = head.current;
    if (!el) return;
    const ro = new ResizeObserver(() => {
      // Rounded up plus a hair, so a sub-pixel header height never leaves a focused edge under it.
      document.documentElement.style.scrollPaddingTop = `${Math.ceil(el.getBoundingClientRect().height) + 2}px`;
    });
    ro.observe(el);
    return () => {
      ro.disconnect();
      document.documentElement.style.scrollPaddingTop = "";
    };
  }, [name, snapshot !== null]);
  const removedRows = useMemo(
    (): RemovedRow[] => (team?.removed ?? []).map((m) => ({ m, why: removalText(timeline.rows, m.role) })),
    [team?.removed, timeline.rows],
  );
  if (!snapshot) return <Empty title="Waiting for the first poll…" />;
  if (!team || team.name === null) {
    return (
      <>
        <p className="crumbs">
          <a href={href.overview()}>← Teams</a>
        </p>
        <Empty title="No team with that name">
          It may have closed. Closed teams are under <a href={href.history()}>History</a>.
        </Empty>
        {closeDialog}
      </>
    );
  }
  const s = team.status;
  const live = livenessInfo(s.lead);
  const drawerTarget = member === "lead" ? "lead" : team.members.find((m) => m.role === member);
  const source: DetailSource = { page: "team", team, rows: timeline.rows, files: files.data ?? [], actions: snapshot.actions };

  return (
    <RolePlaceContext.Provider value={{ page: "team", team: name, tab, roles: knownRoles(source) }}>
      <div className="team-head" ref={head}>
        <p className="crumbs">
          <a href={href.overview()}>← Teams</a>
        </p>
        <div className="team-title">
          <h1>{team.title}</h1>
          {/* Empty while actions are off, and then it takes no space. */}
          <div className="team-actions">
            {snapshot.actions && (
              <>
                <FocusButton key={name} team={name} role="lead" unavailable={paneUnavailable(team, "lead") ?? true} />
                <MessageButton team={name} to="lead" type="note" label="Message lead" title={`Note to the lead of ${name}`} />
                <button className="btn close-team" onClick={() => setClosing({ team: name, role: null })}>
                  Close team
                </button>
              </>
            )}
          </div>
        </div>
        <div className="meta">
          <code>{team.name}</code>
          <StateChip word={live.label} category={live.category} />
          <span className="chip">{s.state ?? "state unknown"}</span>
          <span className="chip">{watchLine(s.watch)}</span>
          {s.afk && (s.afk.spent ? <StateChip word={afkLine(s.afk)} category="attention" /> : <span>{afkLine(s.afk)}</span>)}
          <RefChips
            refs={s.refs}
            onPick={(r) => {
              setQuery({ ref: refText(r) });
              location.hash = href.team(name, "decisions");
            }}
          />
        </div>
        <nav className="tabnav" aria-label="Team sections">
          {TABS.map((t) => (
            <a key={t} href={href.team(name, t)} aria-current={t === tab ? "page" : undefined}>
              {TAB_LABELS[t]}
            </a>
          ))}
        </nav>
      </div>
      {s.errors.length > 0 && (
        <ul className="errors page-errors">
          {s.errors.map((e, i) => (
            <li key={i}>{e}</li>
          ))}
        </ul>
      )}

      {tab === "overview" && (
        <>
          <Progress key={name} team={name} newest={s.progress ?? null} />
          <Asks asks={snapshot.asks.filter((a) => a.team === name)} problem={snapshot.asksProblem} actions={snapshot.actions} showTeam={false} />
          {s.afk && <AfkFiles id={name} files={files.data ?? []} load={(n) => client.teamFile(name, "afk", n)} />}
          <h2>Members <span className="count">{team.members.length}</span></h2>
          <MemberTable team={team} tab={tab} rows={timeline.rows} actions={snapshot.actions} />
          <NeedsLook team={team} actions={snapshot.actions} />
          {removedRows.length > 0 && (
            <details>
              <summary>Removed members ({team.removed.length})</summary>
              <DataTable
                name="removed-members"
                label="Removed members"
                columns={REMOVED_COLUMNS}
                rows={removedRows}
                rowKey={(r) => r.m.role}
              />
            </details>
          )}
        </>
      )}

      {tab === "messages" && <MessageSection team={team} pick={pick} />}

      {tab === "decisions" && <Decisions team={name} refresh={refresh} query={query} onQuery={setQuery} />}

      {tab === "memory" && <Memory key={name} team={name} />}

      {tab === "tokens" && <Tokens team={name} refresh={refresh} />}

      {tab === "timeline" && (
        <>
          <h2>Timeline</h2>
          <Timeline
            rows={timeline.rows}
            loading={timeline.loading}
            error={timeline.error}
            onPickMessage={(id) => {
              setPick({ id, n: (pick?.n ?? 0) + 1 });
              location.hash = href.team(name, "messages");
            }}
          />
        </>
      )}

      {member !== null && (
        <Drawer
          role={member}
          detail={buildDetail(member, source)}
          loading={timeline.loading}
          error={timeline.error}
          scope={name}
          team={name}
          loadFile={(f) => client.teamFile(name, f.kind, f.name)}
          paneUnavailable={snapshot.actions ? paneUnavailable(team, drawerTarget) : undefined}
          onCloseMember={() => setClosing({ team: name, role: member })}
          onClose={() => {
            location.hash = href.team(name, tab);
          }}
        />
      )}
      {closeDialog}
    </RolePlaceContext.Provider>
  );
}
