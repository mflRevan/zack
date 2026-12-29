# Feature List

```tsx
import { FeatureItem, FeatureList } from "@zonsh/ui";
import { GitBranchIcon, RotateCcwIcon, ScrollTextIcon } from "lucide-react";

export function Features() {
  return (
    <FeatureList columns={3}>
      <FeatureItem index="01" icon={<GitBranchIcon />} title="Preview deploys">
        <p>Every branch gets its own URL, so a change can be reviewed before it reaches anyone else.</p>
      </FeatureItem>
      <FeatureItem index="02" icon={<RotateCcwIcon />} title="One-click rollback">
        <p>Each release is kept. If something breaks, go back to the last good one and fix it calmly.</p>
      </FeatureItem>
      <FeatureItem index="03" icon={<ScrollTextIcon />} title="Readable logs">
        <p>Build and runtime logs in one place, searchable and linked to the commit that produced them.</p>
      </FeatureItem>
    </FeatureList>
  );
}
```

The brand's feature lists — **not boxes**: each item sits on a hairline with generous padding. An item has a mono index, an optional 20px lucide icon, a title (Licht Sans, or Licht for editorial lists), body copy and, in some layouts, media.

## Usage

```tsx
import { FeatureItem, FeatureList } from "@zonsh/ui";
import { GitBranchIcon } from "lucide-react";

<FeatureList columns={3}>
  <FeatureItem index="01" icon={<GitBranchIcon />} title="Preview deploys">
    <p>Every branch gets its own URL, so a change can be reviewed before it reaches anyone else.</p>
  </FeatureItem>
</FeatureList>;
```

The props you'll reach for: `layout` and `columns` on the list, `title` / `index` / `icon` on each item.

## When to use

Five layouts for the same items:

| `layout` | What it looks like                                                                                                                                                              | Use it for                                                                              |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `grid`   | Items side by side in 1–3 columns on a top hairline, the columns divided by vertical rules.                                                                                     | Three to six parallel ideas of the same weight.                                         |
| `bento`  | A ruled sheet with a crosshair on each corner, divided into cells; a cell can take two columns or rows (`span`) and shows its `media` on a dotted stage that runs to its edges. | One main idea beside smaller ones; features worth showing, not only naming.             |
| `rows`   | One item per row, the text beside a picture larger than itself (in a `FeatureFigure`), the sides alternating.                                                                   | Two to four features that each need a picture or a product detail to make sense.        |
| `index`  | A vertical list with large Licht numerals (40–88px) beside each title.                                                                                                          | Steps in order: how it works, how to start, a process.                                  |
| `split`  | Two columns: the title on the left, the body on the right, a hairline between rows.                                                                                             | Specifications, what a plan includes, terms, facts about an offer — reference you scan. |

- Pick by content: order → `index`; reference → `split`; one idea that leads → `bento`; needs a picture → `rows`; equals → `grid`. Don't repeat a layout down a page; `grid` after `grid` reads as a template.
- **Callouts** — one line with an icon and a mono bold key ("**Fast search** — Find any note by a word inside it") — for a short list of problems or outcomes.
- Not for things people pick up and move, such as a pricing tier: those are objects on `surface-card`.

## Examples

### Bento

Each cell is composed by its `span`:

- **`large`** (2×2 from `md`): `media` on a dotted stage across the top, then a large Licht title.
- **`tall`** (two rows): words on top, stage below.
- **`wide`** (two columns): words in one half, stage in the other.
- **A small cell** with no `media`: index and icon on top, words at the bottom.

Put a small object on the stage — real components on `surface-card`, a few log lines, an illustration — not a screenshot.

```tsx
import { Button, FeatureItem, FeatureList, Field, FieldLabel, Switch, Tag } from "@zonsh/ui";
import type { ReactNode } from "react";
import { ExternalLinkIcon, GitBranchIcon, LockIcon, RotateCcwIcon, ScrollTextIcon } from "lucide-react";

/** A small object resting on a bento cell's dotted stage. */
function Panel({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div className={`mx-auto flex w-full max-w-md flex-col surface-card p-4 sm:p-5 ${className ?? ""}`}>
      {children}
    </div>
  );
}

const branches = [
  { name: "fix-checkout-copy", state: "Ready", tone: "success", commit: "3f2a9c1" },
  { name: "new-pricing-table", state: "Building", tone: "info", commit: "b81e04d" },
  { name: "search-on-mobile", state: "Ready", tone: "success", commit: "77c0a3e" },
] as const;

const logLines = [
  ["14:02:11", "Installing dependencies"],
  ["14:02:19", "Resolved 412 packages"],
  ["14:02:24", "Building the site"],
  ["14:02:51", "Compiled 128 pages"],
  ["14:02:53", "Uploading to 3 regions"],
  ["14:02:58", "Live at fix-checkout-copy"],
] as const;

export function Bento() {
  return (
    <FeatureList layout="bento" columns={3}>
      <FeatureItem
        span="large"
        index="01"
        icon={<GitBranchIcon />}
        title="Every branch gets its own preview"
        media={
          <Panel>
            <ul className="m-0 flex list-none flex-col p-0">
              {branches.map((b, i) => (
                <li
                  key={b.name}
                  className={`flex flex-wrap items-center justify-between gap-3 py-3 ${i ? "hairline" : "pt-0"}`}
                >
                  <div className="flex min-w-0 flex-col gap-1">
                    <span className="truncate font-mono text-[13px] text-foreground">{b.name}</span>
                    <span className="font-mono text-xs text-muted-foreground">Built from {b.commit}</span>
                  </div>
                  <Tag tone={b.tone} dot>
                    {b.state}
                  </Tag>
                </li>
              ))}
            </ul>
            <div className="flex justify-end pt-3 hairline">
              <Button size="sm" variant="secondary">
                Open preview
                <ExternalLinkIcon className="rtl:-scale-x-100" />
              </Button>
            </div>
          </Panel>
        }
      >
        <p>
          Push a branch and it is built and served at its own address, so a change can be read, clicked
          through and reviewed before it reaches anyone else.
        </p>
      </FeatureItem>
      <FeatureItem
        span="tall"
        index="02"
        icon={<ScrollTextIcon />}
        title="Logs you can read"
        media={
          <ol
            aria-label="Build log"
            className="m-0 flex list-none flex-col gap-2.5 [mask-image:linear-gradient(to_top,black_55%,transparent)] p-0 font-mono text-xs"
          >
            {logLines.map(([time, line], i) => (
              <li key={time} className="flex gap-3">
                <span className="text-muted-foreground tabular-nums">{time}</span>
                <span className={i === logLines.length - 1 ? "text-success" : "text-foreground-soft"}>
                  {line}
                </span>
              </li>
            ))}
          </ol>
        }
      >
        <p>Build and runtime logs in one place, searchable and linked to the commit that produced them.</p>
      </FeatureItem>
      <FeatureItem index="03" icon={<RotateCcwIcon />} title="One-click rollback">
        <p>Each release is kept. If something breaks, go back to the last good one and fix it calmly.</p>
      </FeatureItem>
      <FeatureItem
        span="wide"
        index="04"
        icon={<LockIcon />}
        title="Previews for the people you choose"
        media={
          <Panel className="max-w-sm">
            <Field>
              <FieldLabel>
                <Switch defaultChecked />
                Ask for sign-in on preview links
              </FieldLabel>
            </Field>
          </Panel>
        }
      >
        <p>Keep work in progress inside the team, or share one link with a client for a day.</p>
      </FeatureItem>
    </FeatureList>
  );
}
```

### Rows

Each feature beside a larger picture, alternating sides. Frame an illustration in a `FeatureFigure` (a square region on the blueprint grid) and let it fill the frame (`className="w-full"`).

```tsx
<FeatureItem index="01 / 03" title="Write it once" media={<FeatureFigure><Illustration name="iso/pipeline" className="w-full" /></FeatureFigure>}>
  <p>Describe the build in one file next to the code.</p>
</FeatureItem>
```

```tsx
import { FeatureFigure, FeatureItem, FeatureList } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";

const rows = [
  {
    figure: "iso/pipeline",
    title: "Write it once",
    body: "Describe the build in one file next to the code. The same steps run on your laptop and on every push.",
  },
  {
    figure: "iso/server",
    title: "Run it close to people",
    body: "Each release is copied to the regions you pick, and requests go to the nearest one that is healthy.",
  },
  {
    figure: "iso/timeline",
    title: "Keep every version",
    body: "Releases are never overwritten. Compare two of them, or put an older one back while you fix the new one.",
  },
] as const;

export function Rows() {
  return (
    <FeatureList layout="rows">
      {rows.map((row, i) => (
        <FeatureItem
          key={row.title}
          index={`${String(i + 1).padStart(2, "0")} / ${String(rows.length).padStart(2, "0")}`}
          title={row.title}
          media={
            <FeatureFigure>
              <Illustration name={row.figure} className="w-full" />
            </FeatureFigure>
          }
        >
          <p>{row.body}</p>
        </FeatureItem>
      ))}
    </FeatureList>
  );
}
```

### Steps

`layout="index"`, for steps in order.

```tsx
import { FeatureItem, FeatureList } from "@zonsh/ui";

export function Steps() {
  return (
    <FeatureList layout="index">
      <FeatureItem index="01" title="Connect the repository">
        <p>Pick the repository and the branch that is production. Nothing in the code has to change.</p>
      </FeatureItem>
      <FeatureItem index="02" title="Push as you always do">
        <p>
          Every push is built. A branch gets a preview address; the production branch goes live once the build
          passes.
        </p>
      </FeatureItem>
      <FeatureItem index="03" title="Review, then release">
        <p>Open the preview, leave a note on what needs to change, and merge when it is right.</p>
      </FeatureItem>
    </FeatureList>
  );
}
```

### What's included

`layout="split"`, for reference people scan.

```tsx
import { FeatureItem, FeatureList } from "@zonsh/ui";

export function Included() {
  return (
    <FeatureList layout="split">
      <FeatureItem title="Builds">
        <p>Unlimited builds on every branch, with the logs of the last 90 days.</p>
      </FeatureItem>
      <FeatureItem title="Previews">
        <p>An address for every branch, optionally behind sign-in, removed when the branch is deleted.</p>
      </FeatureItem>
      <FeatureItem title="Rollback">
        <p>Every release is kept for a year. Putting one back takes as long as switching a link.</p>
      </FeatureItem>
      <FeatureItem title="Support">
        <p>Email, answered by the people who build the product, on working days.</p>
      </FeatureItem>
    </FeatureList>
  );
}
```

### Principles

Two columns, Licht titles, no icons.

```tsx
import { FeatureItem, FeatureList } from "@zonsh/ui";

export function Principles() {
  return (
    <FeatureList columns={2}>
      <FeatureItem index="01" title="Precision" titleFont="heading">
        <p>Say exactly what a thing does, then make sure it does exactly that.</p>
      </FeatureItem>
      <FeatureItem index="02" title="Reliability" titleFont="heading">
        <p>It should work the same on the hundredth day as on the first.</p>
      </FeatureItem>
      <FeatureItem index="03" title="Long-term value" titleFont="heading">
        <p>Built to be maintained and extended, not replaced every two years.</p>
      </FeatureItem>
      <FeatureItem index="04" title="Respect" titleFont="heading">
        <p>People's time and attention are scarce. Ask for as little of both as you can.</p>
      </FeatureItem>
    </FeatureList>
  );
}
```

### Problem callouts

An icon, a mono bold key, an em dash and one line.

```tsx
import { FeatureCallout, FeatureCalloutList, FeatureItem, FeatureList } from "@zonsh/ui";
import { CloudOffIcon, LayersIcon, SearchIcon } from "lucide-react";

export function ProblemCallouts() {
  return (
    <FeatureList columns={1} className="max-w-2xl">
      <FeatureItem index="01" title="Why people switch">
        <FeatureCalloutList>
          <FeatureCallout icon={<SearchIcon />} label="Fast search">
            Find any note by a word inside it, as you type.
          </FeatureCallout>
          <FeatureCallout icon={<CloudOffIcon />} label="Works offline">
            Write anywhere; changes sync when you are back online.
          </FeatureCallout>
          <FeatureCallout icon={<LayersIcon />} label="Less clutter">
            Folders and tags stay out of the way until you need them.
          </FeatureCallout>
        </FeatureCalloutList>
      </FeatureItem>
    </FeatureList>
  );
}
```

## Props

### FeatureList

| Prop      | Type                                                                                                | Default  |
| --------- | --------------------------------------------------------------------------------------------------- | -------- |
| `layout`  | `"grid" \| "bento" \| "rows" \| "index" \| "split"`                                                 | `"grid"` |
| `columns` | `1 \| 2 \| 3` — for `grid` and `bento`; one column on small screens, two from `md`, three from `lg` | `3`      |

### FeatureItem

| Prop        | Type                                                                                                                              | Default                                                                 |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| `title`     | `ReactNode`                                                                                                                       | —                                                                       |
| `index`     | `ReactNode` — mono, e.g. `"01"`; a large Licht numeral in `index`                                                                 | —                                                                       |
| `icon`      | `ReactNode` — a lucide icon, set to 20px                                                                                          | —                                                                       |
| `titleFont` | `"body" \| "heading"`                                                                                                             | `"heading"` in `rows`, `index` and a spanning bento cell, else `"body"` |
| `titleAs`   | `"h2" \| "h3" \| "h4" \| "p"`                                                                                                     | `"h3"`                                                                  |
| `media`     | `ReactNode` — under the text in `grid`; on a dotted stage in `bento`; beside the text in `rows`; not shown in `index` and `split` | —                                                                       |
| `span`      | `"wide" \| "tall" \| "large"` — `bento` only: two columns, two rows, or both, from `md`                                           | —                                                                       |
| `children`  | `ReactNode` — body; `<p>`s and callouts                                                                                           | —                                                                       |

### FeatureFigure

| Prop      | Type                                                                                                         | Default       |
| --------- | ------------------------------------------------------------------------------------------------------------ | ------------- |
| `texture` | `"blueprint" \| "dots" \| "none"` — the ground: the grid that lights under the pointer, a dot field, or none | `"blueprint"` |
| `ratio`   | `string` — the frame's CSS aspect ratio                                                                      | `"4 / 3"`     |

### FeatureCallout

| Prop       | Type                                  | Default |
| ---------- | ------------------------------------- | ------- |
| `label`    | `ReactNode` — the mono key            | —       |
| `icon`     | `ReactNode` — small lucide icon       | —       |
| `children` | `ReactNode` — the line after the dash | —       |

`FeatureCalloutList` is a `<ul>` of callouts. All parts forward their element's props; the list carries `data-layout`, a bento cell `data-span`.

## Brand rules

- **Do** let the rules and whitespace carry the structure.
- **Do** use outline lucide icons at 20px, all from the same family.
- **Do** vary the layout down a page: a `bento` of what it does, an `index` of how to start, a `split` of what's included.
- **Don't** add a background, border, radius or shadow around items — the most common break. The list draws its own rules; media sits in a `FeatureFigure` or on the stage.
- **Don't** shrink an illustration inside its frame: filling a `FeatureFigure` reads as a drawing, a small one in a big box as a placeholder.
- **Don't** fill a bento's media with invented numbers, customers or charts; show a real part of the product with sample data that reads as sample.
- **Don't** write callouts as slogans; each says what the thing does: "Find any note by a word inside it, as you type."

## Accessibility

- Items are list items; titles are `<h3>` — set `titleAs` to fit the outline.
- Icons are `aria-hidden`; the title carries the meaning.
- The `rows` layout swaps sides visually only; the reading order is always text, then media.
- Live previews in `media` are real controls: label them and keep them few, so keyboard users don't tab through a showcase.
- Callout keys are `<strong>`, so the key and the line read as one sentence.

---

- Import: `import { FeatureList, FeatureItem, FeatureFigure, FeatureCalloutList, FeatureCallout } from "@zonsh/ui"`
- Source: `packages/ui/src/components/feature-list.tsx`
