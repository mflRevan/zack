# Separator

```tsx
import { Separator } from "@zonsh/ui";

export function Horizontal() {
  return (
    <div className="flex max-w-xl flex-col gap-6">
      <p className="m-0 text-[15px] text-foreground-soft">
        Your order has been packed and will leave the warehouse today.
      </p>
      <Separator />
      <p className="m-0 text-[15px] text-foreground-soft">
        You will get a tracking link as soon as it ships.
      </p>
    </div>
  );
}
```

The 1px `border/60` rule that does most of the grouping here, horizontal or vertical, optionally with a mono label.

## Usage

```tsx
import { Separator } from "@zonsh/ui";

<Separator />
<Separator label="or" />
<Separator orientation="vertical" />
```

`orientation` and `label` (horizontal only) are its props.

## When to use

- Between sections, settings groups or list items — before any box.
- Vertically between inline groups: header actions, meta lines.
- Labelled, to divide alternatives ("or") or number a section.

## Examples

### Labelled

```tsx
import { Separator } from "@zonsh/ui";

export function Labelled() {
  return (
    <div className="flex max-w-xl flex-col gap-8">
      <Separator label="or" />
      <Separator label="02 — Chapters" />
    </div>
  );
}
```

### Vertical

It stretches to its flex row's height.

```tsx
import { Separator } from "@zonsh/ui";

export function Vertical() {
  return (
    <div className="flex items-center gap-4 font-mono text-[13px] text-foreground-soft">
      <span>Cologne</span>
      <Separator orientation="vertical" />
      <span>12 May</span>
      <Separator orientation="vertical" />
      <span>6 min read</span>
    </div>
  );
}
```

## Props

| Prop          | Type                          | Default        |
| ------------- | ----------------------------- | -------------- |
| `orientation` | `"horizontal" \| "vertical"`  | `"horizontal"` |
| `label`       | `ReactNode` — horizontal only | —              |

Base UI `Separator` props are forwarded. Data: `data-orientation`, and `data-labelled` when a label is set.

## Brand rules

- **Do** reach for a rule and whitespace before a `Card`.
- **Do** keep labels to a word or an index ("or", "02").
- **Don't** thicken it, darken it to `foreground`, or use dashed lines.
- **Don't** set a rule against a bordered box; the border separates already.

## Accessibility

- `role="separator"` with `aria-orientation`; a label is part of it, so keep it short.
- A decorative rule inside a component can be a CSS border.

---

- Import: `import { Separator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/separator.tsx`
- Primitive: `@base-ui/react/separator` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/separator.md`)
