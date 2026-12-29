//! Tags, notes, snoozes, follow-ups, the activity log, instructions, senders and watching
//! for new mail. Acts as the user, or as an agent with `--as-agent` / ZACK_ACTOR=agent.

use std::sync::OnceLock;
use std::time::Duration;

use zack_core::model::parse_when;
use zack_core::{Error, Result};
use zack_engine::{Actor, Engine, FollowUp};

use crate::args::{Cmd, Targets};
use crate::output::{self, Out};

pub static ACTOR: OnceLock<Actor> = OnceLock::new();

tokio::task_local! {
    /// The actor of a call forwarded to a running `zack serve` (see `forward`).
    pub static CALL_ACTOR: Actor;
}

pub fn actor() -> Actor {
    CALL_ACTOR.try_with(|a| *a).ok().or_else(|| ACTOR.get().copied()).unwrap_or(Actor::Human)
}

/// The messages a command acts on: its ids (`-`: from stdin) or what its query selects.
/// Returns None when there is nothing to do (a dry run was printed, or nothing matched).
pub fn resolve(engine: &Engine, t: Targets, action: &str, out: &Out) -> Result<Option<Vec<i64>>> {
    let ids: Vec<i64> = match &t.query {
        Some(q) => {
            let ids = engine.select(q, Default::default(), actor(), t.max + 1)?;
            if ids.len() > t.max {
                return Err(Error::config(format!(
                    "the query selects more than {} messages; narrow it or raise --max",
                    t.max
                )));
            }
            ids
        }
        None => {
            let mut words = t.ids.clone();
            if words.iter().any(|w| w == "-") {
                let s = crate::forward::stdin_all()?;
                words.retain(|w| w != "-");
                words.extend(
                    s.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).map(str::to_string),
                );
            }
            let mut ids = vec![];
            for w in words {
                ids.push(w.parse().map_err(|_| Error::config(format!("not a message id: {w:?}")))?);
            }
            ids
        }
    };
    for id in &ids {
        engine.permits(actor(), &engine.message_account(*id)?, zack_engine::Permission::Read)?;
    }
    if t.dry_run || ids.is_empty() {
        let sample: Vec<_> = ids.iter().take(10).filter_map(|id| engine.summary(*id).ok().flatten()).collect();
        out.print(
            &serde_json::json!({ "dry_run": t.dry_run, "action": action, "count": ids.len(), "sample": sample }),
            |_| {
                println!("would {action} {} messages{}", ids.len(), if ids.len() > 10 { ", e.g.:" } else { ":" });
                output::messages(&sample);
            },
        )?;
        return Ok(None);
    }
    Ok(Some(ids))
}

/// Result of a bulk action.
pub fn done(out: &Out, n: usize) -> Result<()> {
    out.print(&serde_json::json!({ "ok": true, "count": n }), |_| println!("ok ({n})"))
}

/// List changesets, show one, or undo one.
pub async fn changesets(engine: &Engine, id: Option<i64>, undo: bool, limit: usize, out: &Out) -> Result<()> {
    match (id, undo) {
        (Some(id), true) => {
            if actor() == Actor::Agent {
                return Err(Error::denied("only the user undoes agent work"));
            }
            let (n, errors) = engine.undo_changeset(id).await?;
            out.print(&serde_json::json!({ "undone": n, "errors": errors }), |_| {
                println!("undid {n} actions");
                for e in &errors {
                    println!("  could not undo: {e}");
                }
            })
        }
        (Some(id), false) => out.print(&engine.changeset(id)?, |v| {
            for a in v {
                let state = if a.undone_at.is_some() { " (undone)" } else { "" };
                println!("{:>5}  {}  {:<8} {}{state}", a.id, &a.at[..16], a.action, a.summary);
            }
        }),
        (None, true) => Err(Error::config("give the changeset id to undo")),
        (None, false) => out.print(&engine.changesets(limit, None)?, |v| {
            if v.is_empty() {
                println!("no agent changes yet");
            }
            for c in v {
                let state = match (c.undoable, c.undone) {
                    (0, u) if u > 0 => " (undone)".to_string(),
                    (_, 0) => String::new(),
                    (_, u) => format!(" ({u} undone)"),
                };
                println!("{:>5}  {}  {:>3} actions  {}{state}", c.id, &c.updated[..16], c.entries, c.title);
            }
        }),
    }
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn when(s: &str) -> Result<i64> {
    parse_when(s, now())
        .ok_or_else(|| Error::config(format!("can't read the time {s:?}: use 3h, 2d, 1w, RFC 3339 or a date")))
}

fn state_line(s: &zack_engine::ThreadState) {
    if !s.tags.is_empty() {
        println!("tags     {}", s.tags.join(", "));
    }
    if let Some(u) = &s.snoozed_until {
        println!("snoozed  until {u}");
    }
    if let Some(r) = &s.remind_at {
        println!("remind   {r}");
    }
    if let Some(n) = &s.note {
        println!("note     ({}) {}", s.note_by.as_deref().unwrap_or("human"), n.replace('\n', "\n         "));
    }
}

pub async fn run(engine: &Engine, cmd: Cmd, out: &Out) -> Result<()> {
    let actor = actor();
    match cmd {
        Cmd::Thread { id, bodies, max_chars } => {
            let state = engine.thread_state(id, actor)?;
            if bodies {
                let messages = engine.thread_digest(id, max_chars, actor).await?;
                return out.print(&serde_json::json!({ "messages": messages, "state": state }), |_| {
                    for m in &messages {
                        output::digested(m);
                        println!();
                    }
                    state_line(&state);
                });
            }
            let messages = engine.thread(id)?;
            out.print(&serde_json::json!({ "messages": messages, "state": state }), |_| {
                output::messages(&messages);
                state_line(&state);
            })
        }
        Cmd::Tag { targets, add, remove } => {
            if add.is_empty() && remove.is_empty() {
                return Err(Error::config("give --add and/or --remove"));
            }
            let Some(ids) = resolve(engine, targets, "tag", out)? else { return Ok(()) };
            let states = engine.tag(&ids, &add, &remove, actor)?;
            if states.len() > 20 {
                return done(out, ids.len());
            }
            out.print(&states, |v| {
                for s in v {
                    println!("{}", if s.tags.is_empty() { "(no tags)".into() } else { s.tags.join(", ") });
                }
            })
        }
        Cmd::Tags { account } => out.print(&engine.tags(account.as_deref(), actor)?, |v| {
            if v.is_empty() {
                println!("no tags yet");
            }
            for t in v {
                println!("{:>5}  {}", t.conversations, t.tag);
            }
        }),
        Cmd::Note { id, text, clear } => {
            let state = if clear {
                engine.set_note(id, None, actor)?
            } else if let Some(t) = text {
                let t = if t == "-" { crate::forward::stdin_all()? } else { t };
                engine.set_note(id, Some(&t), actor)?
            } else {
                engine.thread_state(id, actor)?
            };
            out.print(&state, state_line)
        }
        Cmd::Snooze { targets, until, off } => {
            let until = if off { None } else { Some(when(until.as_deref().unwrap_or_default())?) };
            let Some(ids) = resolve(engine, targets, "snooze", out)? else { return Ok(()) };
            engine.snooze(&ids, until, actor)?;
            done(out, ids.len())
        }
        Cmd::Remind { id, at, off } => {
            let at = if off { None } else { Some(when(at.as_deref().unwrap_or_default())?) };
            engine.remind(id, at, actor)?;
            out.ok()
        }
        Cmd::Followups { waiting, account, days, limit } => {
            let kind = if waiting { FollowUp::Waiting } else { FollowUp::NeedsReply };
            let mut rows = engine.followups(kind, account.as_deref(), days, actor)?;
            rows.truncate(limit.max(1));
            out.print(&rows, |v| output::messages(v))
        }
        Cmd::Done { targets, undo } => {
            let Some(ids) = resolve(engine, targets, "mark done", out)? else { return Ok(()) };
            engine.followup_done(&ids, !undo, actor)?;
            done(out, ids.len())
        }
        Cmd::Activity { undo, limit } => {
            if let Some(id) = undo {
                if actor == Actor::Agent {
                    return Err(Error::denied("only the user undoes agent actions"));
                }
                engine.undo(id).await?;
                return out.ok();
            }
            out.print(&engine.activity(limit)?, |v| {
                if v.is_empty() {
                    println!("no agent activity yet");
                }
                for a in v {
                    let state = if a.undone_at.is_some() {
                        " (undone)"
                    } else if a.can_undo {
                        ""
                    } else {
                        " ·"
                    };
                    println!("{:>5}  {}  {:<8} {}{state}", a.id, &a.at[..16], a.action, a.summary);
                }
            })
        }
        Cmd::Instructions { set } => {
            if let Some(src) = set {
                let text = if src == "-" {
                    crate::forward::stdin_all()?
                } else {
                    std::fs::read_to_string(&src).map_err(|e| Error::config(format!("{src}: {e}")))?
                };
                engine.set_instructions(&text, actor)?;
            }
            let text = engine.instructions();
            out.print(&serde_json::json!({ "instructions": text }), |_| {
                if text.trim().is_empty() {
                    println!("no instructions yet (zack instructions --set notes.md, or Settings → Agents)");
                } else {
                    println!("{text}");
                }
            })
        }
        Cmd::Senders { account, days, limit } => {
            out.print(&engine.senders(account.as_deref(), days, limit, actor)?, |v| {
                for s in v {
                    let mark = if s.unsubscribed.is_some() {
                        "unsubscribed"
                    } else if s.proposed.is_some() {
                        "suggested"
                    } else if s.can_unsubscribe {
                        "list"
                    } else {
                        ""
                    };
                    println!(
                        "{:>4} {:>4} unread  {:<40} {:<12} {}",
                        s.messages,
                        s.unread,
                        s.address,
                        mark,
                        s.proposal_reason.as_deref().unwrap_or("")
                    );
                }
            })
        }
        Cmd::Unsubscribe { account, address, propose } => {
            if let Some(reason) = propose.or_else(|| (actor == Actor::Agent).then(String::new)) {
                let reason = (!reason.is_empty()).then_some(reason);
                engine.propose_unsubscribe(&account, &address, reason.as_deref(), actor)?;
                return out.print(&serde_json::json!({ "proposed": true }), |_| {
                    println!("suggested; the user decides in zack (Settings → Senders or `zack senders`)")
                });
            }
            let r = engine.unsubscribe(&account, &address, actor).await?;
            out.print(&r, |r| match (r.method, &r.url) {
                ("link", Some(u)) => println!("no automatic way; open {u}"),
                (m, _) => println!("unsubscribed ({m})"),
            })
        }
        Cmd::Watch { timeout, cursor } => {
            let mut cursor = match cursor {
                Some(c) => c,
                None => engine.mail_cursor()?,
            };
            let deadline = timeout.map(|t| std::time::Instant::now() + Duration::from_secs(t));
            if !out.is_json() {
                eprintln!("waiting for new mail (Ctrl+C to stop)…");
            }
            loop {
                let left = match deadline {
                    Some(d) => d.saturating_duration_since(std::time::Instant::now()),
                    None => Duration::from_secs(600),
                };
                if left.is_zero() {
                    return Ok(());
                }
                let (msgs, next) = engine.wait_for_mail(cursor, left.min(Duration::from_secs(600)), actor).await?;
                cursor = next;
                for m in &msgs {
                    out.print(m, |m| output::messages(std::slice::from_ref(m)))?;
                }
            }
        }
        _ => unreachable!("not an agentic command"),
    }
}

/// `zack view ...`
pub async fn views(engine: &Engine, cmd: crate::args::ViewCmd, out: &Out) -> Result<()> {
    use crate::args::ViewCmd;
    let actor = actor();
    match cmd {
        ViewCmd::List => out.print(&engine.view_infos(actor)?, |v| {
            if v.is_empty() {
                println!("no views yet: zack view set <id> --query '...' --about '...'");
            }
            for i in v {
                println!("{:<14} {:>4} ({} unread)  {}", i.view.id, i.conversations, i.unread, i.view.name);
                if let Some(q) = &i.view.query {
                    println!("{:<14} query: {q}", "");
                }
                if let Some(a) = &i.view.about {
                    println!("{:<14} about: {a}", "");
                }
            }
        }),
        ViewCmd::Show { id, unread, limit } => {
            let base = zack_engine::Query { threads: true, unread, limit, ..Default::default() };
            out.print(&engine.view_messages(&id, base, actor)?, |v| output::messages(v))
        }
        ViewCmd::Set { id, name, query, about, account, tone, on_new } => {
            let mut v =
                engine.view(&id).unwrap_or_else(|_| zack_core::config::View { id: id.clone(), ..Default::default() });
            if let Some(n) = name {
                v.name = n;
            }
            if let Some(q) = query {
                v.query = Some(q);
            }
            if let Some(a) = about {
                v.about = Some(a);
            }
            if !account.is_empty() {
                v.accounts = if account.iter().any(|a| a == "all") { vec![] } else { account };
            }
            if let Some(t) = tone {
                v.tone = Some(t).filter(|t| !t.is_empty());
            }
            if !on_new.is_empty() {
                let mut hook = zack_core::config::ViewHook::default();
                for a in &on_new {
                    match a.trim() {
                        "tag" => hook.tag = true,
                        "skip-inbox" | "archive" => hook.skip_inbox = true,
                        "mark-read" | "read" => hook.mark_read = true,
                        "none" | "" => {}
                        other => {
                            return Err(Error::config(format!(
                                "unknown rule action {other:?} (tag, skip-inbox, mark-read, none)"
                            )));
                        }
                    }
                }
                v.on_new = hook;
            }
            let v = engine.save_view(v, actor)?;
            out.print(&v, |v| println!("view {} saved", v.id))
        }
        ViewCmd::Rm { id } => {
            engine.remove_view(&id, actor)?;
            out.ok()
        }
        ViewCmd::Apply { id, dry_run } => {
            let n = engine.apply_view(&id, dry_run, actor).await?;
            out.print(&serde_json::json!({ "dry_run": dry_run, "count": n }), |_| {
                println!("{} {n} messages", if dry_run { "would act on" } else { "acted on" })
            })
        }
    }
}
