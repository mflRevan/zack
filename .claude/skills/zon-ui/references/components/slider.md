# Slider

```tsx
import { Slider } from "@zonsh/ui";

export function Basic() {
  return (
    <div className="w-full max-w-sm">
      <Slider label="Hours spent on manual data entry each week" showValue defaultValue={12} max={40} />
    </div>
  );
}
```

A recessed 6px track with a `--foreground-soft` fill and raised 18px thumbs that stop at the track's ends (a clipping box never cuts them). The value label is tabular Licht Mono.

## Usage

```tsx
import { Slider } from "@zonsh/ui";

<Slider label="Hours spent on manual data entry each week" showValue defaultValue={12} max={40} />;
```

- `defaultValue` — a number, or an array for a range.
- `label` / `showValue` — the label and the value beside it.
- `min` / `max` / `step` — the range and snapping.

## When to use

- When the rough position matters more than the number (an estimate, a zoom level); exact values are a `NumberField`.

## Examples

### Range

One thumb per value; `format` for currency and units.

```tsx
import { Slider } from "@zonsh/ui";

export function Range() {
  return (
    <div className="w-full max-w-sm">
      <Slider
        label="Budget range"
        showValue
        defaultValue={[20000, 60000]}
        min={5000}
        max={150000}
        step={5000}
        format={{ style: "currency", currency: "EUR", maximumFractionDigits: 0 }}
        thumbLabels={["Minimum budget", "Maximum budget"]}
      />
    </div>
  );
}
```

### Steps

`largeStep` is the Page Up/Down and Shift+arrow jump.

```tsx
import { Slider } from "@zonsh/ui";

export function Steps() {
  return (
    <div className="w-full max-w-sm">
      <Slider
        label="People who will use it"
        showValue
        defaultValue={25}
        min={5}
        max={200}
        step={5}
        largeStep={25}
      />
    </div>
  );
}
```

### Without label

```tsx
import { Slider } from "@zonsh/ui";

export function WithoutLabel() {
  return (
    <div className="w-full max-w-xs">
      <Slider defaultValue={60} thumbLabels={["Preview zoom"]} />
    </div>
  );
}
```

### Squash

A held thumb squashes with its speed and wobbles back round on release (not on keyboard steps or under reduced motion). For playful products, not dense forms.

```tsx
import { Slider } from "@zonsh/ui";

export function Squash() {
  return (
    <div className="w-full max-w-sm">
      <Slider label="Playback volume" showValue defaultValue={65} squash />
    </div>
  );
}
```

### Disabled

```tsx
import { Slider } from "@zonsh/ui";

export function Disabled() {
  return (
    <div className="w-full max-w-sm">
      <Slider label="Retry attempts" showValue defaultValue={3} max={10} disabled />
    </div>
  );
}
```

## Props

| Prop             | Type                                                                                         | Default        |
| ---------------- | -------------------------------------------------------------------------------------------- | -------------- |
| `label`          | `ReactNode`: visible label, associated with the thumbs                                       | —              |
| `showValue`      | `boolean`: mono value (or "min – max") beside the label                                      | `false`        |
| `thumbLabels`    | `string[]`: `aria-label` per thumb                                                           | —              |
| `squash`         | `boolean`: a dragged thumb squashes and stretches                                            | `false`        |
| `value`          | `number \| number[]`                                                                         | —              |
| `defaultValue`   | `number \| number[]`                                                                         | —              |
| `min` / `max`    | `number`                                                                                     | `0` / `100`    |
| `step`           | `number`                                                                                     | `1`            |
| `format`         | `Intl.NumberFormatOptions`                                                                   | —              |
| `orientation`    | `"horizontal" \| "vertical"`                                                                 | `"horizontal"` |
| `thumbAlignment` | `"edge" \| "center"`: at min and max, a thumb stops at the track's end or hangs half past it | `"edge"`       |

Forwarded: `onValueChange`, `onValueCommitted`, `name`, `disabled`, `largeStep`, `minStepsBetweenValues`, `thumbCollisionBehavior`. Children render in the track. `data-dragging`, `data-disabled`, `data-orientation`.

## Brand rules

- **Do** show the value when the number matters.
- **Don't** colour the indicator: a value is not a status.
- **Don't** enlarge or glow the thumb while dragging.

## Accessibility

- Each thumb is a native `input[type=range]`; without a visible label, or in a range, give each a `thumbLabels` entry.
- On touch, a press anywhere on the control (16px taller than the track) drags the nearest thumb; it doesn't scroll the page (`touch-action: none`), so leave room to scroll by.
- The label focuses a single thumb; focus is a flush 2px `--control-focus` outline.

### Keyboard

| Key                              | What it does                                                            |
| -------------------------------- | ----------------------------------------------------------------------- |
| → / ↑                            | Raises the value by `step` (← and → swapped right to left)              |
| ← / ↓                            | Lowers the value by `step`                                              |
| Shift+arrow, Page Up / Page Down | Raises or lowers it by `largeStep` (10 by default)                      |
| Home / End                       | Sets it to `min` or `max`; in a range, as far as the other thumb allows |
| Tab                              | Moves to the next thumb: each one is its own Tab stop                   |

---

- Import: `import { Slider } from "@zonsh/ui"`
- Source: `packages/ui/src/components/slider.tsx`
- Primitive: `@base-ui/react/slider` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/slider.md`)
