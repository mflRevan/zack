# Scroll area

```tsx
import { ScrollArea } from "@zonsh/ui";

const notes = [
  "Outline: twelve chapters, two points of view.",
  "First draft of chapters one to four.",
  "Writing group: the start is slow, the ending lands.",
  "Rewrote chapter one to open on the storm.",
  "First draft of chapters five to twelve.",
  "Read the whole draft aloud; cut 6,000 words.",
  "Copy-edit back with 212 notes, most of them commas.",
  "Next: a cover brief, and a title everyone can live with.",
];

export function Vertical() {
  return (
    <ScrollArea className="h-56 max-w-md border-y border-border/60" contentClassName="py-4 pr-4">
      <ol className="m-0 flex list-none flex-col gap-4 p-0">
        {notes.map((note, i) => (
          <li key={note} className="flex gap-4 text-[15px] text-foreground-soft">
            <span className="font-mono text-[12px] text-muted-foreground tabular-nums">
              {String(i + 1).padStart(2, "0")}
            </span>
            {note}
          </li>
        ))}
      </ol>
    </ScrollArea>
  );
}
```

A bounded region with a quiet scrollbar — a 4px round `--field-edge` thumb, shown on hover or while scrolling — and edges that fade where there is more, growing as you scroll away and gone at the end.

## Usage

```tsx
import { ScrollArea } from "@zonsh/ui";

<ScrollArea className="h-64">…</ScrollArea>;
```

The props you'll reach for: a height on `className` (`h-*` or `max-h-*`), `orientation`, and `scrollbar={false}` for sidebars.

## When to use

- Bounded panels: a sidebar list, a changelog in a card, a wide table, a code listing.
- Not for the main page, and never nested in another scroll area.
- Sidebars scroll without a bar (`scrollbar={false}`); the fade is the cue.
- Select, Combobox and Command lists already scroll in one, rendered as the viewport (`viewportRender`) so the highlighted option still scrolls into view.

Native scrollbars (the page, `overflow-auto` panels) are styled thin with a `--field-edge` thumb, but stay visible and have no fade.

## Examples

### Horizontal

```tsx
import { ScrollArea, Tag } from "@zonsh/ui";

const stack = [
  "Landscape",
  "Portrait",
  "Black and white",
  "Film",
  "Night",
  "Street",
  "Travel",
  "Architecture",
  "Macro",
  "Long exposure",
  "Archive",
];

export function Horizontal() {
  return (
    <ScrollArea orientation="horizontal" className="max-w-sm" contentClassName="py-3">
      <div className="flex w-max gap-2">
        {stack.map((item) => (
          <Tag key={item}>{item}</Tag>
        ))}
      </div>
    </ScrollArea>
  );
}
```

## Props

| Prop                    | Type                                                    | Default      |
| ----------------------- | ------------------------------------------------------- | ------------ |
| `orientation`           | `"vertical" \| "horizontal" \| "both"`                  | `"vertical"` |
| `fade`                  | `boolean`                                               | `true`       |
| `scrollbar`             | `boolean` — `false` for sidebars                        | `true`       |
| `viewportClassName`     | `string`                                                | —            |
| `contentClassName`      | `string`                                                | —            |
| `viewportRender`        | `ReactElement` — render the viewport as another part, e.g. a list | —  |
| `overflowEdgeThreshold` | Base UI — distance before an edge counts as overflowing | `0`          |

Other Base UI `ScrollArea.Root` props are forwarded. The fade is `--scroll-fade` (24px) on the viewport. A `vertical` area keeps content to its width, so rows wrap or truncate; sideways scrolling needs `horizontal` or `both`.

## Brand rules

- **Do** give the area a clear boundary — a `Card` (`card` or `region`) or a sidebar column.
- **Do** put padding on the content (`contentClassName`), not on the root.
- **Don't** colour the thumb or make it thicker.
- **Don't** give a sidebar a scrollbar. Pass `scrollbar={false}` and keep `fade` on.
- **Don't** hide content people must see inside a short scroll area.

## Accessibility

- The viewport is keyboard-scrollable and shows the flush focus outline when focused.
- Native scrolling is preserved: wheel, touch, keyboard and assistive technology all work.
- The fade is a mask only; it never hides content from screen readers.

---

- Import: `import { ScrollArea } from "@zonsh/ui"`
- Source: `packages/ui/src/components/scroll-area.tsx`
- Primitive: `@base-ui/react/scroll-area` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/scroll-area.md`)
