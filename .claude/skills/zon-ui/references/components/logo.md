# Logo

```tsx
import { Eyebrow } from "@zonsh/ui";
import { LogoMark } from "@zonsh/ui/brand";

export function Marks() {
  return (
    <div className="flex flex-wrap items-end gap-12">
      {[16, 48, 96].map((size) => (
        <div key={size} className="flex flex-col items-start gap-4">
          <LogoMark size={size} label="zon" />
          <Eyebrow as="span">{size}px</Eyebrow>
        </div>
      ))}
    </div>
  );
}
```

The zon mark: a crescent moon, widest at the foot and thinning to two tips around a 30° opening, turned 14° — the artwork of zon.sh/logo.svg. It is flat, in one colour, `--logo`: ink `#141414` on light grounds, light `#f6f6f4` on dark, following the theme and `.theme-dark` / `.theme-night` regions. The lockup sets **zon** beside it in Licht Light, its x-height centred on the moon at any size.

**`Logo` and `LogoMark` are zon's own mark.** In any other product — a shop, a client's site, your own app — put that product's mark and name in the logo slots with `Wordmark`. See [Your own brand](#your-own-brand).

## Usage

```tsx
import { Logo, LogoMark } from "@zonsh/ui/brand";

<Logo variant="compact" href="/" />
<Logo product="ui" href="/" />
<LogoMark size={48} label="zon" />
```

- `variant="compact"` — the header logo: the mark, with the name sliding out on hover and focus.
- `product` — a lockup like **● zon/ui**; pass only the product's name.
- `href`, or `render` for a router link.

## When to use

- `Wordmark` — **your product's** lockup, in every logo slot of a product that isn't zon: a `SiteHeader`'s `logo`, a sidebar header, above a sign-in card.
- `Logo` — anywhere zon is named by its logo; `product` for a zon product's header.
- `LogoMark` — the mark alone: avatars, app icons, footers.
- `LogoLeft` / `LogoRight` — the two brackets, kept as art for the Spinner's `brackets` face, the bracket illustrations and AsciiField. They are not the logo.

## Examples

### Your own brand

`Wordmark` sets your mark and name like the zon lockup: the mark `size` px square, the name in Licht Light. The mark can be an inline SVG (in `currentColor`, it follows the theme), an `<img>` or an icon, or nothing.

```tsx
import { Wordmark } from "@zonsh/ui/brand";

// Your product's mark and name — replace both with your own.
<Wordmark href="/" mark={<img src="/mark.svg" alt="" />}>Acme</Wordmark>
<Wordmark href="/">Acme</Wordmark>
```

```tsx
import { Wordmark } from "@zonsh/ui/brand";

/** A placeholder mark for "Acme": replace it, and the name, with your product's own. */
function AcmeMark() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M3.5 20.5 12 3.5l8.5 17z" />
      <path d="M8 14.5h8" />
    </svg>
  );
}

export function YourBrand() {
  return (
    <div className="flex flex-wrap items-center gap-12">
      <Wordmark href="#top" mark={<AcmeMark />}>
        Acme
      </Wordmark>
      <Wordmark href="#top" mark={<AcmeMark />} size={28}>
        Acme
      </Wordmark>
      <Wordmark href="#top">Acme</Wordmark>
    </div>
  );
}
```

### Grounds

A night region on a light page gets the light mark.

```tsx
import { Logo } from "@zonsh/ui/brand";

export function Grounds() {
  return (
    <div className="grid w-full max-w-xl grid-cols-2 border border-border">
      {["theme-light", "theme-night"].map((scheme) => (
        <div key={scheme} className={`${scheme} flex aspect-[4/3] items-center justify-center bg-background`}>
          <Logo size={28} />
        </div>
      ))}
    </div>
  );
}
```

### Lockup

The mark and the wordmark.

```tsx
import { Logo } from "@zonsh/ui/brand";

export function Lockup() {
  return (
    <div className="flex flex-wrap items-center gap-12">
      <Logo />
      <Logo size={28} />
      <Logo size={40} />
    </div>
  );
}
```

### Sizes

16 to 64px.

```tsx
import { Eyebrow } from "@zonsh/ui";
import { Logo } from "@zonsh/ui/brand";

export function Sizes() {
  return (
    <div className="flex flex-col items-start gap-6">
      {[16, 20, 24, 28, 40, 64].map((size) => (
        // On a phone the larger lockups wrap onto a line of their own.
        <div key={size} className="flex flex-wrap items-center gap-x-6 gap-y-3">
          <Eyebrow as="span" className="w-10">
            {size}
          </Eyebrow>
          <Logo size={size} />
          <Logo product="ui" size={size} />
        </div>
      ))}
    </div>
  );
}
```

### Compact

Hover or Tab to it.

```tsx
import { Logo } from "@zonsh/ui/brand";

export function Compact() {
  return (
    <div className="flex flex-wrap items-center gap-12">
      <Logo variant="compact" href="#top" />
      <Logo variant="compact" href="#top" size={32} />
    </div>
  );
}
```

### Product

The mark and the product's full name, `zon/ui`.

```tsx
import { Logo } from "@zonsh/ui/brand";

export function Product() {
  return (
    <div className="flex flex-wrap items-center gap-12">
      <Logo product="ui" />
      <Logo product="ui" size={28} />
      <Logo product="Licht" size={28} />
    </div>
  );
}
```

### As link

`render` takes a router link.

```tsx
import { Logo } from "@zonsh/ui/brand";

export function AsLink() {
  return <Logo variant="compact" render={<a href="#top" />} />;
}
```

### Brackets

At the same `size` they line up as in the original artwork.

```tsx
import { LogoLeft, LogoRight } from "@zonsh/ui/brand";

export function Halves() {
  return (
    <div className="flex items-center gap-10">
      <LogoLeft size={64} />
      <LogoRight size={64} />
    </div>
  );
}
```

## Props

| Component                           | Prop       | Type                                                           | Default     |
| ----------------------------------- | ---------- | -------------------------------------------------------------- | ----------- |
| `Logo`                              | `variant`  | `"default" \| "compact"`                                       | `"default"` |
| `Logo`                              | `size`     | `number` — the mark's height in px                             | `20`        |
| `Logo`                              | `product`  | `string` — product name, set as `zon/<product>`                | —           |
| `Logo`                              | `open`     | `boolean` — compact only: hold the wordmark out                | `false`     |
| `Logo`                              | `href`     | `string` — renders an `<a>`                                    | —           |
| `Logo`                              | `render`   | `ReactElement \| (props) => ReactElement` — e.g. a router link | —           |
| `LogoMark`, `LogoLeft`, `LogoRight` | `size`     | `number` — visible artwork height in px; width follows         | `24`        |
| `LogoMark`, `LogoLeft`, `LogoRight` | `label`    | `string` — accessible name; without it the art is decorative   | —           |
| `Wordmark`                          | `children` | `ReactNode` — your product's name, in Licht Light              | required    |
| `Wordmark`                          | `mark`     | `ReactNode` — your mark: an SVG, an `<img>` or an icon         | —           |
| `Wordmark`                          | `size`     | `number` — the mark's height in px; the name follows           | `20`        |
| `Wordmark`                          | `href`     | `string` — renders an `<a>`; `render` takes a router link      | —           |

`size` is the **visible** artwork (for `LogoMark`, the moon's height and width). Other SVG / anchor attributes are forwarded. Data attributes: `data-slot`, `data-variant` and `data-open` (Logo). The reveal takes 240ms (1.6 × `--duration`) on `--ease`.

## Brand rules

- **Don't** ship zon's mark in someone else's product; use `Wordmark` with theirs.
- **Do** leave clear space of a quarter of the mark's height around it.
- **Do** start at 16px for the mark, and check anything smaller individually.
- **Do** let it take `--logo`. It has no other colours.
- **Do** place it on a quiet, solid surface over busy imagery.
- **Don't** stretch it or set width and height independently. Pass `size`.
- **Don't** rotate it further, mirror, recolour, outline, shadow or glow it. The 14° turn is part of the mark.
- **Don't** set the wordmark in another face, weight or capitals. It is lowercase Licht Light.
- **Don't** pass the prefix yourself — `product="ui"`, never `"zon/ui"`.

## Accessibility

- In the lockup the mark is `aria-hidden` and the wordmark is real text (in `compact` only visually collapsed), so "zon" — or "zon/ui" — always names the link.
- `LogoMark` with `label` renders `role="img"` and `aria-label`; without it, it is decorative.
- The compact reveal also opens on `:focus-visible`, with the 2px focus outline; under reduced motion it is instant.
- `Wordmark` works the same way: its mark is hidden, its name is text.

---

- Import: `import { Logo, LogoMark, LogoLeft, LogoRight, Wordmark } from "@zonsh/ui/brand"`
- Source: `packages/ui/src/components/logo.tsx`
