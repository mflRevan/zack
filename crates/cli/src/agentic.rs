//! Tags, notes, snoozes, follow-ups, the activity log, instructions, senders and watching
//! for new mail. Acts as the user, or as an agent with `--as-agent` / ZACK_ACTOR=agent.

use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;

use zack_core::model::parse_when;
use zack_core::{Error, Result};
use zack_engine::{Actor, Engine, FollowUp};

use crate::args::Cmd;
use crate::output::{self, Out};

pub static ACTOR: OnceLock<Actor> = OnceLock::new();

pub fn actor() -> Actor {
    ACTOR.get().copied().unwrap_or(Actor::Human)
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
        Cmd::Thread { id } => {
            let messages = engine.thread(id)?;
            let state = engine.thread_state(id, actor)?;
            out.print(&serde_json::json!({ "messages": messages, "state": state }), |_| {
                output::messages(&messages);
                state_line(&state);
            })
        }
        Cmd::Tag { ids, add, remove } => {
            if add.is_empty() && remove.is_empty() {
                return Err(Error::config("give --add and/or --remove"));
            }
            let states = engine.tag(&ids, &add, &remove, actor)?;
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
                let t = if t == "-" {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map_err(|e| Error::other(e.to_string()))?;
                    s
                } else {
                    t
                };
                engine.set_note(id, Some(&t), actor)?
            } else {
                engine.thread_state(id, actor)?
            };
            out.print(&state, state_line)
        }
        Cmd::Snooze { ids, until, off } => {
            let until = if off { None } else { Some(when(until.as_deref().unwrap_or_default())?) };
            engine.snooze(&ids, until, actor)?;
            out.ok()
        }
        Cmd::Remind { id, at, off } => {
            let at = if off { None } else { Some(when(at.as_deref().unwrap_or_default())?) };
            engine.remind(id, at, actor)?;
            out.ok()
        }
        Cmd::Followups { waiting, account, days } => {
            let kind = if waiting { FollowUp::Waiting } else { FollowUp::NeedsReply };
            out.print(&engine.followups(kind, account.as_deref(), days, actor)?, |v| output::messages(v))
        }
        Cmd::Done { ids, undo } => {
            engine.followup_done(&ids, !undo, actor)?;
            out.ok()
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
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map_err(|e| Error::other(e.to_string()))?;
                    s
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
