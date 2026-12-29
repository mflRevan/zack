# Progress

```tsx
import { Button, Progress } from "@zonsh/ui";
import * as React from "react";

export function Default() {
  const [value, setValue] = React.useState(64);
  return (
    <div className="flex max-w-sm flex-col gap-5">
      <Progress value={value} label="Importing photos" showValue />
      <Progress value={100} label="Documents indexed" showValue />
      <Progress value={38} label="Upload failed at 38% — connection lost" showValue tone="destructive" />
      <div className="flex gap-2">
        <Button size="sm" variant="secondary" onClick={() => setValue((v) => Math.max(0, v - 10))}>
          −10
        </Button>
        <Button size="sm" variant="secondary" onClick={() => setValue((v) => Math.min(100, v + 10))}>
          +10
        </Button>
      </div>
    </div>
  );
}
```

How far a task has got: a recessed 6px track with a `--foreground` indicator, an optional mono label and the value at the row's end.

## Usage

```tsx
import { Progress } from "@zonsh/ui";

<Progress value={64} label="Importing invoices" showValue />;
```

`value` (`null` when the total is unknown), `label` and `showValue` cover most bars.

## When to use

- Work that will finish: an upload, an import, a multi-step setup.
- Not for a static quantity (storage used, a score) — that is a `Meter`.

## Examples

### Indeterminate

`value={null}`: the indicator sweeps.

```tsx
import { Progress } from "@zonsh/ui";

export function Indeterminate() {
  return (
    <div className="max-w-sm">
      <Progress value={null} label="Connecting to your calendar" />
    </div>
  );
}
```

## Props
| Prop               | Type                                                             | Default     |
| ------------------ | ---------------------------------------------------------------- | ----------- |
| `value`            | `number \| null` — `null` = indeterminate                        | required    |
| `label`            | `ReactNode` — visible mono label                                 | —           |
| `showValue`        | `boolean` — formatted value at the end                           | `false`     |
| `tone`             | `"default" \| "success" \| "warning" \| "info" \| "destructive"` | `"default"` |
| `min` / `max`      | `number`                                                         | `0` / `100` |
| `format`           | `Intl.NumberFormatOptions`                                       | percent     |
| `getAriaValueText` | `(formatted, value) => string`                                   | —           |

Other Base UI `Progress.Root` props are forwarded. Data attributes: `data-complete`, `data-indeterminate`, `data-progressing`, `data-tone`.

## Brand rules

- **Do** label what is happening ("Importing photos"), not "Loading".
- **Do** keep the indicator in the foreground ink while work runs; use `tone="destructive"` when it fails and stops, and say so in the label.
- **Don't** colour it for decoration, or turn it green just because it reached 100%.
- **Don't** invent percentages for work you cannot measure; use indeterminate.

## Accessibility

- Renders `role="progressbar"` with `aria-valuenow`, `aria-valuemin` and `aria-valuemax`.
- With `label`, the bar is labelled by it; without one, pass `aria-label`.
- Under `prefers-reduced-motion` the indeterminate sweep stops; the track fades slowly in and out instead.

---

- Import: `import { Progress } from "@zonsh/ui"`
- Source: `packages/ui/src/components/progress.tsx`
- Primitive: `@base-ui/react/progress` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/progress.md`)
