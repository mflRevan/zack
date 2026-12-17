use std::collections::HashMap;
use std::sync::Mutex;

use zack_core::{Error, Result};

/// Credential storage. Never persisted in config files.
pub trait Secrets: Send + Sync {
    fn get(&self, account: &str) -> Result<String>;
    fn set(&self, account: &str, secret: &str) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
}

const SERVICE: &str = "zack";

/// OS keychain (Windows Credential Manager, macOS Keychain, Secret Service).
/// `ZACK_SECRET_<ACCOUNT>` overrides it for headless/CI use.
pub struct KeyringSecrets;

fn env_key(account: &str) -> String {
    let id: String =
        account.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
    format!("ZACK_SECRET_{id}")
}

fn ke(account: &str) -> impl Fn(keyring::Error) -> Error + '_ {
    move |e| match e {
        keyring::Error::NoEntry => {
            Error::auth(format!("no stored credential for {account:?}; run `zack account login {account}`"))
        }
        e => Error::auth(format!("keyring: {e}")),
    }
}

impl Secrets for KeyringSecrets {
    fn get(&self, account: &str) -> Result<String> {
        if let Ok(v) = std::env::var(env_key(account)) {
            return Ok(v);
        }
        keyring::Entry::new(SERVICE, account).and_then(|e| e.get_password()).map_err(ke(account))
    }
    fn set(&self, account: &str, secret: &str) -> Result<()> {
        keyring::Entry::new(SERVICE, account).and_then(|e| e.set_password(secret)).map_err(ke(account))
    }
    fn delete(&self, account: &str) -> Result<()> {
        keyring::Entry::new(SERVICE, account).and_then(|e| e.delete_credential()).map_err(ke(account))
    }
}

/// In-memory secrets for tests.
#[derive(Default)]
pub struct MemorySecrets(Mutex<HashMap<String, String>>);

impl Secrets for MemorySecrets {
    fn get(&self, account: &str) -> Result<String> {
        self.0.lock().unwrap().get(account).cloned().ok_or_else(|| Error::auth(format!("no secret for {account}")))
    }
    fn set(&self, account: &str, secret: &str) -> Result<()> {
        self.0.lock().unwrap().insert(account.into(), secret.into());
        Ok(())
    }
    fn delete(&self, account: &str) -> Result<()> {
        self.0.lock().unwrap().remove(account);
        Ok(())
    }
}
