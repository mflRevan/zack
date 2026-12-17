# Carousel

```tsx
import { Illustration, SpecSheet } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

const sheets = [
  {
    index: "05.1",
    eyebrow: "The o, at totality",
    tone: "night",
    art: <Illustration name="drawing/eclipse" />,
  },
  {
    index: "05.2",
    eyebrow: "Stress axis 14°",
    tone: "paper",
    art: <Illustration name="drawing/nib-study" />,
  },
  { index: "05.3", eyebrow: "Crescent", tone: "night", art: <Illustration name="drawing/crescent" /> },
  { index: "05.4", eyebrow: "Horizon", tone: "night", art: <Illustration name="drawing/horizon" /> },
  {
    index: "05.5",
    eyebrow: "Elevation guides",
    tone: "paper",
    art: <Illustration name="drawing/elevation-guides" />,
  },
  {
    index: "05.6",
    eyebrow: "Bracket, construction",
    tone: "paper",
    art: <Illustration name="drawing/bracket-construction" />,
  },
] as const;

export function Basic() {
  return (
    <Carousel aria-label="Spec sheets" className="w-full max-w-2xl">
      <CarouselContent>
        {sheets.map((sheet) => (
          <CarouselItem key={sheet.index}>
            <SpecSheet tone={sheet.tone} index={sheet.index} eyebrow={sheet.eyebrow} marks>
              {sheet.art}
            </SpecSheet>
          </CarouselItem>
        ))}
      </CarouselContent>
      <div className="flex items-center justify-between gap-4">
        <CarouselDots />
        <div className="flex gap-2">
          <CarouselPrevious />
          <CarouselNext />
        </div>
      </div>
    </Carousel>
  );
}
```

Slides moved one at a time: spec sheets, illustrations, a short walkthrough. Built on Embla, so drag, swipe and loop just work. Prev/next are circular secondary icon buttons; `CarouselDots` is a rail of hairline ticks (the current one long, in foreground ink, following a drag too) or a mono "01 / 07" counter. Right to left the slides, keys and buttons mirror; the counter keeps its order. Reduced motion makes every move instant.

## Usage

Import from `@zonsh/ui/carousel`, and add the optional peer `embla-carousel-react`.

```bash
pnpm add embla-carousel-react
```

```tsx
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

<Carousel aria-label="Spec sheets">
  <CarouselContent>
    <CarouselItem>…</CarouselItem>
    <CarouselItem>…</CarouselItem>
  </CarouselContent>
  <div className="flex items-center justify-between">
    <CarouselDots />
    <div className="flex gap-2">
      <CarouselPrevious />
      <CarouselNext />
    </div>
  </div>
</Carousel>;
```

Place the controls yourself, on one row under the slides. The props you'll reach for: `aria-label`, `opts` (`loop`, `align`) and `CarouselDots.variant`.

## When to use

- A sequence where one item at a time is the point: specimens, illustrations, a few walkthrough screenshots.
- Several items per view when the row is a teaser for a full page.
- Not for content people compare or read in full (use a `Grid`, `SpecSheetGrid` or list), nor for switching panels (`Tabs`).

## Examples

### Index counter

`variant="index"` shows a mono "01 / 06", announced as it changes. With `loop` the buttons never disable.

```tsx
import { Illustration, SpecSheet } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

// sheets: as in the first example on this page that uses them.

export function IndexCounter() {
  return (
    <Carousel aria-label="Illustrations" opts={{ loop: true }} className="w-full max-w-2xl">
      <CarouselContent>
        {sheets.map((sheet) => (
          <CarouselItem key={sheet.index}>
            <SpecSheet tone="paper" index={sheet.index} eyebrow={sheet.eyebrow}>
              {sheet.art}
            </SpecSheet>
          </CarouselItem>
        ))}
      </CarouselContent>
      <div className="flex items-center justify-between gap-4 border-t border-border/60 pt-4">
        <CarouselDots variant="index" />
        <div className="flex gap-2">
          <CarouselPrevious />
          <CarouselNext />
        </div>
      </div>
    </Carousel>
  );
}
```

### Several per view

A basis on `CarouselItem` (`sm:basis-1/2 lg:basis-1/3`) and `align: "start"`. Ticks count positions, not slides.

```tsx
import { Illustration, SpecSheet } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

// sheets: as in the first example on this page that uses them.

export function SeveralPerView() {
  return (
    <Carousel aria-label="Spec sheets" opts={{ align: "start" }} className="@container w-full max-w-3xl">
      <CarouselContent>
        {sheets.map((sheet) => (
          <CarouselItem key={sheet.index} className="basis-full @md:basis-1/2 @2xl:basis-1/3">
            <SpecSheet tone={sheet.tone} index={sheet.index}>
              {sheet.art}
            </SpecSheet>
          </CarouselItem>
        ))}
      </CarouselContent>
      <div className="flex items-center justify-between gap-4">
        <CarouselDots />
        <div className="flex gap-2">
          <CarouselPrevious />
          <CarouselNext />
        </div>
      </div>
    </Carousel>
  );
}
```

### Rounded pictures

Pictures are objects and may take 20px corners: `rounded-card overflow-hidden` on the slide's content, never the slide.

```tsx
import { Illustration, SpecSheet } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

// sheets: as in the first example on this page that uses them.

/** The same spec sheets, as pictures: each in the card's 20px corners. */
export function Rounded() {
  return (
    <Carousel
      aria-label="Spec sheets, rounded"
      opts={{ align: "start" }}
      className="@container w-full max-w-3xl"
    >
      <CarouselContent>
        {sheets.map((sheet) => (
          <CarouselItem key={sheet.index} className="basis-full @md:basis-1/2">
            <SpecSheet
              tone={sheet.tone}
              index={sheet.index}
              eyebrow={sheet.eyebrow}
              className="overflow-hidden rounded-card"
            >
              {sheet.art}
            </SpecSheet>
          </CarouselItem>
        ))}
      </CarouselContent>
      <div className="flex items-center justify-between gap-4">
        <CarouselDots />
        <div className="flex gap-2">
          <CarouselPrevious />
          <CarouselNext />
        </div>
      </div>
    </Carousel>
  );
}
```

### Vertical

Give the viewport a height with `viewportClassName`; the tick rail turns upright.

```tsx
import { Illustration, SpecSheet } from "@zonsh/ui/illustration";
import { Carousel, CarouselContent, CarouselDots, CarouselItem, CarouselNext, CarouselPrevious } from "@zonsh/ui/carousel";

// sheets: as in the first example on this page that uses them.

export function Vertical() {
  return (
    <Carousel
      aria-label="Spec sheets"
      orientation="vertical"
      className="w-full max-w-md flex-row items-center gap-4"
    >
      {/* The window takes the sheets' own 4:3 from its width, so a sheet is never cut. */}
      <CarouselContent viewportClassName="aspect-[4/3] min-w-0 flex-1">
        {sheets.slice(0, 4).map((sheet) => (
          <CarouselItem key={sheet.index}>
            <SpecSheet
              tone={sheet.tone}
              index={sheet.index}
              eyebrow={sheet.eyebrow}
              className="h-full w-full"
            >
              {sheet.art}
            </SpecSheet>
          </CarouselItem>
        ))}
      </CarouselContent>
      <div className="flex flex-col items-center gap-2">
        <CarouselPrevious />
        <CarouselDots />
        <CarouselNext />
      </div>
    </Carousel>
  );
}
```

## Props

| Prop                                | Type                                            | Default         |
| ----------------------------------- | ----------------------------------------------- | --------------- |
| `Carousel.orientation`              | `"horizontal" \| "vertical"`                    | `"horizontal"`  |
| `Carousel.opts`                     | Embla options — `loop`, `align`, `startIndex` … | —               |
| `Carousel.plugins`                  | Embla plugins                                   | —               |
| `Carousel.setApi`                   | `(api) => void` — the Embla instance            | —               |
| `Carousel.aria-label`               | `string` — name the region                      | —               |
| `CarouselContent.viewportClassName` | `string` — the clipping viewport                | —               |
| `CarouselDots.variant`              | `"ticks" \| "index"`                            | `"ticks"`       |
| `CarouselDots.getLabel`             | `(slide, total) => string`                      | "Go to slide …" |
| `CarouselPrevious` / `CarouselNext` | `Button` props                                  | secondary, icon |

`useCarousel()` returns `{ api, orientation, selectedIndex, snapCount, canScrollPrev, canScrollNext, scrollPrev, scrollNext, scrollTo, reducedMotion }` for your own controls inside a `Carousel`. Slides have a built-in 16px gutter. The current tick carries `data-active` and `aria-current`.

`Carousel` takes `labels` (`Partial<CarouselMessages>`: `previous`, `next`, `goTo`, `of`, and the `carousel` and `slide` role descriptions); a `LocaleProvider` sets them for every carousel (`messages.carousel`).

## Brand rules

- **Do** use the tick rail or the mono index to say where you are.
- **Do** keep prev/next as the circular secondary buttons, side by side.
- **Don't** use round dots, coloured indicators or arrows floating over the artwork.
- **Don't** autoplay content people read. With the autoplay plugin, stop on hover and focus, and never under reduced motion.
- **Don't** give artwork slides the card material; a `SpecSheet` or illustration has its own ground.

## Accessibility

- The root is a `role="region"` with `aria-roledescription="carousel"`; name it with `aria-label`. Each slide is a `role="group"` with `aria-roledescription="slide"`.
- Prev/next are named "Previous slide" and "Next slide" and disable at the ends unless looping. Each tick is a button named "Go to slide 3 of 6"; the index counter is a polite live region.

### Keyboard

| Key           | What it does                                                                                       |
| ------------- | -------------------------------------------------------------------------------------------------- |
| Tab           | Moves through the slides' content, the previous and next buttons and the ticks                     |
| ← / →         | Moves to the previous or next slide while the focus is inside the carousel (swapped right to left) |
| ↑ / ↓         | Moves to the previous or next slide in a vertical carousel                                         |
| Enter / Space | Moves to the previous or next slide from its button, or to a slide from its tick                   |

The arrows are left alone in a text field, select, slider or anything editable inside a slide. Right to left (`dir="rtl"` or a `DirectionProvider`) they swap, and so do the slides, unless `opts.direction` says otherwise.

---

- Import: `import { Carousel, CarouselContent, CarouselItem, CarouselPrevious, CarouselNext, CarouselDots, useCarousel } from "@zonsh/ui/carousel"`
- Source: `packages/ui/src/components/carousel.tsx`
