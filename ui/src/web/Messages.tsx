import { useEffect, useMemo, useRef, useState } from "react";
import type { StateCategory } from "../shared/state.ts";
import type { FileText } from "../shared/api.ts";
import type { LogMessage } from "../shared/teamwire.ts";
import { DataTable, type Column } from "./DataTable.tsx";
import { DeliveryChip, ErrorNote, Loading, RoleLink } from "./components.tsx";
import { FileView } from "./FileView.tsx";
import { Flow, type Selected } from "./Flow.tsx";
import { REFRESH_MS, useClient, useLoad, useNow } from "./hooks.ts";
import { buildFlow, filterByPair } from "./model/flow.ts";
import { answersLink, deliveryText } from "./model/status.ts";
import { leadCategory, livenessInfo, refreshKey, type TeamModel } from "./model/teams.ts";

export function MessageSection({ team, pick }: { team: TeamModel; pick: { id: string; n: number } | null }) {
  const client = useClient();
  const name = team.name ?? "";
  const tick = useNow(REFRESH_MS);
  const log = useLoad(() => client.teamLog(name), name, `${refreshKey(team.status)}|${tick}`);
  const [selected, setSelected] = useState<Selected | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const shown = useMemo(() => log.data && (selected ? filterByPair(log.data.messages, selected.from, selected.to) : log.data.messages), [log.data, selected]);

  // Asks the table to show a message: it clears its own filter if that hides the row, then scrolls to it.
  const [reveal, setReveal] = useState<{ id: string; n: number } | null>(null);
  const show = (id: string) => {
    setPicked(id);
    setReveal((r) => ({ id, n: (r?.n ?? 0) + 1 }));
  };
  // A timeline row asked for a message. The pair filter may hide it, so clear the filter first; the effect runs again then.
  // Each ask is handled once, so a later refresh of the log does not scroll the page back to it.
  const handled = useRef<number | null>(null);
  useEffect(() => {
    if (!pick || !log.data || handled.current === pick.n) return;
    if (shown?.some((m) => m.display_id === pick.id)) {
      handled.current = pick.n;
      show(pick.id);
    } else if (log.data.messages.some((m) => m.display_id === pick.id)) {
      setSelected(null);
    }
  }, [pick, log.data, selected]);

  const categories = new Map<string, StateCategory>(team.members.map((m) => [m.role, m.category]));
  categories.set("lead", leadCategory(team.status.lead));
  const states = new Map<string, string>(team.members.map((m) => [m.role, m.state]));
  states.set("lead", livenessInfo(team.status.lead).label.replace(/^lead /, ""));

  return (
    <>
      <h2>Messages</h2>
      {log.loading && <Loading what="messages" />}
      {log.error && <ErrorNote>{log.error}</ErrorNote>}
      {log.data && (
        <>
          <details className="flow-toggle" open>
            <summary>Message flow</summary>
            <Flow
              graph={buildFlow(log.data, team.members.map((m) => m.role))}
              categories={categories}
              states={states}
              selected={selected}
              onSelect={setSelected}
            />
          </details>
          <h3>Message log</h3>
          {selected && (
            <div className="filter" role="status">
              <span>
                Showing <strong>{selected.from}</strong> → <strong>{selected.to}</strong>
              </span>
              <button className="btn" onClick={() => setSelected(null)}>
                Show all
              </button>
            </div>
          )}
          <MessageTable team={name} messages={shown ?? []} picked={picked} show={show} reveal={reveal} />
        </>
      )}
    </>
  );
}

/** What every message cell needs beyond the message: the table's own state and callbacks. */
interface Ctx {
  team: string;
  ids: ReadonlySet<string>;
  open: string | null;
  toggle: (id: string) => void;
  show: (id: string) => void;
  load: (id: string) => Promise<FileText>;
}
interface MsgRow {
  m: LogMessage;
  ctx: Ctx;
}

const deliveryLine = (m: LogMessage) =>
  m.to
    .map((to) => {
      const d = m.deliveries.find((x) => x.to === to);
      return d ? deliveryText({ to, state: d.state, attempts: d.attempts, reason: d.reason }) : `${to} · no delivery row`;
    })
    .join(", ");

const MESSAGE_COLUMNS: Column<MsgRow>[] = [
  {
    id: "time",
    header: "Time",
    size: 100,
    sort: (r) => r.m.time,
    text: (r) => new Date(r.m.time).toLocaleTimeString(),
    cell: ({ m }) => <span title={m.time}>{new Date(m.time).toLocaleTimeString()}</span>,
  },
  { id: "id", header: "Id", size: 80, sort: (r) => r.m.display_id, cell: ({ m }) => m.display_id },
  {
    id: "type",
    header: "Type",
    size: 150,
    wrap: true,
    sort: (r) => r.m.type,
    text: ({ m, ctx }) => [m.type, m.commit, answersLink(m, ctx.ids)?.text].filter(Boolean).join(" "),
    cell: ({ m, ctx }) => {
      const link = answersLink(m, ctx.ids);
      return (
        <>
          {m.type}
          {m.commit && <code className="commit-chip badge">{m.commit}</code>}
          {link &&
            (link.target === null ? (
              <span className="sub badge">{link.text}</span>
            ) : (
              <button className="link-btn badge" onClick={() => ctx.show(link.target!)}>
                {link.text}
              </button>
            ))}
        </>
      );
    },
  },
  { id: "from", header: "From", size: 110, sort: (r) => r.m.from, cell: ({ m }) => <RoleLink role={m.from} /> },
  {
    id: "to",
    header: "To",
    size: 240,
    wrap: true,
    sort: (r) => r.m.to.join(", "),
    text: (r) => deliveryLine(r.m),
    cell: ({ m }) => (
      <div className="deliveries">
        {m.to.map((to) => {
          const d = m.deliveries.find((x) => x.to === to);
          return (
            <RoleLink key={to} role={to}>
              {d ? <DeliveryChip to={to} state={d.state} attempts={d.attempts} reason={d.reason} /> : <span className="chip">{to} · no delivery row</span>}
            </RoleLink>
          );
        })}
      </div>
    ),
  },
  {
    id: "excerpt",
    header: "Excerpt",
    size: 320,
    grow: true,
    wrap: true,
    className: "excerpt",
    sort: (r) => r.m.excerpt,
    cell: ({ m, ctx }) => (
      <>
        <button className="link-btn" aria-expanded={ctx.open === m.display_id} onClick={() => ctx.toggle(m.display_id)}>
          {m.excerpt}
        </button>
        {ctx.open === m.display_id && (
          <div className="fulltext">
            <FileView id={`${ctx.team}/comms/${m.display_id}`} load={() => ctx.load(m.display_id)} />
          </div>
        )}
      </>
    ),
  },
];

function MessageTable({
  team,
  messages,
  picked,
  show,
  reveal,
}: {
  team: string;
  messages: LogMessage[];
  picked: string | null;
  show: (id: string) => void;
  reveal: { id: string; n: number } | null;
}) {
  const client = useClient();
  const [open, setOpen] = useState<string | null>(null);
  const rows = useMemo((): MsgRow[] => {
    const ctx: Ctx = {
      team,
      ids: new Set(messages.map((m) => m.display_id)),
      open,
      toggle: (id) => setOpen((o) => (o === id ? null : id)),
      show,
      load: (id) => client.teamFile(team, "comms", id),
    };
    return messages.map((m) => ({ m, ctx }));
    // `show` and `client` are new functions each render but do the same thing; leaving them out keeps the rows stable between polls.
  }, [team, messages, open]);
  if (messages.length === 0) return <p className="quiet">No messages yet.</p>;
  return (
    <DataTable
      name="messages"
      label="Message log"
      className="msgs"
      columns={MESSAGE_COLUMNS}
      rows={rows}
      rowKey={(r) => r.m.display_id}
      rowAttrs={(r) => ({ id: `msg-${r.m.display_id}`, className: picked === r.m.display_id ? "picked" : undefined })}
      reveal={reveal}
    />
  );
}
