//! Minimal HTML → text for agent consumption. Not a renderer: drops tags, scripts and
//! styles, keeps block structure as newlines, decodes common entities.

pub fn html_to_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 2);
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        push_text(&mut out, &rest[..lt]);
        rest = &rest[lt..];
        let Some(gt) = rest.find('>') else { break };
        let tag = &rest[1..gt];
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        rest = &rest[gt + 1..];
        if !tag.starts_with('/') && matches!(name.as_str(), "script" | "style" | "head" | "title") {
            let close = format!("</{name}");
            match find_ci(rest, &close) {
                Some(i) => {
                    rest = &rest[i..];
                    rest = rest.find('>').map_or("", |j| &rest[j + 1..]);
                }
                None => rest = "",
            }
            continue;
        }
        match name.as_str() {
            "br" | "p" | "div" | "tr" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "table"
            | "ul" | "ol" | "hr" => {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                if name == "li" && !tag.starts_with('/') {
                    out.push_str("- ");
                }
            }
            "td" | "th" => out.push(' '),
            _ => {}
        }
    }
    push_text(&mut out, rest);
    // Collapse 3+ newlines.
    let mut cleaned = String::with_capacity(out.len());
    let mut nl = 0;
    for line in out.lines() {
        let line = line.trim_end();
        if line.trim().is_empty() {
            nl += 1;
            if nl > 1 {
                continue;
            }
        } else {
            nl = 0;
        }
        cleaned.push_str(line.trim_start_matches([' ', '\t']));
        cleaned.push('\n');
    }
    cleaned.trim().to_string()
}

/// Decode entities and collapse whitespace in a text fragment (no tags expected).
pub(crate) fn decode_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    push_text(&mut out, s);
    out
}

fn push_text(out: &mut String, s: &str) {
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        push_ws(out, &rest[..amp]);
        rest = &rest[amp..];
        // Entities are short; only look a few characters ahead (char-safe: mail has emoji).
        let end = rest.char_indices().take_while(|(i, _)| *i < 12).find(|(_, c)| *c == ';').map(|(i, _)| i);
        let decoded = end.and_then(|e| decode_entity(&rest[1..e]).map(|c| (c, e)));
        match decoded {
            Some((c, e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    push_ws(out, rest);
}

fn push_ws(out: &mut String, s: &str) {
    for c in s.chars() {
        if c.is_whitespace() {
            if !out.ends_with([' ', '\n']) && !out.is_empty() {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
}

fn decode_entity(e: &str) -> Option<char> {
    Some(match e {
        "nbsp" => ' ',
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" | "#39" => '\'',
        "zwnj" | "zwj" | "shy" => '\u{200C}',
        "rsquo" | "lsquo" => '\'',
        "rdquo" | "ldquo" | "bdquo" => '"',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "euro" => '€',
        "copy" => '©',
        _ if e.starts_with("#x") || e.starts_with("#X") => char::from_u32(u32::from_str_radix(&e[2..], 16).ok()?)?,
        _ if e.starts_with('#') => char::from_u32(e[1..].parse().ok()?)?,
        _ => return None,
    })
}

fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    hay.as_bytes().windows(needle.len()).position(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::html_to_text;

    #[test]
    fn structure_and_entities() {
        let t = html_to_text(
            "<html><head><style>p{}</style></head><body><p>Hello &amp; welcome</p>\
             <ul><li>one</li><li>two</li></ul><p>a&#x20AC;b&#8364;c</p></body></html>",
        );
        assert_eq!(t, "Hello & welcome\n- one\n- two\na€b€c");
    }

    #[test]
    fn ampersand_before_multibyte_chars() {
        assert_eq!(html_to_text("Fish & 🌟🌟 Chips &amp; more"), "Fish & 🌟🌟 Chips & more");
        assert_eq!(html_to_text("&🌟"), "&🌟");
    }
}
