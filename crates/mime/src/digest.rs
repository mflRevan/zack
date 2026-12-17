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

/// Digest a plain-text body (see the module docs).
pub fn digest(text: &str) -> Digest {
    let text: String = text.replace("\r\n", "\n").chars().filter(|c| !invisible(*c)).collect();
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

    // 4. Paragraphs that are disclaimers or list footers.
    let joined = lines.join("\n");
    let mut out: Vec<String> = vec![];
    for para in joined.split("\n\n") {
        let p = para.trim();
        if p.is_empty() {
            continue;
        }
        let lower = p.to_lowercase();
        if is_disclaimer(&lower) {
            note("disclaimer", &mut cut);
            continue;
        }
        if p.chars().count() < 500 && is_footer(&lower) {
            note("footer", &mut cut);
            continue;
        }
        out.push(p.lines().map(str::trim_end).collect::<Vec<_>>().join("\n"));
    }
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
        // Outlook: "From: …" followed by "Sent:"/"Date:" and "Subject:" within a few lines.
        if lower.starts_with("from:") || t.starts_with("________________") {
            let window: Vec<String> =
                lines[i..(i + 6).min(lines.len())].iter().map(|l| l.trim().to_lowercase()).collect();
            let sent = window.iter().any(|w| w.starts_with("sent:") || w.starts_with("date:"));
            let subject = window.iter().any(|w| w.starts_with("subject:"));
            if sent && subject {
                return Some(i);
            }
        }
    }
    None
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
    const MARKS: [&str; 11] = [
        "unsubscribe",
        "manage preferences",
        "manage your preferences",
        "update your preferences",
        "email preferences",
        "you are receiving this",
        "you received this email",
        "view this email in your browser",
        "view in browser",
        "all rights reserved",
        "this is an automated message",
    ];
    MARKS.iter().any(|m| lower.contains(m))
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
    fn plain_text_is_untouched() {
        let t = "Hi,\n\nthe build is green again.\n\nThanks";
        assert_eq!(digest(t), Digest { text: t.into(), cut: vec![] });
    }
}
