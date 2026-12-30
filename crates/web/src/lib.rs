//! Local web server: JSON API over the engine, live events, and the embedded frontend.
//!
//! Security model: every request is checked by the channel it came in on (see `hosting`).
//! On this machine's listener the Host must be a loopback name (defeats DNS rebinding) and
//! the `x-zack` header must be present (a custom header forces a CORS preflight, which is
//! never granted, so other sites can't call the API). The Tailscale listener lets in allowed
//! tailnet users by Tailscale's identity header; the remote listener (proxy, LAN) requires the
//! token. Remote access settings can only be changed from this machine.

mod api;
mod assets;
pub mod command;
pub mod hosting;
pub mod service;
pub mod update;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use axum::Router;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
pub use hosting::{Channel, Hosting, Overrides};
use zack_core::source::SyncOptions;
use zack_engine::Engine;

/// Runs a forwarded CLI call (`/api/cli`): request and response JSON as the CLI defines them.
pub type CliHandler =
    Arc<dyn Fn(serde_json::Value) -> futures::future::BoxFuture<'static, serde_json::Value> + Send + Sync>;

#[derive(Clone)]
pub struct ServeOptions {
    /// Flags for this run only (not saved).
    pub overrides: Overrides,
    /// Use this token instead of the saved one.
    pub token: Option<String>,
    /// Background sync interval while at least one browser tab is open.
    pub sync_every: Duration,
    /// Lets CLI calls run in this server (see the CLI's `forward` module).
    pub cli: Option<CliHandler>,
    /// Updates of the desktop app; None when zack was installed another way.
    pub updater: Option<Arc<dyn update::Updater>>,
}

#[derive(Clone)]
pub(crate) struct AppState {
    pub engine: Arc<Engine>,
    pub token: Arc<RwLock<Arc<str>>>,
    pub hosting: Arc<OnceLock<Arc<Hosting>>>,
    /// Open event streams; background sync only runs while this is > 0.
    pub watchers: Arc<AtomicUsize>,
    pub wake: Arc<tokio::sync::Notify>,
    /// Browser sign-ins in progress or finished, by flow id.
    pub flows: Arc<std::sync::Mutex<std::collections::HashMap<String, api::Flow>>>,
    pub cli: Option<CliHandler>,
    pub updater: Option<Arc<dyn update::Updater>>,
    /// Asks this server to stop (another zack of the same profile takes over).
    pub stop: Arc<tokio::sync::Notify>,
}

impl AppState {
    pub(crate) fn hosting(&self) -> &Arc<Hosting> {
        self.hosting.get().expect("hosting is set before serving")
    }
}

/// Serve until `shutdown` resolves. `listening` is called with the local port as soon as this
/// machine can connect (asking Tailscale for the rest takes a moment longer). Returns the running hosting status once listening, through `ready`.
pub async fn serve(
    engine: Arc<Engine>,
    opts: ServeOptions,
    shutdown: impl std::future::Future<Output = ()>,
    listening: impl FnOnce(u16),
    ready: impl FnOnce(&hosting::Status, &str),
) -> std::io::Result<()> {
    let token = match opts.token {
        Some(t) => t,
        None => engine.web_token().map_err(|e| std::io::Error::other(e.to_string()))?,
    };
    let state = AppState {
        engine: engine.clone(),
        token: Arc::new(RwLock::new(Arc::from(token.as_str()))),
        hosting: Default::default(),
        watchers: Arc::new(AtomicUsize::new(0)),
        wake: Arc::new(tokio::sync::Notify::new()),
        flows: Default::default(),
        cli: opts.cli.clone(),
        updater: opts.updater.clone(),
        stop: Default::default(),
    };
    let app = Router::new()
        .nest("/api", api::router().layer(middleware::from_fn_with_state(state.clone(), guard)))
        .fallback(assets::serve)
        .with_state(state.clone());
    let hosting = Arc::new(Hosting::new(engine.clone(), app, opts.overrides));
    let _ = state.hosting.set(hosting.clone());
    hosting.listen().await?;
    listening(hosting.config().port);
    hosting.apply().await?;
    let background =
        [tokio::spawn(sync_loop(state.clone(), opts.sync_every)), tokio::spawn(external_loop(state.clone()))];
    ready(&hosting.status().await, &token);

    tokio::select! {
        _ = shutdown => {}
        _ = state.stop.notified() => {}
    }
    hosting.stop().await;
    for task in background {
        task.abort();
    }
    engine.close_sessions().await;
    Ok(())
}

fn deny(status: StatusCode, kind: &str, message: &str) -> Response {
    let body = serde_json::json!({ "error": { "kind": kind, "message": message } });
    (status, axum::Json(body)).into_response()
}

/// API paths only this machine may use: remote access itself, and running zack at login.
fn local_only(path: &str) -> bool {
    ["/hosting", "/service", "/update", "/command"].iter().any(|p| path.starts_with(p)) || with_token(path)
}

/// API paths that also need the profile's token on this machine: they are for zack's own
/// programs, not for whatever else runs here.
fn with_token(path: &str) -> bool {
    path == "/cli" || path == "/shutdown"
}

/// Channel / host / header / token checks for every API request.
async fn guard(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let channel = req.extensions().get::<Channel>().copied().unwrap_or(Channel::Remote);
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0);
    let headers = req.headers();
    let Some(sent) = headers.get("x-zack").and_then(|v| v.to_str().ok()).map(str::to_string) else {
        return deny(StatusCode::UNAUTHORIZED, "auth", "missing x-zack header");
    };
    let token_ok = {
        let t = st.token.read().unwrap().clone();
        constant_eq(t.as_bytes(), sent.as_bytes())
    };
    let path = req.uri().path().to_string();
    let user = match channel {
        Channel::Local => {
            let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
            let name = host.rsplit_once(':').map_or(host, |(h, _)| h);
            if !matches!(name, "localhost" | "127.0.0.1" | "[::1]") {
                return deny(StatusCode::FORBIDDEN, "auth", "bad host");
            }
            None
        }
        Channel::Tailscale => {
            // Only tailscaled (on this machine) connects here; it sets the identity header.
            if !peer.is_some_and(|p| p.ip().is_loopback()) {
                return deny(StatusCode::FORBIDDEN, "auth", "not from Tailscale");
            }
            let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
            if !st.hosting().is_tailnet_host(host) {
                return deny(StatusCode::FORBIDDEN, "auth", "bad host");
            }
            let login = headers.get("tailscale-user-login").and_then(|v| v.to_str().ok()).map(str::to_string);
            match login {
                Some(l) if st.hosting().tailscale_allowed(&l) => Some(l),
                _ if token_ok => None,
                Some(l) => {
                    return deny(
                        StatusCode::UNAUTHORIZED,
                        "auth",
                        &format!(
                            "{l} isn't allowed on this zack; add the login on the computer running zack, or sign in with the access token"
                        ),
                    );
                }
                None => return deny(StatusCode::UNAUTHORIZED, "auth", "sign in with the access token"),
            }
        }
        Channel::Remote => {
            if !token_ok {
                // A wrong guess costs time; the token is 32 random characters anyway.
                tokio::time::sleep(Duration::from_millis(400)).await;
                return deny(StatusCode::UNAUTHORIZED, "auth", "sign in with the access token");
            }
            None
        }
    };
    // CLI calls act with the full power of the CLI: this machine, with the profile's token.
    if with_token(&path) && !token_ok {
        return deny(StatusCode::UNAUTHORIZED, "auth", "this needs the profile's token");
    }
    if channel != Channel::Local && local_only(&path) {
        return deny(StatusCode::FORBIDDEN, "denied", "remote access can only be changed on the computer running zack");
    }
    let mut req = req;
    req.extensions_mut().insert(Session { channel, user });
    next.run(req).await
}

/// Who is calling, for the UI.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct Session {
    pub channel: Channel,
    pub user: Option<String>,
}

fn constant_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// While someone is looking: a full sync now and every `every`, plus a push watcher (IMAP
/// IDLE) on each account's inbox so new mail shows up within seconds. Nothing runs while no
/// tab is open.
async fn sync_loop(st: AppState, every: Duration) {
    loop {
        if st.watchers.load(Ordering::Relaxed) == 0 {
            st.wake.notified().await;
            continue;
        }
        // Dropping the set (this task ending, or nobody looking anymore) stops the watchers.
        let mut watching = std::collections::HashMap::<String, tokio::task::AbortHandle>::new();
        let mut watchers = tokio::task::JoinSet::new();
        while st.watchers.load(Ordering::Relaxed) > 0 {
            // Accounts come and go while a tab is open.
            let accounts: Vec<String> = st.engine.accounts().into_iter().map(|a| a.id).collect();
            watching.retain(|id, task| {
                accounts.contains(id) || {
                    task.abort();
                    false
                }
            });
            for id in accounts {
                let account = id.clone();
                watching.entry(id).or_insert_with(|| watchers.spawn(push_loop(st.clone(), account)));
            }
            if let Ok(reports) = st.engine.sync(None, &SyncOptions::default()).await {
                for r in reports.iter().filter(|r| !r.errors.is_empty()) {
                    tracing::warn!(account = %r.account, errors = ?r.errors, "background sync");
                }
            }
            tokio::select! {
                _ = tokio::time::sleep(every) => {}
                _ = st.wake.notified() => {}
            }
        }
    }
}

/// While someone is looking: notice changes other zack processes made (an agent working
/// through `zack mcp` or the CLI), so open tabs refresh.
async fn external_loop(st: AppState) {
    loop {
        if st.watchers.load(Ordering::Relaxed) > 0 {
            st.engine.check_external_changes();
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

/// IDLE on one account's inbox; sync that folder whenever the server says it changed.
async fn push_loop(st: AppState, account: String) {
    let mut backoff = Duration::from_secs(5);
    while st.watchers.load(Ordering::Relaxed) > 0 {
        match st.engine.watch(&account, "inbox", Duration::from_secs(9 * 60)).await {
            Ok(true) => {
                backoff = Duration::from_secs(5);
                if let Err(e) = st.engine.sync_folder(&account, "inbox").await {
                    tracing::warn!(%account, "push sync: {e}");
                }
            }
            Ok(false) => backoff = Duration::from_secs(5),
            Err(e) => {
                tracing::debug!(%account, "push watch: {e}");
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(300));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::constant_eq;

    #[test]
    fn token_compare() {
        assert!(constant_eq(b"abc", b"abc"));
        assert!(!constant_eq(b"abc", b"abd"));
        assert!(!constant_eq(b"abc", b"ab"));
    }
}
