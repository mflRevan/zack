// The latest release, written into the build (see vite.config.ts).

declare const __RELEASE__: { tagName: string; assets: { name: string; size: number; url: string }[] } | null;

export const repo = "https://github.com/mflRevan/zack";
export const version = __RELEASE__?.tagName.replace(/^v/, "") ?? null;

export type System = "windows" | "macos" | "linux";

const files: Record<System, string> = {
  windows: "windows_x64-setup.exe",
  macos: "macos_universal.dmg",
  linux: "linux_x86_64.AppImage",
};

/** Where a system's download is, and how big; the releases page when this build knows no release. */
export function download(s: System): { url: string; size: string | null } {
  // The whole name: a release can hold other files, too.
  const a = __RELEASE__?.assets.find((x) => x.name === `zack_${version}_${files[s]}`);
  return a ? { url: a.url, size: `${Math.round(a.size / 1e6)} MB` } : { url: `${repo}/releases/latest`, size: null };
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
