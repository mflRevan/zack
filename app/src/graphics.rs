//! Linux: some graphics drivers make WebKitGTK hang or show an empty window. When the page doesn't
//! come up, zack restarts itself drawing without the graphics card, and stays with that until the
//! next version of zack (which brings another WebKitGTK).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Far longer than the page takes on a slow machine (about 3 s), short enough to wait for.
const PATIENCE: Duration = Duration::from_secs(12);

/// Holds the version of zack that found it needs this.
fn note() -> Option<PathBuf> {
    Some(zack_engine::Paths::resolve().ok()?.db.with_file_name("draws-in-software"))
}

fn in_software() -> bool {
    note().and_then(|n| std::fs::read_to_string(n).ok()).is_some_and(|v| v.trim() == zack_core::VERSION)
}

/// Before anything else in the process: the libraries read these when they load.
pub fn prepare() {
    let set = |k: &str, v: &str| {
        if std::env::var_os(k).is_none() {
            // SAFETY: called first thing in `main`, no other thread exists yet.
            unsafe { std::env::set_var(k, v) };
        }
    };
    // Shows an empty window with NVIDIA's driver.
    if std::path::Path::new("/proc/driver/nvidia").exists() {
        set("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    if in_software() {
        set("LIBGL_ALWAYS_SOFTWARE", "1");
        set("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

/// Restart in software when `loaded` isn't set in time.
pub fn watch(app: tauri::AppHandle, loaded: Arc<AtomicBool>) {
    if in_software() {
        return; // it isn't the graphics, or nothing more can be done about it
    }
    std::thread::spawn(move || {
        std::thread::sleep(PATIENCE);
        if loaded.load(Ordering::Relaxed) {
            return;
        }
        tracing::error!("the window's page didn't come up; restarting without the graphics card");
        if let Some(n) = note()
            && std::fs::write(n, zack_core::VERSION).is_ok()
        {
            // The window may be stuck: don't wait for the event loop.
            crate::stop(&app);
            tauri::process::restart(&tauri::Manager::env(&app));
        }
    });
}
