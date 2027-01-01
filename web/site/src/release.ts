// The latest release. The build carries the one it knows (vite.config.ts), and the page asks GitHub
// once more when it opens, so the downloads are the newest even if the page is older than them.

import { useEffect, useState } from "react";

interface Asset {
  name: string;
  size: number;
  url: string;
}
declare const __RELEASE__: { tagName: string; publishedAt?: string; assets: Asset[] } | null;

export const repo = "https://github.com/mflRevan/zack";

export type System = "windows" | "macos" | "linux";
export const systems: { id: System; name: string; what: string; first: string; file: string }[] = [
  {
    id: "windows",
    name: "Windows",
    what: "Installer, 64-bit",
    first: "Windows warns about an unknown publisher: choose More info, then Run anyway.",
    file: "windows_x64-setup.exe",
  },
  {
    id: "macos",
    name: "macOS",
    what: "Disk image, Apple silicon and Intel",
    first: "macOS blocks the first start: open System Settings, Privacy & Security, then Open Anyway.",
    file: "macos_universal.dmg",
  },
  { id: "linux", name: "Linux", what: "AppImage, 64-bit", first: "Make the file executable, then run it.", file: "linux_x86_64.AppImage" },
];

export interface Release {
  version: string | null;
  date: string | null;
  /** Where a system's file is and how big; the releases page if this release has none. */
  files: Record<System, { url: string; size: string | null }>;
}

export function release(tag: string | null, date: string | null, assets: Asset[]): Release {
  const version = tag?.replace(/^v/, "") ?? null;
  const files = {} as Release["files"];
  for (const s of systems) {
    // The whole name: nothing else a release may hold is ever offered.
    const a = assets.find((x) => x.name === `zack_${version}_${s.file}`);
    files[s.id] = a ? { url: a.url, size: `${Math.round(a.size / 1e6)} MB` } : { url: `${repo}/releases/latest`, size: null };
  }
  return { version, date, files };
}

const built = release(__RELEASE__?.tagName ?? null, __RELEASE__?.publishedAt ?? null, __RELEASE__?.assets ?? []);

export function useRelease(): Release {
  const [latest, setLatest] = useState(built);
  useEffect(() => {
    const stop = new AbortController();
    fetch("https://api.github.com/repos/mflRevan/zack/releases/latest", { signal: stop.signal })
      .then((r) => (r.ok ? r.json() : Promise.reject(new Error(String(r.status)))))
      .then((r: { tag_name: string; published_at: string; assets: { name: string; size: number; browser_download_url: string }[] }) => {
        const next = release(r.tag_name, r.published_at, r.assets.map((a) => ({ ...a, url: a.browser_download_url })));
        if (systems.every((s) => next.files[s.id].size)) setLatest(next);
      })
      // Offline, or asked too often: the release this build knows is still right, or close.
      .catch(() => {});
    return () => stop.abort();
  }, []);
  return latest;
}

/** The visitor's system, if there is an app for it. */
export function mySystem(): System | null {
  const ua = navigator.userAgent;
  // iPads say they are Macs, but have a touch screen.
  if (/Android|iPhone|iPad|CrOS/.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1)) return null;
  if (/Windows/.test(ua)) return "windows";
  if (/Mac/.test(ua)) return "macos";
  if (/Linux/.test(ua)) return "linux";
  return null;
}
