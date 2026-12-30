"""The whole life of an installed zack, the way a person has it: the default folders and the
default profile, starting from the last public release.

    python scripts/lifecycle_check.py --new builds/98.0.0 --version 98.0.0

ONLY for throwaway machines (CI): it installs, fills and removes the real default profile. It
refuses to run where zack is or was used.

Steps: download and use the last release; install the new build over it and find everything as it
was; a second start; the `zack` command; starting at login and handing over; a mailbox that can't be
opened; uninstalling, which keeps the mail; installing again.
"""

import argparse
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.request
from pathlib import Path

from smoke_app import check, run

WINDOWS, MAC = os.name == "nt", sys.platform == "darwin"
HOME = Path.home()
LATEST = "https://github.com/mflRevan/zack/releases/latest/download/latest.json"
KEY = "windows-x86_64" if WINDOWS else "darwin-aarch64" if MAC else "linux-x86_64"
WORK = Path(os.environ.get("RUNNER_TEMP", "/tmp")) / "zack-lifecycle"

if WINDOWS:
    LOCAL = Path(os.environ["LOCALAPPDATA"])
    FOLDER, DATA, CONFIG = LOCAL / "zack", LOCAL / "zack/data", Path(os.environ["APPDATA"]) / "zack/config"
    APP, CLI = [FOLDER / "zack-app.exe"], [FOLDER / "zack.exe"]
elif MAC:
    FOLDER, DATA = HOME / "Applications/zack.app", HOME / "Library/Application Support/zack"
    CONFIG = DATA
    APP, CLI = [FOLDER / "Contents/MacOS/zack-app"], [FOLDER / "Contents/MacOS/zack"]
else:
    FOLDER = HOME / "Applications/zack.AppImage"
    DATA, CONFIG = HOME / ".local/share/zack", HOME / ".config/zack"
    APP, CLI = [FOLDER], [FOLDER, "--cli"]
COMMAND = FOLDER / "bin/zack.exe" if WINDOWS else HOME / ".local/bin/zack"


def powershell(script):
    r = subprocess.run(["powershell", "-NoProfile", "-Command", script], text=True, capture_output=True)
    return r.stdout.strip()


def user_path():
    return powershell("(Get-Item HKCU:\\Environment).GetValue('Path', '', 'DoNotExpandEnvironmentNames')")


def login_item():
    if WINDOWS:
        return powershell("(Get-ItemProperty HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run).zack")
    f = HOME / ("Library/LaunchAgents/sh.zack.serve.plist" if MAC else ".config/systemd/user/zack.service")
    return f.read_text() if f.exists() else ""


def running():
    """zack programs running now, by name (`zack-app`, `zack`)."""
    if WINDOWS:
        out = powershell("Get-Process zack,zack-app -EA SilentlyContinue | % { $_.ProcessName }")
        return sorted(out.split())
    out = subprocess.check_output(["ps", "-axo", "comm="], text=True)
    names = [Path(l.strip()).name for l in out.splitlines()]
    return sorted(n for n in names if n in ("zack", "zack-app"))


def install(f):
    """What a person does with the downloaded file."""
    if WINDOWS:
        check(run(f, "/S").returncode == 0, f"{f.name} installs")
    elif MAC:
        shutil.rmtree(FOLDER, ignore_errors=True)
        FOLDER.parent.mkdir(exist_ok=True)
        with tarfile.open(f) as t:
            t.extractall(FOLDER.parent, filter="tar")
    else:
        FOLDER.parent.mkdir(exist_ok=True)
        shutil.copy2(f, FOLDER)
        FOLDER.chmod(0o755)


def cli(*args, stdin=None, command=None):
    cmd = [str(c) for c in [*(command or CLI), *args]]
    r = subprocess.run(cmd, text=True, encoding="utf-8", capture_output=True, input=stdin, timeout=120)
    if r.returncode:
        print("$", *cmd, "\n", (r.stdout + r.stderr)[-800:])
    return r


def call(method, path, body=None):
    port = json.loads((CONFIG / "serve.json").read_text())["port"]
    data = None if method == "GET" else json.dumps(body or {}).encode()
    headers = {"x-zack": "check", "content-type": "application/json"}
    req = urllib.request.Request(f"http://127.0.0.1:{port}/api{path}", data, headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            return json.load(r)
    except urllib.error.HTTPError as e:
        print(method, path, e.code, e.read()[:600])
        raise


def until(what, ok, seconds=60):
    end, last = time.time() + seconds, None
    while time.time() < end:
        try:
            last = ok()
            if last:
                check(True, what)
                return last
        except (OSError, ValueError, KeyError):
            pass
        time.sleep(0.3)
    log = DATA / "zack-app.log"
    print("running:", running(), "\nlog:", log.read_text(errors="replace")[-1500:] if log.exists() else "none")
    check(False, f"{what} (last: {last})")


def start(version):
    p = subprocess.Popen([str(a) for a in APP])
    until(f"zack {version} is up", lambda: call("GET", "/status")["version"] == version and "zack-app" in running())
    return p


def quit_app(p):
    if WINDOWS:
        powershell("Get-Process zack-app | % { [void]$_.CloseMainWindow() }")
    else:
        subprocess.run(["pkill", "-TERM", "-x", "zack-app"])
    until("closing it ends the app", lambda: "zack-app" not in running(), 30)
    p.wait(30)


def mailbox():
    """What must survive everything."""
    c = sqlite3.connect(DATA / "zack.db")
    try:
        count = lambda t: c.execute(f"SELECT count(*) FROM {t}").fetchone()[0]
        return {t: count(t) for t in ("messages", "folders", "thread_tags", "drafts")}
    finally:
        c.close()


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--new", required=True, help="folder with the new build's update file")
    p.add_argument("--version", required=True)
    a = p.parse_args()
    used = [str(d) for d in (FOLDER, DATA, CONFIG) if d.exists()]
    if os.environ.get("CI") != "true" or used:
        sys.exit(f"only for throwaway machines: this uses the real profile. {used or 'CI is not set'}")
    if not WINDOWS and not MAC and not os.environ.get("DISPLAY"):
        sys.exit(subprocess.call(["xvfb-run", "-a", "dbus-run-session", "--", sys.executable, *sys.argv]))
    WORK.mkdir(parents=True, exist_ok=True)
    new = next(f for f in Path(a.new).iterdir() if f.suffix != ".sig")

    print("== the last release, as a new user", flush=True)
    with urllib.request.urlopen(LATEST, timeout=60) as r:
        latest = json.load(r)
    url = latest["platforms"][KEY]["url"]
    old = WORK / url.rsplit("/", 1)[1]
    urllib.request.urlretrieve(url, old)
    install(old)
    app = start(latest["version"])
    quit_app(app)
    # Its own command line fills the profile with simulated accounts and mail.
    if WINDOWS or MAC:
        old_cli = CLI
    else:
        run(old, "--appimage-extract", cwd=WORK) if old.chmod(0o755) is None else None
        old_cli = [WORK / "squashfs-root/usr/bin/zack"]
    check(cli("dev", "seed", "-n", "250", command=old_cli).returncode == 0, "it has mail")
    ids = cli("list", "-n", "3", "--format", "ids", command=old_cli).stdout.split()
    check(cli("tag", *ids, "--add", "mine", command=old_cli).returncode == 0, "tags")
    check(cli("draft", "new", "-a", "work", "-t", "a@b.example", "-s", "Unsent", command=old_cli).returncode == 0, "a draft")
    app = start(latest["version"])
    call("PUT", "/instructions", {"instructions": "keep me"})
    quit_app(app)
    before = mailbox()
    print("  ", before)

    print("== installing the new version over it", flush=True)
    path_before = user_path() if WINDOWS else ""
    install(new)
    app = start(a.version)
    check(call("GET", "/instructions")["instructions"].strip() == "keep me", "instructions are still there")
    check(len(call("GET", "/accounts")["accounts"]) == 3, "accounts, too")
    subjects = [d["subject"] for d in call("GET", "/drafts")["drafts"]]
    check(subjects == ["Unsent"] and mailbox() == before, f"mail, tags and drafts, too {mailbox()}")

    print("== opening it twice", flush=True)
    again = subprocess.run([str(x) for x in APP], timeout=60)
    check(again.returncode == 0 and running().count("zack-app") == 1, f"there is still one {running()}")

    print("== the zack command", flush=True)
    check(call("GET", "/command")["installed"] is False, "it is off to begin with")
    c = call("POST", "/command")
    check(c["installed"], f"turned on in Settings {c}")
    if WINDOWS:
        search = powershell("[Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User')")
        found = shutil.which("zack", path=search)
        check(found and Path(found) == COMMAND, f"a new terminal finds it: {found}")
    r = cli("--version", command=[COMMAND])
    check(a.version in r.stdout, f"it is this version: {r.stdout.strip()}")
    r = cli("count", "--format", "json", command=[COMMAND])
    check(r.returncode == 0 and json.loads(r.stdout)["messages"] > 0, "agents reach the mail with it")

    print("== starting at login", flush=True)
    systemd = WINDOWS or MAC or subprocess.run(["systemctl", "--user", "show-environment"], capture_output=True).returncode == 0
    if systemd:
        check(call("POST", "/service")["installed"], "turned on")
        item = login_item()
        check("zack-app" not in item, f"it starts the server, not a window: {item[-300:]}")
        quit_app(app)
        until("closed, zack goes on in the background", lambda: call("GET", "/status")["version"] == a.version)
        check(running() == ["zack"], f"without a window {running()}")
        app = start(a.version)
        until("the app takes over", lambda: running() == ["zack-app"], 20)
        check(call("DELETE", "/service")["installed"] is False, "turned off")
        check(not login_item(), "nothing is left in the system")
    else:
        print("skip  no systemd user session here")
    quit_app(app)
    time.sleep(2)
    check(not running(), f"closed, nothing is running {running()}")
    check(not (CONFIG / "serve.json").exists(), "and nothing says it is")

    print("== a mailbox this version can't open", flush=True)
    keep = WORK / "zack.db"
    shutil.copy2(DATA / "zack.db", keep)
    c = sqlite3.connect(DATA / "zack.db")
    c.executescript("PRAGMA user_version = 1; DROP TABLE drafts; CREATE VIEW drafts AS SELECT 1 AS id;")
    c.close()
    p2 = subprocess.Popen([str(x) for x in APP])
    log = DATA / "zack-app.log"
    until("it says so", lambda: "left unchanged" in log.read_text(errors="replace"))
    time.sleep(4)
    check(p2.poll() is None, "in a window that stays")
    quit_app(p2)
    shutil.copy2(keep, DATA / "zack.db")

    print("== uninstalling", flush=True)
    if WINDOWS:
        run(FOLDER / "uninstall.exe", "/S")
        until("the programs are gone", lambda: {f.name for f in FOLDER.iterdir()} == {"data"}, 40)
        check(user_path() == path_before, "the PATH is as it was")
    else:
        app = start(a.version)
        call("DELETE", "/command")
        quit_app(app)
        shutil.rmtree(FOLDER) if MAC else FOLDER.unlink()
        check(not COMMAND.is_symlink() and not COMMAND.exists(), "the command is gone")
    check(not login_item(), "no login item is left")
    check(mailbox() == before and (CONFIG / "config.toml").exists(), "mail and settings stay")

    print("== and installing it again", flush=True)
    install(new)
    app = start(a.version)
    check(call("GET", "/instructions")["instructions"].strip() == "keep me" and mailbox() == before, "all is back")
    quit_app(app)


if __name__ == "__main__":
    main()
