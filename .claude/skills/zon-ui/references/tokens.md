# Tokens and material utilities

Use utilities generated from these tokens (`bg-control-hover`, `text-foreground-soft`,
`border-field-edge`, `rounded-button`, `min-h-(--control-h)` …) rather than literal values.

## tokens.css

```css
/*
 * zon tokens — the single source of truth for colour, material, geometry and motion.
 *
 * Light is the default (:root). Dark applies under `.dark` / `[data-theme="dark"]`.
 * `.theme-dark` / `.theme-light` force a scheme locally (e.g. a night footer on a light page).
 *
 * Surfaces, controls and type are monochrome. Colour carries meaning, in small marks: four status
 * colours (`--success`, `--warning`, `--info`, `--destructive`) and six category tones
 * (`--tone-*`) for things people need to tell apart. Never decoration, never a fill for a button,
 * a card or a page. Every colour reads at 4.5:1 or better as text on the grey grounds of its own
 * theme: the page, a card, a raised surface, a menu and --control-hover, the hovered and selected
 * fill (a selected table row).
 */

:root,
.theme-light {
  color-scheme: light;

  /* ── Canvas & ink ─────────────────────────────────────────── */
  --background: oklch(0.99 0 0);
  --foreground: oklch(0.145 0 0);
  --foreground-soft: oklch(0.37 0 0);
  --muted-foreground: oklch(0.556 0 0);
  --card: oklch(1 0 0);
  --card-foreground: oklch(0.145 0 0);
  --popover: oklch(1 0 0);
  --popover-foreground: oklch(0.145 0 0);
  --primary: oklch(0.205 0 0);
  --primary-foreground: oklch(0.985 0 0);
  --secondary: oklch(0.97 0 0);
  --secondary-foreground: oklch(0.205 0 0);
  --muted: oklch(0.97 0 0);
  --accent: oklch(0.97 0 0);
  /* Dark enough to keep 4.5:1 on --control-hover (#ebebeb). Success and destructive keep their
     hue at the edge of sRGB, the most chroma an sRGB screen shows at this lightness. */
  --destructive: oklch(0.55 0.224 27.325); /* errors, failed, destructive actions */
  --success: oklch(0.505 0.133 152); /* saved, sent, connected, complete */
  --status-glow: 11%; /* how strongly a status colour tints the light it casts (a status toast's glow) */
  --warning: oklch(0.53 0.12 65); /* needs attention soon: nearly full, partial, expiring */
  --info: oklch(0.52 0.15 250); /* neutral news: selected, unsaved, in progress, new */

  /* ── Category tones ───────────────────────────────────────── */
  /* No fixed meaning: the app decides what each stands for (a type, a phase, a kind), and keeps
     it the same everywhere. About the lightness of the status colours, so none shouts, and like
     them dark enough to keep 4.5:1 as text on --control-hover. Blue is info's colour; orange keeps
     its hue at the edge of sRGB. */
  --tone-blue: oklch(0.52 0.15 250);
  --tone-aqua: oklch(0.51 0.09 195);
  --tone-violet: oklch(0.53 0.17 300);
  --tone-magenta: oklch(0.54 0.2 340);
  --tone-orange: oklch(0.535 0.153 45);
  --tone-lime: oklch(0.51 0.13 130);
  --border: oklch(0.922 0 0);
  --input: oklch(0.922 0 0);
  --ring: oklch(0.708 0 0);

  /* ── Material: controls ───────────────────────────────────── */
  --control-surface: #f5f5f5; /* resting fill of secondary/raised surfaces */
  --control-hover: #ebebeb; /* hovered / current fill — never use surface for this */
  --control-pressed: #e4e4e4; /* a raised control held down: a step below hover */
  --control-edge: #0000002e; /* fine outer stroke */
  --control-highlight: #ffffffe6; /* inset top highlight */
  --control-inner-edge: #00000009; /* inner hairline + top shading */
  --control-menu: #fafafa; /* menus, popovers, toasts */
  --control-muted: #737373; /* placeholder, inactive segment text */
  --control-focus: #737373; /* 2px flush focus outline */
  --control-thumb: #ffffff; /* switch/slider thumb at rest */
  --control-thumb-on: #ffffff; /* thumb on a primary-filled (checked) track */

  /* Internal geometry: controls nested inside a field (steppers, clear buttons, chips, addon
     buttons). Not steps on the 30/38/46 scale — they are the field height minus its inset, so a
     theme that changes the heights moves them too. A theme that sets the heights on part of a page
     sets these there as well: computed here, they follow only the heights on :root. */
  --control-inset: calc(var(--control-h) - 8px); /* 30px inside a 38px field (3px inset + 1px border) */
  --control-inset-sm: calc(var(--control-h-sm) - 6px); /* 24px inside a 30px dense field */

  /* ── Material: fields (recessed) ──────────────────────────── */
  --field-surface: #ffffff;
  --field-edge: #d4d4d4;
  --field-inset: #00000009;

  /* ── Material: primary (layered, not flat) ────────────────── */
  --primary-fill: #292929;
  --primary-fill-hover: #383838;
  --primary-fill-pressed: #232323; /* the primary held down: a step below rest */
  --primary-text: #fafafa;
  --primary-text-shadow: 0 1px 1px #0003;
  --primary-shadow:
    0 4px 4px #2a2a2a33, 0 0 0 1px #0e0e0e, inset 0 4px 6px #fff3, inset 0 0 0 1px #ffffff26,
    inset 0 -8px 14px #00000026;
  /* Pressed: the same five layers as --primary-shadow, in the same order, so a press animates
     (lists that do not line up swap at once): the drop shadow and the bottom shading fade out,
     the top light turns into a dark inset. */
  --primary-shadow-pressed:
    0 0 0 #2a2a2a00, 0 0 0 1px #0e0e0e, inset 0 2px 6px #0000004d, inset 0 0 0 1px #ffffff1a,
    inset 0 -8px 14px #00000000;

  /* ── Drawing: grids, guides, light ────────────────────────── */
  --grid-line: #0a0a0a0f;
  --grid-bright: #0a0a0a42;
  --guide: #0a0a0a29;
  --ink-ghost: #0a0a0a14;
  --glow: #fffffff2;
  --grain-opacity: 0.35;
  /* The page ground's light and grain, drawn by brand.css (zon.sh's look) and by the bars that
     stand on the ground (surface-page, SiteHeader, BottomNav). Off here: without brand.css the
     ground is plain --background. brand.css sets them in each theme. */
  --page-glow: transparent;
  /* Overlay and screen vanish on a light ground: the page grain multiplies there instead. */
  --page-grain-blend: multiply;
  --page-grain-opacity: 0;
  --page-grain-screen: 0;
  /* The page ground as one flat colour: what zon.sh's grain over --background averages to. The
     browser's own bars take it (theme-color, kept in step by themeScript and ThemeProvider), and
     with brand.css so does whatever of the page the browser shows past its edges. Re-measure
     when the background or the grain changes. */
  --page-tone: #f9f9f9;

  /* ── Isometric illustrations (<Illustration name="iso/…">) ───────────── */

  /* ── Data ─────────────────────────────────────────────────── */
  --chart-1: oklch(0.205 0 0);
  --chart-2: oklch(0.38 0 0);
  --chart-3: oklch(0.52 0 0);
  --chart-4: oklch(0.66 0 0);
  --chart-5: oklch(0.8 0 0);

  /* ── Type ─────────────────────────────────────────────────── */
  /* Each face's fallback is sized to it (fonts.css): text holds still when Licht arrives. */
  --font-heading: "Licht", "Licht Fallback", "Iowan Old Style", Georgia, serif;
  --font-body: "Licht Sans", "Licht Sans Fallback", ui-sans-serif, system-ui, sans-serif;
  --font-mono: "Licht Mono", "Licht Mono Fallback", ui-monospace, "SF Mono", monospace;

  /* ── Geometry ─────────────────────────────────────────────── */
  --radius-button: 12px; /* text buttons, menus, toasts, nav rows, panels */
  --radius-control: 10px; /* inputs, textareas, select triggers */
  --radius-item: 7px; /* select/menu items, segments, tags, swatches */
  --radius-checkbox: 5px;
  --radius-card: 20px; /* objects: cards, tables, form panels */
  --radius-region: 0px; /* regions are square */

  --control-h-sm: 30px; /* dense */
  --control-h: 38px; /* default */
  --control-h-lg: 46px; /* prominent */
  --icon-button: calc(var(--control-h) - 2px); /* the round icon button, 2px under the default height: 36px */

  /* ── Control parts ────────────────────────────────────────── */
  /* The fixed sizes of the small parts: zon's values, kept out of --density (a tick box or a key
     cap stays the size the eye and the finger know). The tracks and the scroll thumb are the
     exception: they were Tailwind steps and still scale with --density, from these values. A
     theme can set any of them; theme.md lists them. */
  --focus-width: 2px; /* every focus outline */
  --check-size: 18px; /* checkbox and radio */
  --touch-target: 44px; /* the least a finger hits on a coarse pointer (`touch-target`) */
  --switch-w: 38px; /* switch track */
  --switch-h: 22px;
  --switch-thumb: 18px; /* its thumb; pressed, it stretches 7px */
  --slider-thumb: 18px; /* slider, media scrubber and colour picker handles */
  --track-h: calc(var(--zon-spacing) * 1.5); /* 6px: slider, progress and meter tracks (× --density) */
  --badge-h-sm: 16px; /* badge, size sm */
  --badge-h: 20px; /* badge, default size */
  --kbd-h: 20px; /* key cap */
  --tag-h: 22px;
  --scroll-thumb: var(--zon-spacing); /* 4px: the ScrollArea thumb (× --density) */
  --hairline-opacity: 60%; /* a component's hairline rule: --border at this strength */
  --card-space: 24px; /* surface-card padding: on a phone, */
  --card-space-sm: 32px; /* from 40rem */
  --card-space-md: 40px; /* and from 48rem */
  --drag-lift: 1.02; /* the scale of a dragged item */

  --container: 80rem;
  --gutter: 24px;
  --section-pad: clamp(3.5rem, 7vw, 7rem);

  /* ── Motion (docs/motion.md) ──────────────────────────────── */
  /* Entering, leaving and colour: a strong ease-out, quick to start. */
  --ease: cubic-bezier(0.16, 1, 0.3, 1);
  /* What travels under the pointer's eye and lands softly: the gliding indicators, a height that
     opens, a value that follows the pointer. A milder ease-out, so a long glide does not jump. */
  --ease-glide: cubic-bezier(0.33, 1, 0.68, 1);
  /* A move the interface makes from A to B on its own, and loops: ease in and out. */
  --ease-move: cubic-bezier(0.77, 0, 0.175, 1);
  /* A small mark that lands with a little give: overshoots its size, then settles (a stepper's
     check, BottomNav's icon springing back). Only for a mark a few pixels across. */
  --ease-pop: cubic-bezier(0.34, 1.56, 0.64, 1);
  /* Something going away that nobody is watching (a bar sliding off as the page scrolls): starts
     gently and goes. Never on something someone did. */
  --ease-in: cubic-bezier(0.32, 0, 0.67, 0);
  --duration: 150ms;
  /* Every gliding indicator, one speed. */
  --duration-glide: calc(var(--duration) * 1.6);
  /* Leaving is quicker than arriving. */
  --duration-exit: calc(var(--duration) * 0.7);
  /* Opacity and colour only: kept under reduced motion, which drops movement, not every change. */
  --duration-fade: 150ms;
  --duration-reveal: 420ms;
  /* Decoration's long settle: which part of an illustration is lit, the blueprint's light under
     the pointer. Never for anything that answers an action. */
  --duration-settle: 700ms;

  /* ── The zon mark ─────────────────────────────────────────── */
  /* One flat colour: the ink of zon.sh/logo-ink.svg here, the light of logo.svg on dark grounds. */
  --logo: #141414;
}

:root {
  /* How dense the whole interface is: 1 is zon's, a theme sets it with its control heights (0.79 for
     30px controls, 1.21 for 46px). The library's parts scale their padding, gaps and Tailwind sizes
     by it, and the type by half as much (--type) — see core.css. Your own layout keeps Tailwind's
     step, captured here as --zon-spacing before the parts redefine it. */
  --density: 1;
  --type: calc(1 + (var(--density) - 1) / 2);
  --space: min(var(--density), var(--type));
  --zon-spacing: var(--spacing, 0.25rem);
}

/* The primary's edges, from its fill: zon's grey fill gives the values above, a coloured one
   (a theme's own --primary-fill) an outer line and highlights in its own hue, never a grey or white
   ring around it. Behind @supports: a browser without relative colours would drop the shadow. */
@supports (color: oklch(from red l c h)) {
  :root,
  .theme-light {
    --primary-shadow:
      0 4px 4px #2a2a2a33, 0 0 0 1px oklch(from var(--primary-fill) min(l, 0.2) c h), inset 0 4px 6px #fff3,
      inset 0 0 0 1px #ffffff26, inset 0 -8px 14px #00000026;
    --primary-shadow-pressed:
      0 0 0 #2a2a2a00, 0 0 0 1px oklch(from var(--primary-fill) min(l, 0.2) c h), inset 0 2px 6px #0000004d,
      inset 0 0 0 1px #ffffff1a, inset 0 -8px 14px #00000000;
  }
}

/* A night region (.theme-night, below) takes every dark token too, then deepens the ground and
   inks; otherwise a primary, a card or a chart inside it on a light page would keep light values. */
.dark,
[data-theme="dark"],
.theme-dark,
.theme-night {
  color-scheme: dark;

  --background: oklch(0.07 0 0);
  --foreground: oklch(0.985 0 0);
  --foreground-soft: oklch(0.75 0 0);
  --muted-foreground: oklch(0.66 0 0);
  --card: oklch(0.115 0 0);
  --card-foreground: oklch(0.985 0 0);
  --popover: oklch(0.115 0 0);
  --popover-foreground: oklch(0.985 0 0);
  --primary: oklch(0.985 0 0);
  --primary-foreground: oklch(0.145 0 0);
  --secondary: oklch(0.16 0 0);
  --secondary-foreground: oklch(0.985 0 0);
  --muted: oklch(0.155 0 0);
  --accent: oklch(0.18 0 0);
  --accent-foreground: oklch(0.985 0 0);
  --destructive: oklch(0.704 0.191 22.216);
  --success: oklch(0.76 0.16 152);
  --status-glow: 18%;
  --warning: oklch(0.78 0.15 75);
  --info: oklch(0.74 0.14 245);
  --tone-blue: oklch(0.74 0.14 245);
  --tone-aqua: oklch(0.78 0.12 195);
  --tone-violet: oklch(0.75 0.15 300);
  --tone-magenta: oklch(0.74 0.18 340);
  --tone-orange: oklch(0.76 0.15 50);
  --tone-lime: oklch(0.8 0.16 130);
  --border: oklch(1 0 0 / 10%);
  --input: oklch(1 0 0 / 14%);
  --ring: oklch(0.556 0 0);

  --control-surface: #1e1e1e;
  --control-hover: #2a2a2a;
  --control-pressed: #1e1e1e;
  --control-edge: #000000a6;
  --control-highlight: #ffffff1a;
  --control-inner-edge: #ffffff0f;
  --control-menu: #1e1e1e;
  --control-muted: #a3a3a3;
  --control-focus: #999999;
  --control-thumb: #8f8f8f; /* light enough to read on the #161616 track */
  --control-thumb-on: #1c1c1c; /* dark thumb on the near-white checked track */

  --field-surface: #161616;
  --field-edge: #393939;
  --field-inset: #00000038;

  /* The dark primary mirrors the light one by perceived contrast (OKLab L), not by inverting
   * colours: the fill sits as far from the page as #292929 does in light mode, and leaves the
   * white glow and rim the same headroom to read (+0.16 / +0.14 L). A fill near white (#ededed)
   * left them nowhere to go and the button went flat. Hover brightens only a little, for the
   * same reason. */
  --primary-fill: #cbcbcb;
  --primary-fill-hover: #d5d5d5;
  --primary-fill-pressed: #b9b9b9;
  --primary-text: #171717;
  --primary-text-shadow: 0 1px 0 #ffffffb3;
  --primary-shadow:
    0 4px 4px #00000073, 0 0 0 1px #000000, inset 0 4px 7px #ffffff, inset 0 0 0 1px #ffffffe6,
    inset 0 -8px 14px #0000000b;
  --primary-shadow-pressed:
    0 0 0 #00000000, 0 0 0 1px #000000, inset 0 2px 6px #00000059, inset 0 0 0 1px #ffffff66,
    inset 0 -8px 14px #00000000;

  --grid-line: #ffffff0d;
  --grid-bright: #ffffff38;
  --guide: #ffffff29;
  --ink-ghost: #ffffff12;
  --glow: #ffffff1f;
  --grain-opacity: 0.55;
  --page-grain-blend: overlay;
  --page-tone: #141414;

  /* re-declared so var(--background) resolves inside dark regions, not at :root */

  --chart-1: oklch(0.985 0 0);
  --chart-2: oklch(0.8 0 0);
  --chart-3: oklch(0.66 0 0);
  --chart-4: oklch(0.52 0 0);
  --chart-5: oklch(0.38 0 0);

  --logo: #f6f6f4;
}

@supports (color: oklch(from red l c h)) {
  .dark,
  [data-theme="dark"],
  .theme-dark,
  .theme-night {
    --primary-shadow:
      0 4px 4px #00000073, 0 0 0 1px #000000,
      inset 0 4px 7px oklch(from var(--primary-fill) calc(l + 0.17) calc(c * 0.8) h),
      inset 0 0 0 1px oklch(from var(--primary-fill) calc(l + 0.17) calc(c * 0.8) h / 0.9),
      inset 0 -8px 14px #0000000b;
    --primary-shadow-pressed:
      0 0 0 #00000000, 0 0 0 1px #000000, inset 0 2px 6px #00000059,
      inset 0 0 0 1px oklch(from var(--primary-fill-pressed) calc(l + 0.1) calc(c * 0.8) h),
      inset 0 -8px 14px #00000000;
  }
}

/* Night: the deepest ground, for a closing section on a marketing page and dark specimen sheets. On top of the dark
   tokens; later in the file, so these win. */
.theme-night {
  color-scheme: dark;
  --background: #040404;
  --destructive: oklch(0.704 0.191 22.216);
  --success: oklch(0.76 0.16 152);
  --warning: oklch(0.78 0.15 75);
  --info: oklch(0.74 0.14 245);
  --tone-blue: oklch(0.74 0.14 245);
  --tone-aqua: oklch(0.78 0.12 195);
  --tone-violet: oklch(0.75 0.15 300);
  --tone-magenta: oklch(0.74 0.18 340);
  --tone-orange: oklch(0.76 0.15 50);
  --tone-lime: oklch(0.8 0.16 130);
  --foreground: #fafafa;
  --foreground-soft: #aeaeae;
  --muted-foreground: #929292;
  --border: #ffffff1a;
  --control-surface: #1e1e1e;
  --control-hover: #2a2a2a;
  --control-pressed: #1e1e1e;
  --control-edge: #000000a6;
  --control-highlight: #ffffff1a;
  --control-inner-edge: #ffffff0f;
  --control-focus: #999999;
  --control-thumb: #8f8f8f;
  --control-thumb-on: #1c1c1c;
  --field-surface: #161616;
  --field-edge: #393939;
  --field-inset: #00000038;
  --grid-line: #ffffff0d;
  --grid-bright: #ffffff38;
  --guide: #ffffff29;
  /* Lower than dark: on a #040404 ground the default reads as grey static. */
  --grain-opacity: 0.3;
  --page-grain-blend: overlay;
  --page-tone: #0f0f0f;

  --logo: #f6f6f4;
}

/* .theme-light sets the durations again, so a forced light scope is named here too. */
@media (prefers-reduced-motion: reduce) {
  :root,
  .theme-light {
    --duration: 0ms;
    --duration-glide: 0ms;
    --duration-exit: 0ms;
    --duration-reveal: 0ms;
    --duration-settle: 0ms;
    /* --duration-fade stays: a fade is not movement, and things should not pop in and out. */
  }
}
```

## material.css

```css
/*
 * The zon material, as Tailwind utilities.
 *
 * Every interactive or enclosing surface uses one of these. Do not invent flat fills:
 *   material-primary  — the layered dark (light mode) / light (dark mode) primary button
 *   material-raised   — secondary buttons, nav rows, tabs, active segments, hoverable rows
 *   material-field    — recessed inputs, textareas, select triggers, tracks
 *   material-menu     — popups: menus, select lists, popovers, toasts, tooltips
 *   surface-container — regions: square, bordered, 160° gradient, inset highlight
 *   surface-card      — objects: the container material + 20px radius + padding + soft lift
 *   surface-page      — the page ground for a sticky bar content scrolls under (with brand.css,
 *                       its grain and light too)
 *   touch-target      — a 44px tap area around a small control on a touch screen, nothing drawn
 *   press-shade       — the press of a flat row or tile: a shade of its ink on pointer-down
 *
 * State hooks are shared: Base UI's data attributes (data-pressed, data-highlighted,
 * data-popup-open, data-active, data-selected) and ARIA (aria-current, aria-pressed).
 */

/* ── Focus ─────────────────────────────────────────────────────────────────── */

@utility focus-ring {
  &:focus-visible {
    outline: var(--focus-width) solid var(--control-focus);
    outline-offset: 0;
  }
}

/* ── Touch target ──────────────────────────────────────────────────────────── */

/*
 * The fixed geometry draws controls under 44px — a 30px icon button, an 18px checkbox, a slider
 * thumb. On a coarse pointer (a finger) `touch-target` widens what a tap hits to at least 44 ×
 * 44px, centred on the control, with nothing drawn: an invisible ::before that the press lands on.
 * A control already 44px or more keeps its own box. The control becomes the containing block
 * (position: relative, from the base layer below, so `absolute`, `fixed` or `sticky` on the
 * control still win); the area may reach past a neighbour, and the later one in the page takes a
 * tap where two areas overlap. Use it on small, isolated controls; a grid of cells (calendar
 * days) already tiles its area.
 */
@utility touch-target {
  @media (pointer: coarse) {
    &::before {
      content: "";
      position: absolute;
      top: 50%;
      left: 50%;
      width: max(100%, var(--touch-target));
      height: max(100%, var(--touch-target));
      translate: -50% -50%;
    }
  }
}

@layer base {
  @media (pointer: coarse) {
    :where(.touch-target) {
      position: relative;
    }
  }
}

/*
 * The button materials end their transition list with --material-motion, a slot for what else a
 * part animates (a collapsible Button's padding and corners). Its fallback is a no-op. The press
 * states repeat it, so a press never cuts a fold short.
 */

/* ── Press shade ───────────────────────────────────────────────────────────── */

/*
 * The press of a flat surface that has no material of its own to sink: a list row, an action
 * sheet's choice, a swipe action's tile. Pressed, a shade of the ink comes over it in 90ms (0.6 ×
 * --duration-fade) and eases off over 255ms (1.7 ×) when let go, as the materials do; a press that
 * moves (a scroll, a swipe) lets go at once. It answers a button's `:active` and `data-pressing`, which
 * lib/press.ts sets the moment a finger lands on an element marked `data-press` — before the
 * browser is sure it is not a scroll — and takes away when it moves. Colour only, so it stays
 * under reduced motion. The shade is drawn on ::after, over the surface and under nothing, so the
 * element's own fill, tint and transitions are left alone; give the element a position.
 */
@utility press-shade {
  -webkit-tap-highlight-color: transparent;

  &::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    /* The surface's own ink, faint: a grey row darkens, a red tile deepens its red. */
    background-color: var(--press-shade, color-mix(in oklab, currentColor 10%, transparent));
    opacity: 0;
    transition: opacity calc(var(--duration-fade) * 1.7) var(--ease-glide);
  }
  /* :active only on the control itself: a row's :active would light it for a button inside. */
  &:not(:disabled, [data-disabled], [aria-disabled="true"]):is(
      :is(button, a[href]):active,
      [data-pressing]
    )::after {
    opacity: 1;
    transition-duration: calc(var(--duration-fade) * 0.6);
  }
  &[data-press-cancel]:not([data-pressing])::after {
    transition-duration: 0s;
  }
}

/* ── Primary ───────────────────────────────────────────────────────────────── */

@utility material-primary {
  color: var(--design-primary-text, var(--primary-text));
  text-shadow: var(--primary-text-shadow);
  background-color: var(--design-primary-bg, var(--primary-fill));
  background-image: var(--design-primary-image, linear-gradient(#ffffff0f, transparent 55%));
  border: var(--design-primary-edge-width, 1px) var(--design-edge-style, solid) var(--design-primary-border, transparent);
  corner-shape: var(--design-corner-shape, round);
  box-shadow: var(--design-primary-shadow, var(--primary-shadow));
  /* A press sinks in fast and rises back gently: the release eases over longer, on a softer curve
     than the brand ease, so even a quick click is seen to press and settle. Fill and shadow are
     fades (--duration-fade), so reduced motion keeps them: the press still shows. */
  transition:
    background-color calc(var(--duration-fade) * 1.7) var(--ease-glide),
    color var(--duration-fade) var(--ease),
    box-shadow calc(var(--duration-fade) * 1.7) var(--ease-glide),
    translate calc(var(--duration-fade) * 1.7) var(--ease-glide),
    scale calc(var(--duration-fade) * 1.7) var(--ease-glide),
    var(--material-motion, padding 0s);

  @media (hover: hover) {
    &:not(:disabled, [data-disabled]):hover {
      background-color: var(--design-primary-bg-hover, var(--primary-fill-hover));
    }
  }
  &:not(:disabled, [data-disabled]):is(:active, [data-pressing]),
  &[data-pressed] {
    /* Pressed, the key goes down: its fill dips darker and the inset shadow takes the edge. */
    color: var(--design-primary-text-pressed, var(--primary-text));
    background-color: var(--design-primary-bg-pressed, var(--primary-fill-pressed));
    box-shadow: var(--design-primary-shadow-pressed, var(--primary-shadow-pressed));
    transition:
      background-color calc(var(--duration-fade) * 0.6) var(--ease-glide),
      color var(--duration-fade) var(--ease),
      box-shadow calc(var(--duration-fade) * 0.6) var(--ease-glide),
      translate calc(var(--duration-fade) * 0.6) var(--ease-glide),
      scale calc(var(--duration-fade) * 0.6) var(--ease-glide),
      var(--material-motion, padding 0s);
    /* A design's press may also move the key: it sinks along its shadow, or squashes. Movement,
       so reduced motion drops it and keeps the fill and the shadow. */
    @media (prefers-reduced-motion: no-preference) {
      translate: var(--design-press-translate, none);
      scale: var(--design-press-scale, none);
    }
  }
}

/* ── Raised (secondary) ────────────────────────────────────────────────────── */

@utility material-raised {
  color: var(--foreground);
  background-color: var(--design-raised-bg, var(--control-surface));
  background-image: var(--design-raised-image, linear-gradient(180deg, var(--control-inner-edge), transparent));
  border: var(--design-raised-edge-width, 1px) var(--design-edge-style, solid) var(--design-raised-border, transparent);
  corner-shape: var(--design-corner-shape, round);
  box-shadow: var(
    --design-raised-shadow,
    0 0 0 1px var(--control-edge),
    inset 0 1px 0 var(--control-highlight),
    inset 0 0 0 1px var(--control-inner-edge)
  );
  /* A press sinks in fast and rises back gently: the release eases over longer, on a softer curve
     than the brand ease, so even a quick click is seen to press and settle. Fill and shadow are
     fades (--duration-fade), so reduced motion keeps them: the press still shows. */
  transition:
    background-color calc(var(--duration-fade) * 1.7) var(--ease-glide),
    color var(--duration-fade) var(--ease),
    box-shadow calc(var(--duration-fade) * 1.7) var(--ease-glide),
    translate calc(var(--duration-fade) * 1.7) var(--ease-glide),
    scale calc(var(--duration-fade) * 1.7) var(--ease-glide),
    var(--material-motion, padding 0s);

  @media (hover: hover) {
    &:not(:disabled, [data-disabled]):hover {
      background-color: var(--design-raised-bg-hover, var(--control-hover));
    }
  }
  &:not(:disabled, [data-disabled]):is(:active, [data-pressing]) {
    /* Pressed, the key goes down: a darker fill and a deeper inset, visible on a dark ground too. */
    color: var(--design-raised-text-pressed, var(--foreground));
    background-color: var(--design-raised-bg-pressed, var(--control-pressed));
    box-shadow: var(
      --design-raised-shadow-pressed,
      0 0 0 1px var(--control-edge),
      inset 0 2px 6px #00000047,
      inset 0 0 0 1px var(--control-inner-edge)
    );
    transition:
      background-color calc(var(--duration-fade) * 0.6) var(--ease-glide),
      color var(--duration-fade) var(--ease),
      box-shadow calc(var(--duration-fade) * 0.6) var(--ease-glide),
      translate calc(var(--duration-fade) * 0.6) var(--ease-glide),
      scale calc(var(--duration-fade) * 0.6) var(--ease-glide),
      var(--material-motion, padding 0s);
    /* A design's press may also move the key: it sinks along its shadow, or squashes. Movement,
       so reduced motion drops it and keeps the fill and the shadow. */
    @media (prefers-reduced-motion: no-preference) {
      translate: var(--design-press-translate, none);
      scale: var(--design-press-scale, none);
    }
  }
  &[data-popup-open] {
    background-color: var(--design-raised-bg-hover, var(--control-hover));
  }
}

/*
 * Lift-on-interaction: a row that is flat at rest and takes the raised treatment when
 * hovered, highlighted or current (nav rows, sidebar items, menu items, glyph cells).
 */
@utility material-row {
  color: var(--foreground-soft);
  border: 1px solid transparent;
  background-color: transparent;
  transition:
    background-color var(--duration-fade) var(--ease),
    color var(--duration-fade) var(--ease),
    box-shadow var(--duration-fade) var(--ease),
    var(--material-motion, padding 0s);

  @media (hover: hover) {
    &:not(:disabled, [data-disabled]):hover {
      color: var(--foreground);
      background-color: var(--design-row-hover-bg, var(--control-hover));
      background-image: var(--design-row-hover-image, linear-gradient(180deg, var(--control-inner-edge), transparent));
      box-shadow: var(
        --design-row-hover-shadow,
        0 0 0 1px var(--control-edge),
        inset 0 1px 0 var(--control-highlight),
        inset 0 0 0 1px var(--control-inner-edge)
      );
    }
  }
  &[data-highlighted],
  &[data-current],
  &[data-active],
  &[aria-current="page"],
  &[aria-current="true"] {
    color: var(--foreground);
    background-color: var(--design-row-current-bg, var(--control-hover));
    background-image: var(--design-row-current-image, linear-gradient(180deg, var(--control-inner-edge), transparent));
    box-shadow: var(
      --design-row-current-shadow,
      0 0 0 1px var(--control-edge),
      inset 0 1px 0 var(--control-highlight),
      inset 0 0 0 1px var(--control-inner-edge)
    );
  }
  /* Pressed, a row answers on pointer-down, as a button does: the fill a step below hover, sinking
     in fast. */
  &:not(:disabled, [data-disabled]):is(:active, [data-pressing]) {
    color: var(--foreground);
    background-color: var(--design-row-pressed-bg, var(--control-pressed));
    transition:
      background-color calc(var(--duration-fade) * 0.6) var(--ease-glide),
      color var(--duration-fade) var(--ease),
      box-shadow calc(var(--duration-fade) * 0.6) var(--ease-glide),
      var(--material-motion, padding 0s);
  }
}

/* ── Field (recessed) ──────────────────────────────────────────────────────── */

@utility material-field {
  color: var(--foreground);
  background-color: var(--design-field-bg, var(--field-surface));
  background-image: var(--design-field-image, linear-gradient(180deg, var(--field-inset), transparent 12px));
  border: var(--design-field-edge-width, 1px) var(--design-edge-style, solid) var(--design-field-border, var(--field-edge));
  corner-shape: var(--design-corner-shape, round);
  box-shadow: var(--design-field-shadow, inset 0 1px 2px var(--field-inset), 0 1px 0 var(--control-highlight));
  transition:
    border-color var(--duration-fade) var(--ease),
    box-shadow var(--duration-fade) var(--ease),
    background-color var(--duration-fade) var(--ease);

  /* Focus is a softer edge, not a ring: a focused text field — or a field holding one — and an
     open select take a border halfway to --control-focus. A field that is a button (a select's
     trigger, a native select) also keeps the 2px ring for keyboard focus, which a click never
     shows. A field marked invalid keeps its red edge. */
  &:is(:is(input, textarea):focus, :has(:is(input, textarea):focus), [data-popup-open]):not(
      [data-invalid],
      [aria-invalid="true"]
    ) {
    border-color: var(--design-field-focus-border, color-mix(in oklab, var(--field-edge), var(--control-focus)));
  }
  &:is(input, textarea):focus-visible {
    outline: none;
  }
  &:not(input, textarea):focus-visible {
    outline: var(--focus-width) solid var(--control-focus);
    outline-offset: 0;
  }
  &[data-invalid],
  &[aria-invalid="true"] {
    border-color: var(--destructive);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--destructive) 18%, transparent);
  }
  &[data-disabled],
  &:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
  /* Read-only is quieter than editable, and not dimmed like disabled: the field is no longer
     recessed — no fill, no inset — and its text takes the softer ink, inside the same edge. It
     can still be focused, selected and copied, so it keeps the focus edge. */
  &:is(input, textarea)[readonly],
  &[data-readonly],
  &:has(> :is(input, textarea)[readonly]) {
    color: var(--foreground-soft);
    background-color: transparent;
    background-image: none;
    box-shadow: none;
    cursor: default;
  }
  &::placeholder {
    color: var(--control-muted);
  }
}

/* ── Check (tick boxes, radios, switches) ──────────────────────────────────── */

/*
 * The recessed box of a checkbox, a radio and a switch's track, before they are on. In zon it is
 * the field; a design that draws fields as soft fills keeps an edge here, so the box still stands
 * out at 3:1 from the page (WCAG 1.4.11). A check takes the field's design unless its design names
 * the check.
 */
@utility material-check {
  color: var(--foreground);
  background-color: var(--design-check-bg, var(--design-field-bg, var(--field-surface)));
  background-image: var(
    --design-check-image,
    var(--design-field-image, linear-gradient(180deg, var(--field-inset), transparent 12px))
  );
  border: 1px solid var(--design-check-border, var(--design-field-border, var(--field-edge)));
  box-shadow: var(
    --design-check-shadow,
    var(--design-field-shadow, inset 0 1px 2px var(--field-inset), 0 1px 0 var(--control-highlight))
  );
  transition:
    border-color var(--duration-fade) var(--ease),
    box-shadow var(--duration-fade) var(--ease),
    background-color var(--duration-fade) var(--ease);

  &:focus-visible {
    outline: var(--focus-width) solid var(--control-focus);
    outline-offset: 0;
  }
  &[data-invalid],
  &[aria-invalid="true"] {
    border-color: var(--destructive);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--destructive) 18%, transparent);
  }
  &[data-disabled],
  &:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
  /* Read-only, as a field: no fill and no inset, inside the same edge. */
  &[data-readonly] {
    color: var(--foreground-soft);
    background-color: transparent;
    background-image: none;
    box-shadow: none;
    cursor: default;
  }
}

/*
 * The raised material at rest only, for a part whose hover must not fill (a Toggle: a hover fill
 * would read as "on"). It takes the raised design.
 */
@utility material-key {
  background-color: var(--design-raised-bg, var(--control-surface));
  background-image: var(
    --design-raised-image,
    linear-gradient(to bottom in oklab, var(--control-inner-edge) 0%, transparent 100%)
  );
  box-shadow: var(
    --design-raised-shadow,
    0 0 0 1px var(--control-edge),
    inset 0 1px 0 var(--control-highlight),
    inset 0 0 0 1px var(--control-inner-edge)
  );
}

/*
 * A keycap: a small raised part that isn't pressed — a keyboard key, a raised tag or badge, a
 * resize grip, a message's avatar. The raised button's fill and light, with the key's own edge
 * (`shadow-key`: lit on top, a rim below), so a design reaches it as it reaches a button.
 */
@utility material-keycap {
  @apply material-face;
  box-shadow: var(--shadow-key);
}

/* A small lifted part with the raised edge (`shadow-raised`): a chip, an icon's well, raised media. */
@utility material-lifted {
  @apply material-face;
  box-shadow: var(--shadow-raised);
}

/* The face alone — the raised fill and its light — for a part that draws its own edge (a slider's
   thumb with `shadow-thumb`, an avatar's disc with its ring). */
@utility material-face {
  background-color: var(--design-raised-bg, var(--control-surface));
  background-image: var(
    --design-raised-image,
    linear-gradient(to bottom in oklab, var(--control-inner-edge) 0%, transparent 100%)
  );
}

/* ── Track and selected (segmented controls) ───────────────────────────────── */

/*
 * The track a row of segments sits in (ToggleGroup, Tabs' track, a capsule RadioGroup), and the
 * segment that is chosen in it. In zon the track is the recessed field and the chosen segment is
 * raised; a design may make the track nothing and the chosen segment a soft fill. A track takes
 * the field's design unless its design names the track.
 */
@utility material-track {
  background-color: var(--design-track-bg, var(--design-field-bg, var(--field-surface)));
  background-image: var(
    --design-track-image,
    var(--design-field-image, linear-gradient(180deg, var(--field-inset), transparent 12px))
  );
  border: 1px solid var(--design-track-border, var(--design-field-border, var(--field-edge)));
  box-shadow: var(
    --design-track-shadow,
    var(--design-field-shadow, inset 0 1px 2px var(--field-inset), 0 1px 0 var(--control-highlight))
  );
  transition:
    border-color var(--duration-fade) var(--ease),
    box-shadow var(--duration-fade) var(--ease),
    background-color var(--duration-fade) var(--ease);

  &[data-disabled],
  &:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }
}

@utility material-selected {
  background-color: var(--design-selected-bg, var(--control-surface));
  background-image: var(--design-selected-image, linear-gradient(to bottom in oklab, var(--control-inner-edge) 0%, transparent 100%));
  box-shadow: var(
    --design-selected-shadow,
    0 0 0 1px var(--control-edge),
    inset 0 1px 0 var(--control-highlight),
    inset 0 0 0 1px var(--control-inner-edge)
  );
}

/* ── Menu / popup ──────────────────────────────────────────────────────────── */

@utility material-menu {
  color: var(--foreground);
  background-color: var(--design-menu-bg, var(--control-menu));
  border: 1px solid var(--design-menu-border, var(--field-edge));
  box-shadow: var(
    --design-menu-shadow,
    0 0 0 1px var(--control-edge),
    inset 0 1px 0 var(--control-highlight),
    0 12px 32px #0003,
    0 2px 6px #0000001a
  );
  backdrop-filter: var(--design-menu-backdrop,);
}

/* ── Surfaces ──────────────────────────────────────────────────────────────── */

@utility surface-container {
  border: 1px solid var(--design-container-border, var(--field-edge));
  background: var(--design-container-bg, linear-gradient(160deg, var(--control-surface), var(--field-surface) 55%));
  box-shadow: var(--design-container-shadow, inset 0 1px 0 var(--control-highlight));
}

/* The page ground itself — --background, and with brand.css the faint light from above and the
   two grain layers, fixed to the viewport so they line up with the page's — for a bar that content
   scrolls under: an app shell's sticky header, a sticky toolbar or footer. `bg-background` alone
   is the ground without its grain and light, a visibly darker band in dark mode under brand.css.
   The grain is drawn by ::before and ::after, so the element must be positioned (sticky, fixed,
   relative). Without brand.css the light and grain tokens are off, and it is plain --background. */
@utility surface-page {
  isolation: isolate;
  background-color: var(--background);
  background-image: radial-gradient(110% 65% at 50% -10%, var(--page-glow), transparent 60%);
  background-attachment: fixed;

  &::before,
  &::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
    background-image: var(--grain-noise);
    background-size: 200px auto;
    background-attachment: fixed;
  }
  &::before {
    mix-blend-mode: var(--page-grain-blend);
    opacity: var(--page-grain-opacity);
  }
  &::after {
    mix-blend-mode: screen;
    opacity: var(--page-grain-screen);
    background-position: 97px 61px;
  }
}

@utility surface-card {
  border: 1px solid var(--design-card-border, var(--field-edge));
  background: var(--design-card-bg, linear-gradient(160deg, var(--control-surface), var(--field-surface) 55%));
  box-shadow: var(--design-card-shadow, inset 0 1px 0 var(--control-highlight), 0 4px 16px #0000000a);
  border-radius: var(--design-radius-card, var(--radius-card));
  /* Padding belongs to the card: --card-space, -sm and -md (24 / 32 / 40), times the theme's
     spacing step (--space: the density, but only half as much above 1), so a dense theme's cards
     are tighter and a spacious one's are not padded out. Set --card-padding (e.g.
     [--card-padding:0]) to override one card, as it is. */
  padding: var(--card-padding, calc(var(--card-space) * var(--space, 1)));

  @media (width >= 40rem) {
    padding: var(--card-padding, calc(var(--card-space-sm) * var(--space, 1)));
  }
  @media (width >= 48rem) {
    padding: var(--card-padding, calc(var(--card-space-md) * var(--space, 1)));
  }
}

/* ── Popup motion (Base UI starting/ending styles) ─────────────────────────── */

@utility popup-motion {
  /* From the trigger (Base UI's --transform-origin; a dialog has none and stays centred), from 97%
     and transparent, never from nothing. Leaving takes 0.7 of arriving. Under reduced motion the
     scale has no time to move and only the fade (--duration-fade) is left. */
  transform-origin: var(--transform-origin);
  transition:
    opacity var(--duration-fade) var(--ease),
    scale var(--duration) var(--ease),
    translate var(--duration) var(--ease);

  &[data-starting-style],
  &[data-ending-style] {
    opacity: 0;
    scale: 0.97;
  }
  &[data-ending-style] {
    transition:
      opacity calc(var(--duration-fade) * 0.7) var(--ease),
      scale var(--duration-exit) var(--ease),
      translate var(--duration-exit) var(--ease);
  }
  &[data-instant] {
    transition: none;
  }
}

/* ── Typography helpers ────────────────────────────────────────────────────── */

/* Licht headlines are Light (300) only. licht ships Licht's heavier cuts too, so the weight
   is set with the family and the browser never makes up a bolder one. `font-heading` gets the same
   weight (merged into Tailwind's font-family utility); a font-weight utility after it still wins,
   so never put one on Licht text. */
@utility font-heading {
  font-weight: 300;
  font-synthesis: none;
}

@utility display {
  font-family: var(--font-heading);
  font-weight: 300;
  font-synthesis: none;
  font-kerning: normal;
  letter-spacing: -0.02em;
  line-height: 1.03;
  text-wrap: balance;
}

@utility eyebrow {
  font-family: var(--font-mono);
  font-size: max(10px, calc(12px * var(--type)));
  line-height: 1.4;
  letter-spacing: 0.18em;
  text-transform: uppercase;
  color: var(--muted-foreground);
}

@utility link {
  color: var(--foreground);
  text-decoration-line: underline;
  text-decoration-color: color-mix(in oklab, var(--foreground) 35%, transparent);
  text-underline-offset: 4px;
  transition: text-decoration-color var(--duration-fade) var(--ease);

  &:hover {
    text-decoration-color: var(--foreground);
  }
}

@utility container-page {
  --container-gutter: 24px;
  width: 100%;
  max-width: var(--container);
  margin-inline: auto;
  /* Never less than the safe area: a phone on its side keeps the column clear of the notch on a
     page that draws under it (viewport-fit=cover). */
  padding-left: max(var(--container-gutter), env(safe-area-inset-left, 0px));
  padding-right: max(var(--container-gutter), env(safe-area-inset-right, 0px));

  @media (width >= 40rem) {
    --container-gutter: 40px;
  }
  @media (width >= 64rem) {
    --container-gutter: 64px;
  }
}

@utility hairline {
  border-top: 1px solid color-mix(in oklab, var(--border) 70%, transparent);
}
```
