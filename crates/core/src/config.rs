//! Account configuration. Secrets are never stored here; see the engine's secret store.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default, rename = "account")]
    pub accounts: Vec<AccountConfig>,
    #[serde(default)]
    pub cache: CacheConfig,
    /// OAuth app registrations for browser sign-in, by provider (`google`, `microsoft`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub oauth: std::collections::BTreeMap<String, OAuthClient>,
    #[serde(default)]
    pub server: ServerConfig,
    /// Custom inboxes shown in the sidebar.
    #[serde(default, rename = "view", skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<View>,
    /// Updates of the desktop app.
    #[serde(default)]
    pub update: UpdateConfig,
}

/// Which builds the desktop app updates to.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateChannel {
    /// The latest release.
    #[default]
    Stable,
    /// The latest state of `main` that passed its checks.
    Dev,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateConfig {
    #[serde(default)]
    pub channel: UpdateChannel,
    /// Look for updates while the app runs (asks GitHub; nothing about you is sent).
    #[serde(default = "on")]
    pub auto: bool,
}

fn on() -> bool {
    true
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self { channel: UpdateChannel::Stable, auto: true }
    }
}

/// A custom inbox: mail about one project, company or topic, across accounts. A conversation
/// belongs to it when it matches `query`, or when it carries the view's tag (its `id`), which
/// is how agents (or the user) file mail a query can't describe.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct View {
    /// Short name, also the tag that files a conversation here (e.g. `atlas`).
    pub id: String,
    /// Shown in the sidebar (e.g. "Atlas project").
    pub name: String,
    /// What belongs here, in plain language: agents read it to decide what to tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Mail that belongs here automatically (the query language, e.g.
    /// `from:atlas-systems.example OR subject:atlas`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Only these accounts (empty: all).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<String>,
    /// Accent in the sidebar: blue, violet, aqua, orange, magenta or lime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    /// What happens to new mail matching `query` when it arrives.
    #[serde(default, skip_serializing_if = "ViewHook::is_empty")]
    pub on_new: ViewHook,
}

/// Actions on new mail that matches a view's query (a rule). Logged like agent actions.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ViewHook {
    /// Tag it with the view's tag.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tag: bool,
    /// Archive it: it skips the inbox and lives in the view.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_inbox: bool,
    /// Mark it read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mark_read: bool,
}

impl ViewHook {
    pub fn is_empty(&self) -> bool {
        !self.tag && !self.skip_inbox && !self.mark_read
    }
}

/// How `zack serve` can be reached. This machine always gets `127.0.0.1:port`; the other ways
/// each have a listener of their own (see the web crate), so a request's trust never depends on
/// headers a proxy might forward.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServerConfig {
    /// The local port. Tailscale uses port + 1 and the token port (proxy, LAN) port + 2.
    pub port: u16,
    /// Publish over Tailscale with `tailscale serve` (HTTPS, tailnet members only).
    pub tailscale: bool,
    /// The HTTPS port on the tailnet name.
    pub tailscale_https_port: u16,
    /// Tailnet logins let in without a token; empty means this device's owner.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tailscale_users: Vec<String>,
    /// Listen on every network interface (token required).
    pub lan: bool,
    /// The public address of your own reverse proxy, which forwards to 127.0.0.1:port+2
    /// (token required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 7333,
            tailscale: false,
            tailscale_https_port: 443,
            tailscale_users: vec![],
            lan: false,
            proxy_url: None,
        }
    }
}

impl ServerConfig {
    pub fn tailscale_port(&self) -> u16 {
        self.port.wrapping_add(1)
    }
    pub fn remote_port(&self) -> u16 {
        self.port.wrapping_add(2)
    }
}

/// An OAuth app registration (Google Cloud "Desktop app" client, Microsoft Entra public client).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OAuthClient {
    pub client_id: String,
    /// Google issues one even for desktop apps; it is not confidential there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
}

/// The local store is a cache: message bodies beyond this budget are evicted (least recently
/// used first) and fetched again when opened. Metadata and the search index are kept.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheConfig {
    #[serde(default = "default_cache_mb")]
    pub max_body_mb: u64,
}

fn default_cache_mb() -> u64 {
    256
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self { max_body_mb: default_cache_mb() }
    }
}

impl Config {
    pub fn account(&self, id: &str) -> Option<&AccountConfig> {
        self.accounts.iter().find(|a| a.id == id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AccountConfig {
    /// Short local identifier, e.g. `work` or `uni`.
    pub id: String,
    /// Primary address used as sender.
    pub email: String,
    /// Display name used as sender.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the user calls this account in zack (e.g. "Uni"); never sent anywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Accent for this account in the UI: blue, violet, aqua, orange, magenta or lime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    /// Signature (markdown) added to new messages from this account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    pub backend: Backend,
    #[serde(default)]
    pub agent: AgentPolicy,
    #[serde(default)]
    pub sync: SyncPolicy,
}

/// Which folders to mirror locally.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SyncPolicy {
    /// Folder paths or roles to skip. Defaults skip virtual folders that only repeat messages
    /// stored elsewhere (Gmail's Starred and Important). Gmail's All Mail is synced: its copies
    /// of messages in other folders are hidden, the rest is the archive.
    #[serde(default = "default_exclude")]
    pub exclude: Vec<String>,
}

fn default_exclude() -> Vec<String> {
    vec!["flagged".into(), "[Gmail]/Important".into()]
}

impl Default for SyncPolicy {
    fn default() -> Self {
        Self { exclude: default_exclude() }
    }
}

impl SyncPolicy {
    pub fn skips(&self, path: &str, role: crate::model::FolderRole) -> bool {
        self.exclude.iter().any(|e| e == path || e.eq_ignore_ascii_case(role.as_str()))
    }
}

/// How an account talks to its provider. New protocols (Gmail API, Graph, JMAP)
/// become new variants here plus a connector crate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Backend {
    Imap {
        imap: Endpoint,
        smtp: Endpoint,
        /// Login name; defaults to the account email.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        username: Option<String>,
        /// Append sent mail to the Sent folder (disable for Gmail, which does it itself).
        #[serde(default = "yes")]
        save_sent: bool,
        /// How zack signs in.
        #[serde(default, skip_serializing_if = "AuthMethod::is_password")]
        auth: AuthMethod,
    },
    /// A simulated mail server in a local file (development and benchmarks; `zack dev seed`).
    Sim {
        /// Path of the simulation file.
        server: String,
        /// Simulated network round trip per server operation.
        #[serde(default, skip_serializing_if = "is_zero")]
        latency_ms: u32,
    },
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

impl Backend {
    /// How the account signs in; None for simulated accounts (no credentials).
    pub fn auth(&self) -> Option<&AuthMethod> {
        match self {
            Backend::Imap { auth, .. } => Some(auth),
            Backend::Sim { .. } => None,
        }
    }

    pub fn is_sim(&self) -> bool {
        matches!(self, Backend::Sim { .. })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum AuthMethod {
    /// A password or app password, kept in the OS keychain.
    #[default]
    Password,
    /// Browser sign-in; the keychain holds the refresh token.
    Oauth { provider: String },
}

impl AuthMethod {
    pub fn is_password(&self) -> bool {
        matches!(self, AuthMethod::Password)
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub security: Security,
}

impl Endpoint {
    /// Parse `host[:port]`. Port 993 (IMAP default) and 465, or `force_tls`, mean implicit TLS;
    /// anything else STARTTLS.
    pub fn parse(s: &str, default_port: u16, force_tls: bool) -> crate::Result<Self> {
        let s = s.trim();
        let (host, port) = match s.rsplit_once(':') {
            Some((h, p)) => (h, p.parse().map_err(|_| crate::Error::config(format!("bad port in {s:?}")))?),
            None => (s, default_port),
        };
        if host.is_empty() {
            return Err(crate::Error::config(format!("missing host in {s:?}")));
        }
        let security = if default_port == 993 || force_tls || port == 465 { Security::Tls } else { Security::StartTls };
        Ok(Endpoint { host: host.to_string(), port, security })
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Security {
    /// TLS from the first byte (IMAPS 993, SMTPS 465).
    #[default]
    Tls,
    /// Plain connection upgraded via STARTTLS (SMTP 587).
    StartTls,
}

/// What agents (MCP clients) may do with this account.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct AgentPolicy {
    #[serde(default = "yes")]
    pub read: bool,
    /// Change flags, move messages.
    #[serde(default = "yes")]
    pub modify: bool,
    /// Send directly. When false, agents can only create drafts that a human sends.
    #[serde(default)]
    pub send: bool,
}

impl Default for AgentPolicy {
    fn default() -> Self {
        Self { read: true, modify: true, send: false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_toml_defaults() {
        let src = r#"
[[account]]
id = "hz"
email = "me@example.net"
[account.backend]
kind = "imap"
imap = { host = "mail.example.net", port = 993 }
smtp = { host = "mail.example.net", port = 587, security = "start_tls" }
"#;
        let cfg: Config = toml::from_str(src).unwrap();
        let a = cfg.account("hz").unwrap();
        assert_eq!(a.agent, AgentPolicy::default());
        let Backend::Imap { imap, smtp, save_sent, .. } = &a.backend else { panic!("imap") };
        assert_eq!(imap.security, Security::Tls);
        assert_eq!(smtp.security, Security::StartTls);
        assert!(save_sent);
    }
}
