//! Development environment: simulated accounts and mail (see the zack-sim crate), so nobody
//! develops or measures on a real mailbox. Used by `zack dev`.

use zack_core::config::{AccountConfig, Backend};
use zack_core::{Error, Result};

use crate::Engine;

pub use zack_sim::{SeedOptions, SeedReport};

/// Messages per simulated mailbox and folder: (address, folder, count).
pub fn sim_counts(path: &std::path::Path) -> Result<Vec<(String, String, i64)>> {
    if !path.exists() {
        return Err(Error::not_found("no simulation here; run `zack dev seed`"));
    }
    zack_sim::SimServer::open(path)?.counts()
}

impl Engine {
    /// The simulation file next to the database.
    pub fn sim_path(&self) -> std::path::PathBuf {
        self.paths.db.with_file_name("sim.db")
    }

    /// Create simulated mailboxes full of synthetic mail and add them as accounts.
    /// Refuses when real (non-simulated) accounts are configured, so a real profile is never
    /// mixed with test data: use `ZACK_HOME` (or `--home`) for a dev profile.
    pub fn dev_seed(&self, opts: &SeedOptions, latency_ms: u32) -> Result<SeedReport> {
        if self.accounts().iter().any(|a| !a.backend.is_sim()) {
            return Err(Error::config(
                "this profile has real accounts; seed a separate one: `zack --home <dir> dev seed` (or ZACK_HOME)",
            ));
        }
        let path = self.sim_path();
        if !self.accounts().is_empty() {
            return Err(Error::config("already seeded; `zack dev reset` first to start over"));
        }
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
        let report = zack_sim::seed(&path, opts)?;
        for p in &report.accounts {
            self.save_account(
                AccountConfig {
                    id: p.id.clone(),
                    email: p.email.clone(),
                    name: Some(p.name.clone()),
                    label: Some(p.label.clone()),
                    tone: None,
                    signature: None,
                    backend: Backend::Sim { server: path.display().to_string(), latency_ms },
                    agent: Default::default(),
                    sync: Default::default(),
                },
                None,
            )?;
        }
        Ok(report)
    }

    /// Deliver new mail into the simulated inboxes (as if it just arrived).
    pub fn dev_deliver(&self, count: usize, seed: u64) -> Result<usize> {
        zack_sim::deliver_random(&self.sim_path(), count, seed)
    }

    /// Change the simulated round trip of every simulated account.
    pub fn dev_latency(&self, latency_ms: u32) -> Result<()> {
        for mut a in self.accounts() {
            if let Backend::Sim { latency_ms: l, .. } = &mut a.backend {
                *l = latency_ms;
                self.save_account(a, None)?;
            }
        }
        self.pool.lock().unwrap().clear();
        Ok(())
    }

    /// Remove simulated accounts, their local data and the simulation file.
    pub fn dev_reset(&self) -> Result<usize> {
        let sims: Vec<String> = self.accounts().into_iter().filter(|a| a.backend.is_sim()).map(|a| a.id).collect();
        for id in &sims {
            self.remove_account(id)?;
        }
        self.pool.lock().unwrap().clear();
        let path = self.sim_path();
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
        }
        Ok(sims.len())
    }
}
