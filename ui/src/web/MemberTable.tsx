import { useMemo } from "react";
import type { EventRow } from "../shared/teamwire.ts";
import { FocusButton } from "./Actions.tsx";
import { eventColumns, eventFacts, StateChip, type EventFacts } from "./components.tsx";
import { DataTable, type Column } from "./DataTable.tsx";
import { href, type Tab } from "./model/route.ts";
import { startedByLine } from "./model/status.ts";
import { paneUnavailable, contextLabel, formatAge, pastHandoff, type TeamModel } from "./model/teams.ts";

type Member = TeamModel["members"][number];

/** One row: the member, with what its cells need, so the columns can live at module scope. */
interface Row {
  m: Member;
  team: TeamModel;
  tab: Tab;
  actions: boolean;
  facts: EventFacts;
}

const memberLine = (m: Member) => {
  const ctx = contextLabel(m.context);
  return [m.title, m.kind ?? "kind unknown", `gen ${m.generation}`, ctx === null ? null : `context ${ctx}`].filter((p) => p !== null).join(" · ");
};

const COLUMNS: Column<Row>[] = [
  {
    id: "member",
    header: "Member",
    size: 300,
    grow: true,
    wrap: true,
    className: "member",
    cardTitle: true,
    sort: (r) => r.m.role,
    text: (r) => `${r.m.role} ${memberLine(r.m)}`,
    cell: ({ m, team, tab, actions }) => {
      const name = team.name ?? "";
      return (
        <>
          <a href={href.member(name, m.role, tab)}>{m.role}</a>
          {actions && <FocusButton team={name} role={m.role} unavailable={paneUnavailable(team, m) ?? true} />}
          {m.older_build && <StateChip word="older build" category="attention" title={startedByLine(m) ?? undefined} />}
          {pastHandoff(m.context) && (
            <StateChip word="past handoff" category="attention" title={`context ${m.context?.tokens} is at or past the handoff point ${m.context?.handoff_at}`} />
          )}
          <small>{memberLine(m)}</small>
        </>
      );
    },
  },
  { id: "state", header: "State", size: 150, sort: (r) => r.m.state, cell: ({ m }) => <StateChip word={m.state} category={m.category} /> },
  {
    id: "age",
    header: "Age / deadline",
    size: 180,
    numeric: true,
    sort: (r) => r.m.age_s,
    text: (r) => formatAge(r.m.age_s, r.m.deadline_s).label,
    cell: ({ m }) => {
      const age = formatAge(m.age_s, m.deadline_s);
      return (
        <div className={`age${age.overdue ? " overdue" : ""}`} title={age.overdue ? "Past its deadline" : undefined}>
          <span className="bar" aria-hidden="true">
            <span style={{ width: `${Math.round(age.ratio * 100)}%` }} />
          </span>
          <span>
            {age.label}
            {age.overdue && <span className="visually-hidden"> past its deadline</span>}
          </span>
        </div>
      );
    },
  },
  { id: "result", header: "Result", size: 110, sort: (r) => r.m.result, cell: ({ m }) => m.result ?? "–" },
  ...eventColumns<Row>(),
];

/** The team's members. The branch is in the drawer. */
export function MemberTable({ team, tab, rows, actions = false }: { actions?: boolean; team: TeamModel; tab: Tab; rows: readonly EventRow[] }) {
  const data = useMemo(() => team.members.map((m): Row => ({ m, team, tab, actions, facts: eventFacts(rows, m.role) })), [team, tab, actions, rows]);
  if (team.members.length === 0) return <p className="quiet">No members reported.</p>;
  const name = team.name ?? "";
  return (
    <DataTable
      name="members"
      label="Members"
      className="members"
      columns={COLUMNS}
      rows={data}
      rowKey={(r) => r.m.role}
      rowAttrs={(r) => ({
        onActivate: () => {
          location.hash = href.member(name, r.m.role, tab);
        },
      })}
    />
  );
}
