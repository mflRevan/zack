//! The connector contract. A *source* is any provider protocol (IMAP, JMAP, Gmail API,
//! Microsoft Graph, ...). The engine drives sources generically; adding a protocol means
//! implementing [`MailSource`] (and [`MailTransport`] for sending) in a new crate.

use std::future::Future;

use crate::Result;
use crate::model::{Flags, FolderRole};

#[derive(Debug, Clone)]
pub struct RemoteFolder {
    pub path: String,
    pub role: FolderRole,
    /// False for container-only folders that cannot hold messages.
    pub selectable: bool,
}

/// A message as reported by the provider. `remote_id` is opaque to the engine
/// (an IMAP UID, a Gmail message id, a Graph item id, ...).
///
/// When `complete` is false, `raw` holds the header block plus at most the first few KB of
/// the body (enough for a preview); it is parsed but not kept.
#[derive(Debug, Clone)]
pub struct RemoteMessage {
    pub remote_id: String,
    pub flags: Flags,
    /// Provider receive time, unix seconds.
    pub received: Option<i64>,
    pub size: u32,
    /// Raw RFC 5322 bytes: the full message when `complete`, otherwise just the header block.
    pub raw: Vec<u8>,
    pub complete: bool,
}

/// What a connector signs in with.
#[derive(Clone)]
pub enum Credential {
    Password(String),
    /// An OAuth access token, used via SASL XOAUTH2.
    Bearer(String),
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Credential::Password(_) => "Password(…)",
            Credential::Bearer(_) => "Bearer(…)",
        })
    }
}

/// Incremental results a source emits while syncing one folder.
#[derive(Debug)]
pub enum SyncBatch {
    /// The folder's identity changed (e.g. IMAP UIDVALIDITY); drop all local state for it.
    Reset,
    /// New or re-fetched messages.
    Upsert(Vec<RemoteMessage>),
    /// Complete flag state of every message the source already knew about.
    /// Messages known locally but absent here were removed remotely.
    Snapshot(Vec<(String, Flags)>),
    /// Messages outside the synced range (search hits, opened links). Kept, but not checked
    /// against snapshots.
    Extra(Vec<RemoteMessage>),
}

#[derive(Debug, Clone)]
pub struct SyncOptions {
    /// On the first sync of a folder, index only the newest this-many messages; older ones
    /// are fetched on demand (scrolling, server search).
    pub window: usize,
    /// Prefetch full bodies for at most this many of the newest new messages per folder;
    /// the rest are fetched when opened.
    pub body_window: usize,
    /// Messages per round-trip.
    pub batch_size: usize,
}

impl Default for SyncOptions {
    fn default() -> Self {
        Self { window: 2000, body_window: 40, batch_size: 250 }
    }
}

/// Receives batches during sync; returning an error aborts the sync.
pub type Sink<'a> = dyn FnMut(SyncBatch) -> Result<()> + Send + 'a;

/// Read side of a provider connection.
pub trait MailSource: Send {
    fn list_folders(&mut self) -> impl Future<Output = Result<Vec<RemoteFolder>>> + Send;

    /// Bring one folder up to date. `cursor` is the opaque value returned by the previous
    /// sync of this folder (None on first sync). Returns the new cursor.
    fn sync_folder(
        &mut self,
        folder: &str,
        cursor: Option<&str>,
        opts: &SyncOptions,
        sink: &mut Sink<'_>,
    ) -> impl Future<Output = Result<String>> + Send;

    /// Extend a folder's synced range backwards by up to `count` older messages (emitted as
    /// `Upsert`). Returns the new cursor and how many were fetched; 0 means nothing older exists.
    fn fetch_older(
        &mut self,
        folder: &str,
        cursor: &str,
        count: usize,
        sink: &mut Sink<'_>,
    ) -> impl Future<Output = Result<(String, usize)>> + Send;

    /// Search the server; returns matching remote ids, newest first.
    fn search(&mut self, folder: &str, query: &str, limit: usize) -> impl Future<Output = Result<Vec<String>>> + Send;

    /// Summaries (header + preview, `complete = false`) for specific messages.
    fn fetch_summaries(
        &mut self,
        folder: &str,
        remote_ids: &[String],
    ) -> impl Future<Output = Result<Vec<RemoteMessage>>> + Send;

    /// Fetch the complete raw message.
    fn fetch_raw(&mut self, folder: &str, remote_id: &str) -> impl Future<Output = Result<Vec<u8>>> + Send;

    /// Several complete raw messages of one folder: (remote id, raw). Connectors that can do it
    /// in one round trip should.
    fn fetch_raws(
        &mut self,
        folder: &str,
        remote_ids: &[String],
    ) -> impl Future<Output = Result<Vec<(String, Vec<u8>)>>> + Send {
        async move {
            let mut out = vec![];
            for id in remote_ids {
                out.push((id.clone(), self.fetch_raw(folder, id).await?));
            }
            Ok(out)
        }
    }

    /// The header blocks of messages, for facts read after they were indexed (mailing-list
    /// headers). Connectors that can't do this cheaply return nothing.
    fn fetch_headers(
        &mut self,
        _folder: &str,
        _remote_ids: &[String],
    ) -> impl Future<Output = Result<Vec<(String, Vec<u8>)>>> + Send {
        async { Ok(vec![]) }
    }

    /// Add or remove flags on messages in one folder.
    fn set_flags(
        &mut self,
        folder: &str,
        remote_ids: &[String],
        flags: Flags,
        on: bool,
    ) -> impl Future<Output = Result<()>> + Send;

    /// Move messages to another folder.
    fn move_to(&mut self, folder: &str, remote_ids: &[String], target: &str)
    -> impl Future<Output = Result<()>> + Send;

    /// Create a folder (e.g. an Archive folder on servers that have none).
    fn create_folder(&mut self, path: &str) -> impl Future<Output = Result<()>> + Send;

    /// Store a raw message in a folder (e.g. a copy of sent mail).
    fn append(&mut self, folder: &str, raw: &[u8], flags: Flags) -> impl Future<Output = Result<()>> + Send;

    fn close(self) -> impl Future<Output = ()> + Send;
}

/// Send side of a provider.
pub trait MailTransport: Send + Sync {
    /// Deliver a raw RFC 5322 message to `rcpt`, with envelope sender `from`.
    fn send(&self, from: &str, rcpt: &[String], raw: &[u8]) -> impl Future<Output = Result<()>> + Send;
}
