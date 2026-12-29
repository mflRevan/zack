//! Read-side queries: listing, full-text search, folder overview, message detail.

use rusqlite::{OptionalExtension, Row, params_from_iter, types::Value};
use zack_core::Result;
use zack_core::model::{Address, Flags, Folder, FolderRole, MessageDetail, MessageSummary, rfc3339};

use crate::agentic::MACHINE_SENDER;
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
    /// Any of these accounts (in addition to `account`).
    pub accounts: Vec<String>,
    /// Any of these folders (paths or roles), in addition to `folder`.
    pub folders: Vec<String>,
    /// Only read messages.
    pub read: bool,
    pub has_attachment: bool,
    /// `personal`, `list`, `automated`: any of `kinds`, none of `not_kinds`.
    pub kinds: Vec<String>,
    pub not_kinds: Vec<String>,
    /// Conversations with none of these tags.
    pub not_tags: Vec<String>,
    /// Unix seconds: sent before / after.
    pub before: Option<i64>,
    pub after: Option<i64>,
    /// The sender is (not) someone you have written to.
    pub known: Option<bool>,
    /// Folders (paths or roles) to leave out.
    pub not_folders: Vec<String>,
    /// Only these messages (a custom inbox's members).
    pub ids: Option<Vec<i64>>,
}

const SUMMARY_COLS: &str = "m.id, f.account, f.path, m.subject, m.from_json, m.to_json, m.date,
     m.flags, m.has_attachments, m.size, m.preview,
     (SELECT group_concat(tt.tag, char(31)) FROM thread_tags tt
       WHERE tt.account = f.account AND tt.thread_key = m.thread_key),
     (SELECT s.note IS NOT NULL FROM thread_state s WHERE s.account = f.account AND s.thread_key = m.thread_key),
     (SELECT s.snooze_until FROM thread_state s WHERE s.account = f.account AND s.thread_key = m.thread_key
       AND s.snooze_until > unixepoch()),
     COALESCE(m.kind, CASE WHEN m.unsubscribe IS NOT NULL THEN 'list'
                           WHEN m.bulk = 1 OR KIND_MACHINE THEN 'automated' ELSE 'personal' END),
     EXISTS (SELECT 1 FROM contacts c WHERE c.account = f.account
             AND c.email = lower(json_extract(m.from_json, '$.email'))),
     (SELECT t.actor || char(31) || t.at || char(31) || COALESCE(t.changeset, '') FROM agent_touch t
       WHERE t.account = f.account AND t.thread_key = m.thread_key),
     m.invite,
     EXISTS (SELECT 1 FROM messages x JOIN folders fx ON fx.id = x.folder_id
       WHERE x.thread_key = m.thread_key AND fx.account = f.account AND fx.role = 'sent' AND x.date < m.date
         AND f.role != 'sent')";

/// The message's kind as SQL (see `SUMMARY_COLS`).
pub(crate) fn kind_sql() -> &'static str {
    static KIND: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    KIND.get_or_init(|| {
        format!(
            "COALESCE(m.kind, CASE WHEN m.unsubscribe IS NOT NULL THEN 'list'
                                   WHEN m.bulk = 1 OR {MACHINE_SENDER} THEN 'automated' ELSE 'personal' END)"
        )
    })
}

fn summary_cols() -> &'static str {
    static COLS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    COLS.get_or_init(|| SUMMARY_COLS.replace("KIND_MACHINE", MACHINE_SENDER))
}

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
        kind: r.get(14)?,
        known: r.get(15)?,
        touched: r.get::<_, Option<String>>(16)?.and_then(|t| {
            let mut p = t.split('\u{1f}');
            Some(zack_core::model::Touched {
                by: p.next()?.to_string(),
                at: rfc3339(p.next()?.parse().ok()?),
                changeset: p.next().and_then(|c| c.parse().ok()),
            })
        }),
        invite: r.get::<_, Option<bool>>(17)?.unwrap_or(false),
        reply_to_me: r.get::<_, Option<bool>>(18)?.unwrap_or(false),
        thread_size: r.get::<_, Option<u32>>(19)?.unwrap_or(0),
    })
}

impl Store {
    /// Build `WHERE` clauses shared by list and search.
    fn filters(&self, q: &ListQuery, sql: &mut String, args: &mut Vec<Value>) -> Result<bool> {
        if let Some(ids) = &q.ids {
            if ids.is_empty() {
                return Ok(false);
            }
            // Bound as one JSON value: the statement stays the same (and cached) for any number.
            sql.push_str(" AND m.id IN (SELECT value FROM json_each(?))");
            args.push(Value::Text(format!("[{}]", ids.iter().map(i64::to_string).collect::<Vec<_>>().join(","))));
        }
        let accounts: Vec<&String> = q.account.iter().chain(&q.accounts).collect();
        if !accounts.is_empty() {
            sql.push_str(&format!(" AND f.account IN ({})", vec!["?"; accounts.len()].join(",")));
            args.extend(accounts.iter().map(|a| Value::Text((*a).clone())));
        }
        let folders: Vec<&String> = q.folder.iter().chain(&q.folders).collect();
        if !folders.is_empty() {
            let mut ids = vec![];
            for folder in &folders {
                ids.extend(self.resolve_folders(q.account.as_deref(), folder)?);
            }
            if ids.is_empty() {
                return Ok(false);
            }
            let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
            sql.push_str(&format!(" AND m.folder_id IN ({list})"));
        }
        for folder in &q.not_folders {
            let ids = self.resolve_folders(q.account.as_deref(), folder)?;
            if !ids.is_empty() {
                let list = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
                sql.push_str(&format!(" AND m.folder_id NOT IN ({list})"));
            }
        }
        if q.unread {
            sql.push_str(" AND (m.flags & 1) = 0");
        }
        if q.read {
            sql.push_str(" AND (m.flags & 1) != 0");
        }
        if q.has_attachment {
            sql.push_str(" AND m.has_attachments = 1");
        }
        if !q.kinds.is_empty() || !q.not_kinds.is_empty() {
            let kind = kind_sql();
            if !q.kinds.is_empty() {
                sql.push_str(&format!(" AND {kind} IN ({})", vec!["?"; q.kinds.len()].join(",")));
                args.extend(q.kinds.iter().map(|k| Value::Text(k.clone())));
            }
            if !q.not_kinds.is_empty() {
                sql.push_str(&format!(" AND {kind} NOT IN ({})", vec!["?"; q.not_kinds.len()].join(",")));
                args.extend(q.not_kinds.iter().map(|k| Value::Text(k.clone())));
            }
        }
        if let Some(b) = q.before {
            sql.push_str(" AND m.date < ?");
            args.push(Value::Integer(b));
        }
        if let Some(a) = q.after {
            sql.push_str(" AND m.date >= ?");
            args.push(Value::Integer(a));
        }
        if let Some(k) = q.known {
            sql.push_str(if k { " AND " } else { " AND NOT " });
            sql.push_str(
                "EXISTS (SELECT 1 FROM contacts c WHERE c.account = f.account
                 AND c.email = lower(json_extract(m.from_json, '$.email')))",
            );
        }
        for tag in &q.not_tags {
            sql.push_str(
                " AND NOT EXISTS (SELECT 1 FROM thread_tags tt WHERE tt.account = f.account
                   AND tt.thread_key = m.thread_key AND tt.tag = ?)",
            );
            args.push(Value::Text(tag.clone()));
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
        } else if q.folder.iter().chain(&q.folders).any(|f| f.eq_ignore_ascii_case("inbox")) {
            // However the inbox is asked for (folder or `in:inbox`), snoozed mail is out of it.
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
        let cols = summary_cols();
        let mut filter = String::new();
        let mut args = Vec::new();
        if !self.filters(q, &mut filter, &mut args)? {
            return Ok(vec![]);
        }
        let mut sql = if q.threads {
            // Newest message of each conversation that has one in the filtered set.
            format!(
                "SELECT {cols}, {THREAD_SIZE} FROM messages m JOIN folders f ON f.id = m.folder_id
                 WHERE m.id IN (
                   SELECT id FROM (
                     SELECT m.id, ROW_NUMBER() OVER (PARTITION BY m.thread_key ORDER BY m.date DESC, m.id DESC) rn
                     FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1 {filter}
                   ) WHERE rn = 1)"
            )
        } else {
            format!("SELECT {cols}, NULL FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1 {filter}")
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

    /// How many conversations match, and how many of them have unread mail among the matches.
    pub fn count_threads(&self, q: &ListQuery) -> Result<(usize, usize)> {
        let mut sql = "SELECT COUNT(DISTINCT m.thread_key),
                    COUNT(DISTINCT CASE WHEN (m.flags & 1) = 0 THEN m.thread_key END)
             FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1"
            .to_string();
        let mut args = Vec::new();
        if !self.filters(q, &mut sql, &mut args)? {
            return Ok((0, 0));
        }
        let mut st = self.conn.prepare_cached(&sql).map_err(se)?;
        st.query_row(params_from_iter(args), |r| Ok((r.get::<_, i64>(0)? as usize, r.get::<_, i64>(1)? as usize)))
            .map_err(se)
    }

    /// Full-text search. Supports `from:`/`to:` (addresses) and `subject:` prefixes, `OR`,
    /// and prefix matching on every term.
    pub fn search(&self, text: &str, q: &ListQuery) -> Result<Vec<MessageSummary>> {
        let Some(t) = text_match(text) else {
            return self.list(q);
        };
        let cols = summary_cols();
        let mut sql = format!("SELECT {cols}, NULL FROM {} WHERE {}", t.from, t.cond);
        let mut args = t.args;
        if !self.filters(q, &mut sql, &mut args)? {
            return Ok(vec![]);
        }
        sql.push_str(if t.ranked {
            " ORDER BY bm25(fts, 5.0, 3.0, 1.0), m.date DESC LIMIT ? OFFSET ?"
        } else {
            " ORDER BY m.date DESC, m.id DESC LIMIT ? OFFSET ?"
        });
        args.push(Value::Integer(limit(q.limit)));
        args.push(Value::Integer(q.offset as i64));
        self.run(&sql, args)
    }

    /// Ids of every message matching (newest first, at most `cap`): what bulk actions act on.
    pub fn select_ids(&self, text: &str, q: &ListQuery, cap: usize) -> Result<Vec<i64>> {
        let (mut sql, mut args) = match text_match(text) {
            Some(t) => (format!("SELECT m.id FROM {} WHERE {}", t.from, t.cond), t.args),
            None => ("SELECT m.id FROM messages m JOIN folders f ON f.id = m.folder_id WHERE 1".to_string(), vec![]),
        };
        if !self.filters(q, &mut sql, &mut args)? {
            return Ok(vec![]);
        }
        sql.push_str(" ORDER BY m.date DESC, m.id DESC LIMIT ?");
        args.push(Value::Integer(cap as i64));
        let mut st = self.conn.prepare_cached(&sql).map_err(se)?;
        st.query_map(params_from_iter(args), |r| r.get(0)).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// How many messages match, optionally grouped (`from`, `kind`, `account`, `folder`, `tag`,
    /// `day`, `thread`). Returns (group, messages, unread), largest first.
    pub fn count(&self, text: &str, q: &ListQuery, by: Option<&str>, limit: usize) -> Result<Vec<(String, i64, i64)>> {
        let group = match by {
            None => "'all'".to_string(),
            Some("from") => "lower(json_extract(m.from_json, '$.email'))".into(),
            Some("kind") => kind_sql().to_string(),
            Some("account") => "f.account".into(),
            Some("folder") => "f.account || ':' || f.path".into(),
            Some("day") => "date(m.date, 'unixepoch')".into(),
            Some("tag") => "COALESCE(tt.tag, '(none)')".into(),
            Some(other) => {
                return Err(zack_core::Error::config(format!(
                    "can't group by {other:?}: use from, kind, account, folder, tag or day"
                )));
            }
        };
        let tag_join = if by == Some("tag") {
            " LEFT JOIN thread_tags tt ON tt.account = f.account AND tt.thread_key = m.thread_key"
        } else {
            ""
        };
        let (mut sql, mut args) = match text_match(text) {
            Some(t) => (
                format!("SELECT {group}, COUNT(*), SUM((m.flags & 1) = 0) FROM {}{tag_join} WHERE {}", t.from, t.cond),
                t.args,
            ),
            None => (
                format!(
                    "SELECT {group}, COUNT(*), SUM((m.flags & 1) = 0) FROM messages m
                     JOIN folders f ON f.id = m.folder_id{tag_join} WHERE 1"
                ),
                vec![],
            ),
        };
        if !self.filters(q, &mut sql, &mut args)? {
            return Ok(if by.is_none() { vec![("all".into(), 0, 0)] } else { vec![] });
        }
        sql.push_str(" GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT ?");
        args.push(Value::Integer(limit.max(1) as i64));
        let mut st = self.conn.prepare_cached(&sql).map_err(se)?;
        let rows: Vec<(Option<String>, i64, Option<i64>)> = st
            .query_map(params_from_iter(args), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)?;
        let mut out: Vec<(String, i64, i64)> =
            rows.into_iter().map(|(g, n, u)| (g.unwrap_or_else(|| "(none)".into()), n, u.unwrap_or(0))).collect();
        if by.is_none() && out.is_empty() {
            out.push(("all".into(), 0, 0));
        }
        Ok(out)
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
        let cols = summary_cols();
        let sql = format!(
            "SELECT {cols}, {THREAD_SIZE} FROM messages m JOIN folders f ON f.id = m.folder_id WHERE m.id = ?1"
        );
        self.conn.prepare_cached(&sql).map_err(se)?.query_row([id], summary).optional().map_err(se)
    }

    /// The whole conversation `id` belongs to (same account, any folder), oldest first.
    pub fn thread(&self, id: i64) -> Result<Vec<MessageSummary>> {
        let cols = summary_cols();
        let sql = format!(
            "SELECT {cols}, NULL FROM messages m JOIN folders f ON f.id = m.folder_id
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

/// The text part of a query as SQL.
struct TextMatch {
    from: &'static str,
    cond: String,
    args: Vec<Value>,
    /// Matched through the index as a whole, so results can be ranked by relevance.
    ranked: bool,
}

/// Words go to the full-text index in one go. The index keeps all addresses of a message in one
/// column, so `from:` / `to:` also check the right header, and `-word` excludes: those are
/// combined term by term (OR binds weaker than AND, as in the index).
fn text_match(input: &str) -> Option<TextMatch> {
    const JOIN: &str = "messages m JOIN folders f ON f.id = m.folder_id";
    const SENDER: &str = "COALESCE(m.from_json, '')";
    const RECIPIENTS: &str = "m.to_json || COALESCE(m.cc_json, '')";
    let negated = |t: &str| t.len() > 1 && t.starts_with('-');
    let header = |t: &str| {
        let (k, v) = t.trim_start_matches('-').split_once(':')?;
        let col = match k {
            "from" => SENDER,
            "to" | "cc" => RECIPIENTS,
            _ => return None,
        };
        (!v.is_empty()).then(|| (col, v.to_lowercase()))
    };
    let toks: Vec<&str> = input.split_whitespace().collect();
    if !toks.iter().any(|t| negated(t) || header(t).is_some()) {
        return fts_query(input).map(|fts| TextMatch {
            from: "fts JOIN messages m ON m.id = fts.rowid JOIN folders f ON f.id = m.folder_id",
            cond: "fts MATCH ?".into(),
            args: vec![Value::Text(fts)],
            ranked: true,
        });
    }
    let (mut args, mut groups) = (vec![], vec![]);
    for group in toks.split(|t| *t == "OR") {
        let mut conds: Vec<String> = vec![];
        for t in group.iter().filter(|t| !matches!(**t, "AND" | "NOT")) {
            let neg = negated(t);
            let Some(fts) = fts_query(t.strip_prefix('-').filter(|_| neg).unwrap_or(t)) else { continue };
            args.push(Value::Text(fts));
            let mut c = "m.id IN (SELECT rowid FROM fts WHERE fts MATCH ?)".to_string();
            if let Some((col, v)) = header(t) {
                c = format!("({c} AND instr(lower({col}), ?) > 0)");
                args.push(Value::Text(v));
            }
            conds.push(if neg { format!("NOT {c}") } else { c });
        }
        if !conds.is_empty() {
            groups.push(conds.join(" AND "));
        }
    }
    (!groups.is_empty()).then(|| TextMatch {
        from: JOIN,
        cond: format!("({})", groups.join(" OR ")),
        args,
        ranked: false,
    })
}

/// Turn a query into filters and full-text terms. Operators:
///
/// - `in:inbox` (folder path or role), `-in:junk`, `account:work` (repeat for several)
/// - `is:unread`, `is:read`, `is:flagged`, `is:snoozed`, `has:attachment`
/// - `kind:list|automated|personal` (also `-kind:list`), `tag:receipt`, `-tag:done`
/// - `known:yes|no` (you have written to the sender)
/// - `older:30d`, `newer:2w` (m, h, d, w, y), `before:2026-12-01`, `after:2026-11-01`
/// - `from:`, `to:` (also cc), `subject:`, `body:`, words, `OR`, `-word` search the text
///
/// Returns the query (on top of `base`) and the full-text part. Unknown operators are errors,
/// so typos don't silently match everything.
pub fn parse_query(input: &str, base: ListQuery, now: i64) -> Result<(ListQuery, String)> {
    let mut q = base;
    let mut text: Vec<String> = vec![];
    let bad = |m: String| zack_core::Error::config(m);
    for tok in input.split_whitespace() {
        let (neg, body) = match tok.strip_prefix('-') {
            Some(rest) if rest.contains(':') => (true, rest),
            _ => (false, tok),
        };
        let Some((key, val)) = body.split_once(':') else {
            text.push(tok.to_string());
            continue;
        };
        let key_l = key.to_ascii_lowercase();
        const KEYS: [&str; 18] = [
            "from", "to", "cc", "subject", "body", "in", "folder", "account", "acc", "is", "has", "kind", "tag",
            "known", "older", "newer", "before", "after",
        ];
        if val.is_empty() && KEYS.contains(&key_l.as_str()) {
            // Left out, it would match everything (and a bulk action would act on it).
            return Err(bad(format!("{key}: needs a value")));
        }
        if val.is_empty() || val.starts_with("//") || !key.chars().all(|c| c.is_ascii_alphabetic()) {
            text.push(tok.to_string());
            continue;
        }
        let v = val.to_ascii_lowercase();
        match (key_l.as_str(), neg) {
            ("from" | "to" | "cc" | "subject" | "body", _) => {
                text.push(format!("{}{key_l}:{val}", if neg { "-" } else { "" }))
            }
            ("in" | "folder", false) => q.folders.push(val.to_string()),
            ("in" | "folder", true) => q.not_folders.push(val.to_string()),
            ("account" | "acc", false) => q.accounts.push(val.to_string()),
            ("is", false) => match v.as_str() {
                "unread" | "new" => q.unread = true,
                "read" | "seen" => q.read = true,
                "flagged" | "starred" => q.flagged = true,
                "snoozed" => q.snoozed = true,
                _ => return Err(bad(format!("unknown is:{v} (unread, read, flagged, snoozed)"))),
            },
            ("is", true) => match v.as_str() {
                "unread" | "new" => q.read = true,
                "read" | "seen" => q.unread = true,
                _ => return Err(bad(format!("-is:{v} is not supported (use is:read / is:unread)"))),
            },
            ("has", false) => match v.as_str() {
                "attachment" | "attachments" | "file" | "files" => q.has_attachment = true,
                _ => return Err(bad(format!("unknown has:{v} (attachment)"))),
            },
            ("kind", n) => {
                let k = match v.as_str() {
                    "list" | "lists" | "newsletter" | "newsletters" => "list",
                    "automated" | "auto" | "notification" | "notifications" | "robot" => "automated",
                    "personal" | "person" | "human" => "personal",
                    _ => return Err(bad(format!("unknown kind:{v} (personal, list, automated)"))),
                };
                if n { q.not_kinds.push(k.into()) } else { q.kinds.push(k.into()) }
            }
            ("tag", false) => {
                if q.tag.is_none() {
                    q.tag = Some(v)
                } else {
                    return Err(bad("one tag: per query (use -tag: to exclude)".into()));
                }
            }
            ("tag", true) => q.not_tags.push(v),
            ("known", false) => {
                q.known = Some(match v.as_str() {
                    "yes" | "true" | "1" => true,
                    "no" | "false" | "0" => false,
                    _ => return Err(bad(format!("unknown known:{v} (yes, no)"))),
                });
            }
            ("older" | "newer", false) => {
                let secs = duration(&v).ok_or_else(|| bad(format!("can't read {tok:?}: use e.g. 30d, 2w, 6h, 1y")))?;
                if key_l == "older" { q.before = Some(now - secs) } else { q.after = Some(now - secs) }
            }
            ("before" | "after", false) => {
                let at = zack_core::model::parse_when(val, now)
                    .filter(|_| val.len() >= 10)
                    .ok_or_else(|| bad(format!("can't read {tok:?}: use a date like 2026-12-01")))?;
                // A bare date is the start of that day here (as a reminder it means 9 am).
                let at = if val.len() == 10 { at - 9 * 3600 } else { at };
                if key_l == "before" { q.before = Some(at) } else { q.after = Some(at) }
            }
            _ => {
                return Err(bad(format!(
                    "unknown operator {key}: (in, account, is, has, kind, tag, known, older, newer, before, after, from, to, subject, body)"
                )));
            }
        }
    }
    Ok((q, text.join(" ")))
}

/// `30d` → seconds. Units: m (minutes), h, d, w, y.
fn duration(s: &str) -> Option<i64> {
    let unit = s.chars().last()?;
    let n: i64 = s[..s.len() - unit.len_utf8()].parse().ok()?;
    let mult = match unit {
        'm' => 60,
        'h' => 3600,
        'd' => 86_400,
        'w' => 604_800,
        'y' => 365 * 86_400,
        _ => return None,
    };
    (n > 0).then_some(n * mult)
}
