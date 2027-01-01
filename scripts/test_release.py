import json
import subprocess
import tempfile
import unittest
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

    def test_the_workspace_version_is_plain(self):
        self.assertRegex(release.workspace_version(), r"^\d+\.\d+\.\d+$")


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
    """The order of steps, against a GitHub that only writes down what it is told."""

    def publish(self, channel, version, existing=(), exists=False):
        dist = self.root / "dist"
        for t in release.TARGETS:
            release.collect(t, version, dist, self.build(t, version))
        calls = []

        def gh(*args, check=True):
            calls.append(" ".join(Path(a).name if str(self.root) in a else a for a in args))
            assets = [{"name": n} for n in [*existing, *(f.name for f in dist.iterdir())]]
            return subprocess.CompletedProcess(args, 0 if exists or check else 1, json.dumps({"assets": assets}) if exists else "")

        with mock.patch.object(release, "gh", gh), mock.patch.object(release, "tag_dev", lambda c: calls.append("tag dev")):
            with mock.patch.object(release.subprocess, "check_output", lambda *a, **k: "Subject\n"):
                release.publish(channel, version, "abcdef1234", dist)
        self.assertFalse([c for c in calls if ".part.json" in c], "internal files stay out")
        return calls

    def test_dev_points_the_manifest_at_files_that_are_there(self):
        old = [f"zack_0.2.1-dev.{n}_windows_x64-setup.exe" for n in (1, 2, 3)]
        calls = self.publish("dev", "0.2.1-dev.4", old, exists=True)
        files = next(i for i, c in enumerate(calls) if "setup.exe" in c and "upload" in c)
        manifest = next(i for i, c in enumerate(calls) if c.endswith("latest.json"))
        gone = [c for c in calls if "delete-asset" in c]
        self.assertLess(files, manifest)
        self.assertLess(manifest, calls.index(gone[0]))
        self.assertEqual([c.split()[3] for c in gone], old[:2], "the build before stays for a while")
        self.assertIn("tag dev", calls)

    def test_a_release_appears_in_one_step_and_never_twice(self):
        calls = self.publish("stable", "0.2.0")
        self.assertIn("--draft", calls[1])
        self.assertTrue(calls[-1].startswith("release edit v0.2.0 --draft=false"), calls)
        with self.assertRaises(SystemExit):
            self.publish("stable", "0.2.0", exists=True)

    def test_a_file_of_another_build_is_never_published(self):
        (self.root / "dist").mkdir()
        (self.root / "dist" / "zack_98.0.0_x86_64-unknown-linux-gnu.AppImage").write_bytes(b"test build")
        with self.assertRaises(SystemExit):
            self.publish("stable", "0.2.0")


class Cleanup(unittest.TestCase):
    def test_keeps_this_build_and_the_one_before(self):
        names = [f"zack_0.2.1-dev.{n}_{s}" for n in (8, 9, 10, 11) for s in ("windows_x64-setup.exe", "linux_x86_64.AppImage")]
        gone = release.outdated(["latest.json", *names], "0.2.1-dev.11")
        self.assertEqual({n.split("_")[1] for n in gone}, {"0.2.1-dev.8", "0.2.1-dev.9"})
        self.assertEqual(release.outdated(["latest.json", *names[-2:]], "0.2.1-dev.11"), [])


if __name__ == "__main__":
    unittest.main()
