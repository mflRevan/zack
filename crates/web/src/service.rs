//! Keep zack running on this machine: start `zack serve` at login, or in the background now.
//!
//! - Windows: a value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! - macOS: a launchd agent in `~/Library/LaunchAgents`
//! - Linux: a systemd user unit in `~/.config/systemd/user`
//!
//! The command carries `--home` when zack runs on a non-default profile (`ZACK_HOME`), so the
//! started server uses the same files.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

#[cfg(not(target_os = "macos"))]
const NAME: &str = "zack";
#[cfg(target_os = "macos")]
const LABEL: &str = "sh.zack.serve";

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatus {
    /// zack starts when you log in.
    pub installed: bool,
    /// How: `login item`, `launchd`, `systemd`.
    pub kind: &'static str,
    /// The registered command line, when installed.
    pub command: Option<String>,
    /// Where the background server writes its log.
    pub log: Option<String>,
}

/// The arguments of the server zack starts in the background.
fn serve_args(home: Option<&Path>) -> Vec<String> {
    let mut args = vec![];
    if let Some(h) = home {
        args.push("--home".into());
        args.push(h.display().to_string());
    }
    args.push("serve".into());
    args
}

/// The command that runs zack's command line, from wherever this is running: the desktop app
/// stands for the `zack` next to it, and an AppImage for itself (its files are only there while
/// it runs).
fn program() -> Result<Vec<String>, String> {
    if cfg!(target_os = "linux")
        && let Ok(image) = std::env::var("APPIMAGE")
        && !image.is_empty()
    {
        return Ok(vec![image, "--cli".into()]);
    }
    let exe = std::env::current_exe().map_err(|e| format!("can't find the zack executable: {e}"))?;
    Ok(vec![command_line(&exe).display().to_string()])
}

/// The app's program can't run commands: use the one that comes with it.
fn command_line(exe: &Path) -> PathBuf {
    if exe.file_stem().is_some_and(|s| s == "zack-app") {
        exe.with_file_name(if cfg!(windows) { "zack.exe" } else { "zack" })
    } else {
        exe.to_path_buf()
    }
}

#[cfg(not(target_os = "macos"))]
fn quote(s: &str) -> String {
    if s.contains(' ') || s.contains('"') { format!("\"{}\"", s.replace('"', "\\\"")) } else { s.to_string() }
}

/// Start `zack serve` (with `extra` arguments) detached from this terminal, logging to `log`.
/// A token goes through the environment: arguments are visible to other users. Returns its
/// process id.
pub fn spawn_detached(home: Option<&Path>, extra: &[String], token: Option<&str>, log: &Path) -> Result<u32, String> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::OpenOptions::new().create(true).append(true).open(log).map_err(|e| e.to_string())?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    let program = program()?;
    let mut cmd = Command::new(&program[0]);
    cmd.args(&program[1..]);
    if let Some(t) = token {
        cmd.env("ZACK_WEB_TOKEN", t);
    }
    cmd.args(serve_args(home)).args(extra).stdin(Stdio::null()).stdout(file).stderr(err);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW
        cmd.creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().map(|c| c.id()).map_err(|e| format!("couldn't start zack serve: {e}"))
}

#[cfg(windows)]
mod imp {
    use super::*;

    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

    fn reg(args: &[&str]) -> Result<String, String> {
        use std::os::windows::process::CommandExt;
        let out = Command::new("reg").args(args).creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }

    pub fn status() -> ServiceStatus {
        let command = reg(&["query", KEY, "/v", NAME]).ok().and_then(|out| {
            out.lines()
                .find(|l| l.trim_start().starts_with(NAME))
                .and_then(|l| l.split("REG_SZ").nth(1))
                .map(|c| c.trim().to_string())
        });
        ServiceStatus { installed: command.is_some(), kind: "login item", command, log: None }
    }

    pub fn install(home: Option<&Path>) -> Result<(), String> {
        // `zack serve --detach` starts the server without a console window and returns.
        let mut parts: Vec<String> = program()?.iter().map(|p| quote(p)).collect();
        parts.extend(serve_args(home).iter().map(|a| quote(a)));
        parts.push("--detach".into());
        reg(&["add", KEY, "/v", NAME, "/t", "REG_SZ", "/d", &parts.join(" "), "/f"]).map(|_| ())
    }

    /// Start the registered command now.
    pub fn resume() -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        let Some(command) = status().command else { return Ok(()) };
        // `start` runs it on its own, so it outlives this process.
        let mut cmd = Command::new("cmd");
        cmd.raw_arg(format!("/C start \"\" /B {command}")).creation_flags(0x0800_0000);
        cmd.status().map(|_| ()).map_err(|e| e.to_string())
    }

    pub fn uninstall() -> Result<(), String> {
        if !status().installed {
            return Ok(());
        }
        reg(&["delete", KEY, "/v", NAME, "/f"]).map(|_| ())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;

    fn plist() -> Result<PathBuf, String> {
        let home = std::env::var_os("HOME").ok_or("HOME isn't set")?;
        Ok(PathBuf::from(home).join("Library/LaunchAgents").join(format!("{LABEL}.plist")))
    }

    fn xml(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    pub fn status() -> ServiceStatus {
        let path = plist().ok();
        let installed = path.as_ref().is_some_and(|p| p.exists());
        ServiceStatus {
            installed,
            kind: "launchd",
            command: installed.then(|| path.unwrap().display().to_string()),
            log: Some("~/Library/Logs/zack.log".into()),
        }
    }

    pub fn install(home: Option<&Path>) -> Result<(), String> {
        let path = plist()?;
        let mut args = program()?;
        args.extend(serve_args(home));
        let args: String = args.iter().map(|a| format!("<string>{}</string>", xml(a))).collect();
        let log = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Logs/zack.log");
        let body = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>{LABEL}</string>
<key>ProgramArguments</key><array>{args}</array>
<key>RunAtLoad</key><true/>
<key>StandardOutPath</key><string>{log}</string>
<key>StandardErrorPath</key><string>{log}</string>
</dict></plist>
"#,
            log = xml(&log.display().to_string())
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, body).map_err(|e| e.to_string())?;
        let _ = Command::new("launchctl").args(["load", "-w"]).arg(&path).status();
        Ok(())
    }

    /// Start the registered command now.
    pub fn resume() -> Result<(), String> {
        if status().installed {
            Command::new("launchctl").args(["start", LABEL]).status().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn uninstall() -> Result<(), String> {
        let path = plist()?;
        if path.exists() {
            let _ = Command::new("launchctl").args(["unload", "-w"]).arg(&path).status();
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::*;

    fn unit() -> Result<PathBuf, String> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or("HOME isn't set")?;
        Ok(base.join("systemd/user").join(format!("{NAME}.service")))
    }

    pub fn status() -> ServiceStatus {
        let path = unit().ok();
        let installed = path.as_ref().is_some_and(|p| p.exists());
        ServiceStatus {
            installed,
            kind: "systemd",
            command: installed.then(|| path.unwrap().display().to_string()),
            log: Some("journalctl --user -u zack".into()),
        }
    }

    pub fn install(home: Option<&Path>) -> Result<(), String> {
        let path = unit()?;
        let mut cmd: Vec<String> = program()?.iter().map(|p| quote(p)).collect();
        cmd.extend(serve_args(home).iter().map(|a| quote(a)));
        let body = format!(
            "[Unit]\nDescription=zack mail (web UI and API)\nAfter=network-online.target\n\n[Service]\nExecStart={}\nRestart=on-failure\n\n[Install]\nWantedBy=default.target\n",
            cmd.join(" ")
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, body).map_err(|e| e.to_string())?;
        let ok = Command::new("systemctl").args(["--user", "enable", "--now", "zack.service"]).status();
        match ok {
            Ok(s) if s.success() => Ok(()),
            _ => Err(format!("wrote {}, but `systemctl --user enable --now zack.service` failed", path.display())),
        }
    }

    /// Start the registered command now.
    pub fn resume() -> Result<(), String> {
        if status().installed {
            Command::new("systemctl").args(["--user", "start", "zack.service"]).status().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn uninstall() -> Result<(), String> {
        let path = unit()?;
        if path.exists() {
            let _ = Command::new("systemctl").args(["--user", "disable", "--now", "zack.service"]).status();
            std::fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

pub use imp::{install, resume, status, uninstall};

/// Whether the registered command starts this executable.
pub fn is_this_copy() -> bool {
    let Some(command) = status().command else { return false };
    let Ok(program) = program() else { return false };
    // Windows shows the command itself, the others the file that holds it.
    let text = if cfg!(windows) { command } else { std::fs::read_to_string(&command).unwrap_or_default() };
    text.contains(&program[0])
}

/// The profile directory to pass on, when zack runs on a non-default one.
pub fn current_home() -> Option<PathBuf> {
    std::env::var_os("ZACK_HOME").map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::command_line;
    use std::path::Path;

    #[test]
    fn the_app_hands_over_to_its_command_line() {
        let name = |p: &str| command_line(Path::new(p)).file_name().unwrap().to_string_lossy().into_owned();
        let cli = if cfg!(windows) { "zack.exe" } else { "zack" };
        assert_eq!(name("/opt/zack/zack-app"), cli, "or starting at login would open a window");
        assert_eq!(name("/usr/bin/zack"), "zack");
    }
}
