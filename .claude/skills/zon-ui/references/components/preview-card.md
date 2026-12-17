# Preview Card

```tsx
import { PreviewCard, PreviewCardContent, PreviewCardTrigger } from "@zonsh/ui";

/** Where this docs site is served: /ui/ on zon.sh. */
const SITE = import.meta.env.BASE_URL;

/*
 * A live thumbnail of another page of this docs site: the route is loaded in an iframe at a
 * 1280 × 800 desktop viewport and scaled to a quarter, so the card shows the real page, not a
 * drawing of it. The iframe is inert (no pointer, no focus, hidden from assistive tech) — the
 * link itself is the way in. Only mounted while the card is open, and lazy on top of that.
 */
function PagePreview({
  href,
  title,
  path,
  children,
}: {
  href: string;
  title: string;
  path: string;
  children: React.ReactNode;
}) {
  return (
    <PreviewCard>
      <PreviewCardTrigger href={href} className="link">
        {children}
      </PreviewCardTrigger>
      <PreviewCardContent className="gap-0 overflow-hidden p-0">
        <div
          inert
          className="relative h-[200px] w-full overflow-hidden border-b border-field-edge bg-background"
        >
          {/* Sits behind the iframe until the page paints its own background over it. */}
          <span className="absolute inset-0 flex items-center justify-center eyebrow">Loading preview…</span>
          <iframe
            src={href}
            title={`Preview of the ${title} page`}
            loading="lazy"
            tabIndex={-1}
            className="pointer-events-none absolute top-0 left-0 h-[800px] w-[1280px] origin-top-left scale-25 border-0"
          />
        </div>
        <div className="flex flex-col gap-1 p-4">
          <span className="eyebrow">{path}</span>
          <p className="m-0 font-heading text-xl leading-tight font-light text-foreground">{title}</p>
        </div>
      </PreviewCardContent>
    </PreviewCard>
  );
}

export function Basic() {
  return (
    <p className="m-0 max-w-md text-[17px] leading-relaxed text-foreground-soft">
      Every colour in the library comes from the{" "}
      <PagePreview href={`${SITE}tokens`} title="Tokens" path="Foundations · Tokens">
        design tokens
      </PagePreview>
      , and every action starts from the{" "}
      <PagePreview href={`${SITE}components/button`} title="Button" path="Components · Button">
        Button
      </PagePreview>
      .
    </p>
  );
}
```

Shows what is behind a link — a guide, a person, a docs page — when the reader hovers or focuses it; above, a thumbnail of the real page over its path and title. It is the popover surface at 320px wide, opening after 600ms and lingering 300ms so the pointer can travel into it.

## Usage

```tsx
import { PreviewCard, PreviewCardContent, PreviewCardTrigger } from "@zonsh/ui";

<PreviewCard>
  <PreviewCardTrigger href="/guides/review" className="link">
    editorial review
  </PreviewCardTrigger>
  <PreviewCardContent>…</PreviewCardContent>
</PreviewCard>;
```

The props you'll reach for: `href` on the trigger (a real link; give it the `link` utility), `delay`, and `side` on the content.

## When to use

- Inline links in prose where a glance saves a click: a term, a related page, a person.
- Not for actions, forms or anything the reader must see — on touch it never opens.
- A panel the reader acts in is a `Popover` (`openOnHover` to also open on hover): a button that opens on click and takes focus.

## Examples

### Summary

The text version: an eyebrow, a Licht title and one sentence.

```tsx
import { PreviewCard, PreviewCardContent, PreviewCardTrigger } from "@zonsh/ui";

export function Summary() {
  return (
    <p className="m-0 max-w-md text-[17px] leading-relaxed text-foreground-soft">
      Every article goes through an{" "}
      <PreviewCard>
        <PreviewCardTrigger href="#review" className="link">
          editorial review
        </PreviewCardTrigger>
        <PreviewCardContent>
          <span className="eyebrow">Guide · 03</span>
          <p className="m-0 font-heading text-xl leading-tight font-light text-foreground">
            Editorial review
          </p>
          <p className="m-0 text-[13px] leading-normal text-muted-foreground">
            A second reader checks facts, names and links, and flags anything that reads unclearly.
          </p>
        </PreviewCardContent>
      </PreviewCard>{" "}
      before it is published.
    </p>
  );
}
```

### With arrow

```tsx
import { PreviewCard, PreviewCardContent, PreviewCardTrigger } from "@zonsh/ui";

export function WithArrow() {
  return (
    <PreviewCard>
      <PreviewCardTrigger href="#shortcuts" className="text-[15px] link">
        Keyboard shortcuts
      </PreviewCardTrigger>
      <PreviewCardContent side="top" arrow className="w-72">
        <p className="m-0 text-[13px] leading-normal text-muted-foreground">
          Press ? anywhere in the editor to see every shortcut, grouped by what it does.
        </p>
      </PreviewCardContent>
    </PreviewCard>
  );
}
```

## Page thumbnails

The base demo builds the thumbnail: an `iframe` of the page in `PreviewCardContent` (`className="gap-0 overflow-hidden p-0"`), rendered at `w-[1280px] h-[800px]` and scaled `origin-top-left scale-25` into a 200px frame. Make the frame `inert`; give the iframe `pointer-events-none`, `tabIndex={-1}`, `loading="lazy"` and a `title`. It loads on first hover; a mono "Loading preview…" label behind it covers the wait. Frame same-origin pages only; for other sites use a screenshot `<img>`.

## Props

| Prop                                       | Type                                       | Default    |
| ------------------------------------------ | ------------------------------------------ | ---------- |
| `PreviewCardTrigger.href`                  | `string` — it is a real link               | —          |
| `PreviewCardTrigger.delay`                 | `number` (ms)                              | `600`      |
| `PreviewCardTrigger.closeDelay`            | `number` (ms)                              | `300`      |
| `PreviewCardContent.side`                  | `"top" \| "right" \| "bottom" \| "left" …` | `"bottom"` |
| `PreviewCardContent.align`                 | `"start" \| "center" \| "end"`             | `"center"` |
| `PreviewCardContent.sideOffset`            | `number`                                   | `8`        |
| `PreviewCardContent.arrow`                 | `boolean`                                  | `false`    |
| `PreviewCardContent.positioner` / `portal` | Base UI positioner / portal props          | —          |

`PreviewCard` is Base UI `PreviewCard.Root` (`open`, `onOpenChange`, `handle`). The trigger is unstyled.

## Brand rules

- **Do** keep it a preview: an eyebrow, a title, a sentence, maybe a page thumbnail.
- **Do** make the link meaningful on its own.
- **Don't** put buttons or forms inside it.
- **Don't** use it on navigation links, where it would fire constantly.

## Accessibility

- Opens on hover and on keyboard focus of the link.
- A thumbnail is decorative: its `inert` frame is never focused or read out; the title under it names the page.
- The content is not announced with the link — never put essential information only here.

### Keyboard

| Key    | What it does                                                                  |
| ------ | ----------------------------------------------------------------------------- |
| Tab    | Focusing the link opens the card after its delay; moving focus away closes it |
| Enter  | Follows the link                                                              |
| Escape | Closes the card, or cancels one still waiting to open                         |

---

- Import: `import { PreviewCard, PreviewCardTrigger, PreviewCardContent } from "@zonsh/ui"`
- Source: `packages/ui/src/components/preview-card.tsx`
- Primitive: `@base-ui/react/preview-card` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/preview-card.md`)
