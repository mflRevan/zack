# Illustrations

Every illustration zon uses, in one library: each entry has an id, a meaning and tags, ships as static SVG where it is a vector, and renders inline with one component that follows the theme. Isometric figures answer the pointer. The studio above browses them all (arrow keys step) and downloads their files.

## Usage

```tsx
import { Illustration } from "@zonsh/ui/illustration";

<Illustration name="iso/automation" className="w-64" />
<Illustration name="iso/brackets" title="The zon mark" />
<Illustration name="drawing/horizon" className="absolute inset-x-0 bottom-0 h-1/2" />
<div className="size-48"><Illustration name="editorial/automation" /></div>
```

- `name` — the entry's id, typed.
- `title` — an accessible name when the picture carries meaning; omit it for decoration.
- `className` — width for figures and drawings; sheets and editorial images fill the parent.

It is its own entry, `@zonsh/ui/illustration`, so an app that never imports it carries none of its files. Importing it takes the whole library (each figure as its own chunk, the editorial images, the metadata). **For one or two drawings, import from `@zonsh/ui/drawing`** ([Drawing](drawing.md)): `<DrawingHorizon />` adds a few kilobytes and nothing else.

```tsx
import { DrawingHorizon } from "@zonsh/ui/drawing";

<DrawingHorizon className="pointer-events-none absolute inset-x-0 bottom-0 aspect-[2/1] h-auto w-full" />;

// Static files, for slides, documents and other sites
<img src="/illustrations/iso/server.svg" alt="" />  // copied from @zonsh/ui/assets/illustrations/
```

`illustrations` lists every entry (`id`, `kind`, `title`, `meaning`, `tags`, `variants`, `motion`, `files`) for galleries, pickers and agents.

## The library

Ids are `<kind>/<name>`, kebab-case, named for what is drawn; what it _means_ is metadata.

| Kind        | Ids                                                                                                                                                                                                                                                           | What it is                                                                                                                                                                                         |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `iso`       | `brackets` `brackets-classic` `server` `database` `laptop` `monitor` `documents` `spreadsheet` `conveyor` `bar-chart` `inbox` `platform` `automation` `pipeline` `timeline` `city`                                                                            | Line figures in isometric that answer the pointer: one hairline stroke, rounded solids, one bright edge.                                                                                           |
| `drawing`   | `eclipse` `crescent` `horizon` `nib-study` `elevation-guides` `bracket-construction`                                                                                                                                                                          | Monochrome constructions from the light table. Ink in `currentColor`, knock out with `--background`.                                                                                               |
| `sheet`     | `totality` `stress-axis` `crescent` `vertical-metrics` `limb` `construction`                                                                                                                                                                                  | A drawing pinned to a night or paper spec sheet with mono captions, crosshairs and a title block.                                                                                                  |
| `editorial` | `problem` `automation` `custom-software` `assistant` `integration` `digitalization` `process-discovery` `process-analysis` `process-concept` `process-prototype` `process-development` `process-testing` `process-maintenance` `bracket-left` `bracket-right` | The black line-art raster images shared with zon.sh, shipped as webp (1254px with a 640px companion; the two brackets are tall, 975px high with a 640px-high companion) and inverted in dark mode. |

## When to use

- **Pick by meaning, not looks** (`illustrations[].meaning`), beside the sentence it illustrates.
- **`iso/…`** on product and marketing surfaces: features, empty states, a 404. They are one family with the editorial line art.
- **`drawing/…`** for brand and craft moments: covers, about pages, closing sections. `drawing/horizon` grounds a closing call to action; in a footer the legal row sits under it (the night footer in `marketing.md`).
- **`sheet/…`** when the drawing is the subject: a specimen, a study, a cover.
- **`editorial/…`** for section openers, steps in a sequence, article headers. `editorial/bracket-left` and `-right` are the hand-drawn mark, cropped to one height: set them apart with the wordmark between (the zon.sh footer). Size them by height; never stretch one alone.
- Not as icons (`lucide-react`) or the logo (`Logo`); `drawing/bracket-construction` is a drawing _of_ the mark.

## Examples

### Browse

A carousel by kind; arrow keys work while it has focus.

```tsx
import { Button, Tag, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { Illustration, illustrationKinds, illustrations, type IllustrationInfo } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";
import { ArrowUpRightIcon, DownloadIcon } from "lucide-react";
import { useState } from "react";

/**
 * Where the docs site serves the static files (`@zonsh/ui/assets/illustrations/` in the package), the
 * editorial images among them: an entry's `src` is a `file:` URL on a server no bundler built.
 */
const FILES = `${import.meta.env.BASE_URL}illustrations/`;

type KindFilter = "all" | IllustrationInfo["kind"];

function KindFilter({ value, onChange }: { value: KindFilter; onChange: (kind: KindFilter) => void }) {
  return (
    <ToggleGroup
      aria-label="Kind"
      value={[value]}
      onValueChange={(v) => onChange((v[0] ?? "all") as KindFilter)}
      className="max-w-full overflow-x-auto"
    >
      <ToggleGroupItem value="all">All</ToggleGroupItem>
      {illustrationKinds.map((k) => (
        <ToggleGroupItem key={k.id} value={k.id}>
          {k.title}
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}

/** Every entry in the same 4:3 box: drawings float in it, fixed-ratio sheets and images fit it. */
function Art({ entry }: { entry: IllustrationInfo }) {
  const fit = entry.aspect ? (entry.aspect >= 4 / 3 ? "w-full" : "h-full w-auto") : "max-h-full";
  return (
    <div className={`flex aspect-[4/3] w-full items-center justify-center ${entry.aspect ? "" : "p-[8%]"}`}>
      <Illustration name={entry.id} priority className={entry.id === "drawing/horizon" ? "h-full" : fit} />
    </div>
  );
}

function EntryInfo({ entry }: { entry: IllustrationInfo }) {
  return (
    <div className="flex min-w-0 flex-col gap-4">
      <div className="flex flex-col gap-1.5">
        <p className="eyebrow">{illustrationKinds.find((k) => k.id === entry.kind)?.title}</p>
        <h3 className="display text-[28px]">{entry.title}</h3>
        <code className="font-mono text-[13px] text-foreground-soft">{`<Illustration name="${entry.id}" />`}</code>
      </div>
      <p className="text-foreground-soft">{entry.meaning}</p>
      <dl className="grid grid-cols-[6rem_minmax(0,1fr)] gap-x-4 gap-y-2 border-t border-border/60 pt-4 text-sm">
        <dt className="font-mono text-xs text-muted-foreground uppercase">Variants</dt>
        <dd className="m-0 font-mono text-[13px]">{entry.variants.join(" · ")}</dd>
        <dt className="font-mono text-xs text-muted-foreground uppercase">Motion</dt>
        <dd className="m-0">{entry.motion ?? "Static"}</dd>
        <dt className="font-mono text-xs text-muted-foreground uppercase">Tags</dt>
        <dd className="m-0 flex flex-wrap gap-1.5">
          {entry.tags.map((t) => (
            <Tag key={t} variant="muted">
              {t}
            </Tag>
          ))}
        </dd>
      </dl>
      <div className="flex flex-wrap gap-2">
        {entry.files.map((f) => (
          <Button
            key={f.path}
            size="sm"
            variant="secondary"
            nativeButton={false}
            render={<a href={FILES + f.path} download aria-label={`Download ${f.path}`} />}
          >
            <DownloadIcon />
            {f.path.split("/").pop()}
          </Button>
        ))}
        {entry.src ? (
          <Button
            size="sm"
            variant="secondary"
            nativeButton={false}
            render={<a href={`${FILES}editorial/${entry.name}.webp`} />}
          >
            Open on zon.sh
            <ArrowUpRightIcon className="rtl:-scale-x-100" />
          </Button>
        ) : null}
      </div>
    </div>
  );
}

/* ── Studio ─────────────────────────────────────────────────────────────────── */

export function Browse() {
  const [kind, setKind] = useState<KindFilter>("all");
  const shown = illustrations.filter((e) => kind === "all" || e.kind === kind);

  return (
    <div className="@container flex w-full max-w-4xl flex-col gap-6">
      <KindFilter value={kind} onChange={setKind} />
      <Carousel key={kind} aria-label="Illustration library" className="w-full">
        <CarouselContent>
          {shown.map((e) => (
            <CarouselItem key={e.id} aria-label={e.title}>
              <div className="grid items-center gap-8 @2xl:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
                <Art entry={e} />
                <EntryInfo entry={e} />
              </div>
            </CarouselItem>
          ))}
        </CarouselContent>
        <div className="flex items-center justify-between gap-4 border-t border-border/60 pt-4">
          <CarouselDots variant="index" />
          <div className="flex gap-2">
            <CarouselPrevious />
            <CarouselNext />
          </div>
        </div>
      </Carousel>
    </div>
  );
}
```

### Variants

The first is the default. Drawings have `guides`, `plain`, `filled`; isometric figures have one look.

```tsx
import { Illustration } from "@zonsh/ui/illustration";

export function Variants() {
  const pairs = [
    ["drawing/eclipse", "default"],
    ["drawing/eclipse", "guides"],
    ["drawing/bracket-construction", "default"],
    ["drawing/bracket-construction", "filled"],
  ] as const;
  return (
    <div className="@container w-full">
      <div className="grid w-full grid-cols-2 gap-x-6 gap-y-8 @lg:grid-cols-3">
        {pairs.map(([name, variant]) => (
          <figure key={name + variant} className="m-0 flex flex-col items-center gap-3">
            <div className="flex aspect-square w-full items-center justify-center p-4">
              <Illustration name={name} variant={variant} className="max-h-full" />
            </div>
            <figcaption className="font-mono text-[11px] text-muted-foreground">
              {name} · {variant}
            </figcaption>
          </figure>
        ))}
      </div>
    </div>
  );
}
```

### Light and dark

Figures draw with `--fig-*` (from `--foreground` and `--background`), drawings ink with `currentColor`, editorial images invert — all following the nearest theme, `.theme-dark` regions included.

```tsx
import { Illustration } from "@zonsh/ui/illustration";

export function Themes() {
  return (
    <div className="@container w-full">
      <div className="grid w-full gap-4 @xl:grid-cols-2">
        {(["theme-light", "theme-dark"] as const).map((theme) => (
          <div
            key={theme}
            className={`${theme} grid grid-cols-3 items-center gap-4 border border-field-edge bg-background p-6 text-foreground`}
          >
            <Illustration name="iso/server" />
            <Illustration name="drawing/crescent" />
            <Illustration name="editorial/integration" priority />
          </div>
        ))}
      </div>
    </div>
  );
}
```

### Hover to play

`data-iso-trigger` on any ancestor (a link, a card) makes the figure read the pointer anywhere over it.

```tsx
import { Illustration } from "@zonsh/ui/illustration";
import { ArrowRightIcon } from "lucide-react";

export function HoverCards() {
  const items = [
    { name: "iso/conveyor", title: "Fulfilment", body: "Every order picked, packed and sent in turn." },
    { name: "iso/automation", title: "Builds", body: "Each push runs through the same checks." },
    { name: "iso/laptop", title: "Workspace", body: "Notes, files and projects in one place." },
  ] as const;
  return (
    <div className="@container w-full">
      <div className="grid w-full gap-6 @2xl:grid-cols-3">
        {items.map((it) => (
          <a
            key={it.title}
            href="#features"
            data-iso-trigger
            className="group flex flex-col gap-4 border-t border-border/70 pt-6 focus-ring"
          >
            <div className="flex h-44 items-center justify-center">
              <Illustration name={it.name} className="max-h-full" />
            </div>
            <p className="font-medium">{it.title}</p>
            <p className="text-sm text-foreground-soft">{it.body}</p>
            <span className="flex items-center gap-1.5 font-mono text-xs text-muted-foreground transition-colors group-hover:text-foreground">
              Explore
              <ArrowRightIcon className="size-3.5 transition-transform group-hover:translate-x-0.5 rtl:-scale-x-100 rtl:group-hover:-translate-x-0.5" />
            </span>
          </a>
        ))}
      </div>
    </div>
  );
}
```

### In context

```tsx
import { Button } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";
import { ArrowRightIcon } from "lucide-react";

export function InContext() {
  return (
    <div className="@container w-full">
      <section className="grid w-full items-center gap-10 @3xl:grid-cols-[1fr_1.1fr]">
        <div className="flex flex-col gap-5">
          <p className="eyebrow">Workspace</p>
          <h3 className="display text-[36px] @xl:text-[44px]">
            <span className="block">Everything you are working on,</span>
            <span className="block text-muted-foreground">in one place.</span>
          </h3>
          <p className="max-w-[36ch] text-foreground-soft">
            Notes, files and projects side by side, on whichever device is closest.
          </p>
          <div>
            <Button variant="secondary">
              Take the tour
              <ArrowRightIcon className="rtl:-scale-x-100" />
            </Button>
          </div>
        </div>
        <Illustration
          name="iso/laptop"
          title="An open laptop showing a dashboard"
          className="mx-auto max-w-md"
        />
      </section>
    </div>
  );
}
```

### Editorial line art

The image fills its box with `object-contain` and 6% breathing room, so size the parent.

```tsx
import { Illustration } from "@zonsh/ui/illustration";

export function EditorialRow() {
  return (
    <div className="@container w-full max-w-2xl">
      <article className="relative w-full overflow-hidden border-y border-border/70 py-8 pr-36 @xl:pr-48">
        <div className="absolute top-4 right-0 size-32 @xl:size-44">
          <Illustration name="editorial/automation" priority />
        </div>
        <p className="eyebrow">01</p>
        <h3 className="mt-3 display text-[28px]">Routines that run themselves</h3>
        <p className="mt-3 max-w-[40ch] text-foreground-soft">
          Set up a weekly backup or a monthly export once, and it runs on schedule while you get on with the
          day.
        </p>
      </article>
    </div>
  );
}
```

### Light table

`SpecSheet` frames the `sheet/…` entries; `SpecSheetGrid` is a 12-column bento of square cells, each sheet spanning `c` × `r`. A sheet has no width of its own.

```tsx
import { Illustration, SpecSheet, SpecSheetGrid } from "@zonsh/ui/illustration";

export function LightTable() {
  return (
    <SpecSheetGrid>
      <SpecSheet tone="night" c={7} r={5} index="05.1" eyebrow="The o, at totality" lit marks>
        <Illustration name="drawing/eclipse" />
      </SpecSheet>
      <SpecSheet tone="paper" c={5} r={5} index="05.2" eyebrow="Stress axis 14°" lit>
        <Illustration name="drawing/nib-study" />
      </SpecSheet>
      <SpecSheet tone="night" c={4} r={4} index="05.3" eyebrow="Crescent" lit>
        <Illustration name="drawing/crescent" />
      </SpecSheet>
      <SpecSheet tone="paper" c={8} r={4} index="05.4" eyebrow="Vertical metrics" lit>
        <Illustration name="drawing/elevation-guides" />
      </SpecSheet>
      <SpecSheet tone="night" c={12} r={3} index="05.5" eyebrow="Limb" drawingClassName="p-0">
        <Illustration name="drawing/horizon" className="h-full" />
      </SpecSheet>
    </SpecSheetGrid>
  );
}
```

### Static and active

`animate={false}` keeps a figure still at rest (print, PDFs, screenshots); `active` holds the pointer over its centre, for a parent that controls emphasis, like a selected step.

```tsx
import { Illustration } from "@zonsh/ui/illustration";

export function StaticAndActive() {
  return (
    <div className="grid w-full grid-cols-3 items-center gap-6">
      <Illustration name="iso/bar-chart" animate={false} />
      <Illustration name="iso/database" animate={false} />
      <Illustration name="iso/server" active />
    </div>
  );
}
```

## Motion

Only `iso/…` entries move. They are instruments, not animations: they answer the pointer on their drawn parts and return to a drawn rest pose when it leaves, 140ms later so an edge doesn't flicker.

- **By distance.** The pointer is projected onto the ground or read against fixed bands (a unit's height, a column's place); parts answer through a falloff of 1, .31 at 42% of the reach, .09 at its edge. Hit areas never move.
- **Two clocks.** A spring (k 100, c 18) follows the pointer; a 700ms `cubic-bezier(.32, .72, 0, 1)` settles the chosen part, staggered 30–60ms outward.
- **One bright edge**, the only highlight: at rest it marks where to look, then moves to what the pointer chooses.
- **Drawn with less.** Each solid is the hull of two rounded rings — silhouette and one dim crease — with plates in the page colour. No words inside a figure.
- **Cheap.** Code loads with the first figure; one shared frame loop runs only while something moves on screen. Under reduced motion they answer without easing.

| Figure                 | How it answers                                                                                                                    |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `iso/brackets`         | As the pointer comes near, the arms drop onto the plinth, one after the other; they rise back when it leaves                      |
| `iso/brackets-classic` | The first, solid mark: ink brackets on a white plinth; on hover they open apart like the website logo                             |
| `iso/server`           | The pointer's height pulls a unit out; above the rack it lifts the lid and the fans spin                                          |
| `iso/database`         | The pointer's height opens the stack at that level                                                                                |
| `iso/laptop`           | The pointer's height sets the lid on its hinge                                                                                    |
| `iso/monitor`          | A cursor follows the pointer across the chart                                                                                     |
| `iso/documents`        | The top page lifts and the signature writes itself as far as the pointer moves across                                             |
| `iso/spreadsheet`      | Cells near the pointer rise; at the loose cell it settles back into place                                                         |
| `iso/conveyor`         | Runs on its own: the press stamps the mark on each crate                                                                          |
| `iso/bar-chart`        | The pointer brushes the columns; click adds a block, right-click takes one                                                        |
| `iso/inbox`            | The pointer's height opens the flap; the letter slides out                                                                        |
| `iso/platform`         | Modules near the pointer rise; click a tile to plug one in (it drops in) or take it out (it lifts away and fades)                 |
| `iso/automation`       | Pulses run to each step, which lights up as one lands — it fills, hops and sends out a ripple; the nearest step rises and streams |
| `iso/pipeline`         | Runs on its own: blocks flow and get processed, the dashboard takes each reading                                                  |
| `iso/timeline`         | The pointer picks a step; it rises and the marker travels there                                                                   |
| `iso/city`             | The nearest building rises and pulses run to the systems it talks to                                                              |

On a surface other than `--background`, set `--fig-plate` to its colour so plates stay opaque. Drawings, sheets and editorial images are still by design.

## Static files

`pnpm agents` (via `pnpm illustrations`) exports every vector entry to `packages/ui/assets/illustrations/<kind>/<name>[-<variant>][-dark].svg`, also served by this site at `/illustrations/…`:

| File                        | Look                                                                              |
| --------------------------- | --------------------------------------------------------------------------------- |
| `iso/server.svg`            | Default variant, for light backgrounds                                            |
| `iso/server-dark.svg`       | Default variant, for dark backgrounds                                             |
| `sheet/totality.svg`        | Sheets keep their own night or paper ground, so they have one file each           |
| `editorial/automation.webp` | The raster line art at 1254px; `automation-640.webp` beside it serves 1x displays |

Isometric SVGs carry their ambient motion as CSS, so they move in an `<img>` (not under reduced motion); hover and entrance motion need the component. Text in drawings and sheets is Licht Mono and Licht with fallbacks. Editorial files are kept by hand in `assets/illustrations/editorial/` — the same files zon.sh shows.

### Adding an entry

In `packages/ui/src/lib/`: a figure in `figure/figures/` on the kernel (`figure/kernel.ts` lists the ten rules every figure follows), listed in `figure/catalog.ts`, or a drawing function in `illustration-drawings.ts`. Add it to `illustration-library.ts` with id, title, meaning and tags and run `pnpm agents`; everything else picks it up.

## Props

### Illustration

| Prop                 | Type                                                                                   | Default           |
| -------------------- | -------------------------------------------------------------------------------------- | ----------------- |
| `name`               | `IllustrationName`: every id, e.g. `"iso/server"`, `"drawing/eclipse"`, `"sheet/limb"` | —                 |
| `variant`            | the entry's variants: drawings `"default"` plus their own                              | the first variant |
| `title`              | `string`: accessible name; omit for decorative use (`aria-hidden`)                     | —                 |
| `animate`            | `boolean`: iso only; `false` draws the rest pose and keeps it still                    | `true`            |
| `active`             | `boolean`: iso only; hold the pointer over the figure's centre                         | —                 |
| `priority`           | `boolean`: editorial only; load eagerly with high priority instead of lazily           | `false`           |
| `className`, `style` | on the root (`<svg>`, the sheet's `<figure>` or the `<img>`)                           | —                 |

Figures and drawings take the parent's width and their own height; sheets and editorial images fill the parent's width.

### SpecSheet

| Prop               | Type                                            | Default            |
| ------------------ | ----------------------------------------------- | ------------------ |
| `tone`             | `"night" \| "paper"`; neither follows the theme | `"night"`          |
| `index`, `eyebrow` | mono captions, top left and top right           | —                  |
| `titleBlock`       | `{ label, value }[]`, bottom right              | —                  |
| `marks`            | corner crosshairs                               | `false`            |
| `grain`            | still film grain                                | `tone === "night"` |
| `lit`              | light-table highlight that follows the pointer  | `false`            |
| `c`, `r`           | columns × rows inside `SpecSheetGrid`           | 6 × 4              |
| `drawingClassName` | classes for the drawing area (`p-0` to bleed)   | —                  |

## Brand rules

- **Do** pick the entry whose meaning matches the copy beside it; one illustration per idea.
- **Do** keep one illustrated object per composition, with generous space around it.
- **Do** add new illustrations to the library, never as a one-off component or a file in an app.
- **Don't** recolour anything or add status or category colours: colour would read as meaning they do not carry.
- **Don't** scale isometric figures below ~240px wide; their silhouettes stop reading.
- **Don't** put several animated objects side by side: ambient motion is for one focal point.
- **Don't** give a sheet a radius, a shadow or the card material: it is pinned to the wall, not lifted off it.
- Never redraw the brackets: `iso/brackets` and `drawing/bracket-construction` use the logo's exact geometry.

## Accessibility

- Decorative by default: `aria-hidden` (editorial images get `alt=""`). Pass `title` when the illustration carries meaning the text doesn't.
- Isometric figures with a `title` are named images. Under `prefers-reduced-motion` they still answer the pointer, without easing; nothing essential depends on them.
- Sheets keep their captions as real text in a `<figure>`; the drawing inside stays decorative.

---

- Import: `import { Illustration, illustrations, illustrationKinds, SpecSheet, SpecSheetGrid } from "@zonsh/ui/illustration"`
- Source: `packages/ui/src/components/illustration.tsx`
