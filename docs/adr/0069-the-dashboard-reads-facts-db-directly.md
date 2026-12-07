# ADR 0069: The dashboard reads facts.db directly

Status: accepted, 2026-12-07. Changes one rule of the dashboard in `ui/`:
until now its server read teamwire's state only by running the `teamwire`
CLI with `--json`. The fact sheet's design (ADR 0063) still holds.

## Context

The dashboard's Memory page listed facts and decisions by running
`teamwire facts list` in one checkout directory. The user had to type that
directory's absolute path. Without one, the page read in the server's own
directory, which is usually outside any Git checkout, so it showed only
machine entries. To see another repository's entries, the user had to know
and type its path.

`facts list` answers one reader's view: one repository, the machine and
one team, at one commit, with each entry's status worked out against Git.
The page needs other questions answered: which repositories and teams the
store holds, every entry across every repository, a total, and one page at
a time. The CLI has no command for those, and adding several would grow the
CLI for one page.

## Decision

The user made these decisions on 2026-12-07 (fact sheet f107 and f108).

1. **Read facts.db in the Bun server.** The server opens
   `$TEAMWIRE_HOME/facts/facts.db` with `bun:sqlite`, which Bun ships, and
   answers the Memory page's list, search and filter queries from it. No
   `teamwire` command is added. The reader is
   `ui/src/server/facts-reader.ts`, over a generic read-only opener in
   `ui/src/server/store-reader.ts` that a later `team.db` reader could use.
2. **The reader writes nothing of its own.** The reader refuses a store
   whose `application_id` is not `0x54574654` or whose `user_version` is
   above 1, naming the version, as teamwire's own `found` check does. It
   sets `query_only`, which refuses every write statement, and teamwire's
   busy timeout of 5 seconds. It runs each request in one read transaction
   and closes the store before the request answers, so it never holds up
   teamwire's checkpoints. When both side files exist, a writer holds the
   store, and the reader opens it read-only and uses the writer's `-wal` and
   `-shm` files. Otherwise Bun's macOS SQLite cannot open a WAL store
   read-only, because it cannot create the shared-memory file, so the reader
   opens it read-write with `query_only` on and persistent WAL off. Its
   close then removes the side files its read made. teamwire's Rust reader
   reaches the same end with a second short read-write open (WAT-11).
   Two effects follow, and both match teamwire's own reader:
   - When the read-write connection closes last, SQLite checkpoints: it
     copies pages another process already committed from `-wal` into
     facts.db. So a read can change the file's bytes and modified time, with
     no data of the dashboard's own. The data stays correct.
   - When the read-only connection closes last, after the writer, nobody
     removes the writer's side files. They stay until teamwire's next
     read-write open removes them.
   A writer can close between the reader's side-file check and its first
   read. Its close deletes the side files, and the read-only open fails with
   SQLITE_CANTOPEN. The reader then checks the side files again and opens
   once more by the right path. It retries once, never in a loop, and a
   second failure is a refusal.
3. **A repository is a `repo_key`.** The page offers one repository per
   `repo_key`, the repository's shared `.git` folder, whatever checkout
   wrote its entries. Its name is the main checkout's folder name. The
   main checkout is the parent of a `.git` key when both exist, else the
   newest `repo_root` that still exists. A repository with no checkout
   left still shows, marked "checkout not found".
4. **Status stays teamwire's.** Status needs Git and is never stored (ADR
   0063 decision 4), so the reader shows each entry's stored state only.
   After a page loads, the server asks `teamwire facts list` for the status
   of that page's active entries: one call per checkout and scope, in the
   entry's own checkout when it exists, else its repository's main
   checkout, with `--team <name>` for team entries and in the server's
   directory for machine entries. It joins the answers by ULID. An entry
   whose status teamwire cannot give shows its stored state and why. The
   CLI's `--status=` may repeat for this.
5. **Paging by cursor, in creation order.** Entries are listed
   newest-created first, by `ulid`, which never changes. A page starts after
   the last entry of the page before, never at an offset. teamwire moves
   `updated_at` on every revise and state change, so a cursor on it would let
   a revised entry jump above the cursor and never come up (the lead decided
   this on 2026-12-07 after review). With `ulid`, an add or a revise between
   two page loads cannot repeat or skip an entry on the user's screen. Each
   row shows when its entry last changed. The page shows the total for the
   current filters.
6. **What the page shows.** The dashboard is the user's, and the user may
   see every entry (ADR 0063 decision 6), so the reader applies no
   visibility rule. A purged entry shows no text, even if a revision row
   still holds some, and its text is never searched.

## Consequences

- The dashboard depends on facts.db's schema as well as on the CLI's
  `--json`. A teamwire change to `schema_v1.sql`, or a version 2, must
  update `ui/src/server/facts-reader.ts` in the same change. Until then the
  page refuses a newer store with a message, rather than misreading it.
- Search lowers every letter, as `teamwire facts list --grep` does. SQLite's
  `LIKE` folds ASCII letters only, so the reader matches the newest text in
  TypeScript and passes the matching entries to SQL as one bound JSON array.
  Each search reads every entry's newest text, which is cheap at the size
  a fact sheet reaches.
- The dashboard still writes no fact. Accepting, rejecting,
  retiring and purging stay in the CLI.
- The history panel still comes from `teamwire facts show`, run in the
  entry's checkout, because only teamwire works out its status.
