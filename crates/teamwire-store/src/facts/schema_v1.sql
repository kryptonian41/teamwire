-- The fact store, $TEAMWIRE_HOME/facts/facts.db, version 1 (ADR 0063).
-- One store for every team. No row is ever deleted: retire and purge
-- change a row's state, and purge empties its text.

CREATE TABLE entries (
    ulid             TEXT    PRIMARY KEY,
    display_id       TEXT    NOT NULL UNIQUE,
    kind             TEXT    NOT NULL CHECK (kind IN ('fact', 'decision')),
    scope            TEXT    NOT NULL CHECK (scope IN ('team', 'repository', 'machine')),
    repo_key         TEXT,
    repo_root        TEXT,
    team_ulid        TEXT,
    team_name        TEXT,
    refs             TEXT    NOT NULL DEFAULT '[]' CHECK (json_valid(refs)),
    state            TEXT    NOT NULL CHECK (state IN
                         ('active', 'proposed', 'retired', 'rejected', 'purged')),
    client_key       TEXT,
    -- The first revision's author, beside the key, so one key is unique per
    -- author (a member per team) without a join.
    key_author_kind  TEXT    CHECK (key_author_kind IN ('user', 'lead', 'member')),
    key_author_role  TEXT,
    key_author_team  TEXT,
    created_at       TEXT    NOT NULL,
    updated_at       TEXT    NOT NULL,
    retired_reason   TEXT,
    replaced_by      TEXT,
    purged_by_kind   TEXT    CHECK (purged_by_kind IN ('user', 'lead', 'member')),
    purged_by_role   TEXT,
    purged_at        TEXT,
    purged_reason    TEXT,
    CHECK (scope != 'team' OR team_ulid IS NOT NULL),
    CHECK (scope != 'machine' OR repo_key IS NULL)
) STRICT;

CREATE UNIQUE INDEX entries_client_key ON entries (
    client_key, key_author_kind, coalesce(key_author_role, ''), coalesce(key_author_team, '')
) WHERE client_key IS NOT NULL;

CREATE TABLE revisions (
    entry_ulid        TEXT    NOT NULL REFERENCES entries (ulid),
    n                 INTEGER NOT NULL CHECK (n >= 1),
    text              TEXT    NOT NULL,
    grade             TEXT    CHECK (grade IN ('observed', 'read', 'reported')),
    evidence          TEXT    NOT NULL DEFAULT '{}' CHECK (json_valid(evidence)),
    recheck           TEXT,
    author_kind       TEXT    NOT NULL CHECK (author_kind IN ('user', 'lead', 'member')),
    author_role       TEXT,
    author_team_ulid  TEXT,
    author_generation INTEGER CHECK (author_generation >= 0),
    written_at        TEXT    NOT NULL,
    PRIMARY KEY (entry_ulid, n),
    CHECK ((author_kind = 'member') = (author_role IS NOT NULL))
) STRICT;

CREATE TABLE anchors (
    entry_ulid TEXT NOT NULL,
    n          INTEGER NOT NULL,
    path       TEXT NOT NULL,
    blob       TEXT NOT NULL,
    commit_sha TEXT NOT NULL,
    PRIMARY KEY (entry_ulid, n, path),
    FOREIGN KEY (entry_ulid, n) REFERENCES revisions (entry_ulid, n)
) STRICT;

CREATE TABLE checks (
    ulid             TEXT    PRIMARY KEY,
    entry_ulid       TEXT    NOT NULL REFERENCES entries (ulid),
    n                INTEGER NOT NULL,
    commit_sha       TEXT,
    exit_code        INTEGER NOT NULL,
    seconds          INTEGER NOT NULL CHECK (seconds >= 0),
    output           TEXT    NOT NULL,
    anchor_blobs     TEXT    NOT NULL DEFAULT '{}' CHECK (json_valid(anchor_blobs)),
    run_by_kind      TEXT    NOT NULL CHECK (run_by_kind IN ('user', 'lead', 'member')),
    run_by_role      TEXT,
    run_by_team_ulid TEXT,
    at               TEXT    NOT NULL,
    FOREIGN KEY (entry_ulid, n) REFERENCES revisions (entry_ulid, n),
    CHECK ((run_by_kind = 'member') = (run_by_role IS NOT NULL))
) STRICT;

CREATE INDEX checks_entry ON checks (entry_ulid, at);

CREATE TABLE counters (
    name  TEXT    PRIMARY KEY,
    value INTEGER NOT NULL CHECK (value >= 0)
) STRICT;

CREATE TABLE events (
    seq            INTEGER PRIMARY KEY AUTOINCREMENT,
    ulid           TEXT    NOT NULL UNIQUE,
    time           TEXT    NOT NULL,
    type           TEXT    NOT NULL CHECK (type IN (
        'entry.added', 'entry.revised', 'entry.retired', 'entry.accepted',
        'entry.rejected', 'entry.purged', 'entry.checked', 'entry.refused')),
    role           TEXT,
    subject        TEXT,
    data           TEXT    NOT NULL DEFAULT '{}' CHECK (json_valid(data)),
    writer_version TEXT    NOT NULL
) STRICT;
