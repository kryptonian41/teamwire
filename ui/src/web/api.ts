// The page's only door to data. `httpClient` talks to the Bun server;
// `mockClient` serves fixtures/ so the page can be developed and checked
// without a server or a real teamwire.

import {
  api,
  AFK_FILE_NAMES,
  type ActionResult,
  type CloseMemberBody,
  type CloseTeamBody,
  type AnswerBody,
  type SendBody,
  FILE_KINDS,
  type ArchiveEntry,
  type DecisionQuery,
  type DecisionsView,
  type FileKind,
  type FileRef,
  type FileText,
  type LogView,
  type MetricsView,
  type Problem,
  type ResumeCommand,
  type Snapshot,
} from "../shared/api.ts";
import {
  DecisionsView as DecisionsViewSchema,
  EventsView as EventsViewSchema,
  LogView as LogViewSchema,
  MetricsView as MetricsViewSchema,
  AsksView,
  ProgressList as ProgressListSchema,
  StatusAll,
  TeamsList,
  type EventsView,
  type ProgressList,
} from "../shared/teamwire.ts";
import statusFixture from "../../fixtures/status.json";
import teamsFixture from "../../fixtures/teams.json";
import progressFixture from "../../fixtures/progress.json";
import asksFixture from "../../fixtures/asks.json";
import eventsFixture from "../../fixtures/events.json";
import logFixture from "../../fixtures/log.json";
import metricsFixture from "../../fixtures/metrics.json";
import archivesFixture from "../../fixtures/archives.json";
import decisionsFixture from "../../fixtures/decisions.json";
import { memoryArchives, mockArchiveMemory, mockDetail, mockMemory, mockMemoryRepos, mockMemoryStatus, mockMemoryTeams } from "./mockMemory.ts";
import { FactSnapshot, type MemoryQuery, MemoryPage, MemoryRepos, MemoryStatuses, MemoryTeams, MemoryView } from "../shared/memory.ts";
import { mockMarkdown } from "./mockMarkdown.ts";

export type Connection = "connecting" | "connected" | "reconnecting" | "forbidden";

/** A failed request. `problem` is the server's JSON body when it sent one. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly problem: Problem,
  ) {
    super(problem.detail);
  }
}

export interface ApiClient {
  /**
   * Calls `onSnapshot` for the latest snapshot and for each new one, and
   * `onConnection` whenever the link changes. Returns a function that stops both.
   */
  subscribe(onSnapshot: (s: Snapshot) => void, onConnection: (c: Connection) => void): () => void;
  /** One page of facts.db entries with their stored state. */
  memory(query: MemoryQuery): Promise<MemoryPage>;
  memoryRepos(): Promise<MemoryRepos>;
  memoryTeams(): Promise<MemoryTeams>;
  /** Evaluated status of the named active entries, worked out by teamwire. */
  memoryStatus(ulids: string[]): Promise<MemoryStatuses>;
  /** One entry's full history, from `teamwire facts show` run in `repo`. */
  memoryDetail(id: string, repo: string): Promise<MemoryView>;
  archiveMemory(dir: string): Promise<FactSnapshot | null>;
  teamLog(team: string): Promise<LogView>;
  resume(team: string, role: string): Promise<ResumeCommand>;
  teamFiles(team: string): Promise<FileRef[]>;
  teamFile(team: string, kind: FileKind, name: string): Promise<FileText>;
  archives(): Promise<ArchiveEntry[]>;
  archiveFile(dir: string, kind: FileKind, name: string): Promise<FileText>;
  metrics(): Promise<MetricsView>;
  /** Rows after `after` when given, else every row, oldest first. */
  teamTimeline(team: string, after?: number): Promise<EventsView>;
  archiveProgress(dir: string): Promise<ProgressList>;
  archiveTimeline(dir: string): Promise<EventsView>;
  teamProgress(team: string): Promise<ProgressList>;
  teamDecisions(team: string): Promise<DecisionsView>;
  /** Across every team and archive. */
  searchDecisions(query: DecisionQuery): Promise<DecisionsView>;
  /** `teamwire metrics <team>`, including `teamwire.member.tokens`. */
  teamMetrics(team: string): Promise<MetricsView>;
  /** The write actions. The server answers 404 unless it runs with actions on. */
  focus(team: string, role: string): Promise<ActionResult>;
  send(team: string, body: SendBody): Promise<ActionResult>;
  /** The user's answer to one ask. */
  answer(team: string, body: AnswerBody): Promise<ActionResult>;
  closeMember(team: string, body: CloseMemberBody): Promise<ActionResult>;
  closeTeam(team: string, body: CloseTeamBody): Promise<ActionResult>;
}

async function getJson(url: string, signal?: AbortSignal, init: RequestInit = {}): Promise<unknown> {
  const res = await fetch(url, { credentials: "same-origin", signal, ...init });
  const body: unknown = await res.json().catch(() => null);
  if (!res.ok) {
    const p = body as Partial<Problem> | null;
    throw new ApiError(res.status, {
      code: p?.code ?? (res.status === 403 ? "forbidden" : "cli_failed"),
      detail: p?.detail ?? `HTTP ${res.status}`,
    });
  }
  return body;
}

export const httpClient: ApiClient = {
  subscribe(onSnapshot, onConnection) {
    let es: EventSource | null = null;
    let retry: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;

    const open = () => {
      es = new EventSource(api.events());
      es.addEventListener("snapshot", (e) => {
        try {
          onSnapshot(JSON.parse((e as MessageEvent<string>).data) as Snapshot);
          onConnection("connected");
        } catch {
          // A broken event is skipped; the next poll sends a new one.
        }
      });
      es.onerror = () => {
        es?.close();
        es = null;
        if (stopped) return;
        // EventSource hides the HTTP status, so ask a plain request why it failed.
        getJson(api.snapshot()).then(
          (s) => {
            onSnapshot(s as Snapshot);
            onConnection("reconnecting");
          },
          (err) => onConnection(err instanceof ApiError && err.status === 403 ? "forbidden" : "reconnecting"),
        );
        retry = setTimeout(open, 3000);
      };
    };
    open();
    return () => {
      stopped = true;
      clearTimeout(retry);
      es?.close();
    };
  },
  memory: async (q) => MemoryPage.parse(await getJson(api.memory(q))),
  memoryRepos: async () => MemoryRepos.parse(await getJson(api.memoryRepos())),
  memoryTeams: async () => MemoryTeams.parse(await getJson(api.memoryTeams())),
  memoryStatus: async (ulids) => MemoryStatuses.parse(await getJson(api.memoryStatus(ulids))),
  memoryDetail: async (id, repo) => MemoryView.parse(await getJson(api.memoryDetail(id, repo))),
  archiveMemory: async (dir) => FactSnapshot.nullable().parse(await getJson(api.archiveMemory(dir))),
  teamLog: async (team) => LogViewSchema.parse(await getJson(api.teamLog(team))),
  resume: async (team, role) => (await getJson(api.resume(team, role))) as ResumeCommand,
  teamFiles: async (team) => (await getJson(api.teamFiles(team))) as FileRef[],
  teamFile: async (team, kind, name) => (await getJson(api.teamFile(team, kind, name))) as FileText,
  archives: async () => (await getJson(api.archives())) as ArchiveEntry[],
  archiveFile: async (dir, kind, name) => (await getJson(api.archiveFile(dir, kind, name))) as FileText,
  metrics: async () => MetricsViewSchema.parse(await getJson(api.metrics())),
  teamTimeline: async (team, after) => EventsViewSchema.parse(await getJson(api.teamTimeline(team, after))),
  archiveProgress: async (dir) => ProgressListSchema.parse(await getJson(api.archiveProgress(dir))),
  archiveTimeline: async (dir) => EventsViewSchema.parse(await getJson(api.archiveTimeline(dir))),
  teamProgress: async (team) => ProgressListSchema.parse(await getJson(api.teamProgress(team))),
  teamDecisions: async (team) => DecisionsViewSchema.parse(await getJson(api.teamDecisions(team))),
  searchDecisions: async (q) => DecisionsViewSchema.parse(await getJson(api.decisions(q))),
  teamMetrics: async (team) => MetricsViewSchema.parse(await getJson(api.teamMetrics(team))),
  focus: (team, role) => postJson(api.action(team, "focus"), { role }),
  send: (team, body) => postJson(api.action(team, "send"), body),
  answer: (team, body) => postJson(api.action(team, "answer"), body),
  closeMember: (team, body) => postJson(api.action(team, "close-member"), body),
  closeTeam: (team, body) => postJson(api.action(team, "close-team"), body),
};

/** The browser adds our Origin to a POST; the server refuses a write without it. */
async function postJson(url: string, body: unknown): Promise<ActionResult> {
  return (await getJson(url, undefined, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) })) as ActionResult;
}

/** The mock moves on every 5 s, like the server's poll. */
export const MOCK_INTERVAL_MS = 5000;

const baseStatus = StatusAll.parse(statusFixture);
const baseTeams = TeamsList.parse(teamsFixture).teams;
const baseAsks = AsksView.parse(asksFixture).asks;
const baseProgress = ProgressListSchema.parse(progressFixture);
const baseLog = LogViewSchema.parse(logFixture);
const baseEvents = EventsViewSchema.parse(eventsFixture);
const baseMetrics = MetricsViewSchema.parse(metricsFixture);
const baseArchives = archivesFixture as ArchiveEntry[];
const baseDecisions = DecisionsViewSchema.parse(decisionsFixture);

/** A snapshot `elapsedS` seconds after the fixtures were taken. */
export function mockSnapshot(elapsedS: number, now = new Date()): Snapshot {
  return {
    at: now.toISOString(),
    durationMs: 120,
    intervalMs: MOCK_INTERVAL_MS,
    stale: false,
    lastGoodAt: now.toISOString(),
    status: baseStatus.map((t) => ({
      ...t,
      members: t.members.map((m) => ({ ...m, age_s: m.age_s + elapsedS })),
    })),
    teams: baseTeams,
    asks: baseAsks.map((a) => ({ ...a, age_s: a.age_s + elapsedS })),
    asksProblem: null,
    problems: [],
    // Mock mode never runs an action, so it shows none.
    actions: false,
  };
}

function mockText(kind: FileKind, name: string, where: string): FileText {
  const modifiedAt = new Date().toISOString();
  if (!FILE_KINDS[kind].ext.endsWith(".md")) {
    const text = `${kind} log for ${name} (${where}): invented text from mock mode.\n`;
    return { kind, name, bytes: text.length, modifiedAt, text, truncated: false, doc: null };
  }
  const { text, doc } = mockMarkdown(`${kind} for ${name}`, where);
  return { kind, name, bytes: text.length, modifiedAt, text, truncated: false, doc };
}

export const mockClient: ApiClient = {
  subscribe(onSnapshot, onConnection) {
    const started = Date.now();
    const push = () => onSnapshot(mockSnapshot(Math.floor((Date.now() - started) / 1000)));
    push();
    onConnection("connected");
    const timer = setInterval(push, MOCK_INTERVAL_MS);
    return () => clearInterval(timer);
  },
  memory: mockMemory,
  memoryRepos: mockMemoryRepos,
  memoryTeams: mockMemoryTeams,
  memoryStatus: mockMemoryStatus,
  memoryDetail: mockDetail,
  archiveMemory: mockArchiveMemory,
  teamLog: async (team) => (team === "payments" ? baseLog : { messages: [] }),
  resume: async (team, role) => ({ command: `teamwire resume ${team} ${role}`, problems: [] }),
  teamFiles: async (team) => {
    const roster = baseTeams.find((t) => t.name === team);
    const now = new Date().toISOString();
    const files: FileRef[] = [];
    for (const m of roster?.members ?? []) {
      if (m.lifecycle === "removed") continue;
      for (const kind of ["brief", "contract", "outbox", "report"] as const) {
        files.push({ kind, name: m.role, bytes: 400, modifiedAt: now });
      }
      if (m.role === "api") files.push({ kind: "handoff", name: m.role, bytes: 700, modifiedAt: now });
      if (m.role === "api") files.push({ kind: "verify", name: m.role, bytes: 90, modifiedAt: now });
      if (m.role === "ledger") files.push({ kind: "setup", name: m.role, bytes: 90, modifiedAt: now });
    }
    // Mock AFK files for the two AFK teams.
    if (team === "nightly" || team === "docs") {
      for (const name of AFK_FILE_NAMES) files.push({ kind: "afk", name, bytes: 200, modifiedAt: now });
    }
    if (team === "payments") {
      for (const msg of baseLog.messages) files.push({ kind: "comms", name: msg.display_id, bytes: 300, modifiedAt: msg.time });
    }
    return files;
  },
  teamFile: async (team, kind, name) => mockText(kind, name, team),
  archives: async () => [...memoryArchives,
    ...baseArchives.map((a, i) =>
      i === 0 ? { ...a, files: [...a.files, ...AFK_FILE_NAMES.map((name) => ({ kind: "afk" as const, name, bytes: 200, modifiedAt: a.closedAt ?? a.date }))] } : a,
    )],
  archiveFile: async (dir, kind, name) => mockText(kind, name, dir),
  metrics: async () => baseMetrics,
  teamTimeline: async (team, after = 0) =>
    team === "payments"
      ? { ...baseEvents, events: baseEvents.events.filter((e) => e.seq > after) }
      : { team, source: "live", archive: null, last_seq: 0, events: [], errors: [] },
  // Every mock archive shows the one fixture timeline.
  archiveProgress: async () => baseProgress,
  archiveTimeline: async (dir) => ({ ...baseEvents, source: "archive", archive: dir }),
  teamProgress: async (team) => (team === "payments" ? baseProgress : { progress: [] }),
  teamDecisions: async (team) => ({ ...baseDecisions, teams: baseDecisions.teams.filter((t) => t.team === team) }),
  searchDecisions: mockSearchDecisions,
  teamMetrics: async (team) => ({ ...baseMetrics, metrics: baseMetrics.metrics.filter((m) => m.labels.some(([k, v]) => k === "team" && v === team)) }),
  focus: mockAction,
  send: mockAction,
  answer: mockAction,
  closeMember: mockAction,
  closeTeam: mockAction,
};

/** Mock mode shows no action control, so this answers only a hand-made call. */
async function mockAction(): Promise<ActionResult> {
  return { exit: 1, stdout: "", stderr: "mock mode runs no action", leadNotes: [] };
}

/** The fixture team matches when the text is in a block, or the ref is one of its refs. */
async function mockSearchDecisions(q: DecisionQuery): Promise<DecisionsView> {
  const keep = baseDecisions.teams.filter((t) =>
    "ref" in q
      ? t.refs.some((r) => `${r.provider}:${r.id}`.toLowerCase() === q.ref.toLowerCase())
      : t.members.some((m) => m.blocks.some((b) => b.text.toLowerCase().includes(q.grep.toLowerCase()))),
  );
  return { teams: keep, errors: [] };
}

/** `?mock=1` in the URL selects the mock client. */
export function selectClient(search = location.search): ApiClient {
  return new URLSearchParams(search).get("mock") === "1" ? mockClient : httpClient;
}
