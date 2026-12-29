//! Updating the installed desktop app. The app implements [`Updater`]; the web UI drives it
//! through the local API, so web content never talks to the native shell directly.

use futures::future::BoxFuture;
use serde::Serialize;

/// Where an update stands, for the UI to show.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Status {
    #[default]
    Idle,
    Checking,
    /// Checked: this is the newest version of the channel.
    Current,
    Available {
        version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        notes: Option<String>,
    },
    Downloading {
        version: String,
        received: u64,
        total: Option<u64>,
    },
    /// Downloaded and verified; the app is about to restart.
    Installing {
        version: String,
    },
    Error {
        message: String,
    },
}

pub trait Updater: Send + Sync {
    fn status(&self) -> Status;
    /// Look for a newer version in the configured channel.
    fn check(&self) -> BoxFuture<'_, ()>;
    /// Download, verify and install the version found, then restart. Returns at once.
    fn install(&self);
}
