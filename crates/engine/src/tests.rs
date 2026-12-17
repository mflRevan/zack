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

/// A profile with simulated accounts, synced.
async fn sim_engine() -> (Engine, tempfile::TempDir) {
    let (e, dir) = engine();
    e.dev_seed(&SeedOptions { messages: 120, accounts: 2, ..Default::default() }, 0).unwrap();
    for r in e.sync(None, &SyncOptions::default()).await.unwrap() {
        assert!(r.errors.is_empty(), "{:?}", r.errors);
    }
    (e, dir)
}

#[tokio::test]
async fn sim_bulk_move_is_one_changeset_and_undoes() {
    let (e, _d) = sim_engine().await;
    let base = Query::default();
    let lists = e.select("in:inbox kind:list", base.clone(), Actor::Agent, 5000).unwrap();
    assert!(!lists.is_empty());
    let before = e.count("in:inbox kind:list", base.clone(), None, 10, Actor::Agent).unwrap()[0].1;

    e.in_changeset("archive lists", None, e.move_as(&lists, "archive", Actor::Agent)).await.unwrap();
    assert_eq!(e.count("in:inbox kind:list", base.clone(), None, 10, Actor::Agent).unwrap()[0].1, 0);

    let sets = e.changesets(10, None).unwrap();
    assert_eq!(sets.len(), 1, "one changeset for the whole call");
    assert_eq!(sets[0].title, "archive lists");
    let entries = e.changeset(sets[0].id).unwrap();
    assert!(entries.iter().all(|a| a.action == "move" && a.detail.is_some()));

    let (n, errors) = e.undo_changeset(sets[0].id).await.unwrap();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(n, entries.len());
    assert_eq!(e.count("in:inbox kind:list", base, None, 10, Actor::Agent).unwrap()[0].1, before);
}

#[tokio::test]
async fn sim_view_rule_files_new_mail() {
    let (e, _d) = sim_engine().await;
    let v = zack_core::config::View {
        id: "ci".into(),
        name: "CI".into(),
        query: Some("from:forge-ci.example".into()),
        on_new: zack_core::config::ViewHook { tag: true, skip_inbox: true, mark_read: false },
        ..Default::default()
    };
    e.save_view(v, Actor::Agent).unwrap();
    // Mail from before the rule existed stays where it is.
    let ci_inbox =
        |e: &Engine| e.count("in:inbox from:forge-ci.example", Query::default(), None, 1, Actor::Human).unwrap()[0].1;
    let old = ci_inbox(&e);

    let path = e.sim_path();
    let server = zack_sim::SimServer::open(&path).unwrap();
    let me = e.accounts()[0].email.clone();
    let raw = b"From: Forge CI <builds@forge-ci.example>\r\nTo: x\r\nSubject: Build failed: main\r\nMessage-ID: <ci-1@x>\r\n\r\nred";
    server.append(&me, "INBOX", raw, Default::default(), crate::now()).unwrap();
    e.sync(None, &SyncOptions::default()).await.unwrap();

    assert_eq!(ci_inbox(&e), old, "the new build mail skipped the inbox");
    let in_view = e.view_messages("ci", Query { limit: 500, ..Default::default() }, Actor::Human).unwrap();
    assert!(in_view.iter().any(|m| m.subject == "Build failed: main" && m.tags.contains(&"ci".to_string())));
    let sets = e.changesets(10, None).unwrap();
    assert!(sets.iter().any(|c| c.actor == "rule" && c.title.contains("CI")));
}

#[tokio::test]
async fn sim_changes_feed_and_digest() {
    let (e, _d) = sim_engine().await;
    let cursor = e.change_cursor().unwrap();
    let thread = e
        .query("in:inbox kind:personal", Query { limit: 200, threads: true, ..Default::default() }, Actor::Agent)
        .unwrap();
    let longest = thread.iter().max_by_key(|m| m.thread_size).unwrap();
    let digests = e.thread_digest(longest.id, 0, Actor::Agent).await.unwrap();
    assert_eq!(digests.len() as u32, longest.thread_size.max(1));
    if digests.len() > 1 {
        assert!(digests.iter().skip(1).all(|d| !d.text.contains("\n> ")), "quotes are cut");
    }
    e.set_flags_as(&[longest.id], Flags::FLAGGED, true, Actor::Agent).await.unwrap();
    let feed = e.changes(cursor, 100, None, Actor::Agent).await.unwrap();
    assert_eq!(feed.flags.len(), 1);
    assert!(feed.cursor > cursor);
    let again = e.changes(feed.cursor, 100, None, Actor::Agent).await.unwrap();
    assert!(again.flags.is_empty() && again.new.is_empty());
}

#[tokio::test]
async fn agents_only_see_readable_accounts_in_queries() {
    let (e, _d) = sim_engine().await;
    let hidden = e.accounts()[1].id.clone();
    let mut a = e.account(&hidden).unwrap();
    a.agent.read = false;
    e.save_account(a, None).unwrap();
    let rows = e.query("in:inbox", Query { limit: 1000, ..Default::default() }, Actor::Agent).unwrap();
    assert!(!rows.is_empty() && rows.iter().all(|m| m.account != hidden));
    assert!(e.query(&format!("account:{hidden}"), Query::default(), Actor::Agent).is_err());
}
