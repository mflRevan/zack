//! Browser sign-in (OAuth 2.0 authorization code + PKCE) for mail providers.
//!
//! The flow is the one RFC 8252 prescribes for native apps: zack opens the provider's sign-in
//! page in the user's browser with a PKCE challenge, listens on a one-shot loopback port for the
//! redirect, exchanges the code for tokens, and later refreshes the access token as needed. The
//! user's password never passes through zack. Tokens are used for IMAP/SMTP via SASL XOAUTH2.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use zack_core::{Error, Result};

/// A provider's OAuth endpoints and the scopes mail access needs.
#[derive(Debug, Clone)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    pub auth_url: String,
    pub token_url: String,
    pub scopes: &'static [&'static str],
    /// Extra query parameters for the sign-in page.
    pub extra: &'static [(&'static str, &'static str)],
    /// Loopback host in the redirect URI: Google wants 127.0.0.1 (RFC 8252), Microsoft's portal
    /// registers http://localhost (any port is accepted for it).
    pub redirect_host: &'static str,
    /// What a person does once to create the sign-in app for zack.
    pub setup: &'static [&'static str],
    pub console_url: &'static str,
}

/// Providers whose IMAP/SMTP servers accept OAuth (XOAUTH2). iCloud, Yahoo and Fastmail do not
/// offer it to third-party mail apps; they use app passwords.
pub fn provider(id: &str) -> Option<Provider> {
    match id {
        "google" => Some(Provider {
            id: "google",
            name: "Google",
            auth_url: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token_url: "https://oauth2.googleapis.com/token".into(),
            scopes: &["https://mail.google.com/"],
            // offline + consent: always return a refresh token.
            extra: &[("access_type", "offline"), ("prompt", "consent")],
            redirect_host: "127.0.0.1",
            console_url: "https://console.cloud.google.com/auth/clients",
            setup: &[
                "Open the Google Cloud console and create a project (any name, e.g. \"zack\").",
                "Google Auth Platform → Branding: app name \"zack\", your email as support and developer contact.",
                "Audience: External. Either add your Google address as a test user, or press Publish app so sign-ins don't expire after 7 days (Google then shows an \"unverified app\" notice you can continue past).",
                "Data access → Add or remove scopes → add https://mail.google.com/ (Gmail: read, compose, send and delete).",
                "Clients → Create client → Application type: Desktop app → Create. Copy the client ID and the client secret into zack.",
            ],
        }),
        "microsoft" => Some(Provider {
            id: "microsoft",
            name: "Microsoft",
            auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".into(),
            token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token".into(),
            scopes: &[
                "https://outlook.office.com/IMAP.AccessAsUser.All",
                "https://outlook.office.com/SMTP.Send",
                "offline_access",
            ],
            extra: &[("prompt", "select_account")],
            redirect_host: "localhost",
            console_url: "https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade",
            setup: &[
                "Open Microsoft Entra (entra.microsoft.com) → App registrations → New registration.",
                "Name \"zack\"; Supported account types: accounts in any organizational directory and personal Microsoft accounts.",
                "Redirect URI: platform \"Public client/native (mobile & desktop)\", value http://localhost → Register.",
                "API permissions → Add → Microsoft Graph → Delegated: IMAP.AccessAsUser.All, SMTP.Send, offline_access.",
                "Authentication → Allow public client flows: Yes. Copy the Application (client) ID into zack (no secret needed).",
            ],
        }),
        _ => None,
    }
}

/// The app registration a user (or a distributor) creates at the provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Client {
    pub client_id: String,
    /// Google issues one even for desktop apps (it is not secret there); Microsoft public clients have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    /// Absent on refresh responses that keep the old one.
    #[serde(default)]
    pub refresh_token: Option<String>,
    /// Unix seconds.
    pub expires_at: i64,
}

impl Tokens {
    /// Still usable for at least a minute.
    pub fn fresh(&self) -> bool {
        self.expires_at - 60 > now()
    }
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// URL-safe random string from the OS CSPRNG (`bytes` of entropy).
pub fn random_token(bytes: usize) -> Result<String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| Error::other(format!("no system randomness: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

/// PKCE S256: base64url(sha256(verifier)).
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn dec(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%' && i + 2 < bytes.len())
            .then(|| std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()))
            .flatten();
        match (bytes[i], hex) {
            (_, Some(v)) => {
                out.push(v);
                i += 3;
            }
            (b'+', _) => {
                out.push(b' ');
                i += 1;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (k == key).then(|| dec(v))
    })
}

/// A sign-in in progress: the URL to open and the loopback listener waiting for the redirect.
pub struct Pending {
    pub url: String,
    provider: Provider,
    client: Client,
    verifier: String,
    state: String,
    redirect_uri: String,
    listener: TcpListener,
}

/// Start a sign-in. Open `Pending::url` in the user's browser, then call [`Pending::finish`].
pub async fn begin(provider: &Provider, client: &Client, login_hint: Option<&str>) -> Result<Pending> {
    if client.client_id.trim().is_empty() {
        return Err(Error::config(format!("no {} OAuth client configured", provider.name)));
    }
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.map_err(|e| Error::network(e.to_string()))?;
    let port = listener.local_addr().map_err(|e| Error::network(e.to_string()))?.port();
    let redirect_uri = format!("http://{}:{port}/", provider.redirect_host);
    let verifier = random_token(48)?;
    let state = random_token(16)?;
    let mut params: Vec<(&str, String)> = vec![
        ("response_type", "code".into()),
        ("client_id", client.client_id.clone()),
        ("redirect_uri", redirect_uri.clone()),
        ("scope", provider.scopes.join(" ")),
        ("code_challenge", challenge(&verifier)),
        ("code_challenge_method", "S256".into()),
        ("state", state.clone()),
    ];
    if let Some(hint) = login_hint {
        params.push(("login_hint", hint.into()));
    }
    for (k, v) in provider.extra {
        params.push((k, (*v).into()));
    }
    let query = params.iter().map(|(k, v)| format!("{k}={}", enc(v))).collect::<Vec<_>>().join("&");
    Ok(Pending {
        url: format!("{}?{query}", provider.auth_url),
        provider: provider.clone(),
        client: client.clone(),
        verifier,
        state,
        redirect_uri,
        listener,
    })
}

const DONE_PAGE: &str = "<!doctype html><meta charset=utf-8><title>zack</title>\
<body style=\"font:15px system-ui;background:#0b0b0c;color:#eee;display:grid;place-items:center;height:100vh;margin:0\">\
<div style=\"text-align:center\"><p style=\"font-size:22px;margin:0 0 8px\">Signed in</p>\
<p style=\"opacity:.7;margin:0\">You can close this tab and go back to zack.</p></div>";

fn error_page(msg: &str) -> String {
    let safe: String = msg.chars().filter(|c| c.is_alphanumeric() || " .,:_-()".contains(*c)).collect();
    format!(
        "<!doctype html><meta charset=utf-8><title>zack</title><body style=\"font:15px system-ui;padding:40px\">\
         <p>Sign-in did not complete: {safe}</p><p>Go back to zack and try again.</p>"
    )
}

impl Pending {
    /// Wait for the browser redirect (up to `timeout`), then exchange the code for tokens.
    pub async fn finish(self, timeout: Duration) -> Result<Tokens> {
        let code = tokio::time::timeout(timeout, self.accept())
            .await
            .map_err(|_| Error::auth("sign-in timed out; start again"))??;
        let mut form = vec![
            ("grant_type", "authorization_code".to_string()),
            ("code", code),
            ("redirect_uri", self.redirect_uri.clone()),
            ("client_id", self.client.client_id.clone()),
            ("code_verifier", self.verifier.clone()),
        ];
        if let Some(s) = &self.client.client_secret {
            form.push(("client_secret", s.clone()));
        }
        token_request(&self.provider.token_url, form).await
    }

    /// Serve the loopback port until a request carries `code` (or `error`) with our `state`.
    async fn accept(&self) -> Result<String> {
        loop {
            let (mut sock, _) = self.listener.accept().await.map_err(|e| Error::network(e.to_string()))?;
            let mut buf = vec![0u8; 8192];
            // Browsers open spare connections and send nothing on them: don't wait for those.
            let read = tokio::time::timeout(Duration::from_secs(3), sock.read(&mut buf)).await;
            let n = read.map_or(0, |r| r.unwrap_or(0));
            let head = String::from_utf8_lossy(&buf[..n]);
            let target = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
            let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
            let respond = |body: String| {
                format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
            };
            if query_param(query, "state").as_deref() != Some(self.state.as_str()) {
                // Favicon requests, stray hits: not ours.
                let _ =
                    sock.write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n").await;
                continue;
            }
            if let Some(err) = query_param(query, "error") {
                let desc = query_param(query, "error_description").unwrap_or_default();
                let _ = sock.write_all(respond(error_page(&format!("{err} {desc}"))).as_bytes()).await;
                return Err(Error::auth(format!("sign-in refused: {err} {desc}").trim().to_string()));
            }
            if let Some(code) = query_param(query, "code") {
                let _ = sock.write_all(respond(DONE_PAGE.to_string()).as_bytes()).await;
                return Ok(code);
            }
        }
    }
}

/// Get a new access token with a refresh token. Providers may rotate the refresh token;
/// the returned `refresh_token` (if any) replaces the stored one.
pub async fn refresh(provider: &Provider, client: &Client, refresh_token: &str) -> Result<Tokens> {
    let mut form = vec![
        ("grant_type", "refresh_token".to_string()),
        ("refresh_token", refresh_token.to_string()),
        ("client_id", client.client_id.clone()),
    ];
    if let Some(s) = &client.client_secret {
        form.push(("client_secret", s.clone()));
    }
    if provider.id == "microsoft" {
        form.push(("scope", provider.scopes.join(" ")));
    }
    let mut t = token_request(&provider.token_url, form).await?;
    if t.refresh_token.is_none() {
        t.refresh_token = Some(refresh_token.to_string());
    }
    Ok(t)
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    error: Option<String>,
    error_description: Option<String>,
}

fn agent() -> ureq::Agent {
    http_agent(10)
}

/// An HTTPS client with zack's TLS setup (rustls + ring, web PKI roots). `max_redirects` 0
/// for requests that must not be redirected (RFC 8058 one-click unsubscribe).
pub fn http_agent(max_redirects: u32) -> ureq::Agent {
    #[allow(deprecated)] // ring: see zack-imap's TLS note
    let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(provider)
        .build();
    ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(max_redirects)
            .timeout_global(Some(Duration::from_secs(20)))
            .build(),
    )
}

async fn token_request(url: &str, form: Vec<(&'static str, String)>) -> Result<Tokens> {
    let url = url.to_string();
    let res: TokenResponse = tokio::task::spawn_blocking(move || -> Result<TokenResponse> {
        let pairs: Vec<(&str, &str)> = form.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let mut resp =
            agent().post(&url).send_form(pairs).map_err(|e| Error::network(format!("token endpoint: {e}")))?;
        resp.body_mut().read_json().map_err(|e| Error::protocol(format!("token endpoint answered: {e}")))
    })
    .await
    .map_err(|e| Error::other(e.to_string()))??;
    match res.access_token {
        Some(access_token) => Ok(Tokens {
            access_token,
            refresh_token: res.refresh_token,
            expires_at: now() + res.expires_in.unwrap_or(3600),
        }),
        None => Err(Error::auth(format!(
            "{} {}",
            res.error.unwrap_or_else(|| "token request failed".into()),
            res.error_description.unwrap_or_default()
        ))),
    }
}

/// The SASL XOAUTH2 initial response (before base64): `user=..\x01auth=Bearer ..\x01\x01`.
pub fn xoauth2(user: &str, access_token: &str) -> String {
    format!("user={user}\x01auth=Bearer {access_token}\x01\x01")
}

#[cfg(test)]
mod tests;
