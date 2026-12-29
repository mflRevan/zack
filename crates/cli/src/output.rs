use std::io::Write;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{Map, Value};
use zack_core::Error;
use zack_core::Result;
use zack_core::config::AccountConfig;
use zack_core::error::ErrorKind;
use zack_core::model::{Draft, Folder, MessageDetail, MessageSummary};
use zack_engine::SyncReport;

/// How machine output is written (`--format`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    /// One JSON document (the default when piped).
    Json,
    /// One JSON value per line (a list becomes one line per item).
    Jsonl,
    /// Tab-separated rows with a header line: the most compact for lists.
    Tsv,
    /// Just the ids, one per line (pipe into commands that take `-`).
    Ids,
    /// Human-readable (the default on a terminal).
    Text,
}

/// Message fields agents can ask for with `--fields`.
pub const FIELDS: &[&str] = &[
    "id",
    "date",
    "account",
    "folder",
    "from",
    "to",
    "subject",
    "preview",
    "unread",
    "flagged",
    "answered",
    "flags",
    "attachments",
    "size",
    "thread",
    "tags",
    "note",
    "snoozed",
    "kind",
    "known",
    "invite",
    "reply_to_me",
    "text",
    "cut",
    "truncated",
];

/// Columns of message rows in `--format tsv` when no `--fields` are given.
const TSV_DEFAULT: &[&str] = &[
    "id", "date", "account", "folder", "from", "subject", "unread", "flagged", "tags", "kind", "known", "thread",
    "note", "snoozed",
];

pub struct Out {
    format: Format,
    /// Projection of message rows: None = the lean default, Some(empty) = everything.
    fields: Option<Vec<String>>,
    sink: Mutex<Box<dyn Write + Send>>,
}

impl Out {
    pub fn new(format: Format, fields: Option<Vec<String>>) -> Self {
        Self::with_sink(format, fields, Box::new(std::io::stdout()))
    }

    pub fn with_sink(format: Format, fields: Option<Vec<String>>, sink: Box<dyn Write + Send>) -> Self {
        Self { format, fields, sink: Mutex::new(sink) }
    }

    pub fn is_json(&self) -> bool {
        self.format != Format::Text
    }

    fn write(&self, s: &str) {
        let mut w = self.sink.lock().unwrap_or_else(|p| p.into_inner());
        let _ = w.write_all(s.as_bytes());
        let _ = w.flush();
    }

    pub fn print<T: Serialize>(&self, v: &T, human: impl FnOnce(&T)) -> Result<()> {
        if self.format == Format::Text {
            human(v);
            return Ok(());
        }
        let mut value = serde_json::to_value(v).map_err(|e| Error::other(e.to_string()))?;
        if self.fields.as_ref().is_none_or(|f| !f.is_empty()) {
            project(&mut value, self.fields.as_deref());
        }
        self.write(&render(&value, self.format, self.fields.as_deref()));
        Ok(())
    }

    pub fn ok(&self) -> Result<()> {
        self.print(&serde_json::json!({ "ok": true }), |_| println!("ok"))
    }

    pub fn error(&self, e: &Error) {
        if self.is_json() {
            self.write(&format!("{}\n", serde_json::json!({ "error": { "kind": e.kind, "message": e.message } })));
        } else {
            eprintln!("error: {}", e.message);
        }
    }
}

/// A message row (summary, detail or digest) in JSON. Drafts have a subject too, but also a
/// status: they are printed as they are.
fn is_message(o: &Map<String, Value>) -> bool {
    o.contains_key("id") && o.contains_key("subject") && o.contains_key("account") && !o.contains_key("status")
}

fn addr(v: &Value) -> Value {
    match v {
        Value::Object(o) => {
            let email = o.get("email").and_then(Value::as_str).unwrap_or("");
            match o.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) {
                Some(n) => Value::String(format!("{n} <{email}>")),
                None => Value::String(email.to_string()),
            }
        }
        Value::Array(a) => {
            Value::String(a.iter().filter_map(|x| addr(x).as_str().map(str::to_string)).collect::<Vec<_>>().join(", "))
        }
        other => other.clone(),
    }
}

/// Make message rows lean: compact addresses and dates, flags as booleans, no empty or rarely
/// useful fields; with `fields`, only those (in that order). Recurses into lists and objects.
pub fn project(v: &mut Value, fields: Option<&[String]>) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| project(x, fields)),
        Value::Object(o) if is_message(o) => *o = lean(o, fields),
        Value::Object(o) => o.values_mut().for_each(|x| project(x, fields)),
        _ => {}
    }
}

fn lean(o: &Map<String, Value>, fields: Option<&[String]>) -> Map<String, Value> {
    let flags: Vec<&str> = o
        .get("flags")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut all = Map::new();
    let mut put = |k: &str, v: Value| {
        if !matches!(&v, Value::Null | Value::Bool(false))
            && v != Value::String(String::new())
            && v != Value::Array(vec![])
        {
            all.insert(k.to_string(), v);
        }
    };
    put("id", o.get("id").cloned().unwrap_or(Value::Null));
    put(
        "date",
        o.get("date")
            .and_then(Value::as_str)
            .map(|d| Value::String(d.get(..16).map(|x| format!("{x}Z")).unwrap_or_else(|| d.to_string())))
            .unwrap_or(Value::Null),
    );
    put("account", o.get("account").cloned().unwrap_or(Value::Null));
    put("folder", o.get("folder").cloned().unwrap_or(Value::Null));
    put("from", o.get("from").map(addr).unwrap_or(Value::Null));
    put("to", o.get("to").map(addr).unwrap_or(Value::Null));
    put("subject", o.get("subject").cloned().unwrap_or(Value::Null));
    let preview = o.get("preview").and_then(Value::as_str).unwrap_or("");
    let short: String = preview.chars().take(120).collect();
    put("preview", Value::String(if preview.chars().count() > 120 { format!("{short}…") } else { short }));
    put("unread", Value::Bool(!flags.contains(&"seen")));
    put("flagged", Value::Bool(flags.contains(&"flagged")));
    put("answered", Value::Bool(flags.contains(&"answered")));
    put("flags", Value::Array(flags.iter().map(|f| Value::String(f.to_string())).collect()));
    put(
        "attachments",
        o.get("attachments")
            .cloned()
            .filter(|a| a.as_array().is_some_and(|a| !a.is_empty()))
            .unwrap_or_else(|| o.get("has_attachments").cloned().unwrap_or(Value::Null)),
    );
    put("size", o.get("size").cloned().unwrap_or(Value::Null));
    put("thread", o.get("thread_size").cloned().filter(|n| n.as_u64().is_some_and(|n| n > 1)).unwrap_or(Value::Null));
    put("tags", o.get("tags").cloned().unwrap_or(Value::Null));
    put("note", o.get("note").cloned().unwrap_or(Value::Null));
    put("snoozed", o.get("snoozed_until").cloned().unwrap_or(Value::Null));
    put("kind", o.get("kind").cloned().unwrap_or(Value::Null));
    put("known", o.get("known").cloned().unwrap_or(Value::Null));
    put("invite", o.get("invite").cloned().unwrap_or(Value::Null));
    put("reply_to_me", o.get("reply_to_me").cloned().unwrap_or(Value::Null));
    put("text", o.get("text").cloned().unwrap_or(Value::Null));
    put("cut", o.get("cut").cloned().unwrap_or(Value::Null));
    put("truncated", o.get("truncated").cloned().unwrap_or(Value::Null));
    // Detail-only fields pass through.
    for k in ["cc", "reply_to"] {
        if let Some(v) = o.get(k) {
            put(k, addr(v));
        }
    }
    match fields {
        Some(f) => {
            let mut out = Map::new();
            for k in f {
                if let Some(v) = all.get(k) {
                    out.insert(k.clone(), v.clone());
                }
            }
            out
        }
        None => {
            // The default drops what agents rarely need (ask with --fields).
            for k in ["to", "flags", "size", "answered"] {
                all.shift_remove(k);
            }
            if o.contains_key("text") {
                all.shift_remove("preview");
            }
            all
        }
    }
}

fn cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.replace(['\t', '\n', '\r'], " "),
        Value::Bool(b) => {
            if *b {
                "1".into()
            } else {
                String::new()
            }
        }
        Value::Array(a) => a.iter().map(cell).collect::<Vec<_>>().join(","),
        other => other.to_string(),
    }
}

/// The list to tabulate: the value itself, or the only list inside an object (e.g. `messages`).
fn rows(v: &Value) -> Option<&Vec<Value>> {
    match v {
        Value::Array(a) => Some(a),
        Value::Object(o) => {
            let lists: Vec<&Vec<Value>> = o.values().filter_map(Value::as_array).collect();
            (lists.len() == 1).then(|| lists[0])
        }
        _ => None,
    }
}

fn render(v: &Value, format: Format, fields: Option<&[String]>) -> String {
    match format {
        Format::Jsonl => match v {
            Value::Array(a) => a.iter().map(|x| format!("{x}\n")).collect(),
            other => format!("{other}\n"),
        },
        Format::Ids => match rows(v) {
            Some(a) => a.iter().filter_map(|x| x.get("id")).map(|id| format!("{id}\n")).collect(),
            None => v.get("id").map(|id| format!("{id}\n")).unwrap_or_else(|| format!("{v}\n")),
        },
        Format::Tsv => match rows(v).filter(|a| a.iter().all(Value::is_object)) {
            Some(a) => {
                let msgs = a.first().and_then(Value::as_object).is_some_and(|o| o.contains_key("subject"));
                let cols: Vec<String> = match fields.filter(|f| !f.is_empty()) {
                    Some(f) => f.to_vec(),
                    None if msgs => TSV_DEFAULT
                        .iter()
                        .filter(|c| a.iter().any(|r| r.get(**c).is_some()))
                        .map(|c| c.to_string())
                        .collect(),
                    None => {
                        let mut cols: Vec<String> = vec![];
                        for r in a {
                            for k in r.as_object().into_iter().flat_map(|o| o.keys()) {
                                if !cols.contains(k) {
                                    cols.push(k.clone());
                                }
                            }
                        }
                        cols
                    }
                };
                let mut out = cols.join("\t") + "\n";
                for r in a {
                    out.push_str(
                        &cols.iter().map(|c| cell(r.get(c).unwrap_or(&Value::Null))).collect::<Vec<_>>().join("\t"),
                    );
                    out.push('\n');
                }
                // Anything else in the object (cursor, counts) as a trailing comment line.
                if let Value::Object(o) = v {
                    let rest: Map<String, Value> =
                        o.iter().filter(|(_, x)| !x.is_array()).map(|(k, x)| (k.clone(), x.clone())).collect();
                    if !rest.is_empty() {
                        out.push_str(&format!("# {}\n", Value::Object(rest)));
                    }
                }
                out
            }
            None => format!("{v}\n"),
        },
        Format::Json | Format::Text => format!("{v}\n"),
    }
}

pub fn exit_code(e: &Error) -> i32 {
    match e.kind {
        ErrorKind::Config => 2,
        ErrorKind::Auth => 3,
        ErrorKind::Network => 4,
        ErrorKind::NotFound => 5,
        ErrorKind::Denied => 6,
        _ => 1,
    }
}

fn trunc(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(n.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn when(date: &Option<String>) -> String {
    date.as_deref().map(|d| d.get(..16).unwrap_or(d).replace('T', " ")).unwrap_or_else(|| "-".repeat(16))
}

pub fn messages(ms: &[MessageSummary]) {
    if ms.is_empty() {
        println!("no messages");
    }
    for m in ms {
        let mark = format!(
            "{}{}{}",
            if m.flags.contains(zack_core::model::Flags::SEEN) { ' ' } else { '*' },
            if m.flags.contains(zack_core::model::Flags::FLAGGED) { '!' } else { ' ' },
            if m.has_attachments { '@' } else { ' ' },
        );
        let from = m.from.as_ref().map(|a| a.name.clone().unwrap_or_else(|| a.email.clone())).unwrap_or_default();
        let n = if m.thread_size > 1 { format!(" ({})", m.thread_size) } else { String::new() };
        let tags = if m.tags.is_empty() { String::new() } else { format!("  [{}]", m.tags.join(", ")) };
        let note = if m.note { "  ✎" } else { "" };
        println!(
            "{:>6} {} {} {:<22} {}{n}{tags}{note}",
            m.id,
            when(&m.date),
            mark,
            trunc(&from, 22),
            trunc(&m.subject, 70)
        );
    }
}

pub fn detail(d: &MessageDetail) {
    let s = &d.summary;
    println!("id       {}  ({} / {})", s.id, s.account, s.folder);
    if let Some(f) = &s.from {
        println!("from     {f}");
    }
    let join = |v: &[zack_core::model::Address]| v.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
    if !s.to.is_empty() {
        println!("to       {}", join(&s.to));
    }
    if !d.cc.is_empty() {
        println!("cc       {}", join(&d.cc));
    }
    println!("date     {}", s.date.as_deref().unwrap_or("-"));
    println!("subject  {}", s.subject);
    for a in &d.attachments {
        println!("attach   [{}] {} ({}, {} B)", a.index, a.name.as_deref().unwrap_or("-"), a.mime, a.size);
    }
    println!("\n{}", d.text.trim_end());
}

pub fn folders(fs: &[Folder]) {
    for f in fs {
        println!("{:<10} {:<8} {:>6} {:>6}  {}", f.account, f.role.as_str(), f.unread, f.total, f.path);
    }
}

pub fn accounts(a: &[AccountConfig]) {
    if a.is_empty() {
        println!("no accounts; add one with `zack account add`");
    }
    for a in a {
        println!(
            "{:<10} {:<12} {:<32} agents: read={} modify={} send={}",
            a.id,
            a.label.as_deref().unwrap_or("-"),
            a.email,
            a.agent.read,
            a.agent.modify,
            a.agent.send
        );
    }
}

pub fn sync_reports(rs: &[SyncReport]) {
    for r in rs {
        println!(
            "{:<10} {} folders, {} fetched, {} removed in {:.1}s",
            r.account, r.folders, r.fetched, r.removed, r.seconds
        );
        for e in &r.errors {
            println!("           error: {e}");
        }
    }
}

pub fn draft(d: &Draft) {
    println!(
        "draft {} [{:?}] {} -> {}  {:?}",
        d.id,
        d.status,
        d.compose.account,
        d.compose.to.join(", "),
        d.compose.subject
    );
    if let Some(e) = &d.error {
        println!("  error: {e}");
    }
}

pub fn drafts(ds: &[Draft]) {
    if ds.is_empty() {
        println!("no drafts");
    }
    ds.iter().for_each(draft);
}

pub fn digested(d: &zack_engine::Digested) {
    let s = &d.summary;
    println!("id       {}  ({} / {})", s.id, s.account, s.folder);
    if let Some(f) = &s.from {
        println!("from     {f}");
    }
    println!("date     {}", s.date.as_deref().unwrap_or("-"));
    println!("subject  {}", s.subject);
    for a in &d.attachments {
        println!("attach   [{}] {} ({}, {} B)", a.index, a.name.as_deref().unwrap_or("-"), a.mime, a.size);
    }
    println!("\n{}", d.text.trim_end());
    if !d.cut.is_empty() || d.truncated {
        let mut what = d.cut.join(", ");
        if d.truncated {
            what.push_str(if what.is_empty() { "the rest" } else { ", the rest" });
        }
        println!("\n[{what} hidden; --full shows everything]");
    }
}

pub fn brief(b: &zack_engine::Brief) {
    if !b.instructions.trim().is_empty() {
        println!("instructions: {}", b.instructions.lines().next().unwrap_or(""));
    }
    for e in &b.sync_errors {
        println!("sync error: {e}");
    }
    println!("unread: {}", b.unread);
    if !b.personal.is_empty() {
        println!("\nfrom people");
        messages(&b.personal);
    }
    for (title, groups) in [("lists", &b.lists), ("notifications", &b.automated)] {
        if !groups.is_empty() {
            println!("\n{title}");
            for g in groups {
                println!("{:>4}  {:<40} {}", g.unread, trunc(&g.from, 40), trunc(&g.latest, 60));
            }
        }
    }
    if !b.needs_reply.is_empty() {
        println!("\nneeds your reply");
        messages(&b.needs_reply);
    }
    println!("\n{} waiting on others · cursor {}", b.waiting, b.cursor);
}
