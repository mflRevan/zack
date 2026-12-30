"""Install a built desktop app, see it start, and see that nothing is left when it is gone.

    python scripts/smoke_app.py --target x86_64-pc-windows-msvc --version 0.1.0

Runs on an empty profile in a temporary folder, never on yours. On Windows the installer is run
silently into that folder and uninstalled again.
"""

import argparse
import os
import shutil
import sqlite3
import subprocess
import sys
import tarfile
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run(*cmd, timeout=150, **kw):
    print("+", *map(str, cmd), flush=True)
    r = subprocess.run([str(c) for c in cmd], text=True, capture_output=True, timeout=timeout, **kw)
    print((r.stdout + r.stderr).strip()[-3000:], flush=True)
    return r


def check(ok, what):
    print(("ok    " if ok else "FAIL  ") + what, flush=True)
    if not ok:
        sys.exit(1)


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
        out = subprocess.check_output(
            ["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_Process | % { $_.ExecutablePath }"], text=True
        )
    else:
        out = subprocess.check_output(["ps", "-axo", "args="], text=True)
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
    time.sleep(2)
    left = processes(tmp)
    check(not left, f"no process is left behind {left or ''}")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--target", required=True)
    p.add_argument("--version", required=True)
    p.add_argument("--debug", action="store_true")
    a = p.parse_args()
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
            for _ in range(60):
                if not folder.exists():
                    break
                time.sleep(0.5)
            check(not folder.exists(), f"uninstalling removes it all {list(folder.glob('*')) if folder.exists() else ''}")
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
