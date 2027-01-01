import base64
import hashlib
import io
import json
import re
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

import release


class Plan(unittest.TestCase):
    def test_a_tag_is_a_release(self):
        got = release.plan("refs/tags/v0.2.0", 9, True, version="0.2.0", pubkey="k")
        self.assertEqual(got, {"channel": "stable", "version": "0.2.0", "ready": "true"})

    def test_a_tag_must_match_the_version_and_needs_the_key(self):
        for ref, key in [("refs/tags/v0.3.0", True), ("refs/tags/v0.2.0", False)]:
            with self.assertRaises(SystemExit):
                release.plan(ref, 9, key, version="0.2.0", pubkey="k")

    def test_main_builds_sit_between_two_releases(self):
        got = release.plan("refs/heads/main", 57, True, version="0.2.0", pubkey="k")
        self.assertEqual((got["channel"], got["version"], got["ready"]), ("dev", "0.2.1-dev.57", "true"))
        self.assertEqual(release.plan("refs/heads/main", 57, True, version="0.2.0", pubkey="")["ready"], "false")

    def test_a_trial_branch_publishes_nothing(self):
        got = release.plan("refs/heads/try/x", 57, False, version="0.2.0", pubkey="")
        self.assertEqual(got, {"channel": "trial", "version": "0.2.1-dev.57", "ready": "true"})

    def test_the_workspace_version_is_plain(self):
        self.assertRegex(release.workspace_version(), r"^\d+\.\d+\.\d+$")


class PlanOutput(unittest.TestCase):
    """GitHub reads what `plan` prints, line by line, as name=value, and stops at anything else."""

    def test_every_kind_of_ref(self):
        version = release.workspace_version()

        def run(cmd, **kwargs):
            out = json.dumps({"workflow_runs": []}) if cmd[:2] == ["gh", "api"] else ""
            return subprocess.CompletedProcess(cmd, 1 if cmd[:3] == ["gh", "release", "view"] else 0, out, "")

        for ref in (f"refs/tags/v{version}", "refs/heads/main", "refs/heads/try/x"):
            out = io.StringIO()
            argv = ["release.py", "plan", "--ref", ref, "--run", "7", "--has-key", "true"]
            with mock.patch.object(sys, "argv", argv), mock.patch.object(release.subprocess, "run", run):
                with mock.patch.object(release.subprocess, "check_output", lambda *a, **k: "abc\n"), redirect_stdout(out):
                    release.main()
            lines = out.getvalue().splitlines()
            self.assertTrue(all(re.fullmatch(r"\w+=\S+", x) for x in lines), lines)
            self.assertIn("channel", {x.split("=")[0] for x in lines})


class Checked(unittest.TestCase):
    """A release skips its checks only when the same commit passed every one of them."""

    def test_only_a_full_pass_counts(self):
        job = lambda name, conclusion: {"name": name, "conclusion": conclusion}
        good = [job("plan", "success"), job("checks / web", "success"), job("checks / app (x)", "success"), job("build (x)", None)]
        self.assertTrue(release.all_passed(good))
        for bad in ("failure", "cancelled", "skipped", None):
            self.assertFalse(release.all_passed([*good, job("checks / update (x)", bad)]), bad)
        self.assertFalse(release.all_passed([job("plan", "success")]), "no checks is not a pass")


class Files(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        self.addCleanup(self.dir.cleanup)

    def build(self, target, version):
        names = {
            "x86_64-pc-windows-msvc": [f"nsis/zack_{version}_x64-setup.exe"],
            "x86_64-unknown-linux-gnu": [f"appimage/zack_{version}_amd64.AppImage"],
            "universal-apple-darwin": ["macos/zack.app.tar.gz", f"dmg/zack_{version}_universal.dmg"],
        }[target]
        bundle = self.root / target
        for n in names:
            f = bundle / n
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text("x")
            Path(f"{f}.sig").write_text(f"sig of {f.name}\n")
        return bundle

    def test_manifest_covers_every_platform(self):
        dist = self.root / "dist"
        for t in release.TARGETS:
            release.collect(t, "0.2.0", dist, self.build(t, "0.2.0"))
        m = release.manifest("stable", "0.2.0", dist, "notes", "2026-01-01T00:00:00Z")
        self.assertEqual(set(m["platforms"]), {"windows-x86_64", "linux-x86_64", "darwin-aarch64", "darwin-x86_64"})
        win = m["platforms"]["windows-x86_64"]
        self.assertEqual(
            win["url"], "https://github.com/mflRevan/zack/releases/download/v0.2.0/zack_0.2.0_windows_x64-setup.exe"
        )
        self.assertEqual(win["signature"], "sig of zack_0.2.0_x64-setup.exe")
        self.assertTrue((dist / "zack_0.2.0_macos_universal.dmg").exists())
        dev = release.manifest("dev", "0.2.0", dist, "", "")["platforms"]["linux-x86_64"]["url"]
        self.assertIn("/download/dev/", dev)
        json.dumps(m)

    def test_a_missing_build_or_wrong_version_stops_it(self):
        dist = self.root / "dist"
        t = "x86_64-pc-windows-msvc"
        with self.assertRaises(SystemExit):
            release.collect(t, "0.3.0", dist, self.build(t, "0.2.0"))
        release.collect(t, "0.2.0", dist, self.build(t, "0.2.0"))
        with self.assertRaises(SystemExit):
            release.manifest("stable", "0.2.0", dist, "", "")


class Publish(Files):
    """What happens on GitHub, against one that lives in memory."""

    def setUp(self):
        super().setUp()
        self.releases, self.calls, self.fail_uploads, self.refuse_deleting = {}, [], 0, False
        for name, fake in {"gh": self.gh, "signed": lambda data, signature: "bad" not in signature}.items():
            p = mock.patch.object(release, name, fake)
            p.start()
            self.addCleanup(p.stop)
        for p in (
            mock.patch.object(release, "tag_dev", lambda c: self.calls.append("tag dev")),
            mock.patch.object(release.time, "sleep", lambda s: None),
            mock.patch.object(release.subprocess, "check_output", lambda *a, **k: "Subject\n"),
        ):
            p.start()
            self.addCleanup(p.stop)

    def gh(self, what, verb, tag, *args, check=True):
        self.calls.append(f"{verb} {tag}")
        r, code, out = self.releases.get(tag), 0, ""
        if verb == "view":
            code = 0 if r else 1
            out = json.dumps({"isDraft": r["draft"], "assets": [{"name": n, "size": s} for n, s in r["files"].items()]}) if r else ""
        elif verb == "create":
            self.assertIsNone(r)
            self.releases[tag] = {"draft": "--draft" in args, "files": {}, "notes": args[args.index("--notes") + 1]}
        elif verb == "upload":
            paths = [Path(a) for a in args if a != "--clobber"]
            if self.fail_uploads:
                self.fail_uploads -= 1
                r["files"][paths[0].name] = 1  # a part of it arrived
                code = 1
            else:
                r["files"].update({f.name: f.stat().st_size for f in paths})
                self.calls[-1] += " " + " ".join(f.name for f in paths)
        elif verb == "edit":
            r["draft"] = r["draft"] and "--draft=false" not in args
        elif verb == "delete-asset" and self.refuse_deleting:
            code = 1
        elif verb == "delete-asset":
            del r["files"][args[0]]
        elif verb == "delete":
            del self.releases[tag]
        return subprocess.CompletedProcess(args, code, out)

    def publish(self, channel, version):
        dist = self.root / version
        for t in release.TARGETS:
            release.collect(t, version, dist, self.build(t, version))
        release.publish(channel, version, "abcdef1234", dist)

    def dev(self, *runs):
        for n in runs:
            self.publish("dev", f"0.2.1-dev.{n}")
        return self.releases["dev"]["files"]

    def build(self, target, version):
        bundle = super().build(target, version)
        for f in bundle.rglob("*"):
            if f.is_file() and version not in f.name and "app.tar.gz" not in f.name:
                f.unlink()
        return bundle

    def test_a_release_holds_exactly_its_files(self):
        self.publish("stable", "0.2.0")
        r = self.releases["v0.2.0"]
        self.assertFalse(r["draft"])
        self.assertEqual(sorted(r["files"]), sorted(["latest.json", *release.files_of("0.2.0")]))
        self.assertEqual(self.calls[-1], "edit v0.2.0", "public last, in one step")
        self.assertIn("zack_0.2.0_macos_universal.dmg", r["notes"])

    def test_a_release_never_changes(self):
        self.publish("stable", "0.2.0")
        with self.assertRaises(SystemExit):
            self.publish("stable", "0.2.0")

    def test_an_interrupted_release_can_run_again(self):
        self.releases["v0.2.0"] = {"draft": True, "files": {"half": 1}}
        self.publish("stable", "0.2.0")
        self.assertNotIn("half", self.releases["v0.2.0"]["files"])

    def test_uploads_are_tried_again_and_must_arrive_whole(self):
        self.fail_uploads = 2
        self.publish("stable", "0.2.0")
        self.fail_uploads = 3
        with self.assertRaises(SystemExit):
            self.publish("stable", "0.3.0")
        self.assertTrue(self.releases["v0.3.0"]["draft"], "nobody sees it")

    def test_a_file_of_another_build_stops_it(self):
        (self.root / "0.2.0").mkdir()
        (self.root / "0.2.0" / "zack_98.0.0_x86_64-unknown-linux-gnu.AppImage").write_bytes(b"test build")
        with self.assertRaises(SystemExit):
            self.publish("stable", "0.2.0")
        self.assertEqual(self.releases, {})

    def test_a_wrong_signature_stops_it(self):
        with mock.patch.object(release, "signed", lambda data, signature: False), self.assertRaises(SystemExit):
            self.publish("stable", "0.2.0")
        self.assertEqual(self.releases, {})

    def test_dev_keeps_this_build_and_the_one_before(self):
        files = self.dev(1, 2)
        files["zack_98.0.0_x86_64-unknown-linux-gnu.AppImage"] = 1
        files = self.dev(3)
        self.assertEqual(sorted(files), sorted(["latest.json", *release.files_of("0.2.1-dev.3"), *release.files_of("0.2.1-dev.2")]))
        # The manifest comes after the files it points at, and before anything goes away.
        last = self.calls[len(self.calls) - self.calls[::-1].index("tag dev") :]
        manifest = max(i for i, c in enumerate(self.calls) if c == "upload dev latest.json")
        self.assertIn("setup.exe", self.calls[manifest - 2] + self.calls[manifest - 1] + self.calls[manifest - 3])
        self.assertTrue(any("delete-asset" in c for c in last))

    def test_a_leftover_that_stays_is_no_failure(self):
        self.dev(1, 2)
        self.refuse_deleting = True
        files = self.dev(3)
        self.assertIn(release.files_of("0.2.1-dev.1")[0], files)
        self.refuse_deleting = False
        self.assertNotIn(release.files_of("0.2.1-dev.1")[0], self.dev(4))

    def test_a_rehearsal_touches_nothing(self):
        self.publish("trial", "0.2.1-dev.5")
        self.assertEqual(self.calls, [])

    def test_an_older_dev_build_finishing_late_changes_nothing(self):
        before = dict(self.dev(9))
        self.assertEqual(self.dev(8), before)


class Signature(unittest.TestCase):
    def test_only_the_untouched_file_passes(self):
        with tempfile.TemporaryDirectory() as d:

            def openssl(args):
                return subprocess.run(["openssl", *args.split()], cwd=d, check=True, capture_output=True).stdout

            def sign(message):
                (Path(d) / "m").write_bytes(message)
                return openssl("pkeyutl -sign -inkey k.pem -rawin -in m")

            openssl("genpkey -algorithm ed25519 -out k.pem")
            public = openssl("pkey -in k.pem -pubout -outform DER")[-32:]
            text = lambda *lines: base64.b64encode("\n".join(lines).encode()).decode()
            b64 = lambda b: base64.b64encode(b).decode()
            sig = sign(hashlib.blake2b(b"the app").digest())
            pub = text("untrusted comment: key", b64(b"Ed" + b"12345678" + public))
            good = text("untrusted comment: x", b64(b"ED12345678" + sig), "trusted comment: t", b64(sign(sig + b"t")))
            other = text("untrusted comment: x", b64(b"ED87654321" + sig), "trusted comment: t", b64(sign(sig + b"t")))
        self.assertTrue(release.signed(b"the app", good, pub))
        self.assertFalse(release.signed(b"the apq", good, pub))
        self.assertFalse(release.signed(b"the app", other, pub))


class Changelog(unittest.TestCase):
    def test_every_release_has_notes(self):
        self.assertTrue(release.changes(release.workspace_version()), "CHANGELOG.md has no section for this version")

    def test_bump(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(release, "ROOT", Path(d)):
            (Path(d) / "Cargo.toml").write_text('[workspace.package]\nversion = "0.2.0"\n')
            (Path(d) / "CHANGELOG.md").write_text("# Changes\n\n## Unreleased\n\n- New.\n\n## 0.2.0 (2026-01-01)\n\n- Old.\n")
            with self.assertRaises(SystemExit):
                release.bump("0.2.0")
            with mock.patch.object(release.subprocess, "run"):
                release.bump("0.3.0", today="2026-02-02")
            self.assertEqual(release.workspace_version(), "0.3.0")
            self.assertEqual(release.changes("0.3.0"), "- New.")
            self.assertEqual(release.changes("0.2.0"), "- Old.")
            self.assertEqual(release.changes("Unreleased"), "")
            with self.assertRaises(SystemExit):
                release.bump("0.4.0")


if __name__ == "__main__":
    unittest.main()
