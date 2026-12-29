//! `zack batch`: many operations in one call. JSON lines on stdin, one result line per
//! operation on stdout, in order. Failures are reported and the rest continues. Everything
//! the batch changes is one changeset (the call's), which the user undoes as a unit.

use serde_json::{Value, json};
use zack_core::model::{Compose, Flags, parse_when};
use zack_core::{Error, Result};
use zack_engine::Engine;

use crate::agentic::actor;
use crate::output::Out;

fn s<'a>(op: &'a Value, k: &str) -> Option<&'a str> {
    op.get(k).and_then(Value::as_str)
}

fn strings(op: &Value, k: &str) -> Vec<String> {
    match op.get(k) {
        Some(Value::String(s)) => s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
        Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => vec![],
    }
}

fn flag(op: &Value, k: &str) -> bool {
    op.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn id(op: &Value) -> Result<i64> {
    op.get("id").and_then(Value::as_i64).ok_or_else(|| Error::config("needs \"id\""))
}

fn when(v: &str) -> Result<i64> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    parse_when(v, now).ok_or_else(|| Error::config(format!("can't read the time {v:?}")))
}

/// The messages an operation targets: `ids` (or `id`) or `query`.
fn targets(engine: &Engine, op: &Value) -> Result<Vec<i64>> {
    if let Some(q) = s(op, "query") {
        let max = op.get("max").and_then(Value::as_u64).map_or(zack_engine::SELECT_CAP, |m| m as usize);
        let ids = engine.select(q, Default::default(), actor(), max + 1)?;
        if ids.len() > max {
            return Err(Error::config(format!("the query selects more than {max} messages; narrow it or set \"max\"")));
        }
        return Ok(ids);
    }
    match op.get("ids").or_else(|| op.get("id")) {
        Some(Value::Array(a)) => {
            a.iter().map(|v| v.as_i64().ok_or_else(|| Error::config(format!("not a message id: {v}")))).collect()
        }
        Some(Value::Number(n)) => Ok(vec![n.as_i64().ok_or_else(|| Error::config("bad id"))?]),
        _ => Err(Error::config("needs \"ids\", \"id\" or \"query\"")),
    }
}

async fn apply(engine: &Engine, op: &Value, dry_run: bool) -> Result<Value> {
    let actor = actor();
    let name = s(op, "op").ok_or_else(|| Error::config("needs \"op\""))?;
    let selecting = matches!(name, "move" | "flag" | "tag" | "snooze" | "done");
    if selecting {
        let ids = targets(engine, op)?;
        if dry_run || ids.is_empty() {
            return Ok(json!({ "count": ids.len() }));
        }
        match name {
            "move" => engine.move_as(&ids, s(op, "to").ok_or_else(|| Error::config("needs \"to\""))?, actor).await?,
            "flag" => {
                let f = s(op, "flag").ok_or_else(|| Error::config("needs \"flag\""))?;
                let f = Flags::from_name(f).ok_or_else(|| Error::config(format!("unknown flag {f:?}")))?;
                engine.set_flags_as(&ids, f, !flag(op, "off"), actor).await?
            }
            "tag" => {
                let (add, remove) = (strings(op, "add"), strings(op, "remove"));
                if add.is_empty() && remove.is_empty() {
                    return Err(Error::config("needs \"add\" and/or \"remove\""));
                }
                engine.tag(&ids, &add, &remove, actor)?;
            }
            "snooze" => {
                let until = if flag(op, "off") {
                    None
                } else {
                    Some(when(s(op, "until").ok_or_else(|| Error::config("needs \"until\" or \"off\""))?)?)
                };
                engine.snooze(&ids, until, actor)?
            }
            _ => engine.followup_done(&ids, !flag(op, "undo"), actor)?,
        }
        return Ok(json!({ "count": ids.len() }));
    }
    match name {
        "read" => {
            let max = op.get("max_chars").and_then(Value::as_u64).unwrap_or(4000) as usize;
            let d = engine.read_digest(id(op)?, false, max, actor).await?;
            Ok(json!({ "message": d }))
        }
        "thread" => {
            let max = op.get("max_chars").and_then(Value::as_u64).unwrap_or(4000) as usize;
            Ok(json!({ "messages": engine.thread_digest(id(op)?, max, actor).await? }))
        }
        "search" => {
            let q = s(op, "query").ok_or_else(|| Error::config("needs \"query\""))?;
            let limit = op.get("limit").and_then(Value::as_u64).unwrap_or(25) as usize;
            let base = zack_engine::Query { limit, threads: flag(op, "threads"), ..Default::default() };
            Ok(json!({ "messages": engine.query(q, base, actor)? }))
        }
        "note" => {
            let id = id(op)?;
            if dry_run {
                return Ok(json!({ "count": 1 }));
            }
            let text = if flag(op, "clear") {
                None
            } else {
                Some(s(op, "text").ok_or_else(|| Error::config("needs \"text\""))?)
            };
            engine.set_note(id, text, actor)?;
            Ok(json!({ "count": 1 }))
        }
        "remind" => {
            let id = id(op)?;
            let at = if flag(op, "off") {
                None
            } else {
                Some(when(s(op, "at").ok_or_else(|| Error::config("needs \"at\""))?)?)
            };
            if !dry_run {
                engine.remind(id, at, actor)?;
            }
            Ok(json!({ "count": 1 }))
        }
        "draft" => {
            let c = Compose {
                account: s(op, "account").ok_or_else(|| Error::config("needs \"account\""))?.to_string(),
                to: strings(op, "to"),
                cc: strings(op, "cc"),
                bcc: strings(op, "bcc"),
                subject: s(op, "subject").unwrap_or_default().to_string(),
                body: s(op, "body").unwrap_or_default().to_string(),
                reply_to_id: op.get("reply_to").and_then(Value::as_i64),
                forward_id: op.get("forward").and_then(Value::as_i64),
                ..Default::default()
            };
            if dry_run {
                return Ok(json!({ "count": 1 }));
            }
            let d = engine.create_draft(c, actor)?;
            Ok(json!({ "draft": d.id }))
        }
        other => Err(Error::config(format!(
            "unknown op {other:?} (move, flag, tag, snooze, done, note, remind, draft, read, thread, search)"
        ))),
    }
}

pub async fn run(engine: &Engine, dry_run: bool, out: &Out) -> Result<()> {
    let input = crate::forward::stdin_all()?;
    let mut results = vec![];
    for (i, line) in input.lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with("//") {
            continue;
        }
        let res = match serde_json::from_str::<Value>(line) {
            Ok(op) => apply(engine, &op, dry_run).await,
            Err(e) => Err(Error::config(format!("line {}: not JSON: {e}", i + 1))),
        };
        let mut r = match res {
            Ok(Value::Object(mut o)) => {
                o.insert("ok".into(), json!(true));
                Value::Object(o)
            }
            Ok(v) => json!({ "ok": true, "result": v }),
            Err(e) => json!({ "ok": false, "error": { "kind": e.kind, "message": e.message } }),
        };
        r["i"] = json!(results.len());
        results.push(r);
    }
    let failed = results.iter().filter(|r| r["ok"] == json!(false)).count();
    out.print(&results, |rs| {
        for r in rs {
            println!("{r}");
        }
        if failed > 0 {
            eprintln!("{failed} of {} operations failed", rs.len());
        }
    })
}
