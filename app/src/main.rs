//! zack as a desktop app: the engine and web server of `zack serve` in this process, shown in a
//! native window. Quitting stops all of it.
//!
//! The window is a browser on `http://localhost:<port>/` with no access to the native shell: no
//! Tauri command is exposed to it. What the UI needs from the app (updates) goes through zack's
//! local API, like everything else.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod server;
mod update;
mod window;

use std::sync::Arc;

use tauri::{Manager, RunEvent};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};

/// Command line of the app itself (the CLI is its own program, `zack`).
struct Args {
    /// Use this profile directory instead of the user's (tests, second profile).
    home: Option<std::path::PathBuf>,
    /// Open, wait until the UI is up, and quit: 0 when it worked (release checks).
    smoke_test: bool,
}

fn args() -> Args {
    let mut out = Args { home: std::env::var_os("ZACK_HOME").map(Into::into), smoke_test: false };
    let mut it = std::env::args_os().skip(1);
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("--home") => out.home = it.next().map(Into::into),
            Some("--smoke-test") => out.smoke_test = true,
            _ => {} // e.g. what macOS or an updater passes
        }
    }
    out
}

/// `zack-app --cli …` is the bundled command line. An AppImage has one way in, so its `zack`
/// command and starting at login go through here.
#[cfg(unix)]
fn command_line() {
    use std::os::unix::process::CommandExt;
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|a| a == "--cli") {
        let cli = std::env::current_exe().map(|e| e.with_file_name("zack"));
        let err = cli.map(|cli| std::process::Command::new(cli).args(args).exec());
        eprintln!("zack: {err:?}"); // `exec` only returns when it failed
        std::process::exit(1);
    }
}

fn main() {
    #[cfg(unix)]
    command_line();
    let args = args();
    if let Some(home) = &args.home {
        // SAFETY: first thing in the process, no other thread exists yet.
        unsafe { std::env::set_var("ZACK_HOME", home) };
    }
    #[cfg(target_os = "linux")]
    if std::path::Path::new("/proc/driver/nvidia").exists()
        && std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
    {
        // WebKitGTK's DMA-BUF renderer shows an empty window with NVIDIA's driver.
        // SAFETY: as above.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    log_to_file();

    let mut builder = tauri::Builder::default();
    if args.home.is_none() {
        // Opening zack again brings the running window to the front.
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window(window::MAIN) {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }));
    }
    let app = builder
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            #[cfg(unix)]
            quit_on_signals(app.handle().clone());
            let updater = Arc::new(update::AppUpdater::new(app.handle().clone()));
            match server::Server::start(updater.clone()) {
                Ok(s) => {
                    let url = format!("http://localhost:{}/", s.port);
                    app.manage(s);
                    window::open(app.handle(), &url, args.home.as_deref(), args.smoke_test)?;
                    if !args.smoke_test {
                        updater.watch();
                    }
                }
                Err(e) => {
                    tracing::error!("{e}");
                    if args.smoke_test {
                        eprintln!("{e}");
                        std::process::exit(1); // the event loop, which `exit` asks, isn't running yet
                    }
                    window::open_error(app.handle(), &e, args.home.as_deref(), updater)?;
                }
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the app starts");
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            let _ = app.save_window_state(StateFlags::all());
            stop(app);
            // Someone who has zack start at login wants it there without the window, too.
            if std::env::var_os("ZACK_HOME").is_none()
                && let Err(e) = zack_web::service::resume()
            {
                tracing::warn!("background server: {e}");
            }
        }
    });
}

/// Logging out, `kill` and system shutdown ask with a signal: close properly then, too.
#[cfg(unix)]
fn quit_on_signals(app: tauri::AppHandle) {
    use tokio::signal::unix::{SignalKind, signal};
    for kind in [SignalKind::terminate(), SignalKind::interrupt(), SignalKind::hangup()] {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            if let Ok(mut s) = signal(kind)
                && s.recv().await.is_some()
            {
                app.exit(0);
            }
        });
    }
}

/// Stop the server and wait until the database is closed and the port is free.
pub(crate) fn stop(app: &tauri::AppHandle) {
    if let Some(s) = app.try_state::<server::Server>() {
        s.stop();
    }
}

/// The app has no console: warnings go to `zack-app.log` next to the database, started over
/// when it gets long.
fn log_to_file() {
    let Ok(paths) = zack_engine::Paths::resolve() else { return };
    let path = paths.db.with_file_name("zack-app.log");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let long = std::fs::metadata(&path).is_ok_and(|m| m.len() > 1024 * 1024);
    let file = std::fs::OpenOptions::new().create(true).write(true).append(!long).truncate(long).open(&path);
    if let Ok(f) = file {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::try_from_env("ZACK_LOG").unwrap_or_else(|_| "warn".into()))
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(f))
            .try_init();
    }
}
