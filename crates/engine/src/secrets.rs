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
        let first = entry(account, 0).and_then(|e| e.get_password()).map_err(ke(account))?;
        let Some((n, head)) = first.strip_prefix(PARTS).and_then(|r| r.split_once(':')) else { return Ok(first) };
        let mut out = head.to_string();
        for i in 1..n.parse().unwrap_or(1) {
            out.push_str(&entry(account, i).and_then(|e| e.get_password()).map_err(ke(account))?);
        }
        Ok(out)
    }
    fn set(&self, account: &str, secret: &str) -> Result<()> {
        let parts = split(secret);
        for (i, p) in parts.iter().enumerate().rev() {
            entry(account, i).and_then(|e| e.set_password(p)).map_err(ke(account))?;
        }
        // Parts a longer secret left behind.
        for i in parts.len()..MAX_PARTS {
            if entry(account, i).and_then(|e| e.delete_credential()).is_err() {
                break;
            }
        }
        Ok(())
    }
    fn delete(&self, account: &str) -> Result<()> {
        for i in 1..MAX_PARTS {
            if entry(account, i).and_then(|e| e.delete_credential()).is_err() {
                break;
            }
        }
        entry(account, 0).and_then(|e| e.delete_credential()).map_err(ke(account))
    }
}

/// Windows Credential Manager holds at most 2560 bytes (UTF-16) per entry, less than a
/// Microsoft refresh token: longer secrets are stored in parts, `<account>`, `<account>#1`, ...
/// The first part says how many there are.
const PART: Option<usize> = if cfg!(windows) { Some(1200) } else { None };
const PARTS: &str = "zack-parts:";
const MAX_PARTS: usize = 16;

fn entry(account: &str, part: usize) -> std::result::Result<keyring::Entry, keyring::Error> {
    if part == 0 {
        keyring::Entry::new(SERVICE, account)
    } else {
        keyring::Entry::new(SERVICE, &format!("{account}#{part}"))
    }
}

fn split(secret: &str) -> Vec<String> {
    let Some(part) = PART.filter(|p| secret.encode_utf16().count() > *p) else { return vec![secret.to_string()] };
    let (mut parts, mut units) = (vec![String::new()], 0);
    for c in secret.chars() {
        if units + c.len_utf16() > part {
            parts.push(String::new());
            units = 0;
        }
        units += c.len_utf16();
        parts.last_mut().expect("never empty").push(c);
    }
    let n = parts.len();
    parts[0].insert_str(0, &format!("{PARTS}{n}:"));
    parts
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

#[cfg(test)]
mod tests {
    #[test]
    fn long_secrets_are_split_where_the_keychain_needs_it() {
        assert_eq!(super::split("short"), ["short"]);
        let long = "x".repeat(3000);
        let parts = super::split(&long);
        if cfg!(windows) {
            assert_eq!(parts.len(), 3);
            assert!(parts.iter().all(|p| p.len() * 2 <= 2560));
            assert_eq!(parts.concat(), format!("zack-parts:3:{long}"));
        } else {
            assert_eq!(parts, [long]);
        }
    }
}
