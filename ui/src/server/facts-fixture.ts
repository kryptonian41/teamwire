// Builds a real facts.db for tests, from teamwire's own schema file, so the
// reader is tested against the tables teamwire writes. Only tests import it.

import { Database, constants } from "bun:sqlite";
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

export const SCHEMA_SQL = join(import.meta.dir, "../../../crates/teamwire-store/src/facts/schema_v1.sql");

/** A ULID made from a number, so tests can name entries by order. */
export const ulidOf = (i: number) => `01KZ${String(i).padStart(22, "0")}`;

export interface Seed {
  i: number;
  scope: "team" | "repository" | "machine";
  kind?: "fact" | "decision";
  state?: "active" | "proposed" | "retired" | "rejected" | "purged";
  repo_key?: string | null;
  repo_root?: string | null;
  team_name?: string | null;
  updated_at: string;
  text: string;
  grade?: "observed" | "read" | "reported" | null;
  /** A check of revision 1, run after it: exit 0 shows the grade `checked`. */
  check?: { exit_code: number };
}

/** Writes a version-1 store in WAL mode, as teamwire leaves it, and closes it with no side files. */
export function writeFactsStore(path: string, seeds: Seed[], opts: { applicationId?: number; userVersion?: number } = {}): void {
  mkdirSync(dirname(path), { recursive: true });
  const db = new Database(path, { create: true, readwrite: true });
  db.fileControl(constants.SQLITE_FCNTL_PERSIST_WAL, 0);
  db.run("PRAGMA journal_mode = WAL");
  db.run(readFileSync(SCHEMA_SQL, "utf8"));
  db.run(`PRAGMA application_id = ${opts.applicationId ?? 0x54574654}`);
  db.run(`PRAGMA user_version = ${opts.userVersion ?? 1}`);
  for (const s of seeds) insertSeed(db, s);
  db.close(true);
}

export function insertSeed(db: Database, s: Seed): void {
  const ulid = ulidOf(s.i);
  const kind = s.kind ?? "fact";
  const team = s.scope === "team" || s.team_name ? { name: s.team_name ?? null, ulid: `01KT${String(s.i).padStart(22, "0")}` } : { name: null, ulid: null };
  const purged = s.state === "purged";
  db.run(
    `INSERT INTO entries (ulid, display_id, kind, scope, repo_key, repo_root, team_ulid, team_name, refs, state, created_at, updated_at,
       purged_by_kind, purged_at, purged_reason)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, '[]', ?, ?, ?, ?, ?, ?)`,
    [
      ulid, `f${String(s.i).padStart(3, "0")}`, kind, s.scope, s.scope === "machine" ? null : (s.repo_key ?? null), s.repo_root ?? null,
      team.ulid, team.name, s.state ?? "active", s.updated_at, s.updated_at,
      purged ? "user" : null, purged ? s.updated_at : null, purged ? "private" : null,
    ],
  );
  const grade = kind === "decision" ? null : s.grade === undefined ? "reported" : s.grade;
  const evidence = kind === "decision" ? { decided_by: "user", decided_on: "2026-12-01" } : { source: "a test" };
  db.run(
    "INSERT INTO revisions (entry_ulid, n, text, grade, evidence, author_kind, written_at) VALUES (?, 1, ?, ?, ?, 'user', ?)",
    [ulid, s.text, grade, JSON.stringify(evidence), s.updated_at],
  );
  if (s.check) {
    db.run(
      "INSERT INTO checks (ulid, entry_ulid, n, exit_code, seconds, output, run_by_kind, at) VALUES (?, ?, 1, ?, 1, 'ok', 'user', ?)",
      [`01KC${String(s.i).padStart(22, "0")}`, ulid, s.check.exit_code, s.updated_at],
    );
  }
}
