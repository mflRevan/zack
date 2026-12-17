//! The built frontend (`web/dist`). Debug builds read it from disk on each request, so
//! `pnpm build` (or `pnpm dev` with the proxy) needs no Rust rebuild; release builds embed it.

use axum::http::{StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../web/dist"]
#[allow_missing = true]
struct Dist;

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if let Some(r) = file(path) {
        return r;
    }
    // SPA: any other path renders the app.
    file("index.html").unwrap_or_else(|| {
        (StatusCode::OK, Html("<h1>zack</h1><p>The web UI is not built. Run <code>pnpm --dir web build</code>.</p>"))
            .into_response()
    })
}

fn file(path: &str) -> Option<Response> {
    let f = Dist::get(if path.is_empty() { "index.html" } else { path })?;
    let mime = mime_guess::from_path(path).first_or(mime_guess::mime::TEXT_HTML);
    // Hashed build assets never change; the shell must always be fresh.
    let cache = if path.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    Some(
        ([(header::CONTENT_TYPE, mime.as_ref().to_string()), (header::CACHE_CONTROL, cache.to_string())], f.data)
            .into_response(),
    )
}
