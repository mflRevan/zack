//! The `zack` command that comes with the desktop app, for the user's terminal and their agents.
//! The app's folder isn't on the PATH, so this offers it there, and takes it away again.
//!
//! - Windows: `<app>\bin` (only `zack.exe`, not the app's other programs) on the user's PATH
//! - macOS: a link in `~/.local/bin`
//! - Linux: a small script in `~/.local/bin` that starts the AppImage's command line

use std::path::PathBuf;

use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct Status {
    /// This zack is the desktop app (others are installed as a command to begin with).
    pub supported: bool,
    pub installed: bool,
    /// Where the command is.
    pub path: Option<PathBuf>,
    /// Another `zack` a terminal finds first.
    pub other: Option<PathBuf>,
    /// What is left for the user to do, e.g. adding a folder to the PATH.
    pub hint: Option<String>,
}

/// The app's own command-line program, when running from the app.
fn bundled() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let app = dir.join(if cfg!(windows) { "zack-app.exe" } else { "zack-app" });
    let cli = dir.join(if cfg!(windows) { "zack.exe" } else { "zack" });
    // `<app>\bin\zack.exe` is the same program.
    let up = dir.parent().map(|d| (d.join("zack-app.exe"), d.join("zack.exe")));
    if app.is_file() && cli.is_file() {
        Some(cli)
    } else {
        up.filter(|(a, c)| cfg!(windows) && a.is_file() && c.is_file()).map(|(_, c)| c)
    }
}

pub fn status() -> Status {
    match bundled() {
        Some(cli) => imp::status(&cli),
        None => Status::default(),
    }
}

pub fn install() -> Result<(), String> {
    imp::install(&bundled().ok_or("this zack isn't the desktop app")?)
}

/// Take the command away again; only what `install` made.
pub fn remove() -> Result<(), String> {
    imp::remove(&bundled().ok_or("this zack isn't the desktop app")?)
}

#[cfg(windows)]
mod imp {
    use super::Status;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Run a PowerShell script; `ZACK_DIR` holds the folder, so no quoting can go wrong.
    fn powershell(script: &str, dir: &Path) -> Result<String, String> {
        use std::os::windows::process::CommandExt;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("ZACK_DIR", dir)
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    // Everything else stays to the letter, empty entries included. The raw value: reading it the usual way would expand and so freeze entries like
    // %USERPROFILE%\bin.
    const READ: &str = "$k = Get-Item 'HKCU:\\Environment'
        $p = [string]$k.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
        $parts = @($p -split ';')
        $rest = @($parts | Where-Object { $_.TrimEnd('\\') -ne $env:ZACK_DIR })";
    // Setting any variable through .NET tells running programs that the environment changed.
    const TELL: &str = "[Environment]::SetEnvironmentVariable('ZACK_PATH_CHANGED', $null, 'User')";

    fn bin(cli: &Path) -> PathBuf {
        cli.with_file_name("bin")
    }

    pub fn status(cli: &Path) -> Status {
        let dir = bin(cli);
        let path = dir.join("zack.exe");
        // What a new terminal will search: the machine's folders, then the user's.
        let script = "$m = [Environment]::GetEnvironmentVariable('Path', 'Machine')
             $u = [Environment]::GetEnvironmentVariable('Path', 'User')
             \"$m;$u\"";
        let search = powershell(script, &dir).unwrap_or_default();
        let mut found = std::env::split_paths(&search).filter(|d| !d.as_os_str().is_empty());
        let same = |d: &Path| d.to_string_lossy().trim_end_matches('\\').eq_ignore_ascii_case(&dir.to_string_lossy());
        let first = found.find(|d| same(d) || d.join("zack.exe").is_file());
        let installed = path.is_file() && std::env::split_paths(&search).any(|d| same(&d));
        let other = first.filter(|d| !same(d)).map(|d| d.join("zack.exe"));
        Status { supported: true, installed, path: Some(path), other, hint: None }
    }

    pub fn install(cli: &Path) -> Result<(), String> {
        let dir = bin(cli);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        // The installer makes this one too (and renews it with every update).
        let target = dir.join("zack.exe");
        if !target.is_file() {
            std::fs::hard_link(cli, &target)
                .or_else(|_| std::fs::copy(cli, &target).map(|_| ()))
                .map_err(|e| e.to_string())?;
        }
        // First, so it is found before an older zack in another of the user's folders.
        let write =
            "Set-ItemProperty 'HKCU:\\Environment' Path (@($env:ZACK_DIR) + $rest -join ';') -Type ExpandString";
        powershell(&format!("$ErrorActionPreference = 'Stop'\n{READ}\n{write}\n{TELL}"), &dir).map(|_| ())
    }

    pub fn remove(cli: &Path) -> Result<(), String> {
        let write = "if ($rest.Count -ne $parts.Count) {
            Set-ItemProperty 'HKCU:\\Environment' Path ($rest -join ';') -Type ExpandString";
        powershell(&format!("$ErrorActionPreference = 'Stop'\n{READ}\n{write}\n{TELL} }}"), &bin(cli)).map(|_| ())
    }
}

#[cfg(unix)]
mod imp {
    use super::Status;
    use std::path::{Path, PathBuf};

    const MARK: &str = "# Made by the zack app: its command line.";

    fn dir() -> Result<PathBuf, String> {
        Ok(PathBuf::from(std::env::var_os("HOME").ok_or("HOME isn't set")?).join(".local/bin"))
    }

    /// What `~/.local/bin/zack` should be: a script for an AppImage, whose files only exist while
    /// it runs, else a link.
    fn script() -> Option<String> {
        let image = std::env::var("APPIMAGE").ok().filter(|p| !p.is_empty())?;
        Some(format!("#!/bin/sh\n{MARK}\nexec '{}' --cli \"$@\"\n", image.replace('\'', r"'\''")))
    }

    fn ours(path: &Path) -> bool {
        match std::fs::read_link(path) {
            Ok(to) => to.with_file_name("zack-app").is_file() || to.to_string_lossy().contains("zack.app/"),
            Err(_) => std::fs::read_to_string(path).is_ok_and(|s| s.contains(MARK)),
        }
    }

    pub fn status(cli: &Path) -> Status {
        let Ok(dir) = dir() else { return Status::default() };
        let path = dir.join("zack");
        let installed = match script() {
            Some(s) => std::fs::read_to_string(&path).is_ok_and(|have| have == s),
            None => std::fs::read_link(&path).is_ok_and(|to| to == cli),
        };
        let search = std::env::var_os("PATH").unwrap_or_default();
        let on_path = std::env::split_paths(&search).any(|d| d == dir);
        let first = std::env::split_paths(&search).map(|d| d.join("zack")).find(|p| p.is_file());
        // Inside an AppImage its own program comes first; a terminal doesn't see that one.
        let other = first.filter(|p| *p != path && p != cli);
        let hint = (installed && !on_path).then(|| {
            "If your terminal doesn't find it, add this to your shell's profile: export PATH=\"$HOME/.local/bin:$PATH\"".into()
        });
        Status { supported: true, installed, path: Some(path), other, hint }
    }

    pub fn install(cli: &Path) -> Result<(), String> {
        let shown = cli.to_string_lossy();
        if shown.starts_with("/Volumes/") || shown.contains("/AppTranslocation/") {
            return Err("move zack to your Applications folder first, then start it from there".into());
        }
        let dir = dir()?;
        let path = dir.join("zack");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        if path.symlink_metadata().is_ok() {
            if !ours(&path) {
                return Err(format!("{} is another program; zack leaves it alone", path.display()));
            }
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        match script() {
            Some(s) => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::write(&path, s)
                    .and_then(|_| std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)))
            }
            None => std::os::unix::fs::symlink(cli, &path),
        }
        .map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remove(_cli: &Path) -> Result<(), String> {
        let path = dir()?.join("zack");
        if path.symlink_metadata().is_ok() && ours(&path) {
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
