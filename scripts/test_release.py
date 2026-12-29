import json
import tempfile
import unittest
from pathlib import Path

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


class Cleanup(unittest.TestCase):
    def test_keeps_this_build_and_the_one_before(self):
        names = [f"zack_0.2.1-dev.{n}_{s}" for n in (8, 9, 10, 11) for s in ("windows_x64-setup.exe", "linux_x86_64.AppImage")]
        gone = release.outdated(["latest.json", *names], "0.2.1-dev.11")
        self.assertEqual({n.split("_")[1] for n in gone}, {"0.2.1-dev.8", "0.2.1-dev.9"})
        self.assertEqual(release.outdated(["latest.json", *names[-2:]], "0.2.1-dev.11"), [])


if __name__ == "__main__":
    unittest.main()
