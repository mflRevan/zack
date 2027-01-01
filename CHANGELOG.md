# Changes

What changed for people who use zack. The newest version is at
[releases/latest](https://github.com/mflRevan/zack/releases/latest). `scripts/release.py bump` turns
"Unreleased" into a version, and that section becomes the release's page.

## Unreleased

## 0.1.2 (2027-01-01)

One simpler way to connect accounts, still an alpha.

- Accounts connect with an app password (or the mailbox password, where the provider allows it). Signing in through the browser is gone: it needed a sign-in app of your own in Google's or Microsoft's console. If an account of yours used it, create an app password and enter it under Settings, Accounts, "Change password".
- Outlook.com and Microsoft 365 can't be connected for now: Microsoft only allows its own browser sign-in.
- zack has a website: https://mflrevan.github.io/zack/

## 0.1.1 (2026-12-31)

Fixes for 0.1.0, still an alpha.

- zack didn't start on a database an earlier development build had touched ("table id_floor has no column named name"). Preparing the database for a new version now either works completely or changes nothing.
- "Start at login", turned on in the app, opened a window instead of running quietly in the background.
- Uninstalling opened your mailbox. It doesn't touch it anymore.
- Several zacks starting at the same moment could get in each other's way.
- When zack can't start, its window now offers the newest version, so a bad release can always be repaired.
- Settings, Agents: turn on the `zack` command for your terminal and your agents.

## 0.1.0 (2026-12-30)

The first release, an alpha.

- One inbox for all your IMAP accounts, with fast search, snooze, follow-ups, tags and custom inboxes.
- A command line and an MCP server for AI agents, with permissions per account, and a log of everything agents did that you can undo.
- Your mail stays with your provider; zack keeps a local index and cache.
