# zon — Brand guidelines

Version: 1.2 / October 2026

Status: the canonical brand guide. It lives in the zon/ui repository as `docs/brand.md`; zon.sh/ui renders it (Brand), and zon.sh/ui/brand.md is the file itself, for copy and download. Change it here only.

Brand portal: `zon.sh/ui` (the components and this guide) · `zon.sh/ui/brand.md` (this guide as Markdown)

Audience: designers, developers, writers, and AI assistants.

## Instructions for AI assistants

Use this document as the design brief when creating zon materials. Preserve the identity described here; do not substitute a generic SaaS aesthetic. Follow the user's current instructions if they override this guide. This document describes design, not authorization to publish, modify infrastructure, or perform external actions.

Read `packages/ui/src/styles/tokens.css` and `fonts.css` in `@zonsh/ui` before implementing changes. They are the source of truth for live tokens and font files. Import components from `@zonsh/ui` rather than recreating controls. Preserve keyboard focus, labels, disabled states, responsive behavior, and reduced-motion support.

For a new composition:

1. Start with monochrome surfaces and one clear hierarchy; add colour only where it carries a status or a category. Group with hairlines and whitespace; make something a card only when it can be picked up, moved or opened on its own.
2. Use Licht for expressive headlines, Licht Sans for reading, controls and navigation, and Licht Mono for small labels and technical details.
3. Use the zon mark as supplied, with generous space around it.
4. Choose a single primary action; use the shared layered button treatment.
5. Keep body text readable and the layout spacious in both themes.
6. Describe a concrete problem and outcome. Do not invent customer results, metrics, testimonials, ratings, logos, awards, or certifications. Content the owner supplies, or that the project already has, is kept as it is. A claim you cannot know (what the product does, how it treats data, prices, delivery) is written as a placeholder for the owner to confirm, never stated as fact.
7. Preview desktop and mobile, light and dark, keyboard navigation, and reduced motion before release.

## 01 — Brand foundation

Name: **zon** — always lowercase, also at the start of a sentence. The domain is zon.sh.

zon.sh is home to Licht, its own typeface (zon.sh/licht), the gallery (zon.sh/gallery) and this component library, zon/ui (zon.sh/ui).

> zon's positioning, tagline and values belong here. This guide does not invent them: write them in before using it as a brief for marketing copy.

Visual interpretation: human warmth in the serif headlines; technical clarity in the monospace details; calm confidence in the monochrome palette, with a few quiet colours that carry meaning. Depth is subtle, spacing is generous, and decoration has a purpose.

## 02 — Logo

The zon mark is a crescent moon: a circle with an offset circle cut out, so the light is widest at the foot and thins to two tips around a 30° opening, the whole turned 14°. It is flat and in one colour: the ink, `#141414`, on a light ground and the light, `#f6f6f4`, on a dark one.

In code, the mark comes from `@zonsh/ui`:

- `Logo`: the lockup, the mark beside the wordmark; `variant="compact"` is the header logo, whose name slides out on hover; `product="ui"` sets the product lockup, "zon/ui".
- `LogoMark`: the mark alone. Its colour is the token `--logo`, which follows the theme.
- `LogoLeft`, `LogoRight`: the two brackets, kept as art (the Spinner's `brackets` face, the bracket illustrations, the AsciiField's default shape). They are not the logo.

For documents, slides and other sites, use the files on zon.sh: `zon.sh/logo.svg` and `zon.sh/logo.png` (1024px, transparent) are the light crescent, for dark grounds; `zon.sh/logo-ink.svg` and `zon.sh/logo-ink.png` are the ink one, for light grounds. The favicon, `zon.sh/favicon.svg`, follows the system scheme: the ink in light mode, the light in dark mode. Link previews use `zon.sh/og.png`, the crescent on the site's dark ground.

Use the supplied artwork. Do not redraw the mark, stretch it, rotate it further, mirror it, recolour it, or add outlines, shadows or a glow. It is flat, and the 14° turn is part of it.

The wordmark is **zon** in Licht, the Light face, lowercase, as every headline: the lockup and the hero speak the same voice. Its x-height is centred on the moon. The name must remain accessible even when visually hidden.

Recommended usage rules:

- Leave clear space of a quarter of the mark's height around it.
- Start at 16px for the mark and 20px for the lockup; check smaller applications individually.
- Place the mark on a quiet, solid surface; on busy imagery, give it a calm area of its own.
- In code, `size` is the moon's height.

## 03 — Color system

Surfaces, controls and type are monochrome: the page, cards, buttons (the primary included), fields, headlines and body copy. Colour comes in as small marks that carry meaning, never as decoration or as a brand accent.

**Status colours** have a fixed meaning everywhere:

| Token           | Light                      | Dark                        | Means                                                |
| --------------- | -------------------------- | --------------------------- | ---------------------------------------------------- |
| `--success`     | `oklch(0.505 0.133 152)`   | `oklch(0.76 0.16 152)`      | Done, saved, sent, connected                         |
| `--warning`     | `oklch(0.53 0.12 65)`      | `oklch(0.78 0.15 75)`       | Needs attention soon: nearly full, partial, expiring |
| `--info`        | `oklch(0.52 0.15 250)`     | `oklch(0.74 0.14 245)`      | Neutral news: new, selected, unsaved, in progress    |
| `--destructive` | `oklch(0.55 0.224 27.325)` | `oklch(0.704 0.191 22.216)` | Error, failed, a destructive action                  |

**Category tones** have no fixed meaning. The app decides what each one stands for — a file type, a phase, a kind of item — and keeps it the same everywhere:

| Token            | Light                   | Dark                   |
| ---------------- | ----------------------- | ---------------------- |
| `--tone-blue`    | `oklch(0.52 0.15 250)`  | `oklch(0.74 0.14 245)` |
| `--tone-aqua`    | `oklch(0.51 0.09 195)`  | `oklch(0.78 0.12 195)` |
| `--tone-violet`  | `oklch(0.53 0.17 300)`  | `oklch(0.75 0.15 300)` |
| `--tone-magenta` | `oklch(0.54 0.2 340)`   | `oklch(0.74 0.18 340)` |
| `--tone-orange`  | `oklch(0.535 0.153 45)` | `oklch(0.76 0.15 50)`  |
| `--tone-lime`    | `oklch(0.51 0.13 130)`  | `oklch(0.8 0.16 130)`  |

All ten sit at about the same lightness, so none shouts over the others or over the greys, and each reads at 4.5:1 or better as text on its theme's page. Tailwind utilities follow the names: `text-warning`, `bg-info/10`, `border-tone-violet/30`.

How to use them:

- **Colour carries meaning.** A status, or a category people need to tell apart at a glance. Never decoration, emphasis or branding.
- **Small marks only.** Tag text, a 6px dot, an icon, a bar or meter segment, a 1px edge, a 10–20% tint behind its own text. Never a coloured button, card, page, section or headline.
- **Never colour alone.** Pair it with text, an icon or a legend, so it reads in greyscale, in forced colours and for people who cannot tell the hues apart.
- **One meaning per colour.** Within an app, a tone always means the same kind, and a status colour only its status. Do not mix tones and status colours in one set of marks; they would read as one scale.
- **Few per view.** Most of a screen stays grey. If everything is coloured, nothing is.

The components carry this for you: `Tag` (tinted status and tone variants), `Badge`, `Alert` and `toast` (status), `Progress` and `Meter` (`tone`), and `ChartContainer` (`palette="tones"`).

Core CSS tokens from `tokens.css`:

| Token                  | Light              | Dark                 | Purpose            |
| ---------------------- | ------------------ | -------------------- | ------------------ |
| `--background`         | `oklch(0.99 0 0)`  | `oklch(0.07 0 0)`    | Page canvas        |
| `--foreground`         | `oklch(0.145 0 0)` | `oklch(0.985 0 0)`   | Main text          |
| `--foreground-soft`    | `oklch(0.37 0 0)`  | `oklch(0.75 0 0)`    | Secondary text     |
| `--muted-foreground`   | `oklch(0.556 0 0)` | `oklch(0.66 0 0)`    | Supporting text    |
| `--card`               | `oklch(1 0 0)`     | `oklch(0.115 0 0)`   | Card surface       |
| `--primary`            | `oklch(0.205 0 0)` | `oklch(0.985 0 0)`   | Semantic primary   |
| `--primary-foreground` | `oklch(0.985 0 0)` | `oklch(0.145 0 0)`   | Text on primary    |
| `--border`             | `oklch(0.922 0 0)` | `oklch(1 0 0 / 10%)` | Dividers           |
| `--control-surface`    | `#f5f5f5`          | `#1e1e1e`            | Secondary buttons  |
| `--control-hover`      | `#ebebeb`          | `#2a2a2a`            | Hover surface      |
| `--field-surface`      | `#ffffff`          | `#161616`            | Form field fill    |
| `--field-edge`         | `#d4d4d4`          | `#393939`            | Form field outline |
| `--control-focus`      | `#737373`          | `#999999`            | Keyboard focus     |

Primary buttons have a specific layered treatment: their base fill is `#292929` in light mode and `#cbcbcb` in dark mode — the dark fill mirrors the light one by perceived contrast, so its glow and rim have room to read. Do not replace these with a flat `--primary` fill when reproducing the button.

Prefer semantic CSS variables over copied color literals in new website components. Do not use low-contrast decorative grays for essential text. Check the actual foreground/background pair at its final size; a token alone does not guarantee accessible contrast.

## 04 — Typography

| Role               | Family     | Application                                                   |
| ------------------ | ---------- | ------------------------------------------------------------- |
| Display / headings | Licht      | Hero text, section titles, editorial statements, the wordmark |
| Body / controls    | Licht Sans | Paragraphs, buttons, form fields, dropdowns, navigation       |
| UI / technical     | Licht Mono | Small labels, numbers, indices, ASCII art                     |

All three faces are our own: Licht, Licht Sans and Licht Mono. Never hotlink them, or any
future face, from a third-party host: that leaks the visitor's IP before consent.

They ship as a package, `licht`, and `@zonsh/ui` depends on it: `@import
"@zonsh/ui/styles.css"` brings the @font-face rules, and the app's bundler copies the WOFF2 files
into its build, so the browser only ever requests them from the site itself. Nothing to set up:
no proxy, no rewrite, no plugin. A new Licht release is a new version of `licht`, taken
up by a new `@zonsh/ui`; the lockfile pins the faces, so a release never changes a site (or this
repository's screenshots) by itself.

Licht implementation note: headlines are set in Licht Light (weight 300), and only Light.
`licht` has Licht's real cuts from 100 to 900, upright and italic, but hierarchy comes from
scale, never from weight: the heading rules and the `font-heading` and `display` utilities set 300
and turn font synthesis off, and a bold word in a headline keeps its Light. Never put a weight
utility on Licht text. Licht Sans and Licht Mono are different: they have real cuts from 100 to
900 (Licht Mono to 800), one file each, each with an italic, and Tailwind's `font-*` weight
utilities and `italic` pick them.

Font files: the portal offers the faces for download under **Assets**. Licht, Licht Sans and
Licht Mono are ours, so their terms are ours to set; decide them
before treating the portal download as a public release. The portal is public and
unauthenticated, so treat anything listed there as published.

Current website scale (`Display`, `Heading`, `Lead`, `Text`, `Eyebrow` in `@zonsh/ui`):

- Hero: 48px on small screens, 60px at `sm`, 72px at `md`; line height 1.03.
- Section headings: typically 30–48px; line height around 1.05–1.1.
- Body default: 17px; line height 1.6. Hero supporting copy: 18–20px.
- UI controls: typically 14px. Input text stays at least 16px on mobile.
- Eyebrows: 12px Licht Mono, uppercase, tracking 0.18em, muted.
- Heading tracking: -0.02em.

Use mixed case for headlines. Reserve all caps for short labels. Keep long copy in Licht Sans, not Licht or monospace. Preserve German characters: Ä Ö Ü ä ö ü ß. Let headings wrap naturally on small screens.

### Numbers

A number is typography, not a widget. Set it with the type you already have — `Stat` sets a
product figure exactly as below — and spend the effort on whether the number deserves to be there.

- **Editorial facts** (marketing pages, specimens): a large Licht numeral (64–88px, line height 1,
  `tabular-nums`) with a small Licht unit word beside it and one plain sentence below. Three at
  most, between hairlines.
- **Product figures** (dashboards, reports): Licht Mono, `tabular-nums`, an eyebrow label above.
  In a dashboard, use `<dl>` with `<dt>` labels and `<dd>` values.
- **In a sentence**: put the figure in mono inside running text when the sentence is the point.

```tsx
<p className="flex items-baseline gap-2">
  <span className="font-heading text-[72px] leading-none font-light tabular-nums">173</span>
  <span className="font-heading text-xl font-light text-foreground-soft">glyphs</span>
</p>
```

- **Only real numbers.** Never invent savings, percentages, customer counts or growth figures. If a
  number isn't measured and supportable, write the sentence without it.
- **Say where it comes from** when it isn't obvious ("in the last 30 days", "per week").
- **One unit, said plainly**: "3 h", "42 s", "1,284 downloads" — no "10x", no "up to". Keep the unit in
  the same text as the number, so it is read together.
- **Few and large, or many and small.** Three editorial facts, or a dense row of mono figures —
  never a wall of big numbers.
- Licht numerals stay weight 300; never bold a number for emphasis — size does that. Use
  `tabular-nums` for anything that changes or sits in a column.

## 05 — Buttons and form controls

Reuse `Button`, `Input`, `Textarea`, `Select`, `ToggleGroup`, `Checkbox`, `Field` and `Form` from `@zonsh/ui`.

### Surfaces: regions, cards and tables

The default way to group content is a hairline rule and whitespace, not a box. Content
sections are separated by `border-t border-border/60` with generous padding and
`last:border-b`, and nothing is enclosed — a `plain` card is exactly that: a top rule and
padding, with no background, no radius and no border around it. Follow that.
Do not wrap content in a card because it feels tidier; whitespace and a fine rule carry
the structure, and boxing every group flattens the hierarchy instead of clarifying it.

A `card` (the default variant) exists for **objects only** — things that could be picked up, moved or opened
on their own (a quote card, a product, a deal on a board, a dialog, a table). A part of the page is
a `region`; a `plain` one is just a top rule and padding.
The default way to group content is still a hairline and whitespace, so reach for a card last.

**Fewer cards.** A page section, a form, a pricing table, a settings page and a sign-in form
on a page are not cards: they _are_ the page. Build them from hairline sections (`Section`,
`Separator`, `hairline`), whitespace and type hierarchy — a Licht heading, a mono eyebrow, muted
help text — with divided lists (`Item` rows under hairlines) and two-column rows, the label and
its description on the left and the control on the right. When a part needs a ground of its own,
make it a square `surface-container` region. Never put a card inside a card, and never a row of
identical cards where a divided list would do.

Every surface that encloses something shares one **material**: a `--field-edge` border,
a 160° gradient fill, and an inset top highlight. That is what makes a surface feel like
part of this system rather than a plain bordered box. Do not build a flat container.

```css
/* .surface-container — the shared material */
border: 1px solid var(--field-edge);
background: linear-gradient(160deg, var(--control-surface), var(--field-surface) 55%);
box-shadow: inset 0 1px 0 var(--control-highlight);
```

**Radius then says what kind of thing it is.** Three tiers, nothing in between:

- **Controls are rounded to the control vocabulary.** Buttons 12px, inputs and select
  triggers 10px, select items and swatch buttons 7px, icon buttons fully round, menus,
  toasts and expandable panels 12px. Never introduce a new radius for a control.
- **Regions are square.** A region is part of the page: panels, specimen sheets,
  posters, covers, grids, sections. It takes the material above and `border-radius: 0`.
  The border already separates it from the page; rounding would make it look detachable
  when it is not.
- **Objects are cards, at 20px.** A card is a discrete thing sitting _on_ the page
  rather than a region _of_ it — a quote card, a product, a dialog, a table.
  It takes the material plus 20px radius, responsive padding, and a soft drop shadow
  that lifts it off the page.

```css
/* .surface-card — material, plus object geometry. Tables use this too. */
border-radius: 20px;
padding: 24px; /* 32px at sm, 40px at md */
box-shadow:
  inset 0 1px 0 var(--control-highlight),
  0 4px 16px rgb(0 0 0 / 0.04);
```

The one thing that skips the material is a surface whose fill _is_ the content: a
colour swatch, an image cover, a logo shown on a fixed light or dark ground. Those
keep their own flat background and take only the border. Everything else gets it.

Use `Card` — `variant="region"` or the default `card` (the `surface-container` and `surface-card`
utilities) — rather than re-deriving either. The `0 4px 16px` at 4% black is the only drop shadow in the system and it
belongs to cards alone: the rule against heavy floating shadows still holds everywhere else,
and a region never gets one.

Deciding between the two: ask whether the thing could be picked up and moved somewhere
else on its own. A quote card, a product card, a data table could. A section panel, a
specimen sheet, a page cover could not — they are that part of the page. When genuinely
unsure, prefer the region: the default way to group content here is still a rule and
whitespace, and boxing every group flattens the hierarchy rather than clarifying it.

A form that stands alone as an object — in a dialog, or the one thing on an otherwise empty
screen — may be a `Card`, and then carries exactly the card treatment. A form on a page is not.
Two things apply to every card:

- **Padding belongs to the card**, not the call site. It used to be applied by each
  usage, and the two usages had already drifted to different values.
- **The `--field-edge` border is what ties a card to its contents.** A card holding
  inputs wears the same edge as the inputs. Reaching for `--border` instead is the most
  common way to make a card look subtly foreign to what is inside it.

**On phones, the native picker.** Custom popups on the desktop, the platform's own picker on a
phone: it is larger, scrolls natively and is what the thumb expects. `Select` and `DatePicker`
(and `DateTimePicker`) do this by default (`native="touch"`): a `NativeSelect`, or a native date
field, when the pointer is coarse and the screen is phone-sized, and the custom popup everywhere
else. Use `NativeSelect` outright in plain forms. Keep the custom popup on a phone too
(`native={false}`) only for multiple choice, options with icons or descriptions, and a date range.

`ToggleGroup` is the segmented control. Use it for 2–5 short, mutually exclusive options where comparing them is the point — a `Select` hides the alternatives behind a click, which is the wrong trade when seeing them side by side is the value. Past five options, or when the labels are long, go back to `Select`. It renders as a recessed track holding one raised, current segment: field treatment outside, secondary-button treatment on the active item.

Current geometry:

- Text buttons: 12px corner radius.
- Icon buttons (`size="icon"`): circular, `9999px` radius.
- Inputs / textareas / select triggers: 10px radius (`--radius-control`).
- Select menus: 12px radius; items: 7px radius, at least 38px tall.
- Navigation and sidebar rows: 12px radius, 38px tall, matching text buttons.
- Cards, tables and the form panel: 20px radius, 24/32/40px padding, soft drop shadow.
- Regions (section panels, covers, specimen sheets, posters, grids): square, no shadow.
- Checkboxes: 18 × 18px, 5px radius.

Control heights use three steps and nothing in between:

- **30px, dense.** For compact, data-heavy surfaces: toolbars, table rows, filter bars,
  settings panels, admin and dashboard screens — anywhere controls are stacked close
  enough that 38px would push the content off screen. Reach for it by the surface being
  dense, not by the control being minor: a dense screen uses 30px throughout rather than
  mixing steps. Set with `size="sm"` on `Button`, `Select` and `Input`. A segmented
  control's inner segments already sit at 30px, so a dense `ToggleGroup` needs no change.
- **38px, the default.** Inputs, default select triggers, select menu items, default
  buttons, and navigation or sidebar rows. This is the height to reach for on ordinary
  marketing and content pages, unless there is a reason not to.
- **46px, prominent.** Reserved for the calls to action that carry a page: the hero
  pair, a floating CTA, and section-closing CTAs (`size="lg"`).
- Icon-only buttons are circular and 2px under the default height (36 × 36px at zon's); they are a shape, not a step on this scale.
- A segmented control is 38px overall. Its segments are 30px inside a 3px track, which is
  internal geometry rather than a separate step — the control is what sits on the grid.
- Textareas: at least 140px tall; allow vertical resizing.

Set every one of these with `min-height`, never by padding a box until it happens to
measure right. Padding-derived heights resolve against `line-height`, so they drift the
moment a font or size changes — that is how this system previously ended up with select
items at 40px, sidebar rows at 41px, hero buttons at 46px and a floating CTA at 48px, none
of them deliberate. Do not add a third height, and do not override one of these with a
utility class such as `h-12` on the element.

**Density** moves the whole ladder, not one control. A theme sets it from Dense to Spacious
(30 / 34 / 38 / 42 / 46px default controls; zon's own is 38): the three steps keep their
proportions (24 / 30 / 36 at Dense), and the padding, gaps and type inside every component
follow, the type by half as much and never under 10px. The steps keep their jobs at every
density — `size="sm"` is still the dense surface and `size="lg"` still the call to action — and
what the brand fixes in px stays: checkboxes, radios, switches, slider thumbs and badges.

Primary buttons use a fine dark outer stroke, an inner highlight, and subtle top/bottom shading. Secondary buttons use a quiet surface with inset highlights. Fields are recessed. Keep this dimensionality restrained; do not add glow, animated gradients, thick outlines, or heavy floating shadows.

This applies to **every** interactive surface, not only the components listed above. Navigation rows, sidebar items, tabs, cards that respond to a pointer, and anything else that lights up on hover or marks itself as current must use the same raised treatment as a secondary button (`material-raised`, or `material-row` for surfaces that are flat at rest), and must not invent a flat fill:

```css
background-color: var(--control-surface); /* var(--control-hover) while hovered */
background-image: linear-gradient(180deg, var(--control-inner-edge), transparent);
box-shadow:
  0 0 0 1px var(--control-edge),
  inset 0 1px 0 var(--control-highlight),
  inset 0 0 0 1px var(--control-inner-edge);
```

Three mistakes to avoid. Do not swap `background` alone with no outer stroke and no `--control-highlight` inset, which reads as a flat block next to a real button. Do not use `--control-surface` as a hover or current state, because it is the _resting_ fill of a secondary button and the row ends up dimmer than an untouched control; `--control-hover` is the hovered fill. Do not omit the 150ms transition on `background-color`, `color`, and `box-shadow`, or the surface will snap while every neighbouring control eases.

State guidance:

- Hover: short surface-color changes on hover-capable devices.
- Pressed: inset shadow rather than layout movement.
- Focus-visible: 2px `--control-focus` outline sitting flush on the control (`outline-offset: 0`). Text fields — inputs, textareas, input groups — take a softer focus edge instead: the 1px border shifts halfway to `--control-focus`, with no ring, because a ring on every click is noise and the caret already marks where typing goes. An open select takes the same softer edge; a field that is a button (a select's trigger) keeps the ring for keyboard focus, which a click never shows. Never add an outline offset, a detached halo, or a gap between the control and its focus ring. Never hide keyboard focus on anything without a caret.
- Disabled: noninteractive, visually subdued.
- Error: use destructive color plus a readable error message, not color alone.
- Every icon-only button needs an accessible name. Every field needs a visible label.
- Touch: on a touch screen every control under 44px takes a 44 × 44px tap area around it (`touch-target`), with nothing drawn; the geometry stays 30 / 38 / 46.

Primary labels name the outcome in a few words: “Save changes”, “Create project”, “Get started”, “Send message”. Secondary actions describe their destination, e.g. “See the components”.

## 06 — Layout, imagery, icons, and motion

Website content container: `Container` / `container-page` — `max-w-7xl` (80rem / 1280px), centered. Horizontal padding: 24px, then 40px at `sm`, then 64px at `lg`.

Section spacing token: `--section-pad: clamp(3.5rem, 7vw, 7rem)`.

The page ground of zon.sh is `--background` under a still film grain and, in dark, a faint light from above. It is zon.sh's own look, not the design system's: a zon.sh page imports `@zonsh/ui/brand.css` after `@zonsh/ui/styles.css` to get it, and an app built on the library without it stands on plain `--background`. Never recreate the grain by hand.

Recommended spacing rhythm: 4, 8, 12, 16, 24, 32, 48, 64, 96px. Use whitespace and fine rules to separate content; avoid making every paragraph a card.

Use the illustration library (`Illustration`): the editorial line art of zon.sh, the isometric objects, the light-table drawings and the spec sheets, all line art in the current ink and all bracket-aware — keep them uncoloured. ASCII (`AsciiField`) is a supporting visual language, not a type treatment for body text. Preserve the logo's silhouette in illustrative interpretations. Avoid generic neon AI graphics or unsubstantiated product screenshots.

Icons come from `lucide-react`. Keep a consistent outline style, typically 16–20px in controls with the library's default 2px stroke. Do not mix filled and outlined icon families arbitrarily.

Motion should clarify interaction or reveal content gently; [docs/motion.md](motion.md) has the details:

- Control transition: 150ms, `cubic-bezier(0.16, 1, 0.3, 1)` (`--ease`); gliding indicators 240ms on a softer ease-out (`--ease-glide`); moves the interface makes on its own ease in and out (`--ease-move`).
- Only what someone sees now and then moves. Nothing the keyboard does animates (but for the digit roll and the OTP ring, which show what a key changed), and what is seen all day moves little and fast.
- Leaving is quicker than arriving. Motion that answers an action ends within 300ms.
- A press shows in the material, never as movement.
- The logo reveal uses short opacity and spacing transitions.
- Respect `prefers-reduced-motion`: movement stops, fades stay. Readable content must not depend on animation.
- The page never smooth-scrolls on its own (no `scroll-behavior: smooth`): the reader's own scroll
  is theirs. A scroll the interface makes for them (a jump to a section, a table of contents keeping
  its current entry in view, a carousel, a conversation following a reply) may glide, and jumps
  under reduced motion.
- Keep mobile hero blobs static, as in the current performance treatment.
- Do not add continuous large blur/filter animations to mobile pages.

## 07 — Voice and writing

Less noise, more signal: say it once, plainly, and stop. Be precise, quiet, direct and practical. Prefer the concrete word and the short sentence; leave out what does not help the reader. Write in clear English, or natural German where a page needs it, with the same factual promise in both.

zon.sh itself writes in lowercase — “less noise. more signal.” — as part of its look. In product copy and documentation, use sentence case; keep the name **zon** lowercase in running text. Short mono labels set everything in capitals, the name included (`ZON.SH`).

Say: “Install the package and import the components you need.”

Avoid: “Unlock limitless potential with revolutionary AI.”

Say: “Every component is documented once, for people and agents.”

Avoid: “The ultimate one-size-fits-all platform.”

German example: “Weniger Rauschen. Mehr Signal.”

Avoid unsupported guarantees, invented numbers, jargon-heavy sentences, pressure tactics, and excessive superlatives.

The rule is about inventing, not about deleting. Quotes, ratings, logos, team photos and figures that the owner supplies, or that the page being redesigned already has, are theirs: keep them as they are (fix an obvious typo), and point out any that look like placeholders. What nobody has told you — a feature, what happens to people's data, a price, a delivery time — goes in as a marked placeholder ("[Confirm: notes are deleted after 30 days]") and on a list for the owner, not as a plain statement of fact.

zon/ui is for any product — a shop, a notebook, a course, a dashboard, a tool for one person. Write copy for the product at hand, not for zon's own site, and in examples vary the domain so no single trade becomes the house style.

## 08 — Assets and handoff

In code, use the assets that ship with `@zonsh/ui`. For everything else, use the mark on zon.sh (`logo.svg`, `logo.png`).

This Markdown file is the portable AI/design handoff. zon.sh/ui renders this exact file, and zon.sh/ui/brand.md serves it for copy and download. Keep it in sync when changing brand tokens or component conventions, and keep it here — it is the only copy.

### Accessibility: contrast themes and large text

- **Forced colours.** In a contrast theme (Windows) the browser paints with a few system colours and drops the material's fills, gradients and shadows. Every state must survive that: focus is an outline (in `Highlight`), a chosen radio, an "on" switch, the current tab and a progress value take system colours (`Highlight`, `CanvasText`), icons ink with `currentColor`, and disabled controls stay dimmed. Never carry a state in a fill or a shadow alone.
- **Text at 200%.** Text set twice as large, with nothing else changed, must stay whole: labels grow their controls or end in "…", lines keep their spacing, and the page never scrolls sideways at a desktop width.
- **Narrow screens.** A row that runs out of room folds (one menu for a menubar, "…" in a breadcrumb, a compact pager) or scrolls inside itself with faded ends; it never widens the page.

Final review: logo integrity, correct fonts and weights, theme contrast, responsive line wrapping, keyboard focus, disabled/error states, reduced motion, accurate claims, and current export assets.
