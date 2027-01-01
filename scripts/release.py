"""The steps of .github/workflows/release.yml that are more than a command.

    release.py plan     --ref refs/tags/v0.2.0 --run 57 --has-key true
    release.py collect  --target x86_64-pc-windows-msvc --version 0.2.0 --out dist
    release.py publish  --channel stable --version 0.2.0 --commit SHA --dist dist
"""

import argparse
import datetime
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "mflRevan/zack"

# Per target: where Tauri leaves things, and the names they get in a release. `update` is what the
# app downloads to update itself (its signature is `<file>.sig`); `install` is what people download.
TARGETS = {
    "x86_64-pc-windows-msvc": {
        "platforms": ["windows-x86_64"],
        "update": ("nsis/*-setup.exe", "zack_{v}_windows_x64-setup.exe"),
        "install": [],
    },
    "x86_64-unknown-linux-gnu": {
        "platforms": ["linux-x86_64"],
        "update": ("appimage/*.AppImage", "zack_{v}_linux_x86_64.AppImage"),
        "install": [],
    },
    "universal-apple-darwin": {
        "platforms": ["darwin-aarch64", "darwin-x86_64"],
        "update": ("macos/*.app.tar.gz", "zack_{v}_macos_universal.app.tar.gz"),
        "install": [("dmg/*.dmg", "zack_{v}_macos_universal.dmg")],
    },
}


def workspace_version():
    # Read by hand: the oldest build machine's Python (3.10) has no TOML parser.
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    section = re.search(r"^\[workspace\.package\]$(.*?)(?=^\[|\Z)", text, re.M | re.S)
    found = section and re.search(r'^version\s*=\s*"([^"]+)"', section[1], re.M)
    return found[1] if found else sys.exit("no version in [workspace.package] of Cargo.toml")


def plan(ref, run, has_key, version=None, pubkey=None):
    """Channel and version of this build, and whether it can be published at all."""
    version = version or workspace_version()
    pub = ROOT / "app/updater.pub"
    pubkey = pubkey if pubkey is not None else (pub.read_text().strip() if pub.exists() else "")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"the workspace version must be plain x.y.z, not {version}")
    ready = has_key and bool(pubkey)
    if ref.startswith("refs/tags/"):
        if ref != f"refs/tags/v{version}":
            sys.exit(f"tag {ref.removeprefix('refs/tags/')} doesn't match the workspace version {version}")
        if not ready:
            sys.exit("no update key: TAURI_SIGNING_PRIVATE_KEY (secret) and app/updater.pub are both needed")
        return {"channel": "stable", "version": version, "ready": "true"}
    # Builds of main come after the current version and before the next one.
    major, minor, patch = map(int, version.split("."))
    if not ready:
        print("::warning::No update key yet, so the dev channel isn't published.", file=sys.stderr)
    return {"channel": "dev", "version": f"{major}.{minor}.{patch + 1}-dev.{run}", "ready": str(ready).lower()}


def one(folder, pattern):
    found = sorted(folder.glob(pattern))
    if len(found) != 1:
        sys.exit(f"expected one {pattern} in {folder}, found {[f.name for f in found]}")
    return found[0]


def collect(target, version, out, bundle=None):
    """Copy a build's files to `out` under their release names, with a part of the manifest."""
    t = TARGETS[target]
    bundle = bundle or ROOT / "target" / target / "release/bundle"
    out.mkdir(parents=True, exist_ok=True)
    pattern, name = t["update"]
    src, name = one(bundle, pattern), name.format(v=version)
    if version not in src.name and "macos" not in pattern:
        sys.exit(f"{src.name} isn't version {version}")
    shutil.copy2(src, out / name)
    for pattern, other in t["install"]:
        shutil.copy2(one(bundle, pattern), out / other.format(v=version))
    signature = Path(f"{src}.sig").read_text(encoding="utf-8").strip()
    part = {p: {"file": name, "signature": signature} for p in t["platforms"]}
    (out / f"{target}.part.json").write_text(json.dumps(part), encoding="utf-8")


def manifest(channel, version, dist, notes, now):
    """latest.json, what the app reads to find an update."""
    tag = f"v{version}" if channel == "stable" else "dev"
    platforms = {}
    for part in sorted(dist.glob("*.part.json")):
        for name, p in json.loads(part.read_text(encoding="utf-8")).items():
            if not (dist / p["file"]).is_file() or not p["signature"]:
                sys.exit(f"{part.name}: {p['file']} or its signature is missing")
            url = f"https://github.com/{REPO}/releases/download/{tag}/{p['file']}"
            platforms[name] = {"url": url, "signature": p["signature"]}
    wanted = {p for t in TARGETS.values() for p in t["platforms"]}
    if set(platforms) != wanted:
        sys.exit(f"builds are missing for {sorted(wanted - set(platforms))}")
    return {"version": version, "notes": notes, "pub_date": now, "platforms": platforms}


def outdated(assets, keep):
    """Files of older dev builds to delete: all but this build's and the one before, which an app
    that read the old manifest may still be downloading."""
    versions = {}
    for a in assets:
        m = re.search(r"_(\d+\.\d+\.\d+-dev\.\d+)_", a)
        if m:
            versions.setdefault(m[1], []).append(a)
    order = sorted((v for v in versions if v != keep), key=lambda v: [int(n) for n in re.findall(r"\d+", v)])
    return sorted(a for v in order[:-1] for a in versions[v])


def gh(*args, check=True):
    print("+ gh", *args, flush=True)
    return subprocess.run(["gh", *args, "-R", REPO], check=check, text=True, capture_output=not check)


def publish(channel, version, commit, dist):
    now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    subject = subprocess.check_output(["git", "log", "-1", "--format=%s", commit], text=True, cwd=ROOT).strip()
    notes = subject if channel == "dev" else f"What's new: https://github.com/{REPO}/releases/tag/v{version}"
    latest = dist / "latest.json"
    latest.write_text(json.dumps(manifest(channel, version, dist, notes, now), indent=2), encoding="utf-8")
    files = [str(f) for f in sorted(dist.iterdir()) if not f.name.endswith(".part.json") and f != latest]
    strangers = [f.name for f in map(Path, files) if not f.name.startswith(f"zack_{version}_")]
    if strangers:
        sys.exit(f"not part of {version}: {', '.join(strangers)}")

    if channel == "stable":
        # A draft until everything is up: `releases/latest` changes in one step.
        tag = f"v{version}"
        if gh("release", "view", tag, check=False).returncode == 0:
            sys.exit(f"{tag} is published already; releases never change. Raise the version instead.")
        gh("release", "create", tag, "--draft", "--verify-tag", "--title", f"zack {version}", "--generate-notes")
        gh("release", "upload", tag, *files, str(latest))
        gh("release", "edit", tag, "--draft=false", "--latest")
        return
    about = f"The latest state of `main` ({commit[:7]}: {subject}). For the app's Development channel; less tested than a release."
    if gh("release", "view", "dev", check=False).returncode != 0:
        gh("release", "create", "dev", "--prerelease", "--target", commit, "--title", "Development build", "--notes", about)
    # New files first, then the manifest that points at them, then the leftovers.
    gh("release", "upload", "dev", "--clobber", *files)
    gh("release", "upload", "dev", "--clobber", str(latest))
    tag_dev(commit)
    gh("release", "edit", "dev", "--prerelease", "--title", f"Development build {version}", "--notes", about)
    listed = gh("release", "view", "dev", "--json", "assets", check=False)
    names = [a["name"] for a in json.loads(listed.stdout)["assets"]]
    for name in outdated(names, version):
        gh("release", "delete-asset", "dev", name, "--yes")


def tag_dev(commit):
    """Point the `dev` tag at the commit the files were built from."""
    subprocess.run(
        ["gh", "api", "-X", "PATCH", f"repos/{REPO}/git/refs/tags/dev", "-f", f"sha={commit}", "-F", "force=true"],
        check=True,
        stdout=subprocess.DEVNULL,
    )


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("plan")
    c.add_argument("--ref", required=True)
    c.add_argument("--run", type=int, required=True)
    c.add_argument("--has-key", choices=["true", "false"], required=True)
    c = sub.add_parser("collect")
    c.add_argument("--target", choices=TARGETS, required=True)
    c.add_argument("--version", required=True)
    c.add_argument("--out", type=Path, required=True)
    c = sub.add_parser("publish")
    c.add_argument("--channel", choices=["stable", "dev"], required=True)
    c.add_argument("--version", required=True)
    c.add_argument("--commit", required=True)
    c.add_argument("--dist", type=Path, required=True)
    a = p.parse_args()
    if a.cmd == "plan":
        for k, v in plan(a.ref, a.run, a.has_key == "true").items():
            print(f"{k}={v}")
    elif a.cmd == "collect":
        collect(a.target, a.version, a.out)
    else:
        publish(a.channel, a.version, a.commit, a.dist)


if __name__ == "__main__":
    main()
