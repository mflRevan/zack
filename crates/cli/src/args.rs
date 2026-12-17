use clap::{Args, Parser, Subcommand};
use zack_core::Result;
use zack_core::config::Endpoint;
use zack_core::model::DraftStatus;

/// zack: agent-first, local-first email.
///
/// Output is human-readable on a terminal and JSON when piped (or with --json).
/// Exit codes: 0 ok, 1 other, 2 config/usage, 3 auth, 4 network, 5 not found, 6 denied.
#[derive(Parser)]
#[command(name = "zack", version)]
pub struct Cli {
    /// Force JSON output.
    #[arg(long, global = true)]
    pub json: bool,
    /// Use this directory for config and data (same as ZACK_HOME).
    #[arg(long, global = true, value_name = "DIR")]
    pub home: Option<std::path::PathBuf>,
    /// Act as an agent: the account's agent policy applies and changes go to the activity log
    /// (where the user can undo them). Agents should always pass this (or ZACK_ACTOR=agent).
    #[arg(long, global = true)]
    pub as_agent: bool,
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Manage accounts.
    #[command(subcommand)]
    Account(AccountCmd),
    /// Fetch new mail and flag changes into the local index.
    Sync { account: Option<String> },
    /// List folders with counts.
    Folders { account: Option<String> },
    /// List messages, newest first.
    List(Filter),
    /// Full-text search (supports from:, to:, subject:, body:, OR).
    Search {
        #[arg(required = true)]
        query: Vec<String>,
        /// Search the server (all mail, not only what is indexed locally).
        #[arg(long, short)]
        remote: bool,
        #[command(flatten)]
        filter: Filter,
    },
    /// Show the conversation a message belongs to (with its tags, note and snooze).
    Thread { id: i64 },
    /// Tag conversations (local labels): `zack tag 4211 --add receipt --remove todo`.
    Tag {
        #[arg(required = true)]
        ids: Vec<i64>,
        #[arg(long, value_delimiter = ',')]
        add: Vec<String>,
        #[arg(long, value_delimiter = ',')]
        remove: Vec<String>,
    },
    /// Tags in use, with counts.
    Tags {
        #[arg(long, short)]
        account: Option<String>,
    },
    /// Write a conversation's note (`-` reads stdin), or show it; --clear removes it.
    Note {
        id: i64,
        text: Option<String>,
        #[arg(long)]
        clear: bool,
    },
    /// Hide conversations from the inbox until a time (3h, 2d, 1w, RFC 3339, a date).
    Snooze {
        #[arg(required = true)]
        ids: Vec<i64>,
        #[arg(long, required_unless_present = "off")]
        until: Option<String>,
        /// Bring them back now.
        #[arg(long)]
        off: bool,
    },
    /// List a conversation under Waiting at a time if nobody answered (3d, RFC 3339, a date).
    Remind {
        id: i64,
        #[arg(long, required_unless_present = "off")]
        at: Option<String>,
        #[arg(long)]
        off: bool,
    },
    /// What needs your reply, or (--waiting) what waits on others.
    Followups {
        #[arg(long)]
        waiting: bool,
        #[arg(long, short)]
        account: Option<String>,
        /// Waiting: your message is at least this many days old.
        #[arg(long, default_value_t = 3)]
        days: u32,
    },
    /// Take conversations off the follow-up lists (--undo puts them back).
    Done {
        #[arg(required = true)]
        ids: Vec<i64>,
        #[arg(long)]
        undo: bool,
    },
    /// What agents did; --undo <id> takes an entry back.
    Activity {
        #[arg(long)]
        undo: Option<i64>,
        #[arg(long, short = 'n', default_value_t = 30)]
        limit: usize,
    },
    /// Your standing instructions for agents; --set FILE (or -) replaces them.
    Instructions {
        #[arg(long, value_name = "FILE")]
        set: Option<String>,
    },
    /// Who sends you mail, most first (suggested unsubscribes on top).
    Senders {
        #[arg(long, short)]
        account: Option<String>,
        #[arg(long, default_value_t = 90)]
        days: u32,
        #[arg(long, short = 'n', default_value_t = 30)]
        limit: usize,
    },
    /// Unsubscribe from a sender's mailing list (one-click when offered).
    Unsubscribe {
        account: String,
        address: String,
        /// As an agent: only suggest it, with a reason the user reads.
        #[arg(long)]
        propose: Option<String>,
    },
    /// Wait for new inbox mail and print each message as it arrives (one JSON line each with --json).
    Watch {
        /// Stop after this many seconds (default: run until stopped).
        #[arg(long)]
        timeout: Option<u64>,
        /// Start after this message id (default: now).
        #[arg(long)]
        cursor: Option<i64>,
    },
    /// Local cache usage (bodies are evicted beyond the budget; see config `cache.max_body_mb`).
    Cache {
        /// Drop every cached message body (the index stays).
        #[arg(long)]
        clear: bool,
        /// Set the body cache budget in MB.
        #[arg(long, value_name = "MB")]
        budget: Option<u64>,
    },
    /// Show a message (fetches the body if needed).
    Read {
        id: i64,
        /// Also mark it read on the server.
        #[arg(long)]
        mark_seen: bool,
        /// Print the raw RFC 5322 message.
        #[arg(long)]
        raw: bool,
    },
    /// Set or clear a flag: seen, flagged, answered, deleted, draft.
    Flag {
        #[arg(required = true)]
        ids: Vec<i64>,
        #[arg(long, short)]
        flag: String,
        /// Clear instead of set.
        #[arg(long)]
        off: bool,
    },
    /// Move messages to a folder (path or role: archive, trash, junk, ...).
    Move {
        #[arg(required = true)]
        ids: Vec<i64>,
        #[arg(long)]
        to: String,
    },
    /// Drafts / outbox.
    #[command(subcommand)]
    Draft(DraftCmd),
    /// Compose and send immediately.
    Send(ComposeArgs),
    /// Run the MCP server on stdio.
    Mcp,
    /// Serve the web UI (and its API).
    Serve(ServeArgs),
    /// Reach zack from other devices: Tailscale, your own proxy, or the local network.
    #[command(subcommand)]
    Remote(RemoteCmd),
    /// Keep zack running: start the server when you log in.
    #[command(subcommand)]
    Service(ServiceCmd),
    /// Show where config and data live.
    Paths,
    /// Re-parse all stored mail (after an update that improves parsing).
    Reindex,
    /// Guided setup: connect an account step by step.
    Setup,
    /// Browser sign-in apps (OAuth clients) for Google and Microsoft.
    #[command(subcommand)]
    Oauth(OauthCmd),
    /// Known providers and what connecting each one takes.
    Providers {
        /// Detect the provider for this address.
        #[arg(long)]
        email: Option<String>,
    },
    /// Print the agent skill (SKILL.md), or install it for Claude Code.
    Skill {
        /// Write it to ~/.claude/skills/zack/SKILL.md.
        #[arg(long)]
        install: bool,
    },
}

#[derive(Args)]
pub struct ServeArgs {
    /// Also listen on the local network for this run (token required); `zack remote lan on`
    /// keeps it on.
    #[arg(long)]
    pub lan: bool,
    /// Local port for this run (default: the saved one, 7333).
    #[arg(long, short, env = "ZACK_PORT")]
    pub port: Option<u16>,
    /// Use this access token instead of the saved one.
    #[arg(long, env = "ZACK_WEB_TOKEN")]
    pub token: Option<String>,
    /// Full background sync interval in seconds (only while the UI is open; new inbox mail
    /// arrives by push in between).
    #[arg(long, default_value_t = 600)]
    pub sync_every: u64,
    /// Open the browser.
    #[arg(long)]
    pub open: bool,
    /// Start in the background and return (logs go to zack.log next to the database).
    #[arg(long)]
    pub detach: bool,
}

#[derive(Subcommand)]
pub enum RemoteCmd {
    /// How zack can be reached, and from where.
    Status,
    /// Publish zack on your tailnet with `tailscale serve` (HTTPS, tailnet members only).
    Tailscale {
        #[arg(value_parser = ["on", "off"])]
        state: String,
        /// HTTPS port on the tailnet name (default: 443, or a free one).
        #[arg(long)]
        https_port: Option<u16>,
    },
    /// Let a tailnet login in without the token (default: only this device's owner).
    Allow { login: String },
    /// Remove a tailnet login added with `allow`.
    Disallow { login: String },
    /// Listen on the local network (port + 2, token required).
    Lan {
        #[arg(value_parser = ["on", "off"])]
        state: String,
    },
    /// Your own reverse proxy: its public address (forward it to 127.0.0.1:port+2), or `off`.
    Proxy { url: String },
    /// Show the access token for remote browsers, or make a new one.
    Token {
        #[arg(long)]
        rotate: bool,
    },
}

#[derive(Subcommand)]
pub enum ServiceCmd {
    /// Whether zack starts when you log in.
    Status,
    /// Start zack serve when you log in (and now).
    Install,
    /// Stop starting zack at login.
    Uninstall,
}

#[derive(Args, Default)]
pub struct Filter {
    #[arg(long, short)]
    pub account: Option<String>,
    /// Folder path or role (inbox, sent, drafts, trash, junk, archive).
    #[arg(long, short)]
    pub folder: Option<String>,
    #[arg(long, short)]
    pub unread: bool,
    #[arg(long)]
    pub flagged: bool,
    #[arg(long, short = 'n', default_value_t = 25)]
    pub limit: usize,
    /// One row per conversation.
    #[arg(long, short = 'T')]
    pub threads: bool,
    #[arg(long, default_value_t = 0)]
    pub offset: usize,
    /// Only conversations with this tag.
    #[arg(long)]
    pub tag: Option<String>,
    /// Only snoozed conversations.
    #[arg(long)]
    pub snoozed: bool,
}

#[derive(Subcommand)]
pub enum AccountCmd {
    /// List accounts.
    List,
    /// Add an IMAP/SMTP account (prompts for the password; stored in the OS keyring).
    Add(AddAccount),
    /// Replace the stored password and verify it.
    Login {
        id: String,
        #[arg(long)]
        password_stdin: bool,
    },
    /// Check that IMAP and SMTP login work.
    Verify { id: String },
    /// Remove an account and its local data.
    Remove { id: String },
    /// Set the nickname and accent zack shows for an account (local only).
    Label {
        id: String,
        /// Nickname, e.g. "Uni"; empty clears it.
        label: Option<String>,
        /// blue, violet, aqua, orange, magenta or lime.
        #[arg(long)]
        tone: Option<String>,
    },
    /// Put accounts in this order (the rest follow): `zack account order work gmail`.
    Order {
        #[arg(required = true)]
        ids: Vec<String>,
    },
    /// Show the server's folders and which are synced; --skip/--keep change it.
    Folders {
        id: String,
        /// Stop syncing a folder (path or role, e.g. "junk"); repeatable.
        #[arg(long)]
        skip: Vec<String>,
        /// Sync a folder again; repeatable.
        #[arg(long)]
        keep: Vec<String>,
    },
    /// Show or change what agents may do on an account.
    Policy {
        id: String,
        #[arg(long)]
        read: Option<bool>,
        #[arg(long)]
        modify: Option<bool>,
        #[arg(long)]
        send: Option<bool>,
    },
}

#[derive(Subcommand)]
pub enum OauthCmd {
    /// Which providers have a sign-in app.
    Status,
    /// Register the sign-in app you created (prompts; shows the steps first).
    Setup {
        /// google or microsoft
        provider: String,
        #[arg(long)]
        client_id: Option<String>,
    },
    /// Forget a provider's sign-in app.
    Remove { provider: String },
}

#[derive(Args)]
pub struct AddAccount {
    /// Short local name, e.g. `work`.
    pub id: String,
    #[arg(long)]
    pub email: String,
    /// Sender display name.
    #[arg(long)]
    pub name: Option<String>,
    /// Provider preset (see `zack providers`); detected from the email when omitted.
    #[arg(long)]
    pub provider: Option<String>,
    /// IMAP server as host[:port] (implicit TLS, default port 993). Overrides the preset.
    #[arg(long)]
    pub imap: Option<String>,
    /// SMTP server as host[:port] (default 587 with STARTTLS; 465 implies TLS). Overrides the preset.
    #[arg(long)]
    pub smtp: Option<String>,
    /// Use implicit TLS for SMTP regardless of port.
    #[arg(long)]
    pub smtp_tls: bool,
    /// Login name if different from the email.
    #[arg(long)]
    pub username: Option<String>,
    /// Don't copy sent mail to the Sent folder (Gmail does this itself).
    #[arg(long)]
    pub no_save_sent: bool,
    /// Allow agents to send without approval.
    #[arg(long)]
    pub agent_send: bool,
    /// Read the password from the first line of stdin.
    #[arg(long)]
    pub password_stdin: bool,
    /// Sign in through the browser (Google, Microsoft) instead of a password.
    #[arg(long)]
    pub oauth: bool,
    /// Skip the login check.
    #[arg(long)]
    pub no_verify: bool,
}

#[derive(Subcommand)]
pub enum DraftCmd {
    /// Create a draft.
    New(ComposeArgs),
    /// List drafts.
    List {
        #[arg(long, value_parser = parse_status)]
        status: Option<DraftStatus>,
    },
    Show {
        id: i64,
    },
    /// Send a pending draft.
    Send {
        id: i64,
    },
    /// Delete a draft.
    Rm {
        id: i64,
    },
}

#[derive(Args)]
pub struct ComposeArgs {
    #[arg(long, short)]
    pub account: String,
    #[arg(long, short)]
    pub to: Vec<String>,
    #[arg(long)]
    pub cc: Vec<String>,
    #[arg(long)]
    pub bcc: Vec<String>,
    #[arg(long, short)]
    pub subject: Option<String>,
    /// Body text, or `-` to read it from stdin.
    #[arg(long, short)]
    pub body: Option<String>,
    /// Reply to this message id (fills recipients, subject, threading).
    #[arg(long)]
    pub reply_to: Option<i64>,
    /// Include the attachments of this message id (forwarding).
    #[arg(long)]
    pub forward: Option<i64>,
    /// Attach a file (repeatable).
    #[arg(long = "attach", value_name = "FILE")]
    pub attach: Vec<std::path::PathBuf>,
}

fn parse_status(s: &str) -> std::result::Result<DraftStatus, String> {
    match s {
        "pending" => Ok(DraftStatus::Pending),
        "sent" => Ok(DraftStatus::Sent),
        "failed" => Ok(DraftStatus::Failed),
        _ => Err("expected pending, sent or failed".into()),
    }
}

/// Parse `host[:port]` (see [`Endpoint::parse`]).
pub fn endpoint(s: &str, default_port: u16, force_tls: bool) -> Result<Endpoint> {
    Endpoint::parse(s, default_port, force_tls)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zack_core::config::Security;

    #[test]
    fn endpoints() {
        let e = endpoint("mail.x.de", 587, false).unwrap();
        assert_eq!((e.port, e.security), (587, Security::StartTls));
        let e = endpoint("mail.x.de:465", 587, false).unwrap();
        assert_eq!((e.port, e.security), (465, Security::Tls));
        let e = endpoint("mail.x.de", 993, false).unwrap();
        assert_eq!((e.port, e.security), (993, Security::Tls));
        assert!(endpoint(":1", 993, false).is_err());
    }

    #[test]
    fn cli_parses() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
