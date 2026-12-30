use zack_core::model::{Compose, DraftStatus, Flags, FolderRole};
use zack_core::source::{RemoteMessage, SyncBatch};

use crate::query::fts_query;
use crate::{ListQuery, Store};

fn msg(uid: u32, subject: &str, from: &str, body: &str, complete: bool) -> RemoteMessage {
    let head = format!(
        "From: {from}\r\nTo: me@example.net\r\nSubject: {subject}\r\nDate: Wed, 16 Dec 2026 10:{:02}:00 +0000\r\nMessage-ID: <{uid}@x>\r\n\r\n",
        uid % 60
    );
    let raw = if complete { format!("{head}{body}\r\n") } else { head };
    RemoteMessage {
        remote_id: uid.to_string(),
        flags: Flags::default(),
        received: None,
        size: raw.len() as u32,
        raw: raw.into_bytes(),
        complete,
    }
}

fn seeded() -> (Store, i64) {
    let mut s = Store::open_in_memory().unwrap();
    let inbox = s.upsert_folder("hz", "INBOX", FolderRole::Inbox).unwrap();
    s.apply(
        inbox,
        SyncBatch::Upsert(vec![
            msg(1, "Quarterly invoice", "Billing <billing@acme.com>", "Please pay 42 EUR.", true),
            msg(2, "Lunch tomorrow?", "Ada <ada@example.org>", "Pizza at noon", true),
            msg(3, "Server alert", "ops@acme.com", "", false),
        ]),
    )
    .unwrap();
    (s, inbox)
}

#[test]
fn list_orders_by_date_and_filters() {
    let (s, _) = seeded();
    let all = s.list(&ListQuery::default()).unwrap();
    assert_eq!(
        all.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(),
        ["Server alert", "Lunch tomorrow?", "Quarterly invoice"]
    );
    assert_eq!(all[0].date.as_deref(), Some("2026-12-16T10:03:00Z"));
    let by_role = s.list(&ListQuery { folder: Some("inbox".into()), ..Default::default() }).unwrap();
    assert_eq!(by_role.len(), 3);
    let none = s.list(&ListQuery { folder: Some("nope".into()), ..Default::default() }).unwrap();
    assert!(none.is_empty());
}

#[test]
fn search_body_subject_and_address() {
    let (s, _) = seeded();
    let q = ListQuery::default();
    assert_eq!(s.search("pizza", &q).unwrap()[0].subject, "Lunch tomorrow?");
    assert_eq!(s.search("invo", &q).unwrap()[0].subject, "Quarterly invoice");
    assert_eq!(s.search("from:acme", &q).unwrap().len(), 2);
    assert_eq!(s.search("subject:lunch OR subject:alert", &q).unwrap().len(), 2);
    // Garbage never errors.
    assert!(s.search("\"(*) AND: \"", &q).is_ok());
}

#[test]
fn snapshot_updates_flags_and_removes_missing() {
    let (mut s, inbox) = seeded();
    let stats =
        s.apply(inbox, SyncBatch::Snapshot(vec![("1".into(), Flags::SEEN), ("2".into(), Flags::default())])).unwrap();
    assert_eq!(stats.removed, 1);
    let unread = s.list(&ListQuery { unread: true, ..Default::default() }).unwrap();
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].subject, "Lunch tomorrow?");
    // Removed message is gone from the index too.
    assert!(s.search("alert", &ListQuery::default()).unwrap().is_empty());
    let f = &s.folders(Some("hz")).unwrap()[0];
    assert_eq!((f.total, f.unread), (2, 1));
}

#[test]
fn complete_on_demand_and_no_downgrade() {
    let (mut s, inbox) = seeded();
    let id = s.search("alert", &ListQuery::default()).unwrap()[0].id;
    assert!(!s.message_ref(id).unwrap().unwrap().complete);
    s.complete_message(id, &msg(3, "Server alert", "ops@acme.com", "Disk full on db1", true).raw).unwrap();
    assert!(s.detail(id).unwrap().unwrap().text.contains("Disk full"));
    // A later header-only upsert must not drop the body.
    s.apply(inbox, SyncBatch::Upsert(vec![msg(3, "Server alert", "ops@acme.com", "", false)])).unwrap();
    assert!(s.message_ref(id).unwrap().unwrap().complete);
    assert_eq!(s.search("disk", &ListQuery::default()).unwrap().len(), 1);
}

#[test]
fn reset_clears_folder() {
    let (mut s, inbox) = seeded();
    s.set_folder_cursor(inbox, "c1").unwrap();
    assert!(s.apply(inbox, SyncBatch::Reset).unwrap().reset);
    assert!(s.list(&ListQuery::default()).unwrap().is_empty());
    assert_eq!(s.folder_cursor(inbox).unwrap(), None);
}

#[test]
fn drafts_lifecycle() {
    let s = Store::open_in_memory().unwrap();
    let d = s
        .insert_draft(
            &Compose { account: "hz".into(), to: vec!["a@b.c".into()], subject: "Hi".into(), ..Default::default() },
            "agent",
        )
        .unwrap();
    assert_eq!(d.status, DraftStatus::Pending);
    s.set_draft_status(d.id, DraftStatus::Sent, None).unwrap();
    assert_eq!(s.drafts(Some(DraftStatus::Pending)).unwrap().len(), 0);
    assert_eq!(s.drafts(None).unwrap()[0].compose.subject, "Hi");
    assert!(s.delete_draft(d.id).unwrap());
    // An undo recipe of the deleted draft must never hit a later one.
    let next = s.insert_draft(&Compose { account: "hz".into(), ..Default::default() }, "human").unwrap();
    assert!(next.id > d.id);
}

#[test]
fn fts_query_translation() {
    assert_eq!(fts_query("hello"), Some("\"hello\"*".into()));
    assert_eq!(fts_query("from:ada OR x"), Some("addrs : \"ada\"* OR \"x\"*".into()));
    assert_eq!(fts_query("OR"), None);
    assert_eq!(fts_query("a\"b"), Some("\"a\"\"b\"*".into()));
}

fn threaded(uid: u32, mid: &str, refs: &str, subject: &str) -> RemoteMessage {
    let raw = format!(
        "From: a@x\r\nSubject: {subject}\r\nDate: Wed, 16 Dec 2026 11:{:02}:00 +0000\r\nMessage-ID: <{mid}>\r\n{refs}\r\nbody {uid}\r\n",
        uid % 60
    );
    RemoteMessage {
        remote_id: uid.to_string(),
        flags: Flags::default(),
        received: None,
        size: raw.len() as u32,
        raw: raw.into_bytes(),
        complete: true,
    }
}

#[test]
fn threads_group_conversations() {
    let mut s = Store::open_in_memory().unwrap();
    let inbox = s.upsert_folder("hz", "INBOX", FolderRole::Inbox).unwrap();
    let sent = s.upsert_folder("hz", "Sent", FolderRole::Sent).unwrap();
    s.apply(
        inbox,
        SyncBatch::Upsert(vec![
            threaded(1, "root@x", "", "Plan"),
            threaded(3, "c@x", "References: <root@x> <b@x>\r\n", "Re: Plan"),
            threaded(4, "other@x", "", "Unrelated"),
        ]),
    )
    .unwrap();
    s.apply(sent, SyncBatch::Upsert(vec![threaded(2, "b@x", "In-Reply-To: <root@x>\r\n", "Re: Plan")])).unwrap();
    let rows = s.list(&ListQuery { folder: Some("inbox".into()), threads: true, ..Default::default() }).unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    let plan = rows.iter().find(|m| m.subject == "Re: Plan").unwrap();
    assert_eq!(plan.thread_size, 3, "sent reply counts toward the conversation");
    let conv = s.thread(plan.id).unwrap();
    assert_eq!(conv.iter().map(|m| m.folder.as_str()).collect::<Vec<_>>(), ["INBOX", "Sent", "INBOX"]);
}

#[test]
fn bodies_compressed_evicted_and_search_survives() {
    let (mut s, _) = seeded();
    let (n, bytes, total) = s.cache_stats().unwrap();
    assert_eq!((n, total), (2, 3), "header-only message stores no body");
    assert!(bytes > 0);
    let evicted = s.evict(0).unwrap();
    assert_eq!(evicted, 2);
    assert_eq!(s.cache_stats().unwrap().0, 0);
    // Metadata and full-text entries remain.
    let hit = &s.search("pizza", &ListQuery::default()).unwrap()[0];
    assert!(!s.message_ref(hit.id).unwrap().unwrap().complete);
    assert_eq!(s.detail(hit.id).unwrap().unwrap().summary.subject, "Lunch tomorrow?");
}

#[test]
fn snapshot_keeps_extra_messages() {
    let (mut s, inbox) = seeded();
    s.apply(inbox, SyncBatch::Extra(vec![msg(900, "Old search hit", "x@y", "", false)])).unwrap();
    s.apply(
        inbox,
        SyncBatch::Snapshot(vec![
            ("1".into(), Flags::default()),
            ("2".into(), Flags::default()),
            ("3".into(), Flags::default()),
        ]),
    )
    .unwrap();
    assert_eq!(s.search("hit", &ListQuery::default()).unwrap().len(), 1);
}

#[test]
fn migrates_old_database() {
    let dir = std::env::temp_dir().join(format!("zack-mig-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.db");
    let _ = std::fs::remove_file(&path);
    {
        // The v0.1 schema, with one full and one header-only message.
        let c = rusqlite::Connection::open(&path).unwrap();
        c.execute_batch(
            "CREATE TABLE folders (id INTEGER PRIMARY KEY, account TEXT NOT NULL, path TEXT NOT NULL, role TEXT NOT NULL, cursor TEXT, synced_at INTEGER, UNIQUE (account, path));
             CREATE TABLE messages (id INTEGER PRIMARY KEY, folder_id INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE, remote_id TEXT NOT NULL, message_id TEXT, subject TEXT NOT NULL DEFAULT '', from_json TEXT, to_json TEXT NOT NULL DEFAULT '[]', date INTEGER, flags INTEGER NOT NULL DEFAULT 0, size INTEGER NOT NULL DEFAULT 0, has_attachments INTEGER NOT NULL DEFAULT 0, preview TEXT NOT NULL DEFAULT '', complete INTEGER NOT NULL DEFAULT 0, UNIQUE (folder_id, remote_id));
             CREATE TABLE bodies (message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE, raw BLOB NOT NULL);
             INSERT INTO folders VALUES (1, 'hz', 'INBOX', 'inbox', NULL, NULL);
             INSERT INTO messages (id, folder_id, remote_id, subject, complete) VALUES (1, 1, '1', 'Full', 1), (2, 1, '2', 'Headers', 0);
             INSERT INTO bodies VALUES (1, CAST('Message-ID: <r@x>\r\nSubject: Full\r\n\r\nhello' AS BLOB)), (2, CAST('Subject: Headers\r\n\r\n' AS BLOB));",
        )
        .unwrap();
    }
    let s = Store::open(&path).unwrap();
    let (cached, _, total) = s.cache_stats().unwrap();
    assert_eq!((cached, total), (1, 2), "header-only body dropped, full body kept");
    assert_eq!(s.raw(1).unwrap().unwrap(), b"Message-ID: <r@x>\r\nSubject: Full\r\n\r\nhello");
    assert_eq!(s.thread(1).unwrap().len(), 1);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gmail_all_mail_copies_hidden_and_archive_resolves() {
    let mut s = Store::open_in_memory().unwrap();
    let inbox = s.upsert_folder("g", "INBOX", FolderRole::Inbox).unwrap();
    let all = s.upsert_folder("g", "[Gmail]/All Mail", FolderRole::All).unwrap();
    // m1 is in the inbox (and All Mail); m2 only in All Mail = archived.
    s.apply(inbox, SyncBatch::Upsert(vec![threaded(1, "m1@x", "", "In the inbox")])).unwrap();
    s.apply(
        all,
        SyncBatch::Upsert(vec![threaded(10, "m1@x", "", "In the inbox"), threaded(11, "m2@x", "", "Archived")]),
    )
    .unwrap();
    let everything = s.list(&ListQuery::default()).unwrap();
    assert_eq!(everything.len(), 2, "no duplicate of the inbox message: {everything:?}");
    let archive =
        s.list(&ListQuery { account: Some("g".into()), folder: Some("archive".into()), ..Default::default() }).unwrap();
    assert_eq!(archive.iter().map(|m| m.subject.as_str()).collect::<Vec<_>>(), ["Archived"]);
    assert_eq!(s.search("inbox", &ListQuery::default()).unwrap().len(), 1, "search shows one copy");
    let id = s.search("inbox", &ListQuery::default()).unwrap()[0].id;
    assert_eq!(s.thread(id).unwrap().len(), 1);
    assert_eq!(s.summary(id).unwrap().unwrap().thread_size, 1, "copies count once in thread sizes");
}

#[test]
fn tags_notes_and_snooze_follow_the_conversation() {
    let (mut s, _) = seeded();
    let id = s.list(&ListQuery::default()).unwrap().iter().find(|m| m.subject == "Lunch tomorrow?").unwrap().id;
    let t = s.thread_ref(id).unwrap();
    assert_eq!(s.add_tags(&t, &["  To Do ".into(), "to-do".into(), "".into()], "agent").unwrap(), vec!["to-do"]);
    s.set_note(&t, Some("Ada asks about lunch."), "agent").unwrap();
    let row = s.summary(id).unwrap().unwrap();
    assert_eq!((row.tags.clone(), row.note), (vec!["to-do".to_string()], true));
    let tagged = s.list(&ListQuery { tag: Some("to-do".into()), ..Default::default() }).unwrap();
    assert_eq!(tagged.len(), 1);
    assert_eq!(s.tags(None).unwrap()[0].conversations, 1);

    // Snoozed: gone from the inbox, listed under snoozed; back when the time has passed.
    s.set_snooze(&t, Some(crate::now() + 3600)).unwrap();
    let inbox = |s: &Store| s.list(&ListQuery { folder: Some("inbox".into()), ..Default::default() }).unwrap();
    assert!(!inbox(&s).iter().any(|m| m.id == id));
    assert_eq!(s.list(&ListQuery { snoozed: true, ..Default::default() }).unwrap().len(), 1);
    s.set_snooze(&t, Some(crate::now() - 1)).unwrap();
    let back = inbox(&s);
    assert_eq!(back[0].id, id, "back from snooze: on top");
    assert_eq!(s.thread_state(&t).unwrap().note.as_deref(), Some("Ada asks about lunch."));
    assert_eq!(s.remove_tags(&t, &["to-do".into()]).unwrap(), vec!["to-do"]);
}

#[test]
fn followups_needs_reply_and_waiting() {
    let (s0, _) = seeded();
    let mut s = s0;
    let sent = s.upsert_folder("hz", "Sent", FolderRole::Sent).unwrap();
    let mut mine = msg(10, "Contract draft", "Me <me@example.net>", "Thoughts?", true);
    mine.raw = String::from_utf8(mine.raw).unwrap().replace("To: me@example.net", "To: bob@example.org").into_bytes();
    s.apply(sent, SyncBatch::Upsert(vec![mine])).unwrap();
    let me = vec![("hz".to_string(), "me@example.net".to_string())];
    let forever = 100 * 365 * 86400;
    let needs = |s: &Store| -> Vec<String> {
        s.followups(crate::FollowUp::NeedsReply, &me, 0, forever, 50).unwrap().into_iter().map(|m| m.subject).collect()
    };
    // Ada never heard from us: not on the list until an agent tags it.
    assert!(!needs(&s).contains(&"Lunch tomorrow?".to_string()));
    let lunch = s.list(&ListQuery::default()).unwrap().into_iter().find(|m| m.subject == "Lunch tomorrow?").unwrap();
    s.add_tags(&s.thread_ref(lunch.id).unwrap(), &["needs-reply".into()], "agent").unwrap();
    assert!(needs(&s).contains(&"Lunch tomorrow?".to_string()));
    assert!(!needs(&s).contains(&"Contract draft".to_string()), "your own message never needs your reply");
    // Someone you have written to: on the list by itself.
    let mut to_billing = msg(11, "Invoice question", "Me <me@example.net>", "Which invoice?", true);
    to_billing.raw = String::from_utf8(to_billing.raw)
        .unwrap()
        .replace("To: me@example.net", "To: billing@acme.com")
        .replace("Date: Wed, 16 Dec 2026 10:11", "Date: Tue, 15 Dec 2026 10:11")
        .into_bytes();
    s.apply(sent, SyncBatch::Upsert(vec![to_billing])).unwrap();
    assert!(needs(&s).contains(&"Quarterly invoice".to_string()));
    let waiting = s.followups(crate::FollowUp::Waiting, &me, 0, forever, 50).unwrap();
    let subjects: Vec<&str> = waiting.iter().map(|m| m.subject.as_str()).collect();
    assert!(subjects.contains(&"Contract draft"));
    let waiting: Vec<_> = waiting.into_iter().filter(|m| m.subject == "Contract draft").collect();
    // Done takes it off the list.
    s.set_done(&s.thread_ref(waiting[0].id).unwrap(), true).unwrap();
    assert!(
        !s.followups(crate::FollowUp::Waiting, &me, 0, forever, 50)
            .unwrap()
            .iter()
            .any(|m| m.subject == "Contract draft")
    );
}

#[test]
fn activity_log_and_senders() {
    let (s, _) = seeded();
    let id = s.log_activity("agent", "tag", Some("hz"), "tagged 1 conversation", Some("{}"), None, None).unwrap();
    assert!(s.activity(10).unwrap()[0].can_undo);
    s.mark_undone(id).unwrap();
    assert!(!s.activity(10).unwrap()[0].can_undo);
    s.set_own_addresses(&["me@example.net".into()]).unwrap();
    let senders = s.senders(None, 0, 10).unwrap();
    assert!(senders.iter().any(|x| x.address == "ada@example.org"));
    s.propose_unsubscribe("hz", "billing@acme.com", Some("never opened")).unwrap();
    assert_eq!(s.senders(None, 0, 10).unwrap()[0].address, "billing@acme.com", "proposals first");
}

#[test]
fn query_language() {
    use crate::parse_query;
    let now = 1_797_379_200;
    let (q, text) =
        parse_query("in:inbox is:unread kind:list -tag:done older:30d from:ada invoice", ListQuery::default(), now)
            .unwrap();
    assert_eq!(q.folders, vec!["inbox"]);
    assert!(q.unread);
    assert_eq!(q.kinds, vec!["list"]);
    assert_eq!(q.not_tags, vec!["done"]);
    assert_eq!(q.before, Some(now - 30 * 86_400));
    assert_eq!(text, "from:ada invoice");
    assert!(parse_query("is:unred", ListQuery::default(), now).unwrap_err().message.contains("unknown is:"));
    assert!(parse_query("colour:red", ListQuery::default(), now).unwrap_err().message.contains("unknown operator"));
    let (_, text) = parse_query("see https://example.com/x", ListQuery::default(), now).unwrap();
    assert_eq!(text, "see https://example.com/x");
}

#[test]
fn kinds_known_select_count_and_feed() {
    let (mut s, inbox) = seeded();
    let sent = s.upsert_folder("hz", "Sent", FolderRole::Sent).unwrap();
    let start = s.change_seq().unwrap();
    let mut list = msg(10, "Weekly digest", "News <news@shop.example>", "Deals", true);
    list.raw = format!("List-Id: <shop.example>\r\n{}", String::from_utf8(list.raw).unwrap()).into_bytes();
    s.apply(inbox, SyncBatch::Upsert(vec![list])).unwrap();
    let mut reply = msg(11, "Re: Lunch tomorrow?", "Me <me@example.net>", "Sure", true);
    reply.raw = String::from_utf8(reply.raw).unwrap().replace("To: me@example.net", "To: ada@example.org").into_bytes();
    s.apply(sent, SyncBatch::Upsert(vec![reply])).unwrap();

    let rows = s.list(&ListQuery { folder: Some("inbox".into()), ..Default::default() }).unwrap();
    let kind = |subject: &str| rows.iter().find(|m| m.subject == subject).and_then(|m| m.kind.clone());
    assert_eq!(kind("Weekly digest").as_deref(), Some("list"));
    assert_eq!(kind("Lunch tomorrow?").as_deref(), Some("personal"));
    assert!(rows.iter().find(|m| m.subject == "Lunch tomorrow?").unwrap().known, "replied to ada before");

    let lists = ListQuery { kinds: vec!["list".into()], ..Default::default() };
    assert_eq!(s.select_ids("", &lists, 100).unwrap().len(), 1);
    let by_kind =
        s.count("", &ListQuery { folder: Some("inbox".into()), ..Default::default() }, Some("kind"), 10).unwrap();
    assert!(by_kind.iter().any(|(k, n, _)| k == "list" && *n == 1));
    assert!(s.count("", &ListQuery::default(), Some("colour"), 10).is_err());

    let (changes, next) = s.changes_since(start, 100).unwrap();
    assert_eq!(changes.iter().filter(|c| c.kind == "new").count(), 2);
    s.set_flags(&[changes[0].message], Flags::SEEN, true).unwrap();
    s.delete_messages(&[changes[0].message]).unwrap();
    let (more, _) = s.changes_since(next, 100).unwrap();
    assert_eq!(more.iter().map(|c| c.kind.as_str()).collect::<Vec<_>>(), vec!["flags", "removed"]);
}

#[test]
fn changesets_group_activity() {
    let (s, _) = seeded();
    let c = s.create_changeset("agent", "triage", Some("morning")).unwrap();
    s.log_activity("agent", "tag", Some("hz"), "tagged", Some("{}"), Some(c), Some(r#"[{"subject":"x"}]"#)).unwrap();
    s.log_activity("agent", "move", Some("hz"), "moved", None, Some(c), None).unwrap();
    assert_eq!(s.find_changeset("agent", "morning", 0).unwrap(), Some(c));
    let list = s.changesets(10, None).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].entries, list[0].undoable), (2, 1));
    let entries = s.changeset_entries(c).unwrap();
    assert_eq!(entries[0].detail.as_ref().unwrap()[0]["subject"], "x");
}

#[test]
fn text_terms_match_the_right_header() {
    use crate::parse_query;
    let mut s = Store::open_in_memory().unwrap();
    let inbox = s.upsert_folder("hz", "INBOX", FolderRole::Inbox).unwrap();
    let raw = |uid: u32, from: &str, to: &str, subject: &str| {
        let raw = format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nMessage-ID: <{uid}@x>\r\n\r\nbody\r\n");
        RemoteMessage {
            remote_id: uid.to_string(),
            flags: Flags::default(),
            received: Some(i64::from(uid)),
            size: 1,
            raw: raw.into_bytes(),
            complete: true,
        }
    };
    s.apply(
        inbox,
        SyncBatch::Upsert(vec![
            raw(1, "Ada <ada@work.example>", "Bob <bob@home.example>", "Atlas contract"),
            raw(2, "Bob <bob@home.example>", "Ada <ada@work.example>", "Atlas plan"),
            raw(3, "Shop <news@shop.example>", "Ada <ada@work.example>", "Sale"),
        ]),
    )
    .unwrap();
    let ids = |q: &str| {
        let (lq, text) = parse_query(q, ListQuery::default(), 0).unwrap();
        let mut v = s.select_ids(&text, &lq, 100).unwrap();
        v.sort_unstable();
        assert_eq!(s.count(&text, &lq, None, 1).unwrap()[0].1 as usize, v.len());
        assert_eq!(s.search(&text, &lq).unwrap().len(), v.len());
        v
    };
    assert_eq!(ids("from:ada"), [1]);
    assert_eq!(ids("to:ada"), [2, 3]);
    assert_eq!(ids("from:home.example"), [2]);
    assert_eq!(ids("atlas -contract"), [2]);
    assert_eq!(ids("-from:ada"), [2, 3]);
    assert_eq!(ids("contract OR from:shop.example"), [1, 3]);
    assert_eq!(ids("atlas from:bob OR sale"), [2, 3]);
    for bad in ["from:", "in:", "tag:", "known:maybe"] {
        assert!(parse_query(bad, ListQuery::default(), 0).is_err(), "{bad}");
    }
    let (q, _) = parse_query("after:2026-12-01", ListQuery::default(), 0).unwrap();
    assert_eq!(q.after, Some(1_796_083_200), "from midnight");
}

#[test]
fn message_ids_are_never_reused() {
    let (mut s, inbox) = seeded();
    let newest = s.max_message_id().unwrap();
    s.delete_messages(&[newest]).unwrap();
    s.apply(inbox, SyncBatch::Upsert(vec![msg(77, "Later", "x@y", "", false)])).unwrap();
    let new = s.max_message_id().unwrap();
    assert!(new > newest, "{new} must not be {newest} again");
    assert_eq!(s.newer_than(newest, "inbox", 10).unwrap().len(), 1, "cursors see it");
}

/// Databases as earlier versions left them. After each release, add its structure here (see
/// `upgrades/0.1.0.sql`); scripts/lifecycle_check.py also upgrades from the real last release.
fn earlier_versions() -> Vec<(&'static str, String)> {
    let released = include_str!("upgrades/0.1.0.sql").replace("\r\n", "\n");
    // Development builds of one day had another `id_floor`; 0.1.0 then failed to start on them.
    let cut = |sql: &str, from: &str, to: &str| {
        let a = sql.find(from).unwrap_or_else(|| panic!("{from}"));
        let b = a + sql[a..].find(to).unwrap() + to.len();
        format!("{}{}", &sql[..a], &sql[b..])
    };
    let mut interim = cut(&released, "CREATE TABLE id_floor", ";\n");
    interim = cut(&interim, "CREATE TRIGGER messages_id_floor", "END;\n");
    interim = cut(&interim, "CREATE TRIGGER drafts_id_floor", "END;\n");
    interim = cut(&interim, "INSERT INTO id_floor", ";\n");
    interim.push_str(
        "CREATE TABLE id_floor (one INTEGER PRIMARY KEY CHECK (one = 1), id INTEGER NOT NULL);
         INSERT INTO id_floor VALUES (1, 41);
         CREATE TRIGGER messages_id_floor AFTER DELETE ON messages BEGIN UPDATE id_floor SET id = max(id, old.id); END;",
    );
    vec![("0.1.0", released), ("interim", interim)]
}

fn shape(c: &rusqlite::Connection) -> Vec<(String, Vec<String>)> {
    let mut st = c.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").unwrap();
    let tables: Vec<String> = st.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    let columns = |t: &str| {
        let mut st = c.prepare(&format!("PRAGMA table_info(\"{t}\")")).unwrap();
        let mut v: Vec<String> = st.query_map([], |r| r.get(1)).unwrap().map(Result::unwrap).collect();
        v.sort();
        v
    };
    tables.iter().map(|t| (t.clone(), columns(t))).collect()
}

#[test]
fn databases_of_earlier_versions_upgrade_and_keep_their_data() {
    let fresh = Store::open_in_memory().unwrap();
    for (name, sql) in earlier_versions() {
        let dir = std::env::temp_dir().join(format!("zack-up-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("zack.db");
        let _ = std::fs::remove_file(&path);
        {
            let c = rusqlite::Connection::open(&path).unwrap();
            c.execute_batch(&sql).unwrap_or_else(|e| panic!("{name}: {e}"));
            c.execute_batch(
                "INSERT INTO folders (id, account, path, role) VALUES (1, 'hz', 'INBOX', 'inbox');
                 INSERT INTO messages (id, folder_id, remote_id, message_id, thread_key, subject) VALUES (40, 1, '1', 'a@x', 'a@x', 'Kept');
                 INSERT INTO thread_tags VALUES ('hz', 'a@x', 'mine', 'human', 1);
                 INSERT INTO drafts (account, compose, status, origin, created_at) VALUES ('hz', '{\"account\":\"hz\",\"subject\":\"Unsent\"}', 'pending', 'human', 1);",
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        for round in 0..2 {
            let mut s = Store::open(&path).unwrap_or_else(|e| panic!("{name}, round {round}: {}", e.message));
            assert_eq!(shape(&s.conn), shape(&fresh.conn), "{name}: same tables and columns as a new database");
            let kept = s.summary(40).unwrap().unwrap();
            assert_eq!((kept.subject.as_str(), kept.tags.as_slice()), ("Kept", &["mine".to_string()][..]), "{name}");
            assert_eq!(s.drafts(None).unwrap()[0].compose.subject, "Unsent", "{name}");
            // It works, not only opens: new mail, deleting, drafts.
            s.apply(1, SyncBatch::Upsert(vec![msg(100 + round, "New", "x@y", "hi", true)])).unwrap();
            let id = s.max_message_id().unwrap();
            assert!(id > 40 && (name != "interim" || id > 41), "{name}: {id}");
            s.delete_messages(&[id]).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_failed_upgrade_changes_nothing() {
    let dir = std::env::temp_dir().join(format!("zack-fail-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("zack.db");
    let _ = std::fs::remove_file(&path);
    let c = rusqlite::Connection::open(&path).unwrap();
    // `drafts` is something this version can't use.
    c.execute_batch(include_str!("upgrades/0.1.0.sql")).unwrap();
    c.execute_batch("DROP TABLE drafts; CREATE VIEW drafts AS SELECT 1 AS id; CREATE TRIGGER t AFTER INSERT ON folders BEGIN SELECT 1; END;")
        .unwrap();
    let dump = |c: &rusqlite::Connection| -> Vec<Option<String>> {
        let mut st = c.prepare("SELECT sql FROM sqlite_master ORDER BY name").unwrap();
        st.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    };
    let before = dump(&c);
    let err = Store::open(&path).err().expect("can't be opened");
    assert!(err.message.contains("left unchanged"), "{}", err.message);
    assert_eq!(dump(&c), before);
    drop(c);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn opening_an_upgraded_database_needs_no_write_lock() {
    let dir = std::env::temp_dir().join(format!("zack-lock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("zack.db");
    drop(Store::open(&path).unwrap());
    // Another process is writing for a long time (a first sync): a CLI call must still start.
    let busy = rusqlite::Connection::open(&path).unwrap();
    busy.execute_batch("BEGIN IMMEDIATE").unwrap();
    let started = std::time::Instant::now();
    let s = Store::open(&path).unwrap();
    assert!(s.list(&ListQuery::default()).unwrap().is_empty());
    assert!(started.elapsed().as_secs() < 5);
    drop((s, busy));
    std::fs::remove_dir_all(&dir).unwrap();
}
