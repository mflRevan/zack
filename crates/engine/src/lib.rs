//! The engine ties config, secrets, store and connectors together. Every interface
//! (CLI, MCP, future UI/daemon) goes through it, so behaviour and policy live in one place.

mod agentic;
mod backend;
mod changeset;
mod compose;
mod dev;
mod paths;
mod secrets;
mod tools;
mod views;

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, RwLock};
use std::time::Instant;

use futures::future::BoxFuture;
use serde::Serialize;
use tokio::sync::broadcast;
use zack_core::config::AuthMethod;
use zack_core::config::{AccountConfig, Backend, Config};
use zack_core::error::ErrorKind;
use zack_core::model::{
    Compose, Draft, DraftStatus, Flags, Folder, FolderRole, MessageDetail, MessageId, MessageSummary,
};
use zack_core::source::{Credential, MailSource, MailTransport, SyncOptions};
use zack_core::{Error, Result};
use zack_store::{ListQuery, Store};

pub use agentic::Unsubscribed;
pub use backend::{AnySource, AnyTransport};
pub use dev::{SeedOptions, SeedReport, sim_counts};
pub use paths::Paths;
pub use secrets::{KeyringSecrets, MemorySecrets, Secrets};
pub use tools::{Brief, ChangeFeed, Digested, SELECT_CAP, SenderGroup};
pub use views::ViewInfo;
pub use zack_mime::{Digest, digest};
pub use zack_store::ListQuery as Query;
pub use zack_store::{Activity, Change, Changeset, FollowUp, Sender, TagCount, ThreadState};

/// What a person provides to connect an account; everything else comes from presets.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct NewAccount {
    pub email: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    /// `host[:port]` overrides for unknown providers.
    #[serde(default)]
    pub imap: Option<String>,
    #[serde(default)]
    pub smtp: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

/// Unix seconds.
pub(crate) fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Who is asking. Agents are subject to each account's [`zack_core::config::AgentPolicy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Human,
    Agent,
    /// A custom inbox's rule acting on new mail (set up by the user; logged like agents).
    Rule,
}

#[derive(Debug, Clone, Copy)]
pub enum Permission {
    Read,
    Modify,
    Send,
}

/// A folder on the server, for choosing what to sync.
#[derive(Debug, Clone, Serialize)]
pub struct RemoteFolderInfo {
    pub path: String,
    pub role: FolderRole,
    pub synced: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncReport {
    pub account: String,
    pub folders: usize,
    pub fetched: usize,
    pub removed: usize,
    pub seconds: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
}

/// Something changed in the local index; UIs refresh on these.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    SyncStarted {
        account: String,
    },
    SyncFinished {
        account: String,
        fetched: usize,
        removed: usize,
    },
    MessagesChanged,
    DraftsChanged,
    /// An agent did something (see the activity log).
    Activity,
}

/// Messages of one account folder, addressed locally and remotely.
struct Group {
    account: String,
    folder: String,
    local: Vec<MessageId>,
    remote: Vec<String>,
}

pub struct Engine {
    paths: Paths,
    config: RwLock<Config>,
    store: Mutex<Store>,
    secrets: Box<dyn Secrets>,
    /// Logged-in sessions kept for reuse; logins cost several round-trips.
    pool: Mutex<HashMap<String, AnySource>>,
    events: broadcast::Sender<Event>,
    /// Last seen `PRAGMA data_version` (see `check_external_changes`).
    data_version: Mutex<Option<i64>>,
    /// OAuth access tokens per account (the refresh token lives in the keychain).
    tokens: Mutex<HashMap<String, zack_oauth::Tokens>>,
}

impl Engine {
    /// Open with default paths (or `ZACK_HOME`) and the OS keyring.
    pub fn open_default() -> Result<Self> {
        Self::open(Paths::resolve()?, Box::new(KeyringSecrets))
    }

    pub fn open(paths: Paths, secrets: Box<dyn Secrets>) -> Result<Self> {
        let mut config = paths.load_config()?;
        // Configs written before All Mail was synced carry the old default exclude list.
        let old = ["all", "flagged", "[Gmail]/Important"];
        let mut migrated = false;
        for a in &mut config.accounts {
            if a.sync.exclude.iter().map(String::as_str).eq(old) {
                a.sync = Default::default();
                migrated = true;
            }
        }
        if migrated {
            paths.save_config(&config)?;
        }
        let store = Store::open(&paths.db)?;
        Ok(Self {
            paths,
            config: RwLock::new(config),
            store: Mutex::new(store),
            secrets,
            pool: Mutex::new(HashMap::new()),
            events: broadcast::channel(256).0,
            data_version: Mutex::new(None),
            tokens: Mutex::new(HashMap::new()),
        })
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    fn emit(&self, e: Event) {
        let _ = self.events.send(e);
    }

    fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|p| p.into_inner())
    }

    // ------------------------------------------------------------- accounts

    pub fn accounts(&self) -> Vec<AccountConfig> {
        self.config.read().unwrap().accounts.clone()
    }

    pub fn account(&self, id: &str) -> Result<AccountConfig> {
        self.config.read().unwrap().account(id).cloned().ok_or_else(|| Error::not_found(format!("no account {id:?}")))
    }

    pub fn permits(&self, actor: Actor, account: &str, p: Permission) -> Result<()> {
        if actor != Actor::Agent {
            return Ok(());
        }
        let a = self.account(account)?;
        let ok = match p {
            Permission::Read => a.agent.read,
            Permission::Modify => a.agent.modify,
            Permission::Send => a.agent.send,
        };
        if ok {
            Ok(())
        } else {
            Err(Error::denied(format!("agents may not {p:?} on account {account:?}").to_lowercase()))
        }
    }

    /// Accounts an actor may read.
    pub fn readable_accounts(&self, actor: Actor) -> Vec<String> {
        self.accounts().into_iter().filter(|a| actor != Actor::Agent || a.agent.read).map(|a| a.id).collect()
    }

    /// Add or replace an account. `password` (if given) goes to the secret store.
    pub fn save_account(&self, account: AccountConfig, password: Option<&str>) -> Result<()> {
        if account.id.is_empty() || !account.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(Error::config("account id must be non-empty [A-Za-z0-9_-]"));
        }
        if let Some(pw) = password.filter(|_| !account.backend.is_sim()) {
            self.secrets.set(&account.id, pw)?;
        }
        let mut cfg = self.config.write().unwrap();
        cfg.accounts.retain(|a| a.id != account.id);
        cfg.accounts.push(account);
        self.paths.save_config(&cfg)
    }

    pub fn remove_account(&self, id: &str) -> Result<()> {
        self.account(id)?;
        let mut cfg = self.config.write().unwrap();
        cfg.accounts.retain(|a| a.id != id);
        self.paths.save_config(&cfg)?;
        drop(cfg);
        let _ = self.secrets.delete(id);
        self.store().retain_folders(id, &[])?;
        Ok(())
    }

    /// Replace an account's password after checking it works.
    pub async fn set_password(&self, id: &str, password: &str) -> Result<()> {
        let account = self.account(id)?;
        if !Self::auth_of(&account).is_password() {
            return Err(Error::config(format!("{id} signs in through the browser; sign in again instead")));
        }
        self.verify_with(&account, &Credential::Password(password.to_string())).await?;
        self.pool.lock().unwrap().remove(id);
        self.secrets.set(id, password)
    }

    /// Check credentials against IMAP and SMTP without storing anything.
    pub async fn verify_with(&self, account: &AccountConfig, credential: &Credential) -> Result<()> {
        AnySource::connect(account, credential).await?.close().await;
        AnyTransport::new(account, credential)?.verify().await
    }

    /// Add a new account: verify the credentials first, then store config and secret.
    pub async fn add_account(&self, account: AccountConfig, password: &str) -> Result<AccountConfig> {
        if self.account(&account.id).is_ok() {
            return Err(Error::config(format!("an account named {:?} exists", account.id)));
        }
        self.verify_with(&account, &Credential::Password(password.to_string())).await?;
        self.save_account(account.clone(), Some(password))?;
        Ok(account)
    }

    fn auth_of(account: &AccountConfig) -> &AuthMethod {
        const NONE: AuthMethod = AuthMethod::Password;
        account.backend.auth().unwrap_or(&NONE)
    }

    /// What the connectors sign in with: the stored password, or a fresh OAuth access token
    /// (refreshed with the keychain's refresh token when needed; rotated tokens are saved).
    async fn credential(&self, account: &AccountConfig) -> Result<Credential> {
        if account.backend.is_sim() {
            return Ok(Credential::Password(String::new()));
        }
        let provider = match Self::auth_of(account) {
            AuthMethod::Password => return Ok(Credential::Password(self.secrets.get(&account.id)?)),
            AuthMethod::Oauth { provider } => provider.clone(),
        };
        if let Some(t) = self.tokens.lock().unwrap().get(&account.id).filter(|t| t.fresh()) {
            return Ok(Credential::Bearer(t.access_token.clone()));
        }
        let refresh_token = self.secrets.get(&account.id)?;
        let p = zack_oauth::provider(&provider)
            .ok_or_else(|| Error::config(format!("unknown OAuth provider {provider}")))?;
        let tokens = zack_oauth::refresh(&p, &self.oauth_client(&provider)?, &refresh_token).await.map_err(|e| {
            if e.kind == ErrorKind::Auth {
                Error::auth(format!("{}: sign in again ({})", account.id, e.message))
            } else {
                e
            }
        })?;
        if let Some(rt) = tokens.refresh_token.as_deref().filter(|rt| *rt != refresh_token) {
            self.secrets.set(&account.id, rt)?;
        }
        let access = tokens.access_token.clone();
        self.tokens.lock().unwrap().insert(account.id.clone(), tokens);
        Ok(Credential::Bearer(access))
    }

    /// The OAuth app for a provider: from config, or `ZACK_<PROVIDER>_CLIENT_ID` /
    /// `ZACK_<PROVIDER>_CLIENT_SECRET` in the environment.
    pub fn oauth_client(&self, provider: &str) -> Result<zack_oauth::Client> {
        let env = |k: &str| std::env::var(format!("ZACK_{}_{k}", provider.to_ascii_uppercase())).ok();
        if let Some(id) = env("CLIENT_ID") {
            return Ok(zack_oauth::Client { client_id: id, client_secret: env("CLIENT_SECRET") });
        }
        let cfg = self.config.read().unwrap();
        let c = cfg.oauth.get(provider).filter(|c| !c.client_id.trim().is_empty()).ok_or_else(|| {
            Error::config(format!(
                "browser sign-in with {provider} needs a sign-in app; set one up with `zack oauth setup {provider}` or in Settings > Sign-in"
            ))
        })?;
        Ok(zack_oauth::Client { client_id: c.client_id.clone(), client_secret: c.client_secret.clone() })
    }

    /// Which providers have a sign-in app configured.
    pub fn oauth_clients(&self) -> Vec<(String, String)> {
        ["google", "microsoft"]
            .iter()
            .filter_map(|p| self.oauth_client(p).ok().map(|c| (p.to_string(), c.client_id)))
            .collect()
    }

    pub fn set_oauth_client(&self, provider: &str, client: Option<zack_core::config::OAuthClient>) -> Result<()> {
        if zack_oauth::provider(provider).is_none() {
            return Err(Error::config(format!("unknown OAuth provider {provider:?} (google, microsoft)")));
        }
        let mut cfg = self.config.write().unwrap();
        match client {
            Some(c) => cfg.oauth.insert(provider.to_string(), c),
            None => cfg.oauth.remove(provider),
        };
        self.paths.save_config(&cfg)
    }

    /// Start browser sign-in for an address. Open the returned URL, then finish with
    /// [`Engine::oauth_connect`] (new account) or [`Engine::oauth_relogin`].
    pub async fn oauth_begin(&self, provider: &str, email: &str) -> Result<zack_oauth::Pending> {
        let p = zack_oauth::provider(provider)
            .ok_or_else(|| Error::config(format!("unknown OAuth provider {provider}")))?;
        zack_oauth::begin(&p, &self.oauth_client(provider)?, Some(email)).await
    }

    /// Finish connecting a new browser-sign-in account: check the token against IMAP and SMTP,
    /// then store the account and its refresh token.
    pub async fn oauth_connect(
        &self,
        mut account: AccountConfig,
        provider: &str,
        tokens: zack_oauth::Tokens,
    ) -> Result<AccountConfig> {
        if self.account(&account.id).is_ok() {
            return Err(Error::config(format!("an account named {:?} exists", account.id)));
        }
        let Backend::Imap { auth, .. } = &mut account.backend else {
            return Err(Error::config("browser sign-in needs an IMAP account"));
        };
        *auth = AuthMethod::Oauth { provider: provider.to_string() };
        let refresh =
            tokens.refresh_token.clone().ok_or_else(|| Error::auth("the provider returned no refresh token"))?;
        self.verify_with(&account, &Credential::Bearer(tokens.access_token.clone())).await?;
        self.save_account(account.clone(), Some(&refresh))?;
        self.tokens.lock().unwrap().insert(account.id.clone(), tokens);
        Ok(account)
    }

    /// Replace the tokens of an existing browser-sign-in account (after "sign in again").
    pub async fn oauth_relogin(&self, id: &str, tokens: zack_oauth::Tokens) -> Result<()> {
        let account = self.account(id)?;
        let refresh =
            tokens.refresh_token.clone().ok_or_else(|| Error::auth("the provider returned no refresh token"))?;
        self.verify_with(&account, &Credential::Bearer(tokens.access_token.clone())).await?;
        self.secrets.set(id, &refresh)?;
        self.pool.lock().unwrap().remove(id);
        self.tokens.lock().unwrap().insert(id.to_string(), tokens);
        Ok(())
    }

    /// Build an account from an address and optional overrides, using provider presets.
    pub fn account_from(&self, new: NewAccount) -> Result<AccountConfig> {
        use zack_core::providers::{self, Support};
        let preset = match &new.provider {
            Some(p) => Some(providers::by_id(p).ok_or_else(|| Error::config(format!("unknown provider {p:?}")))?),
            None => providers::detect(&new.email),
        };
        if let Some(p) = preset
            && p.support == Support::Planned
            && new.imap.is_none()
        {
            return Err(Error::config(format!("{} can't be connected yet: {}", p.name, p.steps.join(" "))));
        }
        let pick = |given: &Option<String>, preset: Option<providers::Server>, port: u16| match (given, preset) {
            (Some(s), _) => zack_core::config::Endpoint::parse(s, port, false),
            (None, Some(p)) => {
                Ok(zack_core::config::Endpoint { host: p.host.into(), port: p.port, security: p.security })
            }
            (None, None) => Err(Error::config("unknown provider: choose one, or enter the IMAP and SMTP servers")),
        };
        let imap = pick(&new.imap, preset.and_then(|p| p.imap), 993)?;
        let smtp = pick(&new.smtp, preset.and_then(|p| p.smtp), 587)?;
        let id = match new.id.filter(|s| !s.trim().is_empty()) {
            Some(id) => id,
            None => {
                let base = preset.map(|p| p.id.to_string()).unwrap_or_else(|| {
                    new.email.rsplit_once('@').and_then(|(_, d)| d.split('.').next()).unwrap_or("mail").to_string()
                });
                let taken: Vec<String> = self.accounts().into_iter().map(|a| a.id).collect();
                (1..)
                    .map(|n| if n == 1 { base.clone() } else { format!("{base}{n}") })
                    .find(|c| !taken.contains(c))
                    .unwrap()
            }
        };
        Ok(AccountConfig {
            id,
            email: new.email.trim().to_string(),
            name: new.name.filter(|n| !n.trim().is_empty()),
            label: None,
            tone: None,
            signature: None,
            backend: Backend::Imap {
                imap,
                smtp,
                username: new.username,
                save_sent: preset.is_none_or(|p| p.save_sent),
                auth: AuthMethod::Password,
            },
            agent: Default::default(),
            sync: Default::default(),
        })
    }

    pub fn set_policy(&self, id: &str, policy: zack_core::config::AgentPolicy) -> Result<AccountConfig> {
        let mut a = self.account(id)?;
        a.agent = policy;
        self.save_account(a.clone(), None)?;
        Ok(a)
    }

    /// Set the local nickname and accent of an account (None clears them).
    pub fn set_appearance(&self, id: &str, label: Option<String>, tone: Option<String>) -> Result<AccountConfig> {
        const TONES: [&str; 6] = ["blue", "violet", "aqua", "orange", "magenta", "lime"];
        if let Some(t) = &tone
            && !TONES.contains(&t.as_str())
        {
            return Err(Error::config(format!("tone must be one of {}", TONES.join(", "))));
        }
        let mut a = self.account(id)?;
        a.label = label.map(|l| l.trim().to_string()).filter(|l| !l.is_empty());
        a.tone = tone;
        self.save_account(a.clone(), None)?;
        Ok(a)
    }

    /// Put the accounts in this order (as listed in the sidebar, the composer and everywhere).
    /// Ids not given keep their relative order after the given ones; unknown ids are an error.
    pub fn reorder_accounts(&self, ids: &[String]) -> Result<Vec<AccountConfig>> {
        let mut cfg = self.config.write().unwrap();
        if let Some(bad) = ids.iter().find(|id| !cfg.accounts.iter().any(|a| &a.id == *id)) {
            return Err(Error::not_found(format!("no account {bad:?}")));
        }
        let rank = |id: &str| ids.iter().position(|x| x == id).unwrap_or(usize::MAX);
        cfg.accounts.sort_by_key(|a| rank(&a.id)); // stable: the rest keep their order
        self.paths.save_config(&cfg)?;
        Ok(cfg.accounts.clone())
    }

    /// Folders to leave out of sync (paths or roles); takes effect at the next sync, which also
    /// drops an excluded folder's index.
    pub fn set_sync_exclude(&self, id: &str, exclude: Vec<String>) -> Result<AccountConfig> {
        let mut a = self.account(id)?;
        let mut seen = std::collections::BTreeSet::new();
        a.sync.exclude = exclude
            .into_iter()
            .map(|e| e.trim().to_string())
            .filter(|e| !e.is_empty() && seen.insert(e.clone()))
            .collect();
        self.save_account(a.clone(), None)?;
        Ok(a)
    }

    /// Every folder on the server, and whether zack syncs it.
    pub async fn remote_folders(&self, id: &str) -> Result<Vec<RemoteFolderInfo>> {
        let account = self.account(id)?;
        let mut list = self.with_source(&account, |s| Box::pin(async move { s.list_folders().await })).await?;
        list.retain(|f| f.selectable);
        list.sort_by(|a, b| (a.role == FolderRole::Other, &a.path).cmp(&(b.role == FolderRole::Other, &b.path)));
        Ok(list
            .into_iter()
            .map(|f| RemoteFolderInfo { synced: !account.sync.skips(&f.path, f.role), path: f.path, role: f.role })
            .collect())
    }

    /// Drop every cached message body (the index stays; bodies are fetched again when opened).
    pub fn clear_cache(&self) -> Result<usize> {
        self.store().evict(0)
    }

    /// How `zack serve` can be reached (see `ServerConfig`).
    pub fn server_config(&self) -> zack_core::config::ServerConfig {
        self.config.read().unwrap().server.clone()
    }

    pub fn set_server_config(&self, server: zack_core::config::ServerConfig) -> Result<()> {
        if let Some(url) = &server.proxy_url
            && !(url.starts_with("https://") || url.starts_with("http://"))
        {
            return Err(Error::config("the proxy address must start with https:// or http://"));
        }
        let mut cfg = self.config.write().unwrap();
        cfg.server = server;
        self.paths.save_config(&cfg)
    }

    /// Re-read config.toml (another zack process, e.g. the CLI, changed it).
    pub fn reload_config(&self) -> Result<()> {
        let fresh = self.paths.load_config()?;
        *self.config.write().unwrap() = fresh;
        Ok(())
    }

    /// The token remote browsers and the token port require; made on first use and kept in a
    /// file of its own next to the config (never in config.toml).
    pub fn web_token(&self) -> Result<String> {
        let path = self.paths.config.with_file_name("web-token");
        if let Ok(t) = std::fs::read_to_string(&path)
            && !t.trim().is_empty()
        {
            return Ok(t.trim().to_string());
        }
        self.rotate_web_token()
    }

    /// Replace the web token; every remote browser has to sign in again.
    pub fn rotate_web_token(&self) -> Result<String> {
        let path = self.paths.config.with_file_name("web-token");
        let token = zack_oauth::random_token(32)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::config(e.to_string()))?;
        }
        std::fs::write(&path, &token).map_err(|e| Error::config(e.to_string()))?;
        Ok(token)
    }

    pub fn set_cache_budget(&self, max_body_mb: u64) -> Result<()> {
        let mut cfg = self.config.write().unwrap();
        cfg.cache.max_body_mb = max_body_mb.max(16);
        self.paths.save_config(&cfg)?;
        drop(cfg);
        self.evict()
    }

    async fn source(&self, account: &AccountConfig) -> Result<AnySource> {
        AnySource::connect(account, &self.credential(account).await?).await
    }

    /// Run `op` on a session for `account`, reusing a pooled one. A pooled session that
    /// fails is assumed stale (servers drop idle connections) and the op is retried once
    /// on a fresh connection.
    async fn with_source<T: Send>(
        &self,
        account: &AccountConfig,
        op: impl for<'a> Fn(&'a mut AnySource) -> BoxFuture<'a, Result<T>> + Send + Sync,
    ) -> Result<T> {
        let pooled = self.pool.lock().unwrap().remove(&account.id);
        if let Some(mut src) = pooled {
            match op(&mut src).await {
                Ok(v) => {
                    self.pool.lock().unwrap().insert(account.id.clone(), src);
                    return Ok(v);
                }
                Err(e) if matches!(e.kind, ErrorKind::NotFound | ErrorKind::Config | ErrorKind::Denied) => {
                    self.pool.lock().unwrap().insert(account.id.clone(), src);
                    return Err(e);
                }
                Err(e) => tracing::debug!("pooled session for {} failed ({e}); reconnecting", account.id),
            }
        }
        let mut src = self.source(account).await?;
        let v = op(&mut src).await?;
        self.pool.lock().unwrap().insert(account.id.clone(), src);
        Ok(v)
    }

    /// Log out all pooled sessions (call before exit or after idling).
    pub async fn close_sessions(&self) {
        let sessions: Vec<_> = self.pool.lock().unwrap().drain().map(|(_, s)| s).collect();
        for s in sessions {
            s.close().await;
        }
    }

    async fn transport(&self, account: &AccountConfig) -> Result<AnyTransport> {
        AnyTransport::new(account, &self.credential(account).await?)
    }

    /// Log in to every protocol endpoint of an account without changing anything.
    pub async fn verify(&self, id: &str) -> Result<()> {
        let account = self.account(id)?;
        self.source(&account).await?.close().await;
        self.transport(&account).await?.verify().await
    }

    // ------------------------------------------------------------- sync

    pub async fn sync(&self, account: Option<&str>, opts: &SyncOptions) -> Result<Vec<SyncReport>> {
        let accounts = match account {
            Some(id) => vec![self.account(id)?],
            None => self.accounts(),
        };
        let jobs = accounts.iter().map(|a| self.sync_account(a, opts));
        let reports = futures::future::join_all(jobs).await;
        self.run_hooks().await;
        Ok(reports)
    }

    async fn sync_account(&self, account: &AccountConfig, opts: &SyncOptions) -> SyncReport {
        self.emit(Event::SyncStarted { account: account.id.clone() });
        let started = Instant::now();
        let mut report = SyncReport {
            account: account.id.clone(),
            folders: 0,
            fetched: 0,
            removed: 0,
            seconds: 0.0,
            errors: vec![],
        };
        if let Err(e) = self.sync_account_inner(account, opts, &mut report).await {
            report.errors.push(e.to_string());
        }
        report.seconds = started.elapsed().as_secs_f32();
        self.emit(Event::SyncFinished {
            account: account.id.clone(),
            fetched: report.fetched,
            removed: report.removed,
        });
        report
    }

    async fn sync_account_inner(
        &self,
        account: &AccountConfig,
        opts: &SyncOptions,
        report: &mut SyncReport,
    ) -> Result<()> {
        // Reuse a pooled session if it still answers; LIST doubles as the liveness check.
        let pooled = self.pool.lock().unwrap().remove(&account.id);
        let (mut src, remote) = match pooled {
            Some(mut s) => match s.list_folders().await {
                Ok(remote) => (s, remote),
                Err(_) => {
                    let mut s = self.source(account).await?;
                    let remote = s.list_folders().await?;
                    (s, remote)
                }
            },
            None => {
                let mut s = self.source(account).await?;
                let remote = s.list_folders().await?;
                (s, remote)
            }
        };
        let mut folders = Vec::new();
        {
            let store = self.store();
            let wanted: Vec<_> =
                remote.iter().filter(|f| f.selectable && !account.sync.skips(&f.path, f.role)).collect();
            for f in &wanted {
                folders.push((store.upsert_folder(&account.id, &f.path, f.role)?, f.path.clone()));
            }
            store.retain_folders(&account.id, &wanted.iter().map(|f| f.path.clone()).collect::<Vec<_>>())?;
        }
        for (folder_id, path) in folders {
            let cursor = self.store().folder_cursor(folder_id)?;
            let mut sink = |batch| {
                let stats = self.store().apply(folder_id, batch)?;
                report.fetched += stats.upserted;
                report.removed += stats.removed;
                Ok(())
            };
            match src.sync_folder(&path, cursor.as_deref(), opts, &mut sink).await {
                Ok(new_cursor) => self.store().set_folder_cursor(folder_id, &new_cursor)?,
                Err(e) if e.kind == zack_core::error::ErrorKind::Network => return Err(e),
                Err(e) => report.errors.push(format!("{path}: {}", e.message)),
            }
            if let Err(e) = self.backfill_lists(&mut src, folder_id, &path).await {
                tracing::debug!(%path, "list header backfill: {e}");
            }
            report.folders += 1;
        }
        self.pool.lock().unwrap().insert(account.id.clone(), src);
        self.evict()?;
        Ok(())
    }

    /// Read mailing-list headers of recent mail indexed before zack kept them (a few hundred
    /// per folder and sync, header blocks only), so follow-ups and senders can tell lists from
    /// people.
    async fn backfill_lists(&self, src: &mut AnySource, folder_id: i64, path: &str) -> Result<()> {
        let todo = self.store().unchecked_lists(folder_id, now() - 45 * 86400, 300)?;
        if todo.is_empty() {
            return Ok(());
        }
        let rids: Vec<String> = todo.iter().map(|(_, r)| r.clone()).collect();
        let headers = src.fetch_headers(path, &rids).await?;
        let facts: Vec<_> = todo
            .iter()
            .filter_map(|(id, rid)| {
                let (_, h) = headers.iter().find(|(r, _)| r == rid)?;
                let p = zack_mime::parse(h);
                Some((*id, p.bulk, p.list_unsubscribe, p.one_click))
            })
            .collect();
        self.store().set_list_facts(&facts)
    }

    // ------------------------------------------------------------- reading

    pub fn folders(&self, account: Option<&str>) -> Result<Vec<Folder>> {
        self.store().folders(account)
    }

    /// List from the index. When a folder listing runs past what is cached and the server
    /// has older mail, that mail is fetched first (on-demand history).
    pub async fn list(&self, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        let rows = self.store().list(q)?;
        let want = q.offset + if q.limit == 0 { 50 } else { q.limit };
        if rows.len() >= q.limit.max(1) || q.unread || q.flagged {
            return Ok(rows);
        }
        let Some(folder) = &q.folder else { return Ok(rows) };
        let mut fetched = 0;
        for f in self.resolve(q.account.as_deref(), folder)? {
            let have = self.store().folder_count(f.id)?;
            if f.history_complete || have >= want {
                continue;
            }
            fetched += self.load_older(&f, want - have + 100).await?;
        }
        if fetched == 0 { Ok(rows) } else { self.store().list(q) }
    }

    fn resolve(&self, account: Option<&str>, folder: &str) -> Result<Vec<zack_store::FolderRef>> {
        let accounts = match account {
            Some(a) => vec![a.to_string()],
            None => self.accounts().into_iter().map(|a| a.id).collect(),
        };
        let store = self.store();
        let mut out = Vec::new();
        for a in accounts {
            if let Some(f) = store.find_folder(&a, folder)? {
                out.push(f);
            }
        }
        Ok(out)
    }

    /// Fetch up to `count` messages older than the synced range of a folder.
    async fn load_older(&self, f: &zack_store::FolderRef, count: usize) -> Result<usize> {
        let Some(cursor) = self.store().folder_cursor(f.id)? else { return Ok(0) };
        let account = self.account(&f.account)?;
        let (path, folder_id) = (f.path.clone(), f.id);
        let (cursor, n) = self
            .with_source(&account, |s| {
                let (path, cursor) = (path.clone(), cursor.clone());
                Box::pin(async move {
                    let mut batches = Vec::new();
                    let mut sink = |b| {
                        batches.push(b);
                        Ok(())
                    };
                    let r = s.fetch_older(&path, &cursor, count, &mut sink).await?;
                    Ok((r, batches))
                })
            })
            .await
            .map(|((cursor, n), batches)| {
                let mut store = self.store();
                for b in batches {
                    let _ = store.apply(folder_id, b);
                }
                (cursor, n)
            })?;
        let store = self.store();
        store.set_folder_cursor(folder_id, &cursor)?;
        if n == 0 {
            store.set_history_complete(folder_id, true)?;
        }
        Ok(n)
    }

    /// Search the servers (all mail, not just what is indexed), add the hits to the index and
    /// return them newest first. Accounts are searched in parallel; within an account, folders
    /// share one connection. Folders that are empty locally are skipped (the index holds the
    /// newest mail of every folder, so an empty local folder is empty on the server too).
    pub async fn search_remote(&self, text: &str, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        let folders: Vec<zack_store::FolderRef> = match &q.folder {
            Some(f) => self.resolve(q.account.as_deref(), f)?,
            None => self
                .store()
                .folder_refs(q.account.as_deref())?
                .into_iter()
                .filter(|f| !matches!(f.role, FolderRole::Junk | FolderRole::Trash))
                .collect(),
        };
        let folders: Vec<_> = {
            let store = self.store();
            folders.into_iter().filter(|f| store.folder_count(f.id).map_or(true, |n| n > 0)).collect()
        };
        let limit = if q.limit == 0 { 50 } else { q.limit };
        let mut accounts: Vec<String> = folders.iter().map(|f| f.account.clone()).collect();
        accounts.dedup();
        let per_account = accounts.iter().map(|acc| {
            let mine: Vec<_> = folders.iter().filter(|f| &f.account == acc).cloned().collect();
            self.search_account(acc, mine, text, limit)
        });
        let mut ids = Vec::new();
        for r in futures::future::join_all(per_account).await {
            ids.extend(r?);
        }
        let store = self.store();
        let mut out: Vec<MessageSummary> = ids.iter().filter_map(|id| store.summary(*id).ok().flatten()).collect();
        out.sort_by(|a, b| b.date.cmp(&a.date));
        out.truncate(limit);
        Ok(out)
    }

    /// Search some folders of one account; returns local ids of the hits (fetching unknown ones).
    async fn search_account(
        &self,
        account: &str,
        folders: Vec<zack_store::FolderRef>,
        text: &str,
        limit: usize,
    ) -> Result<Vec<MessageId>> {
        let acc = self.account(account)?;
        let mut ids = Vec::new();
        for f in folders {
            let (path, text) = (f.path.clone(), text.to_string());
            let hits = self
                .with_source(&acc, |s| {
                    let (path, text) = (path.clone(), text.clone());
                    Box::pin(async move { s.search(&path, &text, limit).await })
                })
                .await?;
            if hits.is_empty() {
                continue;
            }
            let missing: Vec<String> = {
                let store = self.store();
                hits.iter()
                    .filter(|h| store.ids_for(f.id, std::slice::from_ref(h)).map_or(true, |v| v.is_empty()))
                    .cloned()
                    .collect()
            };
            if !missing.is_empty() {
                let found = self
                    .with_source(&acc, |s| {
                        let (path, missing) = (path.clone(), missing.clone());
                        Box::pin(async move { s.fetch_summaries(&path, &missing).await })
                    })
                    .await?;
                self.store().apply(f.id, zack_core::source::SyncBatch::Extra(found))?;
            }
            ids.extend(self.store().ids_for(f.id, &hits)?);
        }
        Ok(ids)
    }

    /// One message's summary, if it exists.
    pub fn summary(&self, id: MessageId) -> Result<Option<MessageSummary>> {
        self.store().summary(id)
    }

    /// The conversation a message belongs to, oldest first.
    pub fn thread(&self, id: MessageId) -> Result<Vec<MessageSummary>> {
        self.store().thread(id)
    }

    fn evict(&self) -> Result<()> {
        let budget = self.config.read().unwrap().cache.max_body_mb * 1024 * 1024;
        self.store().evict(budget)?;
        Ok(())
    }

    /// (cached bodies, cached bytes, indexed messages, budget bytes)
    pub fn cache_stats(&self) -> Result<serde_json::Value> {
        let (bodies, bytes, messages) = self.store().cache_stats()?;
        let budget = self.config.read().unwrap().cache.max_body_mb * 1024 * 1024;
        Ok(serde_json::json!({ "bodies": bodies, "bytes": bytes, "messages": messages, "budget": budget }))
    }

    /// Sync one folder (path or role) of one account, e.g. after a push notification. New
    /// mail runs the custom inboxes' rules.
    pub async fn sync_folder(&self, account: &str, folder: &str) -> Result<SyncReport> {
        self.sync_folder_inner(account, folder, true, SyncOptions::default()).await
    }

    /// Boxed as `Send` explicitly: rules (run here) move mail, and a move syncs its destination
    /// through here again, which makes the future's type recursive.
    fn sync_folder_inner<'a>(
        &'a self,
        account: &'a str,
        folder: &'a str,
        hooks: bool,
        opts: SyncOptions,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<SyncReport>> + Send + 'a>> {
        Box::pin(async move {
            let acc = self.account(account)?;
            let f = self
                .store()
                .find_folder(account, folder)?
                .ok_or_else(|| Error::not_found(format!("no folder {folder:?} in {account}")))?;
            let started = Instant::now();
            let cursor = self.store().folder_cursor(f.id)?;

            let (new_cursor, batches) = self
                .with_source(&acc, |s| {
                    let (path, cursor, opts) = (f.path.clone(), cursor.clone(), opts.clone());
                    Box::pin(async move {
                        let mut batches = Vec::new();
                        let mut sink = |b| {
                            batches.push(b);
                            Ok(())
                        };
                        let c = s.sync_folder(&path, cursor.as_deref(), &opts, &mut sink).await?;
                        Ok((c, batches))
                    })
                })
                .await?;
            let mut report = SyncReport {
                account: account.into(),
                folders: 1,
                fetched: 0,
                removed: 0,
                seconds: 0.0,
                errors: vec![],
            };
            {
                let mut store = self.store();
                for b in batches {
                    let st = store.apply(f.id, b)?;
                    report.fetched += st.upserted;
                    report.removed += st.removed;
                }
                store.set_folder_cursor(f.id, &new_cursor)?;
            }
            report.seconds = started.elapsed().as_secs_f32();
            if hooks && report.fetched > 0 {
                self.run_hooks().await;
            }
            self.emit(Event::SyncFinished {
                account: account.into(),
                fetched: report.fetched,
                removed: report.removed,
            });
            Ok(report)
        })
    }

    /// Wait on a dedicated connection until `folder` changes (IMAP IDLE) or `timeout`.
    pub async fn watch(&self, account: &str, folder: &str, timeout: std::time::Duration) -> Result<bool> {
        let acc = self.account(account)?;
        let path = self
            .store()
            .find_folder(account, folder)?
            .map(|f| f.path)
            .ok_or_else(|| Error::not_found(format!("no folder {folder:?} in {account}")))?;
        let src = self.source(&acc).await?;
        let (src, changed) = src.idle(&path, timeout).await?;
        src.close().await;
        Ok(changed)
    }

    pub fn search(&self, text: &str, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        self.store().search(text, q)
    }

    /// Make sure the full message is stored locally, fetching it if needed.
    async fn ensure_body(&self, id: MessageId) -> Result<()> {
        let r = self.store().message_ref(id)?.ok_or_else(|| Error::not_found(format!("message {id}")))?;
        if !r.complete {
            let account = self.account(&r.account)?;
            let raw = self
                .with_source(&account, |s| {
                    let (folder, rid) = (r.folder.clone(), r.remote_id.clone());
                    Box::pin(async move { s.fetch_raw(&folder, &rid).await })
                })
                .await?;
            self.store().complete_message(id, &raw)?;
            self.evict()?;
        }
        Ok(())
    }

    /// Message detail; fetches the body from the provider on first read.
    pub async fn read(&self, id: MessageId, mark_seen: bool) -> Result<MessageDetail> {
        self.ensure_body(id).await?;
        if mark_seen {
            self.set_flags(&[id], Flags::SEEN, true).await?;
        }
        self.store().detail(id)?.ok_or_else(|| Error::not_found(format!("message {id}")))
    }

    /// The HTML body, if any.
    pub async fn html(&self, id: MessageId) -> Result<Option<String>> {
        self.ensure_body(id).await?;
        Ok(zack_mime::html_body(&self.raw(id)?))
    }

    /// Decoded attachment: (bytes, file name, MIME type).
    pub async fn attachment(&self, id: MessageId, index: usize) -> Result<(Vec<u8>, Option<String>, String)> {
        self.ensure_body(id).await?;
        zack_mime::attachment(&self.raw(id)?, index)
            .ok_or_else(|| Error::not_found(format!("attachment {index} of message {id}")))
    }

    /// Re-parse all stored mail (after parser improvements).
    pub fn reindex(&self, progress: impl FnMut(usize, usize)) -> Result<usize> {
        let n = self.store().reindex(progress)?;
        self.emit(Event::MessagesChanged);
        Ok(n)
    }

    pub fn raw(&self, id: MessageId) -> Result<Vec<u8>> {
        self.store().raw(id)?.ok_or_else(|| Error::not_found(format!("message {id}")))
    }

    pub fn message_account(&self, id: MessageId) -> Result<String> {
        Ok(self.store().message_ref(id)?.ok_or_else(|| Error::not_found(format!("message {id}")))?.account)
    }

    // ------------------------------------------------------------- changes

    /// Group message ids by (account, folder) so each group is one provider round-trip.
    fn group(&self, ids: &[MessageId]) -> Result<Vec<Group>> {
        let store = self.store();
        let mut groups: Vec<Group> = Vec::new();
        for id in ids {
            let r = store.message_ref(*id)?.ok_or_else(|| Error::not_found(format!("message {id}")))?;
            match groups.iter_mut().find(|g| g.account == r.account && g.folder == r.folder) {
                Some(g) => {
                    g.local.push(r.id);
                    g.remote.push(r.remote_id);
                }
                None => groups.push(Group {
                    account: r.account,
                    folder: r.folder,
                    local: vec![r.id],
                    remote: vec![r.remote_id],
                }),
            }
        }
        Ok(groups)
    }

    /// Groups per account: each account has its own connection, so accounts run in parallel.
    fn by_account(groups: Vec<Group>) -> Vec<Vec<Group>> {
        let mut out: Vec<Vec<Group>> = vec![];
        for g in groups {
            match out.iter_mut().find(|v| v[0].account == g.account) {
                Some(v) => v.push(g),
                None => out.push(vec![g]),
            }
        }
        out
    }

    pub async fn set_flags(&self, ids: &[MessageId], flags: Flags, on: bool) -> Result<()> {
        let jobs = Self::by_account(self.group(ids)?).into_iter().map(|groups| async move {
            for Group { account, folder, local, remote } in groups {
                self.with_source(&self.account(&account)?, |s| {
                    let (folder, remote) = (folder.clone(), remote.clone());
                    Box::pin(async move { s.set_flags(&folder, &remote, flags, on).await })
                })
                .await?;
                self.store().set_flags(&local, flags, on)?;
            }
            Ok::<_, Error>(())
        });
        let results = futures::future::join_all(jobs).await;
        self.emit(Event::MessagesChanged);
        results.into_iter().collect::<Result<Vec<()>>>().map(|_| ())
    }

    /// Move messages to a folder given by path or role (`archive`, `trash`, ...).
    /// Targets that are not synced locally (Gmail's All Mail for `archive`) are resolved
    /// against the server's folder list.
    pub async fn move_to(&self, ids: &[MessageId], target: &str) -> Result<()> {
        let jobs = Self::by_account(self.group(ids)?).into_iter().map(|groups| async move {
            for Group { account, folder, local, remote } in groups {
                let acc = self.account(&account)?;
                let known = self.store().find_folder(&account, target)?.map(|f| f.path);
                let dest = match known {
                    Some(path) => path,
                    None => self.remote_folder(&acc, target).await?,
                };
                self.with_source(&acc, |s| {
                    let (folder, remote, dest) = (folder.clone(), remote.clone(), dest.clone());
                    Box::pin(async move { s.move_to(&folder, &remote, &dest).await })
                })
                .await?;
                // The moved copies get new ids at the destination: index them now so lists,
                // views and queries agree right away (best effort; the next sync catches up).
                self.store().delete_messages(&local)?;
                let indexed = self.store().find_folder(&account, &dest)?.is_some();
                // Summaries only: bodies are fetched again when opened.
                let opts = SyncOptions { body_window: 0, ..Default::default() };
                if indexed && let Err(e) = self.sync_folder_inner(&account, &dest, false, opts).await {
                    tracing::debug!(%account, %dest, "sync after move: {e}");
                }
            }
            Ok::<_, Error>(())
        });
        let results = futures::future::join_all(jobs).await;
        self.emit(Event::MessagesChanged);
        results.into_iter().collect::<Result<Vec<()>>>().map(|_| ())
    }

    /// Find a folder on the server by path or role. `archive` falls back to the
    /// all-mail folder, which is how Gmail archives.
    async fn remote_folder(&self, account: &AccountConfig, target: &str) -> Result<String> {
        let folders = self.with_source(account, |s| Box::pin(async move { s.list_folders().await })).await?;
        let role = FolderRole::parse(target);
        let pick = |r: FolderRole| folders.iter().find(|f| f.role == r).map(|f| f.path.clone());
        let found = folders
            .iter()
            .find(|f| f.path.eq_ignore_ascii_case(target))
            .map(|f| f.path.clone())
            .or_else(|| role.and_then(pick))
            .or_else(|| (role == Some(FolderRole::Archive)).then(|| pick(FolderRole::All)).flatten());
        match found {
            Some(path) => Ok(path),
            // No archive anywhere (Exchange): create one, as Thunderbird and Outlook do.
            None if role == Some(FolderRole::Archive) => {
                self.with_source(account, |s| Box::pin(async move { s.create_folder("Archive").await })).await?;
                self.store().upsert_folder(&account.id, "Archive", FolderRole::Archive)?;
                Ok("Archive".into())
            }
            None => Err(Error::not_found(format!("no folder {target:?} in {}", account.id))),
        }
    }

    // ------------------------------------------------------------- drafts & sending

    pub fn create_draft(&self, mut c: Compose, actor: Actor) -> Result<Draft> {
        let account = self.account(&c.account)?;
        if let Some(rid) = c.reply_to_id {
            let original = self.store().detail(rid)?.ok_or_else(|| Error::not_found(format!("message {rid}")))?;
            compose::fill_reply(&mut c, &original, &account);
        }
        if c.to.is_empty() && c.cc.is_empty() && c.bcc.is_empty() {
            return Err(Error::config("draft needs at least one recipient"));
        }
        let origin = agentic::actor_name(actor);
        let d = self.store().insert_draft(&c, origin)?;
        if actor != Actor::Human {
            let what = match (c.reply_to_id, c.forward_id) {
                (Some(_), _) => "drafted a reply",
                (_, Some(_)) => "drafted a forward",
                _ => "drafted a message",
            };
            let mut item = serde_json::json!({ "draft": d.id, "to": c.to, "subject": c.subject });
            // Bind first: a guard in the `if let` would be held through the body (deadlock).
            let thread = c.reply_to_id.and_then(|rid| self.store().thread_ref(rid).ok());
            if let Some(t) = thread {
                item = self.thread_item(&t);
                item["draft"] = serde_json::json!(d.id);
                item["to"] = serde_json::json!(c.to);
            }
            self.log(
                actor,
                "draft",
                Some(&c.account),
                &format!("{what} to {}: “{}”", c.to.join(", "), c.subject),
                Some(agentic::Undo::Draft { id: d.id }),
                vec![item],
            );
        }
        self.emit(Event::DraftsChanged);
        Ok(d)
    }

    /// Replace a pending draft's content (the composer autosaves through this).
    pub fn update_draft(&self, id: i64, c: Compose, actor: Actor) -> Result<Draft> {
        self.account(&c.account)?;
        if actor == Actor::Agent {
            self.permits(actor, &c.account, Permission::Read)?;
        }
        let d = self.store().update_draft(id, &c)?.ok_or_else(|| Error::not_found(format!("draft {id}")))?;
        if d.status == DraftStatus::Sent {
            return Err(Error::config(format!("draft {id} was already sent")));
        }
        self.emit(Event::DraftsChanged);
        Ok(d)
    }

    fn uploads_dir(&self) -> std::path::PathBuf {
        self.paths.db.with_file_name("uploads")
    }

    /// Keep a file for attaching; returns its reference for `Compose::attachments`.
    pub fn save_upload(&self, name: &str, mime: &str, bytes: &[u8]) -> Result<zack_core::model::Upload> {
        let dir = self.uploads_dir();
        std::fs::create_dir_all(&dir).map_err(|e| Error::store(e.to_string()))?;
        let id = zack_oauth::random_token(12)?;
        std::fs::write(dir.join(&id), bytes).map_err(|e| Error::store(e.to_string()))?;
        let name: String = name.chars().filter(|c| !c.is_control() && !matches!(c, '/' | '\\')).collect();
        let up = zack_core::model::Upload {
            id: id.clone(),
            name: if name.trim().is_empty() { "attachment".into() } else { name },
            mime: if mime.is_empty() { "application/octet-stream".into() } else { mime.into() },
            size: bytes.len() as u64,
        };
        let meta = serde_json::to_vec(&up).map_err(|e| Error::other(e.to_string()))?;
        std::fs::write(dir.join(format!("{id}.json")), meta).map_err(|e| Error::store(e.to_string()))?;
        Ok(up)
    }

    /// An uploaded file: (bytes, name, mime).
    pub fn upload(&self, id: &str) -> Result<compose::FileAttachment> {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(Error::config("bad upload id"));
        }
        let dir = self.uploads_dir();
        let meta: zack_core::model::Upload = std::fs::read(dir.join(format!("{id}.json")))
            .ok()
            .and_then(|m| serde_json::from_slice(&m).ok())
            .ok_or_else(|| Error::not_found(format!("upload {id}")))?;
        let bytes = std::fs::read(dir.join(id)).map_err(|_| Error::not_found(format!("upload {id}")))?;
        Ok((bytes, Some(meta.name), meta.mime))
    }

    fn drop_uploads(&self, ups: &[zack_core::model::Upload]) {
        let dir = self.uploads_dir();
        for u in ups {
            let _ = std::fs::remove_file(dir.join(&u.id));
            let _ = std::fs::remove_file(dir.join(format!("{}.json", u.id)));
        }
    }

    pub fn set_signature(&self, id: &str, signature: Option<String>) -> Result<AccountConfig> {
        let mut a = self.account(id)?;
        a.signature = signature.filter(|s| !s.trim().is_empty());
        self.save_account(a.clone(), None)?;
        Ok(a)
    }

    pub fn drafts(&self, status: Option<DraftStatus>) -> Result<Vec<Draft>> {
        self.store().drafts(status)
    }

    pub fn draft(&self, id: i64) -> Result<Draft> {
        self.store().draft(id)?.ok_or_else(|| Error::not_found(format!("draft {id}")))
    }

    pub fn delete_draft(&self, id: i64) -> Result<()> {
        if !self.store().delete_draft(id)? {
            return Err(Error::not_found(format!("draft {id}")));
        }
        self.emit(Event::DraftsChanged);
        Ok(())
    }

    /// Send a pending draft. Agents need the account's `agent.send` permission;
    /// otherwise the draft stays pending for a human.
    pub async fn send_draft(&self, id: i64, actor: Actor) -> Result<Draft> {
        let draft = self.draft(id)?;
        if draft.status == DraftStatus::Sent {
            return Err(Error::config(format!("draft {id} was already sent")));
        }
        let account = self.account(&draft.compose.account)?;
        self.permits(actor, &account.id, Permission::Send)
            .map_err(|e| Error::denied(format!("{}; draft {id} awaits a human: `zack draft send {id}`", e.message)))?;

        let original = match draft.compose.reply_to_id {
            Some(rid) => self.store().detail(rid)?,
            None => None,
        };
        let mut files = match draft.compose.forward_id {
            Some(fid) => {
                self.ensure_body(fid).await?;
                zack_mime::attachments(&self.raw(fid)?)
            }
            None => vec![],
        };
        for up in &draft.compose.attachments {
            files.push(self.upload(&up.id)?);
        }
        let built = compose::build(&draft.compose, &account, original.as_ref(), &files)?;

        let result = async {
            self.transport(&account).await?.send(&account.email, &built.recipients, &built.raw).await?;
            if let Backend::Imap { save_sent: true, .. } = account.backend {
                let sent = self.store().find_folder(&account.id, FolderRole::Sent.as_str())?;
                if let Some(sent) = sent {
                    let res = self
                        .with_source(&account, |s| {
                            let (path, raw) = (sent.path.clone(), built.raw.clone());
                            Box::pin(async move { s.append(&path, &raw, Flags::SEEN).await })
                        })
                        .await;
                    if let Err(e) = res {
                        tracing::warn!("sent, but saving to {} failed: {e}", sent.path);
                    }
                }
            }
            Ok::<_, Error>(())
        }
        .await;

        self.emit(Event::DraftsChanged);
        match result {
            Ok(()) => {
                self.store().set_draft_status(id, DraftStatus::Sent, None)?;
                self.drop_uploads(&draft.compose.attachments);
                if let Some(rid) = draft.compose.reply_to_id {
                    let _ = self.set_flags(&[rid], Flags::ANSWERED, true).await;
                }
            }
            Err(e) => {
                self.store().set_draft_status(id, DraftStatus::Failed, Some(&e.message))?;
                return Err(e);
            }
        }
        self.draft(id)
    }
}

#[cfg(test)]
mod tests;
