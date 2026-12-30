//! The app's window: zack's web UI, kept to itself. Links open in the user's browser.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::webview::{DownloadEvent, NewWindowResponse, PageLoadEvent, WebviewWindowBuilder};
use tauri::{AppHandle, WebviewUrl};
use url::Url;
use zack_web::update::Updater;

use crate::update::AppUpdater;

pub const MAIN: &str = "main";
const SMOKE: &str = "zack-smoke-test ";

fn base<'a>(
    app: &'a AppHandle,
    url: WebviewUrl,
    home: Option<&Path>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let mut b =
        WebviewWindowBuilder::new(app, MAIN, url).title("zack").inner_size(1280.0, 820.0).min_inner_size(380.0, 480.0);
    if let Some(home) = home {
        // A profile of its own keeps its browser data, too.
        b = b.data_directory(home.join("webview"));
    }
    b
}

/// Open zack's UI at `url`.
pub fn open(app: &AppHandle, url: &str, home: Option<&Path>, smoke_test: bool) -> tauri::Result<()> {
    let own: Url = url.parse().expect("our own address");
    let origin = own.origin();
    let mut b = base(app, WebviewUrl::External(own), home)
        .on_navigation(move |to| {
            // Mail is shown in frames without an address of their own.
            let inside = to.origin() == origin || matches!(to.scheme(), "about" | "blob");
            if !inside {
                open_outside(to);
            }
            inside
        })
        .on_new_window(|to, _| {
            open_outside(&to);
            NewWindowResponse::Deny
        })
        .on_download(|_, event| {
            if let DownloadEvent::Requested { destination, .. } = event {
                match save_as(destination) {
                    Some(path) => *destination = path,
                    None => return false,
                }
            }
            true
        });
    if smoke_test {
        b = smoke(app, b);
    } else {
        #[cfg(target_os = "linux")]
        {
            let loaded = Arc::new(AtomicBool::new(false));
            crate::graphics::watch(app.clone(), loaded.clone());
            b = b.on_page_load(move |_, p| {
                if p.event() == PageLoadEvent::Finished {
                    loaded.store(true, Ordering::Relaxed);
                }
            });
        }
    }
    b.build()?;
    Ok(())
}

/// Say why zack couldn't start, and offer the way out that needs no working zack: a newer
/// version. Without it, one bad release would leave people stuck.
pub fn open_error(app: &AppHandle, message: &str, home: Option<&Path>, updater: Arc<AppUpdater>) -> tauri::Result<()> {
    let mut page: Url = "http://x/index.html".parse().expect("valid");
    page.query_pairs_mut().append_pair("error", message);
    let page = format!("index.html?{}", page.query().unwrap_or_default());
    // The page has no access to the app either. Its buttons are links that never open.
    let asked = updater.clone();
    let w = base(app, WebviewUrl::App(page.into()), home)
        .inner_size(600.0, 460.0)
        .on_navigation(move |to| {
            if to.host_str() != Some(ACTIONS) {
                return matches!(to.scheme(), "tauri" | "about") || to.host_str() == Some("tauri.localhost");
            }
            tracing::warn!("pressed: {}", to.as_str().chars().take(900).collect::<String>());
            let updater = asked.clone();
            match to.path() {
                "/said" => {}
                "/install" => updater.install(),
                "/releases" => open_outside(&RELEASES.parse().expect("valid")),
                _ => {
                    tauri::async_runtime::spawn(async move { updater.check().await });
                }
            }
            false
        })
        .build()?;
    tauri::async_runtime::spawn(async move {
        updater.check().await;
        loop {
            let status = serde_json::to_string(&updater.status()).unwrap_or_default();
            if w.eval(format!("window.updateStatus && updateStatus({status})")).is_err() {
                break; // the window is gone
            }
            if clicks_itself() {
                // First what the page shows, for the log; then the button.
                let _ = w.eval(format!(
                    "(() => {{ const b = document.getElementById('act'); if (!window.said) {{ window.said = 1; \
                     location.href = 'https://{ACTIONS}/said?' + encodeURIComponent(document.body.innerText) }} \
                     else if (!b.hidden) b.click() }})()"
                ));
            }
            tokio::time::sleep(Duration::from_millis(400)).await;
        }
    });
    Ok(())
}

/// scripts/update_check.py can't press the button: debug builds do it when asked to.
fn clicks_itself() -> bool {
    cfg!(debug_assertions)
        && zack_engine::Paths::resolve().is_ok_and(|p| p.config.with_file_name("press-update").exists())
}

/// The error page's buttons link here.
const ACTIONS: &str = "app.zack.invalid";
const RELEASES: &str = "https://github.com/mflRevan/zack/releases";

/// Web and mail links go to the user's own programs; nothing else leaves (a mail could carry
/// links that start other programs).
fn open_outside(to: &Url) {
    if matches!(to.scheme(), "https" | "http" | "mailto")
        && let Err(e) = tauri_plugin_opener::open_url(to.as_str(), None::<&str>)
    {
        tracing::warn!("opening a link: {e}");
    }
}

/// Where a download goes: the Downloads folder, never over an existing file.
fn save_as(suggested: &Path) -> Option<PathBuf> {
    let name = suggested.file_name()?;
    let dir = suggested.parent().filter(|p| p.is_absolute()).map(Path::to_path_buf).or_else(downloads)?;
    let (stem, ext) = (Path::new(name).file_stem()?.to_string_lossy(), Path::new(name).extension());
    (0..1000)
        .map(|i| match (i, ext) {
            (0, _) => dir.join(name),
            (_, Some(e)) => dir.join(format!("{stem} ({i}).{}", e.to_string_lossy())),
            (_, None) => dir.join(format!("{stem} ({i})")),
        })
        .find(|p| !p.exists())
}

fn downloads() -> Option<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    let dir = std::env::var_os("XDG_DOWNLOAD_DIR").map(PathBuf::from).unwrap_or(Path::new(&home).join("Downloads"));
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Quit with 0 once the UI has rendered, or 1 when it hasn't within a minute. The page reports
/// through its title: it has no other way to talk to the app.
fn smoke<'a>(
    app: &AppHandle,
    b: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    static LOADED: AtomicBool = AtomicBool::new(false);
    let late = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(60));
        eprintln!("smoke test: the UI didn't come up (page loaded: {})", LOADED.load(Ordering::Relaxed));
        late.exit(1);
    });
    let done = app.clone();
    b.on_page_load(|w, p| {
        if p.event() == PageLoadEvent::Finished && !LOADED.swap(true, Ordering::Relaxed) {
            let _ = w.eval(format!(
                "setInterval(() => {{ if (document.querySelector('#root main')) document.title = '{SMOKE}' + Date.now() }}, 200)"
            ));
        }
    })
    .on_document_title_changed(move |_, title| {
        if title.starts_with(SMOKE) {
            println!("smoke test: ok");
            done.exit(0);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downloads_never_overwrite() {
        let dir = std::env::temp_dir().join(format!("zack-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = save_as(&dir.join("a.pdf")).unwrap();
        assert_eq!(first, dir.join("a.pdf"));
        std::fs::write(&first, "x").unwrap();
        assert_eq!(save_as(&first).unwrap(), dir.join("a (1).pdf"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
