//! Agent toolset: queries and bulk selection, counts, the change feed, digested bodies and a
//! one-call briefing. Everything an agent needs in few calls and little output.

use std::time::{Duration, Instant};

use serde::Serialize;
use zack_core::model::{Flags, MessageId, MessageSummary};
use zack_core::{Error, Result};
use zack_store::{FollowUp, ListQuery};

use crate::{Actor, Engine, Permission};

/// Most messages one bulk action selects by query (more needs a narrower query or `--limit`).
pub const SELECT_CAP: usize = 5000;

/// A message's digested body (see [`zack_mime::digest`]).
#[derive(Debug, Clone, Serialize)]
pub struct Digested {
    #[serde(flatten)]
    pub summary: MessageSummary,
    pub text: String,
    /// What was cut: `quote`, `signature`, `disclaimer`, `footer`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cut: Vec<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<zack_core::model::Attachment>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
}

/// What changed since a cursor.
#[derive(Debug, Clone, Serialize)]
pub struct ChangeFeed {
    /// Pass back as `since` next time.
    pub cursor: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub new: Vec<MessageSummary>,
    /// Messages whose flags changed: (id, flags now).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<(MessageId, Flags)>,
    /// Local ids no longer there (moved or deleted).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<MessageId>,
    /// More changes are waiting: call again with `cursor`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
}

/// One group of unread mail from a sender in a briefing.
#[derive(Debug, Clone, Serialize)]
pub struct SenderGroup {
    pub from: String,
    pub unread: usize,
    pub latest: String,
    /// The newest message, to read or act on.
    pub id: MessageId,
}

#[derive(Debug, Clone, Serialize)]
pub struct Brief {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub instructions: String,
    /// Accounts that failed to sync, with the error.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sync_errors: Vec<String>,
    /// Unread inbox conversations by kind.
    pub unread: serde_json::Value,
    /// Unread mail from people, newest first.
    pub personal: Vec<MessageSummary>,
    /// Unread newsletters and notifications, one row per sender.
    pub lists: Vec<SenderGroup>,
    pub automated: Vec<SenderGroup>,
    /// Conversations waiting for your reply.
    pub needs_reply: Vec<MessageSummary>,
    /// How many of your messages wait on others.
    pub waiting: usize,
    /// For `zack changes --since`.
    pub cursor: i64,
    /// Rows left out to stay within the budget.
    #[serde(skip_serializing_if = "is_zero")]
    pub omitted: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

impl Engine {
    /// Parse a query (see [`zack_store::parse_query`]) on top of `base`. Agents only see
    /// accounts they may read.
    pub fn parse_query(&self, text: &str, base: ListQuery, actor: Actor) -> Result<(ListQuery, String)> {
        let (q, fts) = zack_store::parse_query(text, base, crate::now())?;
        Ok((self.scope(q, actor)?, fts))
    }

    /// Search with the query language.
    pub fn query(&self, text: &str, base: ListQuery, actor: Actor) -> Result<Vec<MessageSummary>> {
        let (q, fts) = self.parse_query(text, base, actor)?;
        if fts.trim().is_empty() { self.store().list(&q) } else { self.store().search(&fts, &q) }
    }

    /// Message ids a query selects, for a bulk action (at most `cap`).
    pub fn select(&self, text: &str, base: ListQuery, actor: Actor, cap: usize) -> Result<Vec<MessageId>> {
        if text.trim().is_empty() && base.folder.is_none() && base.tag.is_none() {
            return Err(Error::config("an empty query would select everything; say what to select"));
        }
        let (q, fts) = self.parse_query(text, base, actor)?;
        self.store().select_ids(&fts, &q, cap.clamp(1, SELECT_CAP * 4))
    }

    /// How many messages match, optionally grouped by `from`, `kind`, `account`, `folder`, `tag`
    /// or `day`: (group, messages, unread).
    pub fn count(
        &self,
        text: &str,
        base: ListQuery,
        by: Option<&str>,
        limit: usize,
        actor: Actor,
    ) -> Result<Vec<(String, i64, i64)>> {
        let (q, fts) = self.parse_query(text, base, actor)?;
        self.store().count(&fts, &q, by, limit)
    }

    /// A message's text without quotes, signatures, disclaimers and list footers, cut to
    /// `max_chars` (0: no limit).
    pub async fn read_digest(
        &self,
        id: MessageId,
        mark_seen: bool,
        max_chars: usize,
        actor: Actor,
    ) -> Result<Digested> {
        self.permits(actor, &self.message_account(id)?, Permission::Read)?;
        let d = self.read(id, mark_seen).await?;
        let dg = zack_mime::digest_mail(&d.summary.subject, &d.text);
        let (text, truncated) = cut(&dg.text, max_chars);
        Ok(Digested { summary: d.summary, text, cut: dg.cut, attachments: d.attachments, truncated })
    }

    /// The conversation with every message's digested text, oldest first (bodies fetched when
    /// needed). `max_chars` caps each message.
    pub async fn thread_digest(&self, id: MessageId, max_chars: usize, actor: Actor) -> Result<Vec<Digested>> {
        self.permits(actor, &self.message_account(id)?, Permission::Read)?;
        let mut out = vec![];
        for m in self.thread(id)? {
            out.push(self.read_digest(m.id, false, max_chars, actor).await?);
        }
        Ok(out)
    }

    /// The current change cursor.
    pub fn change_cursor(&self) -> Result<i64> {
        self.store().change_seq()
    }

    /// What changed since `since` (see [`ChangeFeed`]). With `wait`, syncs inboxes and waits
    /// (push where the server has it) until something changes or `wait` passes.
    pub async fn changes(&self, since: i64, limit: usize, wait: Option<Duration>, actor: Actor) -> Result<ChangeFeed> {
        let started = Instant::now();
        loop {
            let feed = self.changes_now(since, limit, actor)?;
            let Some(wait) = wait else { return Ok(feed) };
            if !feed.new.is_empty() || !feed.flags.is_empty() || !feed.removed.is_empty() {
                return Ok(feed);
            }
            let readable = self.readable_accounts(actor);
            for a in &readable {
                let _ = self.sync_folder(a, "inbox").await;
            }
            let feed = self.changes_now(since, limit, actor)?;
            let left = wait.saturating_sub(started.elapsed());
            if !feed.new.is_empty() || !feed.flags.is_empty() || !feed.removed.is_empty() || left.is_zero() {
                return Ok(feed);
            }
            self.watch_inboxes(&readable, left.min(Duration::from_secs(60))).await;
        }
    }

    /// Wait until any of these inboxes changes, or `timeout`. An account that can't be watched
    /// (offline, no push) just waits, so callers that loop never spin.
    pub(crate) async fn watch_inboxes(&self, accounts: &[String], timeout: Duration) {
        let watches = accounts.iter().map(|a| {
            Box::pin(async move {
                if self.watch(a, "inbox", timeout).await.is_err() {
                    tokio::time::sleep(timeout.min(Duration::from_secs(30))).await;
                }
            })
        });
        let watches: Vec<_> = watches.collect();
        if watches.is_empty() {
            tokio::time::sleep(timeout.min(Duration::from_secs(30))).await;
        } else {
            futures::future::select_all(watches).await;
        }
    }

    fn changes_now(&self, since: i64, limit: usize, actor: Actor) -> Result<ChangeFeed> {
        let limit = limit.clamp(1, 2000);
        let (changes, cursor) = self.store().changes_since(since, limit)?;
        let more = changes.len() >= limit;
        let readable = self.readable_accounts(actor);
        let (mut new, mut flags, mut removed) = (vec![], vec![], vec![]);
        // Net effect per message: something added and removed within the window is skipped.
        let gone: std::collections::HashSet<MessageId> =
            changes.iter().filter(|c| c.kind == "removed").map(|c| c.message).collect();
        let mut seen = std::collections::HashSet::new();
        for c in changes.iter().rev() {
            if !seen.insert(c.message) {
                continue;
            }
            match c.kind.as_str() {
                "removed" => removed.push(c.message),
                _ if gone.contains(&c.message) => {}
                kind => {
                    let Some(s) = self.store().summary(c.message)? else { continue };
                    if !readable.contains(&s.account) {
                        continue;
                    }
                    let added = changes.iter().any(|x| x.message == c.message && x.kind == "new");
                    if kind == "new" || added {
                        new.push(s);
                    } else {
                        flags.push((s.id, s.flags));
                    }
                }
            }
        }
        new.reverse();
        flags.reverse();
        removed.reverse();
        Ok(ChangeFeed { cursor, new, flags, removed, more })
    }

    /// Everything to get oriented in one call: instructions, a sync, unread mail (people one by
    /// one, lists and notifications one row per sender) and follow-ups, within roughly
    /// `budget` tokens of JSON.
    pub async fn brief(&self, budget: usize, sync: bool, actor: Actor) -> Result<Brief> {
        let mut sync_errors = vec![];
        if sync {
            // What a briefing needs fresh: inboxes (new mail) and sent (your replies), every
            // account at once. The rest syncs in the background or with `zack sync`.
            let jobs = self.readable_accounts(actor).into_iter().map(|a| async move {
                let mut errors = vec![];
                for folder in ["inbox", "sent"] {
                    if let Err(e) = self.sync_folder(&a, folder).await
                        && e.kind != zack_core::error::ErrorKind::NotFound
                    {
                        errors.push(e.message);
                    }
                }
                (a, errors)
            });
            for (a, errors) in futures::future::join_all(jobs).await {
                if !errors.is_empty() {
                    sync_errors.push(format!("{a}: {}", errors.join("; ")));
                }
            }
        }
        let base = ListQuery { limit: 1000, threads: true, ..Default::default() };
        let unread = self.query("in:inbox is:unread", base, actor)?;
        let mut personal = vec![];
        let (mut lists, mut automated): (Vec<SenderGroup>, Vec<SenderGroup>) = (vec![], vec![]);
        let mut counts = std::collections::BTreeMap::<String, usize>::new();
        for m in unread {
            let kind = m.kind.clone().unwrap_or_else(|| "personal".into());
            *counts.entry(kind.clone()).or_default() += 1;
            let groups = match kind.as_str() {
                "list" => &mut lists,
                "automated" => &mut automated,
                _ => {
                    personal.push(m);
                    continue;
                }
            };
            let from = m.from.as_ref().map(|a| a.to_string()).unwrap_or_default();
            match groups.iter_mut().find(|g| g.from == from) {
                Some(g) => g.unread += 1,
                None => groups.push(SenderGroup { from, unread: 1, latest: m.subject.clone(), id: m.id }),
            }
        }
        lists.sort_by_key(|g| std::cmp::Reverse(g.unread));
        automated.sort_by_key(|g| std::cmp::Reverse(g.unread));
        let needs_reply = self.followups(FollowUp::NeedsReply, None, 3, actor)?;
        let waiting = self.followups(FollowUp::Waiting, None, 3, actor)?.len();
        let mut b = Brief {
            instructions: self.instructions(),
            sync_errors,
            unread: serde_json::to_value(&counts).unwrap_or_default(),
            personal,
            lists,
            automated,
            needs_reply,
            waiting,
            cursor: self.change_cursor()?,
            omitted: 0,
        };
        // Fit the budget: trim the longest lists first, keeping at least a few rows of each.
        let size = |b: &Brief| serde_json::to_string(b).map_or(0, |s| s.len() / 4);
        while size(&b) > budget.max(200) {
            let longest = [b.personal.len(), b.needs_reply.len(), b.lists.len(), b.automated.len()];
            let (i, n) = longest.iter().enumerate().max_by_key(|(_, n)| **n).map(|(i, n)| (i, *n)).unwrap_or((0, 0));
            if n <= 3 {
                break;
            }
            match i {
                0 => b.personal.truncate(n - 1),
                1 => b.needs_reply.truncate(n - 1),
                2 => b.lists.truncate(n - 1),
                _ => b.automated.truncate(n - 1),
            }
            b.omitted += 1;
        }
        Ok(b)
    }
}

/// At most `max` characters (0: all), cut at a line or word boundary when possible.
pub(crate) fn cut(text: &str, max: usize) -> (String, bool) {
    if max == 0 || text.chars().count() <= max {
        return (text.to_string(), false);
    }
    let head: String = text.chars().take(max).collect();
    let at = head.rfind('\n').filter(|i| *i > max / 2).or_else(|| head.rfind(' ').filter(|i| *i > max / 2));
    let mut out = at.map(|i| head[..i].to_string()).unwrap_or(head);
    out.push_str(" …");
    (out, true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn cut_at_boundaries() {
        assert_eq!(super::cut("hello world", 0), ("hello world".into(), false));
        assert_eq!(super::cut("hello world again", 13), ("hello world …".into(), true));
    }
}
