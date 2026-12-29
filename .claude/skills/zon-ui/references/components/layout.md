# Layout

```tsx
import { Heading, Section, Text } from "@zonsh/ui";

export function Sections() {
  return (
    <div className="@container w-full">
      <Section index={1} label="The idea">
        <div className="grid gap-4 @2xl:grid-cols-2 @2xl:gap-12">
          <Heading>Your photos, in one quiet place</Heading>
          <Text tone="soft">
            Every photo from your phone, your camera and that old hard drive, sorted by date and place, with
            nothing asking for your attention.
          </Text>
        </div>
      </Section>
      <Section index={2} label="How it works" last>
        <div className="grid gap-4 @2xl:grid-cols-2 @2xl:gap-12">
          <Heading>Backups you can forget about</Heading>
          <Text tone="soft">
            New photos upload when you are on Wi-Fi, duplicates are set aside for you to check, and the
            originals are kept at full resolution.
          </Text>
        </div>
      </Section>
    </div>
  );
}
```

Pages built from whitespace and fine rules: one centred column (`Container`), bands split by a hairline and generous padding (`Section`, never a box), and a drawing-board layer of rails, crosshair marks and the blueprint grid. Everything decorative is `aria-hidden`, ignores the pointer and holds still under reduced motion.

## Usage

```tsx
import { Container, Section, Heading, Text } from "@zonsh/ui";

<Container>
  <Section index={1} label="The idea">
    <Heading>Your photos, in one quiet place</Heading>
    <Text>Sorted by date and place, with nothing asking for your attention.</Text>
  </Section>
  <Section index={2} label="How it works" last>
    …
  </Section>
</Container>;
```

On `Section`: `label` (eyebrow), `index` (zero-padded: "01 / THE IDEA") and `last` (adds the closing bottom rule).

## When to use

- `Container` — every horizontal band of the page: max 1280px, 24px gutters, 40px at `sm`, 64px at `lg`.
- `Section` — the default grouping: a top hairline, `--section-pad` above and below (56–112px). Number sections only when order means something (a sequence, a long reference page); otherwise a plain `label` or none. A marketing page that numbers every section reads as a copy of zon.sh (see `marketing.md`). A band of your own that should keep the same rhythm (a closing call to action) takes the token directly: `py-(--section-pad)`.
- `Grid` + `GridItem` — the 12-column page grid with responsive spans.
- `Rails` — two vertical hairlines framing a column.
- `PlusMark` / `Crosshairs` — 11px crosshairs where two rules meet.
- `Blueprint` — the drawing-board grid behind headlines and art; a light eases after the pointer.
- `DotField` — a quieter 24px dot texture.
- `Grain` — film grain for large or dark expressive regions; it moves only on a desktop (fine hovering pointer, 48rem wide, motion allowed).
- The page ground — zon.sh's still grain behind everything, opt-in with `brand.css` (below).
- `Divider` — a hairline inside a column, optionally with a short mono label.

Spacing follows one rhythm: **4, 8, 12, 16, 24, 32, 48, 64, 96px**.

## Examples

### Grid layout

`span` is mobile-first; each breakpoint inherits the one before it.

```tsx
import { Eyebrow, Grid, GridItem, Heading, Text } from "@zonsh/ui";

export function GridLayout() {
  const cells = [
    ["Line", "Confident strokes, one page at a time."],
    ["Light", "Shading, shadow and form."],
    ["Colour", "Mixing, harmony and restraint."],
  ] as const;
  return (
    <Grid>
      <GridItem span={{ base: 12, md: 4 }}>
        <Eyebrow>Courses</Eyebrow>
      </GridItem>
      <GridItem span={{ base: 12, md: 8 }}>
        <Heading level={3}>Three places to start if you are new to drawing.</Heading>
      </GridItem>
      {cells.map(([title, body]) => (
        <GridItem key={title} span={{ base: 12, sm: 6, lg: 4 }} className="pt-6 hairline">
          <Heading level={4}>{title}</Heading>
          <Text tone="soft" size="sm" className="mt-2">
            {body}
          </Text>
        </GridItem>
      ))}
    </Grid>
  );
}
```

### Rails and marks

`Crosshairs` marks a square region's corners where its border meets the rails.

```tsx
import { Crosshairs, Eyebrow, Heading, Rails, Text } from "@zonsh/ui";

export function RailsAndMarks() {
  return (
    <Rails className="@container w-full px-6 py-12 @2xl:px-12">
      <div className="relative border border-field-edge p-8 @2xl:p-12">
        <Crosshairs />
        <Eyebrow>Plan · 01</Eyebrow>
        <Heading level={3} className="mt-4">
          A square region, marked at its corners.
        </Heading>
        <Text tone="soft" className="mt-3 max-w-[52ch]">
          Crosshairs sit exactly on the corner intersections of a 1px border.
        </Text>
      </div>
    </Rails>
  );
}
```

### Marks

A `PlusMark` where an inner rule meets the border, offset -6px so its lines land on the rules.

```tsx
import { Eyebrow, PlusMark, Text } from "@zonsh/ui";

export function Marks() {
  return (
    <div className="@container w-full">
      <div className="relative grid border border-field-edge @xl:grid-cols-2">
        <div className="p-8 @xl:border-r @xl:border-field-edge">
          <Eyebrow>Before</Eyebrow>
          <Text tone="soft" className="mt-3">
            Bookings are scattered across emails, PDFs and screenshots.
          </Text>
        </div>
        <div className="border-t border-field-edge p-8 @xl:border-t-0">
          <Eyebrow>After</Eyebrow>
          <Text tone="soft" className="mt-3">
            Flights, stays and tickets sit in one itinerary, in order.
          </Text>
        </div>
        <PlusMark className="-top-[6px] left-1/2 -ml-[6px] hidden @xl:block" />
        <PlusMark className="-bottom-[6px] left-1/2 -ml-[6px] hidden @xl:block" />
      </div>
    </div>
  );
}
```

### Blueprint hero

Touch and reduced-motion users see the grid static.

```tsx
import { Blueprint, Container, Display, Eyebrow, Lead } from "@zonsh/ui";

export function BlueprintHero() {
  return (
    <Blueprint className="@container w-full overflow-hidden border border-field-edge">
      <Container className="py-24 @3xl:py-32">
        <Eyebrow>zon.sh</Eyebrow>
        <Display className="mt-6 max-w-3xl">Less noise. More signal.</Display>
        <Lead className="mt-6">Move a mouse across the grid: it lights up under the pointer.</Lead>
      </Container>
    </Blueprint>
  );
}
```

### Textures

```tsx
import { Blueprint, DotField, Grain } from "@zonsh/ui";

export function Textures() {
  return (
    <div className="@container w-full">
      <div className="grid gap-6 @2xl:grid-cols-3">
        <Blueprint cell={32} className="h-48 border border-field-edge" />
        <DotField className="h-48 border border-field-edge" />
        <div className="relative h-48 overflow-hidden border border-field-edge bg-background">
          <Grain />
          <span className="absolute bottom-4 left-4 eyebrow">Grain</span>
        </div>
      </div>
    </div>
  );
}
```

### Page ground

Without it the page is plain `--background`. The zon.sh ground is one line after `styles.css`:

```css
@import "@zonsh/ui/styles.css";
@import "@zonsh/ui/brand.css";
```

It gives `<body>` still Grain fixed to the viewport with a faint light from above (`--page-glow`), and the same in the bars on the ground (`surface-page`, `SiteHeader`, `BottomNav`). It sits beneath all content, so cards, fields and text stay clean. Keep page-level wrappers transparent — any `bg-background` between body and content covers it; overlays that replace the page keep their fill. Dark grounds blend with overlay and screen; light ones multiply at `--page-grain-opacity` (0.1). It never moves, so needs no reduced-motion fallback.

To drop the grain but keep the ground and its light:

```css
body::before,
body::after {
  content: none;
}
```

### Phone edges

A phone browser's status bar, toolbar and (on iPhone) the strip uncovered as the toolbar shrinks are not drawn by the page. With `brand.css` they match the ground:

- **The ground reaches past the window.** The ground (`html::before`) and its grain run a tenth of the window below the bottom edge; grain never extends past the ground under it.
- **The browser's bars take the page tone.** `--page-tone` is the ground as one flat colour (`#f9f9f9` light, `#141414` dark). `<html>` is painted in it (in `--background` without `brand.css`), and `themeScript` and `ThemeProvider` keep `<meta name="theme-color">` at it (`PAGE_TONE`, see Theme).
- **Edge to edge as a home-screen app.** On an iPhone home screen the page can draw under the status bar too, with two tags in `<head>`:

```html
<meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover" />
<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent" />
```

The page then runs under the notch and home indicator too. The library keeps clear: `Container` pads at least the side safe area, `SiteHeader` sits below the status bar, `Drawer` sheets and `Toaster` above the home indicator, `Lightbox` controls clear on every side. Add the inset to anything of your own pinned to an edge: `bottom: calc(1rem + env(safe-area-inset-bottom, 0px))` (0 without `viewport-fit=cover`).

### Dividers

```tsx
import { Divider, Text } from "@zonsh/ui";

export function Dividers() {
  return (
    <div className="flex max-w-xl flex-col gap-10">
      <Text>Write a few lines every day; the habit matters more than the length.</Text>
      <Divider />
      <Text>Start from a blank page, or pick a template.</Text>
      <Divider label="or" />
      <Text>Import your notes from another app.</Text>
    </div>
  );
}
```

## Props

| Component   | Prop          | Type                                                        | Default     |
| ----------- | ------------- | ----------------------------------------------------------- | ----------- |
| `Container` | `as`          | `"div" \| "section" \| "main" \| "header" \| "footer" \| …` | `"div"`     |
| `Section`   | `label`       | `ReactNode` — eyebrow label                                 | —           |
| `Section`   | `index`       | `number \| string` — numbers are zero-padded                | —           |
| `Section`   | `last`        | `boolean` — adds the closing bottom rule                    | `false`     |
| `Section`   | `as`          | region tag                                                  | `"section"` |
| `GridItem`  | `span`        | `1–12 \| { base?, sm?, md?, lg? }`                          | `12`        |
| `Rails`     | `as`          | region tag                                                  | `"div"`     |
| `Blueprint` | `cell`        | `number` (px) `\| string` — grid cell size                  | `64`        |
| `Blueprint` | `interactive` | `boolean` — light the grid under the pointer                | `true`      |
| `Divider`   | `label`       | `ReactNode` — centred mono label                            | —           |

Other HTML attributes are forwarded. `Blueprint` exposes `data-lit="true|false"` and the CSS variables `--mx`, `--my` (pointer position) and `--cell`. `Section` sets `data-last` when it closes a run.

## Brand rules

- **Do** group with a hairline and whitespace first. Reach for a surface only when the thing could be picked up and moved on its own.
- **Do** keep to the spacing rhythm: 4, 8, 12, 16, 24, 32, 48, 64, 96.
- **Do** use one texture per composition: Blueprint _or_ DotField _or_ Grain. The page ground is not a composition's texture, so it sits under any of them.
- **Don't** nest `Container`s; the gutters double.
- **Don't** paint a flat `bg-background` at the page's edges, or pin something to an edge without its safe-area inset: the browser's bars and the uncovered strip are the ground's colour, and on a home-screen app the status bar and home indicator sit over the page.
- **Don't** put `Crosshairs` on rounded cards. They mark the corners of square regions.
- **Don't** scatter `PlusMark`s as ornament. A mark sits where two lines meet.
- **Don't** set reading text over the lit area of a Blueprint or over moving Grain. The still page ground is made to sit under text.

## Accessibility

- `PlusMark`, `Crosshairs`, `Grain`, and `DotField` / `Blueprint` without children are `aria-hidden` and `pointer-events: none`.
- The pointer light runs only for hover-capable fine pointers with `prefers-reduced-motion: no-preference`; Grain stops animating under reduced motion.
- `Divider` without a label is a `role="separator"`. With a label, the rules are hidden and the label is read as text.
- `Section` is a `<section>`. Give it an accessible name (`aria-labelledby` pointing at its heading) when it should appear as a landmark.

---

- Import: `import { Container, Section, Grid, GridItem, Rails, PlusMark, Crosshairs, Blueprint } from "@zonsh/ui"`
- Source: `packages/ui/src/components/layout.tsx`
