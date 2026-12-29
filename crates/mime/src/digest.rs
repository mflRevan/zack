//! Digested message text for agents: what this message adds, without the parts an agent reads
//! again and again in every mail of a thread. Removes quoted replies (they are earlier
//! messages, which the agent reads on their own), signatures, legal disclaimers and mailing
//! list footers. Deterministic and conservative: it only cuts what it recognises.

/// A digested body and what was removed from it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Digest {
    pub text: String,
    /// What was cut, in order of appearance: `quote`, `signature`, `disclaimer`, `footer`.
    pub cut: Vec<&'static str>,
}

/// Digest a mail's plain-text body (see the module docs). `subject` tells forwards from
/// replies: in a forward, the earlier mail below is the content.
pub fn digest_mail(subject: &str, text: &str) -> Digest {
    let s = subject.trim_start().to_lowercase();
    let forward = ["fw:", "fwd:", "wg:", "tr:", "rv:", "i:"].iter().any(|p| s.starts_with(p));
    digest_as(text, forward)
}

/// Digest a plain-text body when its subject isn't known.
pub fn digest(text: &str) -> Digest {
    digest_as(text, false)
}

fn digest_as(text: &str, forward: bool) -> Digest {
    let text: String = text.replace("\r\n", "\n").chars().filter(|c| !invisible(*c)).collect();
    let lines: Vec<&str> = text.lines().collect();
    // A forwarded message is content, not history: only what is above it is digested.
    let split = lines.iter().position(|l| is_forward_marker(l)).or_else(|| {
        let i = forward.then(|| header_block(&lines)).flatten()?;
        Some(i)
    });
    if let Some(i) = split {
        let mut d = digest_own(&lines[..i].join("\n"));
        let below = lines[i..].join("\n");
        d.text = if d.text.is_empty() { below.trim().into() } else { format!("{}\n\n{}", d.text, below.trim()) };
        return d;
    }
    let d = digest_own(&text);
    // Never cut a message to nothing: whatever it is, it is all there is.
    if d.text.is_empty() { Digest { text: text.trim().to_string(), cut: vec![] } } else { d }
}

/// Gmail, Apple Mail, Thunderbird (and German) markers above a forwarded message.
fn is_forward_marker(l: &str) -> bool {
    let t = l.trim().to_lowercase();
    let dashed = t.starts_with("---") && (t.contains("forwarded message") || t.contains("weitergeleitete nachricht"));
    dashed || matches!(t.as_str(), "begin forwarded message:" | "anfang der weitergeleiteten nachricht:")
}

/// What the author wrote themselves, without quotes, signature, disclaimers and footers.
fn digest_own(text: &str) -> Digest {
    let mut cut: Vec<&'static str> = vec![];
    let note = |what: &'static str, cut: &mut Vec<&'static str>| {
        if !cut.contains(&what) {
            cut.push(what);
        }
    };
    let mut lines: Vec<&str> = text.lines().collect();

    // 1. Quoted history after an attribution ("On … wrote:"), an "Original Message" marker or
    //    an Outlook header block: everything below is earlier mail.
    if let Some(i) = history_start(&lines) {
        lines.truncate(i);
        note("quote", &mut cut);
    }
    // 2. Interleaved quotes ("> …") and the attribution line right above them.
    let mut kept: Vec<&str> = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        if is_quoted(lines[i]) {
            while kept.last().is_some_and(|l| l.trim().is_empty() || is_attribution(l)) {
                kept.pop();
            }
            while i < lines.len() && (is_quoted(lines[i]) || lines[i].trim().is_empty() && next_quoted(&lines, i)) {
                i += 1;
            }
            note("quote", &mut cut);
            continue;
        }
        kept.push(lines[i]);
        i += 1;
    }
    let mut lines = kept;

    // 3. Signature: the standard "-- " delimiter and everything after it.
    if let Some(i) = lines.iter().position(|l| l.trim_end() == "--").filter(|i| *i > 0) {
        lines.truncate(i);
        note("signature", &mut cut);
    }

    // 4. Disclaimers and list footers: only at the end, where they belong, and the "view in
    //    your browser" line at the top. The same words elsewhere are the message.
    let joined = lines.join("\n");
    let mut paras: Vec<&str> = joined.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).collect();
    if paras.len() > 1 && paras[0].chars().count() < 300 && is_browser_link(&paras[0].to_lowercase()) {
        paras.remove(0);
        note("footer", &mut cut);
    }
    while let Some(p) = paras.last().filter(|_| paras.len() > 1) {
        let lower = p.to_lowercase();
        if is_disclaimer(&lower) {
            note("disclaimer", &mut cut);
        } else if p.chars().count() < 500 && is_footer(&lower) {
            note("footer", &mut cut);
        } else {
            break;
        }
        paras.pop();
    }
    let out: Vec<String> = paras.iter().map(|p| p.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")).collect();
    Digest { text: out.join("\n\n"), cut }
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{034F}' | '\u{00AD}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}' | '\u{180E}')
}

fn is_quoted(l: &str) -> bool {
    l.trim_start().starts_with('>')
}

/// A blank line inside a quote block (followed by more quoted lines).
fn next_quoted(lines: &[&str], i: usize) -> bool {
    lines[i + 1..].iter().find(|l| !l.trim().is_empty()).is_some_and(|l| is_quoted(l))
}

/// "On Tue, 1 Dec 2026 at 10:00, Ada <ada@x> wrote:" and its translations.
fn is_attribution(l: &str) -> bool {
    let t = l.trim();
    let lower = t.to_lowercase();
    (lower.starts_with("on ") && lower.ends_with("wrote:"))
        || (lower.starts_with("am ") && lower.ends_with("schrieb:"))
        || (lower.starts_with("le ") && (lower.ends_with("a écrit :") || lower.ends_with("a écrit:")))
        || (lower.starts_with("el ") && lower.ends_with("escribió:"))
        || (lower.starts_with("il ") && lower.ends_with("ha scritto:"))
}

/// Where earlier mail starts below the new text (top-posted replies), if it does.
fn history_start(lines: &[&str]) -> Option<usize> {
    for (i, l) in lines.iter().enumerate() {
        let t = l.trim();
        let lower = t.to_lowercase();
        if i == 0 && !lower.starts_with("-----") {
            continue;
        }
        if lower.contains("original message") && t.starts_with('-') {
            return Some(i);
        }
        // An attribution split over two lines ("On …, Ada <ada@x>\nwrote:").
        let two = lines.get(i + 1).map(|n| format!("{t} {}", n.trim()).to_lowercase());
        let attribution = is_attribution(t) || two.as_deref().is_some_and(|s| is_attribution(s) && t.len() > 8);
        if attribution {
            // Only when what follows is the quoted message (top-posting), not interleaved replies.
            let rest = &lines[i + 1..];
            let content: Vec<&&str> = rest.iter().filter(|l| !l.trim().is_empty()).collect();
            let quoted = content.iter().filter(|l| is_quoted(l)).count();
            if content.is_empty() || quoted * 10 >= content.len() * 8 {
                return Some(i);
            }
        }
        if is_header_block(lines, i) {
            return Some(i);
        }
    }
    None
}

/// Outlook puts "From: …", "Sent:"/"Date:" and "Subject:" above earlier mail, in replies and
/// forwards alike.
fn is_header_block(lines: &[&str], i: usize) -> bool {
    let t = lines[i].trim().to_lowercase();
    if !(t.starts_with("from:") || t.starts_with("von:") || t.starts_with("________________")) {
        return false;
    }
    let window: Vec<String> = lines[i..(i + 6).min(lines.len())].iter().map(|l| l.trim().to_lowercase()).collect();
    let has = |names: &[&str]| window.iter().any(|w| names.iter().any(|n| w.starts_with(n)));
    has(&["sent:", "date:", "gesendet:", "datum:"]) && has(&["subject:", "betreff:"])
}

fn header_block(lines: &[&str]) -> Option<usize> {
    (0..lines.len()).find(|i| is_header_block(lines, *i))
}

fn is_browser_link(lower: &str) -> bool {
    ["view this email in your browser", "view in browser", "view this email in browser", "view online"]
        .iter()
        .any(|m| lower.contains(m))
}

fn is_disclaimer(lower: &str) -> bool {
    (lower.contains("confidential") || lower.contains("privileged"))
        && (lower.contains("intended recipient")
            || lower.contains("notify the sender")
            || lower.contains("delete this message")
            || lower.contains("delete this e-mail")
            || lower.contains("prohibited"))
}

fn is_footer(lower: &str) -> bool {
    // An offer to unsubscribe, not someone writing about it.
    let unsubscribe = lower.contains("unsubscribe")
        && (lower == "unsubscribe"
            || [
                "http",
                "www.",
                "mailto:",
                "to unsubscribe",
                "unsubscribe here",
                "unsubscribe from this",
                "unsubscribe |",
                "| unsubscribe",
            ]
            .iter()
            .any(|m| lower.contains(m)));
    // Boilerplate that starts a paragraph; further in, the paragraph has something to say.
    const STARTS: [&str; 5] = [
        "this is an automated message",
        "this is an automatically generated",
        "you are receiving this",
        "you received this",
        "you're receiving this",
    ];
    const MARKS: [&str; 6] = [
        "manage preferences",
        "manage your preferences",
        "update your preferences",
        "email preferences",
        "all rights reserved",
        "view this email in your browser",
    ];
    unsubscribe || STARTS.iter().any(|m| lower.starts_with(m)) || MARKS.iter().any(|m| lower.contains(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_posted_reply_keeps_only_the_new_text() {
        let t = "Sounds good, see you then.\n\nBest,\nAlex\n\nOn Wed, 16 Dec 2026 10:00:00 +0000, Ada <ada@x.example> wrote:\n> Lunch at noon?\n> \n> -- \n> Ada";
        let d = digest(t);
        assert_eq!(d.text, "Sounds good, see you then.\n\nBest,\nAlex");
        assert_eq!(d.cut, vec!["quote"]);
    }

    #[test]
    fn signature_and_disclaimer() {
        let t = "Contract attached.\n\n-- \nDaniel Park\nCounsel | Lumen Legal\n\nCONFIDENTIALITY NOTICE: This email is confidential. If you are not the intended recipient, delete it.";
        let d = digest(t);
        assert_eq!(d.text, "Contract attached.");
        assert_eq!(d.cut, vec!["signature"]);
        let t = "Contract attached.\n\nThis message is confidential and privileged. If you are not the intended recipient, notify the sender.";
        assert_eq!(digest(t), Digest { text: "Contract attached.".into(), cut: vec!["disclaimer"] });
    }

    #[test]
    fn interleaved_quotes() {
        let t = "On Tue, Ada wrote:\n> Can you do Friday?\nYes, Friday works.\n> And the venue?\n\nThe lake house.";
        let d = digest(t);
        assert_eq!(d.text, "Yes, Friday works.\n\nThe lake house.");
    }

    #[test]
    fn outlook_history_and_list_footer() {
        let t = "Approved.\n\nFrom: Tom <tom@x>\nSent: Monday\nTo: Alex\nSubject: Budget\n\nPlease approve.";
        assert_eq!(digest(t).text, "Approved.");
        let t = "View this email in your browser: https://x\n\nBig news this week.\n\nYou are receiving this email because you subscribed.\nUnsubscribe: https://x/u";
        let d = digest(t);
        assert_eq!(d.text, "Big news this week.");
        assert_eq!(d.cut, vec!["footer"]);
    }

    #[test]
    fn never_drops_what_the_message_says() {
        for t in [
            "Your login code is 481516. This is an automated message.",
            "This is an automated message. Your login code is 481516.",
            "please unsubscribe me from the board list by tomorrow, I am leaving.",
            "Hi,\n\nplease unsubscribe me from the board list by tomorrow, I am leaving.",
            "This contract is confidential and privileged, disclosure is prohibited.\n\nCan you sign by Friday?",
        ] {
            assert_eq!(digest(t).text, t);
        }
    }

    #[test]
    fn forwards_keep_the_forwarded_mail() {
        let t = "Can you handle this?\n\n-- \nAlex\n\n---------- Forwarded message ---------\nFrom: Ada <ada@x>\nDate: Mon\nSubject: Quote\nTo: Alex\n\nWe need the quote by Friday.";
        let d = digest(t);
        assert!(
            d.text.starts_with("Can you handle this?") && d.text.ends_with("We need the quote by Friday."),
            "{d:?}"
        );
        assert_eq!(d.cut, vec!["signature"]);
        let outlook =
            "FYI\n\nFrom: Ada <ada@x>\nSent: Monday\nTo: Alex\nSubject: Quote\n\nWe need the quote by Friday.";
        assert!(digest_mail("FW: Quote", outlook).text.ends_with("by Friday."));
        assert_eq!(digest_mail("Re: Quote", outlook).text, "FYI");
        // Nothing above it: a reply without new text, or a forward we don't recognise.
        let bare = &outlook[5..];
        assert_eq!(digest(bare).text, bare);
    }

    #[test]
    fn plain_text_is_untouched() {
        let t = "Hi,\n\nthe build is green again.\n\nThanks";
        assert_eq!(digest(t), Digest { text: t.into(), cut: vec![] });
    }
}
