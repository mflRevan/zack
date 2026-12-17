# Lightbox

```tsx
import { Lightbox, LightboxGrid, type LightboxImage } from "@zonsh/ui";

const EDITORIAL = `${import.meta.env.BASE_URL}illustrations/editorial/`;

const step = (name: string, title: string, caption: string): LightboxImage => ({
  src: `${EDITORIAL}${name}.webp`,
  thumbnail: `${EDITORIAL}${name}-640.webp`,
  alt: title,
  caption,
});

/* The seven steps of a software project, drawn for the illustration library. */
const steps: LightboxImage[] = [
  step("process-discovery", "First call", "Step 1 — a first conversation about what is needed."),
  step("process-analysis", "Process analysis", "Step 2 — mapping how the work is done today."),
  step("process-concept", "Solution concept", "Step 3 — a concrete plan to agree on."),
  step("process-prototype", "Prototype", "Step 4 — a first working version to try."),
  step("process-development", "Development", "Step 5 — building it out."),
  step("process-testing", "Testing and deployment", "Step 6 — testing, then shipping."),
  step("process-maintenance", "Maintenance", "Step 7 — keeping it running, and improving it."),
];

export function Basic() {
  return (
    <div className="w-full max-w-2xl">
      {/* Black line art on a transparent ground: inverted on the viewer's black, as on a dark page. */}
      <Lightbox items={steps} imageClassName="invert">
        <LightboxGrid columns={4} className="[&_img]:p-[6%] dark:[&_img]:invert" />
      </Lightbox>
    </div>
  );
}
```

Images opened large, one at a time. Each thumbnail is a button that opens a full-screen viewer on black — in the light theme too, so every image sits on the same dark — with a mono "03 / 12" counter, a caption, and previous and next at the sides.

## Usage

```tsx
import { Lightbox, LightboxGrid } from "@zonsh/ui";

const photos = [
  {
    src: "/photos/kitchen.jpg",
    thumbnail: "/photos/kitchen-640.jpg",
    alt: "Kitchen with an oak worktop",
    caption: "Kitchen, east window",
  },
  { src: "/photos/hall.jpg", thumbnail: "/photos/hall-640.jpg", alt: "Hall with the original tiles" },
];

<Lightbox items={photos}>
  <LightboxGrid columns={4} />
</Lightbox>;
```

- `items` — `src`, a required `alt`, and a `thumbnail` and `caption` where you have them.
- `columns` on `LightboxGrid` — 2 to 6, fewer on a phone.
- `download` / `loop` — a Download button per image; wrap from last to first.

Zoom with a double click or tap (to the image's own pixels, at least 2×), the wheel, a pinch or the zoom button; drag to pan. A click on the black, Escape or the close button closes it. The large image loads when opened, its neighbours in the background.

## When to use

- Photos and figures people want larger: a listing's photos, an article's figures, screenshots on a report.
- `LightboxGrid` for a grid; `LightboxTrigger` around your own thumbnail — a file row, a figure in the text.
- Slides that move in place are a Carousel; a PDF, the PDF Viewer; a video, the Video Player.

## Examples

### Own triggers and download

`LightboxTrigger index={i}` opens the viewer from anything you draw. `download: "…"` on an image saves another file, such as the original; `false` hides its button.

```tsx
import { Lightbox, LightboxTrigger, type LightboxImage } from "@zonsh/ui";
import { FileImageIcon } from "lucide-react";

const FILES = `${import.meta.env.BASE_URL}files/`;

/* The files attached to a bug report, opened from a list. */
const attachments: LightboxImage[] = [
  {
    src: `${FILES}package-updates.png`,
    alt: "Screenshot of the update notes: three packages have updates",
    caption: "package-updates.png — the notes the update check wrote, 704 × 527",
  },
  {
    src: `${FILES}eclipse-poster.jpg`,
    alt: "Poster frame of the eclipse clip at totality",
    caption: "eclipse-poster.jpg — the poster frame of the clip, 3840 × 2160",
  },
];

export function Attachments() {
  return (
    <div className="w-full max-w-md">
      <Lightbox items={attachments} download loop>
        <ul className="m-0 flex list-none flex-col p-0">
          {attachments.map((file, i) => (
            <li key={file.src} className="border-b border-border/60 last:border-b-0">
              <LightboxTrigger
                index={i}
                className="flex w-full items-center gap-3 rounded-item bg-transparent px-2 py-2 text-start text-sm text-foreground hover:bg-control-hover"
              >
                <img
                  src={file.src}
                  alt=""
                  className="size-10 shrink-0 rounded-checkbox border border-field-edge object-cover"
                />
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium">{file.alt}</span>
                  <span className="block truncate font-mono text-[12px] text-muted-foreground">
                    {file.src.split("/").pop()}
                  </span>
                </span>
                <FileImageIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
              </LightboxTrigger>
            </li>
          ))}
        </ul>
      </Lightbox>
    </div>
  );
}
```

### One figure

A single image opens without counter or arrows, to be zoomed.

```tsx
import { Lightbox, LightboxTrigger, type LightboxImage } from "@zonsh/ui";

// FILES: as in the first example on this page that uses them.

/* One figure in an article, opened large to read its detail. */
const figure: LightboxImage[] = [
  {
    src: `${FILES}eclipse-poster.jpg`,
    alt: "A drawn total eclipse: the moon's disc ringed by the corona",
    caption:
      "Totality, drawn for the eclipse clip: the corona shows only while the moon covers the whole sun.",
  },
];

export function Figure() {
  return (
    <figure className="m-0 flex w-full max-w-lg flex-col gap-3">
      <Lightbox items={figure}>
        <LightboxTrigger
          index={0}
          className="block overflow-hidden rounded-button border border-field-edge bg-black p-0"
        >
          <img src={figure[0]!.src} alt={figure[0]!.alt} className="aspect-video w-full object-cover" />
        </LightboxTrigger>
      </Lightbox>
      <figcaption className="text-[13px] text-muted-foreground">
        Fig. 2 — Totality. Select the image to see it full size; double-click or pinch to zoom.
      </figcaption>
    </figure>
  );
}
```

## Props

### Lightbox

| Prop             | Type                                                                     | Default |
| ---------------- | ------------------------------------------------------------------------ | ------- |
| `items`          | `LightboxItem[]` — images, or files of any kind                          | —       |
| `index`          | `number` — the item shown; with `open`, opens the viewer from code at it | —       |
| `defaultIndex`   | `number`                                                                 | `0`     |
| `onIndexChange`  | `(index) => void`                                                        | —       |
| `open`           | `boolean`                                                                | —       |
| `defaultOpen`    | `boolean`                                                                | `false` |
| `onOpenChange`   | `(open) => void`                                                         | —       |
| `loop`           | `boolean`                                                                | `false` |
| `download`       | `boolean`                                                                | `false` |
| `imageClassName` | `string` — on the large image                                            | —       |
| `labels`         | `Partial<LightboxMessages>`                                              | English |

An image in `items` is `{ src, alt, thumbnail?, caption?, srcSet?, sizes?, download? }` (`LightboxImage`); a file adds `kind?`, `type?`, `name?`, `size?`, `poster?`, `text?` and `language?` (`LightboxItem`). `alt` is required: it names the thumbnail and the image.

A transparent image can vanish on black: `imageClassName="invert"` turns line art white, `bg-white` puts a logo on paper.

### LightboxGrid, LightboxTrigger

`LightboxGrid` takes `columns` and `<ul>` props. `LightboxTrigger` takes `index` and the props of Base UI's `Button`, `render` included.

The viewer's parts carry `data-slot`: `lightbox-content`, `lightbox-stage` (with `data-zoomed`), `lightbox-image`, `lightbox-counter`, `lightbox-caption`, `lightbox-previous`, `lightbox-next`, `lightbox-zoom`, `lightbox-download`, `lightbox-close`.

## Brand rules

- **Do** write an `alt` that says what each image shows, and a caption when there is more to say.
- **Do** give large images a `thumbnail`.
- **Do** keep the ground black in both themes.
- **Don't** put text in images to be read here; it cannot be searched or translated.
- **Don't** use it for a small image already readable on the page.

## Accessibility

- A modal Dialog named "Image viewer": focus stays inside and returns on close to the thumbnail last shown, or whatever opened it.
- Each thumbnail is a button named by its `alt`, with `aria-haspopup="dialog"`.
- A polite live region reads each change: "Image 3 of 7: Solution concept"; the visible counter is hidden.
- Previous and Next stay focusable at the ends (without `loop`).
- Under reduced motion nothing transitions; a swipe still follows the finger.
- Words come from `labels` or `messages.lightbox`.

### Keyboard

| Key             | What it does                                                                               |
| --------------- | ------------------------------------------------------------------------------------------ |
| Enter / Space   | Opens the viewer on the focused thumbnail's image                                          |
| ← / →           | Shows the previous or next image at rest (swapped right to left)                           |
| ← → ↑ ↓         | Zoomed in: looks around the image, a sixth of the view at a time, the way the arrow points |
| Shift+← / →     | Zoomed in: shows the previous or next image all the same                                   |
| Home / End      | Shows the first or last image                                                              |
| + / =           | Zooms in                                                                                   |
| -               | Zooms out                                                                                  |
| 0               | Resets the zoom                                                                            |
| Tab / Shift+Tab | Moves through the viewer's buttons; the focus stays in the viewer                          |
| Escape          | Closes the viewer and returns the focus to the thumbnail                                   |

Keys are left alone while ⌘, Ctrl or Alt is held. Zoom keys work on images only; in a video, sound, PDF or text the keys belong to the player or reader, and only Escape still closes.

---

- Import: `import { Lightbox, LightboxGrid, LightboxTrigger } from "@zonsh/ui"`
- Source: `packages/ui/src/components/lightbox.tsx`
- Primitive: `@base-ui/react/dialog` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/dialog.md`)
