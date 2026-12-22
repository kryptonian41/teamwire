-- teamwire schema version 15: asks, the lead's questions for the human user
-- (ADR 0070). It adds the table `asks` and three event types: `ask.opened`,
-- `ask.answered` and `ask.withdrawn`.
--
-- An open ask has no answer. An answered one has the user's words, who
-- brought them and when. A withdrawn one holds the reason in `answer`. The
-- CHECK keeps those three shapes apart.
--
-- The `events.type` CHECK is a closed list, so the table is rebuilt exactly
-- as version 14 rebuilt it; the reasons for each statement are in `v14.sql`.
-- The step only goes forward: a database at version 15 cannot be opened by
-- an older binary.

CREATE TABLE asks (
    ulid           TEXT PRIMARY KEY,
    display_id     TEXT NOT NULL UNIQUE,
    text           TEXT NOT NULL,
    recommend      TEXT NOT NULL,
    blocks         TEXT NOT NULL,
    link           TEXT,
    asked_at       TEXT NOT NULL,
    state          TEXT NOT NULL CHECK (state IN ('open', 'answered', 'withdrawn')),
    answer         TEXT,
    closed_at      TEXT,
    answered_by    TEXT CHECK (answered_by IN ('user', 'lead', 'manager')),
    answer_session TEXT,
    CHECK ((state = 'open') = (answer IS NULL)),
    CHECK ((state = 'open') = (closed_at IS NULL)),
    CHECK ((state = 'answered') = (answered_by IS NOT NULL))
) STRICT;

CREATE INDEX asks_state ON asks (state);

ALTER TABLE events RENAME TO events_old;

CREATE TABLE events (
    seq            INTEGER PRIMARY KEY AUTOINCREMENT,
    ulid           TEXT    NOT NULL UNIQUE,
    time           TEXT    NOT NULL,
    type           TEXT    NOT NULL CHECK (type IN (
        'team.created', 'team.closing', 'team.closed', 'team.lead_adopted',
        'team.refs_added', 'team.restored',
        'member.creating', 'member.started', 'member.failed', 'member.refused',
        'member.replaced',
        'member.removed', 'member.reprompted', 'member.woken', 'member.handoff',
        'member.worktree_readded',
        'member.completed',
        'member.completion_refused', 'member.held',
        'dialog.opened', 'dialog.answered', 'dialog.closed',
        'ask.opened', 'ask.answered', 'ask.withdrawn',
        'message.sent', 'message.refused',
        'delivery.handed_off', 'delivery.unconfirmed', 'delivery.undelivered',
        'delivery.acked', 'delivery.reminded', 'delivery.resent',
        'delivery.reentered', 'delivery.recipient_stopped',
        'result.delivering', 'result.delivered', 'result.undelivered', 'result.unconfirmed',
        'watch.started', 'watch.line', 'watch.stopped',
        'verify.recorded', 'verify.waived',
        'close.step', 'close.refused',
        'store.error')),
    role           TEXT,
    subject        TEXT,
    data           TEXT    NOT NULL DEFAULT '{}' CHECK (json_valid(data)),
    writer_version TEXT    NOT NULL
) STRICT;

INSERT INTO events (seq, ulid, time, type, role, subject, data, writer_version)
    SELECT seq, ulid, time, type, role, subject, data, writer_version FROM events_old;

UPDATE sqlite_sequence
   SET seq = (SELECT seq FROM sqlite_sequence WHERE name = 'events_old')
 WHERE name = 'events'
   AND seq < (SELECT seq FROM sqlite_sequence WHERE name = 'events_old');

DROP TABLE events_old;

CREATE INDEX events_type ON events (type);
