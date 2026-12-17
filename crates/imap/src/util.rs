use zack_core::model::FolderRole;

/// Compress sorted-or-not UIDs into an IMAP sequence set (`1:3,7,9:10`).
pub fn uid_set(uids: &[u32]) -> String {
    let mut v = uids.to_vec();
    v.sort_unstable();
    v.dedup();
    let mut out = String::new();
    let mut i = 0;
    while i < v.len() {
        let start = v[i];
        while i + 1 < v.len() && v[i + 1] == v[i] + 1 {
            i += 1;
        }
        if !out.is_empty() {
            out.push(',');
        }
        if v[i] == start {
            out.push_str(&start.to_string());
        } else {
            out.push_str(&format!("{start}:{}", v[i]));
        }
        i += 1;
    }
    out
}

/// Guess a folder's role from its name when the server has no SPECIAL-USE.
pub fn role_from_name(path: &str, delimiter: Option<&str>) -> FolderRole {
    if path.eq_ignore_ascii_case("INBOX") {
        return FolderRole::Inbox;
    }
    let leaf =
        delimiter.filter(|d| !d.is_empty()).and_then(|d| path.rsplit(d).next()).unwrap_or(path).to_ascii_lowercase();
    match leaf.as_str() {
        "sent" | "sent items" | "sent messages" | "sent mail" | "gesendet" | "gesendete elemente"
        | "gesendete objekte" => FolderRole::Sent,
        "drafts" | "draft" | "entwürfe" | "entw&apw-rfe" => FolderRole::Drafts,
        "trash" | "deleted items" | "deleted messages" | "bin" | "papierkorb" | "gelöschte elemente" => {
            FolderRole::Trash
        }
        "junk" | "spam" | "junk e-mail" | "junk email" => FolderRole::Junk,
        "archive" | "archives" | "archiv" => FolderRole::Archive,
        _ => FolderRole::Other,
    }
}

/// Exchange folders that hold calendars, contacts, tasks, ... rather than mail (top-level names,
/// English and German; their subfolders too).
pub fn exchange_non_mail(path: &str, delimiter: Option<&str>) -> bool {
    const NAMES: [&str; 16] = [
        "calendar",
        "contacts",
        "journal",
        "notes",
        "tasks",
        "outbox",
        "sync issues",
        "conversation history",
        "rss feeds",
        "kalender",
        "kontakte",
        "aufgaben",
        "notizen",
        "postausgang",
        "synchronisierungsprobleme",
        "rss-feeds",
    ];
    let top = delimiter.filter(|d| !d.is_empty()).map_or(path, |d| path.split(d).next().unwrap_or(path));
    NAMES.contains(&top.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets() {
        assert_eq!(uid_set(&[]), "");
        assert_eq!(uid_set(&[5]), "5");
        assert_eq!(uid_set(&[3, 1, 2, 7, 9, 10, 10]), "1:3,7,9:10");
    }

    #[test]
    fn exchange_folders() {
        assert!(exchange_non_mail("Calendar", Some("/")));
        assert!(exchange_non_mail("Calendar/Birthdays", Some("/")));
        assert!(exchange_non_mail("Notes", Some("/")));
        assert!(!exchange_non_mail("INBOX", Some("/")));
        assert!(!exchange_non_mail("Projects/Notes", Some("/")));
    }

    #[test]
    fn roles() {
        assert_eq!(role_from_name("INBOX", Some(".")), FolderRole::Inbox);
        assert_eq!(role_from_name("INBOX.Sent", Some(".")), FolderRole::Sent);
        assert_eq!(role_from_name("INBOX/Spam", Some("/")), FolderRole::Junk);
        assert_eq!(role_from_name("Projects", None), FolderRole::Other);
    }
}
