//! A simulated mail server for development and benchmarks: mailboxes, folders and messages in
//! one local SQLite file, with IMAP-like semantics (UIDs per folder, UIDVALIDITY, flags, folder
//! roles). Several zack processes can use the same file at once. An optional round-trip delay
//! makes it behave like a remote server for latency measurements.
//!
//! [`SimSource`] and [`SimTransport`] implement zack's connector traits; sending delivers to
//! the recipients' simulated inboxes when they exist (so threads across accounts work).

mod seed;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use zack_core::model::{Flags, FolderRole};
use zack_core::source::{MailSource, MailTransport, RemoteFolder, RemoteMessage, Sink, SyncBatch, SyncOptions};
use zack_core::{Error, Result};

pub use seed::{Persona, SeedOptions, SeedReport, deliver_random, seed};

/// Bytes of body kept in previews (like an IMAP partial fetch).
const PREVIEW_BYTES: usize = 2048;

fn se(e: rusqlite::Error) -> Error {
    Error::store(format!("sim: {e}"))
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// The standard folders every simulated mailbox gets.
pub const FOLDERS: [(&str, FolderRole); 6] = [
    ("INBOX", FolderRole::Inbox),
    ("Sent", FolderRole::Sent),
    ("Drafts", FolderRole::Drafts),
    ("Archive", FolderRole::Archive),
    ("Junk", FolderRole::Junk),
    ("Trash", FolderRole::Trash),
];

/// Direct access to a simulation file (creating mailboxes, delivering mail).
pub struct SimServer {
    conn: Connection,
}

impl SimServer {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::store(e.to_string()))?;
        }
        let conn = Connection::open(path).map_err(se)?;
        conn.busy_timeout(Duration::from_secs(10)).map_err(se)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS folders (
                 address     TEXT NOT NULL,
                 path        TEXT NOT NULL,
                 role        TEXT NOT NULL,
                 uidvalidity INTEGER NOT NULL,
                 next_uid    INTEGER NOT NULL DEFAULT 1,
                 version     INTEGER NOT NULL DEFAULT 0,
                 PRIMARY KEY (address, path)
             );
             CREATE TABLE IF NOT EXISTS messages (
                 address  TEXT NOT NULL,
                 path     TEXT NOT NULL,
                 uid      INTEGER NOT NULL,
                 flags    INTEGER NOT NULL DEFAULT 0,
                 received INTEGER NOT NULL,
                 raw      BLOB NOT NULL,
                 PRIMARY KEY (address, path, uid)
             );
             -- Mail sent to addresses outside the simulation.
             CREATE TABLE IF NOT EXISTS outbound (
                 id INTEGER PRIMARY KEY, at INTEGER NOT NULL, sender TEXT NOT NULL,
                 rcpt TEXT NOT NULL, raw BLOB NOT NULL
             );",
        )
        .map_err(se)?;
        Ok(Self { conn })
    }

    /// Create a mailbox with the standard folders (no-op when it exists).
    pub fn create_mailbox(&self, address: &str) -> Result<()> {
        let address = address.to_ascii_lowercase();
        for (path, role) in FOLDERS {
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO folders (address, path, role, uidvalidity) VALUES (?1, ?2, ?3, ?4)",
                    params![address, path, role.as_str(), now() % 1_000_000 + 1],
                )
                .map_err(se)?;
        }
        Ok(())
    }

    pub fn has_mailbox(&self, address: &str) -> Result<bool> {
        self.conn
            .query_row("SELECT 1 FROM folders WHERE address = ?1 LIMIT 1", [address.to_ascii_lowercase()], |_| Ok(()))
            .optional()
            .map(|r| r.is_some())
            .map_err(se)
    }

    /// Store a message in a folder; returns its UID.
    pub fn append(&self, address: &str, path: &str, raw: &[u8], flags: Flags, received: i64) -> Result<u32> {
        append_in(&self.conn, &address.to_ascii_lowercase(), path, raw, flags, received)
    }

    /// Deliver to every recipient that has a simulated mailbox (into its INBOX); others are
    /// recorded as outbound. Returns how many local deliveries were made.
    pub fn deliver(&self, sender: &str, rcpt: &[String], raw: &[u8], received: i64) -> Result<usize> {
        let mut n = 0;
        for r in rcpt {
            if self.has_mailbox(r)? {
                self.append(r, "INBOX", raw, Flags::default(), received)?;
                n += 1;
            } else {
                self.conn
                    .execute(
                        "INSERT INTO outbound (at, sender, rcpt, raw) VALUES (?1, ?2, ?3, ?4)",
                        params![received, sender, r, raw],
                    )
                    .map_err(se)?;
            }
        }
        Ok(n)
    }

    /// Mailboxes in the simulation.
    pub fn mailboxes(&self) -> Result<Vec<String>> {
        let mut st = self.conn.prepare("SELECT DISTINCT address FROM folders ORDER BY address").map_err(se)?;
        st.query_map([], |r| r.get(0)).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// Messages per mailbox and folder: (address, path, count).
    pub fn counts(&self) -> Result<Vec<(String, String, i64)>> {
        let mut st = self
            .conn
            .prepare(
                "SELECT f.address, f.path, COUNT(m.uid) FROM folders f
                 LEFT JOIN messages m ON m.address = f.address AND m.path = f.path
                 GROUP BY f.address, f.path ORDER BY f.address, f.path",
            )
            .map_err(se)?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)
    }
}

fn append_in(conn: &Connection, address: &str, path: &str, raw: &[u8], flags: Flags, received: i64) -> Result<u32> {
    let uid: u32 = conn
        .query_row(
            "UPDATE folders SET next_uid = next_uid + 1, version = version + 1
             WHERE address = ?1 AND path = ?2 RETURNING next_uid - 1",
            params![address, path],
            |r| r.get(0),
        )
        .optional()
        .map_err(se)?
        .ok_or_else(|| Error::not_found(format!("sim: no folder {path:?} for {address}")))?;
    conn.execute(
        "INSERT INTO messages (address, path, uid, flags, received, raw) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![address, path, uid, flags.0, received, raw],
    )
    .map_err(se)?;
    Ok(uid)
}

/// Sync position, as in IMAP: the folder's identity and the UID range known locally.
#[derive(Debug, Serialize, Deserialize)]
struct Cursor {
    uidvalidity: i64,
    last_uid: u32,
    oldest_uid: u32,
}

/// A "logged-in session" on the simulated server for one mailbox.
pub struct SimSource {
    // A mutex makes the session Sync, so futures holding `&self` across awaits are Send.
    conn: std::sync::Mutex<Connection>,
    address: String,
    latency: Duration,
}

impl SimSource {
    /// Connect as `address`. Costs three round trips, like TCP + TLS + login.
    pub async fn connect(path: &Path, address: &str, latency_ms: u32) -> Result<Self> {
        let server = SimServer::open(path)?;
        let address = address.to_ascii_lowercase();
        if !server.has_mailbox(&address)? {
            return Err(Error::auth(format!("sim: no mailbox {address} in {}", path.display())));
        }
        let s = Self {
            conn: std::sync::Mutex::new(server.conn),
            address,
            latency: Duration::from_millis(latency_ms.into()),
        };
        for _ in 0..3 {
            s.rtt().await;
        }
        Ok(s)
    }

    fn db(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// One simulated network round trip.
    async fn rtt(&self) {
        if !self.latency.is_zero() {
            tokio::time::sleep(self.latency).await;
        }
    }

    fn uidvalidity(&self, path: &str) -> Result<i64> {
        self.db()
            .query_row(
                "SELECT uidvalidity FROM folders WHERE address = ?1 AND path = ?2",
                params![self.address, path],
                |r| r.get(0),
            )
            .optional()
            .map_err(se)?
            .ok_or_else(|| Error::not_found(format!("no folder {path:?}")))
    }

    fn version(&self, path: &str) -> Result<i64> {
        self.db()
            .query_row(
                "SELECT version FROM folders WHERE address = ?1 AND path = ?2",
                params![self.address, path],
                |r| r.get(0),
            )
            .map_err(se)
    }

    fn uids(&self, path: &str, lo: u32, hi: u32) -> Result<Vec<(u32, Flags)>> {
        let db = self.db();
        let mut st = db
            .prepare_cached(
                "SELECT uid, flags FROM messages WHERE address = ?1 AND path = ?2 AND uid BETWEEN ?3 AND ?4 ORDER BY uid",
            )
            .map_err(se)?;
        st.query_map(params![self.address, path, lo, hi], |r| Ok((r.get(0)?, Flags(r.get(1)?))))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)
    }

    fn fetch(&self, path: &str, uids: &[u32], full: bool) -> Result<Vec<RemoteMessage>> {
        let db = self.db();
        let mut st = db
            .prepare_cached("SELECT flags, received, raw FROM messages WHERE address = ?1 AND path = ?2 AND uid = ?3")
            .map_err(se)?;
        let mut out = Vec::with_capacity(uids.len());
        for uid in uids {
            let row: Option<(u8, i64, Vec<u8>)> = st
                .query_row(params![self.address, path, uid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()
                .map_err(se)?;
            let Some((flags, received, raw)) = row else { continue };
            let size = raw.len() as u32;
            let raw = if full { raw } else { preview_of(&raw) };
            out.push(RemoteMessage {
                remote_id: uid.to_string(),
                flags: Flags(flags),
                received: Some(received),
                size,
                raw,
                complete: full,
            });
        }
        Ok(out)
    }

    fn touch(&self, path: &str) -> Result<()> {
        self.db()
            .execute(
                "UPDATE folders SET version = version + 1 WHERE address = ?1 AND path = ?2",
                params![self.address, path],
            )
            .map_err(se)?;
        Ok(())
    }

    /// Wait until `folder` changes or `timeout` passes (like IMAP IDLE). Returns whether it changed.
    pub async fn idle(self, folder: &str, timeout: Duration) -> Result<(Self, bool)> {
        let start = self.version(folder)?;
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            if self.version(folder)? != start {
                return Ok((self, true));
            }
            if tokio::time::Instant::now() >= deadline {
                return Ok((self, false));
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }
}

/// Header block plus the first part of the body.
fn preview_of(raw: &[u8]) -> Vec<u8> {
    let end = raw.windows(4).position(|w| w == b"\r\n\r\n").map_or(raw.len(), |p| p + 4);
    raw[..(end + PREVIEW_BYTES).min(raw.len())].to_vec()
}

fn header_block(raw: &[u8]) -> Vec<u8> {
    let end = raw.windows(4).position(|w| w == b"\r\n\r\n").map_or(raw.len(), |p| p + 4);
    raw[..end].to_vec()
}

fn parse_uids(ids: &[String]) -> Result<Vec<u32>> {
    ids.iter().map(|s| s.parse().map_err(|_| Error::protocol(format!("sim: not a uid: {s}")))).collect()
}

impl MailSource for SimSource {
    async fn list_folders(&mut self) -> Result<Vec<RemoteFolder>> {
        self.rtt().await;
        let db = self.db();
        let mut st =
            db.prepare_cached("SELECT path, role FROM folders WHERE address = ?1 ORDER BY path").map_err(se)?;
        st.query_map([&self.address], |r| {
            Ok(RemoteFolder {
                path: r.get(0)?,
                role: FolderRole::parse(&r.get::<_, String>(1)?).unwrap_or_default(),
                selectable: true,
            })
        })
        .map_err(se)?
        .collect::<rusqlite::Result<_>>()
        .map_err(se)
    }

    async fn sync_folder(
        &mut self,
        folder: &str,
        cursor: Option<&str>,
        opts: &SyncOptions,
        sink: &mut Sink<'_>,
    ) -> Result<String> {
        self.rtt().await; // SELECT
        let uidvalidity = self.uidvalidity(folder)?;
        let prev = cursor.and_then(|c| serde_json::from_str::<Cursor>(c).ok());
        let mut cur = match prev {
            Some(c) if c.uidvalidity == uidvalidity => c,
            Some(_) => {
                sink(SyncBatch::Reset)?;
                Cursor { uidvalidity, last_uid: 0, oldest_uid: 0 }
            }
            None => Cursor { uidvalidity, last_uid: 0, oldest_uid: 0 },
        };
        let all = self.uids(folder, 1, u32::MAX)?;
        let new: Vec<u32> = if cur.last_uid > 0 {
            self.rtt().await; // UID FETCH 1:* (FLAGS)
            sink(SyncBatch::Snapshot(
                all.iter()
                    .filter(|(u, _)| *u >= cur.oldest_uid && *u <= cur.last_uid)
                    .map(|(u, f)| (u.to_string(), *f))
                    .collect(),
            ))?;
            all.iter().map(|(u, _)| *u).filter(|u| *u > cur.last_uid).collect()
        } else {
            self.rtt().await; // UID SEARCH ALL
            let uids: Vec<u32> = all.iter().map(|(u, _)| *u).collect();
            uids[uids.len().saturating_sub(opts.window.max(1))..].to_vec()
        };
        let split = new.len().saturating_sub(opts.body_window);
        let (older, newest) = new.split_at(split);
        let batch = opts.batch_size.max(1);
        for chunk in newest.rchunks(batch) {
            self.rtt().await;
            sink(SyncBatch::Upsert(self.fetch(folder, chunk, true)?))?;
        }
        for chunk in older.rchunks(batch) {
            self.rtt().await;
            sink(SyncBatch::Upsert(self.fetch(folder, chunk, false)?))?;
        }
        if let (Some(lo), Some(hi)) = (new.first(), new.last()) {
            cur.last_uid = cur.last_uid.max(*hi);
            if cur.oldest_uid == 0 {
                cur.oldest_uid = *lo;
            }
        }
        if cur.oldest_uid == 0 {
            cur.oldest_uid = 1;
        }
        Ok(serde_json::to_string(&cur).expect("cursor serializes"))
    }

    async fn fetch_older(
        &mut self,
        folder: &str,
        cursor: &str,
        count: usize,
        sink: &mut Sink<'_>,
    ) -> Result<(String, usize)> {
        let mut cur: Cursor =
            serde_json::from_str(cursor).map_err(|_| Error::protocol(format!("sim: bad cursor for {folder}")))?;
        if cur.oldest_uid <= 1 {
            return Ok((cursor.to_string(), 0));
        }
        self.rtt().await;
        let older: Vec<u32> = self.uids(folder, 1, cur.oldest_uid - 1)?.into_iter().map(|(u, _)| u).collect();
        let take = &older[older.len().saturating_sub(count.max(1))..];
        for chunk in take.rchunks(250) {
            self.rtt().await;
            sink(SyncBatch::Upsert(self.fetch(folder, chunk, false)?))?;
        }
        cur.oldest_uid = if take.len() == older.len() { 1 } else { take.first().copied().unwrap_or(1) };
        Ok((serde_json::to_string(&cur).expect("cursor serializes"), take.len()))
    }

    async fn search(&mut self, folder: &str, query: &str, limit: usize) -> Result<Vec<String>> {
        self.rtt().await;
        // Words anywhere in the message; `from:` and friends are taken as plain words.
        let words: Vec<String> = query
            .split_whitespace()
            .map(|w| match w.split_once(':') {
                Some(("from" | "to" | "cc" | "subject" | "body", v)) => v.to_lowercase(),
                _ => w.to_lowercase(),
            })
            .collect();
        if words.is_empty() {
            return Ok(vec![]);
        }
        let db = self.db();
        let mut st = db
            .prepare_cached("SELECT uid, raw FROM messages WHERE address = ?1 AND path = ?2 ORDER BY uid DESC")
            .map_err(se)?;
        let rows = st
            .query_map(params![self.address, folder], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, Vec<u8>>(1)?)))
            .map_err(se)?;
        let mut out = vec![];
        for row in rows {
            let (uid, raw) = row.map_err(se)?;
            let text = String::from_utf8_lossy(&raw).to_lowercase();
            if words.iter().all(|w| text.contains(w.as_str())) {
                out.push(uid.to_string());
                if out.len() >= limit.max(1) {
                    break;
                }
            }
        }
        Ok(out)
    }

    async fn fetch_summaries(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<RemoteMessage>> {
        self.rtt().await;
        self.fetch(folder, &parse_uids(remote_ids)?, false)
    }

    async fn fetch_raw(&mut self, folder: &str, remote_id: &str) -> Result<Vec<u8>> {
        self.rtt().await;
        let uid = parse_uids(&[remote_id.to_string()])?;
        self.fetch(folder, &uid, true)?
            .pop()
            .map(|m| m.raw)
            .ok_or_else(|| Error::not_found(format!("message {remote_id} in {folder}")))
    }

    async fn fetch_raws(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        self.rtt().await;
        Ok(self.fetch(folder, &parse_uids(remote_ids)?, true)?.into_iter().map(|m| (m.remote_id, m.raw)).collect())
    }

    async fn fetch_headers(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        self.rtt().await;
        Ok(self
            .fetch(folder, &parse_uids(remote_ids)?, true)?
            .into_iter()
            .map(|m| (m.remote_id, header_block(&m.raw)))
            .collect())
    }

    async fn set_flags(&mut self, folder: &str, remote_ids: &[String], flags: Flags, on: bool) -> Result<()> {
        self.rtt().await;
        let sql = if on {
            "UPDATE messages SET flags = flags | ?4 WHERE address = ?1 AND path = ?2 AND uid = ?3"
        } else {
            "UPDATE messages SET flags = flags & ~?4 WHERE address = ?1 AND path = ?2 AND uid = ?3"
        };
        let db = self.db();
        let tx = db.unchecked_transaction().map_err(se)?;
        for uid in parse_uids(remote_ids)? {
            tx.execute(sql, params![self.address, folder, uid, flags.0]).map_err(se)?;
        }
        tx.commit().map_err(se)?;
        drop(db);
        self.touch(folder)
    }

    async fn move_to(&mut self, folder: &str, remote_ids: &[String], target: &str) -> Result<()> {
        self.rtt().await;
        self.uidvalidity(target)?;
        let db = self.db();
        let tx = db.unchecked_transaction().map_err(se)?;
        for uid in parse_uids(remote_ids)? {
            let row: Option<(u8, i64, Vec<u8>)> = tx
                .query_row(
                    "DELETE FROM messages WHERE address = ?1 AND path = ?2 AND uid = ?3 RETURNING flags, received, raw",
                    params![self.address, folder, uid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .map_err(se)?;
            if let Some((flags, received, raw)) = row {
                append_in(&tx, &self.address, target, &raw, Flags(flags), received)?;
            }
        }
        tx.commit().map_err(se)?;
        drop(db);
        self.touch(folder)
    }

    async fn create_folder(&mut self, path: &str) -> Result<()> {
        self.rtt().await;
        self.db()
            .execute(
                "INSERT OR IGNORE INTO folders (address, path, role, uidvalidity) VALUES (?1, ?2, 'other', ?3)",
                params![self.address, path, now() % 1_000_000 + 1],
            )
            .map_err(se)?;
        Ok(())
    }

    async fn append(&mut self, folder: &str, raw: &[u8], flags: Flags) -> Result<()> {
        self.rtt().await;
        append_in(&self.db(), &self.address, folder, raw, flags, now()).map(|_| ())
    }

    async fn close(self) {}
}

/// Sending through the simulation: delivers locally (see [`SimServer::deliver`]) and keeps a
/// copy in the sender's Sent folder.
pub struct SimTransport {
    path: PathBuf,
    address: String,
    latency: Duration,
}

impl SimTransport {
    pub fn new(path: &Path, address: &str, latency_ms: u32) -> Self {
        Self {
            path: path.to_path_buf(),
            address: address.to_ascii_lowercase(),
            latency: Duration::from_millis(latency_ms.into()),
        }
    }

    pub async fn verify(&self) -> Result<()> {
        if SimServer::open(&self.path)?.has_mailbox(&self.address)? {
            Ok(())
        } else {
            Err(Error::auth(format!("sim: no mailbox {}", self.address)))
        }
    }
}

impl MailTransport for SimTransport {
    async fn send(&self, from: &str, rcpt: &[String], raw: &[u8]) -> Result<()> {
        if !self.latency.is_zero() {
            tokio::time::sleep(self.latency * 2).await;
        }
        let server = SimServer::open(&self.path)?;
        server.deliver(from, rcpt, raw, now())?;
        if server.has_mailbox(&self.address)? {
            server.append(&self.address, "Sent", raw, Flags::SEEN, now())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
