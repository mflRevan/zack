// The style registry: 15 looks built on zon/ui. A look is a zon theme preset (greys, primary,
// density, corners), a zon design (shape and material), a layout for the shell, and two tones
// that only ever appear as light: backlit glows, sheens and edges. Black and white first;
// every look uses at most one primary tone (a) and one secondary tone (b).

import { type Design, createDesign, defineDesign } from "@zonsh/ui";
import type { ThemePreset } from "@zonsh/ui/theme";
import { metal, preset as graphitePreset } from "./theme";

/** A tone as OKLCH hue and chroma; lightness is set per scheme in looks.css. */
export interface Tone {
  h: number;
  c: number;
}

export type GlowStyle = "none" | "backlit" | "halo" | "sheen";

export interface Layout {
  /** Top bar height and side padding, px. */
  header: number;
  headerPx: number;
  /** Sidebar width, rem (scaled by zon's type factor). */
  sidebar: number;
  sidebarVariant: "sidebar" | "inset" | "floating";
  sidebarSize: "default" | "sm";
  /** Message list row height and side padding, px. The list is virtualised on this height. */
  row: number;
  rowPx: number;
  /** Reading column width and padding, px. */
  readerMax: number;
  readerPx: number;
  /** Default share of the list pane, percent. */
  list: number;
}

export interface Look {
  id: string;
  name: string;
  description: string;
  preset: ThemePreset;
  design: "zon" | "soft" | Design;
  layout: Layout;
  /** Primary tone (a) and secondary tone (b). */
  a: Tone;
  b: Tone;
  /** 0–1: how strongly the tones light things up. */
  glow: number;
  glowStyle: GlowStyle;
  /** The selected message row is lit from its leading edge. */
  rowGlow: boolean;
  /** A lit hairline under the top bar. */
  headerLine: boolean;
  /** A faint light from above in the sidebar. */
  ambient: boolean;
}

const roomy: Layout = {
  header: 56,
  headerPx: 16,
  sidebar: 17,
  sidebarVariant: "sidebar",
  sidebarSize: "default",
  row: 84,
  rowPx: 18,
  readerMax: 860,
  readerPx: 40,
  list: 38,
};

// ---------------------------------------------------------------- designs

/** Polished metal keys: a strong sheen across the primary, bevelled secondaries, glass popups. */
const chrome = createDesign({
  name: "chrome",
  label: "Chrome",
  light: "top",
  primary: { sheen: "strong", depth: { kind: "bevel", size: 2 }, edge: { width: 1, tone: "strong" } },
  raised: { sheen: "soft", depth: { kind: "raised", size: 1 } },
  menu: { glass: true, depth: { kind: "floating", size: 2 } },
  card: { depth: { kind: "floating", size: 2 } },
});

/** Machined hardware: bevelled corners, inset fields, a sheen on the primary. */
const gunmetal = createDesign({
  name: "gunmetal",
  label: "Gunmetal",
  light: "top",
  corners: { scale: 0.6, shape: "bevel" },
  primary: { sheen: "soft", depth: { kind: "bevel", size: 2 }, edge: { width: 1, tone: "strong" } },
  raised: { fill: { tint: 30 }, depth: { kind: "bevel", size: 1 } },
  field: { depth: { kind: "inset", size: 1 } },
  card: { edge: { width: 1, tone: "soft" }, depth: { kind: "bevel", size: 1 } },
});

/** Dark glass: popups and dialogs float and blur, the primary glows from within. */
const obsidian = createDesign({
  name: "obsidian",
  label: "Obsidian",
  light: "top",
  press: { kind: "glow", tone: "accent" },
  primary: { sheen: "soft", depth: { kind: "glow", size: 1, tone: "accent" } },
  menu: { glass: true, edge: { width: 1, tone: "hairline" }, depth: { kind: "floating", size: 3 } },
  card: { edge: { width: 1, tone: "hairline" }, depth: { kind: "floating", size: 3 } },
});

/** Flat paper: square-ish corners, hairlines, no shadows (zon's own example of defineDesign). */
const wash = (share: number) => `color-mix(in oklab, var(--control-hover) ${share}%, transparent)`;
const paper = defineDesign({
  name: "paper",
  label: "Paper",
  description: "Flat paper: small corners, hairline edges, no shadows.",
  tokens: {
    "radius-button": "calc(var(--radius-button) * 0.34)",
    "radius-control": "calc(var(--radius-control) * 0.4)",
    "radius-item": "calc(var(--radius-item) * 0.3)",
    "radius-card": "calc(var(--radius-card) * 0.2)",
    "primary-image": "none",
    "primary-shadow": "none",
    "primary-shadow-pressed": "none",
    "raised-image": "none",
    "raised-shadow": "0 0 0 1px var(--border)",
    "raised-shadow-pressed": "0 0 0 1px var(--border)",
    "field-image": "none",
    "field-shadow": "none",
    "track-bg": "transparent",
    "track-shadow": "none",
    "selected-bg": wash(70),
    "selected-image": "none",
    "selected-shadow": "none",
    "menu-shadow": "0 0 0 1px var(--border)",
    "card-bg": "var(--background)",
    "card-shadow": "none",
    "shadow-raised": "0 0 0 1px var(--border)",
    "shadow-checked": "none",
    "shadow-thumb": "0 0 0 1px var(--border)",
  },
});

/** Swiss: square, ink-drawn edges, nothing raised. */
const swiss = createDesign({
  name: "swiss",
  label: "Swiss",
  corners: "square",
  press: "invert",
  raised: { fill: "paper", edge: { width: 1, tone: "ink" } },
  field: { fill: "paper", edge: { width: 1, tone: "strong" }, focus: "ink" },
  card: { fill: "paper", edge: { width: 1, tone: "ink" } },
  menu: { fill: "paper", edge: { width: 1, tone: "ink" } },
});

/** Carbon: fine woven lines in regions, satin keys. */
const carbon = createDesign({
  name: "carbon",
  label: "Carbon",
  light: "top",
  corners: { scale: 0.75 },
  primary: { sheen: "soft", depth: { kind: "raised", size: 2 } },
  raised: { depth: { kind: "raised", size: 1 } },
  container: { texture: { kind: "lines", size: "fine", strength: "soft", tone: "ink" } },
  card: { edge: { width: 1, tone: "soft" }, depth: { kind: "floating", size: 1 } },
});

/** Liquid metal: mercury-bright primary, everything floats a little. */
const liquid = createDesign({
  name: "liquid",
  label: "Liquid metal",
  light: "top",
  corners: { scale: 1.3 },
  primary: { sheen: "strong", depth: { kind: "floating", size: 2 }, edge: { width: 1, tone: "soft" } },
  raised: { sheen: "soft", depth: { kind: "raised", size: 2 } },
  menu: { glass: true, depth: { kind: "floating", size: 2 } },
  card: { sheen: "soft", depth: { kind: "floating", size: 2 } },
  tokens: {
    // A mercury gradient over the theme's primary: light pooled at the top, a darker belly.
    "primary-image":
      "linear-gradient(180deg, color-mix(in oklab, white 42%, transparent) 0%, transparent 46%, color-mix(in oklab, black 22%, transparent) 100%)",
  },
});

// ---------------------------------------------------------------- the looks

export const looks: Look[] = [
  {
    id: "graphite",
    name: "Graphite",
    description: "zon's quiet greys with room to breathe; a faint silver backlight on Compose.",
    preset: graphitePreset,
    design: "zon",
    layout: roomy,
    a: { h: 250, c: 0.012 },
    b: { h: 245, c: 0.05 },
    glow: 0.4,
    glowStyle: "backlit",
    rowGlow: false,
    headerLine: false,
    ambient: false,
  },
  {
    id: "chrome",
    name: "Chrome",
    description: "Polished metal keys with a strong sheen, ice-blue backlight and glass popups.",
    preset: metal({ tint: 0.006, tintHue: 240, accent: 0.12, accentHue: 240 }, { controlHeight: 38, corners: 1 }),
    design: chrome,
    layout: { ...roomy, header: 60, sidebar: 16.5, row: 80 },
    a: { h: 240, c: 0.03 },
    b: { h: 210, c: 0.08 },
    glow: 0.6,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: true,
    ambient: true,
  },
  {
    id: "steel",
    name: "Steel",
    description: "Cool slate greys and a brushed steel-blue primary; tight but not cramped.",
    preset: metal({ tint: 0.01, tintHue: 245, accent: 0.32, accentHue: 245 }, { controlHeight: 38, corners: 0.75 }),
    design: "zon",
    layout: { ...roomy, header: 52, sidebar: 16, row: 76, rowPx: 16, readerMax: 820 },
    a: { h: 245, c: 0.06 },
    b: { h: 250, c: 0.015 },
    glow: 0.4,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: false,
    ambient: false,
  },
  {
    id: "titanium",
    name: "Titanium",
    description: "Warm titanium greys, a champagne-gold backlight and generous spacing.",
    preset: metal({ tint: 0.006, tintHue: 75, accent: 0.18, accentHue: 75, ground: 0.2 }, { controlHeight: 42, corners: 1 }),
    design: "zon",
    layout: { ...roomy, header: 60, sidebar: 17.5, row: 88, rowPx: 20, readerMax: 880, readerPx: 44 },
    a: { h: 78, c: 0.05 },
    b: { h: 250, c: 0.012 },
    glow: 0.45,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: false,
    ambient: true,
  },
  {
    id: "gunmetal",
    name: "Gunmetal",
    description: "Machined blue-grey hardware: bevelled corners, inset fields, a lit edge under the bar.",
    preset: metal({ tint: 0.012, tintHue: 235, accent: 0.1, accentHue: 235, ground: 0.6 }, { controlHeight: 38, corners: 0.5 }),
    design: gunmetal,
    layout: { ...roomy, header: 50, headerPx: 14, sidebar: 15.5, sidebarSize: "sm", row: 72, rowPx: 14, readerMax: 800, readerPx: 32 },
    a: { h: 235, c: 0.04 },
    b: { h: 200, c: 0.06 },
    glow: 0.5,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: true,
    ambient: false,
  },
  {
    id: "platinum",
    name: "Platinum",
    description: "Soft fills, round corners and lots of air; an inset page on a pale platinum ground.",
    preset: metal({ tint: 0.003, tintHue: 250, ground: 0.1 }, { controlHeight: 42, corners: 1.5 }),
    design: "soft",
    layout: { ...roomy, header: 64, headerPx: 20, sidebar: 18, sidebarVariant: "inset", row: 92, rowPx: 20, readerMax: 760, readerPx: 48, list: 40 },
    a: { h: 250, c: 0.01 },
    b: { h: 300, c: 0.02 },
    glow: 0.25,
    glowStyle: "sheen",
    rowGlow: false,
    headerLine: false,
    ambient: false,
  },
  {
    id: "obsidian",
    name: "Obsidian",
    description: "Deep black glass; an ice-to-violet backlight like the newest Google surfaces.",
    preset: metal({ tint: 0.008, tintHue: 260, accent: 0.05, accentHue: 230, ground: 1 }, { controlHeight: 38, corners: 1 }),
    design: obsidian,
    layout: { ...roomy, header: 56, sidebar: 16.5, sidebarVariant: "floating", row: 80 },
    a: { h: 230, c: 0.09 },
    b: { h: 285, c: 0.09 },
    glow: 0.85,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: true,
    ambient: true,
  },
  {
    id: "iris",
    name: "Iris",
    description: "Pure black and white; only light carries colour: an iridescent halo that turns on hover.",
    preset: metal({ tint: 0, accent: 0 }, { controlHeight: 38, corners: 1.25 }),
    design: "soft",
    layout: { ...roomy, header: 58, row: 84 },
    a: { h: 250, c: 0.12 },
    b: { h: 310, c: 0.12 },
    glow: 0.65,
    glowStyle: "halo",
    rowGlow: true,
    headerLine: false,
    ambient: false,
  },
  {
    id: "bronze",
    name: "Bronze",
    description: "Warm, rounded and soft; a bronze primary with a gold backlight.",
    preset: metal({ tint: 0.008, tintHue: 55, accent: 0.25, accentHue: 55 }, { controlHeight: 38, corners: 1.25 }),
    design: "soft",
    layout: roomy,
    a: { h: 55, c: 0.07 },
    b: { h: 80, c: 0.04 },
    glow: 0.45,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: false,
    ambient: true,
  },
  {
    id: "paper",
    name: "Ink & Paper",
    description: "Flat paper and hairlines, no shadows, no glow: the calmest reading column.",
    preset: metal({ tint: 0, accent: 0 }, { controlHeight: 38, corners: 0.5 }),
    design: paper,
    layout: { ...roomy, header: 52, sidebar: 16, row: 78, readerMax: 720, readerPx: 56 },
    a: { h: 0, c: 0 },
    b: { h: 0, c: 0 },
    glow: 0,
    glowStyle: "none",
    rowGlow: false,
    headerLine: false,
    ambient: false,
  },
  {
    id: "swiss",
    name: "Swiss",
    description: "Square, ink-drawn, high contrast; dense rows and a narrow rail, nothing raised.",
    preset: metal({ tint: 0, accent: 0 }, { controlHeight: 38, corners: 0 }),
    design: swiss,
    layout: { ...roomy, header: 48, headerPx: 12, sidebar: 15, sidebarSize: "sm", row: 70, rowPx: 14, readerMax: 780, readerPx: 32 },
    a: { h: 0, c: 0 },
    b: { h: 0, c: 0 },
    glow: 0,
    glowStyle: "none",
    rowGlow: false,
    headerLine: false,
    ambient: false,
  },
  {
    id: "pearl",
    name: "Pearl",
    description: "Pill-round soft controls on a pearl ground, with a light sheen that follows the pointer.",
    preset: metal({ tint: 0.004, tintHue: 330, accent: 0.06, accentHue: 330 }, { controlHeight: 42, corners: 1.75 }),
    design: "soft",
    layout: { ...roomy, header: 60, sidebar: 17, sidebarVariant: "inset", row: 86 },
    a: { h: 330, c: 0.03 },
    b: { h: 250, c: 0.03 },
    glow: 0.35,
    glowStyle: "sheen",
    rowGlow: false,
    headerLine: false,
    ambient: true,
  },
  {
    id: "carbon",
    name: "Carbon",
    description: "Satin keys over a woven carbon ground; a silver lit edge under the top bar.",
    preset: metal({ tint: 0.004, tintHue: 220, ground: 0.4 }, { controlHeight: 38, corners: 0.75 }),
    design: carbon,
    layout: { ...roomy, header: 54, sidebar: 16, row: 76, rowPx: 16 },
    a: { h: 220, c: 0.02 },
    b: { h: 200, c: 0.05 },
    glow: 0.4,
    glowStyle: "backlit",
    rowGlow: true,
    headerLine: true,
    ambient: false,
  },
  {
    id: "halo",
    name: "Halo",
    description: "Soft and floating; a blue-and-champagne ring of light circles Compose when you reach for it.",
    preset: metal({ tint: 0, accent: 0 }, { controlHeight: 42, corners: 1.25 }),
    design: "soft",
    layout: { ...roomy, header: 60, sidebar: 17.5, sidebarVariant: "floating", row: 88, rowPx: 20 },
    a: { h: 215, c: 0.1 },
    b: { h: 75, c: 0.07 },
    glow: 0.7,
    glowStyle: "halo",
    rowGlow: true,
    headerLine: false,
    ambient: true,
  },
  {
    id: "liquid",
    name: "Liquid metal",
    description: "Mercury-bright primary, floating glass and the roomiest layout of all.",
    preset: metal({ tint: 0.005, tintHue: 230 }, { controlHeight: 42, corners: 1.5 }),
    design: liquid,
    layout: { ...roomy, header: 64, headerPx: 20, sidebar: 17.5, sidebarVariant: "inset", row: 88, rowPx: 20, readerMax: 880, readerPx: 48 },
    a: { h: 230, c: 0.02 },
    b: { h: 260, c: 0.05 },
    glow: 0.6,
    glowStyle: "sheen",
    rowGlow: true,
    headerLine: true,
    ambient: true,
  },
];

export const DEFAULT_LOOK = "platinum";
export const LOOK_KEY = "zack-look";

export const lookById = (id: string | null | undefined): Look =>
  looks.find((l) => l.id === id) ?? looks.find((l) => l.id === DEFAULT_LOOK)!;

export const lookDesigns = looks.map((l) => l.design);

/** Every variable a look sets. Treatments in looks.css only read variables, so a look applies to
 *  whatever element carries `data-look` (the page, or one preview card) without leaking. */
export function lookVars(l: Look): Record<string, string> {
  const v = l.layout;
  const on = (b: boolean) => (b ? "1" : "0");
  return {
    "--look-a-h": String(l.a.h),
    "--look-a-c": String(l.a.c),
    "--look-b-h": String(l.b.h),
    "--look-b-c": String(l.b.c),
    "--glow": String(l.glow),
    "--backlit": on(l.glowStyle === "backlit"),
    "--halo": on(l.glowStyle === "halo"),
    "--halo-anim": l.glowStyle === "halo" ? "look-turn" : "none",
    "--sheen": on(l.glowStyle === "sheen"),
    "--row-glow": on(l.rowGlow),
    "--header-line": on(l.headerLine),
    "--ambient": on(l.ambient),
    "--z-header-h": `${v.header}px`,
    "--z-header-px": `${v.headerPx}px`,
    "--z-side-w": `calc(${v.sidebar}rem * var(--type))`,
    "--z-row-h": `${v.row}px`,
    "--z-row-px": `${v.rowPx}px`,
    "--z-reader-max": `${v.readerMax}px`,
    "--z-reader-px": `${v.readerPx}px`,
  };
}

/** One stylesheet with every look as a `[data-look="id"]` rule. */
export function lookCss(): string {
  return looks
    .map(
      (l) =>
        `[data-look="${l.id}"]{${Object.entries(lookVars(l))
          .map(([k, val]) => `${k}:${val}`)
          .join(";")}}`,
    )
    .join("\n");
}
