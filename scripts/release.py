"""The steps of .github/workflows/release.yml that are more than a command.

    release.py plan     --ref refs/tags/v0.2.0 --run 57 --has-key true
    release.py collect  --target x86_64-pc-windows-msvc --version 0.2.0 --out dist
    release.py publish  --channel stable --version 0.2.0 --commit SHA --dist dist
    release.py check    --channel stable [--version 0.2.0]

`check` downloads what is public and verifies it; anyone can run it. To prepare a release:

    release.py bump 0.2.0      # version, lock file, and the changelog's heading
"""

import argparse
import base64
import datetime
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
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


# What the release page tells people to download.
INSTALL = [
    ("Windows", "zack_{v}_windows_x64-setup.exe", ""),
    ("macOS (Intel and Apple silicon)", "zack_{v}_macos_universal.dmg", ""),
    ("Linux", "zack_{v}_linux_x86_64.AppImage", " (make it executable, then run it)"),
]


def files_of(version):
    """Exactly the files a release holds, besides latest.json."""
    names = [t["update"][1] for t in TARGETS.values()] + [n for t in TARGETS.values() for _, n in t["install"]]
    return sorted(n.format(v=version) for n in names)


def changes(version):
    """A version's section of CHANGELOG.md (or "Unreleased")."""
    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    found = re.search(rf"^## {re.escape(version)}(?: \([^)\n]*\))?\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    return found[1].strip() if found else ""


def release_notes(version):
    table = "\n".join(f"| {system} | `{name.format(v=version)}`{hint} |" for system, name, hint in INSTALL)
    return f"""{changes(version)}

## Install

| System | File |
| --- | --- |
{table}

Installed already? Settings, About, "Update now".

Not signed with a Windows or Apple certificate yet: "More info", "Run anyway" on Windows; System Settings, Privacy & Security, "Open Anyway" on macOS.
"""


def workspace_version():
    # Read by hand: the oldest build machine's Python (3.10) has no TOML parser.
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    section = re.search(r"^\[workspace\.package\]$(.*?)(?=^\[|\Z)", text, re.M | re.S)
    found = section and re.search(r'^version\s*=\s*"([^"]+)"', section[1], re.M)
    return found[1] if found else sys.exit("no version in [workspace.package] of Cargo.toml")


def checked(commit):
    """Whether every check of this commit passed already, on main or in a rehearsal (the same checks).
    Anything unclear is a no."""
    api = lambda path: subprocess.run(["gh", "api", f"repos/{REPO}/actions/{path}"], capture_output=True, text=True)
    runs = api(f"workflows/release.yml/runs?head_sha={commit}&event=push")
    for run in json.loads(runs.stdout)["workflow_runs"] if runs.returncode == 0 else []:
        jobs = api(f"runs/{run['id']}/jobs?per_page=100")
        if jobs.returncode == 0 and all_passed(json.loads(jobs.stdout)["jobs"]):
            return True
    return False


def all_passed(jobs):
    results = [j["conclusion"] for j in jobs if j["name"].startswith("checks / ")]
    return bool(results) and all(r == "success" for r in results)


def releasable(tag):
    """Stop a release that would go wrong at the end, or confuse people, before anything is built."""
    version = tag.removeprefix("v")
    if not changes(version):
        sys.exit(f"CHANGELOG.md has no section for {version}: `release.py bump {version}` makes it")
    on_main = subprocess.run(["git", "merge-base", "--is-ancestor", "HEAD", "origin/main"], cwd=ROOT)
    if on_main.returncode:
        sys.exit(f"{tag} isn't on main")
    if public_release(tag):
        sys.exit(f"{tag} is published already; releases never change. Raise the version instead.")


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
    if ref.startswith("refs/heads/try/"):
        return {"channel": "trial", "version": f"{major}.{minor}.{patch + 1}-dev.{run}", "ready": "true"}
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


def dev_version(name):
    m = re.search(r"_(\d+)\.(\d+)\.(\d+)-dev\.(\d+)_", name)
    return tuple(map(int, m.groups())) if m else None


def outdated(assets, keep):
    """What doesn't belong in the dev release (anymore): everything but the manifest, this build's
    files and those of the build before, which an app that read the old manifest may be loading."""
    this = dev_version(f"_{keep}_")
    before = max((v for v in map(dev_version, assets) if v and v < this), default=None)
    return sorted(a for a in assets if a != "latest.json" and dev_version(a) not in (this, before))


def gh(*args, check=True):
    # Not to stdout: what `plan` prints there becomes the workflow's outputs.
    print("+ gh", *args, file=sys.stderr, flush=True)
    return subprocess.run(["gh", *args, "-R", REPO], check=check, text=True, capture_output=not check)


def view(tag):
    """A release as GitHub has it, or None."""
    r = gh("release", "view", tag, "--json", "isDraft,assets", check=False)
    return json.loads(r.stdout) if r.returncode == 0 else None


def public_release(tag):
    r = view(tag)
    return bool(r) and not r["isDraft"]


def upload(tag, files):
    """Upload, as often as it takes: replacing what an interrupted upload left is harmless."""
    for attempt in range(1, 4):
        if gh("release", "upload", tag, "--clobber", *map(str, files), check=False).returncode == 0:
            return
        print(f"upload failed (attempt {attempt})", flush=True)
        time.sleep(attempt * 10)
    sys.exit(f"couldn't upload to {tag}")


def uploaded(tag, files):
    """Every file arrived whole. The sizes are GitHub's own count."""
    there = {a["name"]: a["size"] for a in view(tag)["assets"]}
    wrong = [f.name for f in files if there.get(f.name) != f.stat().st_size]
    if wrong:
        sys.exit(f"not uploaded properly: {', '.join(wrong)}")
    return set(there)


def publish(channel, version, commit, dist):
    now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    subject = subprocess.check_output(["git", "log", "-1", "--format=%s", commit], text=True, cwd=ROOT).strip()
    notes = subject if channel == "dev" else f"What's new: https://github.com/{REPO}/releases/tag/v{version}"
    content = manifest(channel, version, dist, notes, now)
    files = [f for f in sorted(dist.iterdir()) if not f.name.endswith(".part.json") and f.name != "latest.json"]
    if [f.name for f in files] != files_of(version):
        sys.exit(f"expected {files_of(version)}, got {[f.name for f in files]}")
    if channel == "trial":
        print(f"{version} would be published now, with {', '.join(f.name for f in files)}")
        return
    for p in content["platforms"].values():
        name = p["url"].rsplit("/", 1)[1]
        if not signed((dist / name).read_bytes(), p["signature"]):
            sys.exit(f"{name} isn't signed with the key in app/updater.pub: no installed app would accept it")
    latest = dist / "latest.json"
    latest.write_text(json.dumps(content, indent=2), encoding="utf-8")

    if channel == "stable":
        # A draft until everything is up and checked: `releases/latest` changes in one step.
        tag = f"v{version}"
        there = view(tag)
        if there and not there["isDraft"]:
            sys.exit(f"{tag} is published already; releases never change. Raise the version instead.")
        if there:
            gh("release", "delete", tag, "--yes")  # what an interrupted attempt left; the tag stays
        gh("release", "create", tag, "--draft", "--verify-tag", "--title", f"zack {version}", "--notes", release_notes(version))
        upload(tag, [*files, latest])
        uploaded(tag, [*files, latest])
        gh("release", "edit", tag, "--draft=false", "--latest")
        return
    there = view("dev")
    newest = max((v for v in (dev_version(a["name"]) for a in (there or {"assets": []})["assets"]) if v), default=None)
    if newest and newest > dev_version(f"_{version}_"):
        print(f"::notice::a newer build is out already, {version} isn't published")
        return
    about = f"The latest state of `main` ({commit[:7]}: {subject}). For the app's Development channel; less tested than a release."
    if changes("Unreleased"):
        about += f"\n\n## Since the last release\n\n{changes('Unreleased')}"
    if not there:
        gh("release", "create", "dev", "--prerelease", "--target", commit, "--title", "Development build", "--notes", about)
    # New files first, then the manifest that points at them, then the leftovers.
    upload("dev", files)
    uploaded("dev", files)
    upload("dev", [latest])
    tag_dev(commit)
    gh("release", "edit", "dev", "--prerelease", "--title", f"Development build {version}", "--notes", about)
    for name in outdated(uploaded("dev", [*files, latest]), version):
        # The build is out. What GitHub won't delete now goes with the next one.
        if gh("release", "delete-asset", "dev", name, "--yes", check=False).returncode:
            print(f"::notice::{name} stays until the next build", file=sys.stderr)


def tag_dev(commit):
    """Point the `dev` tag at the commit the files were built from."""
    subprocess.run(
        ["gh", "api", "-X", "PATCH", f"repos/{REPO}/git/refs/tags/dev", "-f", f"sha={commit}", "-F", "force=true"],
        check=True,
        stdout=subprocess.DEVNULL,
    )


def signed(data, signature, pubkey=None):
    """Whether `data` carries a valid signature (minisign, as Tauri makes and checks them)."""
    pubkey = pubkey or (ROOT / "app/updater.pub").read_text().strip()
    lines = lambda b64: base64.b64decode(b64).decode().splitlines()
    key = base64.b64decode(lines(pubkey)[1])
    sig_lines = lines(signature)
    sig = base64.b64decode(sig_lines[1])
    if sig[:2] != b"ED" or sig[2:10] != key[2:10]:
        return False  # another kind of signature, or another key's
    comment = sig_lines[2].removeprefix("trusted comment: ").encode()
    return ed25519(key[10:], hashlib.blake2b(data).digest(), sig[10:]) and ed25519(
        key[10:], sig[10:] + comment, base64.b64decode(sig_lines[3])
    )


def ed25519(key, message, signature):
    with tempfile.TemporaryDirectory() as d:
        names = {"key": bytes.fromhex("302a300506032b6570032100") + key, "message": message, "signature": signature}
        for name, content in names.items():
            (Path(d) / name).write_bytes(content)
        cmd = "openssl pkeyutl -verify -pubin -keyform DER -inkey key -rawin -in message -sigfile signature"
        return subprocess.run(cmd.split(), cwd=d, capture_output=True).returncode == 0


def fetch(url, limit=120):
    """Download, with a limit on the whole of it: a connection that trickles starts over."""
    for attempt in range(1, 6):
        try:
            end, data = time.time() + limit, bytearray()
            with urllib.request.urlopen(url, timeout=20) as r:
                while chunk := r.read1(1 << 20):
                    data += chunk
                    if time.time() > end:
                        raise TimeoutError(f"only {len(data)} bytes in {limit} s")
                if r.length:
                    raise ConnectionError(f"{r.length} bytes are missing")
            return bytes(data)
        except OSError as e:
            if attempt == 5:
                sys.exit(f"{url}: {e}")
            time.sleep(attempt * 5)


def check(channel, version=None, wait=12):
    """Download a channel the way apps and people do, and verify every file."""
    base = f"https://github.com/{REPO}/releases/" + ("latest/download" if channel == "stable" else "download/dev")
    for attempt in range(wait):
        latest = json.loads(fetch(f"{base}/latest.json"))
        if version in (None, latest["version"]):
            break
        time.sleep(10)  # GitHub's caches
    else:
        sys.exit(f"{channel} says {latest['version']}, not {version}")
    version = latest["version"]
    loaded = {n: fetch(f"{base}/{n}") for n in files_of(version)}
    for platform, p in latest["platforms"].items():
        name = p["url"].rsplit("/", 1)[1]
        data = loaded.get(name) if name in loaded else fetch(p["url"])
        if not signed(data, p["signature"]):
            sys.exit(f"{platform}: the signature of {name} is wrong")
        print(f"ok    {platform}: {name}, {len(data) / 1e6:.0f} MB, signed")
    print(f"ok    {channel} is {version}, with {len(loaded)} files")


def bump(version, today=None):
    """Make the workspace this version, and the changelog's "Unreleased" its section."""
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit("a version is x.y.z")
    if not changes("Unreleased"):
        sys.exit('write what changed under "## Unreleased" in CHANGELOG.md first')
    old = workspace_version()
    if tuple(map(int, version.split("."))) <= tuple(map(int, old.split("."))):
        sys.exit(f"{version} isn't after {old}")
    cargo, log = ROOT / "Cargo.toml", ROOT / "CHANGELOG.md"
    text = cargo.read_text(encoding="utf-8")
    cargo.write_text(text.replace(f'version = "{old}"', f'version = "{version}"', 1), encoding="utf-8", newline="\n")
    day = today or datetime.date.today().isoformat()
    text = log.read_text(encoding="utf-8").replace("## Unreleased\n", f"## Unreleased\n\n## {version} ({day})\n", 1)
    log.write_text(text, encoding="utf-8", newline="\n")
    subprocess.run(["cargo", "update", "--workspace", "--offline"], cwd=ROOT, check=True)
    print(f"{version} is prepared. Commit it, push, and when main is green:\n  git tag v{version} && git push origin v{version}")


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
    c.add_argument("--channel", choices=["stable", "dev", "trial"], required=True)
    c.add_argument("--version", required=True)
    c.add_argument("--commit", required=True)
    c.add_argument("--dist", type=Path, required=True)
    c = sub.add_parser("check")
    c.add_argument("--channel", choices=["stable", "dev"], required=True)
    c.add_argument("--version")
    c = sub.add_parser("bump")
    c.add_argument("version")
    a = p.parse_args()
    if a.cmd == "plan":
        if a.ref.startswith("refs/tags/"):
            releasable(a.ref.removeprefix("refs/tags/"))
        if not a.ref.startswith("refs/heads/try/"):
            commit = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip()
            print(f"checked={str(checked(commit)).lower()}")
        for k, v in plan(a.ref, a.run, a.has_key == "true").items():
            print(f"{k}={v}")
    elif a.cmd == "collect":
        collect(a.target, a.version, a.out)
    elif a.cmd == "check":
        check(a.channel, a.version)
    elif a.cmd == "bump":
        bump(a.version)
    else:
        publish(a.channel, a.version, a.commit, a.dist)


if __name__ == "__main__":
    main()
