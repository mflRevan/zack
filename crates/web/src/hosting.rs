//! Where `zack serve` listens, and how each way in is trusted.
//!
//! One listener per trust channel, so trust never depends on headers a proxy may forward:
//! - **Local** `127.0.0.1:port`: this machine. Loopback Host check + the `x-zack` header.
//! - **Tailscale** `127.0.0.1:port+1`: the target of `tailscale serve` only. Serve strips any
//!   `Tailscale-User-Login` a client sends and sets its own, so it identifies the tailnet user;
//!   allowed logins (default: this device's owner) need no token.
//! - **Remote** `127.0.0.1:port+2` (for a reverse proxy) or `0.0.0.0:port+2` (LAN): every
//!   request needs the token.
//!
//! The listeners follow the config at runtime (`Hosting::apply`), so turning a way in on or off
//! needs no restart. Existing `tailscale serve` mappings of other apps are never touched.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use axum::Router;
use serde::Serialize;
use zack_core::config::ServerConfig;
use zack_engine::Engine;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    Local,
    Tailscale,
    Remote,
}

/// Settings for this run that are not saved (command-line flags).
#[derive(Debug, Clone, Default)]
pub struct Overrides {
    pub port: Option<u16>,
    pub lan: bool,
}

struct Running {
    addr: SocketAddr,
    stop: tokio::sync::watch::Sender<bool>,
    task: tokio::task::JoinHandle<()>,
}

impl Running {
    /// Close the listener. Event streams end with it (they'd keep it open forever); requests
    /// in progress get a moment to finish.
    async fn close(self) {
        let _ = self.stop.send(true);
        let mut task = self.task;
        if tokio::time::timeout(Duration::from_secs(3), &mut task).await.is_err() {
            task.abort();
        }
    }
}

/// Turns true when the listener a request came in on is closing.
#[derive(Clone)]
pub(crate) struct Closing(tokio::sync::watch::Receiver<bool>);

impl Closing {
    pub async fn wait(mut self) {
        let _ = self.0.wait_for(|closing| *closing).await;
    }
}

pub struct Hosting {
    engine: Arc<Engine>,
    app: Router,
    overrides: Overrides,
    running: tokio::sync::Mutex<HashMap<Channel, Running>>,
    /// The tailnet login of this device's owner, when Tailscale is on.
    owner: RwLock<Option<String>>,
    /// This device's name on the tailnet, when Tailscale is on.
    device: RwLock<Option<String>>,
    /// What went wrong the last time the config was applied.
    problems: RwLock<Vec<String>>,
}

impl Hosting {
    pub(crate) fn new(engine: Arc<Engine>, app: Router, overrides: Overrides) -> Self {
        Self {
            engine,
            app,
            overrides,
            running: Default::default(),
            owner: RwLock::new(None),
            device: RwLock::new(None),
            problems: RwLock::new(vec![]),
        }
    }

    /// The saved config with this run's overrides.
    pub fn config(&self) -> ServerConfig {
        let mut c = self.engine.server_config();
        if let Some(p) = self.overrides.port {
            c.port = p;
        }
        c.lan |= self.overrides.lan;
        c
    }

    /// Tailnet logins let in without a token.
    pub fn tailscale_allowed(&self, login: &str) -> bool {
        let c = self.engine.server_config();
        if c.tailscale_users.is_empty() {
            self.owner.read().unwrap().as_deref().is_some_and(|o| o.eq_ignore_ascii_case(login))
        } else {
            c.tailscale_users.iter().any(|u| u.eq_ignore_ascii_case(login))
        }
    }

    /// Whether a Host header is this device's tailnet name. `tailscale serve` passes on the name
    /// the browser asked for; anything else is a page on this machine using a name of its own
    /// to reach the port directly (DNS rebinding), whose identity header means nothing.
    pub fn is_tailnet_host(&self, host: &str) -> bool {
        let name = host.rsplit_once(':').map_or(host, |(h, _)| h);
        self.device.read().unwrap().as_deref().is_some_and(|d| d.eq_ignore_ascii_case(name))
    }

    /// Start, stop or move listeners and the Tailscale mapping to match the config. The local
    /// listener failing to bind is an error; anything else is reported in `status().problems`.
    pub async fn apply(&self) -> std::io::Result<()> {
        let mut problems = self.listen().await?;
        // Tailscale: keep `https://<device>:<port>` pointed at our listener, or remove it.
        let cfg = self.config();
        let ts = tokio::task::spawn_blocking(move || tailscale_sync(&cfg)).await.unwrap_or_else(|e| Err(e.to_string()));
        match ts {
            Ok(info) => {
                *self.owner.write().unwrap() = info.owner;
                *self.device.write().unwrap() = info.dns_name;
            }
            Err(e) => problems.push(e),
        }
        *self.problems.write().unwrap() = problems;
        Ok(())
    }

    /// The listeners' part of `apply`. Returns what went wrong with optional ones.
    pub(crate) async fn listen(&self) -> std::io::Result<Vec<String>> {
        let cfg = self.config();
        let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
        let mut wanted = vec![(Channel::Local, SocketAddr::new(loopback, cfg.port))];
        if cfg.tailscale {
            wanted.push((Channel::Tailscale, SocketAddr::new(loopback, cfg.tailscale_port())));
        }
        if cfg.lan || cfg.proxy_url.is_some() {
            let ip = if cfg.lan { IpAddr::V4(Ipv4Addr::UNSPECIFIED) } else { loopback };
            wanted.push((Channel::Remote, SocketAddr::new(ip, cfg.remote_port())));
        }

        let mut problems = vec![];
        let mut running = self.running.lock().await;
        let stale: Vec<Channel> = running
            .iter()
            .filter(|(ch, r)| !wanted.iter().any(|(w, a)| w == *ch && *a == r.addr))
            .map(|(ch, _)| *ch)
            .collect();
        for ch in stale {
            if let Some(r) = running.remove(&ch) {
                r.close().await;
            }
        }
        for (ch, addr) in wanted {
            if running.contains_key(&ch) {
                continue;
            }
            match tokio::net::TcpListener::bind(addr).await {
                Ok(listener) => {
                    let (stop, rx) = tokio::sync::watch::channel(false);
                    let closing = Closing(rx);
                    let app = self.app.clone().layer(axum::Extension(ch)).layer(axum::Extension(closing.clone()));
                    let task = tokio::spawn(async move {
                        let svc = app.into_make_service_with_connect_info::<SocketAddr>();
                        let res = axum::serve(listener, svc).with_graceful_shutdown(closing.wait()).await;
                        if let Err(e) = res {
                            tracing::warn!(?ch, "listener stopped: {e}");
                        }
                    });
                    running.insert(ch, Running { addr, stop, task });
                }
                Err(e) if ch == Channel::Local => {
                    return Err(std::io::Error::new(e.kind(), format!("{addr}: {e} (is zack serve already running?)")));
                }
                Err(e) => problems.push(format!("couldn't listen on {addr}: {e}")),
            }
        }
        Ok(problems)
    }

    /// Stop every listener (Tailscale's mapping stays, so it works again after a restart).
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        futures::future::join_all(running.drain().map(|(_, r)| r.close())).await;
    }

    pub async fn status(&self) -> Status {
        let cfg = self.config();
        let listeners: Vec<Listener> = {
            let running = self.running.lock().await;
            running.iter().map(|(ch, r)| Listener { channel: *ch, addr: r.addr.to_string() }).collect()
        };
        let problems = self.problems.read().unwrap().clone();
        tokio::task::spawn_blocking(move || describe(&cfg, listeners, problems))
            .await
            .unwrap_or_else(|e| panic!("status: {e}"))
    }
}

/// The remote access picture for `cfg` (asks the tailscale CLI, so it blocks briefly).
/// `listeners` are the running ones; empty when zack serve isn't running.
pub fn describe(cfg: &ServerConfig, mut listeners: Vec<Listener>, problems: Vec<String>) -> Status {
    listeners.sort_by_key(|x| x.addr.clone());
    let token_port = cfg.remote_port();
    let info = tailscale_info();
    let tailscale_url = info.dns_name.as_ref().map(|d| match cfg.tailscale_https_port {
        443 => format!("https://{d}/"),
        p => format!("https://{d}:{p}/"),
    });
    let serving =
        cfg.tailscale && serve_target(cfg.tailscale_https_port).is_some_and(|t| ours(&t, cfg.tailscale_port()));
    Status {
        port: cfg.port,
        running: !listeners.is_empty(),
        local_url: format!("http://localhost:{}/", cfg.port),
        tailscale: TailscaleStatus {
            enabled: cfg.tailscale,
            installed: info.installed,
            running: info.running,
            device: info.dns_name.clone(),
            owner: info.owner.clone(),
            https_port: cfg.tailscale_https_port,
            url: if cfg.tailscale { tailscale_url } else { None },
            serving,
            users: cfg.tailscale_users.clone(),
        },
        lan: LanStatus {
            enabled: cfg.lan,
            urls: if cfg.lan {
                lan_addresses().into_iter().map(|ip| format!("http://{ip}:{token_port}/")).collect()
            } else {
                vec![]
            },
        },
        proxy: ProxyStatus { url: cfg.proxy_url.clone(), upstream: format!("http://127.0.0.1:{token_port}") },
        listeners,
        problems,
    }
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Status {
    pub port: u16,
    /// zack serve is running (listeners below).
    pub running: bool,
    pub local_url: String,
    pub tailscale: TailscaleStatus,
    pub lan: LanStatus,
    pub proxy: ProxyStatus,
    pub listeners: Vec<Listener>,
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct TailscaleStatus {
    pub enabled: bool,
    pub installed: bool,
    pub running: bool,
    /// This device's tailnet name, e.g. `laptop.tail1234.ts.net`.
    pub device: Option<String>,
    pub owner: Option<String>,
    pub https_port: u16,
    pub url: Option<String>,
    /// Tailscale currently forwards the URL to zack.
    pub serving: bool,
    pub users: Vec<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct LanStatus {
    pub enabled: bool,
    pub urls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ProxyStatus {
    pub url: Option<String>,
    /// Where the proxy should forward to.
    pub upstream: String,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Listener {
    pub channel: Channel,
    pub addr: String,
}

// ------------------------------------------------------------------ tailscale

#[derive(Debug, Clone, Default)]
pub struct TailscaleInfo {
    pub installed: bool,
    pub running: bool,
    pub dns_name: Option<String>,
    pub owner: Option<String>,
}

fn tailscale_bin() -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["tailscale.exe", r"C:\Program Files\Tailscale\tailscale.exe"]
    } else if cfg!(target_os = "macos") {
        &["tailscale", "/Applications/Tailscale.app/Contents/MacOS/Tailscale", "/usr/local/bin/tailscale"]
    } else {
        &["tailscale", "/usr/bin/tailscale", "/usr/local/bin/tailscale"]
    };
    for c in candidates {
        let p = PathBuf::from(c);
        if p.is_absolute() {
            if p.exists() {
                return Some(p);
            }
        } else if let Some(paths) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&paths) {
                let full = dir.join(c);
                if full.is_file() {
                    return Some(full);
                }
            }
        }
    }
    None
}

/// Run the tailscale CLI, giving up after `limit` (`tailscale serve` waits forever when HTTPS
/// is not enabled on the tailnet, after printing the page that enables it).
fn tailscale(args: &[&str], limit: Duration) -> Result<String, String> {
    let bin = tailscale_bin().ok_or("Tailscale isn't installed (https://tailscale.com/download)")?;
    let mut cmd = Command::new(bin);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| format!("tailscale: {e}"))?;
    let read = |r: Option<std::process::ChildStdout>| {
        std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut r) = r {
                let _ = std::io::Read::read_to_string(&mut r, &mut s);
            }
            s
        })
    };
    let out = read(child.stdout.take());
    let err = {
        let e = child.stderr.take();
        std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut r) = e {
                let _ = std::io::Read::read_to_string(&mut r, &mut s);
            }
            s
        })
    };
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if started.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    match status {
        Some(s) if s.success() => Ok(out),
        Some(_) => Err(format!("tailscale {}: {}", args.join(" "), first_lines(&err, &out))),
        None => Err(format!("tailscale {} didn't finish: {}", args.join(" "), first_lines(&err, &out))),
    }
}

fn first_lines(a: &str, b: &str) -> String {
    let text = if a.trim().is_empty() { b } else { a };
    text.lines().map(str::trim).filter(|l| !l.is_empty()).take(4).collect::<Vec<_>>().join(" ")
}

pub fn tailscale_info() -> TailscaleInfo {
    let Some(_) = tailscale_bin() else { return TailscaleInfo::default() };
    let mut info = TailscaleInfo { installed: true, ..Default::default() };
    let Ok(out) = tailscale(&["status", "--json"], Duration::from_secs(5)) else { return info };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&out) else { return info };
    info.running = v["BackendState"] == "Running";
    info.dns_name =
        v["Self"]["DNSName"].as_str().map(|s| s.trim_end_matches('.').to_string()).filter(|s| !s.is_empty());
    let uid = v["Self"]["UserID"].as_u64().map(|u| u.to_string()).unwrap_or_default();
    info.owner = v["User"][uid.as_str()]["LoginName"].as_str().map(str::to_string);
    info
}

/// What `https://<device>:<port>/` is forwarded to now, if anything.
fn serve_target(https_port: u16) -> Option<String> {
    let out = tailscale(&["serve", "status", "--json"], Duration::from_secs(5)).ok()?;
    let v: serde_json::Value = serde_json::from_str(&out).ok()?;
    let suffix = format!(":{https_port}");
    v["Web"].as_object()?.iter().find(|(host, _)| host.ends_with(&suffix)).and_then(|(_, h)| {
        let handlers = h["Handlers"].as_object()?;
        handlers.get("/").or_else(|| handlers.values().next())?["Proxy"].as_str().map(str::to_string)
    })
}

/// Ports `tailscale serve` uses on this device.
fn serve_ports() -> Vec<u16> {
    let Ok(out) = tailscale(&["serve", "status", "--json"], Duration::from_secs(5)) else { return vec![] };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&out) else { return vec![] };
    v["TCP"].as_object().map(|m| m.keys().filter_map(|k| k.parse().ok()).collect()).unwrap_or_default()
}

/// A free HTTPS port for zack on the tailnet name: 443 when it is free, else the first free
/// of a few common alternatives. Other apps' mappings are never replaced.
pub fn pick_tailscale_port(preferred: u16) -> u16 {
    let used = serve_ports();
    [preferred, 443, 7443, 8443, 9443, 10443, 11443].into_iter().find(|p| !used.contains(p)).unwrap_or(preferred)
}

fn ours(target: &str, port: u16) -> bool {
    target.ends_with(&format!(":{port}")) && (target.contains("127.0.0.1") || target.contains("localhost"))
}

/// Point the tailnet URL at zack (or take zack's mapping away). Returns this device's name and
/// owner when it is on. Never replaces a mapping that belongs to another app.
pub fn tailscale_sync(cfg: &ServerConfig) -> Result<TailscaleInfo, String> {
    if !cfg.tailscale {
        // Only remove the mapping when it is ours.
        if tailscale_bin().is_some()
            && let Some(t) = serve_target(cfg.tailscale_https_port)
            && ours(&t, cfg.tailscale_port())
        {
            tailscale(&["serve", &format!("--https={}", cfg.tailscale_https_port), "off"], Duration::from_secs(10))?;
        }
        return Ok(TailscaleInfo::default());
    }
    let info = tailscale_info();
    if !info.installed {
        return Err("Tailscale isn't installed (https://tailscale.com/download)".into());
    }
    if !info.running {
        return Err("Tailscale isn't connected; start it and sign in, then try again".into());
    }
    let target = format!("http://127.0.0.1:{}", cfg.tailscale_port());
    match serve_target(cfg.tailscale_https_port) {
        Some(t) if ours(&t, cfg.tailscale_port()) => {}
        Some(t) => {
            return Err(format!(
                "port {} on your tailnet name already serves {t}; choose another port for zack",
                cfg.tailscale_https_port
            ));
        }
        None => {
            tailscale(
                &["serve", "--bg", &format!("--https={}", cfg.tailscale_https_port), &target],
                Duration::from_secs(20),
            )
            .map_err(|e| {
                if cfg!(target_os = "linux") && e.contains("denied") {
                    format!("{e}. Allow your user once with: sudo tailscale set --operator=$USER")
                } else {
                    e
                }
            })?;
        }
    }
    Ok(info)
}

/// This machine's address on the local network (the one it uses for the default route).
pub fn lan_addresses() -> Vec<IpAddr> {
    // Connecting a UDP socket sends nothing; it only picks the outgoing interface.
    let probe = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| s.connect("192.0.2.1:9").map(|_| s));
    probe.ok().and_then(|s| s.local_addr().ok()).map(|a| a.ip()).filter(|ip| !ip.is_loopback()).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::ours;

    #[test]
    fn only_our_mapping_counts_as_ours() {
        assert!(ours("http://127.0.0.1:7334", 7334));
        assert!(ours("http://localhost:7334", 7334));
        assert!(!ours("https+insecure://localhost:8765", 7334));
        assert!(!ours("http://10.0.0.2:7334", 7334));
    }
}
