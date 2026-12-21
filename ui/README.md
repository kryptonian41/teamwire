# teamwire-ui

A local web dashboard for [teamwire](..) agent teams, their archives and their fact store.

```bash
bun install --frozen-lockfile
bun run start            # prints http://127.0.0.1:7878/auth?token=...
```

Open the printed URL. The token in it sets a cookie, so the API answers only
your browser. The page shows every team under `$TEAMWIRE_HOME`, refreshed
every 5 seconds, and the archives of closed teams.

## Tables

Every data table on the page works the same way:

- Click a column header to sort by it. Click again to reverse the order, and
  a third time to go back to the original order. Shift-click a second header
  to sort by that column next.
- Type in **Filter rows** above a table to keep only the rows that hold every
  word you typed, in any column.
- Drag the right edge of a header to resize that column. Double-click the
  edge to get the starting width back. With the edge focused, the left and
  right arrow keys resize it too.
- The browser remembers your widths and sort order for each kind of table,
  so a column you widen on one team stays wide on every team. **Reset
  columns** goes back to the starting widths and order.

## Memory

Open **Memory** in the main navigation, even when no team is running.
Initially no checkout is selected. The CLI lists `current` entries using
the server's working directory, shown under **Read directory**. With
`teamwire ui start` that directory is `$TEAMWIRE_HOME`. If it is outside a
Git checkout, the default list can only show machine entries. To include
one repository's facts and stored decisions, enter its absolute checkout
path under **Repository checkout** and choose **Apply filters**. Both the
list and an expanded entry use that directory. This is not a search across
all repositories.

- Search the latest revision's text, or filter by scope, status, grade or
  kind. Choose another status to investigate `suspect` or `contradicted`
  entries, unaccepted proposals, or `old`, `retired`, `rejected` and
  `purged` entries. Status is the CLI's assessment; grade describes the
  evidence. Stored decisions have a decision maker and date, not a grade.
- Enter an **Originating team** to see what that team wrote across all
  scopes *instead of* the usual repository and machine selection. A team's
  **Memory** tab uses that same selection. Its **Decisions** tab is
  different: it shows excerpts from member reports.
- Choose **Apply filters** after editing. Memory refreshes the applied
  filters once a minute or when you choose **Refresh**. It requests all
  matches, not just the CLI's default 30. A partial read shows a warning
  beside any results; oversized or failed reads are errors, not empty lists.
- Expand an entry to read all its available revisions and checks, including
  who wrote it, its evidence, and any paths or reasons behind its status.
  Recheck commands are displayed as text: the dashboard never runs them
  or writes to the fact store, even if team actions are enabled.

In **History**, open a specific archive to see its **Memory snapshot**. It
reads only that archive's `facts.json`, including the history it held at
close. Recorded state is not a present-day status. An archive without the
file says *unavailable*; a valid empty snapshot says it has no entries.
Malformed, unsafe or oversized snapshots (over 1,000,000 bytes) show an
error. None of these cases falls back to another archive or to live Memory.
