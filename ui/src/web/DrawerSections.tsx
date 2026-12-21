import { StateChip } from "./components.tsx";
import { Timeline } from "./Timeline.tsx";
import type { Detail } from "./model/detail.ts";
import type { Handoff, LeadSession, Usage, VerifyRun } from "./model/memberEvents.ts";
import { verdictCategory } from "./model/memberEvents.ts";
import { DataTable, type Column } from "./DataTable.tsx";
import { usageColumns } from "./Tokens.tsx";
import { spanText } from "./model/status.ts";

/** Why a fact is missing for this subject, such as `not available: removed`. */
export function Missing({ why }: { why: string }) {
  return <span className="quiet">{why}</span>;
}

const when = (time: string) => <span title={time}>{new Date(time).toLocaleString()}</span>;

/** What the event log says about the subject: the lead's sessions, handoffs, verify history, token use and its own events. */
export function DrawerEvents({ detail: d }: { detail: Detail }) {
  return (
    <>
      {d.sessions && <LeadSessions sessions={d.sessions} />}
      <h3>Handoffs</h3>
      {d.handoffs.ok ? <Handoffs handoffs={d.handoffs.value} /> : <p className="quiet">{d.handoffs.why}</p>}
      <h3>Verify history</h3>
      {d.verify.ok ? <VerifyRuns runs={d.verify.value} /> : <p className="quiet">{d.verify.why}</p>}
      <h3>Token use</h3>
      {d.tokens.ok ? <Tokens tokens={d.tokens.value} /> : <p className="quiet">{d.tokens.why}</p>}
      <h3>Events</h3>
      <Timeline rows={d.events} loading={false} error={null} />
    </>
  );
}

// A long value such as a session id ends in "…" in a narrow column, so the full text is also its tooltip.
const code = (v: string | null) => (v ? <code title={v}>{v}</code> : "—");
const timeColumn = <T extends { time: string },>(): Column<T> => ({
  id: "time",
  header: "Time",
  size: 180,
  sort: (r) => r.time,
  text: (r) => new Date(r.time).toLocaleString(),
  cell: (r) => when(r.time),
});

const SESSION_COLUMNS: Column<LeadSession>[] = [
  { id: "event", header: "Event", size: 130, sort: (s) => (s.event === "created" ? "team created" : "lead adopted"), cell: (s) => (s.event === "created" ? "team created" : "lead adopted") },
  timeColumn<LeadSession>(),
  { id: "harness", header: "Harness", size: 130, sort: (s) => s.harness, cell: (s) => s.harness ?? "—" },
  { id: "host", header: "Host", size: 90, sort: (s) => s.host, cell: (s) => s.host ?? "—" },
  { id: "old", header: "Old session", size: 200, sort: (s) => s.oldSession, cell: (s) => code(s.oldSession) },
  { id: "new", header: "New session", size: 200, sort: (s) => s.newSession, cell: (s) => code(s.newSession) },
  { id: "folder", header: "Folder", size: 260, grow: true, sort: (s) => s.folder, cell: (s) => code(s.folder) },
];

function LeadSessions({ sessions }: { sessions: LeadSession[] }) {
  return (
    <>
      <h3>Lead sessions</h3>
      {sessions.length === 0 ? (
        <p className="quiet">No team.created or team.lead_adopted event recorded.</p>
      ) : (
        <DataTable name="lead-sessions" label="Lead sessions" columns={SESSION_COLUMNS} rows={sessions} rowKey={(s) => String(s.seq)} />
      )}
    </>
  );
}

const HANDOFF_COLUMNS: Column<Handoff>[] = [
  { id: "generation", header: "Generation", size: 116, numeric: true, sort: (h) => h.generation, cell: (h) => h.generation ?? "?" },
  timeColumn<Handoff>(),
  { id: "old", header: "Old session", size: 140, sort: (h) => h.oldSession, cell: (h) => (h.oldSession ? code(h.oldSession) : "none") },
  {
    id: "new",
    header: "New session",
    size: 140,
    grow: true,
    sort: (h) => h.newSession,
    text: (h) => h.newSession ?? "chosen by the harness",
    cell: (h) => (h.newSession ? code(h.newSession) : "chosen by the harness"),
  },
];

function Handoffs({ handoffs }: { handoffs: Handoff[] }) {
  if (handoffs.length === 0) return <p className="quiet">No handoff recorded.</p>;
  return <DataTable name="handoffs" label="Handoffs" columns={HANDOFF_COLUMNS} rows={handoffs} rowKey={(h) => String(h.seq)} />;
}

function VerifyRuns({ runs }: { runs: VerifyRun[] }) {
  if (runs.length === 0) return <p className="quiet">No verify run recorded.</p>;
  return (
    <ol className="verify-runs">
      {runs.map((r) => (
        <li key={r.seq}>
          <span className="chips">
            <StateChip word={r.verdict ?? "unknown"} category={verdictCategory(r.verdict)} />
            <span className="sub">
              {[r.exit === null ? null : `exit code ${r.exit}`, r.seconds === null ? null : spanText(r.seconds), new Date(r.time).toLocaleString()]
                .filter((p) => p !== null)
                .join(" · ")}
            </span>
          </span>
          {r.headSha && (
            <p className="sub">
              Checked commit <code>{r.headSha}</code>
            </p>
          )}
          {r.flags.length > 0 && (
            <ul className="flags">
              {r.flags.map((f) => (
                <li key={f}>
                  <code>{f}</code>
                  {r.flagsWaived && <span className="sub"> · waived</span>}
                </li>
              ))}
            </ul>
          )}
          {r.waivers.map((w) => (
            <p key={w.seq} className="sub">
              Waived{w.headSha ? ` at ${w.headSha}` : ""}: {w.flags.length > 0 ? w.flags.join(", ") : "no flags listed"}
            </p>
          ))}
        </li>
      ))}
    </ol>
  );
}

type ModelUsage = [string, Usage];
const TOKEN_COLUMNS: Column<ModelUsage>[] = [
  { id: "model", header: "Model", size: 130, grow: true, sort: ([name]) => name, cell: ([name]) => name },
  ...usageColumns<ModelUsage>(([, u]) => u, true),
];

function Tokens({ tokens }: { tokens: ModelUsage[] }) {
  if (tokens.length === 0) return <p className="quiet">No token use recorded.</p>;
  return <DataTable name="drawer-tokens" label="Token use by model" columns={TOKEN_COLUMNS} rows={tokens} rowKey={([name]) => name} />;
}
