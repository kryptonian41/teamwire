// Opens one of teamwire's SQLite stores for a single read and closes it
// again. It must never change the store: no write, no migration, and no
// `-wal` or `-shm` file left behind that was not there before (teamwire's
// own rule for read-only opens, WAT-11 in crates/teamwire-store/src/store.rs).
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

/**
 * Runs `read` inside one read transaction and closes the store before it
 * returns, so no transaction stays open between requests and teamwire's
 * checkpoints are never held up.
 *
 * Two ways to open, because Bun on macOS uses the system SQLite:
 * - Side files present (a writer has the store open): a plain read-only
 *   open. It uses the writer's files and removes nothing.
 * - No side files: a read-only open fails there, since it cannot create the
 *   shared-memory file a WAL store needs. So the store opens read-write with
 *   `query_only` on, which refuses every write, and with persistent WAL off,
 *   so the close removes the side files the read made. teamwire's Rust reader
 *   reaches the same end with a second short read-write open.
 */
export function readStore<T>(path: string, schema: StoreSchema, read: (q: StoreQuery) => T): StoreRead<T> {
  try {
    if (!statSync(path).isFile()) return refused(`${path} is not a file`);
  } catch (e) {
    const code = (e as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTDIR") return { state: "missing" };
    return refused(`cannot read ${path}: ${code ?? "stat failed"}`);
  }
  const shared = sideFiles(path).some((p) => existsSync(p));
  let db: Database;
  try {
    db = shared ? new Database(path, { readonly: true }) : new Database(path, { readwrite: true, create: false });
  } catch (e) {
    return refused(`cannot open ${path}: ${(e as Error).message}`);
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
    // SQLite's message names the failure (not a database, locked), never row text.
    return refused(`cannot read ${path}: ${(e as Error).message}`);
  } finally {
    for (const s of statements) s.finalize();
    db.close(false);
  }
}

function refused(detail: string): StoreRead<never> {
  return { state: "refused", detail };
}

const hex = (n: number) => (n >>> 0).toString(16).padStart(8, "0");
