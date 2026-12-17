//! Turning a [`Compose`] into a sendable RFC 5322 message.

use lettre::Message;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart, header::ContentType};
use zack_core::config::AccountConfig;
use zack_core::model::{Compose, MessageDetail};
use zack_core::{Error, Result};

pub struct Built {
    pub raw: Vec<u8>,
    /// Envelope recipients (to + cc + bcc).
    pub recipients: Vec<String>,
}

/// Fill recipients and subject of a reply from the original, when not given.
pub fn fill_reply(c: &mut Compose, original: &MessageDetail, account: &AccountConfig) {
    if c.to.is_empty() {
        let from_me = original.summary.from.as_ref().is_some_and(|f| f.email.eq_ignore_ascii_case(&account.email));
        let targets = if from_me {
            // Replying to our own message: go to its recipients.
            original.summary.to.clone()
        } else if !original.reply_to.is_empty() {
            original.reply_to.clone()
        } else {
            original.summary.from.clone().into_iter().collect()
        };
        c.to = targets.iter().map(ToString::to_string).collect();
    }
    if c.subject.trim().is_empty() {
        let s = &original.summary.subject;
        c.subject = if s.len() >= 3 && s[..3].eq_ignore_ascii_case("re:") { s.clone() } else { format!("Re: {s}") };
    }
}

fn mailbox(s: &str) -> Result<Mailbox> {
    s.trim().parse().map_err(|e| Error::config(format!("invalid address {s:?}: {e}")))
}

fn new_message_id(email: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    let domain = email.rsplit_once('@').map_or("zack.local", |(_, d)| d);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    h.write_u128(nanos);
    format!("<{nanos:x}.{:016x}@{domain}>", h.finish())
}

/// A file to attach: (bytes, file name, MIME type).
pub type FileAttachment = (Vec<u8>, Option<String>, String);

pub fn build(
    c: &Compose,
    account: &AccountConfig,
    original: Option<&MessageDetail>,
    files: &[FileAttachment],
) -> Result<Built> {
    let from = Mailbox::new(
        account.name.clone(),
        account.email.parse().map_err(|e| Error::config(format!("account email: {e}")))?,
    );
    let mut b =
        Message::builder().from(from).subject(&c.subject).date_now().message_id(Some(new_message_id(&account.email)));
    for to in &c.to {
        b = b.to(mailbox(to)?);
    }
    for cc in &c.cc {
        b = b.cc(mailbox(cc)?);
    }
    for bcc in &c.bcc {
        b = b.bcc(mailbox(bcc)?);
    }
    if let Some(orig) = original
        && let Some(mid) = &orig.message_id
    {
        let mid = format!("<{}>", mid.trim_matches(['<', '>']));
        let mut refs: Vec<String> =
            orig.references.iter().map(|r| format!("<{}>", r.trim_matches(['<', '>']))).collect();
        refs.push(mid.clone());
        b = b.in_reply_to(mid).references(refs.join(" "));
    }
    let html = c.html.as_ref().filter(|h| !h.trim().is_empty());
    let msg = if files.is_empty() {
        match html {
            Some(h) => b.multipart(MultiPart::alternative_plain_html(c.body.clone(), h.clone())),
            None => b.header(ContentType::TEXT_PLAIN).body(c.body.clone()),
        }
    } else {
        let mut mixed = match html {
            Some(h) => MultiPart::mixed().multipart(MultiPart::alternative_plain_html(c.body.clone(), h.clone())),
            None => MultiPart::mixed().singlepart(SinglePart::plain(c.body.clone())),
        };
        for (bytes, name, mime) in files {
            let ct = ContentType::parse(mime).unwrap_or(ContentType::parse("application/octet-stream").expect("valid"));
            mixed = mixed.singlepart(
                Attachment::new(name.clone().unwrap_or_else(|| "attachment".into())).body(bytes.clone(), ct),
            );
        }
        b.multipart(mixed)
    }
    .map_err(|e| Error::config(format!("cannot build message: {e}")))?;
    let recipients = msg.envelope().to().iter().map(ToString::to_string).collect();
    Ok(Built { raw: msg.formatted(), recipients })
}
