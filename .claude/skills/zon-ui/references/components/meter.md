# Meter

```tsx
import { Meter } from "@zonsh/ui";

export function Default() {
  return (
    <div className="flex max-w-sm flex-col gap-5">
      <Meter value={42} label="Storage used" showValue />
      <Meter value={80} label="Profile completeness" showValue />
    </div>
  );
}
```

A measurement within a known range — capacity, a score, a quota. It looks like `Progress` (recessed 6px track, foreground indicator, mono label and value), but nothing is moving towards completion.

## Usage

```tsx
import { Meter } from "@zonsh/ui";

<Meter value={42} label="Storage used" showValue />;
```

`value` (within `min`–`max`, 0–100 by default), `label` and `showValue` cover most meters.

## When to use

- Static quantities: storage used, profile completeness, seats assigned.
- Work in progress is `Progress`.

## Examples

### Custom range

```tsx
import { Meter } from "@zonsh/ui";

export function CustomRange() {
  return (
    <div className="max-w-sm">
      <Meter
        value={7}
        max={10}
        label="Seats assigned"
        showValue
        format={{ style: "decimal" }}
        getAriaValueText={(_, value) => `${value} of 10 seats`}
      />
    </div>
  );
}
```

### Thresholds

A `tone` function turns the disk amber at 80% and red at 95%; the label says it too.

```tsx
import { Meter } from "@zonsh/ui";

const diskTone = (value: number) => (value >= 95 ? "destructive" : value >= 80 ? "warning" : "default");

export function Thresholds() {
  return (
    <div className="flex max-w-sm flex-col gap-5">
      <Meter value={52} label="Photos · 52%" tone={diskTone} />
      <Meter value={91} label="Backups · 91%, 38 GB left" tone={diskTone} />
      <Meter value={98} label="Videos · full in about 2 days" tone={diskTone} />
    </div>
  );
}
```

## Props

| Prop               | Type                             | Default     |
| ------------------ | -------------------------------- | ----------- |
| `value`            | `number`                         | required    |
| `label`            | `ReactNode` — visible mono label | —           |
| `showValue`        | `boolean`                        | `false`     |
| `tone`             | `"default" \| "success" \| "warning" \| "info" \| "destructive"`, or `(value) => tone` | `"default"` |
| `min` / `max`      | `number`                         | `0` / `100` |
| `format`           | `Intl.NumberFormatOptions`       | percent     |
| `getAriaValueText` | `(formatted, value) => string`   | —           |

Base UI `Meter.Root` props are forwarded.

## Brand rules

- **Do** say what is measured and in what unit.
- **Do** pass a `tone` function when a line matters, and say it in text too ("91% · 38 GB left").
- **Don't** grade every value through a traffic light: an ordinary reading stays in the foreground ink.

## Accessibility

- `role="meter"` with value attributes, named by `label` or else `aria-label`.
- Use `getAriaValueText` for units ("7 of 10 seats").

---

- Import: `import { Meter } from "@zonsh/ui"`
- Source: `packages/ui/src/components/meter.tsx`
- Primitive: `@base-ui/react/meter` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/meter.md`)
