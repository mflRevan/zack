-- Changing this file is safe for existing databases when it only adds: new tables, new columns
-- (also in `COLUMNS`, lib.rs), and triggers, which are made anew on every upgrade. A table that
-- changes shape needs a step in `Store::upgrade`; the upgrade tests fail without one.

CREATE TABLE IF NOT EXISTS folders (
    id               INTEGER PRIMARY KEY,
    account          TEXT NOT NULL,
    path             TEXT NOT NULL,
    role             TEXT NOT NULL,
    cursor           TEXT,
    synced_at        INTEGER,
    history_complete INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account, path)
);

-- Metadata for every known message: always local, small, enough to list and search.
CREATE TABLE IF NOT EXISTS messages (
    id              INTEGER PRIMARY KEY,
    folder_id       INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    remote_id       TEXT NOT NULL,
    message_id      TEXT,
    thread_key      TEXT,
    subject         TEXT NOT NULL DEFAULT '',
    from_json       TEXT,
    to_json         TEXT NOT NULL DEFAULT '[]',
    cc_json         TEXT,
    date            INTEGER,
    flags           INTEGER NOT NULL DEFAULT 0,
    size            INTEGER NOT NULL DEFAULT 0,
    has_attachments INTEGER NOT NULL DEFAULT 0,
    preview         TEXT NOT NULL DEFAULT '',
    complete        INTEGER NOT NULL DEFAULT 0,
    -- 1: inside the folder's synced range (checked by snapshots); 0: fetched ad hoc.
    in_window       INTEGER NOT NULL DEFAULT 1,
    -- Mailing list / bulk / auto-submitted, and its List-Unsubscribe header (+ one-click flag).
    bulk            INTEGER NOT NULL DEFAULT 0,
    unsubscribe     TEXT,
    one_click       INTEGER NOT NULL DEFAULT 0,
    -- The list headers above were read (0: indexed before zack kept them; backfilled on sync).
    list_checked    INTEGER NOT NULL DEFAULT 0,
    UNIQUE (folder_id, remote_id)
);

-- Cached full messages (LZ4), evicted least-recently-used beyond the configured budget.
CREATE TABLE IF NOT EXISTS bodies (
    message_id  INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
    raw         BLOB NOT NULL,
    codec       INTEGER NOT NULL DEFAULT 0,
    accessed    INTEGER NOT NULL DEFAULT 0,
    stored_size INTEGER NOT NULL DEFAULT 0
);

-- The highest id ever deleted, per table. SQLite would hand it out again, but agents keep ids,
-- cursors and undo recipes: an id must never come to mean another message or draft.
CREATE TABLE IF NOT EXISTS id_floor (name TEXT PRIMARY KEY, id INTEGER NOT NULL) WITHOUT ROWID;
INSERT OR IGNORE INTO id_floor (name, id) VALUES ('messages', 0), ('drafts', 0);
CREATE TRIGGER IF NOT EXISTS messages_id_floor AFTER DELETE ON messages BEGIN
    UPDATE id_floor SET id = max(id, old.id) WHERE name = 'messages';
END;

CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5 (
    subject, addrs, body,
    content = '', contentless_delete = 1,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
    DELETE FROM fts WHERE rowid = old.id;
END;

CREATE TABLE IF NOT EXISTS drafts (
    id         INTEGER PRIMARY KEY,
    account    TEXT NOT NULL,
    compose    TEXT NOT NULL,
    status     TEXT NOT NULL,
    origin     TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    error      TEXT,
    send_at    INTEGER
);

CREATE TRIGGER IF NOT EXISTS drafts_id_floor AFTER DELETE ON drafts BEGIN
    UPDATE id_floor SET id = max(id, old.id) WHERE name = 'drafts';
END;

-- Local state per conversation (account + thread key, so it survives moves and re-syncs).
CREATE TABLE IF NOT EXISTS thread_tags (
    account    TEXT NOT NULL,
    thread_key TEXT NOT NULL,
    tag        TEXT NOT NULL,
    origin     TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (account, thread_key, tag)
);

CREATE TABLE IF NOT EXISTS thread_state (
    account      TEXT NOT NULL,
    thread_key   TEXT NOT NULL,
    note         TEXT,
    note_origin  TEXT,
    note_at      INTEGER,
    snooze_until INTEGER,
    remind_at    INTEGER,
    done_at      INTEGER,
    PRIMARY KEY (account, thread_key)
);

-- What agents did (and how to take it back).
CREATE TABLE IF NOT EXISTS activity (
    id        INTEGER PRIMARY KEY,
    at        INTEGER NOT NULL,
    actor     TEXT NOT NULL,
    action    TEXT NOT NULL,
    account   TEXT,
    summary   TEXT NOT NULL,
    undo      TEXT,
    undone_at INTEGER
);

-- Per sender: unsubscribe proposals (by agents) and results.
CREATE TABLE IF NOT EXISTS senders (
    account         TEXT NOT NULL,
    address         TEXT NOT NULL,
    proposed_at     INTEGER,
    proposal_reason TEXT,
    unsubscribed_at INTEGER,
    method          TEXT,
    PRIMARY KEY (account, address)
);

-- Groups of agent actions that the user reviews and undoes as one unit (a batch, a triage run).
CREATE TABLE IF NOT EXISTS changesets (
    id    INTEGER PRIMARY KEY,
    at    INTEGER NOT NULL,
    actor TEXT NOT NULL,
    title TEXT NOT NULL,
    -- Agents name a run (ZACK_CHANGESET) to group several calls.
    name  TEXT
);

-- Change feed (`zack changes --since`): what happened to messages, in order.
CREATE TABLE IF NOT EXISTS changes (
    seq        INTEGER PRIMARY KEY,
    kind       TEXT NOT NULL,
    message    INTEGER NOT NULL,
    folder_id  INTEGER,
    message_id TEXT
);
CREATE TRIGGER IF NOT EXISTS changes_new AFTER INSERT ON messages BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('new', new.id, new.folder_id, new.message_id);
END;
CREATE TRIGGER IF NOT EXISTS changes_flags AFTER UPDATE OF flags ON messages WHEN old.flags != new.flags BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('flags', new.id, new.folder_id, new.message_id);
END;
CREATE TRIGGER IF NOT EXISTS changes_removed AFTER DELETE ON messages BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('removed', old.id, old.folder_id, old.message_id);
END;

-- Addresses you have written to (recipients of your sent mail), per account: "known" senders.
CREATE TABLE IF NOT EXISTS contacts (
    account TEXT NOT NULL,
    email   TEXT NOT NULL,
    PRIMARY KEY (account, email)
) WITHOUT ROWID;

-- How far each custom inbox's rule has looked at new mail (a `changes` sequence number).
CREATE TABLE IF NOT EXISTS view_hooks (
    view TEXT PRIMARY KEY,
    seq  INTEGER NOT NULL
);

-- Mail the user moved back after a rule or agent moved it: rules leave it alone from then on.
CREATE TABLE IF NOT EXISTS rule_skip (
    account    TEXT NOT NULL,
    message_id TEXT NOT NULL,
    PRIMARY KEY (account, message_id)
) WITHOUT ROWID;

-- The latest agent or rule action on each conversation (for markers in lists and the reader).
CREATE TABLE IF NOT EXISTS agent_touch (
    account    TEXT NOT NULL,
    thread_key TEXT NOT NULL,
    changeset  INTEGER,
    actor      TEXT NOT NULL,
    at         INTEGER NOT NULL,
    PRIMARY KEY (account, thread_key)
) WITHOUT ROWID;
