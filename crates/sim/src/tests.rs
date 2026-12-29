use zack_core::model::Flags;
use zack_core::source::{MailSource, MailTransport, SyncBatch, SyncOptions};

use super::*;

fn collect(batches: &mut Vec<SyncBatch>) -> impl FnMut(SyncBatch) -> Result<()> + Send + '_ {
    move |b| {
        batches.push(b);
        Ok(())
    }
}

#[tokio::test]
async fn sync_flags_move_and_deliver() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sim.db");
    let report = seed(&path, &SeedOptions { messages: 60, accounts: 2, ..Default::default() }).unwrap();
    assert_eq!(report.accounts.len(), 2);
    assert!(report.messages >= 120);
    let me = &report.accounts[0].email;

    let mut src = SimSource::connect(&path, me, 0).await.unwrap();
    let folders = src.list_folders().await.unwrap();
    assert!(folders.iter().any(|f| f.role == zack_core::model::FolderRole::Inbox));

    let mut batches = vec![];
    let opts = SyncOptions { window: 10_000, body_window: 5, batch_size: 50 };
    let cursor = src.sync_folder("INBOX", None, &opts, &mut collect(&mut batches)).await.unwrap();
    let msgs: Vec<_> = batches
        .iter()
        .flat_map(|b| match b {
            SyncBatch::Upsert(v) => v.clone(),
            _ => vec![],
        })
        .collect();
    assert!(!msgs.is_empty());
    assert_eq!(msgs.iter().filter(|m| m.complete).count(), 5.min(msgs.len()));

    // Nothing new: a snapshot and no upserts.
    let mut again = vec![];
    let cursor = src.sync_folder("INBOX", Some(&cursor), &opts, &mut collect(&mut again)).await.unwrap();
    assert!(matches!(again.as_slice(), [SyncBatch::Snapshot(s)] if s.len() == msgs.len()));

    // Flag and move one; deliver one from the other account.
    let rid = msgs[0].remote_id.clone();
    src.set_flags("INBOX", std::slice::from_ref(&rid), Flags::FLAGGED, true).await.unwrap();
    src.move_to("INBOX", &[rid], "Archive").await.unwrap();
    let other = &report.accounts[1];
    let t = SimTransport::new(&path, &other.email, 0);
    t.send(&other.email, std::slice::from_ref(me), b"From: x@y\r\nSubject: hi\r\n\r\nzebra-quokka").await.unwrap();

    let mut third = vec![];
    src.sync_folder("INBOX", Some(&cursor), &opts, &mut collect(&mut third)).await.unwrap();
    let snapshot = third.iter().find_map(|b| if let SyncBatch::Snapshot(s) = b { Some(s.len()) } else { None });
    assert_eq!(snapshot, Some(msgs.len() - 1), "moved message is gone from the inbox");
    let new: usize = third.iter().map(|b| if let SyncBatch::Upsert(v) = b { v.len() } else { 0 }).sum();
    assert_eq!(new, 1, "delivered message arrives");
    assert_eq!(src.search("INBOX", "zebra-quokka", 10).await.unwrap().len(), 1);
}

#[tokio::test]
async fn unknown_mailbox_is_an_auth_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sim.db");
    SimServer::open(&path).unwrap();
    let err = SimSource::connect(&path, "nobody@example.com", 0).await.err().unwrap();
    assert_eq!(err.kind, zack_core::error::ErrorKind::Auth);
}
