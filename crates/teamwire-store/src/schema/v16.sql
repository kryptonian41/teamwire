-- teamwire schema version 16: progress updates, what the lead tells the user
-- about where the work stands (ADR 0072). It adds the table `progress` and
-- nothing else.
--
-- A save adds a row and no row is ever changed, so the newest row is the
-- current state and the older ones are the history. The table is its own
-- record of when each update was saved, so no event type goes with it.
-- The step only goes forward: a database at version 16 cannot be opened by
-- an older binary.

CREATE TABLE progress (
    seq       INTEGER PRIMARY KEY AUTOINCREMENT,
    ulid      TEXT    NOT NULL UNIQUE,
    goal      TEXT    NOT NULL,
    now_text  TEXT    NOT NULL,
    changed   TEXT    NOT NULL,
    next_text TEXT    NOT NULL,
    saved_at  TEXT    NOT NULL
) STRICT;
