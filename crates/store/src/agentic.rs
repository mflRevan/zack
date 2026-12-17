//! Local state that agents and the user put on mail: tags, notes, snoozes and reminders per
//! conversation, follow-up views, the activity log and per-sender facts (unsubscribe).
//!
//! Conversations are keyed by (account, thread key) rather than message ids: ids change when
//! mail moves between folders or is re-synced; the thread key does not.

use rusqlite::{OptionalExtension, params, params_from_iter, types::Value};
use serde::Serialize;
use zack_core::model::{Address, MessageSummary, rfc3339};
use zack_core::{Error, Result};

use crate::{Store, now, se};

/// A conversation: the account it lives in and its thread key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadRef {
    pub account: String,
    pub key: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ThreadState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// `human` or `agent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snoozed_until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remind_at: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagCount {
    pub tag: String,
    pub conversations: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowUp {
    /// The newest message is from someone else, to you, unanswered.
    NeedsReply,
    /// The newest message is yours, a few days old, and nobody answered.
    Waiting,
}

#[derive(Debug, Clone, Serialize)]
pub struct Activity {
    pub id: i64,
    pub at: String,
    pub actor: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub summary: String,
    pub can_undo: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undone_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Sender {
    pub account: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub messages: u32,
    pub unread: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    /// Looks like a list or machine sender.
    pub bulk: bool,
    /// The newest message offers List-Unsubscribe (`one_click`: RFC 8058 POST).
    pub can_unsubscribe: bool,
    pub one_click: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<String>,
}

/// Sender addresses that are machines, when headers don't say so (mail indexed before list
/// headers were stored).
pub(crate) const MACHINE_SENDER: &str = "(lower(json_extract(m.from_json, '$.email')) GLOB '*no-reply*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*noreply*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*donotreply*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*do-not-reply*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*newsletter*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*notification*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB '*mailer-daemon*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB 'news@*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB 'info@*'
     OR lower(json_extract(m.from_json, '$.email')) GLOB 'marketing@*')";

/// Normalise a tag: trimmed, lower case, spaces as dashes, at most 40 characters.
pub fn clean_tag(t: &str) -> Option<String> {
    let t: String = t.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-");
    let t: String = t.chars().filter(|c| !c.is_control() && *c != ',').take(40).collect();
    (!t.is_empty()).then_some(t)
}

impl Store {
    /// The conversation a message belongs to.
    pub fn thread_ref(&self, id: i64) -> Result<ThreadRef> {
        self.conn
            .query_row(
                "SELECT f.account, m.thread_key FROM messages m JOIN folders f ON f.id = m.folder_id WHERE m.id = ?1",
                [id],
                |r| Ok(ThreadRef { account: r.get(0)?, key: r.get::<_, Option<String>>(1)?.unwrap_or_default() }),
            )
            .optional()
            .map_err(se)?
            .ok_or_else(|| Error::not_found(format!("no message {id}")))
    }

    // ------------------------------------------------------------------ tags

    pub fn add_tags(&mut self, t: &ThreadRef, tags: &[String], origin: &str) -> Result<Vec<String>> {
        let tx = self.conn.transaction().map_err(se)?;
        let mut added = vec![];
        for tag in tags.iter().filter_map(|t| clean_tag(t)) {
            let n = tx
                .execute(
                    "INSERT OR IGNORE INTO thread_tags (account, thread_key, tag, origin, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![t.account, t.key, tag, origin, now()],
                )
                .map_err(se)?;
            if n > 0 {
                added.push(tag);
            }
        }
        tx.commit().map_err(se)?;
        Ok(added)
    }

    pub fn remove_tags(&mut self, t: &ThreadRef, tags: &[String]) -> Result<Vec<String>> {
        let mut removed = vec![];
        for tag in tags.iter().filter_map(|t| clean_tag(t)) {
            let n = self
                .conn
                .execute(
                    "DELETE FROM thread_tags WHERE account = ?1 AND thread_key = ?2 AND tag = ?3",
                    params![t.account, t.key, tag],
                )
                .map_err(se)?;
            if n > 0 {
                removed.push(tag);
            }
        }
        Ok(removed)
    }

    /// Tags in use, with how many conversations carry each (optionally in one account).
    pub fn tags(&self, account: Option<&str>) -> Result<Vec<TagCount>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT tag, COUNT(*) FROM thread_tags WHERE ?1 IS NULL OR account = ?1
                 GROUP BY tag ORDER BY COUNT(*) DESC, tag",
            )
            .map_err(se)?;
        st.query_map([account], |r| Ok(TagCount { tag: r.get(0)?, conversations: r.get(1)? }))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)
    }

    // ------------------------------------------------------------- per thread

    pub fn thread_state(&self, t: &ThreadRef) -> Result<ThreadState> {
        let mut s = self
            .conn
            .query_row(
                "SELECT note, note_origin, note_at, snooze_until, remind_at FROM thread_state
                 WHERE account = ?1 AND thread_key = ?2",
                params![t.account, t.key],
                |r| {
                    Ok(ThreadState {
                        note: r.get(0)?,
                        note_by: r.get(1)?,
                        note_at: r.get::<_, Option<i64>>(2)?.map(rfc3339),
                        snoozed_until: r.get::<_, Option<i64>>(3)?.filter(|u| *u > now()).map(rfc3339),
                        remind_at: r.get::<_, Option<i64>>(4)?.map(rfc3339),
                        tags: vec![],
                    })
                },
            )
            .optional()
            .map_err(se)?
            .unwrap_or_default();
        let mut st = self
            .conn
            .prepare_cached("SELECT tag FROM thread_tags WHERE account = ?1 AND thread_key = ?2 ORDER BY tag")
            .map_err(se)?;
        s.tags = st
            .query_map(params![t.account, t.key], |r| r.get(0))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)?;
        Ok(s)
    }

    fn upsert_state(&self, t: &ThreadRef, set: &str, args: Vec<Value>) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO thread_state (account, thread_key) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                params![t.account, t.key],
            )
            .map_err(se)?;
        let mut all = args;
        all.push(Value::Text(t.account.clone()));
        all.push(Value::Text(t.key.clone()));
        let n = all.len();
        self.conn
            .execute(
                &format!("UPDATE thread_state SET {set} WHERE account = ?{} AND thread_key = ?{}", n - 1, n),
                params_from_iter(all),
            )
            .map_err(se)?;
        Ok(())
    }

    /// Set (or clear, with None) the conversation's note.
    pub fn set_note(&self, t: &ThreadRef, note: Option<&str>, origin: &str) -> Result<()> {
        let note = note.map(str::trim).filter(|n| !n.is_empty());
        match note {
            Some(n) => self.upsert_state(
                t,
                "note = ?1, note_origin = ?2, note_at = ?3",
                vec![Value::Text(n.to_string()), Value::Text(origin.into()), Value::Integer(now())],
            ),
            None => self.upsert_state(t, "note = NULL, note_origin = NULL, note_at = NULL", vec![]),
        }
    }

    /// Hide the conversation from the inbox until `until` (unix seconds), or bring it back.
    pub fn set_snooze(&self, t: &ThreadRef, until: Option<i64>) -> Result<()> {
        self.upsert_state(t, "snooze_until = ?1", vec![until.map_or(Value::Null, Value::Integer)])
    }

    /// Put the conversation on the Waiting list at `at` if nobody answered by then.
    pub fn set_remind(&self, t: &ThreadRef, at: Option<i64>) -> Result<()> {
        self.upsert_state(t, "remind_at = ?1, done_at = NULL", vec![at.map_or(Value::Null, Value::Integer)])
    }

    /// Take the conversation off the follow-up lists (until a newer message arrives).
    pub fn set_done(&self, t: &ThreadRef, done: bool) -> Result<()> {
        self.upsert_state(t, "done_at = ?1", vec![if done { Value::Integer(now()) } else { Value::Null }])
    }

    // -------------------------------------------------------------- follow-ups

    /// Conversations that need a reply from you, or that wait on someone else. `me` maps each
    /// account to its address; `min_age` (seconds) applies to Waiting; `window` (seconds) is
    /// how far back to look.
    pub fn followups(
        &self,
        kind: FollowUp,
        me: &[(String, String)],
        min_age: i64,
        window: i64,
        limit: usize,
    ) -> Result<Vec<MessageSummary>> {
        if me.is_empty() {
            return Ok(vec![]);
        }
        let mut args: Vec<Value> = vec![];
        let values: Vec<String> = me
            .iter()
            .map(|(a, e)| {
                args.push(Value::Text(a.clone()));
                args.push(Value::Text(e.to_lowercase()));
                "(?, ?)".to_string()
            })
            .collect();
        let t = now();
        args.push(Value::Integer(t - window));
        let cond = match kind {
            // Precise on purpose: people you write with, or threads you're in. Agents add the
            // rest (first contact from a person) by tagging the conversation `needs-reply`.
            FollowUp::NeedsReply => "l.sender != me.email AND (l.flags & 2) = 0 AND (
                   EXISTS (SELECT 1 FROM thread_tags tt WHERE tt.account = l.account
                           AND tt.thread_key = l.thread_key AND tt.tag = 'needs-reply')
                   OR (NOT l.bulk AND NOT l.machine AND l.mentions_me
                       AND EXISTS (SELECT 1 FROM messages i JOIN folders fi ON fi.id = i.folder_id
                                   WHERE fi.account = l.account AND fi.role = 'inbox' AND i.thread_key = l.thread_key)
                       AND (EXISTS (SELECT 1 FROM known k WHERE k.account = l.account AND k.address = l.sender)
                            OR EXISTS (SELECT 1 FROM messages x JOIN folders fx ON fx.id = x.folder_id
                                       WHERE fx.account = l.account AND x.thread_key = l.thread_key
                                         AND lower(json_extract(x.from_json, '$.email')) = me.email))))"
                .to_string(),
            FollowUp::Waiting => {
                args.push(Value::Integer(t - min_age));
                args.push(Value::Integer(t));
                "l.sender = me.email AND (l.date <= ? OR COALESCE(st.remind_at, 9e18) <= ?)
                 AND (st.remind_at IS NOT NULL OR NOT l.bulk)"
                    .to_string()
            }
        };
        args.push(Value::Integer(limit.clamp(1, 500) as i64));
        let sql = format!(
            "WITH me(account, email) AS (VALUES {}),
             known(account, address) AS (
               SELECT DISTINCT f.account, lower(json_extract(j.value, '$.email'))
               FROM messages m JOIN folders f ON f.id = m.folder_id, json_each(m.to_json) j
               WHERE f.role = 'sent' AND f.account IN (SELECT account FROM me)
             ),
             latest AS (
               SELECT m.id, f.account, m.thread_key, m.date, m.flags, m.bulk, m.list_checked, {MACHINE_SENDER} AS machine,
                      lower(json_extract(m.from_json, '$.email')) AS sender,
                      (instr(lower(m.to_json || COALESCE(m.cc_json, '')),
                             (SELECT email FROM me WHERE me.account = f.account)) > 0) AS mentions_me,
                      ROW_NUMBER() OVER (PARTITION BY f.account, m.thread_key ORDER BY m.date DESC, m.id DESC) AS rn
               FROM messages m JOIN folders f ON f.id = m.folder_id
               WHERE f.role NOT IN ('trash', 'junk', 'drafts') AND f.account IN (SELECT account FROM me)
                 AND m.date >= ?
             )
             SELECT l.id FROM latest l JOIN me ON me.account = l.account
             LEFT JOIN thread_state st ON st.account = l.account AND st.thread_key = l.thread_key
             WHERE l.rn = 1 AND {cond}
               AND COALESCE(st.done_at, 0) < l.date
               AND COALESCE(st.snooze_until, 0) <= unixepoch()
             ORDER BY l.date DESC LIMIT ?",
            values.join(", ")
        );
        let ids: Vec<i64> = {
            let mut st = self.conn.prepare(&sql).map_err(se)?;
            st.query_map(params_from_iter(args), |r| r.get(0))
                .map_err(se)?
                .collect::<rusqlite::Result<_>>()
                .map_err(se)?
        };
        let mut out = vec![];
        for id in ids {
            if let Some(s) = self.summary(id)? {
                out.push(s);
            }
        }
        Ok(out)
    }

    // ---------------------------------------------------------------- activity

    pub fn log_activity(
        &self,
        actor: &str,
        action: &str,
        account: Option<&str>,
        summary: &str,
        undo: Option<&str>,
    ) -> Result<i64> {
        self.conn
            .query_row(
                "INSERT INTO activity (at, actor, action, account, summary, undo) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 RETURNING id",
                params![now(), actor, action, account, summary, undo],
                |r| r.get(0),
            )
            .map_err(se)
    }

    pub fn activity(&self, limit: usize) -> Result<Vec<Activity>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT id, at, actor, action, account, summary, undo IS NOT NULL AND undone_at IS NULL, undone_at
                 FROM activity ORDER BY at DESC, id DESC LIMIT ?1",
            )
            .map_err(se)?;
        st.query_map([limit.clamp(1, 1000) as i64], |r| {
            Ok(Activity {
                id: r.get(0)?,
                at: rfc3339(r.get(1)?),
                actor: r.get(2)?,
                action: r.get(3)?,
                account: r.get(4)?,
                summary: r.get(5)?,
                can_undo: r.get(6)?,
                undone_at: r.get::<_, Option<i64>>(7)?.map(rfc3339),
            })
        })
        .map_err(se)?
        .collect::<rusqlite::Result<_>>()
        .map_err(se)
    }

    /// The undo recipe of an entry not undone yet.
    pub fn activity_undo(&self, id: i64) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT undo FROM activity WHERE id = ?1 AND undone_at IS NULL", [id], |r| r.get(0))
            .optional()
            .map_err(se)
            .map(Option::flatten)
    }

    pub fn mark_undone(&self, id: i64) -> Result<()> {
        self.conn.execute("UPDATE activity SET undone_at = ?2 WHERE id = ?1", params![id, now()]).map_err(se)?;
        Ok(())
    }

    // ----------------------------------------------------------------- senders

    /// Who sends you the most mail (inbox, archive and junk), newest first within equal counts.
    pub fn senders(&self, account: Option<&str>, since: i64, limit: usize) -> Result<Vec<Sender>> {
        let sql = format!(
            "WITH m2 AS (
               SELECT f.account, lower(json_extract(m.from_json, '$.email')) AS address,
                      json_extract(m.from_json, '$.name') AS name, m.date, m.flags, m.bulk, m.unsubscribe,
                      m.one_click, {MACHINE_SENDER} AS machine
               FROM messages m JOIN folders f ON f.id = m.folder_id
               WHERE f.role IN ('inbox', 'archive', 'all', 'other', 'junk') AND m.date >= ?2
                 AND (?1 IS NULL OR f.account = ?1) AND m.from_json IS NOT NULL {not_copy}
             )
             SELECT m2.account, m2.address, CASE WHEN COUNT(DISTINCT m2.name) > 1 THEN NULL ELSE max(m2.name) END, COUNT(*), SUM((m2.flags & 1) = 0), max(m2.date),
                    max(m2.bulk OR m2.machine),
                    (SELECT x.unsubscribe FROM m2 x WHERE x.account = m2.account AND x.address = m2.address
                       AND x.unsubscribe IS NOT NULL ORDER BY x.date DESC LIMIT 1),
                    max(m2.one_click),
                    s.proposed_at, s.proposal_reason, s.unsubscribed_at
             FROM m2 LEFT JOIN senders s ON s.account = m2.account AND s.address = m2.address
             WHERE m2.address IS NOT NULL AND m2.address NOT IN (SELECT lower(email) FROM accounts_me)
             GROUP BY m2.account, m2.address
             ORDER BY s.proposed_at IS NULL, COUNT(*) DESC, max(m2.date) DESC
             LIMIT ?3",
            not_copy = crate::query::NOT_A_COPY
        );
        // `accounts_me` is filled by the caller (temp table) so your own address never shows.
        let mut st = self.conn.prepare(&sql).map_err(se)?;
        st.query_map(params![account, since, limit.clamp(1, 500) as i64], |r| {
            let unsub: Option<String> = r.get(7)?;
            Ok(Sender {
                account: r.get(0)?,
                address: r.get(1)?,
                name: r.get(2)?,
                messages: r.get(3)?,
                unread: r.get(4)?,
                last: r.get::<_, Option<i64>>(5)?.map(rfc3339),
                bulk: r.get(6)?,
                can_unsubscribe: unsub.is_some(),
                one_click: r.get(8)?,
                proposed: r.get::<_, Option<i64>>(9)?.map(rfc3339),
                proposal_reason: r.get(10)?,
                unsubscribed: r.get::<_, Option<i64>>(11)?.map(rfc3339),
            })
        })
        .map_err(se)?
        .collect::<rusqlite::Result<_>>()
        .map_err(se)
    }

    /// The addresses of this profile's accounts, so they never show up as senders.
    pub fn set_own_addresses(&self, emails: &[String]) -> Result<()> {
        self.conn
            .execute_batch("CREATE TEMP TABLE IF NOT EXISTS accounts_me (email TEXT); DELETE FROM accounts_me;")
            .map_err(se)?;
        for e in emails {
            self.conn.execute("INSERT INTO accounts_me (email) VALUES (?1)", [e.to_lowercase()]).map_err(se)?;
        }
        Ok(())
    }

    /// The newest message from `address` in `account`: (id, List-Unsubscribe, one-click).
    pub fn latest_from(&self, account: &str, address: &str) -> Result<Option<(i64, Option<String>, bool)>> {
        self.conn
            .query_row(
                "SELECT m.id, m.unsubscribe, m.one_click FROM messages m JOIN folders f ON f.id = m.folder_id
                 WHERE f.account = ?1 AND lower(json_extract(m.from_json, '$.email')) = lower(?2)
                 ORDER BY m.unsubscribe IS NULL, m.date DESC LIMIT 1",
                params![account, address],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(se)
    }

    /// Remember a message's List-Unsubscribe header (read from its full source).
    pub fn set_unsubscribe(&self, id: i64, header: Option<&str>, one_click: bool) -> Result<()> {
        self.conn
            .execute(
                "UPDATE messages SET unsubscribe = ?2, one_click = ?3, bulk = bulk OR ?2 IS NOT NULL WHERE id = ?1",
                params![id, header, one_click],
            )
            .map_err(se)?;
        Ok(())
    }

    pub fn propose_unsubscribe(&self, account: &str, address: &str, reason: Option<&str>) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO senders (account, address, proposed_at, proposal_reason) VALUES (?1, lower(?2), ?3, ?4)
                 ON CONFLICT (account, address) DO UPDATE SET proposed_at = excluded.proposed_at,
                   proposal_reason = excluded.proposal_reason",
                params![account, address, now(), reason],
            )
            .map_err(se)?;
        Ok(())
    }

    pub fn dismiss_proposal(&self, account: &str, address: &str) -> Result<()> {
        self.conn
            .execute(
                "UPDATE senders SET proposed_at = NULL, proposal_reason = NULL WHERE account = ?1 AND address = lower(?2)",
                params![account, address],
            )
            .map_err(se)?;
        Ok(())
    }

    pub fn mark_unsubscribed(&self, account: &str, address: &str, method: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO senders (account, address, unsubscribed_at, method) VALUES (?1, lower(?2), ?3, ?4)
                 ON CONFLICT (account, address) DO UPDATE SET unsubscribed_at = excluded.unsubscribed_at,
                   method = excluded.method, proposed_at = NULL, proposal_reason = NULL",
                params![account, address, now(), method],
            )
            .map_err(se)?;
        Ok(())
    }

    /// Messages (ids) of a conversation, newest first.
    pub fn thread_ids(&self, t: &ThreadRef) -> Result<Vec<i64>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT m.id FROM messages m JOIN folders f ON f.id = m.folder_id
                 WHERE f.account = ?1 AND m.thread_key = ?2 ORDER BY m.date DESC",
            )
            .map_err(se)?;
        st.query_map(params![t.account, t.key], |r| r.get(0)).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// New messages since `after_id` in the given folders (roles or paths), oldest first.
    pub fn newer_than(&self, after_id: i64, folder_role: &str, limit: usize) -> Result<Vec<MessageSummary>> {
        let ids: Vec<i64> = {
            let mut st = self
                .conn
                .prepare_cached(
                    "SELECT m.id FROM messages m JOIN folders f ON f.id = m.folder_id
                     WHERE m.id > ?1 AND f.role = ?2 ORDER BY m.id ASC LIMIT ?3",
                )
                .map_err(se)?;
            st.query_map(params![after_id, folder_role, limit.clamp(1, 500) as i64], |r| r.get(0))
                .map_err(se)?
                .collect::<rusqlite::Result<_>>()
                .map_err(se)?
        };
        let mut out = vec![];
        for id in ids {
            if let Some(s) = self.summary(id)? {
                out.push(s);
            }
        }
        Ok(out)
    }

    /// Where messages are now: (account, folder path, their Message-IDs), per folder.
    pub fn origins(&self, ids: &[i64]) -> Result<Vec<(String, String, Vec<String>)>> {
        let mut out: Vec<(String, String, Vec<String>)> = vec![];
        for id in ids {
            let row: Option<(String, String, Option<String>)> = self
                .conn
                .query_row(
                    "SELECT f.account, f.path, m.message_id FROM messages m JOIN folders f ON f.id = m.folder_id
                     WHERE m.id = ?1",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .map_err(se)?;
            let Some((account, path, mid)) = row else { continue };
            match out.iter_mut().find(|(a, p, _)| *a == account && *p == path) {
                Some((_, _, list)) => list.extend(mid),
                None => out.push((account, path, mid.into_iter().collect())),
            }
        }
        Ok(out)
    }

    /// Local ids of messages with these Message-IDs in a folder (path or role) of an account.
    pub fn ids_by_message_id(&self, account: &str, folder: &str, message_ids: &[String]) -> Result<Vec<i64>> {
        let Some(f) = self.find_folder(account, folder)? else { return Ok(vec![]) };
        let mut st =
            self.conn.prepare_cached("SELECT id FROM messages WHERE folder_id = ?1 AND message_id = ?2").map_err(se)?;
        let mut out = vec![];
        for mid in message_ids {
            let ids: Vec<i64> = st
                .query_map(params![f.id, mid], |r| r.get(0))
                .map_err(se)?
                .collect::<rusqlite::Result<_>>()
                .map_err(se)?;
            out.extend(ids);
        }
        Ok(out)
    }

    /// Recent messages of a folder whose list headers were never read: (id, remote id).
    pub fn unchecked_lists(&self, folder_id: i64, since: i64, limit: usize) -> Result<Vec<(i64, String)>> {
        let mut st = self
            .conn
            .prepare_cached(
                "SELECT id, remote_id FROM messages WHERE folder_id = ?1 AND list_checked = 0 AND date >= ?2
                 ORDER BY date DESC LIMIT ?3",
            )
            .map_err(se)?;
        st.query_map(params![folder_id, since, limit as i64], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(se)?
            .collect::<rusqlite::Result<_>>()
            .map_err(se)
    }

    /// Record list facts read from a message's header block.
    pub fn set_list_facts(&mut self, facts: &[(i64, bool, Option<String>, bool)]) -> Result<()> {
        let tx = self.conn.transaction().map_err(se)?;
        for (id, bulk, unsub, one_click) in facts {
            tx.execute(
                "UPDATE messages SET bulk = ?2, unsubscribe = COALESCE(?3, unsubscribe), one_click = ?4, list_checked = 1
                 WHERE id = ?1",
                params![id, bulk, unsub, one_click],
            )
            .map_err(se)?;
        }
        tx.commit().map_err(se)
    }

    /// Changes when another connection (another zack process, e.g. an agent's `zack mcp`)
    /// commits; our own writes leave it alone.
    pub fn data_version(&self) -> Result<i64> {
        self.conn.query_row("PRAGMA data_version", [], |r| r.get(0)).map_err(se)
    }

    /// The highest message id (a cursor for "what's new since").
    pub fn max_message_id(&self) -> Result<i64> {
        self.conn.query_row("SELECT COALESCE(MAX(id), 0) FROM messages", [], |r| r.get(0)).map_err(se)
    }
}

/// The sender's address of a summary, lower case.
pub fn sender_of(s: &MessageSummary) -> Option<String> {
    s.from.as_ref().map(|a: &Address| a.email.to_lowercase())
}
