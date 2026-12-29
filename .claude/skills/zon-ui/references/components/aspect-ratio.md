# Aspect Ratio

```tsx
import { AspectRatio } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";

export function Basic() {
  return (
    <AspectRatio ratio={16 / 9} className="max-w-xl surface-container">
      <Illustration name="editorial/automation" priority />
    </AspectRatio>
  );
}
```

A full-width box that keeps its proportions; its direct child fills it, so the media never sets the height. It has no surface or radius — give it the material of what it is.

## Usage

```tsx
import { AspectRatio } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";

<AspectRatio ratio={16 / 9}>
  <Illustration name="editorial/integration" />
</AspectRatio>;
```

The one prop is `ratio` (width ÷ height: `16 / 9`, `4 / 3`, `1`). An unusable ratio (0, negative, `NaN`, `Infinity`) falls back to square.

## When to use

- Illustrations, covers, screenshots and video embeds whose height follows their width.
- Reserving space before media loads.
- Not for text: it must grow with its length.

## Examples

### Ratios

```tsx
import { AspectRatio } from "@zonsh/ui";

export function Ratios() {
  return (
    <div className="grid w-full max-w-2xl grid-cols-3 items-start gap-4">
      {[
        { label: "1 / 1", ratio: 1 },
        { label: "4 / 3", ratio: 4 / 3 },
        { label: "16 / 9", ratio: 16 / 9 },
      ].map(({ label, ratio }) => (
        <figure key={label} className="m-0 flex flex-col gap-2">
          <AspectRatio ratio={ratio} className="blueprint border border-field-edge [--cell:16px]">
            <div className="flex items-center justify-center font-mono text-xs text-muted-foreground">
              {label}
            </div>
          </AspectRatio>
        </figure>
      ))}
    </div>
  );
}
```

### In a card

A card cover: `[--card-padding:0] overflow-hidden` on the card, then pad the content.

```tsx
import { AspectRatio, Card, CardDescription, CardHeader, CardTitle } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";

export function InCard() {
  return (
    <Card className="max-w-sm gap-0 overflow-hidden [--card-padding:0]">
      <AspectRatio ratio={4 / 3} className="border-b border-field-edge">
        <Illustration name="editorial/integration" priority />
      </AspectRatio>
      <CardHeader className="p-6">
        <CardTitle>Writing for the web</CardTitle>
        <CardDescription>
          A short course on clear headlines, scannable paragraphs and links that say where they go.
        </CardDescription>
      </CardHeader>
    </Card>
  );
}
```

## Props

| Prop    | Type                                     | Default |
| ------- | ---------------------------------------- | ------- |
| `ratio` | `number` — width ÷ height, e.g. `16 / 9` | `1`     |

All `<div>` props are forwarded; `style` is merged after the ratio. The direct child gets `absolute inset-0 size-full`. Add `object-cover` to a photo that should crop to fill; illustrations keep their `object-contain`. Data attribute: `data-slot="aspect-ratio"`.

## Brand rules

- **Do** take the radius of what it is: none for a region, `rounded-card` only when the box is itself an object.
- **Do** frame a region with `surface-container` or a `--field-edge` border, not a shadow.
- **Don't** give the child a fixed height; the ratio sets it.
- **Don't** stretch the logo or an illustration to fill a ratio — keep `object-contain`.

## Accessibility

- `AspectRatio` adds no semantics. The media inside needs its own `alt` (or `alt=""` / `aria-hidden` when decorative), and video needs captions.

---

- Import: `import { AspectRatio } from "@zonsh/ui"`
- Source: `packages/ui/src/components/aspect-ratio.tsx`
