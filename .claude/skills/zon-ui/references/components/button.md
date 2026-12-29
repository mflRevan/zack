# Button

```tsx
import { Button } from "@zonsh/ui";

export function Variants() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button>Create project</Button>
      <Button variant="secondary">See the components</Button>
      <Button variant="ghost">View changelog</Button>
      <Button variant="bare">Show details</Button>
      <Button variant="link">Read the guide</Button>
    </div>
  );
}
```

The **primary** is a layered fill — `#292929` light, `#cbcbcb` dark — with a fine stroke, an inner highlight and soft shading. **Secondary** is a quiet raised surface. Both press _inward_ (an inset shadow) rather than moving.

## Usage

```tsx
import { Button } from "@zonsh/ui";

<Button size="lg">Create project</Button>
<Button variant="secondary">See the components</Button>
```

The props you'll reach for: `variant`, `size`, `loading`.

## When to use

- `primary` — the one action that carries a view. Its label names the outcome: "Save changes", "Create project", "Get started".
- `secondary` — every other action. Its label describes the destination: "See the components".
- `ghost` — toolbars and dense rows; flat at rest, raised on hover.
- `link` — inline text actions inside prose.
- `bare` — no surface, even on hover: muted ink that lights up on hover, focus and press. For icon toggles beside content (collapse, a sidebar trigger, a close mark) where a raised hover would be too loud; mostly `icon`/`icon-sm`, or a quiet "Show details" (`px-0` aligns it with the copy). Not for an action that must be found.
- `destructive` — irreversible actions only (deleting data).

## Examples

### Sizes

`sm` 30px for dense surfaces, `default` 38px, `lg` 46px for a page's calls to action. Nothing in between.

```tsx
import { Button } from "@zonsh/ui";
import { ArrowRightIcon } from "lucide-react";

export function Sizes() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button size="sm" variant="secondary">
        Dense action
      </Button>
      <Button variant="secondary">Default</Button>
      <Button size="lg">
        Get started
        <ArrowRightIcon className="rtl:-scale-x-100" />
      </Button>
    </div>
  );
}
```

### Icon only

Icon buttons are round, 36px (or 30px), and always need an `aria-label`.

```tsx
import { Button } from "@zonsh/ui";
import { PlusIcon, SearchIcon, XIcon } from "lucide-react";

export function IconOnly() {
  return (
    <div className="flex items-center gap-3">
      <Button size="icon" variant="secondary" aria-label="Search">
        <SearchIcon />
      </Button>
      <Button size="icon" aria-label="Add item">
        <PlusIcon />
      </Button>
      <Button size="icon-sm" variant="ghost" aria-label="Search">
        <SearchIcon />
      </Button>
      <Button size="icon-sm" variant="bare" aria-label="Close">
        <XIcon />
      </Button>
    </div>
  );
}
```

### Collapsible

`collapsible` folds an icon-and-label button to a round icon button when its row runs out of room. Several fold one at a time, last first. The row is the parent, or the nearest ancestor with `data-collapse-row`; a growing child (a title, a search field) shrinks to its min-width first. The label stays the accessible name.

```tsx
import { Button, Slider } from "@zonsh/ui";
import { DownloadIcon, PlusIcon, Share2Icon } from "lucide-react";
import * as React from "react";

/** A header row whose actions fold to their icons, the last first, as the row narrows. */
export function Collapsible() {
  const [width, setWidth] = React.useState(640);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-8">
      {/* The slider sets the most room the row may take; a narrow screen gives it less. */}
      <div className="flex w-full items-center gap-2" style={{ maxWidth: width }}>
        <p className="m-0 min-w-24 flex-1 truncate text-sm font-medium text-foreground">Quarterly report</p>
        <Button variant="secondary" collapsible>
          <Share2Icon />
          Share
        </Button>
        <Button variant="secondary" collapsible>
          <DownloadIcon />
          Export
        </Button>
        <Button collapsible>
          <PlusIcon />
          New report
        </Button>
      </div>
      <Slider
        label="Room for the row"
        showValue
        min={280}
        max={640}
        step={4}
        value={width}
        onValueChange={(value) => setWidth(value as number)}
        className="max-w-sm"
      />
    </div>
  );
}
```

Keep such a row on one line (a wrapping row would jump while a fold runs): give its growing child `min-w-0` and its real minimum as `--collapse-min` (e.g. `[--collapse-min:10rem]`). When everything is folded and it still does not fit, the row gets `data-collapse-overflow` — the moment to let it wrap. The `DataTable` toolbar works this way.

### Expandable

`expandable` (or `"label"`) rests as a round icon button and shows its label on hover, or at once on focus. `expandable="icon"` rests as text and slides its icon in, wherever you place it. Touch screens keep the resting form; the label is always the accessible name. It opens after the pointer rests a moment, so sweeping over a row does nothing. It nudges what follows: align the row to its start, never centre it, and leave room at the end.

```tsx
import { Button } from "@zonsh/ui";
import { ArrowRightIcon, DownloadIcon, PencilIcon, PlusIcon, Share2Icon } from "lucide-react";

/**
 * What opens on hover: the label of a round icon button (top), or the icon of a text button —
 * before the text, or after it (bottom).
 */
export function Expandable() {
  return (
    // Rows aligned to their start, in a box of fixed width: an opening button pushes only what
    // follows it, and one row never moves the other.
    <div className="flex w-72 flex-col items-start gap-6">
      <div className="flex items-center gap-2">
        <Button variant="secondary" expandable>
          <PencilIcon />
          Edit
        </Button>
        <Button variant="secondary" expandable>
          <Share2Icon />
          Share
        </Button>
        <Button expandable>
          <PlusIcon />
          New report
        </Button>
      </div>
      <div className="flex items-center gap-2">
        <Button variant="secondary" expandable="icon">
          <DownloadIcon />
          Download
        </Button>
        <Button expandable="icon">
          Continue
          <ArrowRightIcon className="rtl:-scale-x-100" />
        </Button>
      </div>
    </div>
  );
}
```

### States

```tsx
import { Button } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button disabled>Unavailable</Button>
      <Button variant="secondary" disabled>
        Unavailable
      </Button>
      <Button variant="ghost" disabled>
        Unavailable
      </Button>
      <Button variant="bare" disabled>
        Unavailable
      </Button>
      <Button variant="destructive">Delete workspace</Button>
    </div>
  );
}
```

### Loading

A spinner replaces the leading icon (or sits over the label) and the width holds. The button is `aria-busy`, ignores clicks and keys (no second submit) and keeps focus and full ink — busy is not unavailable. Name the work with `loadingLabel` ("Saving changes"); clear `loading` when it settles, either way.

```tsx
import { Button } from "@zonsh/ui";
import { DownloadIcon, RefreshCwIcon } from "lucide-react";
import * as React from "react";

export function Loading() {
  const [saving, setSaving] = React.useState(false);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  const save = () => {
    setSaving(true);
    timer.current = setTimeout(() => setSaving(false), 2500);
  };
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button loading={saving} loadingLabel="Saving changes" onClick={save}>
        Save changes
      </Button>
      <Button variant="secondary" loading loadingLabel="Exporting the report">
        <DownloadIcon />
        Export report
      </Button>
      <Button size="icon" variant="secondary" aria-label="Refresh the feed" loading>
        <RefreshCwIcon />
      </Button>
    </div>
  );
}
```

```tsx
<Button type="submit" loading={pending} loadingLabel="Sending your message">
  Send message
</Button>
```

### As link

`render` an `<a>` with `nativeButton={false}`; it keeps its link role.

```tsx
import { Button } from "@zonsh/ui";
import { ArrowRightIcon } from "lucide-react";

export function AsLink() {
  return (
    <Button nativeButton={false} render={<a href="#contact" />} variant="secondary">
      Contact us
      <ArrowRightIcon className="rtl:-scale-x-100" />
    </Button>
  );
}
```

### Press feedback on a phone

A phone shows a button's `:active` state late, or only once it is sure the touch is not a scroll, so a tap can feel unanswered. The phone parts (`AppBar`, `BottomNav`, `ActionSheet`, `SwipeActions`, `PullToRefresh`) answer at touch-down instead. A screen without them does the same with `usePressFeedback()`: called once while the screen is mounted, it presses whatever carries `data-press` the moment a finger lands. The button sinks, gives a little (97%), and lets go if the finger moves to scroll.

```tsx
import { Button, usePressFeedback } from "@zonsh/ui";

function SignIn() {
  usePressFeedback();
  return (
    <Button data-press type="submit">
      Sign in
    </Button>
  );
}
```

Mark rows and cards the same way, with `press-shade` for a flat surface. A button inside a pressed row presses itself, not the row, and text fields never press. Under reduced motion the shade stays and the shrink is dropped.

## Props

| Prop                    | Type                                                                       | Default     |
| ----------------------- | -------------------------------------------------------------------------- | ----------- |
| `variant`               | `"primary" \| "secondary" \| "ghost" \| "bare" \| "link" \| "destructive"` | `"primary"` |
| `size`                  | `"sm" \| "default" \| "lg" \| "icon" \| "icon-sm"`                         | `"default"` |
| `render`                | `ReactElement \| (props, state) => ReactElement`                           | —           |
| `nativeButton`          | `boolean` — set `false` when `render` is not a `<button>`                  | `true`      |
| `disabled`              | `boolean`                                                                  | `false`     |
| `focusableWhenDisabled` | `boolean` — keep a disabled button in the tab order                        | `false`     |
| `collapsible`           | `boolean` — fold to the icon when the row is too tight                     | `false`     |
| `expandable`            | `boolean \| "label" \| "icon"` — what opens on hover or focus              | `false`     |
| `loading`               | `boolean` — busy: a spinner, `aria-busy`, clicks ignored, focus kept       | `false`     |
| `loadingLabel`          | `string` — what it says while loading                                      | `"Loading"` |

All other `<button>` props are forwarded. Data attributes: `data-variant`, `data-size`, `data-disabled`, `data-loading`; `data-collapsible` and `data-collapsed` on a collapsible button.

A button is never wider than its container: its text (one `button-text` span) ends in "…" when out of room, and the full label stays the accessible name. In a row it keeps its width while neighbours give way; add `min-w-0` to let it shrink. Icons, a `Kbd` and a spinner keep their size, and labels are cut, never wrapped.

## Brand rules

- **Do** keep exactly one primary per view.
- **Do** set height with `size`; heights are `min-height`, so they never drift with font changes.
- **Don't** override the height with `h-12` or padding, or invent a fourth size.
- **Don't** replace the primary's layered fill with a flat `bg-primary`.
- **Don't** add glow, animated gradients, thick outlines or floating shadows.
- Icons are lucide, 16px inside buttons, before the label for context or after it for direction (→).

## Accessibility

- Focus shows a 2px `--control-focus` outline flush on the control — never offset, never hidden.
- Icon-only buttons require `aria-label`.
- A loading button is `aria-busy` and `aria-disabled`, stays focused, and says its `loadingLabel` (an icon button keeps its `aria-label`).
- Disabled buttons leave the tab order unless `focusableWhenDisabled` is set, for explaining _why_ with a tooltip: it still takes hover (not-allowed cursor) while clicks and keys stay inert. A natively disabled button ignores the pointer.

---

- Import: `import { Button, usePressFeedback } from "@zonsh/ui"`
- Source: `packages/ui/src/components/button.tsx`
- Primitive: `@base-ui/react/button` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/button.md`)
