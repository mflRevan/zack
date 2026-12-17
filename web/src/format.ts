import type { Address } from "./api";

const time = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });
const weekday = new Intl.DateTimeFormat(undefined, { weekday: "short" });
const monthDay = new Intl.DateTimeFormat(undefined, { month: "short", day: "numeric" });
const numeric = new Intl.DateTimeFormat(undefined, { dateStyle: "short" });
const full = new Intl.DateTimeFormat(undefined, { dateStyle: "full", timeStyle: "short" });

/** List dates: time today, weekday this week, month and day this year, else the date. */
export function shortDate(iso?: string): string {
  if (!iso) return "";
  const d = new Date(iso);
  const now = new Date();
  if (d.toDateString() === now.toDateString()) return time.format(d);
  const days = (now.getTime() - d.getTime()) / 86_400_000;
  if (days < 6 && days > 0) return weekday.format(d);
  if (d.getFullYear() === now.getFullYear()) return monthDay.format(d);
  return numeric.format(d);
}

export const fullDate = (iso?: string) => (iso ? full.format(new Date(iso)) : "");

export const who = (a?: Address) => a?.name || a?.email || "Unknown sender";

export const addressList = (list?: Address[]) =>
  (list ?? []).map((a) => (a.name ? `${a.name} <${a.email}>` : a.email)).join(", ");

export function fileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
}

/** Account accents: category tones, so accounts are told apart in unified views. */
export const tones = ["blue", "violet", "aqua", "orange", "magenta", "lime"] as const;
export type Tone = (typeof tones)[number];
export const toneFor = (accounts: string[], id: string): Tone => tones[Math.max(0, accounts.indexOf(id)) % tones.length]!;
