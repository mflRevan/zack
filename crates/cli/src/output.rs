use serde::Serialize;
use zack_core::Error;
use zack_core::Result;
use zack_core::config::AccountConfig;
use zack_core::error::ErrorKind;
use zack_core::model::{Draft, Folder, MessageDetail, MessageSummary};
use zack_engine::SyncReport;

pub struct Out {
    json: bool,
}

impl Out {
    pub fn new(json: bool) -> Self {
        Self { json }
    }

    pub fn print<T: Serialize>(&self, v: &T, human: impl FnOnce(&T)) -> Result<()> {
        if self.json {
            println!("{}", serde_json::to_string(v).map_err(|e| Error::other(e.to_string()))?);
        } else {
            human(v);
        }
        Ok(())
    }

    pub fn is_json(&self) -> bool {
        self.json
    }

    pub fn ok(&self) -> Result<()> {
        self.print(&serde_json::json!({ "ok": true }), |_| println!("ok"))
    }

    pub fn error(&self, e: &Error) {
        if self.json {
            println!("{}", serde_json::json!({ "error": { "kind": e.kind, "message": e.message } }));
        } else {
            eprintln!("error: {}", e.message);
        }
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
