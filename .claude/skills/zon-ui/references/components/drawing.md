# Drawing

```tsx
import { DrawingHorizon } from "@zonsh/ui/drawing";

/** The horizon as the ground of a closing section, on the night ground. */
export function Horizon() {
  return (
    <section className="theme-night relative w-full overflow-hidden bg-background px-6 pt-16 pb-[28%] text-center text-foreground">
      <p className="relative z-1 display text-[32px]">Ready when you are</p>
      <DrawingHorizon className="pointer-events-none absolute inset-x-0 bottom-0 aspect-[2/1] h-auto w-full" />
    </section>
  );
}
```

The [illustration library](illustration.md)'s drawings, one component each, from `@zonsh/ui/drawing`. They draw what `<Illustration name="drawing/…" />` draws — monochrome lines in `currentColor`, following the theme — but a build takes only the drawings it imports, where `Illustration` brings in the whole library.

## Usage

```tsx
import { DrawingHorizon } from "@zonsh/ui/drawing";

<footer className="theme-night relative overflow-hidden bg-background">
  {/* … */}
  <DrawingHorizon className="pointer-events-none absolute inset-x-0 bottom-0 aspect-[2/1] h-auto w-full" />
</footer>;
```

The props you'll reach for: `className` (size it by width), `variant`, and `title` when it carries meaning.

## When to use

- **One or two drawings on a page** — a horizon under a footer, an eclipse on a cover.
- Isometric figures, sheets, editorial images or a name picked at runtime: `Illustration` from `@zonsh/ui/illustration`.
- Not as icons or a logo. `DrawingBracketConstruction` is a drawing _of_ zon's mark, for zon's own pages.

## Examples

### Variants

Each takes its library entry's variants; the first is the default.

```tsx
import { DrawingCrescent, DrawingEclipse } from "@zonsh/ui/drawing";

/** Two drawings with their variants, each at its own size. */
export function Variants() {
  return (
    <div className="grid w-full grid-cols-2 items-center gap-8 sm:grid-cols-4">
      <DrawingEclipse />
      <DrawingEclipse variant="guides" />
      <DrawingCrescent />
      <DrawingCrescent variant="guides" title="A crescent with its construction lines" />
    </div>
  );
}
```

## Props

| Component                    | Variants            | Library id                     |
| ---------------------------- | ------------------- | ------------------------------ |
| `DrawingHorizon`             | `default`           | `drawing/horizon`              |
| `DrawingEclipse`             | `default`, `guides` | `drawing/eclipse`              |
| `DrawingCrescent`            | `default`, `guides` | `drawing/crescent`             |
| `DrawingNibStudy`            | `default`, `plain`  | `drawing/nib-study`            |
| `DrawingElevationGuides`     | `default`, `plain`  | `drawing/elevation-guides`     |
| `DrawingBracketConstruction` | `default`, `filled` | `drawing/bracket-construction` |

Every one takes:

| Prop        | Type                                               | Default     |
| ----------- | -------------------------------------------------- | ----------- |
| `variant`   | the drawing's variants                             | `"default"` |
| `title`     | `string` — accessible name; omit it for decoration | —           |
| `className` | `string` — size it by width; the height follows    | —           |
| `style`     | `CSSProperties`                                    | —           |

The SVG carries `data-slot="illustration"`, `data-kind="drawing"`, `data-name` (the library id) and `data-variant`, like the same drawing drawn by `Illustration`.

## Brand rules

- **Do** pick a drawing for what it means (see the [library](illustration.md)): the horizon closes a page, the crescent begins one.
- **Don't** colour a drawing or give it a box: it is line art on the ground it sits on.

## Accessibility

- Decorative by default (`aria-hidden`). Give it a `title` when it carries meaning the text beside it does not; it becomes an `img` with that name.

---

- Import: `import { DrawingHorizon, DrawingEclipse, DrawingCrescent, DrawingNibStudy, DrawingElevationGuides, DrawingBracketConstruction } from "@zonsh/ui/drawing"`
- Source: `packages/ui/src/components/drawing.tsx`
