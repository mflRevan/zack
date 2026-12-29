//! `zack setup`: the guided first run. Detects the provider from the address, explains
//! what the person has to do, takes the password in a hidden prompt, verifies, syncs.

use std::io::IsTerminal;

use cliclack::{confirm, input, intro, log, note, outro, password, select, spinner};
use zack_core::config::{AccountConfig, AgentPolicy, Backend, Endpoint};
use zack_core::providers::{self, Auth, PROVIDERS, Provider, Support};
use zack_core::source::SyncOptions;
use zack_core::{Error, Result};
use zack_engine::Engine;

fn io(e: std::io::Error) -> Error {
    // Ctrl+C / Esc in a prompt.
    Error::config(format!("setup cancelled ({e})"))
}

pub async fn run(engine: &Engine) -> Result<()> {
    if !std::io::stdin().is_terminal() {
        return Err(Error::config(
            "`zack setup` is interactive; run it in a terminal, or use `zack account add` with flags",
        ));
    }
    intro(" zack setup ").map_err(io)?;
    if !engine.accounts().is_empty() {
        let names: Vec<_> = engine.accounts().iter().map(|a| format!("{} <{}>", a.id, a.email)).collect();
        log::info(format!("Already connected: {}", names.join(", "))).map_err(io)?;
    }

    let email: String = input("Email address")
        .placeholder("you@example.com")
        .validate(|s: &String| {
            if s.contains('@') && s.contains('.') { Ok(()) } else { Err("That doesn't look like an email address") }
        })
        .interact()
        .map_err(io)?;
    let email = email.trim().to_string();

    let provider = match providers::detect(&email) {
        Some(p) => {
            log::step(format!("Looks like {}.", p.name)).map_err(io)?;
            Some(p)
        }
        None => pick_provider()?,
    };

    let (imap, smtp, save_sent) = match provider {
        Some(p) if p.support == Support::Planned => {
            note(p.name, p.steps.join("\n")).map_err(io)?;
            outro("Nothing was changed. zack will support this provider soon.").map_err(io)?;
            return Ok(());
        }
        Some(p) => {
            explain(p)?;
            let (i, s) = (p.imap.expect("supported"), p.smtp.expect("supported"));
            (
                Endpoint { host: i.host.into(), port: i.port, security: i.security },
                Endpoint { host: s.host.into(), port: s.port, security: s.security },
                p.save_sent,
            )
        }
        None => {
            let imap: String = input("IMAP server").placeholder("imap.example.com:993").interact().map_err(io)?;
            let smtp: String = input("SMTP server").placeholder("smtp.example.com:587").interact().map_err(io)?;
            (crate::args::endpoint(&imap, 993, false)?, crate::args::endpoint(&smtp, 587, false)?, true)
        }
    };

    let default_id = provider.map(|p| p.id.to_string()).unwrap_or_else(|| {
        email.rsplit_once('@').map(|(_, d)| d.split('.').next().unwrap_or("mail").to_string()).unwrap_or_default()
    });
    let taken: Vec<String> = engine.accounts().into_iter().map(|a| a.id).collect();
    let id: String = input("Short name for this account")
        .default_input(&default_id)
        .validate(move |s: &String| {
            if s.is_empty() || !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                Err("Letters, digits, - and _ only")
            } else if taken.contains(s) {
                Err("That name is taken")
            } else {
                Ok(())
            }
        })
        .interact()
        .map_err(io)?;
    let name: String = input("Your name, as recipients see it").required(false).interact().map_err(io)?;

    // Browser sign-in where the provider supports it and a sign-in app is set up.
    let oauth = provider.and_then(|p| p.oauth).filter(|o| engine.oauth_client(o).is_ok());
    let use_browser = match (oauth, provider.map(|p| p.auth)) {
        (Some(_), Some(Auth::OAuth)) => true,
        (Some(o), _) => select("How should zack sign in?")
            .item(
                true,
                format!("In your browser with {}", if o == "google" { "Google" } else { "Microsoft" }),
                "recommended, no app password",
            )
            .item(false, "With an app password", "")
            .interact()
            .map_err(io)?,
        (None, Some(Auth::OAuth)) => {
            let o = provider.and_then(|p| p.oauth).unwrap_or("microsoft");
            note(
                "Browser sign-in needs a sign-in app",
                format!("This provider only allows browser sign-in. Set up zack's sign-in app once with\n`zack oauth setup {o}`, then run `zack setup` again."),
            )
            .map_err(io)?;
            outro("Nothing was changed.").map_err(io)?;
            return Ok(());
        }
        _ => false,
    };

    let account = AccountConfig {
        id: id.clone(),
        email: email.clone(),
        name: Some(name.trim().to_string()).filter(|n| !n.is_empty()),
        label: None,
        tone: None,
        signature: None,
        backend: Backend::Imap { imap, smtp, username: None, save_sent, auth: Default::default() },
        agent: AgentPolicy::default(),
        sync: Default::default(),
    };
    if use_browser {
        let o = oauth.expect("checked");
        log::step("Your browser opens the sign-in page; come back here when it says you're signed in.").map_err(io)?;
        let tokens = crate::browser_signin(engine, o, &email).await?;
        let s = spinner();
        s.start("Checking IMAP and SMTP…");
        if let Err(e) = engine.oauth_connect(account, o, tokens).await {
            s.error(format!("Sign-in worked, but the mail servers refused it: {}", e.message));
            return Err(e);
        }
        s.stop("Signed in.");
    } else {
        let label = match provider.map(|p| p.auth) {
            Some(Auth::AppPassword) => "App password",
            _ => "Password",
        };
        let secret = password(label).mask('•').interact().map_err(io)?;
        engine.save_account(account, Some(&secret))?;
        let s = spinner();
        s.start("Signing in to IMAP and SMTP…");
        if let Err(e) = engine.verify(&id).await {
            s.error(format!("Sign-in failed: {}", e.message));
            log::warning(format!(
            "The account is saved. Fix the password with `zack account login {id}`, or remove it with `zack account remove {id}`."
        ))
        .map_err(io)?;
            return Err(e);
        }
        s.stop("Signed in.");
    }

    if confirm("Download your mail now? (large mailboxes take a few minutes)")
        .initial_value(true)
        .interact()
        .map_err(io)?
    {
        let s = spinner();
        s.start("Syncing… newest messages first");
        let reports = engine.sync(Some(&id), &SyncOptions::default()).await?;
        let r = &reports[0];
        if r.errors.is_empty() {
            s.stop(format!("{} messages in {} folders, {:.0}s.", r.fetched, r.folders, r.seconds));
        } else {
            s.error(format!("Synced with problems: {}", r.errors.join("; ")));
        }
    }

    note(
        "Next",
        "zack serve --open                 the web app\n\
         zack list -u                      unread mail here\n\
         claude mcp add zack -- zack mcp   let Claude use it\n\
         zack account policy <id>          what agents may do",
    )
    .map_err(io)?;
    outro("Zack, erledigt.").map_err(io)?;
    Ok(())
}

fn pick_provider() -> Result<Option<&'static Provider>> {
    let mut sel = select("Who hosts this mailbox?");
    for p in PROVIDERS {
        let hint = if p.support == Support::Planned { "coming soon" } else { "" };
        sel = sel.item(Some(p.id), p.name, hint);
    }
    sel = sel.item(None, "Another provider (enter servers)", "");
    Ok(sel.interact().map_err(io)?.and_then(providers::by_id))
}

fn explain(p: &Provider) -> Result<()> {
    let mut body = p.steps.iter().enumerate().map(|(i, s)| format!("{}. {s}", i + 1)).collect::<Vec<_>>().join("\n");
    if !p.notes.is_empty() {
        body.push_str(&format!("\n\n{}", p.notes));
    }
    note(format!("Before you continue · {}", p.name), body).map_err(io)?;
    if let Some(url) = p.setup_url
        && confirm(format!("Open {url} in your browser?")).initial_value(true).interact().map_err(io)?
    {
        crate::open_browser(url);
    }
    Ok(())
}
