# Designs

```tsx
import { Button, Checkbox, Field, FieldLabel, Input, Label, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, ThemeScope, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

const periods = [
  { value: "week", label: "Week" },
  { value: "month", label: "Month" },
  { value: "year", label: "Year" },
];

const regions = [
  { value: "eu", label: "Europe" },
  { value: "us", label: "United States" },
  { value: "apac", label: "Asia Pacific" },
];

/** The same few components, in whatever design they sit in. */
function Panel({ id }: { id: string }) {
  return (
    <div className="flex w-full flex-col gap-5">
      <ToggleGroup aria-label="Period" defaultValue={["month"]}>
        {periods.map((p) => (
          <ToggleGroupItem key={p.value} value={p.value}>
            {p.label}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <Field>
        <FieldLabel>Search orders</FieldLabel>
        <div className="relative">
          <SearchIcon className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input placeholder="Order, customer or SKU" className="ps-9" />
        </div>
      </Field>
      <Field>
        <FieldLabel>Region</FieldLabel>
        <Select items={regions} defaultValue="eu">
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {regions.map((r) => (
              <SelectItem key={r.value} value={r.value}>
                {r.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </Field>
      <div className="flex flex-col gap-3">
        <Label className="flex items-center gap-2.5 font-normal">
          <Checkbox defaultChecked /> Include refunds
        </Label>
        <Label className="flex items-center gap-2.5 font-normal">
          <Switch id={`${id}-live`} /> Live updates
        </Label>
      </div>
      <div className="flex flex-wrap gap-2">
        <Button>Export report</Button>
        <Button variant="secondary">Share</Button>
      </div>
    </div>
  );
}

function Labelled({ name, children }: { name: string; children: React.ReactNode }) {
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-3">
      <Mono className="text-11 tracking-wide text-muted-foreground uppercase">{name}</Mono>
      {children}
    </div>
  );
}

export function SideBySide() {
  return (
    <div className="grid w-full max-w-3xl gap-8 sm:grid-cols-2">
      <Labelled name="zon">
        <ThemeScope design="zon" className="bg-transparent">
          <Panel id="zon" />
        </ThemeScope>
      </Labelled>
      <Labelled name="soft">
        <ThemeScope design="soft" className="bg-transparent">
          <Panel id="soft" />
        </ThemeScope>
      </Labelled>
    </div>
  );
}
```

One library, one behaviour, several looks. A **theme** sets what every design shares: the colours, the faces, the density and spacing, the focus ring and the motion. A **design** sets what sits on top: the shape and the material. How round things are, whether a field is recessed or a soft fill, whether a button is a lifted key or a flat pill, how a popup floats, how the chosen segment shows.

A design is a set of values for the [design tokens](#tokens), and nothing else: it never touches a component's markup or behaviour, so every component works the same in every design. It names colour roles (`var(--control-hover)`), never colours, so it holds in light and dark and on any theme. Because it is only tokens, designs **switch at runtime** and **mix**: the app in one, a part of a page in another, every Button in a third.

The library comes with two: **zon**, the layered material (raised keys, recessed fields, hairline edges, a lifted primary), and **soft**, fills in place of edges and recesses, rounder corners nested inside each other, no keyline round a group.

## Usage

```tsx
import { ThemeProvider, createThemeScript } from "@zonsh/ui";

// In <head>, so the first paint has it:
<script dangerouslySetInnerHTML={{ __html: createThemeScript({ design: "soft" }) }} />

// At the root:
<ThemeProvider design="soft">
  <App />
</ThemeProvider>
```

`ThemeProvider` writes `data-design="soft"` on `<html>` and puts the design's stylesheet in `<head>`. On Vite, `zonThemeScript({ design: "soft" })` from `@zonsh/ui/vite` writes both into `index.html`. Server-rendered, render `designCss("soft")` in a `<style>` in `<head>` and put `data-design="soft"` on `<html>` yourself.

## When to use

- **A product that wants a different feel** from zon's layered material while keeping its type, colours and behaviour: set the design once, at the root.
- **People choosing how the app looks**, as they choose light or dark: `designChoices` and `setDesign`.
- **One part that should read differently**: a floating dock in soft on a zon page, a marketing hero in a design of its own.
- **Not** to change colours, type or spacing: those are the theme's ([Theme](./theme.md)). Not to restyle one instance by hand: give it a design, or leave it.

## Switching at runtime

```tsx
<ThemeProvider design="zon" designChoices={["zon", "soft"]}>
  <App />
</ThemeProvider>

function DesignPicker() {
  const { design, designs, setDesign } = useTheme();
  return (
    <ToggleGroup aria-label="Design" value={[design]} onValueChange={(v) => v[0] && setDesign(v[0])}>
      {designs.map((d) => (
        <ToggleGroupItem key={d.name} value={d.name}>{d.label ?? d.name}</ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
```

`setDesign` keeps the pick in storage (`zon-design`). Give the theme script the same choices, `createThemeScript({ design: "zon", designChoices: ["zon", "soft"] })`, and a returning visitor's pick is on the first paint.

## Mixing

```tsx
import { Button, Input, Mono, ThemeScope, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

export function Mixed() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-6">
      <p className="text-sm text-muted-foreground">
        A page in zon. The dock below is in soft (<Mono>{'<ThemeScope design="soft">'}</Mono>), and the last
        button alone is in soft too (<Mono>{'data-design="soft"'}</Mono>).
      </p>
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="secondary">Duplicate</Button>
        <Button variant="secondary">Archive</Button>
        <Button variant="secondary" data-design="soft">
          Move
        </Button>
      </div>
      <ThemeScope
        design="soft"
        className="flex flex-wrap items-center gap-1.5 rounded-[22px] border border-field-edge bg-background/80 p-1.5 shadow-[0_18px_50px_-14px_rgb(0_0_0/0.5)] backdrop-blur-xl"
      >
        <div className="relative min-w-48 flex-1">
          <SearchIcon className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input aria-label="Search icons" placeholder="Search 250 icons" className="ps-10" />
        </div>
        <ToggleGroup aria-label="Style" defaultValue={["line"]}>
          <ToggleGroupItem value="line">Line</ToggleGroupItem>
          <ToggleGroupItem value="fill">Fill</ToggleGroupItem>
        </ToggleGroup>
      </ThemeScope>
    </div>
  );
}
```

Four places to set a design, each winning over the one before:

1. **The app**: `ThemeProvider design`, `data-design` on `<html>`.
2. **A kind of component**, wherever it is: `ThemeProvider components={{ button: "soft", select: myDesign }}`. Components are named as their docs are (`button`, `toggle-group`, `select`), and every part takes the design: a Select's popup as well as its trigger.
3. **A part of the page**: `<ThemeScope design="soft">`, or `data-design="soft"` on any element. Menus, selects and dialogs opened inside a ThemeScope portal into an element with the same design, so they match the part they came from.
4. **One element**: `data-design="soft"` on the component itself (`<Button data-design="soft">`).

A component takes the design of what it sits in unless it is named in `components` or has its own. Everything a design can change is shape and material, so mixed designs still share one set of colours, faces, sizes and motion: the page reads as one product. Mix on purpose — a dock, a hero, a single control kind — not one look per component.

## Composing a design

The quickest way to a design of your own, and the way to give a model: compose it from the kit's primitives with `createDesign`. Each is a small choice; the kit compiles them into the tokens below and refuses a combination that would break what every design keeps.

```tsx
import { createDesign } from "@zonsh/ui";

export const sticker = createDesign({
  name: "sticker",
  light: "top-left",
  corners: { scale: 0.6 },
  press: "sink",
  primary: { edge: { width: 2, tone: "ink" }, depth: { kind: "hard", size: 2 } },
  raised: { fill: "paper", edge: { width: 2, tone: "ink" }, depth: { kind: "hard", size: 2 } },
  field: { fill: "paper", edge: { width: 2, tone: "ink" }, focus: "accent" },
  card: { fill: "paper", edge: { width: 2, tone: "ink" }, depth: { kind: "hard", size: 3 } },
});
```

| Primitive | Choices |
| --- | --- |
| `light` | `top`, `top-left`, `top-right`, `front`: where highlights sit and shadows fall. |
| `corners` | `square`, `pill`, or `{ scale, items, cards, shape }`; `shape` cuts them `round`, `squircle`, `bevel`, `notch` or `scoop`. |
| `lines` | `solid`, `dashed`, `dotted`, `double` (3px), for buttons' and fields' edges. |
| `press` | `shade`, `sink`, `squash`, `flatten`, `invert`, `glow`, or `{ kind, amount, tone }`. |
| `fill` | `surface`, `paper`, `ink`, `clear`, `{ tint: 10–100 }` (a neutral wash), `{ accent: 5–40 }` (the theme's colour as a wash). |
| `edge` | `{ width: 0–3, tone }`; tones `none`, `hairline`, `soft`, `strong`, `ink`, `accent`. |
| `depth` | `{ kind, size: 1–3, tone }`: `flat`, `raised`, `floating`, `hard`, `bevel`, `inset`, `glow`. |
| `texture` | `{ kind, strength, size, tone }`: `grain`, `dither`, `dots`, `lines`, `hatch`, `grid`. |
| `sheen` | `none`, `soft`, `strong`: light across a fill. |
| `hover` | `step` (default) or `none`. |

```tsx
import { Button, Checkbox, createDesign, Field, FieldLabel, Input, Label, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, themePresetFromColor, ThemeScope, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

// periods, regions, Panel, Labelled: as in the first example on this page that uses them.

const fill = (share: number) => `color-mix(in oklab, var(--control-hover) ${share}%, transparent)`;

const blueprint = createDesign({
  name: "blueprint",
  label: "Blueprint",
  description: "Square drawing-board controls: dashed construction edges, accent-drawn primary, graph-paper sheets, and presses that invert to ink like a stamp.",
  light: "front",
  corners: "square",
  lines: "dashed",
  press: "invert",
  primary: {
    fill: "clear",
    edge: { width: 2, tone: "accent" },
    texture: { kind: "grid", size: "fine", strength: "strong", tone: "accent" },
  },
  raised: {
    fill: "clear",
    edge: { width: 1, tone: "ink" },
  },
  field: {
    fill: "paper",
    edge: { width: 1, tone: "strong" },
    texture: { kind: "grid", size: "fine", tone: "ink" },
    focus: "accent",
  },
  row: {
    fill: { accent: 10 },
    edge: { width: 1, tone: "accent" },
  },
  track: {
    fill: "paper",
    edge: { width: 1, tone: "strong" },
    texture: { kind: "grid", size: "fine", tone: "ink" },
  },
  selected: {
    fill: { accent: 18 },
    edge: { width: 1, tone: "accent" },
  },
  check: {
    fill: "paper",
    edge: { width: 1, tone: "ink" },
  },
  menu: {
    fill: "paper",
    edge: { width: 1, tone: "ink" },
  },
  card: {
    fill: "paper",
    edge: { width: 1, tone: "ink" },
  },
  container: {
    fill: "paper",
    edge: { width: 1, tone: "strong" },
    texture: { kind: "grid", tone: "ink", strength: "soft" },
  },
});

const riso = createDesign({
  name: "riso",
  label: "Riso",
  description: "Ink on paper: the accent is a second plate printed off-register, with hard offset shadows, hatched screens, dotted cut lines and presses that stamp down.",
  light: "top-left",
  corners: { scale: 0.5, items: 0, cards: 0, shape: "notch" },
  lines: "dotted",
  press: "sink",
  primary: {
    edge: { width: 2, tone: "ink" },
    texture: { kind: "grain", strength: "strong" },
    depth: { kind: "hard", size: 2, tone: "ink" },
  },
  raised: {
    fill: "paper",
    edge: { width: 2, tone: "ink" },
    texture: { kind: "hatch", strength: "strong", size: "fine", tone: "accent" },
    depth: { kind: "hard", size: 1, tone: "accent" },
  },
  row: {
    fill: { accent: 15 },
    edge: { width: 1, tone: "ink" },
  },
  selected: {
    fill: { accent: 40 },
    edge: { width: 2, tone: "ink" },
    depth: { kind: "hard", size: 1, tone: "ink" },
  },
  track: {
    fill: { accent: 10 },
    edge: { width: 1, tone: "strong" },
  },
  check: {
    fill: "paper",
    edge: { width: 2, tone: "ink" },
  },
  field: {
    fill: "paper",
    edge: { width: 1, tone: "strong" },
    texture: { kind: "dots", strength: "soft" },
    focus: "accent",
  },
  menu: {
    fill: "paper",
    edge: { width: 2, tone: "ink" },
    depth: { kind: "hard", size: 1, tone: "ink" },
  },
  card: {
    fill: "paper",
    edge: { width: 2, tone: "ink" },
    depth: { kind: "hard", size: 2, tone: "accent" },
  },
  container: {
    fill: "paper",
    edge: { width: 1, tone: "ink" },
    texture: { kind: "hatch", size: "wide", strength: "soft", tone: "accent" },
  },
});

const cockpit = createDesign({
  name: "cockpit",
  label: "Cockpit",
  description: "Instrument panels: bevelled hardware keys, double-ruled bezels, recessed scanline readouts and an accent lamp that lights the primary, the selected segment and the press.",
  light: "top",
  corners: { scale: 1, shape: "bevel" },
  lines: "double",
  press: { kind: "glow", tone: "accent" },
  primary: {
    fill: "clear",
    edge: { width: 2, tone: "accent" },
    sheen: "soft",
    texture: { kind: "grid", size: "fine", strength: "soft", tone: "accent" },
    depth: { kind: "glow", size: 2, tone: "accent" },
  },
  raised: {
    fill: { tint: 40 },
    edge: { width: 2, tone: "strong" },
    texture: { kind: "lines", size: "fine", strength: "soft" },
    depth: { kind: "bevel", size: 2 },
  },
  row: {
    fill: { accent: 12 },
    edge: { width: 1, tone: "accent" },
  },
  selected: {
    fill: { accent: 25 },
    edge: { width: 2, tone: "accent" },
    depth: { kind: "glow", size: 1, tone: "accent" },
  },
  track: {
    fill: { tint: 20 },
    edge: { width: 1, tone: "soft" },
    depth: { kind: "inset", size: 1 },
  },
  check: {
    fill: "surface",
    edge: { width: 2, tone: "strong" },
  },
  field: {
    fill: "surface",
    edge: { width: 2, tone: "soft" },
    texture: { kind: "lines", size: "fine", strength: "soft", tone: "ink" },
    depth: { kind: "inset", size: 2 },
    focus: "accent",
  },
  menu: {
    glass: true,
    fill: { tint: 60 },
    edge: { width: 1, tone: "hairline" },
    depth: { kind: "glow", size: 1, tone: "accent" },
  },
  card: {
    fill: "surface",
    edge: { width: 2, tone: "soft" },
    texture: { kind: "lines", size: "fine", strength: "soft", tone: "ink" },
    depth: { kind: "bevel", size: 1 },
  },
  container: {
    fill: { tint: 20 },
    edge: { width: 1, tone: "hairline" },
    texture: { kind: "grid", size: "wide", strength: "soft", tone: "ink" },
  },
});

const composed = [
  { design: blueprint, brief: "An architecture firm's project tracker", colour: "#1d4ed8" },
  { design: riso, brief: "A risograph zine print shop", colour: "#e6007e" },
  { design: cockpit, brief: "A spaceship's systems dashboard", colour: "#f59e0b" },
];

export function Composed() {
  return (
    <div className="grid w-full max-w-5xl gap-10 md:grid-cols-3">
      {composed.map(({ design, brief, colour }) => (
        <Labelled key={design.name} name={`${design.name} · ${brief}`}>
          <ThemeScope design={design} preset={themePresetFromColor(colour)} className="bg-transparent">
            <Panel id={`composed-${design.name}`} />
          </ThemeScope>
        </Labelled>
      ))}
    </div>
  );
}
```

Each of these was composed by a small model given the kit and one line ("an architecture firm's project tracker", "a risograph zine print shop", "a spaceship's systems dashboard"), and paired with a theme in the brief's colour.

The parts each take a look made of those: `primary`, `raised` (secondary buttons), `field` (with `focus`: `edge`, `ink` or `accent`), `row` (nav rows, menu items, list rows), `track` and `selected` (segments), `check`, `menu` (with `glass`), `card` and `container`. A part left out keeps zon's look, except rows and the chosen segment, which follow the secondary button when it is set.

What the kit refuses, with an error that says what to change:

- A field, a check or a secondary button that would not stand out from the page (WCAG 1.4.11), and a current row that would not show.
- A primary drawn without its fill that would no longer out-rank a secondary.
- A strong texture under typed text or a label.
- A cut corner on square corners.

A design gets its colour from the theme it is paired with: the accent is the theme's primary colour, so a riso pink or a cockpit amber is a theme (`themePresetFromColor`) with the design on top. `tokens` overrides anything the kit compiled; the kit's checks don't cover what you write there.

## Writing the tokens yourself

```tsx
import { Button, Checkbox, defineDesign, Field, FieldLabel, Input, Label, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, ThemeScope, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

// periods, regions, Panel, Labelled, fill: as in the first example on this page that uses them.

/** A design of your own: flat paper, square corners, hairline edges, no shadows. */
const paper = defineDesign({
  name: "paper",
  label: "Paper",
  description: "Flat paper: square corners, hairline edges, no shadows.",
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
    "selected-bg": fill(70),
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

export function YourOwn() {
  return (
    <div className="grid w-full max-w-3xl gap-8 sm:grid-cols-2">
      <Labelled name="zon">
        <ThemeScope design="zon" className="bg-transparent">
          <Panel id="own-zon" />
        </ThemeScope>
      </Labelled>
      <Labelled name="paper (defineDesign)">
        <ThemeScope design={paper} className="bg-transparent">
          <Panel id="own-paper" />
        </ThemeScope>
      </Labelled>
    </div>
  );
}
```

```tsx
import { defineDesign } from "@zonsh/ui";

const fill = (share: number) => `color-mix(in oklab, var(--control-hover) ${share}%, transparent)`;

export const paper = defineDesign({
  name: "paper",
  label: "Paper",
  description: "Flat paper: square corners, hairline edges, no shadows.",
  tokens: {
    "radius-button": "calc(var(--radius-button) * 0.34)",
    "radius-control": "calc(var(--radius-control) * 0.4)",
    "radius-card": "calc(var(--radius-card) * 0.2)",
    "raised-image": "none",
    "raised-shadow": "0 0 0 1px var(--border)",
    "field-image": "none",
    "field-shadow": "none",
    "selected-bg": fill(70),
    "selected-shadow": "none",
    "menu-shadow": "0 0 0 1px var(--border)",
    "card-bg": "var(--background)",
    "card-shadow": "none",
  },
});

<ThemeProvider design={paper} designChoices={["zon", "soft", paper]}>
```

`defineDesign` checks the name and every token and throws a `DesignError` that names what is wrong ("`field-background` is not a design token (did you mean one of: field-bg, field-image …)"). A token left out keeps zon's value, so a design is only what differs.

What makes a design hold together:

- **Colour roles, never colours.** `var(--control-hover)`, `var(--field-edge)`, `var(--foreground)`, `color-mix(in oklab, var(--control-hover) 60%, transparent)`. A hex code would be the same in light and dark and ignore the theme. Shadows may use black with alpha.
- **Radii as multiples of the theme's** (`calc(var(--radius-control) * 1.6)`), so a theme's corners still apply. Nest them: a part inside another is rounder by less (22 → 16 → 11).
- **Every state.** A design that flattens the raised button should say how it looks under the pointer (`raised-bg-hover`) and pressed (`raised-bg-pressed`); one that drops the field's edge needs a fill that shows where to type.
- **Edges where they carry meaning.** A tick box, a radio and a switch's track must stand out at 3:1 from the page (WCAG 1.4.11): keep `check-border` when fields lose theirs. The current step or page needs a mark (`shadow-raised-current`).
- **Check it** in light and dark, on its own and beside zon (`<ThemeScope design={paper}>` in a page of zon), with every component's demos. The docs site's design switch does this for the library's own.

### Writing the values

Each token holds one CSS value, as its property takes it: a colour, a `background-image`, a `box-shadow` list (commas and nested `var()` are fine), a `backdrop-filter`, a length. `none` turns any image, shadow or filter off; `transparent` hides a border while keeping its 1px, so nothing moves.

The colour roles to build from, each right in light and dark:

| Role | What it is |
| --- | --- |
| `--background` | The page ground. |
| `--foreground` | The ink: text, and an outline meant to read as drawn. Dark on light, light on dark: an "ink" edge flips with the scheme, on purpose. |
| `--control-surface` | A raised key's face, a step above the page. |
| `--control-hover`, `--control-pressed` | A control under the pointer and pressed: the neutral fills. `color-mix(in oklab, var(--control-hover) 60%, transparent)` is a soft fill. |
| `--control-menu` | A popup's ground. |
| `--field-surface`, `--field-inset` | A recessed field's ground and the shade inside its top edge. |
| `--field-edge`, `--border` | The hairline edges: a field's, and a rule's. |
| `--control-edge`, `--control-highlight`, `--control-inner-edge` | A raised key's outer edge, the light on its top edge and its inner rim. |
| `--control-focus` | The focus ink, also the mark of the current item. |

Borders are 1px, except a button's and a field's: `primary-edge-width`, `raised-edge-width` and `field-edge-width` take 0–3px (the control keeps its height; the content gives). Elsewhere a thicker outline is a `box-shadow` spread on top of the border (`0 0 0 2px var(--foreground)`), and a hard offset shadow is one with no blur (`4px 4px 0 var(--foreground)`). Corners go from square (`* 0`) through small (`* 0.5`) and zon's (`* 1`) to soft's (`* 1.6` on fields): keep the parts in proportion, the card roundest and the item least.

Not in a design: movement other than a button's press (`press-translate`, `press-scale`), colours of their own and anything the theme sets. A design draws how things look at rest and in each state; everything else that moves is the motion system's, the same everywhere.

To make one with a model, give it this page (or `https://zon.sh/ui/components/design.md`) and a brief: the tokens below are the whole contract. The design below was written that way, by a small model, from this page and one line: "neobrutalist — thick dark outlines, hard offset shadows, flat fills, small corners; popups and cards like stickers; it must work in dark mode."

```tsx
import { Button, Checkbox, defineDesign, Field, FieldLabel, Input, Label, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, ThemeScope, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

// periods, regions, Panel, Labelled: as in the first example on this page that uses them.

// Ink: a colour role, so the outline is dark on light and light on dark.
const INK = "var(--foreground)";

// A thick outline is a 2px spread ring; a hard offset shadow has no blur radius.
const RING = `0 0 0 2px ${INK}`;

const HARD = (px: number) => `${px}px ${px}px 0 0 ${INK}`;

const STICKER = `${RING}, ${HARD(4)}`;

const STICKER_LARGE = `${RING}, ${HARD(6)}`;

const INSET_RING = `inset 0 0 0 2px ${INK}`;

/** Written by a small model from this page alone, given one brief (see "Making a design"). */
const brutal = defineDesign({
  name: "brutal",
  label: "Brutal",
  description:
    "Neobrutalist stickers: thick ink outlines, hard offset shadows that do not blur, flat fills and small corners.",
  tokens: {
    // Shape: small corners, nested in ratio
    "radius-button": "calc(var(--radius-button) * 0.5)",
    "radius-control": "calc(var(--radius-control) * 0.5)",
    "radius-item": "calc(var(--radius-item) * 0.5)",
    "radius-checkbox": "calc(var(--radius-checkbox) * 0.4)",
    "radius-card": "calc(var(--radius-card) * 0.4)",

    // Primary: keeps the theme's fill, gets the ink edge and a hard lift
    "primary-image": "none",
    "primary-border": INK,
    "primary-shadow": STICKER,
    "primary-shadow-pressed": RING,

    // Raised (secondary buttons): flat fill, ink edge, hard shadow
    "raised-bg": "var(--control-surface)",
    "raised-image": "none",
    "raised-border": INK,
    "raised-shadow": STICKER,
    "raised-bg-hover": "var(--control-hover)",
    "raised-bg-pressed": "var(--control-pressed)",
    "raised-shadow-pressed": RING,

    // Row: flat at rest, outlined when hovered or current
    "row-hover-bg": "var(--control-hover)",
    "row-hover-image": "none",
    "row-hover-shadow": RING,
    "row-current-bg": "var(--control-hover)",
    "row-current-image": "none",
    "row-current-shadow": STICKER,
    "row-pressed-bg": "var(--control-pressed)",

    // Field: recessed nothing, an ink edge and a hard inset shadow to type into
    "field-bg": "var(--background)",
    "field-image": "none",
    "field-border": INK,
    "field-shadow": HARD(3),
    "field-focus-border": INK,

    // Track: the ground of segments, outlined
    "track-bg": "var(--background)",
    "track-image": "none",
    "track-border": INK,
    "track-shadow": INSET_RING,

    // Selected: the chosen segment is a sticker lifted off the track
    "selected-bg": "var(--background)",
    "selected-image": "none",
    "selected-shadow": STICKER,
    "toggle-on-bg": "var(--control-hover)",
    "toggle-on-shadow": INSET_RING,

    // Check: boxes keep a strong ink edge (1.4.11)
    "check-bg": "var(--background)",
    "check-image": "none",
    "check-border": INK,
    "check-shadow": HARD(2),

    // Menu: popups are stickers stuck on the page, with a big hard shadow
    "menu-bg": "var(--background)",
    "menu-border": INK,
    "menu-shadow": STICKER_LARGE,
    "menu-backdrop": "none",

    // Surface: cards are stickers, regions are flat with an ink inset
    "card-bg": "var(--background)",
    "card-border": INK,
    "card-shadow": STICKER_LARGE,
    "container-bg": "var(--background)",
    "container-border": INK,
    "container-shadow": INSET_RING,

    // Named shadows, used one by one by parts
    "shadow-raised": STICKER,
    "shadow-raised-pressed": RING,
    "shadow-raised-current": `${RING}, ${HARD(4)}`,
    "shadow-key": `${RING}, ${HARD(2)}`,
    "shadow-checked": `${RING}, ${HARD(2)}`,
    "shadow-thumb": RING,
    "shadow-field": INSET_RING,
    "shadow-highlight": "none",
    "shadow-overlay": STICKER_LARGE,
    "shadow-card": STICKER_LARGE,
  },
});

export function FromABrief() {
  return (
    <div className="grid w-full max-w-3xl gap-8 sm:grid-cols-2">
      <Labelled name="zon">
        <ThemeScope design="zon" className="bg-transparent">
          <Panel id="brief-zon" />
        </ThemeScope>
      </Labelled>
      <Labelled name="brutal (from a brief)">
        <ThemeScope design={brutal} className="bg-transparent">
          <Panel id="brief-brutal" />
        </ThemeScope>
      </Labelled>
    </div>
  );
}
```

## Tokens

Each is read as `var(--design-<token>, <zon's value>)`; `DESIGN_TOKENS` lists them with zon's values.

**Shape** — `radius-button` (buttons, nav rows, menus, toasts), `radius-control` (fields, select triggers, tracks), `radius-item` (menu items, segments, tags), `radius-checkbox`, `radius-card` (cards, tables, dialogs); `corner-shape` (how buttons' and fields' corners are cut: `round`, `squircle`, `bevel`, `notch`, `scoop`; round where a browser lacks `corner-shape`), `edge-style` (their edges' line: `solid`, `dashed`, `dotted`, `double`).

**Primary** — `primary-bg`, `primary-text`, `primary-bg-hover`, `primary-image` (its sheen), `primary-border`, `primary-edge-width`, `primary-shadow`, `primary-shadow-pressed`, `primary-bg-pressed`, `primary-text-pressed`. The primary's fill is the theme's colour unless a design draws it in another role.

**Raised** (secondary buttons) — `raised-bg`, `raised-image`, `raised-border`, `raised-edge-width`, `raised-shadow`, `raised-bg-hover`, `raised-bg-pressed`, `raised-text-pressed`, `raised-shadow-pressed`.

**Row** (flat at rest; nav rows, menu items, list rows) — `row-hover-bg`, `row-hover-image`, `row-hover-shadow`, `row-current-bg`, `row-current-image`, `row-current-shadow`, `row-pressed-bg`.

**Field** — `field-bg`, `field-image`, `field-border`, `field-edge-width`, `field-shadow`, `field-focus-border`.

**Track** (the ground of a ToggleGroup, segmented Tabs, a capsule RadioGroup; the field's without them) — `track-bg`, `track-image`, `track-border`, `track-shadow`.

**Selected** — `selected-bg`, `selected-image`, `selected-shadow` (the chosen segment, tab or option); `toggle-on-bg`, `toggle-on-shadow` (a Toggle that is on).

**Check** (checkbox, radio, a switch's track while off; the field's without them) — `check-bg`, `check-image`, `check-border`, `check-shadow`.

**Menu** (menus, select lists, popovers, toasts, tooltips) — `menu-bg`, `menu-border`, `menu-shadow`, `menu-backdrop` (a backdrop-filter, `blur(24px)`); `item-highlight-bg`, `item-highlight-border` (the item under the pointer or the keyboard).

**Surface** — `card-bg`, `card-border`, `card-shadow`, `container-bg`, `container-border`, `container-shadow` (a square region).

**Shadow** (the named shadows parts use one by one) — `shadow-raised`, `shadow-raised-pressed`, `shadow-raised-current`, `shadow-key`, `shadow-checked`, `shadow-thumb`, `shadow-field`, `shadow-highlight`, `shadow-overlay`, `shadow-card`.

**Press** (every button of the design) — `press-translate` (how far a pressed button moves: `2px 2px`, a key sinking along its shadow), `press-scale` (`0.96`, squeezed). Both are dropped under reduced motion; the pressed fill and shadow stay.

Not in a design, and the same in all of them: colours of its own (a design uses the theme's roles), the faces and type scale, control heights, spacing and density, the 2px focus ring, the invalid edge, motion.

## Examples

### Switch at runtime

```tsx
import { Button, Checkbox, defineDesign, Field, FieldLabel, Input, Label, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, ThemeScope, ToggleGroup, ToggleGroupItem, type Design } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";
import { useState } from "react";

// periods, regions, Panel, fill, paper, INK, RING, HARD, STICKER, STICKER_LARGE, INSET_RING, brutal: as in the first example on this page that uses them.

const choices: { design: "zon" | "soft" | Design; label: string }[] = [
  { design: "zon", label: "zon" },
  { design: "soft", label: "Soft" },
  { design: paper, label: "Paper" },
  { design: brutal, label: "Brutal" },
];

export function Picker() {
  const [picked, setPicked] = useState("zon");
  const design = choices.find((c) => c.label === picked)?.design ?? "zon";
  return (
    <div className="flex w-full max-w-sm flex-col gap-6">
      <ToggleGroup aria-label="Design" value={[picked]} onValueChange={(v) => v[0] && setPicked(v[0])}>
        {choices.map((c) => (
          <ToggleGroupItem key={c.label} value={c.label}>
            {c.label}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <ThemeScope design={design} className="bg-transparent">
        <Panel id="picker" />
      </ThemeScope>
    </div>
  );
}

/* Composed with createDesign by a small model, each from a one-line brief and the kit alone, and
   paired with a theme in the colour the brief calls for: a design takes its colour from the theme. */
```

## Props

**ThemeProvider** (with the props on [Theme](./theme.md)):

| Prop | Type | Default |
| --- | --- | --- |
| `design` | `"zon" \| "soft" \| Design` — the app's design | `"zon"` |
| `components` | `{ [component]: "zon" \| "soft" \| Design }` — single components in a design of their own | — |
| `designChoices` | `("zon" \| "soft" \| Design)[]` — what `setDesign` can pick; their stylesheets load | — |
| `designStorageKey` | `string` — localStorage key of a pick | `"zon-design"` |

**useTheme()** also gives `design` (its name), `designs` (the choices) and `setDesign(name)`.

**ThemeScope** takes `design` — the area's design, popups opened from it included.

**createThemeScript(options)** and **zonThemeScript(options)** take `design`, `designChoices` and `designStorageKey`; the Vite plugin also takes `components` and writes every stylesheet into `index.html`.

**defineDesign({ name, label?, description?, tokens })** — checks and returns a design; throws `DesignError`.

**designCss(design)** — a design's stylesheet (`@scope ([data-design="…"])`), for a server-rendered `<head>`. **designMapCss(components, DESIGN_COMPONENTS)** — the stylesheet for `components`.

**designs** — the library's, `{ zon, soft }`. **DESIGN_TOKENS** — the contract: `{ name, group, what, zon }` each. **DESIGN_COMPONENTS** — the components `components` can name (each takes its parts: the data-slots that start with its name). **createDesign(spec)** — a design composed from the kit (see "Composing a design").

## Brand rules

- **Do** set a design once, at the root, and let components follow it. Reach for a part's own design for a reason a reader would see: a floating dock, a hero.
- **Do** keep a design to shape and material; colours, type and spacing are the theme's, so mixed designs still read as one product.
- **Don't** write colours into a design, or restyle components one by one with classes to fake one.
- **Don't** drop the edges that carry meaning: tick boxes, radios and the current step keep a mark.

## Accessibility

- A design never changes markup, roles, labels, focus order or keyboard behaviour: every design is as accessible as zon.
- The 2px focus ring is not a design token: it is the same in every design.
- `check-border` keeps tick boxes, radios and switch tracks at 3:1 from the page in designs whose fields have no edge; soft does so.
- A design names colour roles, so contrast follows the theme in light, dark and forced colours.

---

- Import: `import { defineDesign, designCss, designMapCss, designs, zonDesign, softDesign, resolveDesign, createDesign } from "@zonsh/ui"`
