#!/usr/bin/env python3
"""Agent-task benchmark on simulated mail: how long each step takes and how much output an
agent has to read (bytes and approximate tokens). Runs in a throwaway profile; never touches
real accounts.

    python scripts/bench.py --zack target/release/zack --variant baseline --out docs/bench/baseline.json
    python scripts/bench.py --zack target/release/zack --variant lean --latency 40

Each task is what an agent does for a typical request, as a sequence of CLI calls. The
`baseline` variant uses only what the CLI offered before the agent-toolset work; `lean` uses
the new surface (digested bodies, projections, query selection, batch, brief). Steps marked
setup are not counted (they stand in for knowledge the agent already has).

Tokens are estimated as characters / 4.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass, field


@dataclass
class Step:
    task: str
    cmd: list[str]
    seconds: float
    bytes: int
    tokens: int
    ok: bool


@dataclass
class Runner:
    zack: str
    home: str
    steps: list[Step] = field(default_factory=list)
    task: str = ""

    def run(self, *args: str, stdin: str | None = None, count: bool = True) -> str:
        env = {**os.environ, "ZACK_HOME": self.home, "ZACK_ACTOR": "agent", "NO_COLOR": "1"}
        t = time.perf_counter()
        p = subprocess.run([self.zack, *args], input=stdin, capture_output=True, text=True, encoding="utf-8", env=env)
        dt = time.perf_counter() - t
        out = p.stdout
        if count:
            self.steps.append(Step(self.task, list(args), dt, len(out.encode()), math.ceil(len(out) / 4), p.returncode == 0))
        if p.returncode != 0:
            print(f"  ! zack {' '.join(args)} -> {p.returncode}: {(p.stdout + p.stderr).strip()[:300]}", file=sys.stderr)
        return out

    def json(self, *args: str, count: bool = True, stdin: str | None = None):
        out = self.run(*args, count=count, stdin=stdin)
        try:
            return json.loads(out)
        except json.JSONDecodeError:
            return None


BULK_HINTS = ("newsletter", "deals", "info@", "digest", "events@", "no-reply", "noreply", "builds@", "alerts@", "orders@", "calendar-notification")


def looks_bulk(m: dict) -> bool:
    """Stands in for the agent's judgement in the baseline (it has no list/automated facts)."""
    sender = (m.get("from") or {}).get("email", "") if isinstance(m.get("from"), dict) else str(m.get("from", ""))
    return any(h in sender.lower() for h in BULK_HINTS)


def longest_thread(r: Runner) -> int:
    rows = r.json("list", "-f", "inbox", "-T", "-n", "300", "--json", count=False) or []
    best = max(rows, key=lambda m: m.get("thread_size", m.get("thread", 1)))
    return best["id"]


# ------------------------------------------------------------------------------------- tasks


def baseline(r: Runner) -> None:
    r.task = "orient"
    r.run("instructions", "--json")
    r.run("sync", "--json")
    r.run("list", "-f", "inbox", "-u", "-T", "-n", "50", "--json")

    r.task = "read_thread"
    tid = longest_thread(r)
    thread = r.json("thread", str(tid), "--json")
    for m in thread["messages"]:
        r.run("read", str(m["id"]), "--json")

    r.task = "followups"
    r.run("followups", "--json")

    r.task = "search"
    r.run("search", "atlas", "-n", "50", "--json")

    r.task = "count_unread_lists"
    rows = r.json("list", "-f", "inbox", "-u", "-n", "1000", "--json") or []
    _ = sum(1 for m in rows if looks_bulk(m))

    r.task = "archive_lists"
    rows = r.json("list", "-f", "inbox", "-n", "1000", "--json") or []
    ids = [str(m["id"]) for m in rows if looks_bulk(m)]
    if ids:
        r.run("move", *ids, "--to", "archive", "--json")


def lean(r: Runner) -> None:
    r.task = "orient"
    r.run("brief", "--json")

    r.task = "read_thread"
    tid = longest_thread(r)
    r.run("thread", str(tid), "--bodies", "--json")

    r.task = "followups"
    r.run("followups", "--format", "tsv")

    r.task = "search"
    r.run("search", "atlas", "-n", "50", "--format", "tsv")

    r.task = "count_unread_lists"
    r.run("count", "in:inbox is:unread -kind:personal", "--json")

    r.task = "archive_lists"
    r.run("move", "--query", "in:inbox -kind:personal", "--to", "archive", "--json")


VARIANTS = {"baseline": baseline, "lean": lean}


def free_port() -> int:
    import socket
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def suite(zack: str, variant: str, latency: int, messages: int, serve: bool) -> list[Step]:
    home = tempfile.mkdtemp(prefix="zack-bench-")
    server = None
    try:
        r = Runner(zack, home)
        r.run("dev", "seed", "-n", str(messages), "--latency", "0", "--json", count=False)
        if latency:
            r.run("dev", "latency", str(latency), count=False)
        if serve:
            # A running `zack serve` for this profile: CLI calls run inside it (warm sessions).
            env = {**os.environ, "ZACK_HOME": home}
            server = subprocess.Popen([zack, "serve", "--port", str(free_port())], env=env,
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            for _ in range(100):
                if os.path.exists(os.path.join(home, "serve.json")):
                    break
                time.sleep(0.05)
        VARIANTS[variant](r)
        return r.steps
    finally:
        if server:
            server.kill()
            server.wait()
        shutil.rmtree(home, ignore_errors=True)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--zack", default="target/release/zack")
    ap.add_argument("--variant", choices=VARIANTS, default="baseline")
    ap.add_argument("--latency", type=int, default=0, help="simulated round trip in ms")
    ap.add_argument("--messages", type=int, default=600, help="per account")
    ap.add_argument("--repeat", type=int, default=3)
    ap.add_argument("--serve", action="store_true", help="run a zack serve so CLI calls are forwarded to it")
    ap.add_argument("--out")
    a = ap.parse_args()

    runs = [suite(a.zack, a.variant, a.latency, a.messages, a.serve) for _ in range(a.repeat)]
    # Median per step position across runs (same steps each run: the data is deterministic).
    steps = []
    for i, s in enumerate(runs[0]):
        times = [run[i].seconds for run in runs if i < len(run)]
        steps.append({**s.__dict__, "seconds": round(statistics.median(times), 4)})
    tasks: dict[str, dict] = {}
    for s in steps:
        t = tasks.setdefault(s["task"], {"calls": 0, "seconds": 0.0, "bytes": 0, "tokens": 0, "ok": True})
        t["calls"] += 1
        t["seconds"] = round(t["seconds"] + s["seconds"], 4)
        t["bytes"] += s["bytes"]
        t["tokens"] += s["tokens"]
        t["ok"] = t["ok"] and s["ok"]
    total = {k: round(sum(t[k] for t in tasks.values()), 4) for k in ("calls", "seconds", "bytes", "tokens")}
    result = {"variant": a.variant, "serve": a.serve, "latency_ms": a.latency, "messages_per_account": a.messages, "repeat": a.repeat,
              "tasks": tasks, "total": total, "steps": steps}

    print(f"{a.variant}{' + serve' if a.serve else ''} (latency {a.latency} ms, median of {a.repeat})")
    print(f"{'task':<20}{'calls':>6}{'seconds':>10}{'bytes':>10}{'~tokens':>9}")
    for name, t in tasks.items():
        mark = "" if t["ok"] else "  (errors)"
        print(f"{name:<20}{t['calls']:>6}{t['seconds']:>10.3f}{t['bytes']:>10}{t['tokens']:>9}{mark}")
    print(f"{'total':<20}{total['calls']:>6}{total['seconds']:>10.3f}{total['bytes']:>10}{total['tokens']:>9}")
    if a.out:
        os.makedirs(os.path.dirname(a.out) or ".", exist_ok=True)
        with open(a.out, "w", encoding="utf-8") as f:
            json.dump(result, f, indent=1)


if __name__ == "__main__":
    main()
