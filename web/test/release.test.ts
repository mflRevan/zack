import assert from "node:assert/strict";
import { test } from "node:test";

Object.assign(globalThis, { __RELEASE__: null });
const { release, systems } = await import("../site/src/release.ts");

test("the website offers exactly a release's own files", () => {
  const names = ["windows_x64-setup.exe", "macos_universal.dmg", "macos_universal.app.tar.gz", "linux_x86_64.AppImage"];
  const assets = [...names.map((n) => `zack_1.2.3_${n}`), "latest.json", "zack_98.0.0_x86_64-unknown-linux-gnu.AppImage"];
  const r = release("v1.2.3", null, assets.map((name) => ({ name, size: 18_082_209, url: `https://x/${name}` })));
  assert.equal(r.version, "1.2.3");
  assert.deepEqual(systems.map((s) => r.files[s.id].url.split("/").pop()), [assets[0], assets[1], assets[3]]);
  assert.equal(r.files.windows.size, "18 MB");
});

test("without a known release the buttons lead to the releases page", () => {
  const r = release(null, null, []);
  for (const s of systems) assert.match(r.files[s.id].url, /\/releases\/latest$/);
});
