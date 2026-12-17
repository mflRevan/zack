use zack_core::config::{AccountConfig, AgentPolicy, Backend, Endpoint, Security};
use zack_core::model::{Compose, DraftStatus};

use super::*;

fn account(id: &str) -> AccountConfig {
    AccountConfig {
        id: id.into(),
        email: format!("{id}@example.net"),
        name: Some("Me".into()),
        label: None,
        tone: None,
        signature: None,
        backend: Backend::Imap {
            imap: Endpoint { host: "127.0.0.1".into(), port: 1, security: Security::Tls },
            smtp: Endpoint { host: "127.0.0.1".into(), port: 1, security: Security::StartTls },
            username: None,
            save_sent: true,
            auth: Default::default(),
        },
        agent: AgentPolicy::default(),
        sync: Default::default(),
    }
}

fn engine() -> (Engine, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let e = Engine::open(Paths::in_dir(dir.path()), Box::new(MemorySecrets::default())).unwrap();
    (e, dir)
}

#[test]
fn accounts_persist_and_validate() {
    let (e, dir) = engine();
    e.save_account(account("hz"), Some("pw")).unwrap();
    assert!(e.save_account(account("bad id"), None).is_err());
    let e2 = Engine::open(Paths::in_dir(dir.path()), Box::new(MemorySecrets::default())).unwrap();
    assert_eq!(e2.accounts().len(), 1);
    e.remove_account("hz").unwrap();
    assert!(e.account("hz").is_err());
}

#[tokio::test]
async fn agent_cannot_send_without_policy() {
    let (e, _d) = engine();
    e.save_account(account("hz"), Some("pw")).unwrap();
    let d = e
        .create_draft(
            Compose { account: "hz".into(), to: vec!["a@b.c".into()], subject: "x".into(), ..Default::default() },
            Actor::Agent,
        )
        .unwrap();
    assert_eq!(d.origin, "agent");
    let err = e.send_draft(d.id, Actor::Agent).await.unwrap_err();
    assert_eq!(err.kind, zack_core::error::ErrorKind::Denied);
    assert!(err.message.contains("zack draft send"));
    assert_eq!(e.draft(d.id).unwrap().status, DraftStatus::Pending);
}

#[test]
fn draft_needs_recipient() {
    let (e, _d) = engine();
    e.save_account(account("hz"), None).unwrap();
    let err = e.create_draft(Compose { account: "hz".into(), ..Default::default() }, Actor::Human).unwrap_err();
    assert_eq!(err.kind, zack_core::error::ErrorKind::Config);
}

#[test]
fn build_message_headers() {
    let a = account("hz");
    let c = Compose {
        account: "hz".into(),
        to: vec!["Ada <ada@example.org>".into()],
        bcc: vec!["hidden@example.org".into()],
        subject: "Grüße".into(),
        body: "Hallo Ada".into(),
        ..Default::default()
    };
    let b = compose::build(&c, &a, None, &[]).unwrap();
    let raw = String::from_utf8_lossy(&b.raw);
    assert!(raw.contains("From: Me <hz@example.net>"), "{raw}");
    assert!(raw.contains("Message-ID: <"));
    assert!(raw.contains("@example.net>"));
    assert!(!raw.to_ascii_lowercase().contains("hidden@"), "bcc leaked: {raw}");
    assert_eq!(b.recipients.len(), 2);
    let parsed = zack_mime::parse(&b.raw);
    assert_eq!(parsed.subject, "Grüße");
    assert!(parsed.text.contains("Hallo Ada"));
}

#[test]
fn forward_carries_attachments() {
    let a = account("hz");
    let c = Compose {
        account: "hz".into(),
        to: vec!["x@example.org".into()],
        subject: "Fwd: report".into(),
        body: "FYI".into(),
        ..Default::default()
    };
    let files = vec![(b"%PDF-1.4".to_vec(), Some("report.pdf".to_string()), "application/pdf".to_string())];
    let b = compose::build(&c, &a, None, &files).unwrap();
    let p = zack_mime::parse(&b.raw);
    assert!(p.text.contains("FYI"));
    assert_eq!(p.attachments.len(), 1);
    assert_eq!(p.attachments[0].name.as_deref(), Some("report.pdf"));
    assert_eq!(zack_mime::attachments(&b.raw)[0].0, b"%PDF-1.4");
}

#[test]
fn html_alternative_with_attachment() {
    let a = account("hz");
    let c = Compose {
        account: "hz".into(),
        to: vec!["x@example.org".into()],
        subject: "Notes".into(),
        body: "**Bold** plan".into(),
        html: Some("<p><strong>Bold</strong> plan</p>".into()),
        ..Default::default()
    };
    let files = vec![(b"hello".to_vec(), Some("a.txt".to_string()), "text/plain".to_string())];
    let b = compose::build(&c, &a, None, &files).unwrap();
    let raw = String::from_utf8_lossy(&b.raw);
    assert!(raw.contains("multipart/mixed") && raw.contains("multipart/alternative"), "{raw}");
    let p = zack_mime::parse(&b.raw);
    assert!(p.has_html);
    assert!(p.text.contains("**Bold** plan"));
    assert_eq!(p.attachments.len(), 1);
    assert_eq!(zack_mime::html_body(&b.raw).unwrap().trim(), "<p><strong>Bold</strong> plan</p>");
}

#[test]
fn uploads_roundtrip_and_drafts_update() {
    let (e, _d) = engine();
    e.save_account(account("hz"), Some("pw")).unwrap();
    let up = e.save_upload("report.pdf", "application/pdf", b"%PDF-1.4").unwrap();
    assert_eq!(up.size, 8);
    let (bytes, name, mime) = e.upload(&up.id).unwrap();
    assert_eq!(
        (bytes.as_slice(), name.as_deref(), mime.as_str()),
        (&b"%PDF-1.4"[..], Some("report.pdf"), "application/pdf")
    );
    assert!(e.upload("../../etc/passwd").is_err(), "ids are validated");
    let d = e
        .create_draft(Compose { account: "hz".into(), to: vec!["a@b.c".into()], ..Default::default() }, Actor::Human)
        .unwrap();
    let mut c = d.compose.clone();
    c.subject = "Updated".into();
    c.attachments = vec![up.clone()];
    let d2 = e.update_draft(d.id, c, Actor::Human).unwrap();
    assert_eq!(d2.compose.subject, "Updated");
    assert_eq!(d2.compose.attachments, vec![up]);
}

#[test]
fn sync_exclude_is_trimmed_deduplicated_and_saved() {
    let (e, _d) = engine();
    e.save_account(account("hz"), Some("pw")).unwrap();
    let a = e.set_sync_exclude("hz", vec![" junk ".into(), "junk".into(), "".into(), "Newsletters".into()]).unwrap();
    assert_eq!(a.sync.exclude, vec!["junk", "Newsletters"]);
    assert!(a.sync.skips("Spam", zack_core::model::FolderRole::Junk), "roles match");
    assert_eq!(e.account("hz").unwrap().sync.exclude, vec!["junk", "Newsletters"], "persisted");
    assert_eq!(e.clear_cache().unwrap(), 0, "an empty cache clears to nothing");
}

#[test]
fn accounts_reorder_and_persist() {
    let (e, _d) = engine();
    for id in ["a", "b", "c"] {
        e.save_account(account(id), Some("pw")).unwrap();
    }
    let ids = |e: &Engine| e.accounts().into_iter().map(|a| a.id).collect::<Vec<_>>();
    e.reorder_accounts(&["c".into(), "a".into()]).unwrap();
    assert_eq!(ids(&e), ["c", "a", "b"]);
    e.reload_config().unwrap();
    assert_eq!(ids(&e), ["c", "a", "b"], "saved");
    assert!(e.reorder_accounts(&["nope".into()]).is_err());
}
