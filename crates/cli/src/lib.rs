//! `zack` command line. Human-readable on a terminal, JSON when piped or with `--json`,
//! so the same commands serve people and agents.
//!
//! A library so the desktop app can run the same server (see [`server_options`]).

mod agentic;
mod args;
mod batch;
mod forward;
mod output;
mod remote;
mod setup;

use std::io::IsTerminal;
use std::sync::Arc;

use args::{AccountCmd, Cli, Cmd, ComposeArgs, DraftCmd, Filter};
use clap::Parser;
use output::Out;
use zack_core::config::{AgentPolicy, Backend};
use zack_core::model::{Compose, Flags};
use zack_core::source::SyncOptions;
use zack_core::{Error, Result};
use zack_engine::{Actor, Engine, Permission, Query};

/// Stack for the thread that runs zack: debug builds keep large async state machines on it.
pub const STACK: usize = 64 * 1024 * 1024;

pub use forward::{Registration, register, running_port};
pub use remote::server_options;

/// The command line. Returns the exit code.
pub fn run_cli() -> i32 {
    let cli = Cli::parse();
    if cli.as_agent || std::env::var("ZACK_ACTOR").is_ok_and(|v| v.eq_ignore_ascii_case("agent")) {
        let _ = agentic::ACTOR.set(Actor::Agent);
    }
    if let Some(home) = &cli.home {
        // SAFETY: nothing else runs yet (no runtime, no threads); everything below reads it.
        unsafe { std::env::set_var("ZACK_HOME", home) };
    }
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_env("ZACK_LOG").unwrap_or_else(|_| "warn".into()))
        .with_writer(std::io::stderr)
        .init();
    let format = match cli.format {
        Some(f) => f,
        None if cli.json || !std::io::stdout().is_terminal() => output::Format::Json,
        None => output::Format::Text,
    };
    let out = Out::new(format, None);
    let fields = match fields(&cli.fields) {
        Ok(f) => f,
        Err(e) => {
            out.error(&e);
            return output::exit_code(&e);
        }
    };
    let out = Out::new(format, fields);
    let ctx = Ctx { changeset: cli.changeset.clone(), title: command_line() };
    if let Some(code) = forward::try_forward(&cli, format, &ctx.title) {
        return code;
    }
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
    match rt.block_on(Box::pin(run(cli.cmd, &out, &ctx))) {
        Ok(()) => 0,
        Err(e) => {
            out.error(&e);
            output::exit_code(&e)
        }
    }
}

/// Per-call context: how agent actions of this call are grouped.
pub(crate) struct Ctx {
    pub changeset: Option<String>,
    pub title: String,
}

/// `--fields`: None for the lean default, Some(empty) for everything.
pub(crate) fn fields(list: &[String]) -> Result<Option<Vec<String>>> {
    let list: Vec<String> = list.iter().map(|f| f.trim().to_ascii_lowercase()).filter(|f| !f.is_empty()).collect();
    if list.is_empty() {
        return Ok(None);
    }
    if list.iter().any(|f| f == "all") {
        return Ok(Some(vec![]));
    }
    if let Some(bad) = list.iter().find(|f| !output::FIELDS.contains(&f.as_str())) {
        return Err(Error::config(format!("unknown field {bad:?}; fields: {}", output::FIELDS.join(","))));
    }
    Ok(Some(list))
}

/// This call as the user would type it (a changeset's title).
fn command_line() -> String {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quoted: Vec<String> = args
        .iter()
        .filter(|a| !matches!(a.as_str(), "--as-agent" | "--json"))
        .map(|a| if a.contains(' ') || a.is_empty() { format!("'{a}'") } else { a.clone() })
        .collect();
    format!("zack {}", quoted.join(" "))
}

async fn run(cmd: Cmd, out: &Out, ctx: &Ctx) -> Result<()> {
    match &cmd {
        Cmd::Providers { email } => {
            let list: Vec<_> = match email {
                Some(e) => zack_core::providers::detect(e).into_iter().collect(),
                None => zack_core::providers::PROVIDERS.iter().collect(),
            };
            return out.print(&list, |l| {
                if l.is_empty() {
                    println!("unknown domain: ask who hosts the mailbox, or use --imap/--smtp (see `zack providers`)");
                }
                for p in l {
                    println!("{:<10} {:<28} {:?}, {:?}", p.id, p.name, p.support, p.auth);
                    for (i, s) in p.steps.iter().enumerate() {
                        println!("           {}. {s}", i + 1);
                    }
                }
            });
        }
        Cmd::Skill { install } => return skill(*install, out),
        Cmd::Guide => {
            print!("{GUIDE}");
            return Ok(());
        }
        _ => {}
    }
    if let Cmd::Paths = cmd {
        return out.print(&zack_engine::Paths::resolve()?, |p| {
            println!("config  {}\ndb      {}", p.config.display(), p.db.display())
        });
    }
    // Nothing about mail: must work, and change nothing, whatever state the mailbox is in.
    match cmd {
        Cmd::Service(c) => {
            if agentic::actor() == Actor::Agent && !matches!(c, args::ServiceCmd::Status) {
                return Err(Error::denied("settings are the user's to change"));
            }
            return remote::service(&zack_engine::Paths::resolve()?, c, out);
        }
        Cmd::BeforeUninstall => {
            if zack_web::service::is_this_copy() {
                zack_web::service::uninstall().map_err(Error::config)?;
            }
            if zack_web::command::status().installed {
                zack_web::command::remove().map_err(Error::config)?;
            }
            return out.ok();
        }
        _ => {}
    }
    let engine = Arc::new(Engine::open_default()?);
    let res = engine.in_changeset(&ctx.title, ctx.changeset.as_deref(), dispatch(cmd, &engine, out)).await;
    engine.close_sessions().await;
    res
}

/// Run a command. Boxed as `Send`: `zack serve` runs forwarded calls through here, which makes
/// the future's type recursive (serve → handler → dispatch).
pub(crate) fn dispatch<'a>(
    cmd: Cmd,
    engine: &'a Arc<Engine>,
    out: &'a Out,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send + 'a>> {
    Box::pin(dispatch_inner(cmd, engine, out))
}

/// Settings are the user's: with `--as-agent` these commands may look but not change anything.
fn agent_may(cmd: &Cmd) -> Result<()> {
    let ok = match cmd {
        Cmd::Account(c) => match c {
            AccountCmd::List | AccountCmd::Verify { .. } => true,
            AccountCmd::Folders { skip, keep, .. } => skip.is_empty() && keep.is_empty(),
            AccountCmd::Policy { read, modify, send, .. } => read.or(*modify).or(*send).is_none(),
            _ => false,
        },
        Cmd::Oauth(c) => matches!(c, args::OauthCmd::Status),
        Cmd::Remote(c) => matches!(c, args::RemoteCmd::Status),
        Cmd::Cache { clear, budget } => !clear && budget.is_none(),
        Cmd::Setup | Cmd::Serve(_) => false,
        _ => true,
    };
    if ok { Ok(()) } else { Err(Error::denied("settings are the user's to change")) }
}

async fn dispatch_inner(cmd: Cmd, engine: &Arc<Engine>, out: &Out) -> Result<()> {
    let actor = agentic::actor();
    if actor == Actor::Agent {
        agent_may(&cmd)?;
    }
    match cmd {
        Cmd::Paths => unreachable!(),
        Cmd::Account(c) => account(engine, c, out).await,
        Cmd::Sync { account } => {
            let reports = engine.sync(account.as_deref(), &SyncOptions::default()).await?;
            out.print(&reports, |v| output::sync_reports(v))
        }
        Cmd::Folders { account } => {
            if let Some(a) = &account {
                engine.permits(actor, a, Permission::Read)?;
            }
            let readable = engine.readable_accounts(actor);
            let mut v = engine.folders(account.as_deref())?;
            v.retain(|f| readable.contains(&f.account));
            out.print(&v, |v| output::folders(v))
        }
        Cmd::List(f) => out.print(&engine.list(&engine.scope(query(f), actor)?).await?, |v| output::messages(v)),
        Cmd::Search { query: words, remote, filter } => {
            let q = query(filter);
            let text = words.join(" ");
            let rows = if remote {
                let (q, fts) = engine.parse_query(&text, q, agentic::actor())?;
                engine.search_remote(&fts, &q).await?
            } else {
                engine.query(&text, q, agentic::actor())?
            };
            out.print(&rows, |v| output::messages(v))
        }
        Cmd::Brief { budget, no_sync } => {
            let b = engine.brief(budget, !no_sync, agentic::actor()).await?;
            out.print(&b, output::brief)
        }
        Cmd::Count { query: words, by, limit } => {
            let rows = engine.count(&words.join(" "), Query::default(), by.as_deref(), limit, agentic::actor())?;
            match by {
                None => {
                    let (_, n, u) = rows.first().cloned().unwrap_or_default();
                    out.print(&serde_json::json!({ "messages": n, "unread": u }), |_| {
                        println!("{n} messages ({u} unread)")
                    })
                }
                Some(_) => {
                    let rows: Vec<_> = rows
                        .into_iter()
                        .map(|(g, n, u)| serde_json::json!({ "group": g, "messages": n, "unread": u }))
                        .collect();
                    out.print(&rows, |v| {
                        for r in v {
                            println!(
                                "{:>6} {:>6} unread  {}",
                                r["messages"],
                                r["unread"],
                                r["group"].as_str().unwrap_or("")
                            );
                        }
                    })
                }
            }
        }
        Cmd::Changes { since, wait, limit } => {
            let actor = agentic::actor();
            let Some(since) = since else {
                let cursor = engine.change_cursor()?;
                return out.print(&serde_json::json!({ "cursor": cursor }), |_| println!("{cursor}"));
            };
            let feed = engine.changes(since, limit, wait.map(std::time::Duration::from_secs), actor).await?;
            out.print(&feed, |f| {
                output::messages(&f.new);
                if !f.flags.is_empty() {
                    println!("{} flag changes", f.flags.len());
                }
                if !f.removed.is_empty() {
                    println!("{} removed", f.removed.len());
                }
                println!("cursor {}{}", f.cursor, if f.more { " (more waiting)" } else { "" });
            })
        }
        Cmd::Changeset { id, undo, limit } => agentic::changesets(engine, id, undo, limit, out).await,
        Cmd::Batch { dry_run } => batch::run(engine, dry_run, out).await,
        Cmd::View(c) => agentic::views(engine, c, out).await,
        Cmd::Guide => unreachable!("handled before opening the engine"),
        c @ (Cmd::Thread { .. }
        | Cmd::Tag { .. }
        | Cmd::Tags { .. }
        | Cmd::Note { .. }
        | Cmd::Snooze { .. }
        | Cmd::Remind { .. }
        | Cmd::Followups { .. }
        | Cmd::Done { .. }
        | Cmd::Activity { .. }
        | Cmd::Instructions { .. }
        | Cmd::Senders { .. }
        | Cmd::Unsubscribe { .. }
        | Cmd::Watch { .. }) => agentic::run(engine, c, out).await,
        Cmd::Cache { clear, budget } => {
            if let Some(mb) = budget {
                engine.set_cache_budget(mb)?;
            }
            if clear {
                engine.clear_cache()?;
            }
            out.print(&engine.cache_stats()?, |c| {
                let mb = |k: &str| c[k].as_u64().unwrap_or(0) as f64 / 1_048_576.0;
                println!(
                    "{} messages indexed, {} bodies cached ({:.1} of {:.0} MB)",
                    c["messages"],
                    c["bodies"],
                    mb("bytes"),
                    mb("budget")
                )
            })
        }
        Cmd::Attachment(args::AttachmentCmd::Text { id, index, max_chars }) => {
            out.print(&engine.attachment_text(id, index, max_chars, actor).await?, |a| {
                println!("{}", a.text);
            })
        }
        Cmd::Attachment(args::AttachmentCmd::Save { id, index, out: to }) => {
            engine.permits(actor, &engine.message_account(id)?, Permission::Read)?;
            let (bytes, name, mime) = engine.attachment(id, index).await?;
            let path = save_path(to, name.as_deref().unwrap_or(&format!("attachment-{index}")));
            let io = |e: std::io::Error| Error::config(format!("{}: {e}", path.display()));
            let mut f = std::fs::File::options().write(true).create_new(true).open(&path).map_err(io)?;
            std::io::Write::write_all(&mut f, &bytes).map_err(io)?;
            out.print(&serde_json::json!({ "path": path, "size": bytes.len(), "mime": mime }), |_| {
                println!("saved {} ({} bytes)", path.display(), bytes.len())
            })
        }
        Cmd::Read { id, mark_seen, raw, full, max_chars } => {
            let account = engine.message_account(id)?;
            engine.permits(actor, &account, Permission::Read)?;
            // As the actor: an agent needs the right to modify, and it is logged with an undo.
            if mark_seen {
                engine.set_flags_as(&[id], Flags::SEEN, true, actor).await?;
            }
            if raw {
                engine.read(id, false).await?;
                use std::io::Write;
                return std::io::stdout().write_all(&engine.raw(id)?).map_err(|e| Error::other(e.to_string()));
            }
            if full {
                let detail = engine.read(id, false).await?;
                return out.print(&detail, output::detail);
            }
            let d = engine.read_digest(id, false, max_chars, actor).await?;
            out.print(&d, output::digested)
        }
        Cmd::Flag { targets, flag, off } => {
            let f = Flags::from_name(&flag).ok_or_else(|| Error::config(format!("unknown flag {flag:?}")))?;
            let Some(ids) = agentic::resolve(engine, targets, "flag", out)? else { return Ok(()) };
            engine.set_flags_as(&ids, f, !off, agentic::actor()).await?;
            agentic::done(out, ids.len())
        }
        Cmd::Move { targets, to } => {
            let Some(ids) = agentic::resolve(engine, targets, "move", out)? else { return Ok(()) };
            engine.move_as(&ids, &to, agentic::actor()).await?;
            agentic::done(out, ids.len())
        }
        Cmd::Draft(c) => draft(engine, c, out).await,
        Cmd::Send(c) => {
            let d = engine.create_draft(compose_with_files(engine, c)?, agentic::actor())?;
            out.print(&engine.send_draft(d.id, agentic::actor()).await?, output::draft)
        }
        Cmd::Mcp => zack_mcp::serve_stdio(engine.clone()).await.map_err(|e| Error::other(e.to_string())),
        Cmd::Serve(a) => remote::serve(engine.clone(), a).await,
        Cmd::Remote(c) => remote::remote(engine, c, out),
        Cmd::Service(_) | Cmd::BeforeUninstall => unreachable!("handled before opening the engine"),
        Cmd::Setup => setup::run(engine).await,
        Cmd::Dev(c) => dev(engine, c, out).await,
        Cmd::Oauth(c) => oauth_cmd(engine, c, out),
        Cmd::Providers { .. } | Cmd::Skill { .. } => unreachable!("handled before opening the engine"),
        Cmd::Reindex => {
            let n = engine.reindex(|done, total| {
                if !out.is_json() {
                    eprint!("\rreindexing {done}/{total}");
                }
            })?;
            if !out.is_json() {
                eprintln!();
            }
            out.print(&serde_json::json!({ "reindexed": n }), |_| println!("reindexed {n} messages"))
        }
    }
}

async fn dev(engine: &Engine, cmd: args::DevCmd, out: &Out) -> Result<()> {
    use args::DevCmd;
    match cmd {
        DevCmd::Seed { messages, accounts, days, seed, latency, no_sync } => {
            let opts = zack_engine::SeedOptions { seed, messages, days, accounts };
            let report = engine.dev_seed(&opts, latency)?;
            if !no_sync {
                engine.sync(None, &SyncOptions::default()).await?;
            }
            out.print(&report, |r| {
                println!("seeded {} messages in {} simulated accounts:", r.messages, r.accounts.len());
                for p in &r.accounts {
                    println!("  {:<6} {:<26} {}", p.id, p.email, p.label);
                }
            })
        }
        DevCmd::Deliver { count, seed } => {
            let seed = seed.unwrap_or_else(|| {
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
            });
            let n = engine.dev_deliver(count, seed)?;
            out.print(&serde_json::json!({ "delivered": n }), |_| println!("delivered {n} messages"))
        }
        DevCmd::Latency { ms } => {
            engine.dev_latency(ms)?;
            out.ok()
        }
        DevCmd::Status => {
            let path = engine.sim_path();
            let counts = zack_engine::sim_counts(&path)?;
            out.print(&counts, |c| {
                println!("{}", path.display());
                for (a, f, n) in c {
                    println!("  {a:<28} {f:<8} {n:>6}");
                }
            })
        }
        DevCmd::Reset => {
            let n = engine.dev_reset()?;
            out.print(&serde_json::json!({ "removed_accounts": n }), |_| println!("removed {n} simulated accounts"))
        }
    }
}

/// Where to save an attachment. Its name comes from the sender: only a plain file name is used.
fn save_path(to: Option<std::path::PathBuf>, name: &str) -> std::path::PathBuf {
    let name: String =
        name.chars()
            .map(|c| {
                if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                    '_'
                } else {
                    c
                }
            })
            .collect();
    let name = name.trim_matches(['.', ' ']);
    let name = if name.is_empty() { "attachment" } else { name };
    match to {
        Some(p) if p.is_dir() => p.join(name),
        Some(p) => p,
        None => name.into(),
    }
}

/// The OAuth provider for an address (or an explicit preset), if its servers accept OAuth.
fn oauth_provider_for(email: &str, preset: Option<&str>) -> Result<String> {
    let p = match preset {
        Some(id) => zack_core::providers::by_id(id),
        None => zack_core::providers::detect(email),
    };
    p.and_then(|p| p.oauth).map(str::to_string).ok_or_else(|| {
        Error::config("browser sign-in works with Gmail and Microsoft (Outlook.com, Microsoft 365); use a password for this provider")
    })
}

/// Open the provider's sign-in page and wait for the redirect.
pub(crate) async fn browser_signin(engine: &Engine, provider: &str, email: &str) -> Result<zack_oauth::Tokens> {
    let pending = engine.oauth_begin(provider, email).await?;
    eprintln!("Opening your browser to sign in as {email}. If it doesn't open, visit:\n{}\n", pending.url);
    open_browser(&pending.url);
    pending.finish(std::time::Duration::from_secs(300)).await
}

fn oauth_cmd(engine: &Engine, cmd: args::OauthCmd, out: &Out) -> Result<()> {
    match cmd {
        args::OauthCmd::Status => {
            let list: Vec<_> = ["google", "microsoft"]
                .iter()
                .map(|p| {
                    let client = engine.oauth_client(p).ok().map(|c| c.client_id);
                    serde_json::json!({ "provider": p, "configured": client.is_some(), "client_id": client })
                })
                .collect();
            out.print(&list, |l| {
                for x in l {
                    println!(
                        "{:<10} {}",
                        x["provider"].as_str().unwrap_or(""),
                        x["client_id"].as_str().unwrap_or("not set up: zack oauth setup <provider>")
                    );
                }
            })
        }
        args::OauthCmd::Setup { provider, client_id } => {
            let p =
                zack_oauth::provider(&provider).ok_or_else(|| Error::config("provider must be google or microsoft"))?;
            if !out.is_json() {
                eprintln!("Create a sign-in app for zack at {} ({}), once:\n", p.name, p.console_url);
                for (i, s) in p.setup.iter().enumerate() {
                    eprintln!("  {}. {s}", i + 1);
                }
                eprintln!();
            }
            let client_id = match client_id {
                Some(c) => c,
                None => {
                    eprint!("Client ID: ");
                    let mut s = String::new();
                    std::io::stdin().read_line(&mut s).map_err(|e| Error::other(e.to_string()))?;
                    s.trim().to_string()
                }
            };
            if client_id.is_empty() {
                return Err(Error::config("no client ID given"));
            }
            let secret = if provider == "google" {
                let s = rpassword::prompt_password("Client secret: ").map_err(|e| Error::other(e.to_string()))?;
                Some(s.trim().to_string()).filter(|s| !s.is_empty())
            } else {
                None
            };
            engine.set_oauth_client(
                &provider,
                Some(zack_core::config::OAuthClient { client_id, client_secret: secret }),
            )?;
            out.print(&serde_json::json!({ "provider": provider, "configured": true }), |_| {
                println!("{} sign-in is set up. Add an account with `zack setup` or `zack account add <id> --email <addr> --oauth`.", p.name)
            })
        }
        args::OauthCmd::Remove { provider } => {
            engine.set_oauth_client(&provider, None)?;
            out.ok()
        }
    }
}

const SKILL: &str = include_str!("../../../skills/zack/SKILL.md");
const GUIDE: &str = include_str!("guide.md");

fn skill(install: bool, out: &Out) -> Result<()> {
    if !install {
        print!("{SKILL}");
        return Ok(());
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or_else(|| Error::config("cannot find the home directory"))?;
    let dir = std::path::Path::new(&home).join(".claude").join("skills").join("zack");
    std::fs::create_dir_all(&dir).map_err(|e| Error::config(e.to_string()))?;
    let path = dir.join("SKILL.md");
    std::fs::write(&path, SKILL).map_err(|e| Error::config(e.to_string()))?;
    out.print(&serde_json::json!({ "installed": path }), |_| println!("installed {}", path.display()))
}

pub(crate) fn open_browser(url: &str) {
    let res = if cfg!(windows) {
        std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if let Err(e) = res {
        eprintln!("could not open a browser: {e}");
    }
}

fn query(f: Filter) -> Query {
    Query {
        account: f.account,
        folder: f.folder,
        unread: f.unread,
        flagged: f.flagged,
        limit: f.limit,
        offset: f.offset,
        threads: f.threads,
        tag: f.tag,
        snoozed: f.snoozed,
        ..Default::default()
    }
}

/// Compose from flags, uploading `--attach` files into zack first.
fn compose_with_files(engine: &Engine, c: ComposeArgs) -> Result<Compose> {
    let files = c.attach.clone();
    let mut out = compose(c)?;
    for f in files {
        let bytes = std::fs::read(&f).map_err(|e| Error::config(format!("{}: {e}", f.display())))?;
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "attachment".into());
        let mime = mime_for(&name);
        out.attachments.push(engine.save_upload(&name, mime, &bytes)?);
    }
    Ok(out)
}

fn mime_for(name: &str) -> &'static str {
    match name.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("txt" | "md") => "text/plain",
        Some("csv") => "text/csv",
        Some("zip") => "application/zip",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        _ => "application/octet-stream",
    }
}

fn compose(c: ComposeArgs) -> Result<Compose> {
    let body = match c.body.as_deref() {
        Some("-") => forward::stdin_all()?,
        Some(b) => b.to_string(),
        None => String::new(),
    };
    Ok(Compose {
        account: c.account,
        to: c.to,
        cc: c.cc,
        bcc: c.bcc,
        subject: c.subject.unwrap_or_default(),
        body,
        reply_to_id: c.reply_to,
        forward_id: c.forward,
        ..Default::default()
    })
}

fn read_secret(id: &str, stdin: bool) -> Result<String> {
    let pw = if stdin {
        let mut s = String::new();
        std::io::stdin().read_line(&mut s).map_err(|e| Error::other(e.to_string()))?;
        s.trim_end_matches(['\r', '\n']).to_string()
    } else {
        rpassword::prompt_password(format!("Password for {id}: ")).map_err(|e| Error::other(e.to_string()))?
    };
    if pw.is_empty() {
        return Err(Error::config("empty password"));
    }
    Ok(pw)
}

async fn account(engine: &Engine, cmd: AccountCmd, out: &Out) -> Result<()> {
    match cmd {
        AccountCmd::List => out.print(&engine.accounts(), |v| output::accounts(v)),
        AccountCmd::Add(a) => {
            let mut account = engine.account_from(zack_engine::NewAccount {
                email: a.email.clone(),
                id: Some(a.id.clone()),
                name: a.name.clone(),
                provider: a.provider.clone(),
                imap: a.imap.clone(),
                smtp: a.smtp.clone(),
                username: a.username.clone(),
            })?;
            if let Backend::Imap { smtp, save_sent, .. } = &mut account.backend {
                if a.smtp_tls {
                    smtp.security = zack_core::config::Security::Tls;
                }
                if a.no_save_sent {
                    *save_sent = false;
                }
            }
            account.agent = AgentPolicy { send: a.agent_send, ..AgentPolicy::default() };
            if a.oauth {
                let provider = oauth_provider_for(&a.email, a.provider.as_deref())?;
                let tokens = browser_signin(engine, &provider, &a.email).await?;
                engine.oauth_connect(account, &provider, tokens).await?;
                return out.print(&engine.account(&a.id)?, |acc| {
                    println!("added {} <{}> (browser sign-in)", acc.id, acc.email)
                });
            }
            let pw = read_secret(&a.id, a.password_stdin)?;
            if a.no_verify {
                engine.save_account(account, Some(&pw))?;
            } else {
                engine.add_account(account, &pw).await?;
            }
            out.print(&engine.account(&a.id)?, |acc| println!("added {} <{}>", acc.id, acc.email))
        }
        AccountCmd::Login { id, password_stdin } => {
            let acc = engine.account(&id)?;
            if let Some(zack_core::config::AuthMethod::Oauth { provider }) = acc.backend.auth() {
                let tokens = browser_signin(engine, provider, &acc.email).await?;
                engine.oauth_relogin(&id, tokens).await?;
                return out.ok();
            }
            let pw = read_secret(&id, password_stdin)?;
            engine.set_password(&id, &pw).await?;
            out.ok()
        }
        AccountCmd::Label { id, label, tone } => {
            let current = engine.account(&id)?;
            let a = engine.set_appearance(&id, label.or(current.label), tone.or(current.tone))?;
            out.print(&a, |a| {
                println!(
                    "{} is shown as {:?} ({})",
                    a.id,
                    a.label.as_deref().unwrap_or(&a.email),
                    a.tone.as_deref().unwrap_or("auto")
                )
            })
        }
        AccountCmd::Verify { id } => {
            engine.verify(&id).await?;
            out.ok()
        }
        AccountCmd::Remove { id } => {
            engine.remove_account(&id)?;
            out.ok()
        }
        AccountCmd::Order { ids } => out.print(&engine.reorder_accounts(&ids)?, |v| output::accounts(v)),
        AccountCmd::Folders { id, skip, keep } => {
            if !skip.is_empty() || !keep.is_empty() {
                let mut exclude = engine.account(&id)?.sync.exclude;
                exclude.retain(|e| !keep.iter().any(|k| k.eq_ignore_ascii_case(e)));
                exclude.extend(skip);
                engine.set_sync_exclude(&id, exclude)?;
            }
            out.print(&engine.remote_folders(&id).await?, |list| {
                for f in list {
                    let mark = if f.synced { "synced " } else { "skipped" };
                    println!("{mark}  {:<9} {}", f.role.as_str(), f.path);
                }
            })
        }
        AccountCmd::Policy { id, read, modify, send } => {
            let mut a = engine.account(&id)?;
            if let Some(v) = read {
                a.agent.read = v;
            }
            if let Some(v) = modify {
                a.agent.modify = v;
            }
            if let Some(v) = send {
                a.agent.send = v;
            }
            engine.save_account(a, None)?;
            out.print(&engine.account(&id)?.agent, |p| {
                println!("agents on {id}: read={} modify={} send={}", p.read, p.modify, p.send)
            })
        }
    }
}

async fn draft(engine: &Engine, cmd: DraftCmd, out: &Out) -> Result<()> {
    match cmd {
        DraftCmd::New(c) => {
            out.print(&engine.create_draft(compose_with_files(engine, c)?, agentic::actor())?, output::draft)
        }
        DraftCmd::List { status } => {
            let readable = engine.readable_accounts(agentic::actor());
            let mut v = engine.drafts(status)?;
            v.retain(|d| agentic::actor() != Actor::Agent || readable.contains(&d.compose.account));
            out.print(&v, |v| output::drafts(v))
        }
        DraftCmd::Show { id } => {
            let d = engine.draft(id)?;
            engine.permits(agentic::actor(), &d.compose.account, Permission::Read)?;
            out.print(&d, output::draft)
        }
        DraftCmd::Send { id } => out.print(&engine.send_draft(id, agentic::actor()).await?, output::draft),
        DraftCmd::Rm { id } => {
            engine.delete_draft_as(id, agentic::actor())?;
            out.ok()
        }
    }
}
