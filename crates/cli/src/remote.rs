//! `zack serve`, `zack remote` and `zack service`: running the web UI and reaching it from
//! other devices. Settings are saved in config.toml; a running server is told to apply them.

use std::sync::Arc;
use std::time::Duration;

use zack_core::config::ServerConfig;
use zack_core::{Error, Result};
use zack_engine::Engine;
use zack_web::hosting::{self, Status};

use crate::args::{RemoteCmd, ServeArgs, ServiceCmd};
use crate::output::Out;

pub async fn serve(engine: Arc<Engine>, a: ServeArgs) -> Result<()> {
    let port = a.port.unwrap_or(engine.server_config().port);
    if a.detach {
        if running_status(port).is_some() {
            eprintln!("zack is already running: http://localhost:{port}/");
            return Ok(());
        }
        let log = engine.paths().db.with_file_name("zack.log");
        let mut extra = vec!["--sync-every".to_string(), a.sync_every.to_string()];
        if let Some(p) = a.port {
            extra.extend(["--port".into(), p.to_string()]);
        }
        if a.lan {
            extra.push("--lan".into());
        }
        let home = zack_web::service::current_home();
        let pid = zack_web::service::spawn_detached(home.as_deref(), &extra, a.token.as_deref(), &log)
            .map_err(Error::config)?;
        eprintln!("zack serve started in the background (pid {pid}), log: {}", log.display());
        eprintln!("zack web UI: http://localhost:{port}/");
        return Ok(());
    }
    let mut opts = server_options(engine.clone());
    opts.overrides = zack_web::Overrides { port: a.port, lan: a.lan };
    opts.token = a.token;
    opts.sync_every = Duration::from_secs(a.sync_every.max(15));
    let open = a.open;
    let mut registration = None;
    let reg_engine = engine.clone();
    let listening = |port| registration = Some(crate::forward::register(&reg_engine, port));
    zack_web::serve(engine, opts, stop_signal(), listening, |status, token| {
        eprintln!("zack web UI: {}", status.local_url);
        // Sign-in links carry the token: only on a terminal, never in a log file.
        print_remote(status, std::io::IsTerminal::is_terminal(&std::io::stderr()).then_some(token));
        for p in &status.problems {
            eprintln!("  ! {p}");
        }
        if open {
            crate::open_browser(&status.local_url);
        }
    })
    .await
    .map_err(|e| Error::network(e.to_string()))
}

/// A server for `engine` that also runs the CLI calls forwarded to it.
pub fn server_options(engine: Arc<Engine>) -> zack_web::ServeOptions {
    let cli: zack_web::CliHandler = Arc::new(move |req: serde_json::Value| {
        let engine = engine.clone();
        Box::pin(async move {
            let res = match serde_json::from_value::<crate::forward::CliRequest>(req) {
                Ok(req) => crate::forward::handle(engine, req).await,
                Err(e) => crate::forward::CliResponse {
                    code: 2,
                    stdout: format!(
                        "bad request: {e}
"
                    ),
                },
            };
            serde_json::to_value(res).unwrap_or_default()
        })
    });
    zack_web::ServeOptions {
        overrides: Default::default(),
        token: None,
        sync_every: Duration::from_secs(600),
        cli: Some(cli),
        updater: None,
    }
}

/// Ctrl+C, or being asked to stop (systemd, launchd, `kill`).
async fn stop_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

/// The port of the server running on this profile, else the configured one.
fn server_port(engine: &Engine, cfg: &ServerConfig) -> u16 {
    crate::forward::running_port(engine.paths()).unwrap_or(cfg.port)
}

/// The ways in besides this machine, with the token appended where one is needed.
fn print_remote(s: &Status, token: Option<&str>) {
    let with = |url: &str| match token {
        Some(t) => format!("{url}#token={t}"),
        None => url.to_string(),
    };
    if let Some(url) = &s.tailscale.url {
        let who = if s.tailscale.users.is_empty() {
            s.tailscale.owner.clone().unwrap_or_else(|| "this device's owner".into())
        } else {
            s.tailscale.users.join(", ")
        };
        eprintln!("  tailnet  {url}  ({who}; others with the token)");
    }
    for url in &s.lan.urls {
        eprintln!("  network  {}", with(url));
    }
    if let Some(url) = &s.proxy.url {
        eprintln!("  proxy    {}/  (forward to {})", url, s.proxy.upstream);
    }
}

/// The status of a zack serve on this machine, if one answers.
fn running_status(port: u16) -> Option<Status> {
    local_call("GET", port, "/api/hosting").ok()
}

/// Call the local server's API (this machine's listener needs no token).
fn local_call(method: &str, port: u16, path: &str) -> std::result::Result<Status, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .timeout_connect(Some(Duration::from_millis(800)))
        .http_status_as_error(false)
        .build()
        .into();
    let url = format!("http://127.0.0.1:{port}{path}");
    let res = match method {
        "POST" => agent.post(&url).header("x-zack", "cli").send_empty(),
        _ => agent.get(&url).header("x-zack", "cli").call(),
    };
    let mut res = res.map_err(|e| e.to_string())?;
    let body = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(body);
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

/// After a change: tell a running server, or apply what can be applied without one.
fn apply(engine: &Engine, cfg: &ServerConfig) -> Result<Status> {
    match local_call("POST", server_port(engine, cfg), "/api/hosting/reload") {
        Ok(s) => Ok(s),
        Err(e) if e.contains("Connection refused") || e.contains("connect") || e.contains("timed out") => {
            // Not running: set up Tailscale's side now; the listeners start with zack serve.
            let mut problems = vec![];
            if let Err(e) = hosting::tailscale_sync(cfg) {
                problems.push(e);
            }
            Ok(hosting::describe(cfg, vec![], problems))
        }
        Err(e) => Err(Error::config(e)),
    }
}

pub fn remote(engine: &Engine, cmd: RemoteCmd, out: &Out) -> Result<()> {
    let mut cfg = engine.server_config();
    let status = match cmd {
        RemoteCmd::Status => match running_status(server_port(engine, &cfg)) {
            Some(s) => s,
            None => hosting::describe(&cfg, vec![], vec![]),
        },
        RemoteCmd::Token { rotate } => {
            let token = if rotate { engine.rotate_web_token()? } else { engine.web_token()? };
            if rotate {
                let port = server_port(engine, &cfg);
                if running_status(port).is_some() {
                    local_call("POST", port, "/api/hosting/reload").map_err(|e| {
                        Error::network(format!(
                            "the new token is saved, but the running server still accepts the old one ({e}); restart zack serve"
                        ))
                    })?;
                }
            }
            return out.print(&serde_json::json!({ "token": token }), |v| {
                println!("{}", v["token"].as_str().unwrap_or_default());
                if rotate {
                    eprintln!("new token; remote browsers sign in again with it");
                }
            });
        }
        other => {
            match other {
                RemoteCmd::Tailscale { state, https_port } => {
                    let on = state == "on";
                    if let Some(p) = https_port {
                        cfg.tailscale_https_port = p;
                    } else if on && !cfg.tailscale {
                        cfg.tailscale_https_port = hosting::pick_tailscale_port(cfg.tailscale_https_port);
                    }
                    cfg.tailscale = on;
                }
                RemoteCmd::Allow { login } => {
                    if !cfg.tailscale_users.iter().any(|u| u.eq_ignore_ascii_case(&login)) {
                        cfg.tailscale_users.push(login);
                    }
                }
                RemoteCmd::Disallow { login } => cfg.tailscale_users.retain(|u| !u.eq_ignore_ascii_case(&login)),
                RemoteCmd::Lan { state } => cfg.lan = state == "on",
                RemoteCmd::Proxy { url } => {
                    cfg.proxy_url = (url != "off").then(|| url.trim_end_matches('/').to_string());
                }
                RemoteCmd::Status | RemoteCmd::Token { .. } => unreachable!(),
            }
            let old = engine.server_config();
            engine.set_server_config(cfg.clone())?;
            if old.tailscale && old.tailscale_https_port != cfg.tailscale_https_port {
                // Take zack's mapping off the port it leaves.
                let _ = hosting::tailscale_sync(&ServerConfig { tailscale: false, ..old });
            }
            apply(engine, &cfg)?
        }
    };
    let token = engine.web_token().ok();
    out.print(&status, |s| {
        println!("this computer  {}{}", s.local_url, if s.running { "" } else { "  (zack serve isn't running)" });
        let t = &s.tailscale;
        match (t.installed, t.enabled) {
            (false, _) => println!("tailscale      not installed"),
            (true, false) => println!("tailscale      off   (zack remote tailscale on)"),
            (true, true) => println!(
                "tailscale      {}{}",
                t.url.as_deref().unwrap_or("(not connected)"),
                if t.serving { "" } else { "  (not forwarding yet)" }
            ),
        }
        println!("network        {}", if s.lan.enabled { "on" } else { "off  (zack remote lan on)" });
        match &s.proxy.url {
            Some(u) => println!("proxy          {u}  -> {}", s.proxy.upstream),
            None => println!("proxy          off  (zack remote proxy https://mail.example.com)"),
        }
        print_remote(s, token.as_deref());
        for p in &s.problems {
            println!("! {p}");
        }
    })
}

pub fn service(engine: &Engine, cmd: ServiceCmd, out: &Out) -> Result<()> {
    use zack_web::service as svc;
    match cmd {
        ServiceCmd::Status => {}
        ServiceCmd::Install => {
            svc::install(svc::current_home().as_deref()).map_err(Error::config)?;
            // Start it now too, unless it already runs.
            let port = engine.server_config().port;
            if running_status(port).is_none() && !cfg!(target_os = "linux") && !cfg!(target_os = "macos") {
                let log = engine.paths().db.with_file_name("zack.log");
                svc::spawn_detached(svc::current_home().as_deref(), &[], None, &log).map_err(Error::config)?;
            }
        }
        ServiceCmd::Uninstall { mine } => {
            if !mine || svc::is_this_copy() {
                svc::uninstall().map_err(Error::config)?
            }
        }
    }
    out.print(&svc::status(), |s| {
        if s.installed {
            println!("zack starts when you log in ({})", s.kind);
            if let Some(c) = &s.command {
                println!("  {c}");
            }
        } else {
            println!("zack doesn't start at login (zack service install)");
        }
    })
}
