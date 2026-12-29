# Stat

```tsx
import { Stat } from "@zonsh/ui";

/* Figures for a fictional open-source library, fixed so every render is the same. */
const downloads = [812, 840, 795, 901, 978, 1012, 960, 1104, 1180, 1132, 1210, 1284];

export function Basic() {
  return (
    <div className="w-full max-w-xs">
      <Stat label="Downloads" value={1284} change={0.124} changeLabel="vs. last week" series={downloads} />
    </div>
  );
}
```

A product figure as type: an eyebrow label, the value in Licht Mono 24px tabular, a hairline above, no box. Optionally the change ("↗ 12.4%" and what against), a line on what it covers, and an SVG sparkline. The change is green the better way and red the worse, by `better`.

## Usage

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

<StatGroup>
  <Stat label="Orders" value={1284} change={0.124} changeLabel="vs. last week" series={ordersByDay} />
  <Stat label="Build time" value="42 s" change={-0.087} better="down" />
</StatGroup>;
```

- `value` — a number is formatted for the locale (`format`); text is shown as is, so keep the unit in it: "42 s".
- `change` — signed fraction: `0.12` is a rise of 12%.
- `better` — `up` (orders), `down` (build times, refunds) or `neither` (only news).

## When to use

- A few figures atop a dashboard or report (`StatGroup`), or one beside a chart. `Sparkline` alone for a trend in a row.
- Editorial facts on a marketing page are a large Licht numeral (Brand: Numbers); a figure in a sentence stays there.

## Examples

### A row

A `<dl>` grid of as many 10rem columns as fit; or set `grid-cols-2 @3xl:grid-cols-4` in a size container.

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

// downloads: as in the first example on this page that uses them.

const buildSeconds = [58, 55, 57, 52, 50, 51, 47, 46, 44, 45, 43, 42];

const issues = [21, 22, 20, 23, 19, 18, 18, 20, 17, 16, 18, 17];

const bundleKb = [41.2, 41.2, 41.6, 41.6, 41.9, 42.0, 42.0, 42.3, 42.3, 42.4, 42.4, 42.5];

export function Group() {
  return (
    <StatGroup className="w-full max-w-4xl">
      <Stat label="Downloads" value={1284} change={0.124} changeLabel="vs. last week" series={downloads} />
      <Stat
        label="Build time"
        value="42 s"
        change={-0.087}
        better="down"
        changeLabel="vs. last week"
        series={buildSeconds}
      />
      <Stat label="Open issues" value={17} change={-0.056} better="down" series={issues} />
      <Stat
        label="Bundle size"
        value="42.5 kB"
        change={0.0072}
        better="down"
        changeLabel="gzip"
        series={bundleKb}
      />
    </StatGroup>
  );
}
```

### Which way is better

`better="down"` turns a fall green; `"neither"` keeps soft ink. Zero shows a dash and "No change".

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

export function Direction() {
  return (
    <StatGroup className="w-full max-w-3xl">
      <Stat label="Sign-ups" value={312} change={0.08} changeLabel="vs. last month" />
      <Stat
        label="Median page load"
        value="1.4 s"
        change={-0.12}
        better="down"
        changeLabel="vs. last month"
      />
      <Stat label="Refunds" value={9} change={0.5} better="down" changeLabel="up from 6" />
      <Stat
        label="Team members"
        value={14}
        change={2}
        changeFormat={{ style: "decimal" }}
        better="neither"
        changeLabel="joined this month"
      />
    </StatGroup>
  );
}
```

### Description and format

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

export function Description() {
  return (
    <StatGroup className="w-full max-w-2xl">
      <Stat label="Lessons finished" value="18 of 24" description="Web typography, autumn term" />
      <Stat
        label="Takings"
        value={4820.5}
        format={{ style: "currency", currency: "EUR" }}
        description="September 2026, before fees"
      />
    </StatGroup>
  );
}
```

### Sizes

`sm` 20px, `default` 24px, `lg` 30px.

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

export function Sizes() {
  return (
    <StatGroup className="w-full max-w-2xl">
      <Stat size="sm" label="Small" value="1,284" />
      <Stat label="Default" value="1,284" />
      <Stat size="lg" label="Large" value="1,284" />
    </StatGroup>
  );
}
```

### Loading and no data

`loading` puts placeholders under the label and sets `aria-busy`; load figures one by one. Unmeasured is `value={null}`: "—", read "No data", with a `description` saying why. Never 0.

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

// downloads: as in the first example on this page that uses them.

/** One figure still loading, one with nothing to show for the period, beside one that is in. */
export function States() {
  return (
    <StatGroup className="w-full max-w-3xl">
      <Stat label="Downloads" value={1284} change={0.124} changeLabel="vs. last week" series={downloads} />
      <Stat label="Stars" value={null} loading changeLabel="vs. last week" />
      <Stat
        label="Sponsors"
        value={null}
        description="No sponsors yet. They show here once someone sponsors the project."
      />
    </StatGroup>
  );
}
```

### Sparkline on its own

`data` oldest first; it fills its box (36px tall by default). `area={false}` draws only the line; `baseline="zero"` starts at zero.

```tsx
import { Sparkline } from "@zonsh/ui";

// downloads: as in the first example on this page that uses them.

const packages = [
  { name: "core", downloads: [210, 230, 228, 251, 266, 290, 301] },
  { name: "cli", downloads: [88, 84, 90, 79, 76, 81, 72] },
  { name: "plugins", downloads: [40, 41, 39, 52, 61, 58, 66] },
];

export function SparklineOnItsOwn() {
  return (
    <ul className="m-0 flex w-full max-w-sm list-none flex-col p-0">
      {packages.map((pkg) => (
        <li
          key={pkg.name}
          className="grid grid-cols-[1fr_6rem_3rem] items-center gap-4 border-t border-border/60 py-2 last:border-b"
        >
          <span className="font-mono text-sm text-foreground">{pkg.name}</span>
          <Sparkline data={pkg.downloads} className="h-6" />
          <span className="text-end font-mono text-xs text-muted-foreground tabular-nums">
            {pkg.downloads.at(-1)}
          </span>
        </li>
      ))}
    </ul>
  );
}
```

## Props

### Stat

| Prop           | Type                                                            | Default                    |
| -------------- | --------------------------------------------------------------- | -------------------------- |
| `label`        | `ReactNode` — the eyebrow                                       | required                   |
| `value`        | `ReactNode`; a number is formatted for the locale               | required                   |
| `loading`      | `boolean` — placeholders, `aria-busy`                           | `false`                    |
| `format`       | `Intl.NumberFormatOptions` for a number value                   | —                          |
| `roll`         | `boolean` — a number's digits roll as it changes (`NumberRoll`) | `false`                    |
| `change`       | `number`, signed: `0.12` is a rise of 12%                       | —                          |
| `changeFormat` | `Intl.NumberFormatOptions`                                      | percent, up to one decimal |
| `changeLabel`  | `ReactNode` — what the change is against                        | —                          |
| `better`       | `"up" \| "down" \| "neither"`                                   | `"up"`                     |
| `description`  | `ReactNode`                                                     | —                          |
| `series`       | `number[]` — drawn as a `Sparkline`                             | —                          |
| `size`         | `"sm" \| "default" \| "lg"`                                     | `"default"`                |
| `labels`       | `Partial<StatMessages>`                                         | English                    |

Other `<div>` props go to the root. Data attributes: `data-size`, `data-loading`; `data-empty` on `stat-value` with no value; on `stat-change`, `data-direction` (`up`, `down`, `flat`) and `data-tone` (`positive`, `negative`, `neutral`).

### Sparkline

| Prop          | Type               | Default          |
| ------------- | ------------------ | ---------------- |
| `data`        | `number[]`         | required         |
| `area`        | `boolean`          | `true`           |
| `color`       | CSS colour         | `var(--chart-1)` |
| `baseline`    | `"data" \| "zero"` | `"data"`         |
| `strokeWidth` | `number` (px)      | `1.25`           |

Other `<svg>` props are forwarded; give it `aria-label` to make it an image people hear.

## Brand rules

- **Do** show a few figures that answer a real question, and say their period ("last 14 days").
- **Do** keep the value monochrome; size, never bold, makes it the thing to read.
- **Do** set `better` for every change shown, and `neither` when the direction is only news.
- **Don't** invent figures, changes or trends to fill a row.
- **Don't** colour the value, label or sparkline. Colour is on the change alone, with its arrow and amount.
- **Don't** put a stat in a card. A hairline and whitespace group a row of figures.

## Accessibility

- A Stat is a description list (`<dl>`, or a `<div>` inside a `StatGroup`'s `<dl>`), so each value is read with its label.
- The change is read as words — "Up 12.4%", "Down 8.7%", "No change" — and the arrow is hidden; colour is never the only signal.
- The sparkline is hidden; when the days matter, add a `Chart` people can step through.
- A loading Stat is `aria-busy` and reads "Loading"; `null` reads "No data", not a dash.
- Interface text comes from a `LocaleProvider` (`messages.stat`) or `labels`; numbers are formatted for its locale.

---

- Import: `import { Stat, StatGroup, Sparkline } from "@zonsh/ui"`
- Source: `packages/ui/src/components/stat.tsx`
