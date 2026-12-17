//! Custom inboxes ("views"): saved, cross-account collections of mail for a project, company
//! or topic. A conversation belongs to a view when it matches the view's query or carries the
//! view's tag (agents file mail that way, guided by the view's plain-language `about`).
//! A view's rule (`on_new`) acts on new mail matching its query as it arrives.

use serde::Serialize;
use zack_core::config::View;
use zack_core::model::{Flags, MessageSummary};
use zack_core::{Error, Result};
use zack_store::ListQuery;

use crate::{Actor, Engine, Permission};

/// A view with how much mail it holds, for the sidebar.
#[derive(Debug, Clone, Serialize)]
pub struct ViewInfo {
    #[serde(flatten)]
    pub view: View,
    /// Conversations in it, and those with unread mail.
    pub conversations: usize,
    pub unread: usize,
}

const TONES: [&str; 6] = ["blue", "violet", "aqua", "orange", "magenta", "lime"];
/// Mail in these folders is never part of a view.
const NOT_IN_VIEWS: [&str; 2] = ["trash", "junk"];

impl Engine {
    pub fn views(&self) -> Vec<View> {
        self.config.read().unwrap().views.clone()
    }

    pub fn view(&self, id: &str) -> Result<View> {
        self.views().into_iter().find(|v| v.id == id).ok_or_else(|| Error::not_found(format!("no view {id:?}")))
    }

    /// Create or replace a view. Agents may do this too (logged, undoable).
    pub fn save_view(&self, mut v: View, actor: Actor) -> Result<View> {
        v.id = v.id.trim().to_ascii_lowercase();
        if v.id.is_empty() || !v.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(Error::config("a view id is a short name: letters, digits, - and _ (e.g. atlas)"));
        }
        v.name = v.name.trim().to_string();
        if v.name.is_empty() {
            v.name = v.id.clone();
        }
        v.query = v.query.map(|q| q.trim().to_string()).filter(|q| !q.is_empty());
        v.about = v.about.map(|q| q.trim().to_string()).filter(|q| !q.is_empty());
        if let Some(q) = &v.query {
            zack_store::parse_query(q, ListQuery::default(), crate::now())
                .map_err(|e| Error::config(format!("query: {}", e.message)))?;
        }
        if let Some(t) = &v.tone
            && !TONES.contains(&t.as_str())
        {
            return Err(Error::config(format!("tone must be one of {}", TONES.join(", "))));
        }
        for a in &v.accounts {
            self.account(a)?;
            self.permits(actor, a, Permission::Read)?;
        }
        if !v.on_new.is_empty() && v.query.is_none() {
            return Err(Error::config("a rule for new mail needs a query to match it"));
        }
        let previous = self.views().into_iter().find(|x| x.id == v.id);
        {
            let mut cfg = self.config.write().unwrap();
            match cfg.views.iter_mut().find(|x| x.id == v.id) {
                Some(x) => *x = v.clone(),
                None => cfg.views.push(v.clone()),
            }
            self.paths.save_config(&cfg)?;
        }
        // A rule starts with mail arriving from now on (`apply_view` handles what is there).
        if !v.on_new.is_empty() && self.store().hook_cursor(&v.id)?.is_none() {
            let seq = self.store().change_seq()?;
            self.store().set_hook_cursor(&v.id, Some(seq))?;
        }
        let what = if previous.is_some() { "changed the view" } else { "created the view" };
        let item = serde_json::json!({ "view": v.id, "name": v.name, "query": v.query, "about": v.about });
        self.log(
            actor,
            "view",
            None,
            &format!("{what} “{}”", v.name),
            Some(crate::agentic::Undo::View { id: v.id.clone(), previous: previous.map(Box::new) }),
            vec![item],
        );
        self.emit(crate::Event::Activity);
        Ok(v)
    }

    pub fn remove_view(&self, id: &str, actor: Actor) -> Result<()> {
        let v = self.view(id)?;
        {
            let mut cfg = self.config.write().unwrap();
            cfg.views.retain(|x| x.id != id);
            self.paths.save_config(&cfg)?;
        }
        self.store().set_hook_cursor(id, None)?;
        self.log(
            actor,
            "view",
            None,
            &format!("removed the view “{}”", v.name),
            Some(crate::agentic::Undo::View { id: id.to_string(), previous: Some(Box::new(v.clone())) }),
            vec![serde_json::json!({ "view": v.id, "name": v.name })],
        );
        self.emit(crate::Event::Activity);
        Ok(())
    }

    /// Restore a view's earlier definition (None: it did not exist).
    pub(crate) fn restore_view(&self, id: &str, previous: Option<View>) -> Result<()> {
        let mut cfg = self.config.write().unwrap();
        cfg.views.retain(|x| x.id != id);
        if let Some(v) = previous {
            cfg.views.push(v);
        }
        self.paths.save_config(&cfg)
    }

    /// The query selecting a view's mail: its members (query matches and tagged
    /// conversations) on top of `base`.
    pub fn view_query(&self, v: &View, base: ListQuery, actor: Actor) -> Result<ListQuery> {
        let mut scope = ListQuery { accounts: v.accounts.clone(), ..Default::default() };
        scope.not_folders = NOT_IN_VIEWS.iter().map(|s| s.to_string()).collect();
        let mut ids = vec![];
        if let Some(q) = &v.query {
            let (q, fts) = self.parse_query(q, scope.clone(), actor)?;
            ids.extend(self.store().select_ids(&fts, &q, 20_000)?);
        }
        let tagged = ListQuery { tag: Some(v.id.clone()), ..scope };
        let (tagged, _) = self.parse_query("", tagged, actor)?;
        ids.extend(self.store().select_ids("", &tagged, 20_000)?);
        ids.sort_unstable();
        ids.dedup();
        Ok(ListQuery { ids: Some(ids), ..base })
    }

    /// A view's mail (one row per conversation unless `base.threads` is off), newest first.
    pub fn view_messages(&self, id: &str, base: ListQuery, actor: Actor) -> Result<Vec<MessageSummary>> {
        let v = self.view(id)?;
        let q = self.view_query(&v, base, actor)?;
        self.store().list(&q)
    }

    /// Every view with its counts.
    pub fn view_infos(&self, actor: Actor) -> Result<Vec<ViewInfo>> {
        let mut out = vec![];
        for v in self.views() {
            let q = self.view_query(&v, ListQuery { threads: true, limit: 1000, ..Default::default() }, actor)?;
            let rows = self.store().list(&q)?;
            let unread_q = ListQuery { unread: true, ..q };
            let unread = self.store().list(&unread_q)?.len();
            out.push(ViewInfo { conversations: rows.len(), unread, view: v });
        }
        Ok(out)
    }

    /// Run every view's rule on mail that arrived since it last looked. Called after syncs.
    pub(crate) async fn run_hooks(&self) {
        for v in self.views().into_iter().filter(|v| !v.on_new.is_empty() && v.query.is_some()) {
            if let Err(e) = self.run_hook(&v).await {
                tracing::warn!(view = %v.id, "rule: {e}");
            }
        }
    }

    async fn run_hook(&self, v: &View) -> Result<usize> {
        let Some(seq) = self.store().hook_cursor(&v.id)? else {
            let now = self.store().change_seq()?;
            return self.store().set_hook_cursor(&v.id, Some(now)).map(|_| 0);
        };
        let (new, last) = self.store().new_in_inbox(seq)?;
        let n = if new.is_empty() { 0 } else { self.apply_rule(v, Some(new)).await? };
        self.store().set_hook_cursor(&v.id, Some(last))?;
        Ok(n)
    }

    /// Apply a view's rule now: to `among` (new mail), or to everything in the inboxes that
    /// matches. Returns how many messages it acted on.
    async fn apply_rule(&self, v: &View, among: Option<Vec<i64>>) -> Result<usize> {
        let Some(query) = &v.query else { return Ok(0) };
        let base =
            ListQuery { accounts: v.accounts.clone(), folder: Some("inbox".into()), ids: among, ..Default::default() };
        let (q, fts) = self.parse_query(query, base, Actor::Rule)?;
        let ids = self.store().select_ids(&fts, &q, 5000)?;
        if ids.is_empty() {
            return Ok(0);
        }
        let title = format!("Rule of “{}”", v.name);
        self.in_changeset(&title, None, async {
            if v.on_new.tag {
                self.tag(&ids, std::slice::from_ref(&v.id), &[], Actor::Rule)?;
            }
            if v.on_new.mark_read {
                self.set_flags_as(&ids, Flags::SEEN, true, Actor::Rule).await?;
            }
            if v.on_new.skip_inbox {
                self.move_as(&ids, "archive", Actor::Rule).await?;
            }
            Ok::<_, Error>(())
        })
        .await?;
        Ok(ids.len())
    }

    /// Run a view's rule on mail already in the inboxes (`dry_run`: only count it).
    pub async fn apply_view(&self, id: &str, dry_run: bool, actor: Actor) -> Result<usize> {
        let v = self.view(id)?;
        if v.on_new.is_empty() {
            return Err(Error::config(format!("{id} has no rule (on_new) to apply")));
        }
        if actor == Actor::Agent {
            for a in self.readable_accounts(actor) {
                self.permits(actor, &a, Permission::Modify)?;
            }
        }
        if dry_run {
            let query = v.query.clone().unwrap_or_default();
            let base = ListQuery { accounts: v.accounts.clone(), folder: Some("inbox".into()), ..Default::default() };
            return Ok(self.select(&query, base, actor, 5000)?.len());
        }
        self.apply_rule(&v, None).await
    }
}
