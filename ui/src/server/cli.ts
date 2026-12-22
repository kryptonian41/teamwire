// The only place the server starts `teamwire`. The allow-list below is the
// complete set of argument forms from AGENTS.md; nothing else can be built.

import { constants } from "node:fs";
import { access, stat } from "node:fs/promises";
import { delimiter, isAbsolute, resolve } from "node:path";
import { FactId, FactsListArgs, FactsView, ReadContext } from "../shared/memory.ts";
import type { z } from "zod";
import { AnswerBody, MessageText, type Problem } from "../shared/api.ts";
import {
  ASK_ID_RE,
  AsksView,
  DecisionsView,
  EventsView,
  LogView,
  MetricsView,
  NAME_RE,
  ProgressList,
  ROLE_NAME_RE,
  StatusAll,
  TEAM_NAME_RE,
  StatusView,
  TeamsList,
} from "../shared/teamwire.ts";

export type CliCall =
  | { cmd: "status" }
  | { cmd: "statusRole"; team: string; role: string }
  | { cmd: "teams" }
  /** The open questions the leads have for the user, of every team (teamwire ADR 0071). */
  | { cmd: "asks" }
  | { cmd: "log"; team: string }
  | { cmd: "events"; team: string; after?: number }
  | { cmd: "eventsArchive"; team: string; archive: string }
  /** Run in `query.repo`. `status` repeats as one `--status=` item per value. */
  | { cmd: "factsList"; query: FactsListArgs }
  | { cmd: "factsShow"; repo: string; id: string }
  | { cmd: "metrics" }
  | { cmd: "metricsTeam"; team: string }
  /** Every progress update of one team, newest first (teamwire ADR 0072). */
  | { cmd: "progress"; team: string }
  | { cmd: "progressArchive"; team: string; archive: string }
  | { cmd: "decisionsTeam"; team: string }
  /** Searches every team and archive. `text` is 1 to 200 characters and never starts with `-`. */
  | { cmd: "decisionsGrep"; text: string }
  /** `ref` is `<provider>:<id>`. It reaches the CLI as one `--ref=` item. */
  | { cmd: "decisionsRef"; ref: string }
  | { cmd: "version" }
  // The write forms, used only while actions are on (TW_UI_ACTIONS=1).
  /** Sends as the human user (ADR 0040). `to` is a role or `lead`. */
  | { cmd: "send"; team: string; to: string; type: "reprompt" | "note"; text: string }
  /** Answers one ask as the human user. */
  | { cmd: "answer"; team: string; id: string; text: string }
  | { cmd: "focus"; team: string; role: string }
  | { cmd: "closeMember"; team: string; role: string; stop: boolean; unverified: boolean; dryRun: boolean }
  | { cmd: "closeTeam"; team: string; dryRun: boolean }
  /** Prints the path of the user key file, never the key. */
  | { cmd: "userKey" };

/** What a write form printed. Every exit code is data here: the page shows each one its own way. */
export interface ActionOutput {
  exit: number;
  stdout: string;
  stderr: string;
}

export interface CliConfig {
  /** The binary to run. */
  bin: string;
  /** Passed as `--home DIR` before the command when set. */
  home?: string | undefined;
  /** The user key, passed as `TEAMWIRE_USER_KEY` to `send` and `answer` and to nothing else. */
  userKey?: string | undefined;
}

export type CliResult<T> =
  | { ok: true; data: T; problems: Problem[] }
  | { ok: false; problems: Problem[] };

/** `status` asks Claude Code and herdr about every member, so it is slow. */
export const STATUS_TIMEOUT_MS = 30_000;
export const DEFAULT_TIMEOUT_MS = 10_000;
/** `send`, `answer` and every `--dry-run` (plan D12). */
export const ACTION_TIMEOUT_MS = 60_000;
/** A real close waits for members and removes worktrees (plan D12). */
export const CLOSE_TIMEOUT_MS = 15 * 60_000;

/** The plan's ticket-ref rule, the same one launch uses: a lowercase provider, then an id without white space or control characters. */
const REF_RE = /^[a-z][a-z0-9_]{0,15}:[^\s\p{Cc}]{1,200}$/u;
/** A search text is one printable line, so it cannot hold a newline or a NUL (which `spawn` would refuse). */
const GREP_RE = /^[^\p{Cc}]{1,200}$/u;

/** Removed from every call. The user key is added back for `send` and `answer` only. */
const IDENTITY_VARS = ["TEAMWIRE_TOKEN", "TEAMWIRE_TOKEN_FILE", "TEAMWIRE_ROLE", "TEAMWIRE_TEAM", "TEAMWIRE_USER_KEY"];

/** The archive directory names `teamwire events --archive` accepts for `team`. */
const archiveNameRe = (team: string) => new RegExp(`^${team}-\\d{4}-\\d{2}-\\d{2}(-\\d{6}(-[1-9]\\d*)?)?$`);

/** Builds the arguments after the binary. Throws on a name that is not a team or role name. */
export function buildArgs(call: CliCall, home?: string): string[] {
  const prefix = home ? ["--home", home] : [];
  const name = (kind: string, value: string): string => {
    if (!NAME_RE.test(value)) throw new Error(`bad ${kind} name`);
    return value;
  };
  switch (call.cmd) {
    case "status":
      return [...prefix, "status", "--json"];
    case "statusRole":
      return [...prefix, "status", name("team", call.team), "--role", name("role", call.role), "--json"];
    case "teams":
      return [...prefix, "teams", "--json"];
    case "asks":
      return [...prefix, "asks", "--json"];
    case "log":
      return [...prefix, "log", name("team", call.team), "--json"];
    case "events": {
      const team = name("team", call.team);
      if (call.after === undefined) return [...prefix, "events", team, "--json"];
      if (!Number.isSafeInteger(call.after) || call.after < 0) throw new Error("bad after value");
      return [...prefix, "events", team, "--after", String(call.after), "--json"];
    }
    case "eventsArchive": {
      const team = name("team", call.team);
      if (!archiveNameRe(team).test(call.archive)) throw new Error("bad archive name");
      return [...prefix, "events", team, "--archive", call.archive, "--json"];
    }
    case "factsList": {
      if (!FactsListArgs.safeParse(call.query).success) throw new Error("invalid memory filter or checkout path");
      const { repo, status, ...filters } = call.query;
      // `--k=v` keeps a value that starts with `-` from reading as a flag.
      const flags = Object.entries(filters).filter(([, v]) => v !== undefined).map(([k, v]) => `--${k}=${v}`);
      return [...prefix, "facts", "list", ...flags, ...(status ?? []).map((v) => `--status=${v}`), "--all", "--json"];
    }
    case "factsShow":
      if (!FactId.safeParse(call.id).success || !call.repo || !ReadContext.safeParse({ repo: call.repo }).success) throw new Error("invalid fact ID or checkout path");
      return [...prefix, "facts", "show", call.id, "--history", "--json"];
    case "metrics":
      return [...prefix, "metrics", "--json"];
    case "metricsTeam":
      return [...prefix, "metrics", name("team", call.team), "--json"];
    case "progress":
      return [...prefix, "progress", name("team", call.team), "--all", "--json"];
    case "progressArchive": {
      const team = name("team", call.team);
      if (!archiveNameRe(team).test(call.archive)) throw new Error("bad archive name");
      return [...prefix, "progress", team, "--archive", call.archive, "--all", "--json"];
    }
    case "decisionsTeam":
      return [...prefix, "decisions", name("team", call.team), "--json"];
    case "decisionsGrep":
      // A leading dash would read as a flag, so it is refused.
      if (!GREP_RE.test(call.text) || call.text.startsWith("-")) throw new Error("bad search text");
      return [...prefix, "decisions", "--grep", call.text, "--json"];
    case "decisionsRef":
      // `--ref=` keeps an id that starts with a dash from reading as a flag.
      if (!REF_RE.test(call.ref)) throw new Error("bad ref");
      return [...prefix, "decisions", `--ref=${call.ref}`, "--json"];
    case "version":
      return [...prefix, "version"];
    case "focus":
      return [...prefix, "focus", strict("team", TEAM_NAME_RE, call.team), "--role", strict("role", ROLE_NAME_RE, call.role), "--foreground"];
    case "send": {
      if (call.type !== "reprompt" && call.type !== "note") throw new Error("bad message type");
      if (!MessageText.safeParse(call.text).success) throw new Error("bad message text");
      // `--text=` keeps a text that starts with a dash, such as "- stop", from reading as a flag.
      return [...prefix, "send", strict("team", TEAM_NAME_RE, call.team), "--from", "user", "--to", strict("role", ROLE_NAME_RE, call.to), "--type", call.type, `--text=${call.text}`];
    }
    case "answer": {
      if (!ASK_ID_RE.test(call.id)) throw new Error("bad ask id");
      if (!AnswerBody.shape.text.safeParse(call.text).success) throw new Error("bad answer text");
      return [...prefix, "answer", strict("team", TEAM_NAME_RE, call.team), call.id, `--text=${call.text}`];
    }
    case "closeMember":
      return [
        ...prefix,
        "close",
        strict("team", TEAM_NAME_RE, call.team),
        "--role",
        strict("role", ROLE_NAME_RE, call.role),
        ...(call.stop === true ? ["--stop"] : []),
        ...(call.unverified === true ? ["--unverified"] : []),
        ...(call.dryRun === true ? ["--dry-run"] : []),
      ];
    case "closeTeam":
      return [...prefix, "close", strict("team", TEAM_NAME_RE, call.team), ...(call.dryRun === true ? ["--dry-run"] : [])];
    case "userKey":
      return [...prefix, "user-key"];
  }
}

function strict(kind: string, re: RegExp, value: string): string {
  if (!re.test(value)) throw new Error(`bad ${kind} name`);
  return value;
}

/** A search reads every team and archive, so it gets the long limit. */
export function timeoutFor(call: CliCall): number {
  switch (call.cmd) {
    case "status":
    case "statusRole":
    case "decisionsGrep":
    case "decisionsRef":
      return STATUS_TIMEOUT_MS;
    case "send":
    case "answer":
      return ACTION_TIMEOUT_MS;
    case "closeMember":
    case "closeTeam":
      return call.dryRun === true ? ACTION_TIMEOUT_MS : CLOSE_TIMEOUT_MS;
    default:
      return DEFAULT_TIMEOUT_MS;
  }
}

function schemaFor(call: CliCall): z.ZodType | null | "action" {
  switch (call.cmd) {
    case "status":
      return StatusAll;
    case "statusRole":
      return StatusView;
    case "teams":
      return TeamsList;
    case "asks":
      return AsksView;
    case "log":
      return LogView;
    case "events":
    case "eventsArchive":
      return EventsView;
    case "metrics":
    case "metricsTeam":
      return MetricsView;
    case "factsShow":
    case "factsList":
      return FactsView;
    case "progress":
    case "progressArchive":
      return ProgressList;
    case "decisionsTeam":
    case "decisionsGrep":
    case "decisionsRef":
      return DecisionsView;
    case "version":
    case "userKey":
      return null;
    case "focus":
    case "send":
    case "answer":
    case "closeMember":
    case "closeTeam":
      return "action";
  }
}

/** Typed result of each call, so callers need no casts. */
export interface CliOutput {
  factsShow: z.infer<typeof FactsView>;
  factsList: z.infer<typeof FactsView>;
  status: z.infer<typeof StatusAll>;
  statusRole: z.infer<typeof StatusView>;
  teams: z.infer<typeof TeamsList>;
  asks: z.infer<typeof AsksView>;
  log: z.infer<typeof LogView>;
  events: z.infer<typeof EventsView>;
  eventsArchive: z.infer<typeof EventsView>;
  metrics: z.infer<typeof MetricsView>;
  metricsTeam: z.infer<typeof MetricsView>;
  progress: z.infer<typeof ProgressList>;
  progressArchive: z.infer<typeof ProgressList>;
  decisionsTeam: z.infer<typeof DecisionsView>;
  decisionsGrep: z.infer<typeof DecisionsView>;
  decisionsRef: z.infer<typeof DecisionsView>;
  version: string;
  userKey: string;
  focus: ActionOutput;
  send: ActionOutput;
  answer: ActionOutput;
  closeMember: ActionOutput;
  closeTeam: ActionOutput;
}

export type Runner = <C extends CliCall>(call: C) => Promise<CliResult<CliOutput[C["cmd"]]>>;

const READ_GRACE_MS = 2000;
/** The most output of one stream the server keeps. Real output is a few hundred KiB at most. */
export const MAX_OUTPUT_BYTES = 16 * 1024 * 1024;

function collect(stream: ReadableStream<Uint8Array>, onTooLarge: () => void) {
  const reader = stream.getReader();
  const decoder = new TextDecoder();
  let text = "";
  let bytes = 0;
  const done = (async () => {
    try {
      for (;;) {
        const { value, done } = await reader.read();
        if (done) break;
        bytes += value.length;
        if (bytes > MAX_OUTPUT_BYTES) {
          onTooLarge();
          break;
        }
        text += decoder.decode(value, { stream: true });
      }
    } catch {
      // Cancelled after the grace period.
    }
  })();
  return { done, text: () => text, stop: () => void reader.cancel().catch(() => {}) };
}

function firstLine(text: string): string {
  return text.split("\n").find((l) => l.trim() !== "")?.trim() ?? "";
}

function cleanEnv(userKey?: string): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [k, v] of Object.entries(process.env)) {
    if (v !== undefined && !IDENTITY_VARS.includes(k)) env[k] = v;
  }
  if (userKey !== undefined) env.TEAMWIRE_USER_KEY = userKey;
  return env;
}

/** The `teamwire` command a call runs, for messages. */
const commandName = (call: CliCall): string =>
  call.cmd === "eventsArchive"
    ? "events"
    : call.cmd === "progressArchive"
    ? "progress"
    : call.cmd === "metricsTeam"
      ? "metrics"
      : call.cmd.startsWith("decisions")
        ? "decisions"
        : call.cmd.startsWith("close")
          ? "close"
          : call.cmd === "userKey"
            ? "user-key"
            : call.cmd;

// spawn reports ENOENT for a missing binary and for a missing cwd. Inspect
// the read directory only on failure, before attributing it to the CLI.
async function readDirectoryProblem(cwd: string): Promise<Problem | null> {
  let detail: string;
  try {
    if ((await stat(cwd)).isDirectory()) {
      await access(cwd, constants.X_OK);
      return null;
    }
    detail = "Read path is not a directory";
  } catch (err) {
    const code = (err as NodeJS.ErrnoException).code;
    detail = code === "ENOENT" ? "Read directory does not exist" : code === "ENOTDIR" ? "Read path is not a directory" : "Cannot access read directory";
  }
  return { code: "bad_request", detail: `${detail}: ${cwd}` };
}

export function createRunner(config: CliConfig, opts: { timeoutMs?: number } = {}): Runner {
  return (async (call: CliCall) => {
    const name = commandName(call);
    // facts show has no --repo: both reads use the same cwd. Resolve trusted
    // executable, PATH entries and home against the server, never that checkout.
    const cwd = call.cmd === "factsList" ? call.query.repo : call.cmd === "factsShow" ? call.repo : undefined;
    let args: string[];
    try {
      args = buildArgs(call, cwd && config.home ? resolve(config.home) : config.home);
    } catch (e) {
      return { ok: false, problems: [{ code: "bad_request", detail: (e as Error).message }] };
    }
    const limit = opts.timeoutMs ?? timeoutFor(call);
    let proc: Bun.Subprocess<"ignore", "pipe", "pipe">;
    try {
      const env = cleanEnv(call.cmd === "send" || call.cmd === "answer" ? config.userKey : undefined);
      let bin = config.bin;
      if (cwd) {
        if (env.PATH !== undefined) env.PATH = env.PATH.split(delimiter).map((p) => resolve(p)).join(delimiter);
        if (bin.includes("/")) bin = resolve(bin);
      }
      proc = Bun.spawn([bin, ...args], {
        cwd,
        stdin: "ignore",
        stdout: "pipe",
        stderr: "pipe",
        env,
      });
    } catch (e) {
      const dirProblem = cwd && await readDirectoryProblem(cwd);
      return { ok: false, problems: [dirProblem || { code: "cli_failed", detail: `could not start ${config.bin}: ${(e as Error).message}` }] };
    }
    let timedOut = false;
    let tooLarge = false;
    const overflow = () => {
      tooLarge = true;
      proc.kill("SIGKILL");
    };
    const timer = setTimeout(() => {
      timedOut = true;
      proc.kill("SIGKILL");
    }, limit);
    // Read while the child runs so a full pipe cannot block it. After it
    // exits, a process it started may still hold the pipes open, so the
    // reads get a short grace period and are then cancelled.
    const out = collect(proc.stdout, overflow);
    const err = collect(proc.stderr, overflow);
    const exitCode = await proc.exited;
    await Promise.race([Promise.all([out.done, err.done]), Bun.sleep(READ_GRACE_MS)]);
    out.stop();
    err.stop();
    const stdout = out.text();
    const stderr = err.text();
    clearTimeout(timer);
    if (tooLarge) {
      return { ok: false, problems: [{ code: "too_large", detail: `teamwire ${name} printed more than ${MAX_OUTPUT_BYTES} bytes and was killed` }] };
    }
    if (timedOut) {
      return { ok: false, problems: [{ code: "cli_timeout", detail: `teamwire ${name} passed ${limit} ms and was killed` }] };
    }

    const schema = schemaFor(call);
    if (schema === "action") return { ok: true, data: { exit: exitCode, stdout: stdout.trim(), stderr: stderr.trim() } as never, problems: [] };
    const failure: Problem[] =
      exitCode === 0
        ? []
        : [{ code: "cli_failed", detail: `teamwire ${name} exited ${exitCode}: ${firstLine(stderr)}` }];

    if (schema === null) {
      if (exitCode !== 0) return { ok: false, problems: failure };
      return { ok: true, data: stdout.trim() as never, problems: [] };
    }

    let json: unknown;
    try {
      json = JSON.parse(stdout);
    } catch {
      const detail = exitCode === 0 ? `teamwire ${name} printed invalid JSON` : undefined;
      return {
        ok: false,
        problems: detail ? [{ code: "shape_changed", detail }] : failure,
      };
    }
    const parsed = schema.safeParse(json);
    if (!parsed.success) {
      const issue = parsed.error.issues[0];
      const where = issue ? `${issue.path.join(".") || "(root)"}: ${issue.message}` : "unknown";
      return { ok: false, problems: [...failure, { code: "shape_changed", detail: `teamwire ${name} output changed shape at ${where}` }] };
    }
    return { ok: true, data: parsed.data as never, problems: failure };
  }) as Runner;
}

/** ASCII white space as Rust's `trim_ascii` counts it, the trim plan D5 names. */
const ASCII_TRIM = /^[ \t\n\f\r]+|[ \t\n\f\r]+$/g;
const KEY_RE = /^[0-9a-f]{64}$/;

/**
 * Runs `teamwire user-key` and reads the key from the one path it prints.
 * No message here holds the file's text, so a failure never shows the key.
 */
export async function loadUserKey(run: Runner): Promise<{ ok: true; key: string } | { ok: false; detail: string }> {
  const res = await run({ cmd: "userKey" });
  if (!res.ok) return { ok: false, detail: res.problems[0]?.detail ?? "teamwire user-key failed" };
  const path = res.data;
  if (path === "" || path.includes("\n") || !isAbsolute(path)) return { ok: false, detail: "teamwire user-key did not print one absolute path" };
  let text: string;
  try {
    text = await Bun.file(path).text();
  } catch (e) {
    return { ok: false, detail: `could not read the user key file ${path}: ${(e as { code?: string }).code ?? "read failed"}` };
  }
  const key = text.replace(ASCII_TRIM, "");
  if (!KEY_RE.test(key)) return { ok: false, detail: `${path} does not hold a user key (64 lowercase hex characters)` };
  return { ok: true, key };
}

/**
 * Counts the teamwire calls in flight, so a shutdown can wait for them while
 * each one's own time limit still applies. After `drain`, new calls are refused.
 */
export function drainable(run: Runner): { run: Runner; drain: () => Promise<void> } {
  let open = 0;
  let draining = false;
  let idle = () => {};
  const tracked = (async (call) => {
    if (draining) return { ok: false, problems: [{ code: "cli_failed", detail: "the dashboard is stopping" }] };
    open += 1;
    try {
      return await run(call);
    } finally {
      open -= 1;
      if (open === 0) idle();
    }
  }) as Runner;
  const drain = () => {
    draining = true;
    return open === 0 ? Promise.resolve() : new Promise<void>((done) => { idle = done; });
  };
  return { run: tracked, drain };
}
