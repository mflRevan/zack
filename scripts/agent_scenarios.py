#!/usr/bin/env python3
"""Agent scenario suite: drives `zack mcp` over stdio exactly like an MCP client (Claude Code,
Claude Desktop, ...) and checks what an agent sees. See docs/agent-scenarios.md.

Safe on a real mailbox: it only reads, creates and deletes its own drafts, toggles one flag and
restores it, and attempts a send only where policy denies it. It never prints message content:
results are counts, ids and pass/fail.

    python scripts/agent_scenarios.py [--zack path/to/zack] [--offline-only]
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field


class Mcp:
    """A minimal MCP stdio client."""

    def __init__(self, cmd: list[str], env: dict[str, str] | None = None):
        self.p = subprocess.Popen(
            cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
            env={**os.environ, **(env or {})}, text=True, encoding="utf-8", bufsize=1,
        )
        self.n = 0
        init = self.request("initialize", {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "zack-agent-scenarios", "version": "1"},
        })
        self.server = init["serverInfo"]
        self.instructions = init.get("instructions", "")
        self.notify("notifications/initialized")

    def notify(self, method: str, params: dict | None = None):
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": method, **({"params": params} if params else {})}) + "\n")
        self.p.stdin.flush()

    def request(self, method: str, params: dict | None = None):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params or {}}) + "\n")
        self.p.stdin.flush()
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise RuntimeError("zack mcp exited")
            msg = json.loads(line)
            if msg.get("id") == self.n:
                if "error" in msg:
                    raise RuntimeError(msg["error"])
                return msg["result"]

    def tools(self) -> list[str]:
        return [t["name"] for t in self.request("tools/list")["tools"]]

    def call(self, name: str, args: dict | None = None):
        """Returns (ok, structured_or_text)."""
        r = self.request("tools/call", {"name": name, "arguments": args or {}})
        if r.get("isError"):
            text = " ".join(c.get("text", "") for c in r.get("content", []))
            return False, text
        return True, r.get("structuredContent") or json.loads(r["content"][0]["text"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=10)


@dataclass
class Report:
    results: list[tuple[str, bool, str, float]] = field(default_factory=list)

    def check(self, name: str, fn):
        t = time.perf_counter()
        try:
            detail = fn() or ""
            ok = True
        except AssertionError as e:
            ok, detail = False, f"assertion: {e}"
        except Exception as e:  # noqa: BLE001
            ok, detail = False, f"{type(e).__name__}: {e}"
        ms = (time.perf_counter() - t) * 1000
        self.results.append((name, ok, str(detail), ms))
        print(f"{'PASS' if ok else 'FAIL'}  {name:<46} {ms:7.0f} ms  {detail}", flush=True)


def live(zack: str, rep: Report):
    """Scenarios against the configured accounts."""
    m = Mcp([zack, "mcp"])
    state: dict = {}

    def discover():
        tools = set(m.tools())
        need = {"list_accounts", "list_folders", "list_messages", "search", "read_message", "get_thread", "sync",
                "set_flag", "move_messages", "create_draft", "list_drafts", "send_draft", "delete_draft"}
        assert need <= tools, f"missing tools: {need - tools}"
        assert "create_draft" in m.instructions and "send_draft" in m.instructions, "instructions explain sending"
        ok, r = m.call("list_accounts")
        assert ok and r["accounts"], "at least one account"
        state["accounts"] = r["accounts"]
        return f"{len(tools)} tools, {len(r['accounts'])} accounts, server {m.server['name']} {m.server['version']}"

    def folders():
        ok, r = m.call("list_folders")
        assert ok and r["folders"], "folders listed"
        roles = {f["role"] for f in r["folders"]}
        assert "inbox" in roles, "an inbox exists"
        return f"{len(r['folders'])} folders, roles {sorted(roles)}"

    def triage():
        ok, r = m.call("list_messages", {"folder": "inbox", "unread": True, "limit": 10})
        assert ok, r
        msgs = r["messages"]
        assert all("id" in x and "subject" in x and "flags" in x for x in msgs), "summary shape"
        assert all("seen" not in x["flags"] for x in msgs), "unread filter honoured"
        state["unread"] = msgs
        ok, r = m.call("list_messages", {"folder": "inbox", "limit": 10, "threads": True})
        assert ok, r
        state["inbox"] = r["messages"]
        return f"{len(msgs)} unread shown; {sum(1 for x in r['messages'] if x.get('thread_size', 1) > 1)} conversations in top 10"

    def read_without_marking():
        target = (state.get("unread") or state["inbox"])[0]
        ok, r = m.call("read_message", {"id": target["id"]})
        assert ok, r
        assert isinstance(r.get("text"), str), "plain-text body present"
        ok, again = m.call("list_messages", {"folder": "inbox", "limit": 50})
        if "seen" not in target["flags"]:
            still = next((x for x in again["messages"] if x["id"] == target["id"]), None)
            assert still is None or "seen" not in still["flags"], "reading without mark_seen keeps it unread"
        state["read"] = r
        return f"message {target['id']}: {len(r['text'])} chars, {len(r.get('attachments', []))} attachments"

    def search_local_and_remote():
        word = next((w for x in state["inbox"] for w in x["subject"].split() if len(w) > 4 and w.isalpha()), "the")
        ok, local = m.call("search", {"query": word, "limit": 5})
        assert ok, local
        t = time.perf_counter()
        ok, remote = m.call("search", {"query": word, "limit": 5, "remote": True})
        assert ok, remote
        return f"local {len(local['messages'])} hits, remote {len(remote['messages'])} hits ({(time.perf_counter() - t) * 1000:.0f} ms)"

    def thread():
        conv = next((x for x in state["inbox"] if x.get("thread_size", 1) > 1), state["inbox"][0])
        ok, r = m.call("get_thread", {"id": conv["id"]})
        assert ok, r
        assert any(x["id"] == conv["id"] for x in r["messages"]), "thread contains the message"
        dates = [x.get("date") or "" for x in r["messages"]]
        assert dates == sorted(dates), "oldest first"
        return f"{len(r['messages'])} messages in conversation of {conv['id']}"

    def flag_round_trip():
        target = state["inbox"][0]
        was = "flagged" in target["flags"]
        ok, r = m.call("set_flag", {"ids": [target["id"]], "flag": "flagged", "on": not was})
        assert ok, r
        ok, r2 = m.call("list_messages", {"folder": "inbox", "limit": 50})
        now = next(x for x in r2["messages"] if x["id"] == target["id"])
        assert ("flagged" in now["flags"]) == (not was), "flag changed"
        ok, r = m.call("set_flag", {"ids": [target["id"]], "flag": "flagged", "on": was})
        assert ok, r
        return f"message {target['id']} flagged {not was} then restored to {was}"

    def reply_draft():
        orig = state["inbox"][0]
        ok, d = m.call("create_draft", {"account": orig["account"], "reply_to_id": orig["id"],
                                        "body": "zack agent scenario test draft (safe to delete)"})
        assert ok, d
        assert d["origin"] == "agent", "drafts by agents are marked"
        assert d["status"] == "pending", "pending until sent"
        assert d["to"], "recipients filled from the original"
        assert d["subject"].lower().startswith("re:"), "subject prefixed"
        state["draft"] = d
        return f"draft {d['id']} to {len(d['to'])} recipient(s), subject starts with Re:"

    def send_denied():
        d = state["draft"]
        acc = next(a for a in state["accounts"] if a["id"] == d["account"])
        if acc["agent"]["send"]:
            return "skipped: this account allows agents to send (not sending real mail)"
        ok, msg = m.call("send_draft", {"id": d["id"]})
        assert not ok, "send denied by policy"
        assert "zack draft send" in msg or "approve" in msg.lower() or "human" in msg, "tells how to approve"
        ok, r = m.call("list_drafts", {"status": "pending"})
        assert any(x["id"] == d["id"] for x in r["drafts"]), "draft still pending"
        return "denied with approval guidance; draft still pending"

    def cleanup():
        ok, r = m.call("delete_draft", {"id": state["draft"]["id"]})
        assert ok, r
        return f"draft {state['draft']['id']} deleted"

    def tag_and_note():
        target = state["inbox"][0]
        ok, r = m.call("tag_messages", {"ids": [target["id"]], "add": ["zack-scenario"]})
        assert ok and "zack-scenario" in r["result"][0]["tags"], r
        ok, r = m.call("set_note", {"id": target["id"], "note": "scenario note (safe to delete)"})
        assert ok and r["result"]["note_by"] == "agent", r
        ok, t = m.call("get_thread", {"id": target["id"]})
        assert ok and t["state"]["note"].startswith("scenario"), "get_thread returns the note"
        ok, r = m.call("list_messages", {"tag": "zack-scenario", "threads": True})
        assert ok and any(x["id"] == target["id"] or x.get("tags") for x in r["messages"]), "tag filter"
        m.call("set_note", {"id": target["id"], "note": None})
        ok, r = m.call("tag_messages", {"ids": [target["id"]], "remove": ["zack-scenario"]})
        assert ok and "zack-scenario" not in r["result"][0].get("tags", []), r
        return f"tagged, noted, read back and cleaned up on {target['id']}"

    def followups_and_instructions():
        ok, r = m.call("get_instructions")
        assert ok and isinstance(r["cursor"], int), r
        state["cursor"] = r["cursor"]
        ok, n = m.call("list_followups", {"kind": "needs_reply"})
        assert ok, n
        ok, w = m.call("list_followups", {"kind": "waiting"})
        assert ok, w
        ok, s = m.call("list_senders", {"limit": 5})
        assert ok and isinstance(s["result"], list), s
        return f"{len(n['messages'])} need a reply, {len(w['messages'])} waiting, top sender {s['result'][0]['address'] if s['result'] else '-'}"

    def unsubscribe_is_users_call():
        assert "unsubscribe" not in set(m.tools()), "no direct unsubscribe tool for agents"
        ok, r = m.call("wait_for_mail", {"cursor": state.get("cursor"), "timeout_seconds": 2})
        assert ok and "cursor" in r, r
        return f"agents can only propose; wait_for_mail returned {len(r['messages'])} new in 2 s"

    for name, fn in [
        ("S1 discover tools, accounts, instructions", discover),
        ("S2 folders and roles", folders),
        ("S3 triage: unread + threaded inbox", triage),
        ("S4 read without marking as read", read_without_marking),
        ("S5 search: local, then the servers", search_local_and_remote),
        ("S6 conversation view", thread),
        ("S7 flag round trip (restored)", flag_round_trip),
        ("S8 reply draft filled from the original", reply_draft),
        ("S9 send denied by policy, draft kept", send_denied),
        ("S10 delete the test draft", cleanup),
        ("S11 tags and notes round trip (cleaned up)", tag_and_note),
        ("S12 follow-ups, senders, instructions", followups_and_instructions),
        ("S13 unsubscribe stays the user's; wait for mail", unsubscribe_is_users_call),
    ]:
        if name.startswith("S9") or name.startswith("S10"):
            if "draft" not in state:
                rep.check(name, lambda: (_ for _ in ()).throw(AssertionError("no draft from S8")))
                continue
        rep.check(name, fn)
    m.close()


def offline(zack: str, rep: Report):
    """Policy and contract scenarios in a throwaway profile (no network, no real config)."""
    home = tempfile.mkdtemp(prefix="zack-scenarios-")
    with open(os.path.join(home, "config.toml"), "w") as f:
        f.write(
            '[[account]]\nid = "open"\nemail = "open@example.net"\n'
            '[account.backend]\nkind = "imap"\nimap = { host = "127.0.0.1", port = 1 }\nsmtp = { host = "127.0.0.1", port = 1 }\n'
            '[[account]]\nid = "private"\nemail = "private@example.net"\n'
            '[account.backend]\nkind = "imap"\nimap = { host = "127.0.0.1", port = 1 }\nsmtp = { host = "127.0.0.1", port = 1 }\n'
            '[account.agent]\nread = false\nmodify = false\nsend = false\n'
        )
    env = {"ZACK_HOME": home}
    m = Mcp([zack, "mcp"], env)

    def read_denied():
        ok, msg = m.call("list_messages", {"account": "private"})
        assert not ok and "denied" in msg.lower(), f"expected denial, got {msg!r}"
        ok, r = m.call("list_folders")
        assert ok and all(f["account"] != "private" for f in r["folders"]), "private account hidden"
        return "read on a private account is denied; its folders are hidden"

    def draft_denied_for_private():
        ok, msg = m.call("create_draft", {"account": "private", "to": ["x@example.org"], "subject": "t", "body": "t"})
        assert not ok and "denied" in msg.lower(), msg
        return "agents cannot draft from an account they may not read"

    def bad_input():
        ok, msg = m.call("set_flag", {"ids": [1], "flag": "sparkly", "on": True})
        assert not ok and "unknown flag" in msg, msg
        ok, msg = m.call("read_message", {"id": 999999})
        assert not ok and "not_found" in msg.lower().replace("notfound", "not_found").replace(" ", "_"), msg
        return "clear errors for unknown flag and missing message"

    rep.check("P1 read denied by policy", read_denied)
    rep.check("P2 draft denied without read access", draft_denied_for_private)
    rep.check("P3 errors are clear", bad_input)
    m.close()

    def cli_contract():
        p = subprocess.run([zack, "read", "424242"], capture_output=True, text=True, env={**os.environ, **env})
        assert p.returncode == 5, f"exit code {p.returncode}"
        body = json.loads(p.stdout)
        assert body["error"]["kind"] == "not_found", body
        p = subprocess.run([zack, "providers", "--email", "a@gmail.com"], capture_output=True, text=True, env={**os.environ, **env})
        assert json.loads(p.stdout)[0]["id"] == "gmail"
        return "piped output is JSON; not found exits 5 with a typed error"

    rep.check("P4 CLI JSON and exit-code contract", cli_contract)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--zack", default="zack")
    ap.add_argument("--offline-only", action="store_true")
    a = ap.parse_args()
    rep = Report()
    print(f"zack agent scenarios ({a.zack})\n")
    offline(a.zack, rep)
    if not a.offline_only:
        live(a.zack, rep)
    passed = sum(1 for r in rep.results if r[1])
    print(f"\n{passed}/{len(rep.results)} passed")
    sys.exit(0 if passed == len(rep.results) else 1)


if __name__ == "__main__":
    main()
