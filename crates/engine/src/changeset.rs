//! Changesets: agent actions grouped into units the user reviews and undoes together.
//!
//! A request (one CLI call, one MCP tool call, one `zack batch`) runs inside
//! [`Engine::in_changeset`]; every action it logs joins the same changeset. A name (from
//! `ZACK_CHANGESET` or `--changeset`) groups several calls of one agent run, e.g. a triage pass.
//! Outside a scope each action gets a changeset of its own.

use std::cell::RefCell;

use serde_json::{Value, json};
use zack_core::Result;
use zack_core::model::MessageId;
use zack_store::{Activity, Changeset, ThreadRef};

use crate::Engine;

/// Groups named runs: a name is reused for this long.
const NAMED_RUN_SECS: i64 = 12 * 3600;

#[derive(Debug, Clone, Default)]
pub struct Scope {
    /// What the request does, e.g. `zack move --query 'kind:list' --to archive`.
    pub title: String,
    /// Groups several requests (an agent run).
    pub name: Option<String>,
    /// Filled when the first action is logged.
    id: Option<i64>,
}

tokio::task_local! {
    static SCOPE: RefCell<Scope>;
}

impl Engine {
    /// Run `fut` with its agent actions grouped into one changeset titled `title`.
    pub async fn in_changeset<F: std::future::Future>(&self, title: &str, name: Option<&str>, fut: F) -> F::Output {
        let scope = Scope { title: title.to_string(), name: name.map(str::to_string), id: None };
        SCOPE.scope(RefCell::new(scope), fut).await
    }

    /// The changeset to log into right now (created on first use).
    pub(crate) fn current_changeset(&self, actor: &str, summary: &str) -> Result<i64> {
        let scoped = SCOPE.try_with(|s| s.borrow().clone()).ok();
        let Some(scope) = scoped else {
            return self.store().create_changeset(actor, summary, None);
        };
        if let Some(id) = scope.id {
            return Ok(id);
        }
        let store = self.store();
        let id = match &scope.name {
            Some(n) => match store.find_changeset(actor, n, crate::now() - NAMED_RUN_SECS)? {
                Some(id) => id,
                None => store.create_changeset(actor, n, Some(n))?,
            },
            None => store.create_changeset(actor, if scope.title.is_empty() { summary } else { &scope.title }, None)?,
        };
        drop(store);
        let _ = SCOPE.try_with(|s| s.borrow_mut().id = Some(id));
        Ok(id)
    }

    /// Changesets, newest first (`before`: page by id).
    pub fn changesets(&self, limit: usize, before: Option<i64>) -> Result<Vec<Changeset>> {
        self.store().changesets(limit, before)
    }

    /// The entries of a changeset, with a current message id for each conversation they
    /// touched (`detail[].id`, so a UI can open it) when it still exists.
    pub fn changeset(&self, id: i64) -> Result<Vec<Activity>> {
        let mut entries = self.store().changeset_entries(id)?;
        if entries.is_empty() {
            return Err(zack_core::Error::not_found(format!("changeset {id}")));
        }
        for e in &mut entries {
            if let Some(Value::Array(items)) = &mut e.detail {
                for item in items {
                    let (Some(account), Some(key)) = (item["account"].as_str(), item["thread"].as_str()) else {
                        continue;
                    };
                    let t = ThreadRef { account: account.to_string(), key: key.to_string() };
                    let current = self.store().thread_ids(&t).ok().and_then(|ids| ids.first().copied());
                    if let Some(id) = current {
                        item["id"] = json!(id);
                    }
                }
            }
        }
        Ok(entries)
    }

    /// What agents and rules did to the conversation `id` belongs to, newest first.
    pub fn thread_activity(&self, id: MessageId, limit: usize) -> Result<Vec<Activity>> {
        let t = self.store().thread_ref(id)?;
        self.store().thread_activity(&t, limit)
    }

    /// Undo every undoable entry of a changeset, newest first. Returns how many were undone
    /// and the errors of those that could not be.
    pub async fn undo_changeset(&self, id: i64) -> Result<(usize, Vec<String>)> {
        let entries = self.store().changeset_entries(id)?;
        let (mut done, mut errors) = (0, vec![]);
        for e in entries.iter().rev().filter(|e| e.undone_at.is_none()) {
            if !e.can_undo {
                errors.push(format!("{}: can't be undone", e.summary));
                continue;
            }
            match self.undo(e.id).await {
                Ok(()) => done += 1,
                Err(err) => errors.push(format!("{}: {}", e.summary, err.message)),
            }
        }
        Ok((done, errors))
    }

    /// One conversation, for an activity entry's detail.
    pub(crate) fn thread_item(&self, t: &ThreadRef) -> Value {
        let head = self.store().thread_head(t).ok().flatten();
        json!({
            "account": t.account,
            "thread": t.key,
            "subject": head.as_ref().map(|h| h.1.clone()).unwrap_or_default(),
            "from": head.and_then(|h| h.2),
        })
    }

    /// The conversations of messages (each once), for an activity entry's detail.
    pub(crate) fn message_items(&self, ids: &[MessageId]) -> Vec<Value> {
        let mut seen: Vec<ThreadRef> = vec![];
        let mut out = vec![];
        for id in ids {
            let Ok(t) = self.store().thread_ref(*id) else { continue };
            if seen.contains(&t) {
                continue;
            }
            out.push(self.thread_item(&t));
            seen.push(t);
            if out.len() >= 500 {
                break;
            }
        }
        out
    }
}
