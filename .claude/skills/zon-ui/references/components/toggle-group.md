# Toggle Group

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

export function Basic() {
  return (
    <ToggleGroup aria-label="Reporting period" defaultValue={["month"]}>
      <ToggleGroupItem value="week">Week</ToggleGroupItem>
      <ToggleGroupItem value="month">Month</ToggleGroupItem>
      <ToggleGroupItem value="quarter">Quarter</ToggleGroupItem>
      <ToggleGroupItem value="year">Year</ToggleGroupItem>
    </ToggleGroup>
  );
}
```

The zon **segmented control**: a recessed 38px track holding 30px segments. Hover only brightens a segment's ink (no fill); the current one is **raised** like a secondary button. In single mode that surface glides to the picked segment (`--duration-glide`, `--ease-glide`), instantly under reduced motion; with `multiple` each pressed segment raises itself. Segments that outgrow the row scroll inside the track.

## Usage

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

<ToggleGroup aria-label="Reporting period" defaultValue={["month"]}>
  <ToggleGroupItem value="week">Week</ToggleGroupItem>
  <ToggleGroupItem value="month">Month</ToggleGroupItem>
  <ToggleGroupItem value="quarter">Quarter</ToggleGroupItem>
</ToggleGroup>;
```

- `defaultValue` — the pressed segment, as an array.
- `aria-label` — names the group.
- `ToggleGroupItem.icon` — a 16px icon before the label.

## When to use

- 2–5 short, exclusive options seen side by side: a period, a view, light/dark/system. More, or long labels: `Select`.
- Independent actions are a toolbar of `Button`s or `Toggle`s.

## Examples

### Small

`size="sm"` is a 30px track holding 24px segments, for a dense screen beside other `sm` controls: a table's toolbar, a filter row. A dense theme (`density`) makes both sizes smaller already.

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

export function Small() {
  return (
    <ToggleGroup size="sm" aria-label="Rows shown" defaultValue={["open"]}>
      <ToggleGroupItem value="open">Open</ToggleGroupItem>
      <ToggleGroupItem value="closed">Closed</ToggleGroupItem>
      <ToggleGroupItem value="all">All</ToggleGroupItem>
    </ToggleGroup>
  );
}
```

### With icons

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { CalendarRangeIcon, KanbanIcon, ListIcon } from "lucide-react";

export function WithIcons() {
  return (
    <ToggleGroup aria-label="Project view" defaultValue={["board"]}>
      <ToggleGroupItem value="list">
        <ListIcon />
        List
      </ToggleGroupItem>
      <ToggleGroupItem value="board">
        <KanbanIcon />
        Board
      </ToggleGroupItem>
      <ToggleGroupItem value="timeline">
        <CalendarRangeIcon />
        Timeline
      </ToggleGroupItem>
    </ToggleGroup>
  );
}
```

### Icon only

Each needs an `aria-label`.

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { MonitorIcon, MoonIcon, SunIcon } from "lucide-react";

export function IconOnly() {
  return (
    <ToggleGroup aria-label="Colour theme" defaultValue={["system"]}>
      <ToggleGroupItem value="light" aria-label="Light">
        <SunIcon />
      </ToggleGroupItem>
      <ToggleGroupItem value="dark" aria-label="Dark">
        <MoonIcon />
      </ToggleGroupItem>
      <ToggleGroupItem value="system" aria-label="Match system">
        <MonitorIcon />
      </ToggleGroupItem>
    </ToggleGroup>
  );
}
```

### Reveal

With an `icon` and a label on every segment, `reveal="label"` shows icons and slides in the pressed segment's label (`"icon"` the reverse). The hidden label still names it.

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { CalendarRangeIcon, KanbanIcon, ListIcon, MonitorIcon, MoonIcon, SunIcon } from "lucide-react";

export function Reveal() {
  return (
    <div className="flex flex-col items-start gap-4">
      <ToggleGroup aria-label="Project view" defaultValue={["board"]} reveal="label">
        <ToggleGroupItem value="list" icon={<ListIcon />}>
          List
        </ToggleGroupItem>
        <ToggleGroupItem value="board" icon={<KanbanIcon />}>
          Board
        </ToggleGroupItem>
        <ToggleGroupItem value="timeline" icon={<CalendarRangeIcon />}>
          Timeline
        </ToggleGroupItem>
      </ToggleGroup>
      <ToggleGroup aria-label="Colour theme" defaultValue={["system"]} reveal="icon">
        <ToggleGroupItem value="light" icon={<SunIcon />}>
          Light
        </ToggleGroupItem>
        <ToggleGroupItem value="dark" icon={<MoonIcon />}>
          Dark
        </ToggleGroupItem>
        <ToggleGroupItem value="system" icon={<MonitorIcon />}>
          System
        </ToggleGroupItem>
      </ToggleGroup>
    </div>
  );
}
```

### Controlled

One segment stays pressed unless `allowEmpty`.

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import * as React from "react";

export function Controlled() {
  const [value, setValue] = React.useState<string[]>(["monthly"]);
  return (
    <div className="flex flex-col items-start gap-3">
      <span id="billing-label" className="text-sm font-medium">
        Billing
      </span>
      <ToggleGroup aria-labelledby="billing-label" value={value} onValueChange={setValue}>
        <ToggleGroupItem value="monthly">Monthly</ToggleGroupItem>
        <ToggleGroupItem value="yearly">Yearly</ToggleGroupItem>
      </ToggleGroup>
      <p className="font-mono text-xs text-muted-foreground">value: {value.join(", ")}</p>
    </div>
  );
}
```

### Disabled

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

export function Disabled() {
  return (
    <div className="flex flex-col items-start gap-3">
      <ToggleGroup aria-label="Environment" defaultValue={["staging"]} disabled>
        <ToggleGroupItem value="staging">Staging</ToggleGroupItem>
        <ToggleGroupItem value="production">Production</ToggleGroupItem>
      </ToggleGroup>
      <ToggleGroup aria-label="Export format" defaultValue={["csv"]}>
        <ToggleGroupItem value="csv">CSV</ToggleGroupItem>
        <ToggleGroupItem value="xlsx">Excel</ToggleGroupItem>
        <ToggleGroupItem value="pdf" disabled>
          PDF
        </ToggleGroupItem>
      </ToggleGroup>
    </div>
  );
}
```

### More segments than fit

A track wider than its room scrolls inside itself, and its ends fade where there is more to scroll, as a `ScrollArea`'s do; the pressed segment is kept in view. Past five options, a `Select` is usually the better control.

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

export function Overflow() {
  return (
    <div className="w-full max-w-64">
      <ToggleGroup aria-label="Units" defaultValue={["metres"]}>
        <ToggleGroupItem value="millimetres">Millimetres</ToggleGroupItem>
        <ToggleGroupItem value="centimetres">Centimetres</ToggleGroupItem>
        <ToggleGroupItem value="metres">Metres</ToggleGroupItem>
        <ToggleGroupItem value="kilometres">Kilometres</ToggleGroupItem>
      </ToggleGroup>
    </div>
  );
}
```

## Props

| Prop            | Type                                                          | Default        |
| --------------- | ------------------------------------------------------------- | -------------- |
| `value`         | `string[]`                                                    | —              |
| `defaultValue`  | `string[]`                                                    | —              |
| `onValueChange` | `(value: string[], details) => void`                          | —              |
| `allowEmpty`    | `boolean`: let single mode be cleared                         | `false`        |
| `reveal`        | `"label" \| "icon"`: what a pressed segment shows in addition | —              |
| `size`          | `"sm" \| "default"`: a 30px track with 24px segments, or 38px | `"default"`    |
| `multiple`      | `boolean`                                                     | `false`        |
| `disabled`      | `boolean`                                                     | `false`        |
| `orientation`   | `"horizontal" \| "vertical"`                                  | `"horizontal"` |

`ToggleGroupItem` takes `value` (required), `icon` and `disabled`, and forwards `<button>` props. `data-pressed`, `data-disabled`, `data-orientation`; `data-reveal` and `data-size` on the group.

## Brand rules

- **Do** keep labels to a word or two. Use `size="sm"` only beside other `sm` controls, never to fit long labels.
- **Don't** give the active segment a primary fill, a hover fill or a second indicator.
- **Don't** set fixed heights on the track or segments.

## Accessibility

- `role="group"` of `aria-pressed` buttons, named by `aria-label` or `aria-labelledby`; a flush 2px `--control-focus` outline.

### Keyboard

| Key           | What it does                                                                                                  |
| ------------- | ------------------------------------------------------------------------------------------------------------- |
| ← / →         | Moves focus to the previous or next segment, looping at the ends (swapped right to left; ↑ / ↓ when vertical) |
| Home / End    | Moves focus to the first or last segment                                                                      |
| Enter / Space | Picks the focused segment; with `multiple`, presses or releases it                                            |
| Tab           | Leaves the group: it is one Tab stop, on the current segment                                                  |

Arrows only move focus; nothing changes until Enter or Space.

---

- Import: `import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui"`
- Source: `packages/ui/src/components/toggle-group.tsx`
- Primitive: `@base-ui/react/toggle-group` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/toggle-group.md`)
