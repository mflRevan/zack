"""Install a built desktop app, see it start, and see that nothing is left when it is gone.

    python scripts/smoke_app.py --target x86_64-pc-windows-msvc --version 0.1.0

Runs on an empty profile in a temporary folder, never on yours. On Windows the installer is run
silently into that folder and uninstalled again.
"""

import argparse
import faulthandler
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def no_longer_than(seconds):
    """These checks take under a minute. One that hangs says where, and ends."""
    faulthandler.dump_traceback_later(seconds, exit=True)


def output(cmd, timeout=60, **kw):
    """Run a command and give back its code and what it printed. Into files, not pipes: a program it
    leaves running would hold a pipe open, and we would wait for that one, time limit or not."""
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        r = subprocess.run([str(c) for c in cmd], stdout=out, stderr=err, timeout=timeout, **kw)
        texts = []
        for f in (out, err):
            f.seek(0)
            texts.append(f.read().decode("utf-8", errors="replace").replace("\r\n", "\n"))
    return subprocess.CompletedProcess(r.args, r.returncode, *texts)


def run(*cmd, timeout=150, **kw):
    print("+", *map(str, cmd), flush=True)
    r = output(cmd, timeout, **kw)
    print((r.stdout + r.stderr).strip()[-3000:], flush=True)
    return r


def check(ok, what):
    print(("ok    " if ok else "FAIL  ") + what, flush=True)
    if not ok:
        sys.exit(1)


def settles(ok, seconds=15):
    """Wait for something that is about to be true, instead of sleeping and hoping."""
    end = time.time() + seconds
    while time.time() < end:
        if ok():
            return True
        time.sleep(0.2)
    return bool(ok())


def eventually(what, ok, seconds=15):
    check(settles(ok, seconds), what)


def api(serve, method, path, body=None, patience=20):
    """Ask the zack that `serve` (its serve.json) names. While one zack hands over to another there
    is a moment without the file or behind it nobody: nothing was sent then, so ask again."""
    data = None if method == "GET" else json.dumps(body or {}).encode()
    headers = {"x-zack": "check", "content-type": "application/json"}
    end = time.time() + patience
    while True:
        try:
            port = json.loads(serve.read_text())["port"]
            req = urllib.request.Request(f"http://127.0.0.1:{port}/api{path}", data, headers, method=method)
            with urllib.request.urlopen(req, timeout=60) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            print(method, path, e.code, e.read()[:600])
            raise
        except (FileNotFoundError, json.JSONDecodeError, urllib.error.URLError) as e:
            refused = not isinstance(e, urllib.error.URLError) or isinstance(e.reason, ConnectionRefusedError)
            if not refused or time.time() > end:
                raise
            time.sleep(0.2)


def broken_mailbox(db):
    """Put a database in its place that no version can use (`drafts` isn't a table)."""
    for ext in ("-wal", "-shm"):
        Path(f"{db}{ext}").unlink(missing_ok=True)
    db.rename(f"{db}.kept")
    c = sqlite3.connect(db)
    c.executescript("CREATE VIEW drafts AS SELECT 1 AS id;")
    c.close()


def restore_mailbox(db):
    for ext in ("", "-wal", "-shm"):
        Path(f"{db}{ext}").unlink(missing_ok=True)
    Path(f"{db}.kept").rename(db)


def not_over_a_real_install():
    """Windows knows one zack per user: a test install would take the place of the real one, and
    uninstalling it would remove the real one's shortcut. Only on throwaway machines; asking the
    registry isn't enough, some programs (and what they start) see their own copy of it."""
    if os.name == "nt" and os.environ.get("CI") != "true":
        sys.exit("this installs zack for the current user; it only runs on throwaway machines (CI=true)")


def processes(folder):
    """Command lines of processes started from `folder`."""
    if os.name == "nt":
        out = output(["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_Process | % { $_.ExecutablePath }"]).stdout
    else:
        out = output(["ps", "-axo", "args="]).stdout
        out = "\n".join(l for l in out.splitlines() if "smoke_app.py" not in l)
    return [l for l in out.splitlines() if str(folder).lower() in l.lower()]


def app_starts(tmp, app, cli, version, wrap=(), env=None):
    home = tmp / "profile"
    started = time.time()
    r = run(*wrap, app, "--home", home, "--smoke-test", env=env)
    log = home / "zack-app.log"
    if r.returncode and log.exists():
        print(log.read_text(encoding="utf-8", errors="replace")[-3000:])
    check(r.returncode == 0, f"the app shows its UI and quits ({time.time() - started:.1f} s)")
    check((home / "zack.db").exists(), "it opened its database")
    check(not (home / "serve.json").exists(), "its server signed off")
    if cli:
        out = run(cli, "--version").stdout
        check(version in out, f"the bundled CLI is version {version}")
    eventually("no process is left behind", lambda: not processes(tmp))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--target", required=True)
    p.add_argument("--version", required=True)
    p.add_argument("--debug", action="store_true")
    a = p.parse_args()
    no_longer_than(240)
    not_over_a_real_install()
    bundle = ROOT / "target" / a.target / ("debug" if a.debug else "release") / "bundle"
    tmp = Path(tempfile.mkdtemp(prefix="zack-smoke-")).resolve()
    # Whatever is started here, installers included, must never see the real profile.
    os.environ["ZACK_HOME"] = str(tmp / "profile")
    try:
        if "windows" in a.target:
            setup = next(bundle.glob(f"nsis/*{a.version}*-setup.exe"))
            folder = tmp / "app"
            check(run(setup, "/S", f"/D={folder}").returncode == 0, "the installer runs")
            app_starts(tmp, folder / "zack-app.exe", folder / "zack.exe", a.version)
            run(folder / "uninstall.exe", "/S")  # hands over to a copy of itself and returns
            eventually("uninstalling removes it all", lambda: not folder.exists(), 30)
        elif "linux" in a.target:
            image = tmp / "zack.AppImage"
            shutil.copy2(next(bundle.glob(f"appimage/*{a.version}*.AppImage")), image)
            image.chmod(0o755)
            env = {**os.environ, "APPIMAGE_EXTRACT_AND_RUN": "1", "TMPDIR": str(tmp)}
            run(image, "--appimage-extract", cwd=tmp, env=env)
            cli = tmp / "squashfs-root/usr/bin/zack"
            app_starts(tmp, image, cli, a.version, wrap=("xvfb-run", "-a", "dbus-run-session", "--"), env=env)
        else:
            with tarfile.open(next(bundle.glob("macos/*.app.tar.gz"))) as t:
                t.extractall(tmp, filter="tar")
            app = next(tmp.glob("*.app"))
            check(run("codesign", "--verify", "--deep", "--strict", app).returncode == 0, "its signature is intact")
            app_starts(tmp, app / "Contents/MacOS/zack-app", app / "Contents/MacOS/zack", a.version)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
