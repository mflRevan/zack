//! Local SQLite store. It is a cache, not a mirror: metadata (and a search index) for the
//! synced range of each folder, plus a size-bounded LRU cache of full message bodies.
//! Sync writes into it; every interface reads from it.

mod agentic;
mod drafts;
mod query;

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use zack_core::model::{Flags, FolderRole};
use zack_core::source::{RemoteMessage, SyncBatch};
use zack_core::{Error, Result};

pub use agentic::{
    Activity, Change, Changeset, FollowUp, Sender, TagCount, ThreadRef, ThreadState, clean_tag, sender_of,
};
pub use query::{ListQuery, parse_query};

pub struct Store {
    conn: Connection,
}

/// Location of a stored message, enough to address it at the provider.
#[derive(Debug, Clone)]
pub struct MessageRef {
    pub id: i64,
    pub account: String,
    pub folder_id: i64,
    pub folder: String,
    pub remote_id: String,
    pub complete: bool,
}

#[derive(Debug, Clone)]
pub struct FolderRef {
    pub id: i64,
    pub account: String,
    pub path: String,
    pub role: FolderRole,
    /// Everything older than the synced range has been fetched (or there is nothing older).
    pub history_complete: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ApplyStats {
    pub upserted: usize,
    pub removed: usize,
    pub reset: bool,
}

pub(crate) fn se(e: rusqlite::Error) -> Error {
    Error::store(e.to_string())
}

pub(crate) fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

const CODEC_LZ4: i64 = 1;

const SCHEMA: &str = include_str!("schema.sql");
const INDEXES: &str = include_str!("indexes.sql");

/// Columns that came after their table (older databases get them added).
const COLUMNS: [(&str, &str, &str); 9] = [
    ("messages", "bulk", "INTEGER NOT NULL DEFAULT 0"),
    ("messages", "unsubscribe", "TEXT"),
    ("messages", "one_click", "INTEGER NOT NULL DEFAULT 0"),
    ("messages", "list_checked", "INTEGER NOT NULL DEFAULT 0"),
    ("drafts", "send_at", "INTEGER"),
    ("messages", "kind", "TEXT"),
    ("messages", "invite", "INTEGER NOT NULL DEFAULT 0"),
    ("activity", "changeset", "INTEGER"),
    ("activity", "detail", "TEXT"),
];

/// Identifies this version's schema, made from its text (FNV-1a): any change to it upgrades
/// existing databases without a number someone has to remember to raise.
fn schema_stamp() -> i64 {
    let columns = COLUMNS.iter().flat_map(|(t, c, d)| [t, c, d]).copied();
    let text = [SCHEMA, INDEXES].into_iter().chain(columns);
    let bytes = text.flat_map(str::bytes).filter(|b| *b != b'\r');
    let hash = bytes.fold(0x811c_9dc5_u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    i64::from(hash & 0x7fff_ffff).max(1)
}

fn decode(raw: Vec<u8>, codec: i64) -> Result<Vec<u8>> {
    match codec {
        CODEC_LZ4 => lz4_flex::decompress_size_prepended(&raw).map_err(|e| Error::store(format!("corrupt body: {e}"))),
        _ => Ok(raw), // 0: stored uncompressed by older versions
    }
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::store(e.to_string()))?;
        }
        Self::init(Connection::open(path).map_err(se)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory().map_err(se)?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.busy_timeout(std::time::Duration::from_secs(10)).map_err(se)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON; PRAGMA temp_store = MEMORY;",
        )
        .map_err(se)?;
        let mut store = Self { conn };
        let mut reparse = false;
        if store.stamp()? != schema_stamp() {
            // All or nothing: a failed upgrade leaves the database as it was, for the version
            // that made it or one that can do better.
            store.conn.execute_batch("BEGIN IMMEDIATE").map_err(se)?;
            match store.upgrade() {
                Ok(r) => {
                    store.conn.execute_batch("COMMIT").map_err(se)?;
                    reparse = r;
                }
                Err(e) => {
                    let _ = store.conn.execute_batch("ROLLBACK");
                    return Err(Error::store(format!(
                        "the mail database couldn't be prepared for this version ({}); it was left unchanged",
                        e.message
                    )));
                }
            }
        }
        store.conn.execute_batch("CREATE TEMP TABLE IF NOT EXISTS accounts_me (email TEXT);").map_err(se)?;
        if reparse {
            store.finish_upgrade()?;
        }
        Ok(store)
    }

    /// Which schema the database was last prepared for (0: before stamps, or a new file).
    fn stamp(&self) -> Result<i64> {
        self.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(se)
    }

    /// Bring the database to this version's schema, from any older one, or a newer one (going
    /// back from a development build). Runs in a transaction. Returns true if stored mail has to
    /// be parsed again.
    fn upgrade(&mut self) -> Result<bool> {
        if self.stamp()? == schema_stamp() {
            return Ok(false); // another zack process was faster
        }
        // Triggers are code: always this version's.
        let triggers: Vec<String> = {
            let mut st = self.conn.prepare("SELECT name FROM sqlite_master WHERE type = 'trigger'").map_err(se)?;
            st.query_map([], |r| r.get(0)).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)?
        };
        for t in triggers {
            self.conn.execute_batch(&format!("DROP TRIGGER \"{t}\"")).map_err(se)?;
        }
        // `id_floor` once had a single row for messages only.
        let floor = self.columns("id_floor")?;
        let old_floor: Option<i64> = if !floor.is_empty() && !floor.iter().any(|c| c == "name") {
            let id = self.conn.query_row("SELECT max(id) FROM id_floor", [], |r| r.get(0)).map_err(se)?;
            self.conn.execute_batch("DROP TABLE id_floor").map_err(se)?;
            id
        } else {
            None
        };
        self.conn.execute_batch(SCHEMA).map_err(se)?;
        if let Some(id) = old_floor {
            self.conn.execute("UPDATE id_floor SET id = max(id, ?1) WHERE name = 'messages'", [id]).map_err(se)?;
        }
        let reparse = self.migrate()?;
        self.add_columns()?;
        self.conn.execute_batch(INDEXES).map_err(se)?;
        self.backfill_contacts()?;
        self.backfill_changesets()?;
        self.conn.execute_batch(&format!("PRAGMA user_version = {}", schema_stamp())).map_err(se)?;
        Ok(reparse)
    }

    /// A table's column names (none: no such table).
    fn columns(&self, table: &str) -> Result<Vec<String>> {
        let mut st = self.conn.prepare(&format!("PRAGMA table_info({table})")).map_err(se)?;
        st.query_map([], |r| r.get(1)).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// Fill `contacts` from sent mail indexed before it existed (once: when it is empty).
    fn backfill_contacts(&self) -> Result<()> {
        let empty: bool =
            self.conn.query_row("SELECT NOT EXISTS (SELECT 1 FROM contacts)", [], |r| r.get(0)).map_err(se)?;
        if empty {
            self.conn
                .execute_batch(
                    "INSERT OR IGNORE INTO contacts (account, email)
                     SELECT f.account, lower(json_extract(j.value, '$.email'))
                     FROM messages m JOIN folders f ON f.id = m.folder_id,
                          json_each(m.to_json) j
                     WHERE f.role = 'sent' AND json_extract(j.value, '$.email') IS NOT NULL;",
                )
                .map_err(se)?;
        }
        Ok(())
    }

    /// Columns added later that need no data upgrade (new mail fills them in).
    fn add_columns(&mut self) -> Result<()> {
        for (table, col, def) in COLUMNS {
            if !self.columns(table)?.iter().any(|c| c == col) {
                self.conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {col} {def}")).map_err(se)?;
            }
        }
        Ok(())
    }

    /// Add columns introduced after the first release. Returns true if the data needs the
    /// one-time upgrade (re-parse, drop stored headers, compress bodies).
    fn migrate(&mut self) -> Result<bool> {
        if self.columns("messages")?.iter().any(|c| c == "thread_key") {
            return Ok(false);
        }
        self.conn
            .execute_batch(
                "ALTER TABLE messages ADD COLUMN thread_key TEXT;
                 ALTER TABLE messages ADD COLUMN cc_json TEXT;
                 ALTER TABLE messages ADD COLUMN in_window INTEGER NOT NULL DEFAULT 1;
                 ALTER TABLE folders ADD COLUMN history_complete INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE bodies ADD COLUMN codec INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE bodies ADD COLUMN accessed INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE bodies ADD COLUMN stored_size INTEGER NOT NULL DEFAULT 0;",
            )
            .map_err(se)?;
        Ok(true)
    }

    fn finish_upgrade(&mut self) -> Result<()> {
        // Re-parse with the stored headers while we still have them (threading, cc), then keep
        // only full bodies, compressed.
        self.reindex(|_, _| {})?;
        self.conn
            .execute_batch(
                "DELETE FROM bodies WHERE message_id IN (SELECT id FROM messages WHERE complete = 0);
                 VACUUM;",
            )
            .map_err(se)
    }

    // ---------------------------------------------------------------- folders

    pub fn upsert_folder(&self, account: &str, path: &str, role: FolderRole) -> Result<i64> {
        self.conn
            .query_row(
                "INSERT INTO folders (account, path, role) VALUES (?1, ?2, ?3)
                 ON CONFLICT (account, path) DO UPDATE SET role = excluded.role
                 RETURNING id",
                params![account, path, role.as_str()],
                |r| r.get(0),
            )
            .map_err(se)
    }

    /// Drop folders of `account` that no longer exist remotely.
    pub fn retain_folders(&self, account: &str, keep: &[String]) -> Result<usize> {
        let existing = self.folder_refs(Some(account))?;
        let mut n = 0;
        for f in existing.into_iter().filter(|f| !keep.contains(&f.path)) {
            n += self.conn.execute("DELETE FROM folders WHERE id = ?1", [f.id]).map_err(se)?;
        }
        Ok(n)
    }

    pub fn folder_refs(&self, account: Option<&str>) -> Result<Vec<FolderRef>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT id, account, path, role, history_complete FROM folders
                 WHERE ?1 IS NULL OR account = ?1 ORDER BY account, path",
            )
            .map_err(se)?;
        st.query_map([account], |r| {
            Ok(FolderRef {
                id: r.get(0)?,
                account: r.get(1)?,
                path: r.get(2)?,
                role: FolderRole::parse(&r.get::<_, String>(3)?).unwrap_or_default(),
                history_complete: r.get(4)?,
            })
        })
        .map_err(se)?
        .collect::<rusqlite::Result<_>>()
        .map_err(se)
    }

    /// Resolve a folder by exact path or by role name (`inbox`, `sent`, ...).
    pub fn find_folder(&self, account: &str, path_or_role: &str) -> Result<Option<FolderRef>> {
        let all = self.folder_refs(Some(account))?;
        if let Some(f) = all.iter().find(|f| f.path == path_or_role) {
            return Ok(Some(f.clone()));
        }
        if let Some(f) = all.iter().find(|f| f.path.eq_ignore_ascii_case(path_or_role)) {
            return Ok(Some(f.clone()));
        }
        let role = FolderRole::parse(path_or_role);
        if let Some(f) = role.and_then(|r| all.iter().find(|f| f.role == r)) {
            return Ok(Some(f.clone()));
        }
        // Gmail archives into All Mail; its non-duplicate messages are the archive.
        Ok((role == Some(FolderRole::Archive)).then(|| all.into_iter().find(|f| f.role == FolderRole::All)).flatten())
    }

    pub fn folder_cursor(&self, folder_id: i64) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT cursor FROM folders WHERE id = ?1", [folder_id], |r| r.get(0))
            .optional()
            .map_err(se)
            .map(Option::flatten)
    }

    pub fn set_folder_cursor(&self, folder_id: i64, cursor: &str) -> Result<()> {
        self.conn
            .execute("UPDATE folders SET cursor = ?2, synced_at = ?3 WHERE id = ?1", params![folder_id, cursor, now()])
            .map_err(se)?;
        Ok(())
    }

    pub fn set_history_complete(&self, folder_id: i64, done: bool) -> Result<()> {
        self.conn
            .execute("UPDATE folders SET history_complete = ?2 WHERE id = ?1", params![folder_id, done])
            .map_err(se)?;
        Ok(())
    }

    /// Messages stored for a folder.
    pub fn folder_count(&self, folder_id: i64) -> Result<usize> {
        let n: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM messages WHERE folder_id = ?1", [folder_id], |r| r.get(0))
            .map_err(se)?;
        Ok(n as usize)
    }

    // ---------------------------------------------------------------- sync

    /// Apply one batch from a source to a folder, atomically.
    pub fn apply(&mut self, folder_id: i64, batch: SyncBatch) -> Result<ApplyStats> {
        let tx = self.conn.transaction().map_err(se)?;
        let mut stats = ApplyStats::default();
        match batch {
            SyncBatch::Reset => {
                stats.removed = tx.execute("DELETE FROM messages WHERE folder_id = ?1", [folder_id]).map_err(se)?;
                tx.execute("UPDATE folders SET cursor = NULL, history_complete = 0 WHERE id = ?1", [folder_id])
                    .map_err(se)?;
                stats.reset = true;
            }
            SyncBatch::Upsert(msgs) | SyncBatch::Extra(msgs) if msgs.is_empty() => {}
            SyncBatch::Upsert(msgs) => {
                for m in &msgs {
                    upsert_message(&tx, folder_id, m, true)?;
                }
                stats.upserted = msgs.len();
            }
            SyncBatch::Extra(msgs) => {
                for m in &msgs {
                    upsert_message(&tx, folder_id, m, false)?;
                }
                stats.upserted = msgs.len();
            }
            SyncBatch::Snapshot(state) => {
                tx.execute_batch(
                    "CREATE TEMP TABLE IF NOT EXISTS snap (remote_id TEXT PRIMARY KEY, flags INTEGER);
                     DELETE FROM snap;",
                )
                .map_err(se)?;
                {
                    let mut ins = tx.prepare_cached("INSERT OR REPLACE INTO snap VALUES (?1, ?2)").map_err(se)?;
                    for (rid, flags) in &state {
                        ins.execute(params![rid, flags.0]).map_err(se)?;
                    }
                }
                tx.execute(
                    "UPDATE messages SET flags = snap.flags FROM snap
                     WHERE messages.folder_id = ?1 AND messages.remote_id = snap.remote_id
                       AND messages.flags != snap.flags",
                    [folder_id],
                )
                .map_err(se)?;
                stats.removed = tx
                    .execute(
                        "DELETE FROM messages WHERE folder_id = ?1 AND in_window = 1
                         AND remote_id NOT IN (SELECT remote_id FROM snap)",
                        [folder_id],
                    )
                    .map_err(se)?;
            }
        }
        tx.commit().map_err(se)?;
        Ok(stats)
    }

    /// Store the complete raw message for an existing row (on-demand body fetch).
    pub fn complete_message(&mut self, id: i64, raw: &[u8]) -> Result<()> {
        let r = self.message_ref(id)?.ok_or_else(|| Error::not_found(format!("message {id}")))?;
        let flags: u8 =
            self.conn.query_row("SELECT flags FROM messages WHERE id = ?1", [id], |r| r.get(0)).map_err(se)?;
        let tx = self.conn.transaction().map_err(se)?;
        upsert_message(
            &tx,
            r.folder_id,
            &RemoteMessage {
                remote_id: r.remote_id,
                flags: Flags(flags),
                received: None,
                size: raw.len() as u32,
                raw: raw.to_vec(),
                complete: true,
            },
            false,
        )?;
        tx.commit().map_err(se)
    }

    /// Re-parse every message whose full body is cached and refresh its summary fields and
    /// search index. Run after parser improvements. Returns the number processed.
    pub fn reindex(&mut self, mut progress: impl FnMut(usize, usize)) -> Result<usize> {
        // (local id, folder id, the message as stored; raw is loaded per chunk)
        let rows: Vec<(i64, i64, RemoteMessage)> = {
            let mut st = self
                .conn
                .prepare(
                    "SELECT m.id, m.folder_id, m.remote_id, m.flags, m.size, m.complete, m.date
                     FROM messages m JOIN bodies b ON b.message_id = m.id",
                )
                .map_err(se)?;
            st.query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    RemoteMessage {
                        remote_id: r.get(2)?,
                        flags: Flags(r.get(3)?),
                        size: r.get(4)?,
                        complete: r.get(5)?,
                        received: r.get(6)?,
                        raw: vec![],
                    },
                ))
            })
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)?
        };
        let total = rows.len();
        let mut done = 0;
        for chunk in rows.chunks(500) {
            let tx = self.conn.transaction().map_err(se)?;
            for (id, folder_id, stored) in chunk {
                let Some(raw) = raw_in(&tx, *id)? else { continue };
                upsert_message(&tx, *folder_id, &RemoteMessage { raw, ..stored.clone() }, false)?;
            }
            tx.commit().map_err(se)?;
            done += chunk.len();
            progress(done, total);
        }
        self.conn.execute_batch("INSERT INTO fts(fts) VALUES('optimize'); PRAGMA optimize;").map_err(se)?;
        Ok(done)
    }

    /// Evict cached bodies, least recently used first, until they fit in `max_bytes`.
    /// Evicted messages keep their metadata and search entry. Returns how many were evicted.
    pub fn evict(&mut self, max_bytes: u64) -> Result<usize> {
        // Keep the change feed bounded too (agents read it incrementally).
        self.conn
            .execute("DELETE FROM changes WHERE seq <= (SELECT MAX(seq) FROM changes) - 100000", [])
            .map_err(se)?;
        let total: i64 =
            self.conn.query_row("SELECT COALESCE(SUM(stored_size), 0) FROM bodies", [], |r| r.get(0)).map_err(se)?;
        let mut over = total - max_bytes as i64;
        if over <= 0 {
            return Ok(0);
        }
        let victims: Vec<i64> = {
            let mut st =
                self.conn.prepare("SELECT message_id, stored_size FROM bodies ORDER BY accessed ASC").map_err(se)?;
            let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).map_err(se)?;
            let mut v = Vec::new();
            for row in rows {
                let (id, size) = row.map_err(se)?;
                if over <= 0 {
                    break;
                }
                over -= size;
                v.push(id);
            }
            v
        };
        let tx = self.conn.transaction().map_err(se)?;
        for id in &victims {
            tx.execute("DELETE FROM bodies WHERE message_id = ?1", [id]).map_err(se)?;
            tx.execute("UPDATE messages SET complete = 0 WHERE id = ?1", [id]).map_err(se)?;
        }
        tx.commit().map_err(se)?;
        Ok(victims.len())
    }

    /// Cache statistics: (bodies cached, bytes stored, messages indexed).
    pub fn cache_stats(&self) -> Result<(u64, u64, u64)> {
        self.conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM bodies), (SELECT COALESCE(SUM(stored_size),0) FROM bodies),
                        (SELECT COUNT(*) FROM messages)",
                [],
                |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64, r.get::<_, i64>(2)? as u64)),
            )
            .map_err(se)
    }

    // ---------------------------------------------------------------- messages

    pub fn message_ref(&self, id: i64) -> Result<Option<MessageRef>> {
        self.conn
            .query_row(
                "SELECT m.id, f.account, f.id, f.path, m.remote_id, m.complete
                 FROM messages m JOIN folders f ON f.id = m.folder_id WHERE m.id = ?1",
                [id],
                |r| {
                    Ok(MessageRef {
                        id: r.get(0)?,
                        account: r.get(1)?,
                        folder_id: r.get(2)?,
                        folder: r.get(3)?,
                        remote_id: r.get(4)?,
                        complete: r.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(se)
    }

    /// Local ids for remote ids of a folder (those that exist locally).
    pub fn ids_for(&self, folder_id: i64, remote_ids: &[String]) -> Result<Vec<i64>> {
        let mut st =
            self.conn.prepare_cached("SELECT id FROM messages WHERE folder_id = ?1 AND remote_id = ?2").map_err(se)?;
        let mut out = Vec::new();
        for rid in remote_ids {
            if let Some(id) = st.query_row(params![folder_id, rid], |r| r.get(0)).optional().map_err(se)? {
                out.push(id);
            }
        }
        Ok(out)
    }

    /// The full raw message if cached (marks it recently used).
    pub fn raw(&self, id: i64) -> Result<Option<Vec<u8>>> {
        let raw = raw_in(&self.conn, id)?;
        if raw.is_some() {
            self.conn
                .execute("UPDATE bodies SET accessed = ?2 WHERE message_id = ?1", params![id, now()])
                .map_err(se)?;
        }
        Ok(raw)
    }

    pub fn set_flags(&self, ids: &[i64], flags: Flags, on: bool) -> Result<()> {
        let sql = if on {
            "UPDATE messages SET flags = flags | ?2 WHERE id = ?1"
        } else {
            "UPDATE messages SET flags = flags & ~?2 WHERE id = ?1"
        };
        let tx = self.conn.unchecked_transaction().map_err(se)?;
        {
            let mut st = tx.prepare_cached(sql).map_err(se)?;
            for id in ids {
                st.execute(params![id, flags.0]).map_err(se)?;
            }
        }
        tx.commit().map_err(se)
    }

    pub fn delete_messages(&self, ids: &[i64]) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(se)?;
        {
            let mut st = tx.prepare_cached("DELETE FROM messages WHERE id = ?1").map_err(se)?;
            for id in ids {
                st.execute([id]).map_err(se)?;
            }
        }
        tx.commit().map_err(se)
    }
}

fn raw_in(conn: &Connection, id: i64) -> Result<Option<Vec<u8>>> {
    let row: Option<(Vec<u8>, i64)> = conn
        .query_row("SELECT raw, codec FROM bodies WHERE message_id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(se)?;
    row.map(|(raw, codec)| decode(raw, codec)).transpose()
}

/// Conversation key: the root of the References chain, else what it replies to, else itself.
fn thread_key(p: &zack_mime::Parsed, folder_id: i64, remote_id: &str) -> String {
    p.references
        .first()
        .or(p.in_reply_to.as_ref())
        .or(p.message_id.as_ref())
        .map(|s| s.trim_matches(['<', '>']).to_ascii_lowercase())
        .unwrap_or_else(|| format!("local:{folder_id}:{remote_id}"))
}

fn upsert_message(tx: &Transaction<'_>, folder_id: i64, m: &RemoteMessage, in_window: bool) -> Result<i64> {
    // Never downgrade a cached full body to a summary.
    let existing: Option<(i64, bool)> = tx
        .query_row(
            "SELECT id, complete FROM messages WHERE folder_id = ?1 AND remote_id = ?2",
            params![folder_id, m.remote_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(se)?;
    if let Some((id, true)) = existing
        && !m.complete
    {
        tx.execute(
            "UPDATE messages SET flags = ?2, in_window = max(in_window, ?3) WHERE id = ?1",
            params![id, m.flags.0, in_window],
        )
        .map_err(se)?;
        return Ok(id);
    }

    let p = zack_mime::parse(&m.raw);
    let from_json = p.from.as_ref().map(|a| serde_json::to_string(a).unwrap_or_default());
    let to_json = serde_json::to_string(&p.to).unwrap_or_else(|_| "[]".into());
    let cc_json = (!p.cc.is_empty()).then(|| serde_json::to_string(&p.cc).unwrap_or_default());
    let date = p.date.or(m.received);
    let id: i64 = tx
        .query_row(
            "INSERT INTO messages (id, folder_id, remote_id, message_id, thread_key, subject, from_json, to_json,
                                   cc_json, date, flags, size, has_attachments, preview, complete, in_window,
                                   bulk, unsubscribe, one_click, list_checked, kind, invite)
             VALUES (1 + max((SELECT COALESCE(MAX(id), 0) FROM messages), (SELECT id FROM id_floor WHERE name = 'messages')), ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, 1, ?19, ?20)
             ON CONFLICT (folder_id, remote_id) DO UPDATE SET
                message_id = excluded.message_id, thread_key = excluded.thread_key,
                subject = excluded.subject, from_json = excluded.from_json, to_json = excluded.to_json,
                cc_json = excluded.cc_json, date = excluded.date, flags = excluded.flags,
                size = excluded.size,
                has_attachments = CASE WHEN excluded.complete THEN excluded.has_attachments
                                       ELSE max(messages.has_attachments, excluded.has_attachments) END,
                preview = CASE WHEN excluded.preview != '' THEN excluded.preview ELSE messages.preview END,
                complete = excluded.complete,
                in_window = max(messages.in_window, excluded.in_window),
                bulk = excluded.bulk,
                unsubscribe = COALESCE(excluded.unsubscribe, messages.unsubscribe),
                one_click = max(messages.one_click, excluded.one_click),
                list_checked = 1, kind = excluded.kind, invite = max(messages.invite, excluded.invite)
             RETURNING id",
            params![
                folder_id,
                m.remote_id,
                p.message_id,
                thread_key(&p, folder_id, &m.remote_id),
                p.subject,
                from_json,
                to_json,
                cc_json,
                date,
                m.flags.0,
                m.size,
                !p.attachments.is_empty(),
                p.preview(200),
                m.complete,
                in_window,
                p.bulk,
                p.list_unsubscribe,
                p.one_click,
                p.kind(),
                p.invite,
            ],
            |r| r.get(0),
        )
        .map_err(se)?;

    if m.complete {
        let packed = lz4_flex::compress_prepend_size(&m.raw);
        tx.execute(
            "INSERT INTO bodies (message_id, raw, codec, accessed, stored_size) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (message_id) DO UPDATE SET raw = excluded.raw, codec = excluded.codec,
                accessed = excluded.accessed, stored_size = excluded.stored_size",
            params![id, packed, CODEC_LZ4, now(), packed.len() as i64],
        )
        .map_err(se)?;
    }

    // Recipients of your sent mail are people you know.
    let sent: bool = tx
        .prepare_cached("SELECT role = 'sent' FROM folders WHERE id = ?1")
        .and_then(|mut st| st.query_row([folder_id], |r| r.get(0)))
        .map_err(se)?;
    if sent {
        let mut ins = tx
            .prepare_cached(
                "INSERT OR IGNORE INTO contacts (account, email)
                 SELECT account, lower(?2) FROM folders WHERE id = ?1",
            )
            .map_err(se)?;
        for a in p.to.iter().chain(&p.cc) {
            ins.execute(params![folder_id, a.email]).map_err(se)?;
        }
    }

    let addrs = p.from.iter().chain(&p.to).chain(&p.cc).map(|a| a.to_string()).collect::<Vec<_>>().join(" ");
    tx.execute("DELETE FROM fts WHERE rowid = ?1", [id]).map_err(se)?;
    tx.execute(
        "INSERT INTO fts (rowid, subject, addrs, body) VALUES (?1, ?2, ?3, ?4)",
        params![id, p.subject, addrs, p.text],
    )
    .map_err(se)?;
    Ok(id)
}

#[cfg(test)]
mod tests;
