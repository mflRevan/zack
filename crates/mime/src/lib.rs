//! RFC 5322 / MIME parsing into zack's domain shapes.

mod digest;
mod html;

use mail_parser::{AddressList, MessageParser};
use zack_core::model::{Address, Attachment};

pub use digest::{Digest, digest, digest_mail};
pub use html::html_to_text;

/// Everything zack extracts from a raw message. Works on header-only input too
/// (body fields are then empty).
#[derive(Debug, Clone, Default)]
pub struct Parsed {
    pub subject: String,
    pub from: Option<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub reply_to: Vec<Address>,
    /// Unix seconds from the Date header.
    pub date: Option<i64>,
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub text: String,
    pub has_html: bool,
    pub attachments: Vec<Attachment>,
    /// The List-Unsubscribe header (`<https://…>, <mailto:…>`).
    pub list_unsubscribe: Option<String>,
    /// List-Unsubscribe-Post: List-Unsubscribe=One-Click (RFC 8058).
    pub one_click: bool,
    /// Sent to many or by a machine: a mailing list, bulk precedence or an auto-submitted message.
    pub bulk: bool,
    /// Has a List-Id or List-Unsubscribe header (a mailing list or newsletter).
    pub list: bool,
    /// Has a calendar invitation (text/calendar part).
    pub invite: bool,
}

/// Machine sender addresses (no-reply and friends), when headers don't say so.
pub fn machine_sender(email: &str) -> bool {
    let e = email.to_ascii_lowercase();
    let local = e.split('@').next().unwrap_or("");
    ["no-reply", "noreply", "donotreply", "do-not-reply", "newsletter", "notification", "mailer-daemon", "bounce"]
        .iter()
        .any(|m| local.contains(m))
        || ["news", "info", "marketing", "alerts", "builds", "orders", "billing", "receipts"].contains(&local)
}

impl Parsed {
    /// What kind of mail this is: `list` (newsletters, mailing lists), `automated`
    /// (notifications, receipts, auto-replies) or `personal` (written by a person).
    pub fn kind(&self) -> &'static str {
        if self.list {
            "list"
        } else if self.bulk || self.from.as_ref().is_some_and(|a| machine_sender(&a.email)) {
            "automated"
        } else {
            "personal"
        }
    }

    /// First `max` chars of the body for list views: entities decoded, invisible
    /// padding (zero-width joiners, soft hyphens that newsletters use to pad previews) removed,
    /// whitespace collapsed.
    pub fn preview(&self, max: usize) -> String {
        let head: String = self.text.chars().take(max * 4).collect();
        let decoded = html::decode_text(&head);
        let mut out = String::with_capacity(max);
        let mut n = 0;
        let mut last_space = true;
        for c in decoded.chars() {
            if n >= max {
                break;
            }
            if is_invisible(c) {
                continue;
            }
            if c.is_whitespace() {
                if !last_space {
                    out.push(' ');
                    n += 1;
                }
                last_space = true;
            } else {
                out.push(c);
                n += 1;
                last_space = false;
            }
        }
        out.trim_end().to_string()
    }
}

fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{034F}' | '\u{00AD}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' | '\u{180E}')
}

pub fn parse(raw: &[u8]) -> Parsed {
    let Some(msg) = MessageParser::new().parse(raw) else {
        return Parsed::default();
    };

    let text = if let Some(t) = msg.body_text(0).filter(|t| !t.trim().is_empty()) {
        // mail-parser synthesizes text from HTML when no text part exists; that is fine.
        t.into_owned()
    } else if let Some(h) = msg.body_html(0) {
        html_to_text(&h)
    } else {
        String::new()
    };

    let attachments = msg
        .attachments()
        .enumerate()
        .map(|(i, p)| Attachment {
            index: i as u32,
            name: p.attachment_name().map(str::to_string),
            mime: p
                .content_type()
                .map(|ct| match ct.subtype() {
                    Some(st) => format!("{}/{}", ct.ctype(), st),
                    None => ct.ctype().to_string(),
                })
                .unwrap_or_else(|| "application/octet-stream".into()),
            size: p.decoded_len() as u32,
        })
        .collect();

    Parsed {
        subject: msg.subject().unwrap_or_default().to_string(),
        from: msg.from().and_then(|l| addresses(l).into_iter().next()),
        to: msg.to().map(addresses).unwrap_or_default(),
        cc: msg.cc().map(addresses).unwrap_or_default(),
        reply_to: msg.reply_to().map(addresses).unwrap_or_default(),
        date: msg.date().map(|d| d.to_timestamp()),
        message_id: msg.message_id().map(str::to_string),
        in_reply_to: msg.in_reply_to().and_then(|l| l.first().map(str::to_string)),
        references: msg.references().map(|l| l.iter().map(str::to_string).collect()).unwrap_or_default(),
        text,
        has_html: msg.html_body().any(|p| p.is_content_type("text", "html")),
        attachments,
        list_unsubscribe: header_text(&msg, "List-Unsubscribe"),
        one_click: header_text(&msg, "List-Unsubscribe-Post")
            .is_some_and(|v| v.to_ascii_lowercase().contains("list-unsubscribe=one-click")),
        bulk: header_text(&msg, "List-Id").is_some()
            || header_text(&msg, "List-Unsubscribe").is_some()
            || header_text(&msg, "Precedence")
                .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "bulk" | "list" | "junk"))
            || header_text(&msg, "Auto-Submitted").is_some_and(|v| !v.trim().eq_ignore_ascii_case("no")),
        list: header_text(&msg, "List-Id").is_some() || header_text(&msg, "List-Unsubscribe").is_some(),
        invite: msg.parts().any(|p| p.is_content_type("text", "calendar")),
    }
}

/// A header's raw text (unfolded, trimmed), if present.
fn header_text(msg: &mail_parser::Message<'_>, name: &str) -> Option<String> {
    msg.headers()
        .get(name)
        .map(|h| String::from_utf8_lossy(h.raw_value()).split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|v| !v.is_empty())
}

/// The ways to unsubscribe a List-Unsubscribe header offers: (https URLs, mailto addresses).
pub fn unsubscribe_targets(header: &str) -> (Vec<String>, Vec<String>) {
    let (mut web, mut mail) = (vec![], vec![]);
    for part in header.split(',') {
        let t = part.trim().trim_start_matches('<').trim_end_matches('>').trim();
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("https://") {
            web.push(t.to_string());
        } else if lower.starts_with("mailto:") {
            mail.push(t.to_string());
        }
    }
    (web, mail)
}

/// The HTML body, if the message has one (for sandboxed rendering).
pub fn html_body(raw: &[u8]) -> Option<String> {
    let msg = MessageParser::new().parse(raw)?;
    if !msg.html_body().any(|p| p.is_content_type("text", "html")) {
        return None;
    }
    msg.body_html(0).map(|h| h.into_owned())
}

/// Decoded bytes, name and MIME type of attachment `index` (as listed in [`Parsed::attachments`]).
pub fn attachment(raw: &[u8], index: usize) -> Option<(Vec<u8>, Option<String>, String)> {
    let msg = MessageParser::new().parse(raw)?;
    let p = msg.attachments().nth(index)?;
    let mime = p
        .content_type()
        .map(|ct| match ct.subtype() {
            Some(st) => format!("{}/{}", ct.ctype(), st),
            None => ct.ctype().to_string(),
        })
        .unwrap_or_else(|| "application/octet-stream".into());
    Some((p.decoded().into_owned(), p.attachment_name().map(str::to_string), mime))
}

/// A file's text, when it is text-like: plain text and code, CSV, JSON, XML, HTML (as text),
/// calendar invites, forwarded messages. None for binary formats.
pub fn file_text(bytes: &[u8], name: Option<&str>, mime: &str) -> Option<String> {
    let mime = mime.to_ascii_lowercase();
    let ext = name.and_then(|n| n.rsplit_once('.')).map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    if mime == "message/rfc822" || ext == "eml" {
        let p = parse(bytes);
        let list = |v: &[Address]| v.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ");
        let from = p.from.iter().map(|a| a.to_string()).collect::<String>();
        return Some(format!("From: {from}\nTo: {}\nSubject: {}\n\n{}", list(&p.to), p.subject, p.text.trim_end()));
    }
    // By name too: many clients send every file as application/octet-stream.
    const TEXT: [&str; 23] = [
        "txt", "md", "csv", "tsv", "json", "jsonl", "xml", "yaml", "yml", "toml", "ini", "log", "ics", "vcf", "html",
        "htm", "diff", "patch", "sql", "tex", "rs", "py", "js",
    ];
    let texty = mime.starts_with("text/")
        || ["json", "xml", "yaml", "javascript", "x-sh", "sql", "csv", "ics", "toml"]
            .iter()
            .any(|t| mime.strip_prefix("application/").is_some_and(|m| m == *t || m.ends_with(&format!("+{t}"))))
        || TEXT.contains(&ext.as_str());
    if !texty {
        return None;
    }
    let text = decode_text(bytes)?;
    Some(if mime == "text/html" || matches!(ext.as_str(), "html" | "htm") { html_to_text(&text) } else { text })
}

/// UTF-8, or UTF-16 with a byte order mark (Excel and Notepad exports), else Latin-1.
/// None when it is binary after all.
fn decode_text(bytes: &[u8]) -> Option<String> {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        String::from_utf16_lossy(&rest.as_chunks::<2>().0.iter().map(|c| unit(*c)).collect::<Vec<_>>())
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => return Some(utf16(rest, u16::from_le_bytes)),
        [0xFE, 0xFF, rest @ ..] => return Some(utf16(rest, u16::from_be_bytes)),
        _ => {}
    }
    if bytes.contains(&0) {
        return None;
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    Some(match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|b| *b as char).collect(),
    })
}

/// Every attachment, decoded: (bytes, file name, MIME type). Used when forwarding.
pub fn attachments(raw: &[u8]) -> Vec<(Vec<u8>, Option<String>, String)> {
    let count = MessageParser::new().parse(raw).map_or(0, |m| m.attachments().len());
    (0..count).filter_map(|i| attachment(raw, i)).collect()
}

fn addresses(list: AddressList<'_>) -> Vec<Address> {
    list.mailboxes()
        .filter_map(|m| {
            Some(Address {
                name: m.name().filter(|n| !n.is_empty()).map(str::to_string),
                email: m.address()?.to_string(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MSG: &[u8] = b"From: \"Ada L\" <ada@example.org>\r\n\
To: bob@example.net, Carol <carol@example.net>\r\n\
Subject: =?utf-8?q?Gr=C3=BC=C3=9Fe?=\r\n\
Date: Wed, 16 Dec 2026 10:00:00 +0100\r\n\
Message-ID: <m1@example.org>\r\n\
In-Reply-To: <m0@example.org>\r\n\
References: <a@x> <m0@example.org>\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
\r\n\
Hello   Bob,\r\n\r\nsee attached.\r\n\
--b\r\n\
Content-Type: application/pdf; name=report.pdf\r\n\
Content-Disposition: attachment; filename=report.pdf\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
JVBERi0xLjQK\r\n\
--b--\r\n";

    #[test]
    fn parses_headers_body_attachments() {
        let p = parse(MSG);
        assert_eq!(p.subject, "Grüße");
        assert_eq!(p.from.as_ref().unwrap().email, "ada@example.org");
        assert_eq!(p.from.as_ref().unwrap().name.as_deref(), Some("Ada L"));
        assert_eq!(p.to.len(), 2);
        assert_eq!(p.date, Some(1_797_411_600));
        assert_eq!(p.message_id.as_deref(), Some("m1@example.org"));
        assert_eq!(p.in_reply_to.as_deref(), Some("m0@example.org"));
        assert_eq!(p.references, vec!["a@x", "m0@example.org"]);
        assert!(p.text.contains("see attached"));
        assert_eq!(p.preview(100), "Hello Bob, see attached.");
        let padded =
            Parsed { text: "Sale\u{200C}&zwnj; &zwnj;now &rsquo;on&rsquo; \u{034F}".into(), ..Default::default() };
        assert_eq!(padded.preview(100), "Sale now 'on'");
        assert_eq!(p.attachments.len(), 1);
        assert_eq!(p.attachments[0].name.as_deref(), Some("report.pdf"));
        assert_eq!(p.attachments[0].mime, "application/pdf");
    }

    #[test]
    fn header_only_input() {
        let end = MSG.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        let p = parse(&MSG[..end]);
        assert_eq!(p.subject, "Grüße");
        assert!(p.text.is_empty());
    }

    #[test]
    fn html_and_attachment_access() {
        assert!(html_body(MSG).is_none());
        let (bytes, name, mime) = attachment(MSG, 0).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert_eq!((name.as_deref(), mime.as_str()), (Some("report.pdf"), "application/pdf"));
        let raw = b"Subject: x\r\nContent-Type: text/html\r\n\r\n<p>Hi</p>";
        assert!(html_body(raw).unwrap().contains("<p>Hi</p>"));
    }

    #[test]
    fn text_of_text_like_files() {
        assert_eq!(file_text(b"a;b\n1;2", Some("x.csv"), "application/octet-stream").as_deref(), Some("a;b\n1;2"));
        assert_eq!(file_text(b"\xFF\xFEh\0i\0", Some("x.txt"), "text/plain").as_deref(), Some("hi"));
        assert_eq!(file_text(b"Gr\xFC\xDFe", None, "text/plain").as_deref(), Some("Gr\u{fc}\u{df}e"));
        assert!(file_text(b"<p>Hi</p>", Some("x.html"), "text/html").unwrap().trim() == "Hi");
        assert!(file_text(b"%PDF-1.4", Some("x.pdf"), "application/pdf").is_none());
        assert!(file_text(b"PK\0\0", Some("x.txt"), "text/plain").is_none(), "binary with a text name");
        let mail = file_text(MSG, None, "message/rfc822").unwrap();
        assert!(mail.contains("Subject: Gr\u{fc}\u{df}e") && mail.contains("see attached"));
    }

    #[test]
    fn html_only_falls_back_to_text() {
        let raw = b"Subject: x\r\nContent-Type: text/html\r\n\r\n<p>Hi&nbsp;there</p><script>x()</script>";
        let p = parse(raw);
        assert!(p.text.contains("Hi"), "{:?}", p.text);
        assert!(!p.text.contains("x()"));
        assert!(p.has_html);
    }
}

#[cfg(test)]
mod list_tests {
    use super::*;

    #[test]
    fn list_headers_and_bulk() {
        let raw = b"From: News <news@shop.example>\r\nTo: me@example.com\r\nSubject: Sale\r\nList-Unsubscribe: <mailto:unsub@shop.example?subject=stop>,\r\n <https://shop.example/u/123>\r\nList-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n\r\nhello";
        let p = parse(raw);
        assert!(p.bulk && p.one_click);
        let (web, mail) = unsubscribe_targets(p.list_unsubscribe.as_deref().unwrap());
        assert_eq!(web, vec!["https://shop.example/u/123"]);
        assert_eq!(mail, vec!["mailto:unsub@shop.example?subject=stop"]);
        let personal = parse(b"From: a@b.c\r\nTo: me@example.com\r\nSubject: hi\r\n\r\nhey");
        assert!(!personal.bulk && personal.list_unsubscribe.is_none());
        let auto = parse(b"From: a@b.c\r\nAuto-Submitted: auto-replied\r\nSubject: away\r\n\r\nx");
        assert!(auto.bulk);
    }
}
