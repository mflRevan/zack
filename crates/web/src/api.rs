//! JSON API. Thin: every handler is one engine call, acting as [`Actor::Human`].

use std::convert::Infallible;
use std::sync::atomic::Ordering;

use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio_stream::wrappers::BroadcastStream;
use zack_core::error::ErrorKind;
use zack_core::model::{Compose, DraftStatus, Flags};
use zack_core::source::SyncOptions;
use zack_engine::{Actor, Query as ListQuery};

use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(status))
        .route("/session", get(session))
        .route("/hosting", get(hosting).put(set_hosting))
        .route("/hosting/reload", post(reload_hosting))
        .route("/hosting/token", get(hosting_token).post(rotate_token))
        .route("/service", get(service_status).post(service_install).delete(service_uninstall))
        .route("/accounts", get(accounts).post(add_account))
        .route("/accounts/order", axum::routing::put(reorder_accounts))
        .route("/accounts/{id}", axum::routing::delete(remove_account))
        .route("/accounts/{id}/password", post(set_password))
        .route("/accounts/{id}/policy", axum::routing::put(set_policy))
        .route("/accounts/{id}/appearance", axum::routing::put(set_appearance))
        .route("/accounts/{id}/sync", post(sync_account))
        .route("/accounts/{id}/remote-folders", get(remote_folders))
        .route("/accounts/{id}/exclude", axum::routing::put(set_exclude))
        .route("/providers", get(providers))
        .route("/oauth/clients", get(oauth_clients))
        .route("/oauth/clients/{provider}", axum::routing::put(set_oauth_client).delete(remove_oauth_client))
        .route("/oauth/start", post(oauth_start))
        .route("/oauth/flows/{flow}", get(oauth_flow))
        .route("/folders", get(folders))
        .route("/messages", get(messages))
        .route("/messages/{id}", get(message))
        .route("/messages/{id}/html", get(message_html))
        .route("/messages/{id}/thread", get(thread))
        .route("/cache", get(cache).put(set_cache).delete(clear_cache))
        .route("/messages/{id}/attachments/{index}", get(attachment))
        .route("/messages/flag", post(flag))
        .route("/messages/tags", post(tag_messages))
        .route("/messages/snooze", post(snooze))
        .route("/messages/done", post(followup_done))
        .route("/messages/{id}/state", get(thread_state))
        .route("/messages/{id}/note", axum::routing::put(set_note))
        .route("/messages/{id}/remind", axum::routing::put(remind))
        .route("/messages/{id}/activity", get(thread_activity))
        .route("/tags", get(tags))
        .route("/followups", get(followups))
        .route("/activity", get(activity))
        .route("/activity/{id}/undo", post(undo))
        .route("/changesets", get(changesets))
        .route("/changesets/{id}", get(changeset))
        .route("/changesets/{id}/undo", post(undo_changeset))
        .route("/views", get(views))
        .route("/views/{id}", axum::routing::put(save_view).delete(remove_view))
        .route("/views/{id}/apply", post(apply_view))
        .route("/instructions", get(instructions).put(set_instructions))
        .route("/senders", get(senders))
        .route("/senders/unsubscribe", post(unsubscribe))
        .route("/senders/proposal", axum::routing::delete(dismiss_proposal))
        .route("/messages/move", post(move_messages))
        .route("/sync", post(sync))
        .route("/drafts", get(drafts).post(create_draft))
        .route("/drafts/{id}", get(draft).delete(delete_draft).put(update_draft))
        .route("/uploads", post(upload).layer(axum::extract::DefaultBodyLimit::max(30 * 1024 * 1024)))
        .route("/accounts/{id}/signature", axum::routing::put(set_signature))
        .route("/drafts/{id}/send", post(send_draft))
        .route("/send", post(send))
        .route("/events", get(events))
        .route("/cli", post(cli_call))
        .route("/command", get(command_status).post(command_install).delete(command_remove))
        .route("/shutdown", post(shutdown))
        .route("/update", get(update_status).put(update_settings))
        .route("/update/check", post(update_check))
        .route("/update/install", post(update_install))
}

/// Engine errors as HTTP responses with a machine-readable kind.
pub struct ApiError(zack_core::Error);

impl From<zack_core::Error> for ApiError {
    fn from(e: zack_core::Error) -> Self {
        Self(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.0.kind {
            ErrorKind::Config => StatusCode::BAD_REQUEST,
            // The mail server refused the login. 401 is for zack's own access token only: the UI
            // answers it with the sign-in screen.
            ErrorKind::Auth => StatusCode::FAILED_DEPENDENCY,
            ErrorKind::NotFound => StatusCode::NOT_FOUND,
            ErrorKind::Denied => StatusCode::FORBIDDEN,
            ErrorKind::Network => StatusCode::BAD_GATEWAY,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(json!({ "error": { "kind": self.0.kind, "message": self.0.message } }))).into_response()
    }
}

type R<T> = Result<Json<T>, ApiError>;

fn cfg_err(e: impl std::fmt::Display) -> ApiError {
    ApiError(zack_core::Error::config(e.to_string()))
}

async fn session(axum::Extension(s): axum::Extension<crate::Session>) -> Json<crate::Session> {
    Json(s)
}

#[derive(Deserialize)]
struct OrderBody {
    ids: Vec<String>,
}

async fn reorder_accounts(State(st): State<AppState>, Json(b): Json<OrderBody>) -> R<serde_json::Value> {
    let ids: Vec<String> = st.engine.reorder_accounts(&b.ids)?.into_iter().map(|a| a.id).collect();
    Ok(Json(json!({ "order": ids })))
}

async fn hosting(State(st): State<AppState>) -> Json<crate::hosting::Status> {
    Json(st.hosting().status().await)
}

/// A change to remote access; fields left out stay as they are.
#[derive(Deserialize)]
struct HostingBody {
    tailscale: Option<bool>,
    tailscale_https_port: Option<u16>,
    tailscale_users: Option<Vec<String>>,
    lan: Option<bool>,
    /// An empty string removes the proxy.
    proxy_url: Option<String>,
}

async fn set_hosting(State(st): State<AppState>, Json(b): Json<HostingBody>) -> R<crate::hosting::Status> {
    let mut c = st.engine.server_config();
    if let Some(on) = b.tailscale {
        if on && !c.tailscale && b.tailscale_https_port.is_none() {
            // Don't take a port another app already serves on the tailnet name.
            let preferred = c.tailscale_https_port;
            c.tailscale_https_port =
                tokio::task::spawn_blocking(move || crate::hosting::pick_tailscale_port(preferred))
                    .await
                    .unwrap_or(preferred);
        }
        c.tailscale = on;
    }
    if let Some(p) = b.tailscale_https_port {
        c.tailscale_https_port = p;
    }
    if let Some(u) = b.tailscale_users {
        c.tailscale_users = u.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    }
    if let Some(on) = b.lan {
        c.lan = on;
    }
    if let Some(url) = b.proxy_url {
        let url = url.trim().trim_end_matches('/').to_string();
        c.proxy_url = (!url.is_empty()).then_some(url);
    }
    let old = st.engine.server_config();
    st.engine.set_server_config(c.clone())?;
    if old.tailscale && old.tailscale_https_port != c.tailscale_https_port {
        // zack's mapping on the port it leaves; `apply` sets up the new one.
        let off = zack_core::config::ServerConfig { tailscale: false, ..old };
        let _ = tokio::task::spawn_blocking(move || crate::hosting::tailscale_sync(&off)).await;
    }
    st.hosting().apply().await.map_err(cfg_err)?;
    Ok(Json(st.hosting().status().await))
}

/// Another zack process (the CLI) changed the config: apply it.
async fn reload_hosting(State(st): State<AppState>) -> R<crate::hosting::Status> {
    st.engine.reload_config()?;
    *st.token.write().unwrap() = std::sync::Arc::from(st.engine.web_token()?.as_str());
    st.hosting().apply().await.map_err(cfg_err)?;
    Ok(Json(st.hosting().status().await))
}

async fn hosting_token(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(json!({ "token": &*st.token.read().unwrap().clone() }))
}

async fn rotate_token(State(st): State<AppState>) -> R<serde_json::Value> {
    let t = st.engine.rotate_web_token()?;
    *st.token.write().unwrap() = std::sync::Arc::from(t.as_str());
    Ok(Json(json!({ "token": t })))
}

async fn service_status() -> Json<crate::service::ServiceStatus> {
    Json(crate::service::status())
}

async fn service_install() -> R<crate::service::ServiceStatus> {
    let home = crate::service::current_home();
    tokio::task::spawn_blocking(move || crate::service::install(home.as_deref()))
        .await
        .map_err(cfg_err)?
        .map_err(cfg_err)?;
    Ok(Json(crate::service::status()))
}

async fn service_uninstall() -> R<crate::service::ServiceStatus> {
    tokio::task::spawn_blocking(crate::service::uninstall).await.map_err(cfg_err)?.map_err(cfg_err)?;
    Ok(Json(crate::service::status()))
}

async fn status(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(json!({ "version": zack_core::VERSION, "accounts": st.engine.accounts().len() }))
}

async fn accounts(State(st): State<AppState>) -> Json<serde_json::Value> {
    let list: Vec<_> = st
        .engine
        .accounts()
        .into_iter()
        .map(|a| {
            let (imap, smtp, auth) = match &a.backend {
                zack_core::config::Backend::Imap { imap, smtp, auth, .. } => (
                    format!("{}:{}", imap.host, imap.port),
                    format!("{}:{}", smtp.host, smtp.port),
                    match auth {
                        zack_core::config::AuthMethod::Password => "password".to_string(),
                        zack_core::config::AuthMethod::Oauth { provider } => format!("oauth:{provider}"),
                    },
                ),
                zack_core::config::Backend::Sim { .. } => ("simulated".into(), "simulated".into(), "sim".into()),
            };
            json!({ "id": a.id, "email": a.email, "name": a.name, "label": a.label, "tone": a.tone, "agent": a.agent, "exclude": a.sync.exclude, "auth": auth,
                    "signature": a.signature,
                    "imap": imap, "smtp": smtp })
        })
        .collect();
    Json(json!({ "accounts": list }))
}

#[derive(Deserialize)]
struct ProvidersQ {
    email: Option<String>,
}

/// Presets, and the one detected for an address.
async fn providers(Query(q): Query<ProvidersQ>) -> Json<serde_json::Value> {
    let detected = q.email.as_deref().and_then(zack_core::providers::detect);
    Json(json!({ "detected": detected, "providers": zack_core::providers::PROVIDERS }))
}

// ------------------------------------------------------------------ browser sign-in

/// A sign-in's state, polled by the UI.
#[derive(Clone, serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Flow {
    Pending,
    Done { account: String },
    Error { kind: ErrorKind, message: String },
}

async fn oauth_clients(State(st): State<AppState>) -> Json<serde_json::Value> {
    let list: Vec<_> = ["google", "microsoft"]
        .iter()
        .filter_map(|p| zack_oauth::provider(p))
        .map(|p| {
            let client = st.engine.oauth_client(p.id).ok();
            json!({
                "provider": p.id, "name": p.name, "configured": client.is_some(),
                "client_id": client.map(|c| c.client_id), "needs_secret": p.id == "google",
                "steps": p.setup, "console_url": p.console_url,
            })
        })
        .collect();
    Json(json!({ "providers": list }))
}

#[derive(Deserialize)]
struct ClientBody {
    client_id: String,
    client_secret: Option<String>,
}

async fn set_oauth_client(
    State(st): State<AppState>,
    Path(p): Path<String>,
    Json(b): Json<ClientBody>,
) -> R<serde_json::Value> {
    if b.client_id.trim().is_empty() {
        return Err(zack_core::Error::config("client ID is empty").into());
    }
    let client = zack_core::config::OAuthClient {
        client_id: b.client_id.trim().to_string(),
        client_secret: b.client_secret.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
    };
    st.engine.set_oauth_client(&p, Some(client))?;
    Ok(Json(json!({ "ok": true })))
}

async fn remove_oauth_client(State(st): State<AppState>, Path(p): Path<String>) -> R<serde_json::Value> {
    st.engine.set_oauth_client(&p, None)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct OauthStart {
    /// New account: the address (and optional name); or `relogin` with an existing account id.
    #[serde(default)]
    account: Option<zack_engine::NewAccount>,
    #[serde(default)]
    relogin: Option<String>,
}

/// Begin a browser sign-in. Returns the URL to open; the server waits for the redirect on a
/// loopback port and finishes (verify, store, first sync) on its own. Poll `/oauth/flows/{flow}`.
async fn oauth_start(
    State(st): State<AppState>,
    axum::Extension(session): axum::Extension<crate::Session>,
    Json(b): Json<OauthStart>,
) -> R<serde_json::Value> {
    if session.channel != crate::Channel::Local {
        // The provider sends the browser back to a port on the computer running zack.
        return Err(zack_core::Error::config("do the browser sign-in on the computer running zack").into());
    }
    let engine = st.engine.clone();
    let relogin_id = b.relogin.clone();
    let (email, provider, new_account) = match (b.account, b.relogin) {
        (_, Some(id)) => {
            let a = engine.account(&id)?;
            let Some(zack_core::config::AuthMethod::Oauth { provider }) = a.backend.auth() else {
                return Err(zack_core::Error::config(format!("{id} uses a password")).into());
            };
            (a.email.clone(), provider.clone(), None)
        }
        (Some(new), None) => {
            let preset = match &new.provider {
                Some(p) => zack_core::providers::by_id(p),
                None => zack_core::providers::detect(&new.email),
            };
            let provider = preset
                .and_then(|p| p.oauth)
                .ok_or_else(|| zack_core::Error::config("browser sign-in works with Gmail and Microsoft accounts"))?;
            let cfg = engine.account_from(new)?;
            (cfg.email.clone(), provider.to_string(), Some(cfg))
        }
        (None, None) => return Err(zack_core::Error::config("give an account or relogin").into()),
    };
    let pending = engine.oauth_begin(&provider, &email).await?;
    let url = pending.url.clone();
    let flow = zack_oauth::random_token(12)?;
    st.flows.lock().unwrap().insert(flow.clone(), Flow::Pending);
    let (flows, id) = (st.flows.clone(), flow.clone());
    tokio::spawn(async move {
        let result = async {
            let tokens = pending.finish(std::time::Duration::from_secs(600)).await?;
            match new_account {
                Some(cfg) => {
                    let added = engine.oauth_connect(cfg, &provider, tokens).await?;
                    let (e, aid) = (engine.clone(), added.id.clone());
                    tokio::spawn(async move {
                        let _ = e.sync(Some(&aid), &SyncOptions::default()).await;
                    });
                    Ok::<_, zack_core::Error>(added.id)
                }
                None => {
                    let id = relogin_id.unwrap_or_default();
                    engine.oauth_relogin(&id, tokens).await?;
                    Ok(id)
                }
            }
        }
        .await;
        let state = match result {
            Ok(account) => Flow::Done { account },
            Err(e) => Flow::Error { kind: e.kind, message: e.message },
        };
        flows.lock().unwrap().insert(id, state);
    });
    Ok(Json(json!({ "flow": flow, "url": url })))
}

async fn oauth_flow(State(st): State<AppState>, Path(flow): Path<String>) -> R<serde_json::Value> {
    let f =
        st.flows.lock().unwrap().get(&flow).cloned().ok_or_else(|| zack_core::Error::not_found("no such sign-in"))?;
    Ok(Json(serde_json::to_value(f).unwrap_or_default()))
}

#[derive(Deserialize)]
struct AddAccount {
    #[serde(flatten)]
    account: zack_engine::NewAccount,
    password: String,
}

/// Connect an account: verify first, store config and keychain secret, start the first sync.
async fn add_account(State(st): State<AppState>, Json(b): Json<AddAccount>) -> R<serde_json::Value> {
    let cfg = st.engine.account_from(b.account)?;
    let added = st.engine.add_account(cfg, &b.password).await?;
    let (state, id) = (st.clone(), added.id.clone());
    tokio::spawn(async move {
        let _ = state.engine.sync(Some(&id), &SyncOptions::default()).await;
        state.wake.notify_one(); // watch its inbox, too
    });
    Ok(Json(json!({ "id": added.id, "email": added.email, "name": added.name, "agent": added.agent })))
}

async fn remove_account(State(st): State<AppState>, Path(id): Path<String>) -> R<serde_json::Value> {
    st.engine.remove_account(&id)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct PasswordBody {
    password: String,
}

async fn set_password(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<PasswordBody>,
) -> R<serde_json::Value> {
    st.engine.set_password(&id, &b.password).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn set_policy(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(p): Json<zack_core::config::AgentPolicy>,
) -> R<serde_json::Value> {
    let a = st.engine.set_policy(&id, p)?;
    Ok(Json(json!({ "agent": a.agent })))
}

async fn sync_account(State(st): State<AppState>, Path(id): Path<String>) -> R<serde_json::Value> {
    Ok(Json(json!({ "reports": st.engine.sync(Some(&id), &SyncOptions::default()).await? })))
}

#[derive(Deserialize)]
struct AppearanceBody {
    label: Option<String>,
    tone: Option<String>,
}

async fn set_appearance(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<AppearanceBody>,
) -> R<serde_json::Value> {
    let a = st.engine.set_appearance(&id, b.label, b.tone)?;
    Ok(Json(json!({ "label": a.label, "tone": a.tone })))
}

async fn remote_folders(State(st): State<AppState>, Path(id): Path<String>) -> R<serde_json::Value> {
    Ok(Json(json!({ "folders": st.engine.remote_folders(&id).await? })))
}

#[derive(Deserialize)]
struct ExcludeBody {
    exclude: Vec<String>,
}

async fn set_exclude(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<ExcludeBody>,
) -> R<serde_json::Value> {
    let a = st.engine.set_sync_exclude(&id, b.exclude)?;
    Ok(Json(json!({ "exclude": a.sync.exclude })))
}

async fn clear_cache(State(st): State<AppState>) -> R<serde_json::Value> {
    let cleared = st.engine.clear_cache()?;
    let mut stats = st.engine.cache_stats()?;
    stats["cleared"] = json!(cleared);
    Ok(Json(stats))
}

#[derive(Deserialize)]
struct CacheBody {
    max_body_mb: u64,
}

async fn set_cache(State(st): State<AppState>, Json(b): Json<CacheBody>) -> R<serde_json::Value> {
    st.engine.set_cache_budget(b.max_body_mb)?;
    Ok(Json(st.engine.cache_stats()?))
}

#[derive(Deserialize)]
struct AccountQ {
    account: Option<String>,
}

async fn folders(State(st): State<AppState>, Query(q): Query<AccountQ>) -> R<serde_json::Value> {
    Ok(Json(json!({ "folders": st.engine.folders(q.account.as_deref())? })))
}

#[derive(Deserialize)]
struct MessagesQ {
    account: Option<String>,
    folder: Option<String>,
    #[serde(default)]
    unread: bool,
    #[serde(default)]
    flagged: bool,
    limit: Option<usize>,
    #[serde(default)]
    offset: usize,
    /// Full-text query; when present results are ranked by relevance.
    q: Option<String>,
    /// With `q`: search the server too (finds mail that was never downloaded).
    #[serde(default)]
    remote: bool,
    /// One row per conversation.
    #[serde(default)]
    threads: bool,
    tag: Option<String>,
    #[serde(default)]
    snoozed: bool,
    /// A custom inbox's mail.
    view: Option<String>,
    /// Only these accounts (comma-separated).
    accounts: Option<String>,
}

async fn messages(State(st): State<AppState>, Query(q): Query<MessagesQ>) -> R<serde_json::Value> {
    let lq = ListQuery {
        account: q.account,
        folder: q.folder,
        unread: q.unread,
        flagged: q.flagged,
        limit: q.limit.unwrap_or(100),
        offset: q.offset,
        threads: q.threads,
        tag: q.tag,
        snoozed: q.snoozed,
        accounts: q
            .accounts
            .iter()
            .flat_map(|a| a.split(','))
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .map(String::from)
            .collect(),
        ..Default::default()
    };
    let lq = match &q.view {
        Some(id) => {
            let v = st.engine.view(id)?;
            st.engine.view_query(&v, lq, Actor::Human)?
        }
        None => lq,
    };
    let messages = match q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(text) if q.remote => st.engine.search_remote(text, &lq).await?,
        // The query language (in:, is:, kind:, older:, from:, ...) works in the search box too.
        Some(text) => st.engine.query(text, lq.clone(), Actor::Human)?,
        None => st.engine.list(&lq).await?,
    };
    Ok(Json(json!({ "messages": messages })))
}

#[derive(Deserialize)]
struct ReadQ {
    #[serde(default)]
    seen: bool,
}

async fn message(State(st): State<AppState>, Path(id): Path<i64>, Query(q): Query<ReadQ>) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.read(id, q.seen).await?).unwrap_or_default()))
}

async fn thread(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    Ok(Json(json!({ "messages": st.engine.thread(id)? })))
}

async fn cache(State(st): State<AppState>) -> R<serde_json::Value> {
    Ok(Json(st.engine.cache_stats()?))
}

#[derive(Deserialize)]
struct HtmlQ {
    #[serde(default)]
    images: bool,
}

/// A self-contained document for a sandboxed `<iframe srcdoc>`. Remote content is blocked
/// by CSP unless `images=true`, so tracking pixels never load silently.
async fn message_html(
    State(st): State<AppState>,
    Path(id): Path<i64>,
    Query(q): Query<HtmlQ>,
) -> Result<Response, ApiError> {
    let Some(html) = st.engine.html(id).await? else {
        return Ok(StatusCode::NO_CONTENT.into_response());
    };
    let remote = html.contains("src=\"http") || html.contains("src='http") || html.contains("url(http");
    let net = if q.images { " https: http:" } else { "" };
    let doc = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data: cid:{net}; \
         style-src 'unsafe-inline'{net}; font-src data:{net}; media-src data:{net}\">\
         <base target=\"_blank\"><meta name=\"color-scheme\" content=\"light\">\
         <style>html,body{{margin:0;background:#fff;color:#111;font:14px/1.5 system-ui,sans-serif;\
         overflow-wrap:anywhere}}body{{padding:20px}}img{{max-width:100%;height:auto}}\
         table{{max-width:100%}}a{{color:#2563eb}}</style></head><body>{html}</body></html>"
    );
    Ok((
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::HeaderName::from_static("x-remote-content"), if remote { "1" } else { "0" }),
        ],
        doc,
    )
        .into_response())
}

async fn attachment(State(st): State<AppState>, Path((id, index)): Path<(i64, usize)>) -> Result<Response, ApiError> {
    let (bytes, name, mime) = st.engine.attachment(id, index).await?;
    let name: String = name
        .unwrap_or_else(|| format!("attachment-{index}"))
        .chars()
        .map(|c| if c.is_control() || matches!(c, '"' | '\\' | '/') { '_' } else { c })
        .collect();
    let disposition = format!("attachment; filename=\"{name}\"");
    Ok(([(header::CONTENT_TYPE, mime), (header::CONTENT_DISPOSITION, disposition)], bytes).into_response())
}

#[derive(Deserialize)]
struct FlagBody {
    ids: Vec<i64>,
    flag: String,
    on: bool,
}

async fn flag(State(st): State<AppState>, Json(b): Json<FlagBody>) -> R<serde_json::Value> {
    let f = Flags::from_name(&b.flag).ok_or_else(|| zack_core::Error::config(format!("unknown flag {:?}", b.flag)))?;
    st.engine.set_flags(&b.ids, f, b.on).await?;
    Ok(Json(json!({ "ok": true })))
}

// ------------------------------------------------------------- agentic layer

#[derive(Deserialize)]
struct TagBody {
    ids: Vec<i64>,
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
}

async fn tag_messages(State(st): State<AppState>, Json(b): Json<TagBody>) -> R<serde_json::Value> {
    Ok(Json(json!({ "threads": st.engine.tag(&b.ids, &b.add, &b.remove, Actor::Human)? })))
}

#[derive(Deserialize)]
struct WhenBody {
    #[serde(default)]
    ids: Vec<i64>,
    /// `3h`, `2d`, RFC 3339, a date; null clears.
    until: Option<String>,
}

fn when(s: Option<&str>) -> Result<Option<i64>, ApiError> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    match s.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(x) => zack_core::model::parse_when(x, now)
            .map(Some)
            .ok_or_else(|| ApiError(zack_core::Error::config(format!("can't read the time {x:?}")))),
    }
}

async fn snooze(State(st): State<AppState>, Json(b): Json<WhenBody>) -> R<serde_json::Value> {
    st.engine.snooze(&b.ids, when(b.until.as_deref())?, Actor::Human)?;
    Ok(Json(json!({ "ok": true })))
}

async fn remind(State(st): State<AppState>, Path(id): Path<i64>, Json(b): Json<WhenBody>) -> R<serde_json::Value> {
    st.engine.remind(id, when(b.until.as_deref())?, Actor::Human)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct DoneBody {
    ids: Vec<i64>,
    #[serde(default = "yes")]
    done: bool,
}

fn yes() -> bool {
    true
}

async fn followup_done(State(st): State<AppState>, Json(b): Json<DoneBody>) -> R<serde_json::Value> {
    st.engine.followup_done(&b.ids, b.done, Actor::Human)?;
    Ok(Json(json!({ "ok": true })))
}

async fn thread_state(State(st): State<AppState>, Path(id): Path<i64>) -> R<zack_engine::ThreadState> {
    Ok(Json(st.engine.thread_state(id, Actor::Human)?))
}

#[derive(Deserialize)]
struct NoteBody {
    note: Option<String>,
}

async fn set_note(
    State(st): State<AppState>,
    Path(id): Path<i64>,
    Json(b): Json<NoteBody>,
) -> R<zack_engine::ThreadState> {
    Ok(Json(st.engine.set_note(id, b.note.as_deref(), Actor::Human)?))
}

async fn tags(State(st): State<AppState>, Query(q): Query<AccountQ>) -> R<serde_json::Value> {
    Ok(Json(json!({ "tags": st.engine.tags(q.account.as_deref(), Actor::Human)? })))
}

#[derive(Deserialize)]
struct FollowupQ {
    kind: String,
    account: Option<String>,
    days: Option<u32>,
}

async fn followups(State(st): State<AppState>, Query(q): Query<FollowupQ>) -> R<serde_json::Value> {
    let kind = match q.kind.as_str() {
        "waiting" => zack_engine::FollowUp::Waiting,
        _ => zack_engine::FollowUp::NeedsReply,
    };
    let list = st.engine.followups(kind, q.account.as_deref(), q.days.unwrap_or(3), Actor::Human)?;
    Ok(Json(json!({ "messages": list })))
}

async fn activity(State(st): State<AppState>) -> R<serde_json::Value> {
    Ok(Json(json!({ "activity": st.engine.activity(200)? })))
}

/// What agents and rules did to a conversation.
async fn thread_activity(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    Ok(Json(json!({ "activity": st.engine.thread_activity(id, 20)? })))
}

#[derive(Deserialize)]
struct ChangesetsQ {
    before: Option<i64>,
    limit: Option<usize>,
}

/// Agent work grouped into changesets, newest first.
async fn changesets(State(st): State<AppState>, Query(q): Query<ChangesetsQ>) -> R<serde_json::Value> {
    Ok(Json(json!({ "changesets": st.engine.changesets(q.limit.unwrap_or(50), q.before)? })))
}

/// A changeset's entries with what each touched (conversations carry a current message id).
async fn changeset(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    Ok(Json(json!({ "entries": st.engine.changeset(id)? })))
}

async fn undo_changeset(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    let (undone, errors) = st.engine.undo_changeset(id).await?;
    Ok(Json(json!({ "undone": undone, "errors": errors })))
}

async fn views(State(st): State<AppState>) -> R<serde_json::Value> {
    Ok(Json(json!({ "views": st.engine.view_infos(Actor::Human)? })))
}

async fn save_view(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(mut v): Json<zack_core::config::View>,
) -> R<serde_json::Value> {
    if v.id.is_empty() {
        v.id = id.clone();
    }
    let saved = st.engine.save_view(v, Actor::Human)?;
    // Renaming the id: the old view goes once the new one is there.
    if saved.id != id && st.engine.view(&id).is_ok() {
        st.engine.remove_view(&id, Actor::Human)?;
    }
    Ok(Json(json!({ "view": saved })))
}

async fn remove_view(State(st): State<AppState>, Path(id): Path<String>) -> R<serde_json::Value> {
    st.engine.remove_view(&id, Actor::Human)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct ApplyQ {
    #[serde(default)]
    dry_run: bool,
}

async fn apply_view(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ApplyQ>,
) -> R<serde_json::Value> {
    Ok(Json(json!({ "count": st.engine.apply_view(&id, q.dry_run, Actor::Human).await? })))
}

async fn undo(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    st.engine.undo(id).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn instructions(State(st): State<AppState>) -> Json<serde_json::Value> {
    Json(json!({ "instructions": st.engine.instructions() }))
}

#[derive(Deserialize)]
struct InstructionsBody {
    instructions: String,
}

async fn set_instructions(State(st): State<AppState>, Json(b): Json<InstructionsBody>) -> R<serde_json::Value> {
    st.engine.set_instructions(&b.instructions, Actor::Human)?;
    Ok(Json(json!({ "instructions": st.engine.instructions() })))
}

#[derive(Deserialize)]
struct SendersQ {
    account: Option<String>,
    days: Option<u32>,
    limit: Option<usize>,
}

async fn senders(State(st): State<AppState>, Query(q): Query<SendersQ>) -> R<serde_json::Value> {
    let list = st.engine.senders(q.account.as_deref(), q.days.unwrap_or(90), q.limit.unwrap_or(100), Actor::Human)?;
    Ok(Json(json!({ "senders": list })))
}

#[derive(Deserialize)]
struct SenderBody {
    account: String,
    address: String,
}

async fn unsubscribe(State(st): State<AppState>, Json(b): Json<SenderBody>) -> R<zack_engine::Unsubscribed> {
    Ok(Json(st.engine.unsubscribe(&b.account, &b.address, Actor::Human).await?))
}

async fn dismiss_proposal(State(st): State<AppState>, Json(b): Json<SenderBody>) -> R<serde_json::Value> {
    st.engine.dismiss_unsubscribe(&b.account, &b.address)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct MoveBody {
    ids: Vec<i64>,
    folder: String,
}

async fn move_messages(State(st): State<AppState>, Json(b): Json<MoveBody>) -> R<serde_json::Value> {
    st.engine.move_to(&b.ids, &b.folder).await?;
    Ok(Json(json!({ "ok": true })))
}

async fn sync(State(st): State<AppState>, Json(q): Json<AccountQ>) -> R<serde_json::Value> {
    let reports = st.engine.sync(q.account.as_deref(), &SyncOptions::default()).await?;
    Ok(Json(json!({ "reports": reports })))
}

#[derive(Deserialize)]
struct DraftsQ {
    status: Option<DraftStatus>,
}

async fn drafts(State(st): State<AppState>, Query(q): Query<DraftsQ>) -> R<serde_json::Value> {
    Ok(Json(json!({ "drafts": st.engine.drafts(q.status)? })))
}

async fn draft(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.draft(id)?).unwrap_or_default()))
}

async fn create_draft(State(st): State<AppState>, Json(c): Json<Compose>) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.create_draft(c, Actor::Human)?).unwrap_or_default()))
}

async fn update_draft(State(st): State<AppState>, Path(id): Path<i64>, Json(c): Json<Compose>) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.update_draft(id, c, Actor::Human)?).unwrap_or_default()))
}

#[derive(Deserialize)]
struct UploadQ {
    name: String,
    #[serde(default)]
    mime: String,
}

/// The request body is the file itself; name and type come in the query.
async fn upload(State(st): State<AppState>, Query(q): Query<UploadQ>, body: axum::body::Bytes) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.save_upload(&q.name, &q.mime, &body)?).unwrap_or_default()))
}

#[derive(Deserialize)]
struct SignatureBody {
    signature: Option<String>,
}

async fn set_signature(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Json(b): Json<SignatureBody>,
) -> R<serde_json::Value> {
    let a = st.engine.set_signature(&id, b.signature)?;
    Ok(Json(json!({ "signature": a.signature })))
}

async fn delete_draft(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    st.engine.delete_draft(id)?;
    Ok(Json(json!({ "ok": true })))
}

async fn send_draft(State(st): State<AppState>, Path(id): Path<i64>) -> R<serde_json::Value> {
    Ok(Json(serde_json::to_value(st.engine.send_draft(id, Actor::Human).await?).unwrap_or_default()))
}

async fn send(State(st): State<AppState>, Json(c): Json<Compose>) -> R<serde_json::Value> {
    let d = st.engine.create_draft(c, Actor::Human)?;
    Ok(Json(serde_json::to_value(st.engine.send_draft(d.id, Actor::Human).await?).unwrap_or_default()))
}

/// Decrements the watcher count when an event stream closes.
struct Watch(AppState);

impl Drop for Watch {
    fn drop(&mut self) {
        self.0.watchers.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Server-sent events for live updates. While any stream is open, background sync runs.
async fn events(
    State(st): State<AppState>,
    axum::Extension(closing): axum::Extension<crate::hosting::Closing>,
) -> Sse<impl Stream<Item = Result<SseEvent, Infallible>>> {
    st.watchers.fetch_add(1, Ordering::Relaxed);
    st.wake.notify_one();
    let watch = Watch(st.clone());
    let stream = BroadcastStream::new(st.engine.subscribe()).filter_map(move |e| {
        let _keep = &watch;
        let ev = e.ok().and_then(|e| SseEvent::default().json_data(e).ok()).map(Ok);
        async move { ev }
    });
    let stream = stream.take_until(Box::pin(closing.wait()));
    Sse::new(stream).keep_alive(KeepAlive::default())
}

/// The `zack` command of the desktop app (see `command`).
async fn command_status() -> R<crate::command::Status> {
    Ok(Json(tokio::task::spawn_blocking(crate::command::status).await.map_err(cfg_err)?))
}

async fn command_install() -> R<crate::command::Status> {
    tokio::task::spawn_blocking(crate::command::install).await.map_err(cfg_err)?.map_err(cfg_err)?;
    command_status().await
}

async fn command_remove() -> R<crate::command::Status> {
    tokio::task::spawn_blocking(crate::command::remove).await.map_err(cfg_err)?.map_err(cfg_err)?;
    command_status().await
}

/// Another zack of this profile (the desktop app) takes over.
async fn shutdown(State(st): State<AppState>) -> Json<serde_json::Value> {
    st.stop.notify_one();
    Json(json!({ "ok": true }))
}

async fn update_status(State(st): State<AppState>) -> Json<serde_json::Value> {
    let settings = st.engine.update_settings();
    let status = st.updater.as_ref().map(|u| u.status());
    Json(json!({
        "supported": status.is_some(), "version": zack_core::VERSION,
        "channel": settings.channel, "auto": settings.auto, "status": status.unwrap_or_default(),
    }))
}

async fn update_settings(
    State(st): State<AppState>,
    Json(u): Json<zack_core::config::UpdateConfig>,
) -> R<serde_json::Value> {
    st.engine.set_update_settings(u)?;
    Ok(update_check(State(st)).await)
}

fn updater(st: &AppState) -> Result<std::sync::Arc<dyn crate::update::Updater>, ApiError> {
    st.updater.clone().ok_or_else(|| {
        zack_core::Error::config("this zack wasn't installed as an app; update it the way you installed it").into()
    })
}

/// Look for a new version now (the result is in the status).
async fn update_check(State(st): State<AppState>) -> Json<serde_json::Value> {
    if let Some(u) = &st.updater {
        u.check().await;
    }
    update_status(State(st)).await
}

/// Download, verify and install the version found; the app restarts itself. Progress and
/// errors are in the status.
async fn update_install(State(st): State<AppState>) -> R<serde_json::Value> {
    updater(&st)?.install();
    Ok(update_status(State(st)).await)
}

/// A CLI call forwarded by `zack` (see the CLI's `forward` module).
async fn cli_call(State(st): State<AppState>, Json(req): Json<serde_json::Value>) -> axum::response::Response {
    use axum::response::IntoResponse;
    match &st.cli {
        Some(run) => Json(run(req).await).into_response(),
        None => (axum::http::StatusCode::NOT_FOUND, "CLI forwarding is off").into_response(),
    }
}
