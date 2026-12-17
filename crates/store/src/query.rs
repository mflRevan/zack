//! Read-side queries: listing, full-text search, folder overview, message detail.

use rusqlite::{OptionalExtension, Row, params_from_iter, types::Value};
use zack_core::Result;
use zack_core::model::{Address, Flags, Folder, FolderRole, MessageDetail, MessageSummary, rfc3339};

use crate::{Store, se};

#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    pub account: Option<String>,
    /// Folder path or role (`inbox`, `sent`, ...). Applies across accounts when `account` is unset.
    pub folder: Option<String>,
    pub unread: bool,
    pub flagged: bool,
    pub limit: usize,
    pub offset: usize,
    /// One row per conversation (its newest message), with `thread_size` set.
    pub threads: bool,
    /// Only conversations with this tag.
    pub tag: Option<String>,
    /// Only conversations snoozed right now (otherwise the inbox hides them).
    pub snoozed: bool,
}

const SUMMARY_COLS: &str = "m.id, f.account, f.path, m.subject, m.from_json, m.to_json, m.date,
     m.flags, m.has_attachments, m.size, m.preview,
     (SELECT group_concat(tt.tag, char(31)) FROM thread_tags tt
       WHERE tt.account = f.account AND tt.thread_key = m.thread_key),
     (SELECT s.note IS NOT NULL FROM thread_state s WHERE s.account = f.account AND s.thread_key = m.thread_key),
     (SELECT s.snooze_until FROM thread_state s WHERE s.account = f.account AND s.thread_key = m.thread_key
       AND s.snooze_until > unixepoch())";

/// Snoozed right now (hidden from the inbox until then).
const SNOOZED: &str = "EXISTS (SELECT 1 FROM thread_state s WHERE s.account = f.account
     AND s.thread_key = m.thread_key AND s.snooze_until > unixepoch())";

/// Size of the message's conversation within its account (copies of one message count once).
const THREAD_SIZE: &str = "(SELECT COUNT(DISTINCT COALESCE(t.message_id, t.id)) FROM messages t
     JOIN folders tf ON tf.id = t.folder_id WHERE t.thread_key = m.thread_key AND tf.account = f.account)";

/// Hides an all-mail folder's copy of a message that also sits in another folder of the account
/// (Gmail: All Mail repeats Inbox, Sent, ...). What remains of All Mail is the archive.
pub(crate) const NOT_A_COPY: &str = " AND NOT (f.role = 'all' AND m.message_id IS NOT NULL AND EXISTS (
     SELECT 1 FROM messages o JOIN folders fo ON fo.id = o.folder_id
     WHERE o.message_id = m.message_id AND fo.account = f.account AND fo.role != 'all'))";

fn summary(r: &Row<'_>) -> rusqlite::Result<MessageSummary> {
    let from: Option<String> = r.get(4)?;
    let to: String = r.get(5)?;
    Ok(MessageSummary {
        id: r.get(0)?,
        account: r.get(1)?,
        folder: r.get(2)?,
        subject: r.get(3)?,
        from: from.and_then(|j| serde_json::from_str::<Address>(&j).ok()),
        to: serde_json::from_str(&to).unwrap_or_default(),
        date: r.get::<_, Option<i64>>(6)?.map(rfc3339),
        flags: Flags(r.get(7)?),
        has_attachments: r.get(8)?,
        size: r.get(9)?,
        preview: r.get(10)?,
        tags: r
            .get::<_, Option<String>>(11)?
            .map(|t| {
                let mut v: Vec<String> = t.split('\u{1f}').map(str::to_string).collect();
                v.sort();
                v
            })
            .unwrap_or_default(),
        note: r.get::<_, Option<bool>>(12)?.unwrap_or(false),
        snoozed_until: r.get::<_, Option<i64>>(13)?.map(rfc3339),
        thread_size: r.get::<_, Option<u32>>(14)?.unwrap_or(0),
    })
}

impl Store {
    /// Build `WHERE` clauses shared by list and search.
    fn filters(&self, q: &ListQuery, sql: &mut String, args: &mut Vec<Value>) -> Result<bool> {
        if let Some(acc) = &q.account {
            sql.push_str(" AND f.account = ?");
            args.push(Value::Text(acc.clone()));
        }
        if let Some(folder) = &q.folder {
            let ids = self.resolve_folders(q.account.as_deref(), folder)?;
            if ids.is_empty() {
                return Ok(false);
            }
            let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND m.folder_id IN ({list})"));
        }
        if q.unread {
            sql.push_str(" AND (m.flags & 1) = 0");
        }
        if q.flagged {
            sql.push_str(" AND (m.flags & 4) != 0");
        }
        if let Some(tag) = &q.tag {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM thread_tags tt WHERE tt.account = f.account
                   AND tt.thread_key = m.thread_key AND tt.tag = ?)",
            );
            args.push(Value::Text(tag.clone()));
        }
        if q.snoozed {
            sql.push_str(&format!(" AND {SNOOZED}"));
        } else if q.folder.as_deref().is_some_and(|f| f.eq_ignore_ascii_case("inbox")) {
            sql.push_str(&format!(" AND NOT {SNOOZED}"));
        }
        sql.push_str(NOT_A_COPY);
        Ok(true)
    }

    fn resolve_folders(&self, account: Option<&str>, folder: &str) -> Result<Vec<i64>> {
        let accounts: Vec<String> = match account {
            Some(a) => vec![a.to_string()],
            None => {
                let mut v: Vec<String> = self.folder_refs(None)?.into_iter().map(|f| f.account).collect();
                v.dedup();
                v
            }
        };
        let mut ids = Vec::new();
        for a in accounts {
            if let Some(f) = self.find_folder(&a, folder)? {
                ids.push(f.id);
            }
        }
        Ok(ids)
    }

    pub fn list(&self, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        let mut filter = String::new();
        let mut args = Vec::new();
        if !self.filters(q, &mut filter, &mut args)? {
            return Ok(vec![]);
        }
        let mut sql = if q.threads {
            // Newest message of each conversation that has one in the filtered set.
            format!(
                "SELECT {SUMMARY_COLS}, {THREAD_SIZE} FROM messages m JOIN folders f ON f.id = m.folder_id
                 WHERE m.id IN (
                   SELECT id FROM (
                     SELECT m.id, ROW_NUMBER() OVER (PARTITION BY m.thread_key ORDER BY m.date DESC, m.id DESC) rn
                     FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1 {filter}
                   ) WHERE rn = 1)"
            )
        } else {
            format!("SELECT {SUMMARY_COLS}, NULL FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1 {filter}")
        };
        // In the inbox, a conversation back from snooze sorts by when it came back.
        let order = if q.folder.as_deref().is_some_and(|f| f.eq_ignore_ascii_case("inbox")) {
            "max(COALESCE(m.date, 0), COALESCE((SELECT s.snooze_until FROM thread_state s WHERE s.account = f.account
               AND s.thread_key = m.thread_key AND s.snooze_until <= unixepoch()), 0)) DESC, m.id DESC"
        } else {
            "m.date DESC, m.id DESC"
        };
        sql.push_str(&format!(" ORDER BY {order} LIMIT ? OFFSET ?"));
        args.push(Value::Integer(limit(q.limit)));
        args.push(Value::Integer(q.offset as i64));
        self.run(&sql, args)
    }

    /// Full-text search. Supports `from:`/`to:` (addresses) and `subject:` prefixes, `OR`,
    /// and prefix matching on every term.
    pub fn search(&self, text: &str, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        let Some(fts) = fts_query(text) else {
            return self.list(q);
        };
        let mut sql = format!(
            "SELECT {SUMMARY_COLS}, NULL FROM fts JOIN messages m ON m.id = fts.rowid
             JOIN folders f ON f.id = m.folder_id WHERE fts MATCH ?"
        );
        let mut args = vec![Value::Text(fts)];
        if !self.filters(q, &mut sql, &mut args)? {
            return Ok(vec![]);
        }
        sql.push_str(" ORDER BY bm25(fts, 5.0, 3.0, 1.0), m.date DESC LIMIT ? OFFSET ?");
        args.push(Value::Integer(limit(q.limit)));
        args.push(Value::Integer(q.offset as i64));
        self.run(&sql, args)
    }

    fn run(&self, sql: &str, args: Vec<Value>) -> Result<Vec<MessageSummary>> {
        let mut st = self.conn.prepare_cached(sql).map_err(se)?;
        st.query_map(params_from_iter(args), summary).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    pub fn folders(&self, account: Option<&str>) -> Result<Vec<Folder>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT f.account, f.path, f.role, f.synced_at, COUNT(m.id),
                        COALESCE(SUM((m.flags & 1) = 0), 0)
                 FROM folders f LEFT JOIN messages m ON m.folder_id = f.id
                 WHERE ?1 IS NULL OR f.account = ?1
                 GROUP BY f.id ORDER BY f.account, f.role = 'other', f.path",
            )
            .map_err(se)?;
        st.query_map([account], |r| {
            Ok(Folder {
                account: r.get(0)?,
                path: r.get(1)?,
                role: FolderRole::parse(&r.get::<_, String>(2)?).unwrap_or_default(),
                synced_at: r.get(3)?,
                total: r.get(4)?,
                unread: r.get(5)?,
            })
        })
        .map_err(se)?
        .collect::<rusqlite::Result<_>>()
        .map_err(se)
    }

    pub fn summary(&self, id: i64) -> Result<Option<MessageSummary>> {
        let sql = format!(
            "SELECT {SUMMARY_COLS}, {THREAD_SIZE} FROM messages m JOIN folders f ON f.id = m.folder_id WHERE m.id = ?1"
        );
        self.conn.query_row(&sql, [id], summary).optional().map_err(se)
    }

    /// The whole conversation `id` belongs to (same account, any folder), oldest first.
    pub fn thread(&self, id: i64) -> Result<Vec<MessageSummary>> {
        let sql = format!(
            "SELECT {SUMMARY_COLS}, NULL FROM messages m JOIN folders f ON f.id = m.folder_id
             WHERE m.thread_key = (SELECT thread_key FROM messages WHERE id = ?1)
               AND f.account = (SELECT f2.account FROM messages m2 JOIN folders f2 ON f2.id = m2.folder_id WHERE m2.id = ?1)
               {NOT_A_COPY}
             ORDER BY m.date ASC, m.id ASC"
        );
        let mut st = self.conn.prepare_cached(&sql).map_err(se)?;
        st.query_map([id], summary).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// Full detail parsed from the stored raw message (header-only if the body
    /// has not been fetched yet; see [`crate::MessageRef::complete`]).
    pub fn detail(&self, id: i64) -> Result<Option<MessageDetail>> {
        let Some(summary) = self.summary(id)? else { return Ok(None) };
        let Some(raw) = self.raw(id)? else {
            // Body not cached: what the index knows.
            let cc: Option<String> =
                self.conn.query_row("SELECT cc_json FROM messages WHERE id = ?1", [id], |r| r.get(0)).map_err(se)?;
            let text = summary.preview.clone();
            return Ok(Some(MessageDetail {
                summary,
                cc: cc.and_then(|c| serde_json::from_str(&c).ok()).unwrap_or_default(),
                reply_to: vec![],
                message_id: None,
                in_reply_to: None,
                references: vec![],
                text,
                has_html: false,
                attachments: vec![],
            }));
        };
        let p = zack_mime::parse(&raw);
        Ok(Some(MessageDetail {
            summary,
            cc: p.cc,
            reply_to: p.reply_to,
            message_id: p.message_id,
            in_reply_to: p.in_reply_to,
            references: p.references,
            text: p.text,
            has_html: p.has_html,
            attachments: p.attachments,
        }))
    }
}

fn limit(l: usize) -> i64 {
    if l == 0 { 50 } else { l.min(1000) as i64 }
}

/// Translate a user/agent query into safe FTS5 syntax. Every term is quoted (so stray
/// punctuation can never cause a syntax error) and prefix-matched.
pub(crate) fn fts_query(input: &str) -> Option<String> {
    let mut parts = Vec::new();
    for tok in input.split_whitespace() {
        if tok == "OR" || tok == "AND" || tok == "NOT" {
            parts.push(tok.to_string());
            continue;
        }
        let (col, term) = match tok.split_once(':') {
            Some(("from" | "to" | "cc", t)) => (Some("addrs"), t),
            Some(("subject", t)) => (Some("subject"), t),
            Some(("body", t)) => (Some("body"), t),
            _ => (None, tok),
        };
        if term.is_empty() {
            continue;
        }
        let quoted = format!("\"{}\"*", term.replace('"', "\"\""));
        parts.push(match col {
            Some(c) => format!("{c} : {quoted}"),
            None => quoted,
        });
    }
    // Drop dangling operators.
    while parts.first().is_some_and(|p| matches!(p.as_str(), "OR" | "AND" | "NOT")) {
        parts.remove(0);
    }
    while parts.last().is_some_and(|p| matches!(p.as_str(), "OR" | "AND" | "NOT")) {
        parts.pop();
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}
