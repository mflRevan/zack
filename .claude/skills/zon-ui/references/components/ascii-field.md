# AsciiField

```tsx
import { AsciiField } from "@zonsh/ui/brand";

export function Brackets() {
  return (
    <div className="relative h-[420px] w-full overflow-hidden">
      <AsciiField />
    </div>
  );
}
```

A canvas of Licht Mono characters whose densest gather into a soft silhouette — the two brackets or the zon crescent — while a few flicker and the field brightens under the pointer. It inks with `currentColor` at low alpha, so it follows the theme (and `.theme-night` / `.theme-dark` scopes). The brackets come from `assets/logo.svg`, never stretched; on wide containers they open apart to frame centred content.

## Usage

```tsx
import { AsciiField } from "@zonsh/ui/brand";

<section className="relative min-h-[560px]">
  <AsciiField mask="crescent" />
  {/* the headline and actions, above it */}
</section>;
```

It fills its nearest positioned ancestor (`absolute inset-0`): give that parent `relative` and a height. The props you'll reach for: `mask`, `spread`, `intensity`.

## When to use

- Behind a home page's opening view, or a closing CTA on a dark ground.
- Once per page; a second makes it wallpaper.

## Examples

### Crescent

`mask="crescent"`: the mark, tilted 14°, the dark side empty with a faint limb. `spread` does not apply.

```tsx
import { AsciiField } from "@zonsh/ui/brand";

export function Crescent() {
  return (
    <div className="relative h-[420px] w-full overflow-hidden">
      <AsciiField mask="crescent" />
    </div>
  );
}
```

### Logo spacing

`spread={0}` keeps the logo's spacing, for square or portrait frames.

```tsx
import { AsciiField } from "@zonsh/ui/brand";

export function LogoSpacing() {
  return (
    <div className="relative mx-auto aspect-square w-full max-w-[420px] overflow-hidden">
      <AsciiField spread={0} density={1.4} />
    </div>
  );
}
```

### Texture

`mask="none"`: an even texture, no silhouette.

```tsx
import { AsciiField } from "@zonsh/ui/brand";

export function Texture() {
  return (
    <div className="relative h-[240px] w-full overflow-hidden">
      <AsciiField mask="none" intensity={0.8} />
    </div>
  );
}
```

## Props

| Prop        | Type                                 | Default      |
| ----------- | ------------------------------------ | ------------ |
| `density`   | `number` (0.5–1.6)                   | `1` (13px)   |
| `intensity` | `number` (0–1.5)                     | `1`          |
| `mask`      | `"brackets" \| "crescent" \| "none"` | `"brackets"` |
| `spread`    | `number` (0–1)                       | `1`          |
| `seed`      | `number`                             | `7`          |
| `className` | `string`                             | —            |

Colour comes from `currentColor`: change it with a text class (`text-foreground-soft`), not a prop. All other `<div>` props are forwarded. Slot: `ascii-field`; `data-mask` reflects the mask.

## Motion and performance

- Canvas at `devicePixelRatio` (max 2), drawn from a glyph atlas at ~30fps.
- Pauses when offscreen (`IntersectionObserver`) and when the tab is hidden.
- **Fully static** under `prefers-reduced-motion`, on coarse pointers and below 768px: one frame, redrawn only on resize or theme change.
- Re-inks on theme change and once Licht Mono loads.

## Brand rules

- **Do** keep it quiet; the headline above it is the first read.
- **Do** use it on its own — not with a `Starfield` or `GlowOrb` in the same composition.
- **Don't** use it as or in place of the logo; it is an illustration of the logo's silhouette. The logo always uses the supplied vectors.
- **Don't** tint it: colour on a backdrop is decoration — no hues, no neon, no gradients.
- **Don't** set body text or headlines in ASCII; it is a supporting visual language.

## Accessibility

- Always `aria-hidden` and `pointer-events-none`; it never takes focus or pointer events from the content above.
- No motion under `prefers-reduced-motion`.

---

- Import: `import { AsciiField } from "@zonsh/ui/brand"`
- Source: `packages/ui/src/components/ascii-field.tsx`
