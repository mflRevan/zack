//! IMAP connector: implements [`MailSource`] over IMAP4rev1 with implicit TLS.

mod util;

use std::sync::Arc;
use std::time::Duration;

use async_imap::types::{Flag, NameAttribute};
use futures::TryStreamExt;
use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::{self, ClientConfig, RootCertStore, pki_types::ServerName};
use zack_core::config::{Endpoint, Security};
use zack_core::model::{Flags, FolderRole};
use zack_core::source::{Credential, MailSource, RemoteFolder, RemoteMessage, Sink, SyncBatch, SyncOptions};
use zack_core::{Error, Result};

pub use util::{role_from_name, uid_set};

type Stream = tokio_rustls::client::TlsStream<TcpStream>;
type Session = async_imap::Session<Stream>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);

pub struct ImapSource {
    session: Session,
    /// Microsoft Exchange / Outlook.com: exposes calendars, contacts, ... as IMAP folders.
    exchange: bool,
    /// Gmail's search extension (X-GM-EXT-1), learned once per connection.
    gmail: Option<bool>,
}

/// Per-folder sync state, serialized into the opaque cursor. The synced range is
/// `oldest_uid..=last_uid`; older messages are fetched on demand.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Cursor {
    uidvalidity: u32,
    last_uid: u32,
    /// Cursors from before windowed sync covered the whole folder.
    #[serde(default = "one")]
    oldest_uid: u32,
}

fn one() -> u32 {
    1
}

/// Bytes of body text fetched with each summary, for the preview.
const PREVIEW_BYTES: u32 = 2048;

/// Only this many of the newest summaries per sync get a body preview: servers (Gmail
/// especially) answer partial body fetches far slower than header fetches.
const PREVIEW_WINDOW: usize = 400;

/// What to fetch per message.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fetch {
    Full,
    /// Header plus the first bytes of the body.
    Preview,
    Header,
}

/// Messages larger than this (usually attachments) are never prefetched.
const PREFETCH_MAX_BYTES: u32 = 256 * 1024;

/// SASL XOAUTH2 (Google, Microsoft): one initial response; on failure the server sends an error
/// challenge, which is answered with an empty line so it reports NO.
struct XOAuth2 {
    response: String,
    sent: bool,
}

impl async_imap::Authenticator for XOAuth2 {
    type Response = String;
    fn process(&mut self, _challenge: &[u8]) -> String {
        if std::mem::replace(&mut self.sent, true) { String::new() } else { self.response.clone() }
    }
}

fn ie(e: async_imap::error::Error) -> Error {
    use async_imap::error::Error as E;
    match e {
        E::Io(e) => Error::network(e.to_string()),
        E::No(m) | E::Bad(m) => Error::protocol(m),
        e => Error::protocol(e.to_string()),
    }
}

/// TLS with Mozilla roots. Uses `ring` deliberately: aws-lc-rs would add post-quantum key
/// exchange (rarely offered by mail servers today) at the cost of a slow C/NASM build.
#[allow(deprecated)]
pub fn tls_connector() -> TlsConnector {
    let roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let config = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("ring supports default TLS versions")
        .with_root_certificates(roots)
        .with_no_client_auth();
    TlsConnector::from(Arc::new(config))
}

impl ImapSource {
    pub async fn connect(ep: &Endpoint, username: &str, credential: &Credential) -> Result<Self> {
        if ep.security != Security::Tls {
            return Err(Error::config("IMAP requires implicit TLS (port 993); STARTTLS is not supported yet"));
        }
        let fut = async {
            let tcp = TcpStream::connect((ep.host.as_str(), ep.port))
                .await
                .map_err(|e| Error::network(format!("connect {}:{}: {e}", ep.host, ep.port)))?;
            tcp.set_nodelay(true).ok();
            let name = ServerName::try_from(ep.host.clone()).map_err(|e| Error::config(e.to_string()))?;
            let tls = tls_connector()
                .connect(name, tcp)
                .await
                .map_err(|e| Error::network(format!("TLS handshake with {}: {e}", ep.host)))?;
            let mut client = async_imap::Client::new(tls);
            let greeting = client
                .read_response()
                .await
                .map_err(|e| Error::network(e.to_string()))?
                .ok_or_else(|| Error::network("server closed connection before greeting"))?;
            let exchange = matches!(
                greeting.parsed(),
                async_imap::imap_proto::Response::Data { outcome, .. }
                    if outcome.information.as_deref().is_some_and(|i| i.contains("Microsoft Exchange"))
            );
            Ok::<_, Error>((client, exchange))
        };
        let (client, exchange) = tokio::time::timeout(CONNECT_TIMEOUT, fut)
            .await
            .map_err(|_| Error::network(format!("timed out connecting to {}", ep.host)))??;
        let rejected = |e: async_imap::error::Error| match e {
            async_imap::error::Error::No(m) => Error::auth(format!("login rejected: {m}")),
            e => ie(e),
        };
        let session = match credential {
            Credential::Password(pw) => client.login(username, pw).await.map_err(|(e, _)| rejected(e))?,
            Credential::Bearer(token) => client
                .authenticate(
                    "XOAUTH2",
                    XOAuth2 { response: format!("user={username}\x01auth=Bearer {token}\x01\x01"), sent: false },
                )
                .await
                .map_err(|(e, _)| rejected(e))?,
        };
        Ok(Self { session, gmail: None, exchange })
    }

    /// Full messages, or summaries: the header plus the first bytes of the body.
    async fn fetch_messages(&mut self, uids: &[u32], mode: Fetch) -> Result<Vec<RemoteMessage>> {
        if uids.is_empty() {
            return Ok(vec![]);
        }
        let full = mode == Fetch::Full;
        let query = match mode {
            Fetch::Full => "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[])".to_string(),
            Fetch::Preview => {
                format!("(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER] BODY.PEEK[TEXT]<0.{PREVIEW_BYTES}>)")
            }
            Fetch::Header => "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER])".to_string(),
        };
        let fetches: Vec<_> =
            self.session.uid_fetch(uid_set(uids), query).await.map_err(ie)?.try_collect().await.map_err(ie)?;
        Ok(fetches
            .iter()
            .filter_map(|f| {
                let raw = if full {
                    f.body()?.to_vec()
                } else {
                    let mut r = f.header()?.to_vec();
                    r.extend_from_slice(f.text().unwrap_or_default());
                    r
                };
                Some(RemoteMessage {
                    remote_id: f.uid?.to_string(),
                    flags: flags_of(f),
                    received: f.internal_date().map(|d| d.timestamp()),
                    size: f.size.unwrap_or(raw.len() as u32),
                    raw,
                    complete: full,
                })
            })
            .collect())
    }

    /// Split uids into (at most `max` bytes, larger) using RFC822.SIZE.
    async fn split_by_size(&mut self, uids: &[u32], max: u32) -> Result<(Vec<u32>, Vec<u32>)> {
        if uids.is_empty() {
            return Ok((vec![], vec![]));
        }
        let fetches: Vec<_> = self
            .session
            .uid_fetch(uid_set(uids), "(UID RFC822.SIZE)")
            .await
            .map_err(ie)?
            .try_collect()
            .await
            .map_err(ie)?;
        let (mut small, mut large) = (Vec::new(), Vec::new());
        for f in &fetches {
            if let Some(uid) = f.uid {
                if f.size.unwrap_or(u32::MAX) <= max { small.push(uid) } else { large.push(uid) }
            }
        }
        small.sort_unstable();
        Ok((small, large))
    }

    async fn uids(&mut self, query: &str) -> Result<Vec<u32>> {
        let mut v: Vec<u32> = self.session.uid_search(query).await.map_err(ie)?.into_iter().collect();
        v.sort_unstable();
        Ok(v)
    }

    async fn has_capability(&mut self, cap: &str) -> bool {
        self.session.capabilities().await.map(|c| c.has_str(cap)).unwrap_or(false)
    }

    /// Wait (IMAP IDLE) until `folder` changes or `timeout` passes. Consumes the session
    /// while idling; returns it with `true` if something changed.
    pub async fn idle(self, folder: &str, timeout: Duration) -> Result<(Self, bool)> {
        let (gmail, exchange) = (self.gmail, self.exchange);
        let mut session = self.session;
        session.examine(folder).await.map_err(ie)?;
        let mut handle = session.idle();
        handle.init().await.map_err(ie)?;
        let changed = {
            let (wait, _stop) = handle.wait_with_timeout(timeout);
            matches!(wait.await.map_err(ie)?, async_imap::extensions::idle::IdleResponse::NewData(_))
        };
        let session = handle.done().await.map_err(ie)?;
        Ok((Self { session, gmail, exchange }, changed))
    }

    async fn drain_store(&mut self, folder: &str, set: &str, query: &str) -> Result<()> {
        self.session.select(folder).await.map_err(ie)?;
        let _: Vec<_> = self.session.uid_store(set, query).await.map_err(ie)?.try_collect().await.map_err(ie)?;
        Ok(())
    }
}

fn parse_uids(ids: &[String]) -> Result<Vec<u32>> {
    ids.iter().map(|s| s.parse().map_err(|_| Error::protocol(format!("not an IMAP uid: {s}")))).collect()
}

fn flags_of(f: &async_imap::types::Fetch) -> Flags {
    let mut out = Flags::default();
    for fl in f.flags() {
        match fl {
            Flag::Seen => out.set(Flags::SEEN, true),
            Flag::Answered => out.set(Flags::ANSWERED, true),
            Flag::Flagged => out.set(Flags::FLAGGED, true),
            Flag::Deleted => out.set(Flags::DELETED, true),
            Flag::Draft => out.set(Flags::DRAFT, true),
            _ => {}
        }
    }
    out
}

fn imap_flags(flags: Flags) -> String {
    let names: Vec<&str> = [
        (Flags::SEEN, "\\Seen"),
        (Flags::ANSWERED, "\\Answered"),
        (Flags::FLAGGED, "\\Flagged"),
        (Flags::DELETED, "\\Deleted"),
        (Flags::DRAFT, "\\Draft"),
    ]
    .into_iter()
    .filter(|(f, _)| flags.contains(*f))
    .map(|(_, n)| n)
    .collect();
    format!("({})", names.join(" "))
}

impl MailSource for ImapSource {
    async fn list_folders(&mut self) -> Result<Vec<RemoteFolder>> {
        let names: Vec<_> =
            self.session.list(Some(""), Some("*")).await.map_err(ie)?.try_collect().await.map_err(ie)?;
        Ok(names
            .iter()
            .map(|n| {
                let attrs = n.attributes();
                let role = attrs
                    .iter()
                    .find_map(|a| match a {
                        NameAttribute::Sent => Some(FolderRole::Sent),
                        NameAttribute::Drafts => Some(FolderRole::Drafts),
                        NameAttribute::Trash => Some(FolderRole::Trash),
                        NameAttribute::Junk => Some(FolderRole::Junk),
                        NameAttribute::Archive => Some(FolderRole::Archive),
                        NameAttribute::All => Some(FolderRole::All),
                        NameAttribute::Flagged => Some(FolderRole::Flagged),
                        _ => None,
                    })
                    .unwrap_or_else(|| role_from_name(n.name(), n.delimiter()));
                RemoteFolder {
                    path: n.name().to_string(),
                    role,
                    selectable: !attrs.iter().any(|a| matches!(a, NameAttribute::NoSelect))
                        && !(self.exchange && util::exchange_non_mail(n.name(), n.delimiter())),
                }
            })
            .collect())
    }

    async fn sync_folder(
        &mut self,
        folder: &str,
        cursor: Option<&str>,
        opts: &SyncOptions,
        sink: &mut Sink<'_>,
    ) -> Result<String> {
        let mb = self.session.examine(folder).await.map_err(ie)?;
        let uidvalidity = mb.uid_validity.unwrap_or(0);
        let prev = cursor.and_then(|c| serde_json::from_str::<Cursor>(c).ok());

        let mut cur = match prev {
            Some(c) if c.uidvalidity == uidvalidity => c,
            Some(_) => {
                tracing::info!(folder, "UIDVALIDITY changed; resetting");
                sink(SyncBatch::Reset)?;
                Cursor { uidvalidity, last_uid: 0, oldest_uid: 0 }
            }
            None => Cursor { uidvalidity, last_uid: 0, oldest_uid: 0 },
        };
        let known = cur.last_uid > 0;

        let new: Vec<u32> = if mb.exists == 0 {
            if known {
                sink(SyncBatch::Snapshot(vec![]))?;
            }
            vec![]
        } else if known {
            // Flags and deletions for the synced range; anything above it is new.
            let state: Vec<(u32, Flags)> = {
                let fetches: Vec<_> = self
                    .session
                    .uid_fetch(format!("{}:*", cur.oldest_uid.max(1)), "(UID FLAGS)")
                    .await
                    .map_err(ie)?
                    .try_collect()
                    .await
                    .map_err(ie)?;
                fetches.iter().filter_map(|f| Some((f.uid?, flags_of(f)))).collect()
            };
            let new = state.iter().map(|(u, _)| *u).filter(|u| *u > cur.last_uid).collect();
            sink(SyncBatch::Snapshot(
                state.iter().filter(|(u, _)| *u <= cur.last_uid).map(|(u, f)| (u.to_string(), *f)).collect(),
            ))?;
            new
        } else {
            // First sync: only the newest `window` messages.
            let all = self.uids("ALL").await?;
            all[all.len().saturating_sub(opts.window.max(1))..].to_vec()
        };

        let mut new = new;
        new.sort_unstable();
        // The newest small messages get full bodies (instant to open); everything else is a
        // summary whose body is fetched when opened.
        let split = new.len().saturating_sub(opts.body_window);
        let (older, newest) = new.split_at(split);
        let (full, mut summaries) = self.split_by_size(newest, PREFETCH_MAX_BYTES).await?;
        summaries.extend_from_slice(older);
        summaries.sort_unstable();
        let batch = opts.batch_size.max(1);
        for chunk in full.rchunks(batch) {
            sink(SyncBatch::Upsert(self.fetch_messages(chunk, Fetch::Full).await?))?;
        }
        let split = summaries.len().saturating_sub(PREVIEW_WINDOW);
        let (headers, previews) = summaries.split_at(split);
        for chunk in previews.rchunks(batch) {
            sink(SyncBatch::Upsert(self.fetch_messages(chunk, Fetch::Preview).await?))?;
        }
        for chunk in headers.rchunks(batch) {
            sink(SyncBatch::Upsert(self.fetch_messages(chunk, Fetch::Header).await?))?;
        }
        if let (Some(lo), Some(hi)) = (new.first(), new.last()) {
            cur.last_uid = cur.last_uid.max(*hi);
            if cur.oldest_uid == 0 {
                cur.oldest_uid = *lo;
            }
        }
        if cur.oldest_uid == 0 {
            // Empty folder: everything that arrives later is in range.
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
            serde_json::from_str(cursor).map_err(|_| Error::protocol(format!("bad cursor for {folder}")))?;
        if cur.oldest_uid <= 1 {
            return Ok((cursor.to_string(), 0));
        }
        self.session.examine(folder).await.map_err(ie)?;
        let older = self.uids(&format!("UID 1:{}", cur.oldest_uid - 1)).await?;
        // `UID a:b` may echo the highest uid when nothing is in range.
        let older: Vec<u32> = older.into_iter().filter(|u| *u < cur.oldest_uid).collect();
        let take = &older[older.len().saturating_sub(count.max(1))..];
        for chunk in take.rchunks(250) {
            sink(SyncBatch::Upsert(self.fetch_messages(chunk, Fetch::Header).await?))?;
        }
        // Once everything older is in range, the range starts at 1.
        cur.oldest_uid = if take.len() == older.len() { 1 } else { take.first().copied().unwrap_or(1) };
        Ok((serde_json::to_string(&cur).expect("cursor serializes"), take.len()))
    }

    async fn search(&mut self, folder: &str, query: &str, limit: usize) -> Result<Vec<String>> {
        let Some(criteria) = util::search_criteria(query) else { return Ok(vec![]) };
        self.session.examine(folder).await.map_err(ie)?;
        let gmail = match self.gmail {
            Some(g) => g,
            None => {
                let g = self.has_capability("X-GM-EXT-1").await;
                self.gmail = Some(g);
                g
            }
        };
        let criteria = if gmail {
            // Gmail's own search understands from:, subject:, OR and -word as typed.
            let clean: String = query.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
            format!("X-GM-RAW {}", util::quote(clean.trim()))
        } else {
            criteria
        };
        let uids = if criteria.is_ascii() {
            self.uids(&criteria).await?
        } else {
            // Strictly this needs a literal; servers that insist say no.
            self.uids(&format!("CHARSET UTF-8 {criteria}")).await.map_err(|e| match e.kind {
                zack_core::error::ErrorKind::Network => e,
                _ => Error::protocol(format!("this mail server can't search for accented letters ({})", e.message)),
            })?
        };
        Ok(uids.iter().rev().take(limit).map(u32::to_string).collect())
    }

    async fn fetch_summaries(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<RemoteMessage>> {
        self.session.examine(folder).await.map_err(ie)?;
        self.fetch_messages(&parse_uids(remote_ids)?, Fetch::Preview).await
    }

    async fn fetch_raw(&mut self, folder: &str, remote_id: &str) -> Result<Vec<u8>> {
        self.session.examine(folder).await.map_err(ie)?;
        let fetches: Vec<_> = self
            .session
            .uid_fetch(remote_id, "(UID BODY.PEEK[])")
            .await
            .map_err(ie)?
            .try_collect()
            .await
            .map_err(ie)?;
        fetches
            .iter()
            .find_map(|f| f.body().map(<[u8]>::to_vec))
            .ok_or_else(|| Error::not_found(format!("uid {remote_id} in {folder}")))
    }

    async fn fetch_raws(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        self.session.examine(folder).await.map_err(ie)?;
        let found = self.fetch_messages(&parse_uids(remote_ids)?, Fetch::Full).await?;
        Ok(found.into_iter().map(|m| (m.remote_id, m.raw)).collect())
    }

    async fn fetch_headers(&mut self, folder: &str, remote_ids: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        if remote_ids.is_empty() {
            return Ok(vec![]);
        }
        self.session.examine(folder).await.map_err(ie)?;
        let set = uid_set(&parse_uids(remote_ids)?);
        let fetches: Vec<_> = self
            .session
            .uid_fetch(set, "(UID BODY.PEEK[HEADER])")
            .await
            .map_err(ie)?
            .try_collect()
            .await
            .map_err(ie)?;
        Ok(fetches.iter().filter_map(|f| Some((f.uid?.to_string(), f.header()?.to_vec()))).collect())
    }

    async fn set_flags(&mut self, folder: &str, remote_ids: &[String], flags: Flags, on: bool) -> Result<()> {
        let set = uid_set(&parse_uids(remote_ids)?);
        let op = if on { "+FLAGS.SILENT" } else { "-FLAGS.SILENT" };
        self.drain_store(folder, &set, &format!("{op} {}", imap_flags(flags))).await
    }

    async fn move_to(&mut self, folder: &str, remote_ids: &[String], target: &str) -> Result<()> {
        let set = uid_set(&parse_uids(remote_ids)?);
        self.session.select(folder).await.map_err(ie)?;
        if self.session.uid_mv(&set, target).await.is_ok() {
            return Ok(());
        }
        // Servers without MOVE: copy, flag deleted, expunge those uids.
        self.session.uid_copy(&set, target).await.map_err(ie)?;
        self.drain_store(folder, &set, "+FLAGS.SILENT (\\Deleted)").await?;
        let _: Vec<_> = self.session.uid_expunge(&set).await.map_err(ie)?.try_collect().await.map_err(ie)?;
        Ok(())
    }

    async fn create_folder(&mut self, path: &str) -> Result<()> {
        self.session.create(path).await.map_err(ie)
    }

    async fn append(&mut self, folder: &str, raw: &[u8], flags: Flags) -> Result<()> {
        let f = imap_flags(flags);
        self.session.append(folder, Some(&f), None, raw).await.map_err(ie)
    }

    async fn close(mut self) {
        let _ = self.session.logout().await;
    }
}
