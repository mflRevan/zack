use std::path::{Path, PathBuf};

use zack_core::config::Config;
use zack_core::{Error, Result};

/// Where zack keeps its files. `ZACK_HOME` puts everything in one directory
/// (handy for tests, portable installs and multiple profiles).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Paths {
    pub config: PathBuf,
    pub db: PathBuf,
}

impl Paths {
    pub fn in_dir(dir: &Path) -> Self {
        Self { config: dir.join("config.toml"), db: dir.join("zack.db") }
    }

    pub fn resolve() -> Result<Self> {
        if let Some(home) = std::env::var_os("ZACK_HOME") {
            return Ok(Self::in_dir(Path::new(&home)));
        }
        let dirs = directories::ProjectDirs::from("", "", "zack")
            .ok_or_else(|| Error::config("cannot determine a home directory; set ZACK_HOME"))?;
        Ok(Self { config: dirs.config_dir().join("config.toml"), db: dirs.data_local_dir().join("zack.db") })
    }

    pub fn load_config(&self) -> Result<Config> {
        match std::fs::read_to_string(&self.config) {
            Ok(s) => toml::from_str(&s).map_err(|e| Error::config(format!("{}: {e}", self.config.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(Error::config(format!("{}: {e}", self.config.display()))),
        }
    }

    pub fn save_config(&self, cfg: &Config) -> Result<()> {
        let io = |e: std::io::Error| Error::config(format!("{}: {e}", self.config.display()));
        if let Some(dir) = self.config.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let text = toml::to_string_pretty(cfg).map_err(|e| Error::config(e.to_string()))?;
        let tmp = self.config.with_extension("toml.tmp");
        std::fs::write(&tmp, text).map_err(io)?;
        std::fs::rename(&tmp, &self.config).map_err(io)
    }
}
