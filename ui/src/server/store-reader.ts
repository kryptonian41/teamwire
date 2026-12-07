// Opens one of teamwire's SQLite stores for a single read and closes it
// again. It writes nothing of its own: no write statement, no migration.
// Closing last, it lets SQLite copy another process's committed pages from
// `-wal` into the store, as teamwire's own reader does (WAT-11 in
// crates/teamwire-store/src/store.rs). It leaves no side file of its own.
// facts.db is the only store read this way today. A team.db reader would
// pass its own `StoreSchema` here.

import { Database, constants, type SQLQueryBindings } from "bun:sqlite";
import { existsSync, statSync } from "node:fs";

/** What a store must say about itself before it is read. */
export interface StoreSchema {
  /** For messages: "fact" gives "not a teamwire fact store". */
  name: string;
  /** `PRAGMA application_id`. */
  applicationId: number;
  /** The newest `PRAGMA user_version` this reader understands. */
  maxVersion: number;
}

export type StoreRead<T> = { state: "ok"; data: T } | { state: "missing" } | { state: "refused"; detail: string };

/** The bound-parameter queries a read callback may run. Statements are finalized before the store closes. */
export interface StoreQuery {
  all<T>(sql: string, params?: SQLQueryBindings[]): T[];
  get<T>(sql: string, params?: SQLQueryBindings[]): T | null;
}

/** teamwire's own busy timeout (BUSY_TIMEOUT_MS in store.rs). */
const BUSY_TIMEOUT_MS = 5000;

const sideFiles = (path: string) => [`${path}-wal`, `${path}-shm`];

export interface StoreOptions {
  /** Whether a writer's side files exist. Tests replace it to stage the close race. */
  sideFilesPresent?: (path: string) => boolean;
}

/**
 * Runs `read` inside one read transaction and closes the store before it
 * returns, so no transaction stays open between requests and teamwire's
 * checkpoints are never held up.
 *
 * Two ways to open, because Bun on macOS uses the system SQLite:
 * - Both side files present (a writer has the store open): a plain read-only
 *   open. It uses the writer's files and removes nothing. If it closes last,
 *   the side files stay until teamwire's next read-write open removes them.
 * - Otherwise: a read-only open fails there, since it cannot create the
 *   shared-memory file a WAL store needs. So the store opens read-write with
 *   `query_only` on, which refuses every write of its own, and with
 *   persistent WAL off, so the close removes the side files. A lone side
 *   file left by a crash takes this path too. teamwire's Rust reader reaches
 *   the same end with a second short read-write open. Closing last, this
 *   connection lets SQLite checkpoint: it copies pages another process
 *   already committed from `-wal` into facts.db, as teamwire's reader does.
 *
 * The writer can close between the check and the first read, and its close
 * deletes the side files the read-only open relied on. That open then fails
 * with SQLITE_CANTOPEN; the reader checks again and opens once more by the
 * right path. A second failure is a refusal.
 */
export function readStore<T>(path: string, schema: StoreSchema, read: (q: StoreQuery) => T, opts: StoreOptions = {}): StoreRead<T> {
  try {
    if (!statSync(path).isFile()) return refused(`${path} is not a file`);
  } catch (e) {
    const code = (e as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return { state: "missing" };
    return refused(`cannot read ${path}: ${code ?? "stat failed"}`);
  }
  const present = opts.sideFilesPresent ?? ((p: string) => sideFiles(p).every((f) => existsSync(f)));
  const first = attempt(path, schema, read, present(path));
  if (first.state !== "vanished") return first;
  const second = attempt(path, schema, read, present(path));
  return second.state === "vanished" ? refused(second.detail) : second;
}

type Attempt<T> = StoreRead<T> | { state: "vanished"; detail: string };

/** One open, check and read. `vanished`: a read-only open lost the writer's side files. */
function attempt<T>(path: string, schema: StoreSchema, read: (q: StoreQuery) => T, shared: boolean): Attempt<T> {
  const failed = (verb: string, e: unknown): Attempt<T> => {
    // SQLite's message names the failure (not a database, locked), never row text.
    const detail = `cannot ${verb} ${path}: ${(e as Error).message}`;
    return shared && (e as { code?: string }).code === "SQLITE_CANTOPEN" ? { state: "vanished", detail } : refused(detail);
  };
  let db: Database;
  try {
    db = shared ? new Database(path, { readonly: true }) : new Database(path, { readwrite: true, create: false });
  } catch (e) {
    return failed("open", e);
  }
  const statements: { finalize(): void }[] = [];
  const prepare = (sql: string) => {
    const s = db.prepare(sql);
    statements.push(s);
    return s;
  };
  const q: StoreQuery = {
    all: <R>(sql: string, params: SQLQueryBindings[] = []) => prepare(sql).all(...params) as R[],
    get: <R>(sql: string, params: SQLQueryBindings[] = []) => (prepare(sql).get(...params) as R | null) ?? null,
  };
  try {
    if (!shared) db.fileControl(constants.SQLITE_FCNTL_PERSIST_WAL, 0);
    db.run("PRAGMA query_only = ON");
    db.run(`PRAGMA busy_timeout = ${BUSY_TIMEOUT_MS}`);
    const app = q.get<{ application_id: number }>("PRAGMA application_id")?.application_id ?? 0;
    const version = q.get<{ user_version: number }>("PRAGMA user_version")?.user_version ?? 0;
    if (app !== schema.applicationId) {
      return refused(`${path} is not a teamwire ${schema.name} store: its application_id is 0x${hex(app)}, not 0x${hex(schema.applicationId)}`);
    }
    if (version > schema.maxVersion) {
      return refused(`${path} is at schema version ${version}, and this dashboard reads version ${schema.maxVersion} at most. Update the dashboard.`);
    }
    if (version < 1) return refused(`${path} has no schema yet (version ${version})`);
    return { state: "ok", data: db.transaction(() => read(q))() };
  } catch (e) {
    return failed("read", e);
  } finally {
    for (const s of statements) s.finalize();
    db.close(false);
  }
}

function refused(detail: string): StoreRead<never> {
  return { state: "refused", detail };
}

const hex = (n: number) => (n >>> 0).toString(16).padStart(8, "0");
