# Skeleton

```tsx
import { Skeleton } from "@zonsh/ui";

export function Basic() {
  return (
    <div className="flex w-full max-w-sm items-center gap-3" aria-busy="true">
      <span className="sr-only">Loading team member…</span>
      <Skeleton shape="circle" className="size-10" />
      {/* Each line is as tall as the line of text it stands in for: a 14px name, a 13px email. */}
      <div className="flex flex-1 flex-col text-sm">
        <Skeleton className="w-2/5" />
        <Skeleton className="w-4/5 text-[13px]" />
      </div>
    </div>
  );
}
```

Holds the place of loading content: `--control-surface` with a hairline inner edge and one soft highlight sweeping every 1.6s (mirrored in RTL) on `--ease-move`; under reduced motion, a slow opacity breath. `shape` sets the radius — and for fields and buttons the 38px height — of what it stands in for.

## Usage

```tsx
import { Skeleton } from "@zonsh/ui";

<div aria-busy="true" className="flex items-center gap-3">
  <span className="sr-only">Loading team member…</span>
  <Skeleton shape="circle" className="size-10" />
  <Skeleton className="w-2/5 text-sm" /> {/* one 14px line: 20px tall, the bar 14px */}
</div>;

<Skeleton shape="item" className="aspect-video w-full" />; // a picture: its ratio and corners
<Skeleton lines={3} className="text-[13px] leading-snug" />; // a paragraph, last line shorter
```

- `shape` — what it stands in for: `text`, `field`, `button`, `item`, `circle`, `card`.
- `lines` — a paragraph of this many text lines.
- `className` — the text's type (`text-sm`), a width, or the media's `aspect-*`.

## A placeholder is the size of its content

- **Text lines take the line's height:** `1lh` tall, the bar `1em`. Give it the text's type (`text-sm`, `leading-snug`, `eyebrow`) or put it where the text goes — never `h-*`.
- **Media take the content's ratio and a shape:** `shape="item"` or `"card"` with the content's `aspect-*` or size, which wins over the line height and is painted edge to edge.
- **Same wrappers, same row count:** the real `Item`, `ItemTitle`, `CardTitle` or `TimelineItem` with a Skeleton inside, as many rows as will come.

```tsx
import { Button, Item, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemSeparator, ItemTitle, Skeleton } from "@zonsh/ui";
import { PlayIcon } from "lucide-react";
import { Fragment, useEffect, useState } from "react";

const recordings = [
  { id: "planning", title: "Weekly planning", meta: "32 min · 4 people" },
  { id: "review", title: "Design review: checkout", meta: "48 min · 6 people" },
  { id: "onboarding", title: "Onboarding a new teammate", meta: "21 min · 2 people" },
];

/** Placeholders built from the same Item parts as the rows, three of them, so nothing moves when the rows arrive. */
export function List() {
  // It opens loading and stays so until asked: the skeletons are what the demo shows. Load again
  // plays a load of 1.5s.
  const [loading, setLoading] = useState(true);
  const [timed, setTimed] = useState(false);
  useEffect(() => {
    if (!loading || !timed) return;
    const timer = setTimeout(() => setLoading(false), 1500);
    return () => clearTimeout(timer);
  }, [loading, timed]);

  return (
    <div className="flex w-full max-w-md flex-col items-start gap-4">
      {loading && <span className="sr-only">Loading recordings…</span>}
      <ItemGroup render={<ul />} aria-label="Recordings" aria-busy={loading || undefined}>
        {recordings.map((r, i) => (
          <Fragment key={r.id}>
            {i > 0 && <ItemSeparator />}
            <Item size="sm" render={<li />}>
              <ItemMedia variant="image" className="aspect-video h-auto w-20">
                {loading ? (
                  // The picture's own ratio, and a shape: the thumbnail's 7px corners.
                  <Skeleton shape="item" className="aspect-video w-full" />
                ) : (
                  <span className="flex size-full items-center justify-center bg-field-surface text-muted-foreground">
                    <PlayIcon className="size-4" />
                  </span>
                )}
              </ItemMedia>
              <ItemContent>
                <ItemTitle>{loading ? <Skeleton className="w-40" /> : r.title}</ItemTitle>
                <ItemDescription>{loading ? <Skeleton className="w-28" /> : r.meta}</ItemDescription>
              </ItemContent>
            </Item>
          </Fragment>
        ))}
      </ItemGroup>
      {loading && !timed ? (
        <Button variant="secondary" size="sm" onClick={() => setLoading(false)}>
          Show the recordings
        </Button>
      ) : (
        <Button
          variant="secondary"
          size="sm"
          disabled={loading}
          onClick={() => {
            setTimed(true);
            setLoading(true);
          }}
        >
          Load again
        </Button>
      )}
    </div>
  );
}
```

## When to use

- Content whose layout you know (a list, a card, a prefilled form). Mirror it closely.
- A short wait inside a control (a sending button): `Spinner`.
- Work with a known length (an upload): `Progress`.
- Nothing to load: an `Empty` state, not a skeleton that never resolves.

## Examples

### Card

Lines inside a real `Card`, each taking its part's type.

```tsx
import { Card, CardContent, CardFooter, CardHeader, CardTitle, Skeleton } from "@zonsh/ui";

export function CardPlaceholder() {
  return (
    <Card className="w-full max-w-sm" aria-busy="true">
      <span className="sr-only">Loading project…</span>
      {/* The card's own parts, with skeletons for their text: each takes the part's type. */}
      <CardHeader>
        <Skeleton className="w-20 eyebrow" />
        <CardTitle>
          <Skeleton className="w-3/4" />
        </CardTitle>
      </CardHeader>
      <CardContent>
        <Skeleton lines={3} />
      </CardContent>
      <CardFooter>
        <Skeleton shape="button" />
      </CardFooter>
    </Card>
  );
}
```

### Form

`shape="field"` and `shape="button"` are 38px tall with 10px and 12px corners. Use `min-h-(--control-h-sm)` for a dense form.

```tsx
import { Skeleton } from "@zonsh/ui";

export function FormPlaceholder() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-5" aria-busy="true">
      <span className="sr-only">Loading form…</span>
      {[0, 1].map((i) => (
        <div key={i} className="flex flex-col gap-2">
          <Skeleton className="w-24 text-sm" />
          <Skeleton shape="field" />
        </div>
      ))}
      <div className="flex flex-wrap gap-3">
        <Skeleton shape="button" className="w-36" />
        <Skeleton shape="button" className="w-24" />
      </div>
    </div>
  );
}
```

### Shapes

```tsx
import { Skeleton } from "@zonsh/ui";

export function Shapes() {
  return (
    // Columns by the room the example has, not the screen: one per row in a narrow frame.
    <div className="@container w-full max-w-xl">
      <div className="grid grid-cols-1 gap-6 @2xs:grid-cols-2 @lg:grid-cols-3">
        <div className="flex flex-col gap-2">
          <span className="eyebrow">text</span>
          <Skeleton lines={2} className="text-sm" />
        </div>
        <div className="flex flex-col gap-2">
          <span className="eyebrow">field</span>
          <Skeleton shape="field" />
        </div>
        <div className="flex flex-col gap-2">
          <span className="eyebrow">button</span>
          <Skeleton shape="button" />
        </div>
        <div className="flex flex-col gap-2">
          <span className="eyebrow">item</span>
          <Skeleton shape="item" className="h-[22px] w-20" />
        </div>
        <div className="flex flex-col gap-2">
          <span className="eyebrow">circle</span>
          <Skeleton shape="circle" className="size-(--icon-button)" />
        </div>
        <div className="flex flex-col gap-2">
          <span className="eyebrow">card</span>
          <Skeleton shape="card" className="aspect-video w-full" />
        </div>
      </div>
    </div>
  );
}
```

## Props

| Prop    | Type                                                            | Default  |
| ------- | --------------------------------------------------------------- | -------- |
| `shape` | `"text" \| "field" \| "button" \| "item" \| "circle" \| "card"` | `"text"` |
| `lines` | `number` — with `text`, a paragraph of this many lines          | `1`      |

| Shape    | Radius | Default size                                                  |
| -------- | ------ | ------------------------------------------------------------- |
| `text`   | 0      | one line (`1lh`) tall, the bar `1em` — set the width per line |
| `field`  | 10px   | 38px tall, full width                                         |
| `button` | 12px   | 38px tall, 112px wide                                         |
| `item`   | 7px    | set with `className`                                          |
| `circle` | round  | square — set with `size-*`                                    |
| `card`   | 20px   | set with `className`                                          |

All `<div>` props are forwarded. A `text` Skeleton renders a block `<span>`, so it fits inside a `<p>` or heading; the others render a `<div>`. Data attributes: `data-slot="skeleton"`, `data-shape`; a `lines` paragraph is `data-slot="skeleton-lines"`.

## Brand rules

- **Do** match the radius to the thing it stands in for; never invent one.
- **Do** size text lines by their type, not `h-*`, and media by the content's aspect ratio with an explicit `shape`.
- **Do** keep the real container (a `Card`, a panel) and put skeletons inside it.
- **Don't** colour skeletons or add a pulse; the sweep is the motion.
- **Don't** show skeletons for more than a few seconds without saying what is happening.

## Accessibility

- Every `Skeleton` is `aria-hidden`. Mark the container `aria-busy="true"` with screen-reader text ("Loading team member…"); remove both on arrival.

---

- Import: `import { Skeleton } from "@zonsh/ui"`
- Source: `packages/ui/src/components/skeleton.tsx`
