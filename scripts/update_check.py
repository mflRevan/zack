"""Update an installed desktop app for real, from a local server, and back again.

    python scripts/update_check.py --old dist/0.1.0 --new dist/0.1.1-dev.1

Each folder holds one debug build's update file and its `.sig` (Windows installer or AppImage),
built with the same test key (TAURI_SIGNING_PRIVATE_KEY, and ZACK_UPDATE_PUBKEY for its public half). Uses an empty profile in a temporary folder.
Checks: a tampered download is refused, the update installs and restarts, the profile survives,
running agents (`zack mcp`) don't block it, and Stable takes a development build back.
"""

import argparse
import functools
import http.server
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path

from smoke_app import check, not_over_a_real_install, processes, run

WINDOWS, MAC = os.name == "nt", sys.platform == "darwin"


def update_file(folder):
    return next(f for f in Path(folder).iterdir() if f.suffix != ".sig")


def version_of(f):
    return re.search(r"_(\d+\.\d+\.\d+(?:-dev\.\d+)?)_", f.name)[1]


def use_dev(home):
    """Choose the development channel in the config, as Settings would."""
    f = home / "config.toml"
    f.write_text(re.sub(r'channel = "\w+"', 'channel = "dev"', f.read_text()))
    return 'channel = "dev"' in f.read_text()


class App:
    def __init__(self, home):
        self.home = home

    def call(self, method, path, body=None):
        port = json.loads((self.home / "serve.json").read_text())["port"]
        data = None if body is None and method == "GET" else json.dumps(body or {}).encode()
        headers = {"x-zack": "check", "content-type": "application/json"}
        req = urllib.request.Request(f"http://127.0.0.1:{port}/api{path}", data, headers, method=method)
        with urllib.request.urlopen(req, timeout=30) as r:
            return json.load(r)

    def until(self, what, ok, seconds=60):
        end, last = time.time() + seconds, None
        while time.time() < end:
            try:
                last = ok()
                if last:
                    return check(True, what) or last
            except (OSError, ValueError, urllib.error.URLError):
                pass
            time.sleep(0.3)
        log = self.home / "zack-app.log"
        print(log.read_text(errors="replace")[-2000:] if log.exists() else "no log")
        try:
            print("update state:", self.call("GET", "/update"))
        except (OSError, ValueError) as e:
            print("the app doesn't answer:", e)
        check(False, f"{what} (last: {last})")

    def state(self):
        return self.call("GET", "/update")["status"]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--old", required=True)
    p.add_argument("--new", required=True)
    a = p.parse_args()
    if not WINDOWS and not MAC and not (os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY")):
        # One virtual display for all of it: the restarted app must find it still there.
        sys.exit(subprocess.call(["xvfb-run", "-a", "dbus-run-session", "--", sys.executable, *sys.argv]))
    not_over_a_real_install()
    old, new = update_file(a.old), update_file(a.new)
    v_old, v_new = version_of(old), version_of(new)
    tmp = Path(tempfile.mkdtemp(prefix="zack-update-")).resolve()
    web, home, folder = tmp / "web", tmp / "profile", tmp / "app"
    web.mkdir(), folder.mkdir()
    served = []

    class Handler(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            served.append(self.path)

    handler = functools.partial(Handler, directory=str(web))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}"

    def offer(f, tamper=False):
        data = f.read_bytes()
        (web / f.name).write_bytes(data[:-1] + bytes([data[-1] ^ 1]) if tamper else data)
        entry = {"url": f"{base}/{f.name}", "signature": Path(f"{f}.sig").read_text().strip()}
        key = "windows-x86_64" if WINDOWS else "darwin-aarch64" if MAC else "linux-x86_64"
        manifest = {"version": version_of(f), "notes": "test", "platforms": {key: entry}}
        (web / "latest.json").write_text(json.dumps(manifest))

    # Debug builds look here instead of on GitHub.
    home.mkdir()
    (home / "update-url").write_text(f"{base}/latest.json")
    # Whatever is started here, installers included, must never see the real profile.
    os.environ["ZACK_HOME"] = str(home)
    env = {**os.environ, "TMPDIR": str(tmp)}

    def stop_app():
        if WINDOWS:
            stop = f"Get-Process zack-app -ErrorAction SilentlyContinue | ? {{ $_.Path -like '{folder}*' }} | % {{ [void]$_.CloseMainWindow() }}"
            subprocess.run(["powershell", "-NoProfile", "-Command", stop])
        else:
            subprocess.run(["pkill", "-TERM", "-f", f"zack-app.*{home}|{folder}.*{home}"])

    app, agent, started = App(home), None, None
    try:
        if WINDOWS:
            check(run(old, "/S", f"/D={folder}").returncode == 0, f"{v_old} is installed")
            cmd, cli = [folder / "zack-app.exe"], folder / "zack.exe"
        elif MAC:
            with tarfile.open(old) as t:
                t.extractall(folder, filter="tar")
            programs = folder / "zack.app/Contents/MacOS"
            cmd, cli = [programs / "zack-app"], programs / "zack"
        else:
            image = folder / "zack.AppImage"
            shutil.copy2(old, image)
            image.chmod(0o755)
            cmd, cli = [image], None
        started = subprocess.Popen([str(c) for c in [*cmd, "--home", home]], env=env)
        app.until(f"{v_old} runs", lambda: app.call("GET", "/status")["version"] == v_old)
        app.call("PUT", "/instructions", {"instructions": "keep me"})
        if cli:
            # An agent's session holds the CLI open during the update.
            agent_env = {**env, "ZACK_HOME": str(home)}
            agent = subprocess.Popen([str(cli), "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=agent_env)

        offer(new, tamper=True)
        app.call("PUT", "/update", {"channel": "dev", "auto": False})
        app.until(f"it finds {v_new}", lambda: app.state().get("version") == v_new)
        app.call("POST", "/update/install")
        refused = app.until("a tampered download is refused", lambda: app.state()["state"] == "error" and app.state())
        print("      ", refused["message"])
        check(app.call("GET", "/status")["version"] == v_old, f"and {v_old} keeps running")

        offer(new)
        app.until("it checks again", lambda: app.call("POST", "/update/check")["status"]["state"] == "available")
        app.call("POST", "/update/install")
        app.until(f"it restarts as {v_new}", lambda: app.call("GET", "/status")["version"] == v_new, 120)
        check(app.call("GET", "/instructions")["instructions"].strip() == "keep me", "the profile is still there")
        check(app.call("GET", "/update")["channel"] == "dev", "with its settings")
        if cli:
            check(agent.poll() is None, "the agent's session went on")
            check(v_new in run(cli, "--version").stdout, "the CLI was updated, too")
            agent.kill()
            agent.wait()

        offer(old)
        app.until(f"Stable offers {v_old} back", lambda: app.call("PUT", "/update", {"channel": "stable", "auto": False})["status"]["state"] == "available")
        app.call("POST", "/update/install")
        app.until(f"it restarts as {v_old}", lambda: app.call("GET", "/status")["version"] == v_old, 120)
        check(app.call("GET", "/instructions")["instructions"].strip() == "keep me", "the profile is still there")

        # A version that can't open the mailbox must still be able to update itself.
        stop_app()
        app.until("it closes", lambda: not (home / "serve.json").exists())
        time.sleep(1)
        c = sqlite3.connect(home / "zack.db")
        c.executescript("PRAGMA user_version = 1; ALTER TABLE drafts RENAME TO drafts_kept; CREATE VIEW drafts AS SELECT 1 AS id;")
        c.close()
        offer(new)
        served.clear()
        app.until("Development is chosen", lambda: use_dev(home))
        started = subprocess.Popen([str(c) for c in [*cmd, "--home", home]], env=env)
        app.until("it can't start, and says why", lambda: "left unchanged" in (home / "zack-app.log").read_text(errors="replace"))
        app.until("and looks for an update anyway", lambda: served and "latest.json" in served[-1])
        c = sqlite3.connect(home / "zack.db")
        c.executescript("DROP VIEW drafts; ALTER TABLE drafts_kept RENAME TO drafts;")  # what the update would fix
        c.close()
        (home / "press-update").touch()
        app.until(f"it comes back as {v_new}, working", lambda: app.call("GET", "/status")["version"] == v_new, 120)
        names = [Path(x).name for x in processes(folder)]
        check(not WINDOWS or names.count("zack-app.exe") == 1, f"one app is running {names}")
    finally:
        if agent and agent.poll() is None:
            agent.kill()
        stop_app()
        time.sleep(4)
        left = processes(tmp)
        if WINDOWS and (folder / "uninstall.exe").exists():
            run(folder / "uninstall.exe", "/S")
            time.sleep(5)
        gone = not folder.exists() or not WINDOWS
        rest = [] if gone else [f.name for f in folder.glob("*")]
        shutil.rmtree(tmp, ignore_errors=True)
    check(not left, f"closing the window ends every process {left or ''}")
    check(gone, f"uninstalling removes it all {rest}")


if __name__ == "__main__":
    main()
