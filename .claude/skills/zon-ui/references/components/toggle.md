# Toggle

```tsx
import { Toggle } from "@zonsh/ui";
import { ArchiveIcon } from "lucide-react";

export function Basic() {
  return (
    <Toggle>
      <ArchiveIcon />
      Show archived projects
    </Toggle>
  );
}
```

A secondary button that stays pressed. Off, it is quiet, and hover only brightens the ink. On, it sinks in: `--control-hover` fill, a deeper inset, the 1px `--control-focus` edge and full ink. Never a colour fill.

## Usage

```tsx
import { Toggle } from "@zonsh/ui";
import { Grid3x3Icon } from "lucide-react";

<Toggle>
  <Grid3x3Icon />
  Show grid
</Toggle>;
```

- `pressed` / `onPressedChange` — control it.
- `size` — `sm`, `default`, `icon`, `icon-sm`.
- `aria-label` — required when icon-only.

## When to use

- One on/off tool: "Show grid", bold. A choice of options: `ToggleGroup`; a saved value: `Checkbox` or `Switch`.

## Examples

### Off and on

```tsx
import { Toggle } from "@zonsh/ui";
import { Grid3x3Icon } from "lucide-react";

export function States() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Toggle>
        <Grid3x3Icon />
        Show grid
      </Toggle>
      <Toggle defaultPressed>
        <Grid3x3Icon />
        Show grid
      </Toggle>
    </div>
  );
}
```

### Icon only

Circular; always with an `aria-label`.

```tsx
import { Toggle } from "@zonsh/ui";
import { BoldIcon, ItalicIcon, UnderlineIcon } from "lucide-react";

export function IconOnly() {
  return (
    <div className="flex items-center gap-2">
      <Toggle size="icon" aria-label="Bold" defaultPressed>
        <BoldIcon />
      </Toggle>
      <Toggle size="icon" aria-label="Italic">
        <ItalicIcon />
      </Toggle>
      <Toggle size="icon" aria-label="Underline">
        <UnderlineIcon />
      </Toggle>
    </div>
  );
}
```

### Sizes

`sm` 30px, `default` 38px; icon circles 30 and 36px.

```tsx
import { Toggle } from "@zonsh/ui";
import { Grid3x3Icon, PinIcon } from "lucide-react";

export function Sizes() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Toggle size="sm">
        <Grid3x3Icon />
        Show grid
      </Toggle>
      <Toggle defaultPressed>
        <Grid3x3Icon />
        Show grid
      </Toggle>
      <Toggle size="icon-sm" aria-label="Pin this view">
        <PinIcon />
      </Toggle>
      <Toggle size="icon" aria-label="Pin this view" defaultPressed>
        <PinIcon />
      </Toggle>
    </div>
  );
}
```

### Disabled

```tsx
import { Toggle } from "@zonsh/ui";

export function Disabled() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Toggle disabled>Show archived projects</Toggle>
      <Toggle disabled defaultPressed>
        Show archived projects
      </Toggle>
    </div>
  );
}
```

## Props

| Prop              | Type                                       | Default     |
| ----------------- | ------------------------------------------ | ----------- |
| `size`            | `"sm" \| "default" \| "icon" \| "icon-sm"` | `"default"` |
| `pressed`         | `boolean`                                  | —           |
| `defaultPressed`  | `boolean`                                  | `false`     |
| `onPressedChange` | `(pressed: boolean, details) => void`      | —           |
| `disabled`        | `boolean`                                  | `false`     |

Other `<button>` props are forwarded. Data attributes: `data-size`, `data-pressed`, `data-disabled`.

## Brand rules

- **Do** keep the label constant; "Show" never becomes "Hide".
- **Don't** fill it with `--primary` or make off look pressed.
- **Don't** size it with `h-*` or padding; use `size`.

## Accessibility

- A `<button>` with `aria-pressed`; icon-only needs `aria-label`; a flush 2px `--control-focus` outline.

### Keyboard

| Key           | What it does                   |
| ------------- | ------------------------------ |
| Enter / Space | Presses or releases the toggle |

---

- Import: `import { Toggle } from "@zonsh/ui"`
- Source: `packages/ui/src/components/toggle.tsx`
- Primitive: `@base-ui/react/toggle` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/toggle.md`)
