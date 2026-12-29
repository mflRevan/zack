//! Outbox: drafts created by humans or agents, sent explicitly.

use rusqlite::{OptionalExtension, Row, params};
use zack_core::Result;
use zack_core::model::{Compose, Draft, DraftStatus, rfc3339};

use crate::{Store, now, se};

fn status_str(s: DraftStatus) -> &'static str {
    match s {
        DraftStatus::Pending => "pending",
        DraftStatus::Sent => "sent",
        DraftStatus::Failed => "failed",
    }
}

fn draft(r: &Row<'_>) -> rusqlite::Result<Draft> {
    let compose: String = r.get(1)?;
    let status: String = r.get(2)?;
    Ok(Draft {
        id: r.get(0)?,
        compose: serde_json::from_str::<Compose>(&compose).unwrap_or_default(),
        status: match status.as_str() {
            "sent" => DraftStatus::Sent,
            "failed" => DraftStatus::Failed,
            _ => DraftStatus::Pending,
        },
        origin: r.get(3)?,
        created_at: rfc3339(r.get(4)?),
        error: r.get(5)?,
    })
}

const COLS: &str = "id, compose, status, origin, created_at, error";

impl Store {
    pub fn insert_draft(&self, c: &Compose, origin: &str) -> Result<Draft> {
        let json = serde_json::to_string(c).map_err(|e| zack_core::Error::other(e.to_string()))?;
        let id: i64 = self
            .conn
            .query_row(
                "INSERT INTO drafts (id, account, compose, status, origin, created_at)
                 VALUES (1 + max((SELECT COALESCE(MAX(id), 0) FROM drafts),
                                 (SELECT id FROM id_floor WHERE name = 'drafts')),
                         ?1, ?2, 'pending', ?3, ?4) RETURNING id",
                params![c.account, json, origin, now()],
                |r| r.get(0),
            )
            .map_err(se)?;
        Ok(self.draft(id)?.expect("just inserted"))
    }

    pub fn draft(&self, id: i64) -> Result<Option<Draft>> {
        self.conn.query_row(&format!("SELECT {COLS} FROM drafts WHERE id = ?1"), [id], draft).optional().map_err(se)
    }

    pub fn drafts(&self, status: Option<DraftStatus>) -> Result<Vec<Draft>> {
        let mut st = self
            .conn
            .prepare_cached(&format!("SELECT {COLS} FROM drafts WHERE ?1 IS NULL OR status = ?1 ORDER BY id DESC"))
            .map_err(se)?;
        st.query_map([status.map(status_str)], draft).map_err(se)?.collect::<rusqlite::Result<_>>().map_err(se)
    }

    /// Replace a draft's content (autosave). Only pending drafts change.
    pub fn update_draft(&self, id: i64, c: &Compose) -> Result<Option<Draft>> {
        let json = serde_json::to_string(c).map_err(|e| zack_core::Error::other(e.to_string()))?;
        self.conn
            .execute(
                "UPDATE drafts SET compose = ?2, account = ?3 WHERE id = ?1 AND status != 'sent'",
                params![id, json, c.account],
            )
            .map_err(se)?;
        self.draft(id)
    }

    pub fn set_draft_status(&self, id: i64, status: DraftStatus, error: Option<&str>) -> Result<()> {
        self.conn
            .execute("UPDATE drafts SET status = ?2, error = ?3 WHERE id = ?1", params![id, status_str(status), error])
            .map_err(se)?;
        Ok(())
    }

    pub fn delete_draft(&self, id: i64) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM drafts WHERE id = ?1", [id]).map_err(se)? > 0)
    }
}
