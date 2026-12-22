// The HTTP API as a function from Request to Response. It takes its
// dependencies as arguments, so tests call it without a socket or a CLI.

import { FactId, MAX_STATUS_IDS, MemoryQuery, ReadContext, Ulid, type MemoryStatuses } from "../shared/memory.ts";
import { NAME_RE, type MetricsView } from "../shared/teamwire.ts";
import { AnswerBody, FocusBody, CloseMemberBody, CloseTeamBody, SendBody, type ActionResult, type LeadNote, type Problem } from "../shared/api.ts";
import type { z } from "zod";
import type { ActionOutput, CliCall, Runner } from "./cli.ts";
import { archiveDir, listArchives, listFiles, parseArchiveName, readArchiveMemory, readKindFile, teamDir } from "./files.ts";
import { factsPath, listRepos, listTeams, queryPage, readByUlid } from "./facts-reader.ts";
import { evaluateStatus } from "./memory-status.ts";
import type { Poller } from "./poller.ts";
import type { StoreRead } from "./store-reader.ts";
import { json, problem, type Security } from "./security.ts";

export interface AppDeps {
  security: Security;
  poller: Poller;
  run: Runner;
  home: string;
  now?: () => number;
  /** How long `metrics` output is reused. It reads every archive. */
  metricsTtlMs?: number;
  keepaliveMs?: number;
  /** Write actions are on (`TW_UI_ACTIONS=1` and the user key read). Off, every action route is 404. */
  actions?: boolean;
}

export interface App {
  /** Handles `/auth` and every `/api/*` route. */
  handle(req: Request): Promise<Response>;
}

/** `/api/teams/:team/actions/:name`, the only routes that change teamwire state. */
const ACTION_ROUTE = /^\/api\/teams\/([^/]+)\/actions\/(focus|send|answer|close-member|close-team)$/;
type ActionName = "focus" | "send" | "answer" | "close-member" | "close-team";

const notFound = (detail: string) => problem(404, { code: "not_found", detail });
const badRequest = (detail: string) => problem(400, { code: "bad_request", detail });

/** The refusal line in a lead note is cut here, so the note stays under the 4000-character cap. */
const MAX_REASON_CHARS = 300;

/** A real body is a few KiB at most; 4000 characters of text is under 16 KiB as JSON. */
const MAX_BODY_CHARS = 64 * 1024;

async function readBody<S extends z.ZodType>(req: Request, schema: S): Promise<{ ok: true; data: z.infer<S> } | { ok: false; res: Response }> {
  const text = await req.text();
  if (text.length > MAX_BODY_CHARS) return { ok: false, res: badRequest("body too large") };
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, res: badRequest("body is not JSON") };
  }
  const parsed = schema.safeParse(raw);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    return { ok: false, res: badRequest(`bad body at ${issue?.path.join(".") || "(root)"}: ${issue?.message ?? "invalid"}`) };
  }
  return { ok: true, data: parsed.data };
}

/** The status for a CLI failure: the server is fine, the program behind it is not. */
function cliFailure(problems: Problem[]): Response {
  return problem(502, problems[0] ?? { code: "cli_failed", detail: "teamwire failed" });
}

/** Turns a runner result into a response; a refused argument is the caller's mistake, not the CLI's. */
function cliResponse(res: { ok: true; data: unknown } | { ok: false; problems: Problem[] }): Response {
  if (res.ok) return json(res.data);
  return res.problems[0]?.code === "bad_request" ? problem(400, res.problems[0]) : cliFailure(res.problems);
}

export function createApp(deps: AppDeps): App {
  const now = deps.now ?? Date.now;
  const metricsTtl = deps.metricsTtlMs ?? 60_000;
  const keepaliveMs = deps.keepaliveMs ?? 15_000;
  const encoder = new TextEncoder();
  let metricsCache: { at: number; data: MetricsView } | null = null;
  // One entry per team that has a directory here, so the map is as small as the home.
  const teamMetricsCache = new Map<string, { at: number; data: MetricsView }>();

  function events(req: Request): Response {
    let cleanup = () => {};
    const stream = new ReadableStream<Uint8Array>({
      start(controller) {
        const send = (text: string) => {
          try {
            controller.enqueue(encoder.encode(text));
          } catch {
            cleanup();
          }
        };
        const sendSnapshot = (s: unknown) => send(`event: snapshot\ndata: ${JSON.stringify(s)}\n\n`);
        const latest = deps.poller.latest();
        if (latest) sendSnapshot(latest);
        const off = deps.poller.subscribe(sendSnapshot);
        const timer = setInterval(() => send(": keepalive\n\n"), keepaliveMs);
        cleanup = () => {
          clearInterval(timer);
          off();
        };
        req.signal.addEventListener("abort", cleanup);
      },
      cancel() {
        cleanup();
      },
    });
    return new Response(stream, {
      headers: { "content-type": "text/event-stream", "cache-control": "no-store", connection: "keep-alive" },
    });
  }

  async function teamRoute(team: string, rest: string[], query: URLSearchParams): Promise<Response> {
    const dir = await teamDir(deps.home, team);
    if (!dir) return notFound(`no team named ${team}`);
    const [what, a, b] = rest;
    if (what === "log" && rest.length === 1) {
      const res = await deps.run({ cmd: "log", team });
      return res.ok ? json(res.data) : cliFailure(res.problems);
    }
    if (what === "timeline" && rest.length === 1) {
      const raw = query.get("after");
      // Digits only: Number() would accept "", " 1", "1e3" and "0x10".
      if (raw !== null && !/^\d{1,15}$/.test(raw)) {
        return problem(400, { code: "bad_request", detail: "after must be a non-negative integer" });
      }
      return cliResponse(await deps.run(raw === null ? { cmd: "events", team } : { cmd: "events", team, after: Number(raw) }));
    }
    if (what === "progress" && rest.length === 1) return cliResponse(await deps.run({ cmd: "progress", team }));
    if (what === "decisions" && rest.length === 1) return cliResponse(await deps.run({ cmd: "decisionsTeam", team }));
    if (what === "metrics" && rest.length === 1) return await teamMetrics(team);
    if (what === "files" && rest.length === 1) return json(await listFiles(dir));
    if (what === "file" && rest.length === 3 && a && b) return fileResponse(dir, a, b);
    if (what === "resume" && rest.length === 2 && a) {
      if (!NAME_RE.test(a)) return problem(400, { code: "bad_request", detail: "bad role name" });
      const res = await deps.run({ cmd: "statusRole", team, role: a });
      if (!res.ok) return res.problems[0]?.code === "bad_request" ? problem(400, res.problems[0]) : cliFailure(res.problems);
      const member = res.data.members.find((m) => m.role === a);
      if (!member) return notFound(`no member ${a} in team ${team}`);
      const problems: Problem[] = res.data.errors.map((detail) => ({ code: "cli_failed", detail }));
      return json({ command: member.resume_command, problems });
    }
    return notFound("no such route");
  }

  async function fileResponse(base: string, kind: string, name: string): Promise<Response> {
    const res = await readKindFile(base, kind, name);
    if (res.ok) return json(res.file);
    return problem(res.problem.code === "bad_request" ? 400 : 404, res.problem);
  }

  async function archiveRoute(rest: string[]): Promise<Response> {
    if (rest.length === 0) return json(await listArchives(deps.home));
    const [dirName, what, kind, name] = rest;
    if (rest.length === 2 && dirName && what === "memory") {
      const res = await readArchiveMemory(deps.home, dirName);
      if (res.ok) return json(res.snapshot);
      const status = res.problem.code === "not_found" ? 404 : res.problem.code === "forbidden" ? 403 : res.problem.code === "too_large" ? 413 : 422;
      return problem(status, res.problem);
    }
    if (rest.length === 4 && dirName && what === "file" && kind && name) {
      const dir = await archiveDir(deps.home, dirName);
      if (!dir) return notFound(`no archive named ${dirName}`);
      return fileResponse(dir, kind, name);
    }
    if (rest.length === 2 && dirName && (what === "timeline" || what === "progress")) {
      const archive = await archiveDir(deps.home, dirName);
      const parsed = parseArchiveName(dirName);
      if (!archive || !parsed) return notFound(`no archive named ${dirName}`);
      if (what === "progress") return cliResponse(await deps.run({ cmd: "progressArchive", team: parsed.team, archive: dirName }));
      return cliResponse(await deps.run({ cmd: "eventsArchive", team: parsed.team, archive: dirName }));
    }
    return notFound("no such route");
  }

  /** `/api/memory[/repos|/teams|/status|/:id]`. Lists come from facts.db; status and history from the CLI. */
  async function memory(rest: string[], query: URLSearchParams): Promise<Response> {
    const raw = Object.fromEntries(query);
    if (Object.keys(raw).length !== query.size) return badRequest("duplicate memory filter");
    const store = factsPath(deps.home);
    const [what] = rest;
    if (what === undefined) {
      const parsed = MemoryQuery.safeParse(raw);
      if (!parsed.success) return badRequest(`invalid memory filter: ${parsed.error.issues[0]?.path.join(".") || "(root)"}`);
      return storeResponse(queryPage(store, parsed.data, process.cwd()), (page) => ({ store: "ok", ...page }), () => ({
        store: "missing", entries: [], total: 0, offset: 0, next: null, prev: null, errors: [],
      }));
    }
    if (what === "repos" && query.size === 0) {
      return storeResponse(listRepos(store), (r) => ({ store: "ok", ...r }), () => ({ store: "missing", repos: [], machine: 0, total: 0 }));
    }
    if (what === "teams" && query.size === 0) {
      return storeResponse(listTeams(store), (teams) => ({ store: "ok", teams }), () => ({ store: "missing", teams: [] }));
    }
    if (what === "status") return await memoryStatus(store, query);
    const parsed = ReadContext.safeParse(raw);
    if (!parsed.success || !FactId.safeParse(what).success) return badRequest("invalid memory filter, fact ID or checkout path (use an absolute path)");
    const repo = parsed.data.repo ?? process.cwd();
    const res = await deps.run({ cmd: "factsShow", repo, id: what });
    if (!res.ok) return cliResponse(res);
    return json({ ...res.data, repo, errors: [...res.data.errors, ...res.problems.map((p) => p.detail)] });
  }

  /** `?ids=ULID,ULID`: at most one page. The stored rows, not the request, say where teamwire runs. */
  async function memoryStatus(store: string, query: URLSearchParams): Promise<Response> {
    const ids = query.get("ids")?.split(",") ?? [];
    if (query.size !== 1 || !ids.length || ids.length > MAX_STATUS_IDS || !ids.every((id) => Ulid.safeParse(id).success)) {
      return badRequest(`ids must be 1 to ${MAX_STATUS_IDS} entry ULIDs, comma separated`);
    }
    const read = readByUlid(store, ids, process.cwd());
    if (read.state === "missing") return json({ entries: [] } satisfies MemoryStatuses);
    if (read.state === "refused") return problem(422, { code: "store_refused", detail: read.detail });
    return json({ entries: await evaluateStatus(deps.run, read.data.rows) } satisfies MemoryStatuses);
  }

  async function metrics(): Promise<Response> {
    if (metricsCache && now() - metricsCache.at < metricsTtl) return json(metricsCache.data);
    const res = await deps.run({ cmd: "metrics" });
    if (!res.ok) return cliFailure(res.problems);
    metricsCache = { at: now(), data: res.data };
    return json(res.data);
  }

  async function teamMetrics(team: string): Promise<Response> {
    const hit = teamMetricsCache.get(team);
    if (hit && now() - hit.at < metricsTtl) return json(hit.data);
    const res = await deps.run({ cmd: "metricsTeam", team });
    if (!res.ok) return cliResponse(res);
    teamMetricsCache.set(team, { at: now(), data: res.data });
    return json(res.data);
  }

  /** `?grep=TEXT` or `?ref=provider:id`, exactly one. The CLI form checks the value. */
  async function decisionsSearch(query: URLSearchParams): Promise<Response> {
    const grep = query.get("grep");
    const ref = query.get("ref");
    if ((grep === null) === (ref === null)) {
      return problem(400, { code: "bad_request", detail: "give exactly one of grep and ref" });
    }
    return cliResponse(await deps.run(grep !== null ? { cmd: "decisionsGrep", text: grep } : { cmd: "decisionsRef", ref: ref! }));
  }

  async function actionRoute(req: Request, team: string, name: ActionName): Promise<Response> {
    if (!deps.actions) return notFound("actions are off: start the server with TW_UI_ACTIONS=1");
    if (req.method !== "POST") return json({ code: "bad_request", detail: "only POST is allowed" } satisfies Problem, 405, { allow: "POST" });
    const denied = deps.security.checkWrite(req);
    if (denied) return denied;
    // Every lead note ends with the UTC time it is sent. The CLI refuses the same text to the lead
    // twice within 10 minutes, so a retried close would otherwise leave the lead uninformed.
    const tellLead = (text: string) => tellLeadText(team, `${text} at ${new Date(now()).toISOString()}`);
    switch (name) {
      case "focus": {
        const body = await readBody(req, FocusBody);
        if (!body.ok) return body.res;
        if (!(await teamDir(deps.home, team))) return notFound(`no team named ${team}`);
        const selected = await runAction({ cmd: "focus", team, role: body.data.role });
        return selected.ok ? json(result(selected.out, [])) : selected.res;
      }
      case "send": {
        const body = await readBody(req, SendBody);
        if (!body.ok) return body.res;
        if (!(await teamDir(deps.home, team))) return notFound(`no team named ${team}`);
        const sent = await runAction({ cmd: "send", team, ...body.data });
        return sent.ok ? json(result(sent.out, [])) : sent.res;
      }
      case "answer": {
        const body = await readBody(req, AnswerBody);
        if (!body.ok) return body.res;
        if (!(await teamDir(deps.home, team))) return notFound(`no team named ${team}`);
        const answered = await runAction({ cmd: "answer", team, ...body.data });
        return answered.ok ? json(result(answered.out, [])) : answered.res;
      }
      case "close-member": {
        const body = await readBody(req, CloseMemberBody);
        if (!body.ok) return body.res;
        if (!(await teamDir(deps.home, team))) return notFound(`no team named ${team}`);
        const { role, stop, unverified, dryRun } = body.data;
        const closed = await runAction({ cmd: "closeMember", team, role, stop, unverified, dryRun });
        if (!closed.ok) return closed.res;
        // Plan D3: the lead hears about a member close that worked, and about one that stopped part way
        // (exit 2), because the member's place may already be closed then.
        const flags = [stop && "--stop", unverified && "--unverified"].filter(Boolean).join(" ");
        const notes: LeadNote[] = [];
        if (!dryRun && closed.out?.exit === 0) notes.push(await tellLead(`user closed member ${role} from the dashboard${flags ? ` (${flags})` : ""}`));
        if (!dryRun && closed.out?.exit === 2) notes.push(await tellLead(`user's close of member ${role} stopped part way: ${reason(closed.out)}`));
        return json(result(closed.out, notes));
      }
      case "close-team": {
        const body = await readBody(req, CloseTeamBody);
        if (!body.ok) return body.res;
        if (!body.data.dryRun && body.data.confirmName !== team) return badRequest("type the team's name to confirm the close");
        if (!(await teamDir(deps.home, team))) return notFound(`no team named ${team}`);
        if (body.data.dryRun) {
          const preview = await runAction({ cmd: "closeTeam", team, dryRun: true });
          return preview.ok ? json(result(preview.out, [])) : preview.res;
        }
        // Plan D3: the note goes first, because a closing team refuses messages.
        const notes = [await tellLead(`user is closing team ${team} from the dashboard`)];
        const closed = await runAction({ cmd: "closeTeam", team, dryRun: false });
        if (!closed.ok) return closed.res;
        // Exit 1 is a refusal: nothing changed, so the team still takes the note.
        if (closed.out?.exit === 1) {
          notes.push(await tellLead(`user's close of team ${team} was refused: ${reason(closed.out)}`));
        }
        return json(result(closed.out, notes));
      }
    }
  }

  /** A timeout is a result (outcome unknown), not an error: the command may have done its work. */
  async function runAction(call: Extract<CliCall, { cmd: "focus" | "send" | "answer" | "closeMember" | "closeTeam" }>): Promise<{ ok: true; out: ActionOutput | null } | { ok: false; res: Response }> {
    const res = await deps.run(call);
    if (res.ok) return { ok: true, out: res.data };
    if (res.problems[0]?.code === "cli_timeout") return { ok: true, out: null };
    return { ok: false, res: cliResponse(res) };
  }

  /** A `note` from the user to the lead (plan D3). Its failure is reported, never thrown: the action's own result still shows. */
  async function tellLeadText(team: string, text: string): Promise<LeadNote> {
    const res = await deps.run({ cmd: "send", team, to: "lead", type: "note", text });
    if (res.ok && res.data.exit === 0) return { text, told: true, detail: "" };
    const detail = res.ok ? `teamwire send exited ${res.data.exit}: ${firstLine(res.data.stderr || res.data.stdout)}` : (res.problems[0]?.detail ?? "teamwire send failed");
    return { text, told: false, detail };
  }

  return {
    async handle(req) {
      const url = new URL(req.url);
      if (url.pathname === "/auth") return req.method === "GET" ? deps.security.auth(req) : methodNotAllowed();
      if (!url.pathname.startsWith("/api/")) return notFound("no such route");
      const denied = deps.security.checkApi(req);
      if (denied) return denied;
      const action = ACTION_ROUTE.exec(url.pathname);
      if (action) return await actionRoute(req, action[1]!, action[2] as ActionName);
      if (req.method !== "GET") return methodNotAllowed();

      let segments: string[];
      try {
        segments = url.pathname.slice("/api/".length).split("/").map(decodeURIComponent);
      } catch {
        return problem(400, { code: "bad_request", detail: "bad path encoding" });
      }
      const [head, ...rest] = segments;
      try {
        if (head === "snapshot" && rest.length === 0) {
          const latest = deps.poller.latest();
          return latest ? json(latest) : problem(503, { code: "cli_failed", detail: "the first poll has not finished" });
        }
        if (head === "events" && rest.length === 0) return events(req);
        if (head === "metrics" && rest.length === 0) return await metrics();
        if (head === "decisions" && rest.length === 0) return await decisionsSearch(url.searchParams);
        if (head === "memory" && rest.length <= 1) return await memory(rest, url.searchParams);
        if (head === "archives") return await archiveRoute(rest);
        if (head === "teams" && rest[0]) return await teamRoute(rest[0], rest.slice(1), url.searchParams);
      } catch (e) {
        return problem(500, { code: "cli_failed", detail: `server error: ${(e as Error).message}` });
      }
      return notFound("no such route");
    },
  };
}

function firstLine(text: string): string {
  return text.split("\n").find((l) => l.trim() !== "")?.trim() ?? "";
}

/** The CLI's first line of error for a lead note, cut so the note stays under the 4000-character cap. */
function reason(out: ActionOutput): string {
  return [...firstLine(out.stderr || out.stdout)].slice(0, MAX_REASON_CHARS).join("");
}

function result(out: ActionOutput | null, leadNotes: LeadNote[]): ActionResult {
  return { exit: out?.exit ?? null, stdout: out?.stdout ?? "", stderr: out?.stderr ?? "", leadNotes };
}

/** A missing store is an empty answer; a refused one is a clear error, never an empty list. */
function storeResponse<T>(read: StoreRead<T>, ok: (data: T) => unknown, missing: () => unknown): Response {
  if (read.state === "ok") return json(ok(read.data));
  if (read.state === "missing") return json(missing());
  return problem(422, { code: "store_refused", detail: read.detail });
}

function methodNotAllowed(): Response {
  return problem(405, { code: "bad_request", detail: "only GET is allowed" });
}
