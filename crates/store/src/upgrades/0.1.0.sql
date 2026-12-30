-- Structure of a database made by zack 0.1.0.
CREATE TABLE folders (
    id               INTEGER PRIMARY KEY,
    account          TEXT NOT NULL,
    path             TEXT NOT NULL,
    role             TEXT NOT NULL,
    cursor           TEXT,
    synced_at        INTEGER,
    history_complete INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account, path)
);
CREATE TABLE messages (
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
    list_checked    INTEGER NOT NULL DEFAULT 0, kind TEXT, invite INTEGER NOT NULL DEFAULT 0,
    UNIQUE (folder_id, remote_id)
);
CREATE TABLE bodies (
    message_id  INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
    raw         BLOB NOT NULL,
    codec       INTEGER NOT NULL DEFAULT 0,
    accessed    INTEGER NOT NULL DEFAULT 0,
    stored_size INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE id_floor (name TEXT PRIMARY KEY, id INTEGER NOT NULL) WITHOUT ROWID;
CREATE VIRTUAL TABLE fts USING fts5 (
    subject, addrs, body,
    content = '', contentless_delete = 1,
    tokenize = 'unicode61 remove_diacritics 2'
);
CREATE TABLE drafts (
    id         INTEGER PRIMARY KEY,
    account    TEXT NOT NULL,
    compose    TEXT NOT NULL,
    status     TEXT NOT NULL,
    origin     TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    error      TEXT,
    send_at    INTEGER
);
CREATE TABLE thread_tags (
    account    TEXT NOT NULL,
    thread_key TEXT NOT NULL,
    tag        TEXT NOT NULL,
    origin     TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (account, thread_key, tag)
);
CREATE TABLE thread_state (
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
CREATE TABLE activity (
    id        INTEGER PRIMARY KEY,
    at        INTEGER NOT NULL,
    actor     TEXT NOT NULL,
    action    TEXT NOT NULL,
    account   TEXT,
    summary   TEXT NOT NULL,
    undo      TEXT,
    undone_at INTEGER
, changeset INTEGER, detail TEXT);
CREATE TABLE senders (
    account         TEXT NOT NULL,
    address         TEXT NOT NULL,
    proposed_at     INTEGER,
    proposal_reason TEXT,
    unsubscribed_at INTEGER,
    method          TEXT,
    PRIMARY KEY (account, address)
);
CREATE TABLE changesets (
    id    INTEGER PRIMARY KEY,
    at    INTEGER NOT NULL,
    actor TEXT NOT NULL,
    title TEXT NOT NULL,
    -- Agents name a run (ZACK_CHANGESET) to group several calls.
    name  TEXT
);
CREATE TABLE changes (
    seq        INTEGER PRIMARY KEY,
    kind       TEXT NOT NULL,
    message    INTEGER NOT NULL,
    folder_id  INTEGER,
    message_id TEXT
);
CREATE TABLE contacts (
    account TEXT NOT NULL,
    email   TEXT NOT NULL,
    PRIMARY KEY (account, email)
) WITHOUT ROWID;
CREATE TABLE view_hooks (
    view TEXT PRIMARY KEY,
    seq  INTEGER NOT NULL
);
CREATE TABLE rule_skip (
    account    TEXT NOT NULL,
    message_id TEXT NOT NULL,
    PRIMARY KEY (account, message_id)
) WITHOUT ROWID;
CREATE TABLE agent_touch (
    account    TEXT NOT NULL,
    thread_key TEXT NOT NULL,
    changeset  INTEGER,
    actor      TEXT NOT NULL,
    at         INTEGER NOT NULL,
    PRIMARY KEY (account, thread_key)
) WITHOUT ROWID;
CREATE INDEX messages_folder_date ON messages (folder_id, date DESC);
CREATE INDEX messages_date ON messages (date DESC);
CREATE INDEX messages_msgid ON messages (message_id);
CREATE INDEX messages_thread ON messages (thread_key);
CREATE INDEX bodies_accessed ON bodies (accessed);
CREATE INDEX thread_tags_tag ON thread_tags (tag);
CREATE INDEX activity_at ON activity (at DESC);
CREATE INDEX activity_changeset ON activity (changeset);
CREATE TRIGGER messages_id_floor AFTER DELETE ON messages BEGIN
    UPDATE id_floor SET id = max(id, old.id) WHERE name = 'messages';
END;
CREATE TRIGGER messages_ad AFTER DELETE ON messages BEGIN
    DELETE FROM fts WHERE rowid = old.id;
END;
CREATE TRIGGER drafts_id_floor AFTER DELETE ON drafts BEGIN
    UPDATE id_floor SET id = max(id, old.id) WHERE name = 'drafts';
END;
CREATE TRIGGER changes_new AFTER INSERT ON messages BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('new', new.id, new.folder_id, new.message_id);
END;
CREATE TRIGGER changes_flags AFTER UPDATE OF flags ON messages WHEN old.flags != new.flags BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('flags', new.id, new.folder_id, new.message_id);
END;
CREATE TRIGGER changes_removed AFTER DELETE ON messages BEGIN
    INSERT INTO changes (kind, message, folder_id, message_id) VALUES ('removed', old.id, old.folder_id, old.message_id);
END;
INSERT INTO id_floor (name, id) VALUES ('messages', 0), ('drafts', 0);
