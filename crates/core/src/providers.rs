//! Known mail providers: server settings and what a person must do to connect.
//! The CLI wizard, `zack providers` and agents (via the skill) all read this table.

use serde::Serialize;

use crate::config::Security;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    /// Works today.
    Supported,
    /// Known, not yet connectable; `notes` say why.
    Planned,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Auth {
    /// The normal account password.
    Password,
    /// A separate app password generated in the provider's account settings.
    AppPassword,
    /// Browser sign-in (OAuth); not available yet.
    OAuth,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Server {
    pub host: &'static str,
    pub port: u16,
    pub security: Security,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
    /// Address domains that identify this provider.
    pub domains: &'static [&'static str],
    pub support: Support,
    pub auth: Auth,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imap: Option<Server>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smtp: Option<Server>,
    /// Whether zack should copy sent mail to the Sent folder (false when the server does it).
    pub save_sent: bool,
    /// Browser sign-in (OAuth) provider id, when the servers accept it: `google`, `microsoft`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth: Option<&'static str>,
    /// Where the person creates the credential or enables access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_url: Option<&'static str>,
    /// Plain-language steps for the person, in order.
    pub steps: &'static [&'static str],
    #[serde(skip_serializing_if = "str::is_empty")]
    pub notes: &'static str,
}

const fn tls(host: &'static str, port: u16) -> Option<Server> {
    Some(Server { host, port, security: Security::Tls })
}
const fn starttls(host: &'static str, port: u16) -> Option<Server> {
    Some(Server { host, port, security: Security::StartTls })
}

pub const PROVIDERS: &[Provider] = &[
    Provider {
        id: "gmail",
        name: "Gmail",
        domains: &["gmail.com", "googlemail.com"],
        support: Support::Supported,
        auth: Auth::AppPassword,
        imap: tls("imap.gmail.com", 993),
        smtp: tls("smtp.gmail.com", 465),
        save_sent: false,
        oauth: Some("google"),
        setup_url: Some("https://myaccount.google.com/apppasswords"),
        steps: &[
            "Turn on 2-Step Verification for the Google account if it is off (App passwords need it).",
            "Open https://myaccount.google.com/apppasswords, create an app password named \"zack\" and copy the 16-character code.",
            "Run `zack setup` (or `zack account add`) and paste the code when asked for the password.",
        ],
        notes: "Or sign in with Google in your browser (no app password) once a Google sign-in app is set up in zack. Google Workspace admins can disable IMAP or app passwords.",
    },
    Provider {
        id: "microsoft",
        name: "Outlook / Microsoft 365",
        domains: &["outlook.com", "hotmail.com", "live.com", "msn.com", "outlook.de", "hotmail.de"],
        support: Support::Supported,
        auth: Auth::OAuth,
        imap: tls("outlook.office365.com", 993),
        smtp: starttls("smtp.office365.com", 587),
        save_sent: false,
        oauth: Some("microsoft"),
        setup_url: None,
        steps: &["Sign in with Microsoft in your browser; zack never sees your password."],
        notes: "Work and school accounts may need an administrator to allow third-party mail apps. Microsoft turned off password logins, so there is no app-password route.",
    },
    Provider {
        id: "icloud",
        name: "iCloud Mail",
        domains: &["icloud.com", "me.com", "mac.com"],
        support: Support::Supported,
        auth: Auth::AppPassword,
        imap: tls("imap.mail.me.com", 993),
        smtp: starttls("smtp.mail.me.com", 587),
        save_sent: true,
        oauth: None,
        setup_url: Some("https://account.apple.com"),
        steps: &[
            "Sign in at https://account.apple.com, open Sign-In and Security → App-Specific Passwords, and create one named \"zack\".",
            "Run `zack setup` and use the app-specific password.",
        ],
        notes: "",
    },
    Provider {
        id: "fastmail",
        name: "Fastmail",
        domains: &["fastmail.com", "fastmail.fm", "messagingengine.com"],
        support: Support::Supported,
        auth: Auth::AppPassword,
        imap: tls("imap.fastmail.com", 993),
        smtp: tls("smtp.fastmail.com", 465),
        save_sent: true,
        oauth: None,
        setup_url: Some("https://app.fastmail.com/settings/security/integrations"),
        steps: &[
            "In Fastmail, open Settings → Privacy & Security → Integrations and create an app password with IMAP and SMTP access.",
            "Run `zack setup` and use that app password.",
        ],
        notes: "Custom domains hosted at Fastmail use the same servers: choose Fastmail in `zack setup`.",
    },
    Provider {
        id: "yahoo",
        name: "Yahoo Mail",
        domains: &["yahoo.com", "yahoo.de", "ymail.com"],
        support: Support::Supported,
        auth: Auth::AppPassword,
        imap: tls("imap.mail.yahoo.com", 993),
        smtp: tls("smtp.mail.yahoo.com", 465),
        save_sent: true,
        oauth: None,
        setup_url: Some("https://login.yahoo.com/account/security"),
        steps: &[
            "Open Yahoo Account Security and choose Generate app password.",
            "Run `zack setup` and use that app password.",
        ],
        notes: "",
    },
    Provider {
        id: "gmx",
        name: "GMX",
        domains: &["gmx.de", "gmx.net", "gmx.at", "gmx.ch"],
        support: Support::Supported,
        auth: Auth::Password,
        imap: tls("imap.gmx.net", 993),
        smtp: starttls("mail.gmx.net", 587),
        save_sent: true,
        oauth: None,
        setup_url: None,
        steps: &[
            "In GMX webmail, open Settings → POP3 & IMAP and allow access via IMAP.",
            "Run `zack setup` with your normal GMX password.",
        ],
        notes: "",
    },
    Provider {
        id: "webde",
        name: "WEB.DE",
        domains: &["web.de"],
        support: Support::Supported,
        auth: Auth::Password,
        imap: tls("imap.web.de", 993),
        smtp: starttls("smtp.web.de", 587),
        save_sent: true,
        oauth: None,
        setup_url: None,
        steps: &[
            "In WEB.DE webmail, open Settings → POP3 & IMAP and allow access via IMAP.",
            "Run `zack setup` with your normal WEB.DE password.",
        ],
        notes: "",
    },
    Provider {
        id: "posteo",
        name: "Posteo",
        domains: &["posteo.de", "posteo.net"],
        support: Support::Supported,
        auth: Auth::Password,
        imap: tls("posteo.de", 993),
        smtp: starttls("posteo.de", 587),
        save_sent: true,
        oauth: None,
        setup_url: None,
        steps: &["Run `zack setup` with your Posteo password."],
        notes: "",
    },
    Provider {
        id: "mailbox",
        name: "mailbox.org",
        domains: &["mailbox.org"],
        support: Support::Supported,
        auth: Auth::Password,
        imap: tls("imap.mailbox.org", 993),
        smtp: tls("smtp.mailbox.org", 465),
        save_sent: true,
        oauth: None,
        setup_url: None,
        steps: &["Run `zack setup` with your mailbox.org password."],
        notes: "",
    },
    Provider {
        id: "hetzner",
        name: "Hetzner (konsoleH mailbox)",
        domains: &[],
        support: Support::Supported,
        auth: Auth::Password,
        imap: tls("mail.your-server.de", 993),
        smtp: starttls("mail.your-server.de", 587),
        save_sent: true,
        oauth: None,
        setup_url: Some("https://konsoleh.hetzner.com"),
        steps: &[
            "Use the mailbox password set in konsoleH (Mail → Mailboxes); reset it there if unknown.",
            "Run `zack setup`, choose Hetzner, and enter that password.",
        ],
        notes: "For custom domains hosted on Hetzner webhosting.",
    },
    Provider {
        id: "proton",
        name: "Proton Mail",
        domains: &["proton.me", "protonmail.com", "pm.me"],
        support: Support::Planned,
        auth: Auth::Password,
        imap: None,
        smtp: None,
        save_sent: true,
        oauth: None,
        setup_url: Some("https://proton.me/mail/bridge"),
        steps: &[
            "Not connectable yet: Proton needs Proton Mail Bridge, which speaks STARTTLS IMAP; support is planned.",
        ],
        notes: "",
    },
];

pub fn by_id(id: &str) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|p| p.id.eq_ignore_ascii_case(id))
}

/// Guess the provider from an address's domain (subdomains of a provider domain match too).
/// Custom domains return None.
pub fn detect(email: &str) -> Option<&'static Provider> {
    let domain = email.rsplit_once('@')?.1.to_ascii_lowercase();
    PROVIDERS.iter().find(|p| p.domains.iter().any(|d| domain == *d || domain.ends_with(&format!(".{d}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_is_consistent() {
        assert_eq!(detect("Someone@GMAIL.com").unwrap().id, "gmail");
        assert_eq!(detect("x@hotmail.com").unwrap().oauth, Some("microsoft"));
        assert_eq!(detect("x@gmail.com").unwrap().oauth, Some("google"));
        assert_eq!(detect("x@icloud.com").unwrap().oauth, None, "iCloud has no OAuth for IMAP");
        assert!(detect("me@my-company.de").is_none());
        assert!(detect("x@notgmail.com").is_none());
        for p in PROVIDERS {
            assert_eq!(p.support == Support::Supported, p.imap.is_some() && p.smtp.is_some(), "{}", p.id);
            assert!(!p.steps.is_empty(), "{}", p.id);
            // zack's IMAP connector needs implicit TLS.
            if let Some(i) = p.imap {
                assert_eq!(i.security, Security::Tls, "{}", p.id);
            }
        }
    }
}
