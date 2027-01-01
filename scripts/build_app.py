"""Build the desktop app's installers: web UI, the bundled `zack` CLI, then the app.

    python scripts/build_app.py                      # this machine, version from Cargo.toml
    python scripts/build_app.py --version 0.1.1-dev.7 --target universal-apple-darwin

Update files are signed with TAURI_SIGNING_PRIVATE_KEY (and .._PASSWORD); without it the
installers are built but no update files. The app only updates itself when it was built with the
matching public key (app/updater.pub or ZACK_UPDATE_PUBKEY).
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Installed with the web packages, so its version and contents are in the lock file.
TAURI_CLI = ROOT / "web/node_modules/@tauri-apps/cli/tauri.js"


def run(*cmd, **kw):
    print("+", " ".join(map(str, cmd)), flush=True)
    exe = shutil.which(cmd[0]) or cmd[0]
    subprocess.run([exe, *map(str, cmd[1:])], check=True, **kw)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--version", help="version of this build (default: the workspace's)")
    p.add_argument("--target", help="Rust target (default: this machine's)")
    p.add_argument("--bundles", help="bundle kinds, e.g. nsis or appimage (default: all for this system)")
    p.add_argument("--debug", action="store_true", help="debug build (checks of the update flow use this)")
    p.add_argument("--out", type=Path, help="copy the update file and its signature to OUT/<version>/")
    p.add_argument("--skip-web", action="store_true", help="use the web/dist that is there")
    a = p.parse_args()

    host = next(l.split()[1] for l in subprocess.check_output(["rustc", "-vV"], text=True).splitlines() if l.startswith("host:"))
    target = a.target or host
    env = dict(os.environ)
    if a.version:
        env["ZACK_VERSION"] = a.version

    if not a.skip_web:
        run("pnpm", "--dir", ROOT / "web", "build")
    if not (ROOT / "web/dist/index.html").exists():
        sys.exit("web/dist is missing: the app would have no UI")

    # The CLI goes into the bundle as `zack` (Tauri wants the target in the file name).
    exe = ".exe" if "windows" in target else ""
    out = ROOT / "app/binaries"
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir()
    profile = [] if a.debug else ["--release"]
    parts = ["aarch64-apple-darwin", "x86_64-apple-darwin"] if target == "universal-apple-darwin" else [target]
    built = []
    for t in parts:
        run("cargo", "build", "--locked", "-p", "zack-cli", "--target", t, *profile, cwd=ROOT, env=env)
        src = ROOT / "target" / t / ("debug" if a.debug else "release") / f"zack{exe}"
        built.append(shutil.copy2(src, out / f"zack-{t}{exe}"))
    if len(built) > 1:
        run("lipo", "-create", *built, "-output", out / f"zack-{target}")

    config = json.loads((ROOT / "app/release.conf.json").read_text(encoding="utf-8"))
    config.pop("$schema", None)
    if a.version:
        config["version"] = a.version
    if not env.get("TAURI_SIGNING_PRIVATE_KEY"):
        print("no TAURI_SIGNING_PRIVATE_KEY: building installers without update files")
        config["bundle"]["createUpdaterArtifacts"] = False
    else:
        # Tauri checks that the key pair matches; the app reads the public key from app/build.rs.
        pub = env.get("ZACK_UPDATE_PUBKEY") or (ROOT / "app/updater.pub").read_text(encoding="utf-8")
        config["plugins"] = {"updater": {"pubkey": pub.strip()}}
    cmd = ["node", TAURI_CLI, "build", "--target", target, "--config", json.dumps(config)]
    if a.debug:
        cmd.append("--debug")
    if a.bundles:
        cmd += ["--bundles", a.bundles]
    if env.get("CI"):
        cmd.append("--ci")
    try:
        run(*cmd, "--", "--locked", cwd=ROOT / "app", env=env)
    except subprocess.CalledProcessError:
        # The bundler downloads its tools (NSIS, linuxdeploy) on first use, which can fail. What was
        # compiled stays, so a second try is short, and a real error shows again.
        print("trying once more", flush=True)
        run(*cmd, "--", "--locked", cwd=ROOT / "app", env=env)
    if a.out:
        bundle = ROOT / "target" / target / ("debug" if a.debug else "release") / "bundle"
        kinds = {"windows": ("nsis/*-setup.exe", ".exe"), "apple": ("macos/*.app.tar.gz", ".app.tar.gz")}
        pattern, ext = next((v for k, v in kinds.items() if k in target), ("appimage/*.AppImage", ".AppImage"))
        # The bundler keeps installers of earlier versions around.
        found = [f for f in bundle.glob(pattern) if "apple" in target or not a.version or a.version in f.name]
        dest = a.out / (a.version or "local")
        dest.mkdir(parents=True, exist_ok=True)
        shutil.copy2(found[0], dest / f"zack_{a.version}_{target}{ext}")
        if Path(f"{found[0]}.sig").exists():
            shutil.copy2(f"{found[0]}.sig", dest / f"zack_{a.version}_{target}{ext}.sig")


if __name__ == "__main__":
    main()
