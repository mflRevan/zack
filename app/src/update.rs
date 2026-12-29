//! Updates from GitHub releases. Every download is checked against the public key built into
//! the app before it is installed; an update that fails the check is thrown away.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures::future::BoxFuture;
use semver::Version;
use tauri::{AppHandle, Url};
use tauri_plugin_updater::{Update, UpdaterExt};
use tauri_plugin_window_state::{AppHandleExt, StateFlags};
use zack_core::config::{UpdateChannel, UpdateConfig};
use zack_web::update::{Status, Updater};

/// The latest release; GitHub never counts pre-releases here.
const STABLE: &str = "https://github.com/mflRevan/zack/releases/latest/download/latest.json";
/// The rolling pre-release built from `main`.
const DEV: &str = "https://github.com/mflRevan/zack/releases/download/dev/latest.json";
const PUBLIC_KEY: &str = env!("ZACK_UPDATE_PUBKEY");
const EVERY: Duration = Duration::from_secs(6 * 3600);

#[derive(Default)]
struct State {
    status: Status,
    found: Option<Update>,
}

pub struct AppUpdater {
    app: AppHandle,
    state: Arc<Mutex<State>>,
}

impl AppUpdater {
    pub fn new(app: AppHandle) -> Self {
        Self { app, state: Default::default() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn settings() -> UpdateConfig {
        let load = || zack_engine::Paths::resolve()?.load_config();
        load().map(|c| c.update).unwrap_or_default()
    }

    /// Look now and every few hours, unless the user turned that off.
    pub fn watch(self: Arc<Self>) {
        if PUBLIC_KEY.is_empty() {
            return; // a build that can't update
        }
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_secs(10)).await;
            loop {
                if Self::settings().auto {
                    self.check().await;
                }
                tokio::time::sleep(EVERY).await;
            }
        });
    }

    async fn look(&self) -> Result<Option<Update>, String> {
        if PUBLIC_KEY.is_empty() {
            return Err("this build has no update key, so it can't check that an update is genuine".into());
        }
        let channel = Self::settings().channel;
        let url = match channel {
            UpdateChannel::Stable => STABLE,
            UpdateChannel::Dev => DEV,
        };
        let url = test_url().unwrap_or(url.into());
        let url: Url = url.parse().map_err(|e| format!("{url}: {e}"))?;
        let app = self.app.clone();
        let updater = self
            .app
            .updater_builder()
            .pubkey(PUBLIC_KEY)
            .endpoints(vec![url])
            .map_err(|e| e.to_string())?
            .version_comparator(move |current, release| wanted(channel, &current, &release.version))
            // Windows only: the installer starts right after this and replaces our files.
            .on_before_exit(move || {
                let _ = app.save_window_state(StateFlags::all());
                crate::stop(&app);
                app.cleanup_before_exit();
            })
            .timeout(Duration::from_secs(900))
            .build()
            .map_err(|e| e.to_string())?;
        updater.check().await.map_err(|e| match e {
            tauri_plugin_updater::Error::ReleaseNotFound => "no build was found in this channel yet".into(),
            e => format!("couldn't check for updates: {e}"),
        })
    }
}

/// Checks of the update flow (scripts/update_check.py) point debug builds at a local server, with
/// a file in the profile: an environment variable doesn't survive the restart when the installer
/// runs as administrator, because Windows then starts the app anew as the normal user.
fn test_url() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let paths = zack_engine::Paths::resolve().ok()?;
    std::fs::read_to_string(paths.config.with_file_name("update-url")).ok().map(|u| u.trim().to_string())
}

/// Newer versions; and in the stable channel the release itself when a dev build is running,
/// even though its number is lower: that is how one goes back.
fn wanted(channel: UpdateChannel, current: &Version, release: &Version) -> bool {
    release > current || (channel == UpdateChannel::Stable && !current.pre.is_empty() && release.pre.is_empty())
}

impl Updater for AppUpdater {
    fn status(&self) -> Status {
        self.state().status.clone()
    }

    fn check(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            {
                let mut s = self.state();
                if matches!(s.status, Status::Checking | Status::Downloading { .. } | Status::Installing { .. }) {
                    return;
                }
                s.status = Status::Checking;
                s.found = None;
            }
            let found = self.look().await;
            let mut s = self.state();
            match found {
                Ok(Some(u)) => {
                    s.status = Status::Available { version: u.version.clone(), notes: u.body.clone() };
                    s.found = Some(u);
                }
                Ok(None) => s.status = Status::Current,
                Err(message) => s.status = Status::Error { message },
            }
        })
    }

    fn install(&self) {
        let Some(update) = self.state().found.take() else { return };
        let (state, app) = (self.state.clone(), self.app.clone());
        let set = move |status| state.lock().unwrap_or_else(|p| p.into_inner()).status = status;
        let version = update.version.clone();
        set(Status::Downloading { version: version.clone(), received: 0, total: None });
        tauri::async_runtime::spawn(async move {
            let mut received = 0;
            let progress = |chunk: usize, total| {
                received += chunk as u64;
                set(Status::Downloading { version: version.clone(), received, total });
            };
            let done = match update.download(progress, || {}).await {
                Ok(bytes) => {
                    set(Status::Installing { version: version.clone() });
                    // Let the UI show it: on Windows this call ends the process.
                    tokio::time::sleep(Duration::from_millis(1500)).await;
                    update.install(bytes)
                }
                Err(e) => Err(e),
            };
            match done {
                Ok(()) => app.request_restart(),
                Err(e) => {
                    tracing::error!("update to {version}: {e}");
                    set(Status::Error { message: format!("the update to {version} wasn't installed: {e}") });
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels() {
        let v = |s: &str| Version::parse(s).unwrap();
        let (stable, dev) = (UpdateChannel::Stable, UpdateChannel::Dev);
        assert!(wanted(stable, &v("0.1.0"), &v("0.1.1")));
        assert!(!wanted(stable, &v("0.1.1"), &v("0.1.1")));
        assert!(!wanted(stable, &v("0.2.0"), &v("0.1.1")), "never back from a release");
        assert!(wanted(dev, &v("0.1.0"), &v("0.1.1-dev.7")));
        assert!(wanted(dev, &v("0.1.1-dev.9"), &v("0.1.1-dev.10")), "numbers, not text");
        assert!(!wanted(dev, &v("0.1.1"), &v("0.1.1-dev.10")), "the release is newer than its dev builds");
        assert!(wanted(stable, &v("0.1.1-dev.10"), &v("0.1.0")), "switching back to stable");
        assert!(wanted(stable, &v("0.1.1-dev.10"), &v("0.1.1")));
        assert!(!wanted(dev, &v("0.1.1-dev.10"), &v("0.1.1-dev.10")));
    }
}
