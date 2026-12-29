//! Static dispatch over all connector implementations. Adding a protocol = one variant
//! here plus a `Backend` variant in zack-core's config.

use zack_core::Result;
use zack_core::config::{AccountConfig, Backend};
use zack_core::model::Flags;
use zack_core::source::{Credential, MailSource, MailTransport, RemoteFolder, RemoteMessage, Sink, SyncOptions};
use zack_imap::ImapSource;
use zack_sim::{SimSource, SimTransport};
use zack_smtp::SmtpTransport;

// A handful of long-lived sessions: their size doesn't matter, boxing would only add indirection.
#[allow(clippy::large_enum_variant)]
pub enum AnySource {
    Imap(ImapSource),
    Sim(SimSource),
}

impl AnySource {
    pub async fn connect(account: &AccountConfig, secret: &Credential) -> Result<Self> {
        match &account.backend {
            Backend::Imap { imap, username, .. } => {
                let user = username.as_deref().unwrap_or(&account.email);
                Ok(Self::Imap(ImapSource::connect(imap, user, secret).await?))
            }
            Backend::Sim { server, latency_ms } => {
                Ok(Self::Sim(SimSource::connect(std::path::Path::new(server), &account.email, *latency_ms).await?))
            }
        }
    }
}

impl AnySource {
    /// Block until `folder` changes (push) or `timeout` passes. Returns whether it changed.
    pub async fn idle(self, folder: &str, timeout: std::time::Duration) -> Result<(Self, bool)> {
        match self {
            AnySource::Imap(s) => s.idle(folder, timeout).await.map(|(s, c)| (AnySource::Imap(s), c)),
            AnySource::Sim(s) => s.idle(folder, timeout).await.map(|(s, c)| (AnySource::Sim(s), c)),
        }
    }
}

macro_rules! each {
    ($self:ident, $s:ident => $e:expr) => {
        match $self {
            AnySource::Imap($s) => $e,
            AnySource::Sim($s) => $e,
        }
    };
}

impl MailSource for AnySource {
    async fn list_folders(&mut self) -> Result<Vec<RemoteFolder>> {
        each!(self, s => s.list_folders().await)
    }
    async fn sync_folder(
        &mut self,
        folder: &str,
        cursor: Option<&str>,
        opts: &SyncOptions,
        sink: &mut Sink<'_>,
    ) -> Result<String> {
        each!(self, s => s.sync_folder(folder, cursor, opts, sink).await)
    }
    async fn fetch_older(
        &mut self,
        folder: &str,
        cursor: &str,
        count: usize,
        sink: &mut Sink<'_>,
    ) -> Result<(String, usize)> {
        each!(self, s => s.fetch_older(folder, cursor, count, sink).await)
    }
    async fn search(&mut self, folder: &str, query: &str, limit: usize) -> Result<Vec<String>> {
        each!(self, s => s.search(folder, query, limit).await)
    }
    async fn fetch_summaries(&mut self, folder: &str, ids: &[String]) -> Result<Vec<RemoteMessage>> {
        each!(self, s => s.fetch_summaries(folder, ids).await)
    }
    async fn fetch_raw(&mut self, folder: &str, remote_id: &str) -> Result<Vec<u8>> {
        each!(self, s => s.fetch_raw(folder, remote_id).await)
    }
    async fn fetch_headers(&mut self, folder: &str, ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        each!(self, s => s.fetch_headers(folder, ids).await)
    }
    async fn fetch_raws(&mut self, folder: &str, ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        each!(self, s => s.fetch_raws(folder, ids).await)
    }
    async fn set_flags(&mut self, folder: &str, ids: &[String], flags: Flags, on: bool) -> Result<()> {
        each!(self, s => s.set_flags(folder, ids, flags, on).await)
    }
    async fn move_to(&mut self, folder: &str, ids: &[String], target: &str) -> Result<()> {
        each!(self, s => s.move_to(folder, ids, target).await)
    }
    async fn create_folder(&mut self, path: &str) -> Result<()> {
        each!(self, s => s.create_folder(path).await)
    }
    async fn append(&mut self, folder: &str, raw: &[u8], flags: Flags) -> Result<()> {
        each!(self, s => s.append(folder, raw, flags).await)
    }
    async fn close(self) {
        each!(self, s => s.close().await)
    }
}

pub enum AnyTransport {
    Smtp(SmtpTransport),
    Sim(SimTransport),
}

impl AnyTransport {
    pub fn new(account: &AccountConfig, secret: &Credential) -> Result<Self> {
        match &account.backend {
            Backend::Imap { smtp, username, .. } => {
                let user = username.as_deref().unwrap_or(&account.email);
                Ok(Self::Smtp(SmtpTransport::new(smtp, user, secret)?))
            }
            Backend::Sim { server, latency_ms } => {
                Ok(Self::Sim(SimTransport::new(std::path::Path::new(server), &account.email, *latency_ms)))
            }
        }
    }

    pub async fn verify(&self) -> Result<()> {
        match self {
            Self::Smtp(t) => t.verify().await,
            Self::Sim(t) => t.verify().await,
        }
    }
}

impl MailTransport for AnyTransport {
    async fn send(&self, from: &str, rcpt: &[String], raw: &[u8]) -> Result<()> {
        match self {
            Self::Smtp(t) => t.send(from, rcpt, raw).await,
            Self::Sim(t) => t.send(from, rcpt, raw).await,
        }
    }
}
