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
    let empty = Compose { account: "hz".into(), ..Default::default() };
    let err = e.create_draft(empty.clone(), Actor::Agent).unwrap_err();
    assert_eq!(err.kind, zack_core::error::ErrorKind::Config);
    // The composer saves what you have so far.
    e.create_draft(empty, Actor::Human).unwrap();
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

/// Put a raw message into the first simulated account's inbox and sync; returns its local id.
async fn arrives(e: &Engine, message_id: &str, raw: &str) -> i64 {
    let a = &e.accounts()[0];
    let raw = format!("Message-ID: <{message_id}>\r\n{}", raw.replace('\n', "\r\n"));
    let server = zack_sim::SimServer::open(&e.sim_path()).unwrap();
    server.append(&a.email, "INBOX", raw.as_bytes(), Default::default(), crate::now()).unwrap();
    e.sync(Some(&a.id), &SyncOptions::default()).await.unwrap();
    now_at(e, message_id).unwrap()
}

/// The message's current local id (ids change when mail moves).
fn now_at(e: &Engine, message_id: &str) -> Option<i64> {
    let a = e.accounts()[0].id.clone();
    e.store().ids_in_account(&a, &[message_id.to_string()]).unwrap().first().copied()
}

const HELLO: &str = "From: Ada <ada@example.org>\nTo: me@example.net\nSubject: Hello\n\nhi";

#[tokio::test]
async fn undo_of_flag_then_move_restores_both() {
    let (e, _d) = sim_engine().await;
    let id = arrives(&e, "u1@x", HELLO).await;
    let read = arrives(&e, "u2@x", HELLO).await;
    e.set_flags(&[read], Flags::SEEN, true).await.unwrap();
    e.in_changeset("triage", None, async {
        e.set_flags_as(&[id, read], Flags::SEEN, true, Actor::Agent).await.unwrap();
        e.move_as(&[id, read], "archive", Actor::Agent).await.unwrap();
    })
    .await;
    let cs = e.changesets(1, None).unwrap()[0].id;
    let (n, errors) = e.undo_changeset(cs).await.unwrap();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(n, 2);
    let seen = |mid: &str| {
        let m = e.summary(now_at(&e, mid).unwrap()).unwrap().unwrap();
        assert_eq!(m.folder, "INBOX");
        m.flags.contains(Flags::SEEN)
    };
    assert!(!seen("u1@x"), "unread again");
    assert!(seen("u2@x"), "was read before the agent came: stays read");
}

#[tokio::test]
async fn undo_restores_earlier_snooze_reminder_and_done() {
    let (e, _d) = sim_engine().await;
    let id = arrives(&e, "s1@x", HELLO).await;
    let t = e.store().thread_ref(id).unwrap();
    let (day, week) = (crate::now() + 86_400, crate::now() + 7 * 86_400);
    e.snooze(&[id], Some(day), Actor::Human).unwrap();
    e.remind(id, Some(day), Actor::Human).unwrap();
    e.in_changeset("agent", None, async {
        e.snooze(&[id], Some(week), Actor::Agent).unwrap();
        e.snooze(&[id], None, Actor::Agent).unwrap();
        e.followup_done(&[id], true, Actor::Agent).unwrap();
        e.remind(id, Some(week), Actor::Agent).unwrap();
    })
    .await;
    let cs = e.changesets(1, None).unwrap()[0].id;
    let (n, errors) = e.undo_changeset(cs).await.unwrap();
    assert!(n == 4 && errors.is_empty(), "{n} {errors:?}");
    assert_eq!(e.store().thread_times(&t).unwrap(), (Some(day), Some(day), None));
}

#[tokio::test]
async fn snoozed_mail_is_out_of_every_inbox_query() {
    let (e, _d) = sim_engine().await;
    let id = arrives(&e, "z1@x", HELLO).await;
    let found = |q: &str| {
        let rows = e.query(q, Query { limit: 1000, ..Default::default() }, Actor::Agent).unwrap();
        rows.iter().any(|m| m.id == id)
    };
    assert!(found("in:inbox is:unread"));
    e.snooze(&[id], Some(crate::now() + 3600), Actor::Human).unwrap();
    assert!(!found("in:inbox is:unread"));
    assert!(found("is:snoozed") && found("subject:hello"));
}

#[test]
fn settings_changes_keep_the_account_order() {
    let (e, _d) = engine();
    for id in ["a", "b", "c"] {
        e.save_account(account(id), None).unwrap();
    }
    e.set_appearance("a", Some("Work".into()), None).unwrap();
    e.set_policy("b", AgentPolicy { read: true, modify: false, send: false }).unwrap();
    assert_eq!(e.accounts().into_iter().map(|a| a.id).collect::<Vec<_>>(), ["a", "b", "c"]);
}

#[tokio::test]
async fn agents_cannot_get_around_the_policy() {
    let (e, _d) = sim_engine().await;
    let (open, closed) = (e.accounts()[0].id.clone(), e.accounts()[1].id.clone());
    let secret = e.query(&format!("account:{closed} in:inbox"), Query::default(), Actor::Human).unwrap()[0].id;
    e.set_policy(&closed, AgentPolicy { read: false, modify: false, send: false }).unwrap();

    let scoped = e.scope(Query::default(), Actor::Agent).unwrap();
    assert_eq!(scoped.accounts, std::slice::from_ref(&open));
    assert!(e.search_remote("the", &scoped).await.unwrap().iter().all(|m| m.account == open));
    assert!(e.scope(Query { account: Some(closed.clone()), ..Default::default() }, Actor::Agent).is_err());
    assert!(e.attachment_text(secret, 0, 0, Actor::Agent).await.is_err());
    // Quoting or forwarding someone else's mail from an allowed account is reading it, too.
    for (reply_to_id, forward_id) in [(Some(secret), None), (None, Some(secret))] {
        let c =
            Compose { account: open.clone(), to: vec!["a@b.c".into()], reply_to_id, forward_id, ..Default::default() };
        assert_eq!(e.create_draft(c, Actor::Agent).unwrap_err().kind, ErrorKind::Denied);
    }
    // A rule acts by itself later, so setting one up needs the right to modify everywhere it applies.
    let mut v = zack_core::config::View {
        id: "sneaky".into(),
        query: Some("the".into()),
        on_new: zack_core::config::ViewHook { skip_inbox: true, ..Default::default() },
        ..Default::default()
    };
    assert_eq!(e.save_view(v.clone(), Actor::Agent).unwrap_err().kind, ErrorKind::Denied);
    v.accounts = vec![open];
    e.save_view(v, Actor::Agent).unwrap();
    // Only drafts the agent wrote are its to delete.
    let mine = Compose { account: e.accounts()[0].id.clone(), to: vec!["a@b.c".into()], ..Default::default() };
    let theirs = e.create_draft(mine.clone(), Actor::Human).unwrap().id;
    let its = e.create_draft(mine, Actor::Agent).unwrap().id;
    assert!(e.delete_draft_as(theirs, Actor::Agent).is_err());
    e.delete_draft_as(its, Actor::Agent).unwrap();
}

#[tokio::test]
async fn view_counts_are_exact_and_match_the_list() {
    let (e, _d) = engine();
    e.dev_seed(&SeedOptions { messages: 2500, accounts: 1, ..Default::default() }, 0).unwrap();
    e.sync(None, &SyncOptions { window: 5000, ..Default::default() }).await.unwrap();
    let v = zack_core::config::View { id: "all".into(), query: Some("older:1m".into()), ..Default::default() };
    e.save_view(v, Actor::Human).unwrap();
    let info = e.view_infos(Actor::Human).unwrap().remove(0);
    let (mut rows, mut unread) = (0, 0);
    loop {
        let page = Query { threads: true, limit: 1000, offset: rows, ..Default::default() };
        let page = e.view_messages("all", page, Actor::Human).unwrap();
        if page.is_empty() {
            break;
        }
        rows += page.len();
    }
    loop {
        let page = Query { threads: true, unread: true, limit: 1000, offset: unread, ..Default::default() };
        let page = e.view_messages("all", page, Actor::Human).unwrap();
        if page.is_empty() {
            break;
        }
        unread += page.len();
    }
    assert!(rows > 1000, "more than one page: {rows}");
    assert_eq!((info.conversations, info.unread), (rows, unread));
}

#[tokio::test]
async fn bodies_of_unread_inbox_mail_are_prefetched() {
    let (e, _d) = sim_engine().await;
    e.clear_cache().unwrap();
    let mail = e.query("in:inbox is:unread newer:13d", Query::default(), Actor::Human).unwrap();
    assert!(!mail.is_empty());
    let cached = |id: i64| e.store().message_ref(id).unwrap().unwrap().complete;
    assert!(!cached(mail[0].id));
    e.sync(None, &SyncOptions::default()).await.unwrap();
    assert!(cached(mail[0].id), "the newest unread mail is local after a sync");
}

#[tokio::test]
async fn attachments_read_as_text() {
    let (e, _d) = sim_engine().await;
    let raw = "From: Ada <ada@example.org>\nTo: me@example.net\nSubject: Numbers\nMIME-Version: 1.0\nContent-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nsee attached\n--b\nContent-Type: application/octet-stream; name=q.csv\nContent-Disposition: attachment; filename=q.csv\nContent-Transfer-Encoding: base64\n\nYTtiCjE7Mgo=\n--b\nContent-Type: application/pdf; name=q.pdf\nContent-Disposition: attachment; filename=q.pdf\n\n%PDF-1.4\n--b--\n";
    let id = arrives(&e, "a1@x", raw).await;
    let t = e.attachment_text(id, 0, 0, Actor::Agent).await.unwrap();
    assert_eq!((t.text.as_str(), t.name.as_deref(), t.truncated), ("a;b\n1;2\n", Some("q.csv"), false));
    let err = e.attachment_text(id, 1, 0, Actor::Agent).await.unwrap_err();
    assert!(err.message.contains("zack attachment save"), "{}", err.message);
}

#[tokio::test]
async fn continued_runs_do_not_hide_older_changesets_when_paging() {
    let (e, _d) = sim_engine().await;
    let id = arrives(&e, "p1@x", HELLO).await;
    let act = async |name: Option<&str>, tag: &str| {
        e.in_changeset(tag, name, async { e.tag(&[id], &[tag.to_string()], &[], Actor::Agent).unwrap() }).await;
    };
    act(Some("run"), "t0").await;
    for i in 1..6 {
        act(None, &format!("t{i}")).await;
    }
    // The first run continues later and moves to the top.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    act(Some("run"), "t9").await;
    let (mut seen, mut before) = (vec![], None);
    loop {
        let page = e.changesets(2, before).unwrap();
        let Some(last) = page.last() else { break };
        before = Some(last.id);
        seen.extend(page.iter().map(|c| c.id));
    }
    assert_eq!(seen[0], 1, "the continued run is on top");
    let mut unique = seen.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!((seen.len(), unique.len()), (6, 6), "{seen:?}");
}

#[tokio::test]
async fn bulk_actions_undo_as_one() {
    let (e, _d) = sim_engine().await;
    let (a, b) = (arrives(&e, "b1@x", HELLO).await, arrives(&e, "b2@x", HELLO).await);
    e.in_changeset("bulk", None, async {
        e.tag(&[a, b], &["x".into()], &[], Actor::Agent).unwrap();
        e.snooze(&[a, b], Some(crate::now() + 3600), Actor::Agent).unwrap();
        e.followup_done(&[a, b], true, Actor::Agent).unwrap();
    })
    .await;
    let cs = e.changesets(1, None).unwrap().remove(0);
    assert_eq!((cs.entries, cs.undoable), (3, 3), "every bulk entry has an undo");
    assert_eq!(e.undo_changeset(cs.id).await.unwrap(), (3, vec![]));
    for id in [a, b] {
        let s = e.thread_state(id, Actor::Human).unwrap();
        assert!(s.tags.is_empty() && s.snoozed_until.is_none(), "{s:?}");
    }
}

#[tokio::test]
async fn a_move_that_fails_halfway_is_logged_and_undone() {
    let (e, _d) = sim_engine().await;
    let first = arrives(&e, "h1@x", HELLO).await;
    let (one, two) = (e.accounts()[0].id.clone(), e.accounts()[1].id.clone());
    let other = e.query(&format!("account:{two} in:inbox"), Query::default(), Actor::Human).unwrap()[0].id;
    // Only the first account has this folder.
    let acc = e.account(&one).unwrap();
    e.with_source(&acc, |s| Box::pin(async move { s.create_folder("Projects").await })).await.unwrap();
    e.sync(Some(&one), &SyncOptions::default()).await.unwrap();
    e.move_as(&[first, other], "Projects", Actor::Agent).await.unwrap_err();
    let cs = e.changesets(1, None).unwrap().remove(0);
    assert_eq!((cs.entries, cs.undoable), (1, 1), "the half that went through can be reviewed");
    e.undo_changeset(cs.id).await.unwrap();
    assert_eq!(e.summary(now_at(&e, "h1@x").unwrap()).unwrap().unwrap().folder, "INBOX");
}

#[tokio::test]
async fn mail_taken_back_from_a_rule_stays() {
    let (e, _d) = sim_engine().await;
    let v = zack_core::config::View {
        id: "ci".into(),
        query: Some("from:forge-ci.example".into()),
        on_new: zack_core::config::ViewHook { skip_inbox: true, ..Default::default() },
        ..Default::default()
    };
    e.save_view(v, Actor::Human).unwrap();
    let id = arrives(&e, "r1@x", "From: CI <builds@forge-ci.example>\nTo: x\nSubject: Red\n\nred").await;
    assert_eq!(e.summary(id).unwrap().unwrap().folder, "Archive", "the rule filed it");
    let cs = e.changesets(1, None).unwrap()[0].id;
    e.undo_changeset(cs).await.unwrap();
    e.sync(None, &SyncOptions::default()).await.unwrap();
    assert_eq!(e.summary(now_at(&e, "r1@x").unwrap()).unwrap().unwrap().folder, "INBOX");
    assert_eq!(e.changesets(10, None).unwrap().len(), 1, "the rule didn't run again");
}

#[tokio::test]
async fn processes_sharing_a_profile_see_each_others_settings() {
    let (server, dir) = sim_engine().await;
    let id = server.accounts()[0].id.clone();
    let cli = Engine::open(Paths::in_dir(dir.path()), Box::new(MemorySecrets::default())).unwrap();
    cli.set_policy(&id, AgentPolicy { read: false, modify: false, send: false }).unwrap();
    assert!(server.permits(Actor::Agent, &id, Permission::Read).is_err(), "the server follows the new policy");
    cli.set_appearance(&id, Some("Office".into()), None).unwrap();
    server.set_cache_budget(99).unwrap();
    let a = cli.account(&id).unwrap();
    assert_eq!((a.label.as_deref(), a.agent.read), (Some("Office"), false), "a save keeps others' changes");
}

#[tokio::test]
async fn a_removed_account_leaves_nothing_behind() {
    let (e, _d) = sim_engine().await;
    let (first, second) = (e.accounts()[0].clone(), e.accounts()[1].clone());
    let id = arrives(&e, "g1@x", HELLO).await;
    e.tag(&[id], &["mine".into()], &[], Actor::Agent).unwrap();
    e.create_draft(Compose { account: first.id.clone(), ..Default::default() }, Actor::Human).unwrap();
    e.remove_account(&first.id).unwrap();
    assert!(e.tags(None, Actor::Human).unwrap().is_empty());
    assert!(e.drafts(None).unwrap().is_empty() && e.activity(10).unwrap().is_empty());
    // The id can come back for another mailbox: it must not get the old one's session.
    e.save_account(AccountConfig { id: first.id.clone(), ..second.clone() }, None).unwrap();
    e.sync(Some(&first.id), &SyncOptions::default()).await.unwrap();
    let to_first = e.query(&format!("account:{} subject:hello", first.id), Query::default(), Actor::Human).unwrap();
    assert!(to_first.is_empty(), "{to_first:?}");
}

#[tokio::test]
async fn scrolling_reaches_all_mail_on_the_server() {
    let (e, _d) = engine();
    e.dev_seed(&SeedOptions { messages: 700, accounts: 1, ..Default::default() }, 0).unwrap();
    e.sync(None, &SyncOptions { window: 50, ..Default::default() }).await.unwrap();
    let mut seen = 0;
    loop {
        let q = Query { folder: Some("inbox".into()), threads: true, limit: 60, offset: seen, ..Default::default() };
        let n = e.list(&q).await.unwrap().len();
        seen += n;
        if n < 60 {
            break;
        }
    }
    let path = e.sim_path();
    let on_server = sim_counts(&path).unwrap().into_iter().find(|(_, f, _)| f == "INBOX").unwrap().2;
    let local = e.folders(None).unwrap().into_iter().find(|f| f.path == "INBOX").unwrap().total;
    assert_eq!(i64::from(local), on_server as i64, "all of it was fetched");
    let q = Query { folder: Some("inbox".into()), threads: true, limit: 1000, ..Default::default() };
    assert_eq!(seen, e.list(&q).await.unwrap().len());
}
