//! Fast path: when `zack serve` runs for this profile, machine-output CLI calls run inside it
//! instead of in a fresh process. The server has the config, database and logged-in mail
//! sessions open already, so a call costs a loopback HTTP request instead of process start,
//! database open and a login per account.
//!
//! `zack serve` writes `serve.json` (its local port) next to the config; the CLI posts the
//! command line to `/api/cli` with the profile's token. When nothing answers, the CLI runs the
//! command itself, so this never changes behaviour. `ZACK_DIRECT=1` turns it off.

use std::io::{IsTerminal, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use clap::Parser;
use serde::{Deserialize, Serialize};
use zack_core::{Error, Result};
use zack_engine::{Actor, Engine};

use crate::args::{Cli, Cmd, DraftCmd};
use crate::output::{Format, Out};

tokio::task_local! {
    /// Standard input of a forwarded call (read by the client and sent along).
    static CALL_STDIN: Option<String>;
}

/// Standard input read for a server that then wasn't there: the call runs here instead and
/// must still see it.
static READ_AHEAD: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// All of standard input: the forwarded call's, or this process's.
pub fn stdin_all() -> Result<String> {
    if let Some(s) = READ_AHEAD.get() {
        return Ok(s.clone());
    }
    if let Ok(s) = CALL_STDIN.try_with(Clone::clone) {
        return Ok(s.unwrap_or_default());
    }
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).map_err(|e| Error::other(e.to_string()))?;
    Ok(s)
}

#[derive(Serialize, Deserialize)]
pub struct CliRequest {
    /// The arguments after the program name.
    pub args: Vec<String>,
    pub stdin: Option<String>,
    pub agent: bool,
    pub format: String,
    pub title: String,
    /// The run it belongs to (from `--changeset` or `ZACK_CHANGESET`).
    #[serde(default)]
    pub changeset: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct CliResponse {
    pub code: i32,
    pub stdout: String,
}

/// What `zack serve` writes so CLI calls find it.
#[derive(Serialize, Deserialize)]
pub struct Running {
    pub port: u16,
    pub pid: u32,
}

/// The local port of the `zack serve` running on this profile, if one is registered.
pub fn running_port(paths: &zack_engine::Paths) -> Option<u16> {
    let r: Running = serde_json::from_slice(&std::fs::read(runtime_file(paths)).ok()?).ok()?;
    Some(r.port)
}

fn runtime_file(paths: &zack_engine::Paths) -> std::path::PathBuf {
    paths.config.with_file_name("serve.json")
}

/// Record that `zack serve` listens on `port` (removed again by [`Registration`]'s drop).
pub fn register(engine: &Engine, port: u16) -> Registration {
    let path = runtime_file(engine.paths());
    let running = Running { port, pid: std::process::id() };
    if let Ok(json) = serde_json::to_string(&running) {
        let _ = std::fs::write(&path, json);
    }
    Registration(path)
}

pub struct Registration(std::path::PathBuf);

impl Drop for Registration {
    fn drop(&mut self) {
        // Unless another server took over the profile since.
        let mine = std::fs::read(&self.0)
            .ok()
            .and_then(|b| serde_json::from_slice::<Running>(&b).ok())
            .is_some_and(|r| r.pid == std::process::id());
        if mine {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

/// Commands that read and act on mail; setup, servers and anything interactive or streaming
/// run in-process.
fn forwardable(cmd: &Cmd) -> bool {
    match cmd {
        Cmd::Draft(d) => !matches!(d, DraftCmd::New(c) if !c.attach.is_empty()),
        Cmd::Send(c) => c.attach.is_empty(),
        Cmd::Read { raw, .. } => !raw,
        // Saving writes relative to the caller's directory, so it runs in the caller.
        Cmd::Attachment(a) => matches!(a, crate::args::AttachmentCmd::Text { .. }),
        Cmd::Brief { .. }
        | Cmd::List(_)
        | Cmd::Search { .. }
        | Cmd::Count { .. }
        | Cmd::Changes { .. }
        | Cmd::Thread { .. }
        | Cmd::Tag { .. }
        | Cmd::Tags { .. }
        | Cmd::Note { .. }
        | Cmd::Snooze { .. }
        | Cmd::Remind { .. }
        | Cmd::Followups { .. }
        | Cmd::Done { .. }
        | Cmd::Changeset { .. }
        | Cmd::Batch { .. }
        | Cmd::Activity { .. }
        | Cmd::Senders { .. }
        | Cmd::Flag { .. }
        | Cmd::Move { .. }
        | Cmd::Folders { .. }
        | Cmd::Sync { .. }
        | Cmd::View(_) => true,
        _ => false,
    }
}

/// Run the call in a running `zack serve`, if there is one. Returns the exit code, or None to
/// run it here.
pub fn try_forward(cli: &Cli, format: Format, title: &str) -> Option<i32> {
    if format == Format::Text || !forwardable(&cli.cmd) || std::env::var_os("ZACK_DIRECT").is_some_and(|v| v != "0") {
        return None;
    }
    let paths = zack_engine::Paths::resolve().ok()?;
    let port = running_port(&paths)?;
    // Is anyone there? (A killed server leaves its file behind.) Asked before anything is read
    // or sent: from the moment the request is out, the command may have run.
    let addr = std::net::SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, port));
    drop(std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(300)).ok()?);
    let token = std::fs::read_to_string(paths.config.with_file_name("web-token")).ok()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let wants_stdin = matches!(cli.cmd, Cmd::Batch { .. }) || args.iter().any(|a| a == "-");
    let stdin = if wants_stdin && !std::io::stdin().is_terminal() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).ok()?;
        let _ = READ_AHEAD.set(s.clone());
        Some(s)
    } else {
        None
    };
    let req = CliRequest {
        args,
        stdin,
        agent: crate::agentic::actor() == Actor::Agent,
        format: format!("{format:?}").to_lowercase(),
        title: title.to_string(),
        changeset: cli.changeset.clone(),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_millis(300)))
        .timeout_global(Some(Duration::from_secs(3600)))
        .http_status_as_error(false)
        .build()
        .into();
    let sent = agent.post(&format!("http://127.0.0.1:{port}/api/cli")).header("x-zack", token.trim()).send_json(&req);
    // Running it here now could do it twice, so say so instead.
    let lost = |e: String| {
        let out = Out::new(format, None);
        out.error(&Error::network(format!("zack serve stopped answering ({e}); the command may have run")));
        Some(4)
    };
    let mut res = match sent {
        Ok(r) => r,
        Err(e) => return lost(e.to_string()),
    };
    if !res.status().is_success() {
        // An older server without /api/cli, or a different profile: run here.
        return None;
    }
    let body: CliResponse = match res.body_mut().with_config().limit(256 * 1024 * 1024).read_json() {
        Ok(b) => b,
        Err(e) => return lost(e.to_string()),
    };
    let mut out = std::io::stdout();
    let _ = out.write_all(body.stdout.as_bytes());
    let _ = out.flush();
    Some(body.code)
}

/// A buffer the server's output goes to.
#[derive(Clone, Default)]
struct Buffer(Arc<Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Server side: run a forwarded call against the server's engine.
pub async fn handle(engine: Arc<Engine>, req: CliRequest) -> CliResponse {
    let mut argv = vec!["zack".to_string()];
    argv.extend(req.args);
    let cli = match Cli::try_parse_from(&argv) {
        Ok(c) => c,
        Err(e) => {
            return CliResponse {
                code: 2,
                stdout: format!("{}\n", serde_json::json!({ "error": { "kind": "config", "message": e.to_string() } })),
            };
        }
    };
    let format = match req.format.as_str() {
        "jsonl" => Format::Jsonl,
        "tsv" => Format::Tsv,
        "ids" => Format::Ids,
        _ => Format::Json,
    };
    let buf = Buffer::default();
    let fields = match crate::fields(&cli.fields) {
        Ok(f) => f,
        Err(e) => {
            let out = Out::with_sink(format, None, Box::new(buf.clone()));
            out.error(&e);
            return CliResponse { code: crate::output::exit_code(&e), stdout: buf.text() };
        }
    };
    let out = Out::with_sink(format, fields, Box::new(buf.clone()));
    let actor = if req.agent { Actor::Agent } else { Actor::Human };
    let run = engine.in_changeset(&req.title, req.changeset.as_deref(), crate::dispatch(cli.cmd, &engine, &out));
    let res = CALL_STDIN.scope(req.stdin, crate::agentic::CALL_ACTOR.scope(actor, run)).await;
    let code = match res {
        Ok(()) => 0,
        Err(e) => {
            out.error(&e);
            crate::output::exit_code(&e)
        }
    };
    CliResponse { code, stdout: buf.text() }
}

impl Buffer {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(|p| p.into_inner())).into_owned()
    }
}
