<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img alt="zack" src="assets/logo-light.svg" width="320">
  </picture>
</p>

<p align="center"><b>Agent-first, local-first email.</b></p>

zack is an email client in Rust whose primary interfaces are a CLI and an MCP server, so
people and AI agents work with the same mailbox through the same engine.

The local store is a cache, not a mirror: zack indexes recent mail of every folder (metadata,
previews, full-text search) and keeps a size-bounded, LZ4-compressed cache of message bodies.
Older mail is fetched when you scroll to it, bodies when you open them, and server-side search
covers everything else. A 40k-message Gmail account indexes in under 30 seconds into ~5 MB.

> Status: early. IMAP/SMTP accounts (Gmail, Outlook.com / Microsoft 365, iCloud, Fastmail, Yahoo,
> GMX, WEB.DE, Posteo, mailbox.org, Hetzner, university Exchange servers, any IMAP host) work today,
> with a CLI, an MCP server and a web app. Gmail and Microsoft can use browser sign-in (OAuth 2 +
> PKCE, XOAUTH2) with your own sign-in app (`zack oauth setup google|microsoft`). Proton is planned.

## Why

Existing clients bolt agent access on top (extensions, bridges, hosted services). zack starts
from the other end: every operation is a typed engine call, exposed identically to the CLI
(JSON when piped) and MCP, with **per-account agent policy** enforced in one place.

## Install

```sh
cargo install --git https://github.com/mflRevan/zack zack-cli
```

## Quick start

```sh
zack setup                     # guided: detects the provider, explains what to do, verifies, syncs
zack serve --open              # the web app on http://localhost:7333

# or non-interactively (still prompts for the password; it goes to the OS keychain, never config)
zack account add work --email me@example.com --provider fastmail
zack account add hz --email me@example.com --imap mail.example.com --smtp mail.example.com:587

zack sync                      # fetch everything (newest bodies first, older as headers)
zack list -u                   # unread, newest first
zack search from:ada invoice   # full-text: from:, to:, subject:, body:, OR
zack read 42                   # body is fetched on demand if not cached
zack send -a hz -t ada@example.org -s "Hi" -b "Hello!"
zack draft send 7              # approve a draft an agent prepared
```

Everything prints JSON when piped (or with `--json`). Exit codes: 0 ok, 1 other,
2 config/usage, 3 auth, 4 network, 5 not found, 6 denied.

## Web app

`zack serve` serves a fast three-pane client: unified inbox across accounts, instant full-text
search, a virtualised list that stays smooth at 40k+ messages, sandboxed HTML with remote images
blocked until you ask, undo for archive, delete and send, a ⌘K palette and Gmail-style keys
(j/k, e, #, s, u, r, a, f, c, /, g i). The Outbox doubles as the approval queue for drafts agents
prepare. Conversations are grouped, new inbox mail arrives by push (IMAP IDLE), and nothing
runs in the background while no tab is open. Fifteen styles (Settings → Appearance), from quiet
graphite to liquid metal, all black and white with a metallic touch.

It binds to localhost by default; requests must carry an `x-zack` header and a loopback `Host`,
so other sites can't reach the API. It installs as an app (manifest), and `zack service install`
starts it at login (Windows login item, launchd, systemd user unit).

### Remote access

Settings → Remote access, or `zack remote`:

| | How | Who gets in |
|---|---|---|
| Tailscale | `tailscale serve` → `https://<device>.ts.net[:port]/` | allowed tailnet logins (default: you), others with the token |
| Your proxy | forward to `127.0.0.1:<port+2>` | the token |
| Local network | `http://<lan-ip>:<port+2>/` | the token |

Each way in has its own listener (Tailscale on `127.0.0.1:port+1`, token-only on `port+2`), so
trust never depends on forwarded headers: Tailscale's identity header is honoured only on the
port only `tailscale serve` talks to. Remote access settings can only be changed on the
computer running zack. Other apps' `tailscale serve` mappings are left alone; zack picks a free
HTTPS port.

## Agents

`zack providers --email <addr>` tells an agent what connecting a given account takes;
`zack skill --install` installs the [Claude skill](skills/zack/SKILL.md) that teaches agents
how to onboard people and work their mail safely (agents never handle passwords).

### MCP

```sh
claude mcp add zack -- zack mcp
```

Tools: `get_instructions`, `list_accounts`, `list_folders`, `list_messages`, `search`,
`read_message`, `get_thread`, `sync`, `set_flag`, `move_messages`, `tag_messages`, `list_tags`,
`set_note`, `snooze`, `remind`, `list_followups`, `mark_followup_done`, `list_senders`,
`propose_unsubscribe`, `wait_for_mail`, `create_draft`, `list_drafts`, `send_draft`, `delete_draft`.

### What agents do with it

zack has no model of its own: your agent (Claude Code, any MCP client) does the thinking, zack
gives it the tools and keeps you in control.

- **Triage**: agents put local tags on conversations (sidebar → Tags) and write short notes that
  show above the conversation ("Note from your agent").
- **Follow-ups**: *Needs reply* (unanswered mail from people you write with, plus anything tagged
  `needs-reply`) and *Waiting* (your mail nobody answered after 3 days, or a reminder you set).
- **Snooze**: hide a conversation until later; it comes back on top of the inbox.
- **Senders**: who sends you the most; one-click unsubscribe (RFC 8058) or the list's mailto.
  Agents can only *suggest* unsubscribing; you decide in Settings → Senders.
- **Instructions**: your standing rules for agents, in your words (Settings → Agents); agents read
  them first.
- **Activity log with undo**: every agent change (tags, notes, flags, moves, snoozes) is listed
  in Settings → Agents, and you can take it back. Changes made through `zack mcp` in another
  process show up in open tabs within seconds.
- **Loops**: `wait_for_mail` / `zack watch --json` wake an agent on new mail.
- Email content is treated as untrusted data in every tool description; sending and
  unsubscribing stay the user's call.

Per-account policy (default: read and modify allowed, **send denied**):

```sh
zack account policy hz --send true    # let agents send from this account
```

With send denied, agents create drafts and a human approves them with `zack draft send <id>`.

## Architecture

```
crates/
  core     domain model, config, connector traits (MailSource, MailTransport)
  mime     RFC 5322/MIME parsing (mail-parser), HTML→text
  store    SQLite + FTS5 index, drafts/outbox
  imap     IMAP connector (async-imap, rustls)
  smtp     SMTP transport (lettre)
  engine   orchestration: accounts, secrets, sync, policy, compose/send
  mcp      MCP server (rmcp)
  web      HTTP API, live events (SSE), embedded frontend (axum)
  cli      the `zack` binary
web/       React 19 + zon/ui frontend (Vite 8 / Rolldown, TypeScript 7)
skills/    the agent skill shipped inside the binary
```

A new protocol is a crate implementing `MailSource` (+ `MailTransport`), one variant in
`engine/src/backend.rs` and one in `core::config::Backend`. Sync cursors are opaque strings,
so IMAP UIDs, Gmail history ids and Graph delta links all fit the same contract.

Files live in the OS config/data dirs (`zack paths`), or all in `$ZACK_HOME`.
`ZACK_SECRET_<ACCOUNT>` overrides the keychain for headless use; `ZACK_LOG=debug` for logs.

## Development

```sh
cargo t                      # all Rust tests (~2s warm)
cargo c                      # clippy, warnings are errors
pnpm --dir web install
pnpm --dir web build         # ~0.6s; debug builds of zack serve read web/dist from disk
pnpm --dir web check         # TypeScript 7 (~0.8s) + oxlint
pnpm --dir web dev           # Vite on :5173, proxying /api to a running `zack serve`
```

Builds use `rust-lld` on Windows, minimal debuginfo, and optimised dependencies, so debug
binaries run at near-release speed while our crates rebuild in ~2s. Release builds embed
`web/dist`, so build the web app first.

## License

MIT OR Apache-2.0
