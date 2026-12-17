//! What agents (and the user) do on top of mail: tags, notes, snoozes, follow-ups, the
//! activity log with undo, instructions, senders and unsubscribing, and waiting for new mail.
//!
//! Agent actions check the account's policy and are written to the activity log with a
//! recipe to undo them. The user's own actions are not logged.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use zack_core::model::{Compose, Flags, MessageId, MessageSummary};
use zack_core::{Error, Result};
use zack_store::{Activity, FollowUp, Sender, TagCount, ThreadRef, ThreadState};

use crate::{Actor, Engine, Event, Permission};

/// How to take an agent action back.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Undo {
    Tags {
        account: String,
        key: String,
        added: Vec<String>,
        removed: Vec<String>,
    },
    Note {
        account: String,
        key: String,
        previous: Option<String>,
        previous_by: Option<String>,
    },
    Snooze {
        account: String,
        key: String,
    },
    Flags {
        ids: Vec<MessageId>,
        flags: u8,
        on: bool,
    },
    /// Messages (by Message-ID header) moved from `from` to `to` in `account`.
    Move {
        account: String,
        message_ids: Vec<String>,
        from: String,
        to: String,
    },
}

/// Result of an unsubscribe request.
#[derive(Debug, Clone, Serialize)]
pub struct Unsubscribed {
    /// `one-click` (RFC 8058 POST), `email` (sent to the list's address) or `link` (open it).
    pub method: &'static str,
    /// The sender confirmed (one-click) or the request was sent (email).
    pub done: bool,
    /// For `link`: the page to open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

fn actor_name(a: Actor) -> &'static str {
    match a {
        Actor::Human => "human",
        Actor::Agent => "agent",
    }
}

fn plural(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

impl Engine {
    fn log(&self, actor: Actor, action: &str, account: Option<&str>, summary: &str, undo: Option<Undo>) {
        if actor != Actor::Agent {
            return;
        }
        let undo = undo.and_then(|u| serde_json::to_string(&u).ok());
        if let Err(e) = self.store().log_activity("agent", action, account, summary, undo.as_deref()) {
            tracing::warn!("activity log: {e}");
        }
        self.emit(Event::Activity);
    }

    /// The conversations of `ids` (each once), checking `p` for the actor.
    fn threads_of(&self, ids: &[MessageId], actor: Actor, p: Permission) -> Result<Vec<ThreadRef>> {
        let mut out: Vec<ThreadRef> = vec![];
        for id in ids {
            let t = self.store().thread_ref(*id)?;
            self.permits(actor, &t.account, p)?;
            if !out.contains(&t) {
                out.push(t);
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------------ tags

    /// Add and remove tags on the conversations of `ids`. Returns the conversations' state.
    pub fn tag(&self, ids: &[MessageId], add: &[String], remove: &[String], actor: Actor) -> Result<Vec<ThreadState>> {
        let threads = self.threads_of(ids, actor, Permission::Modify)?;
        let mut out = vec![];
        for t in &threads {
            let added = self.store().add_tags(t, add, actor_name(actor))?;
            let removed = self.store().remove_tags(t, remove)?;
            if !added.is_empty() || !removed.is_empty() {
                let what = [
                    (!added.is_empty()).then(|| format!("tagged {}", added.join(", "))),
                    (!removed.is_empty()).then(|| format!("untagged {}", removed.join(", "))),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("; ");
                let subject = self.thread_subject(t);
                self.log(
                    actor,
                    "tag",
                    Some(&t.account),
                    &format!("{what}: {subject}"),
                    Some(Undo::Tags { account: t.account.clone(), key: t.key.clone(), added, removed }),
                );
            }
            out.push(self.store().thread_state(t)?);
        }
        self.emit(Event::MessagesChanged);
        Ok(out)
    }

    /// Tags in use and how many conversations carry each.
    pub fn tags(&self, account: Option<&str>, actor: Actor) -> Result<Vec<TagCount>> {
        if let Some(a) = account {
            self.permits(actor, a, Permission::Read)?;
        }
        let readable = self.readable_accounts(actor);
        if account.is_none() && actor == Actor::Agent && readable.len() != self.accounts().len() {
            // Count only what the agent may read.
            let mut all: Vec<TagCount> = vec![];
            for a in &readable {
                for t in self.store().tags(Some(a))? {
                    match all.iter_mut().find(|x| x.tag == t.tag) {
                        Some(x) => x.conversations += t.conversations,
                        None => all.push(t),
                    }
                }
            }
            return Ok(all);
        }
        self.store().tags(account)
    }

    fn thread_subject(&self, t: &ThreadRef) -> String {
        let id = self.store().thread_ids(t).ok().and_then(|ids| ids.last().copied());
        let subject = id.and_then(|id| self.store().summary(id).ok().flatten()).map(|s| s.subject).unwrap_or_default();
        if subject.is_empty() { "(no subject)".into() } else { format!("“{subject}”") }
    }

    // ------------------------------------------------------------ thread state

    /// Tags, note, snooze and reminder of the conversation `id` belongs to.
    pub fn thread_state(&self, id: MessageId, actor: Actor) -> Result<ThreadState> {
        let t = self.threads_of(&[id], actor, Permission::Read)?.remove(0);
        self.store().thread_state(&t)
    }

    /// Write (or clear) the conversation's note, e.g. an agent's summary.
    pub fn set_note(&self, id: MessageId, note: Option<&str>, actor: Actor) -> Result<ThreadState> {
        let t = self.threads_of(&[id], actor, Permission::Modify)?.remove(0);
        let before = self.store().thread_state(&t)?;
        self.store().set_note(&t, note, actor_name(actor))?;
        let subject = self.thread_subject(&t);
        let what = if note.is_some_and(|n| !n.trim().is_empty()) { "wrote a note on" } else { "cleared the note of" };
        self.log(
            actor,
            "note",
            Some(&t.account),
            &format!("{what} {subject}"),
            Some(Undo::Note {
                account: t.account.clone(),
                key: t.key.clone(),
                previous: before.note,
                previous_by: before.note_by,
            }),
        );
        self.emit(Event::MessagesChanged);
        self.store().thread_state(&t)
    }

    /// Hide conversations from the inbox until `until` (unix seconds); None brings them back.
    pub fn snooze(&self, ids: &[MessageId], until: Option<i64>, actor: Actor) -> Result<()> {
        if until.is_some_and(|u| u <= crate::now()) {
            return Err(Error::config("snooze until a time in the future"));
        }
        for t in self.threads_of(ids, actor, Permission::Modify)? {
            self.store().set_snooze(&t, until)?;
            let subject = self.thread_subject(&t);
            let what = match until {
                Some(u) => format!("snoozed {subject} until {}", zack_core::model::rfc3339(u)),
                None => format!("unsnoozed {subject}"),
            };
            let undo = until.map(|_| Undo::Snooze { account: t.account.clone(), key: t.key.clone() });
            self.log(actor, "snooze", Some(&t.account), &what, undo);
        }
        self.emit(Event::MessagesChanged);
        Ok(())
    }

    /// Remind (list under Waiting) at `at` if nobody has answered by then.
    pub fn remind(&self, id: MessageId, at: Option<i64>, actor: Actor) -> Result<()> {
        let t = self.threads_of(&[id], actor, Permission::Modify)?.remove(0);
        self.store().set_remind(&t, at)?;
        self.log(actor, "remind", Some(&t.account), &format!("set a reminder on {}", self.thread_subject(&t)), None);
        self.emit(Event::MessagesChanged);
        Ok(())
    }

    // -------------------------------------------------------------- follow-ups

    /// Conversations that need your reply (`NeedsReply`) or wait on someone else (`Waiting`,
    /// your last message older than `waiting_days`).
    pub fn followups(
        &self,
        kind: FollowUp,
        account: Option<&str>,
        waiting_days: u32,
        actor: Actor,
    ) -> Result<Vec<MessageSummary>> {
        let readable = self.readable_accounts(actor);
        let me: Vec<(String, String)> = self
            .accounts()
            .into_iter()
            .filter(|a| readable.contains(&a.id) && account.is_none_or(|x| x == a.id))
            .map(|a| (a.id, a.email))
            .collect();
        if let Some(a) = account {
            self.permits(actor, a, Permission::Read)?;
        }
        self.store().followups(kind, &me, i64::from(waiting_days) * 86400, 30 * 86400, 200)
    }

    /// Take conversations off (or back onto) the follow-up lists.
    pub fn followup_done(&self, ids: &[MessageId], done: bool, actor: Actor) -> Result<()> {
        for t in self.threads_of(ids, actor, Permission::Modify)? {
            self.store().set_done(&t, done)?;
            let subject = self.thread_subject(&t);
            self.log(actor, "followup", Some(&t.account), &format!("marked {subject} as handled"), None);
        }
        self.emit(Event::MessagesChanged);
        Ok(())
    }

    // ---------------------------------------------------------------- activity

    pub fn activity(&self, limit: usize) -> Result<Vec<Activity>> {
        self.store().activity(limit)
    }

    /// Take an agent action back.
    pub async fn undo(&self, activity: i64) -> Result<()> {
        let recipe = self.store().activity_undo(activity)?.ok_or_else(|| Error::not_found("nothing to undo"))?;
        let undo: Undo = serde_json::from_str(&recipe).map_err(|e| Error::other(e.to_string()))?;
        match undo {
            Undo::Tags { account, key, added, removed } => {
                let t = ThreadRef { account, key };
                self.store().remove_tags(&t, &added)?;
                self.store().add_tags(&t, &removed, "human")?;
            }
            Undo::Note { account, key, previous, previous_by } => {
                let t = ThreadRef { account, key };
                self.store().set_note(&t, previous.as_deref(), previous_by.as_deref().unwrap_or("human"))?;
            }
            Undo::Snooze { account, key } => self.store().set_snooze(&ThreadRef { account, key }, None)?,
            Undo::Flags { ids, flags, on } => self.set_flags(&ids, Flags(flags), !on).await?,
            Undo::Move { account, message_ids, from, to } => {
                // The moved copies appear in `to` after it syncs.
                let _ = self.sync_folder(&account, &to).await;
                let ids = self.store().ids_by_message_id(&account, &to, &message_ids)?;
                if ids.is_empty() {
                    return Err(Error::not_found("the moved messages are no longer there"));
                }
                self.move_to(&ids, &from).await?;
            }
        }
        self.store().mark_undone(activity)?;
        self.emit(Event::MessagesChanged);
        self.emit(Event::Activity);
        Ok(())
    }

    /// Flag or unflag as `actor` (checked and, for agents, logged with undo).
    pub async fn set_flags_as(&self, ids: &[MessageId], flags: Flags, on: bool, actor: Actor) -> Result<()> {
        let accounts = self.accounts_of(ids, actor, Permission::Modify)?;
        self.set_flags(ids, flags, on).await?;
        let what = format!(
            "{} {} {}",
            if on { "set" } else { "cleared" },
            flags.names().collect::<Vec<_>>().join(", "),
            plural(ids.len(), "message")
        );
        self.log(
            actor,
            "flag",
            accounts.first().map(String::as_str),
            &what,
            Some(Undo::Flags { ids: ids.to_vec(), flags: flags.0, on }),
        );
        Ok(())
    }

    /// Move as `actor` (checked and, for agents, logged with undo).
    pub async fn move_as(&self, ids: &[MessageId], target: &str, actor: Actor) -> Result<()> {
        let accounts = self.accounts_of(ids, actor, Permission::Modify)?;
        let origins = self.store().origins(ids)?;
        self.move_to(ids, target).await?;
        for (account, from, message_ids) in origins {
            let to = self.store().find_folder(&account, target)?.map(|f| f.path).unwrap_or_else(|| target.to_string());
            let undo = (!message_ids.is_empty()).then(|| Undo::Move {
                account: account.clone(),
                message_ids: message_ids.clone(),
                from: from.clone(),
                to: to.clone(),
            });
            self.log(
                actor,
                "move",
                Some(&account),
                &format!("moved {} from {from} to {to}", plural(message_ids.len().max(1), "message")),
                undo,
            );
        }
        let _ = accounts;
        Ok(())
    }

    fn accounts_of(&self, ids: &[MessageId], actor: Actor, p: Permission) -> Result<Vec<String>> {
        let mut accounts: Vec<String> = vec![];
        for id in ids {
            let a = self.message_account(*id)?;
            self.permits(actor, &a, p)?;
            if !accounts.contains(&a) {
                accounts.push(a);
            }
        }
        Ok(accounts)
    }

    // ------------------------------------------------------------ instructions

    fn instructions_path(&self) -> std::path::PathBuf {
        self.paths.config.with_file_name("instructions.md")
    }

    /// The user's standing instructions for agents (markdown; empty when none).
    pub fn instructions(&self) -> String {
        std::fs::read_to_string(self.instructions_path()).unwrap_or_default()
    }

    /// Only the user writes these (agents read them).
    pub fn set_instructions(&self, text: &str, actor: Actor) -> Result<()> {
        if actor == Actor::Agent {
            return Err(Error::denied("instructions are the user's to write"));
        }
        let path = self.instructions_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| Error::config(e.to_string()))?;
        }
        std::fs::write(path, text.trim_end().to_string() + "\n").map_err(|e| Error::config(e.to_string()))
    }

    // ----------------------------------------------------------------- senders

    /// Who sends you mail (last `days` days), most first; proposals to unsubscribe on top.
    pub fn senders(&self, account: Option<&str>, days: u32, limit: usize, actor: Actor) -> Result<Vec<Sender>> {
        let readable = self.readable_accounts(actor);
        if let Some(a) = account {
            self.permits(actor, a, Permission::Read)?;
        }
        let own: Vec<String> = self.accounts().into_iter().map(|a| a.email).collect();
        let store = self.store();
        store.set_own_addresses(&own)?;
        let since = crate::now() - i64::from(days.max(1)) * 86400;
        Ok(store.senders(account, since, limit)?.into_iter().filter(|s| readable.contains(&s.account)).collect())
    }

    /// Suggest unsubscribing from a sender; the user decides (Settings → Senders, or the CLI).
    pub fn propose_unsubscribe(&self, account: &str, address: &str, reason: Option<&str>, actor: Actor) -> Result<()> {
        self.permits(actor, account, Permission::Read)?;
        self.store().propose_unsubscribe(account, address, reason)?;
        self.log(actor, "propose", Some(account), &format!("suggested unsubscribing from {address}"), None);
        self.emit(Event::Activity);
        Ok(())
    }

    pub fn dismiss_unsubscribe(&self, account: &str, address: &str) -> Result<()> {
        self.store().dismiss_proposal(account, address)
    }

    /// Unsubscribe from a sender's list: RFC 8058 one-click when offered, else the list's
    /// mailto address, else the link to open. The user's call only.
    pub async fn unsubscribe(&self, account: &str, address: &str, actor: Actor) -> Result<Unsubscribed> {
        if actor == Actor::Agent {
            return Err(Error::denied(
                "unsubscribing is the user's decision; use propose_unsubscribe so they can approve it",
            ));
        }
        let (id, mut header, mut one_click) = self
            .store()
            .latest_from(account, address)?
            .ok_or_else(|| Error::not_found(format!("no mail from {address} in {account}")))?;
        if header.is_none() {
            // Indexed before list headers were kept: read them from the full message.
            self.ensure_body(id).await?;
            let p = zack_mime::parse(&self.raw(id)?);
            header = p.list_unsubscribe.clone();
            one_click = p.one_click;
            self.store().set_unsubscribe(id, header.as_deref(), one_click)?;
        }
        let header = header.ok_or_else(|| Error::not_found(format!("{address} offers no unsubscribe option")))?;
        let (web, mail) = zack_mime::unsubscribe_targets(&header);
        if one_click && let Some(url) = web.first().cloned() {
            let res = tokio::task::spawn_blocking(move || {
                zack_oauth::http_agent(0)
                    .post(&url)
                    .header("content-type", "application/x-www-form-urlencoded")
                    .send("List-Unsubscribe=One-Click")
                    .map(|r| r.status().as_u16())
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| Error::other(e.to_string()))?;
            match res {
                Ok(code) if (200..300).contains(&code) => {
                    self.store().mark_unsubscribed(account, address, "one-click")?;
                    return Ok(Unsubscribed { method: "one-click", done: true, url: None });
                }
                Ok(code) => tracing::info!("one-click unsubscribe answered {code}; trying other ways"),
                Err(e) => tracing::info!("one-click unsubscribe failed: {e}; trying other ways"),
            }
        }
        if let Some(m) = mail.first() {
            let rest = &m["mailto:".len()..];
            let (to, query) = rest.split_once('?').unwrap_or((rest, ""));
            let param = |k: &str| {
                query
                    .split('&')
                    .find_map(|kv| kv.split_once('=').filter(|(a, _)| a.eq_ignore_ascii_case(k)).map(|(_, v)| v))
            };
            let decode = |s: &str| s.replace("%20", " ").replace('+', " ");
            let c = Compose {
                account: account.to_string(),
                to: vec![to.to_string()],
                subject: param("subject").map(decode).unwrap_or_else(|| "unsubscribe".into()),
                body: param("body").map(decode).unwrap_or_else(|| "unsubscribe".into()),
                ..Default::default()
            };
            let d = self.create_draft(c, Actor::Human)?;
            self.send_draft(d.id, Actor::Human).await?;
            self.store().mark_unsubscribed(account, address, "email")?;
            return Ok(Unsubscribed { method: "email", done: true, url: None });
        }
        match web.into_iter().next() {
            Some(url) => Ok(Unsubscribed { method: "link", done: false, url: Some(url) }),
            None => Err(Error::not_found(format!("{address} offers no unsubscribe option zack can use"))),
        }
    }

    /// Whether another zack process changed the data since the last call (then listeners get
    /// an `Activity` event). Cheap; the web server calls it every few seconds.
    pub fn check_external_changes(&self) -> bool {
        let Ok(v) = self.store().data_version() else { return false };
        let mut last = self.data_version.lock().unwrap();
        let changed = last.is_some_and(|l| l != v);
        *last = Some(v);
        if changed {
            self.emit(Event::Activity);
        }
        changed
    }

    // ---------------------------------------------------------- waiting for mail

    /// The newest message id: pass it to `wait_for_mail` to get what arrives after.
    pub fn mail_cursor(&self) -> Result<MessageId> {
        self.store().max_message_id()
    }

    /// New inbox mail after `after` (a cursor from `mail_cursor`), waiting up to `timeout` for
    /// some to arrive. Returns the messages and the next cursor.
    pub async fn wait_for_mail(
        &self,
        after: MessageId,
        timeout: Duration,
        actor: Actor,
    ) -> Result<(Vec<MessageSummary>, MessageId)> {
        let readable = self.readable_accounts(actor);
        let started = Instant::now();
        let fresh = |e: &Self| -> Result<Vec<MessageSummary>> {
            Ok(e.store()
                .newer_than(after, "inbox", 200)?
                .into_iter()
                .filter(|m| readable.contains(&m.account))
                .collect())
        };
        loop {
            for a in &readable {
                if let Err(e) = self.sync_folder(a, "inbox").await {
                    tracing::debug!(account = %a, "wait_for_mail sync: {e}");
                }
            }
            let new = fresh(self)?;
            if !new.is_empty() {
                let next = new.iter().map(|m| m.id).max().unwrap_or(after);
                return Ok((new, next));
            }
            let left = timeout.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Ok((vec![], after.max(self.mail_cursor()?)));
            }
            // Push where the server has it (IDLE on the first account), else a short pause.
            match readable.first() {
                Some(a) => {
                    let _ = self.watch(a, "inbox", left.min(Duration::from_secs(60))).await;
                }
                None => tokio::time::sleep(left.min(Duration::from_secs(30))).await,
            }
        }
    }
}
