# Badge

```tsx
import { Badge, BadgeAnchor, Button } from "@zonsh/ui";
import { BellIcon } from "lucide-react";

export function Basic() {
  return (
    <BadgeAnchor>
      <Button size="icon" variant="secondary" aria-label="Notifications, 3 unread">
        <BellIcon />
      </Button>
      <Badge count={3} aria-hidden />
    </BadgeAnchor>
  );
}
```

A round count or flag on an object: unread notifications on a bell, a person online, a new page. 20px tall (16px `sm`), Licht Mono tabular numerals, primary fill by default. `BadgeAnchor` pins it to the corner of an icon button, avatar or card, with a 2px cut-out in the page colour.

## Usage

```tsx
import { Badge, BadgeAnchor, Button } from "@zonsh/ui";
import { BellIcon } from "lucide-react";

<BadgeAnchor>
  <Button size="icon" variant="secondary" aria-label="Notifications, 3 unread">
    <BellIcon />
  </Button>
  <Badge count={3} aria-hidden />
</BadgeAnchor>;
```

The props you'll reach for: `count`, `dot` (with `label`) and `variant`.

## When to use

- A count on an icon button or avatar: `default` when it needs attention, `secondary` when it informs.
- A "NEW" marker beside a nav item or heading, as a `secondary` badge.
- A status dot on an avatar: online (`success`), away (`warning`), syncing (`info`), failed (`destructive`).
- A `Tag` names something ("TypeScript", "Draft") beside a title; a number or dot about an object is a badge. Progress is `Progress` or `Meter`.

## Examples

### Variants

`default` takes the primary fill, `secondary` the raised key surface. `tone` is a status colour, only for done, attention soon, news or failed.

```tsx
import { Badge } from "@zonsh/ui";

export function Variants() {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Badge count={4} />
      <Badge variant="secondary" count={12} />
      <Badge tone="success" count={2} label="sent" />
      <Badge tone="warning" count={4} label="expiring" />
      <Badge tone="info" count={6} label="new" />
      <Badge tone="destructive" count={1} label="failed" />
      <Badge variant="secondary">NEW</Badge>
    </div>
  );
}
```

### Counts

`count` caps at `max`: 128 reads "99+". Zero renders nothing. Use `size="sm"` on 30px controls.

```tsx
import { Badge, BadgeAnchor, Button } from "@zonsh/ui";
import { BellIcon, InboxIcon, MessageSquareIcon } from "lucide-react";

export function Counts() {
  return (
    <div className="flex flex-wrap items-center gap-6">
      <BadgeAnchor>
        <Button size="icon" variant="secondary" aria-label="Messages, 8 unread">
          <MessageSquareIcon />
        </Button>
        <Badge count={8} aria-hidden />
      </BadgeAnchor>
      <BadgeAnchor>
        <Button size="icon" variant="secondary" aria-label="Inbox, 128 unread">
          <InboxIcon />
        </Button>
        <Badge count={128} aria-hidden />
      </BadgeAnchor>
      <BadgeAnchor>
        <Button size="icon-sm" variant="ghost" aria-label="Notifications, 5 unread">
          <BellIcon />
        </Button>
        <Badge size="sm" variant="secondary" count={5} aria-hidden />
      </BadgeAnchor>
      <BadgeAnchor>
        <Button size="icon" variant="secondary" aria-label="Notifications">
          <BellIcon />
        </Button>
        <Badge count={0} aria-hidden />
      </BadgeAnchor>
    </div>
  );
}
```

### Status dot

On an avatar use `placement="bottom-end"`. A dot always needs a `label`: colour alone tells a screen reader, or someone colour-blind, nothing.

```tsx
import { Avatar, Badge, BadgeAnchor } from "@zonsh/ui";

export function StatusDot() {
  return (
    <div className="flex flex-wrap items-center gap-6">
      <BadgeAnchor placement="bottom-end">
        <Avatar size="lg" name="Anna Becker" />
        <Badge dot tone="success" label="Online" />
      </BadgeAnchor>
      <BadgeAnchor placement="bottom-end">
        <Avatar size="lg" name="Jonas Weber" />
        <Badge dot tone="warning" label="Away" />
      </BadgeAnchor>
      <BadgeAnchor placement="bottom-end">
        <Avatar size="lg" name="Lea Schmitz" />
        <Badge dot tone="destructive" label="Sync failed" />
      </BadgeAnchor>
      <BadgeAnchor>
        <Avatar name="Anna Becker" />
        <Badge size="sm" count={2} label="unread messages" />
      </BadgeAnchor>
    </div>
  );
}
```

### New marker

A small `secondary` badge after the text. One short word in capitals.

```tsx
import { Badge, Button } from "@zonsh/ui";
import { ScrollTextIcon } from "lucide-react";

export function NewMarker() {
  return (
    <div className="flex flex-col items-start gap-4">
      <p className="flex items-center gap-2 text-[15px]">
        Document intake for scanned orders
        <Badge variant="secondary" size="sm">
          NEW
        </Badge>
      </p>
      <Button variant="ghost">
        <ScrollTextIcon />
        Changelog
        <Badge variant="secondary" size="sm">
          NEW
        </Badge>
      </Button>
    </div>
  );
}
```

### On a card

`shape="rect"` pins the badge just inside the corner of a button or card. On a surface other than the page, set `--badge-cutout` to that surface's colour.

```tsx
import { Badge, BadgeAnchor, Button } from "@zonsh/ui";
import { InboxIcon } from "lucide-react";

export function OnACard() {
  return (
    <div className="flex flex-wrap items-center gap-4 surface-card [--badge-cutout:var(--control-surface)] [--card-padding:24px]">
      <BadgeAnchor shape="rect">
        <Button variant="secondary">
          <InboxIcon />
          Review requests
        </Button>
        <Badge count={6} aria-hidden />
      </BadgeAnchor>
      <p className="min-w-40 flex-1 text-sm text-muted-foreground">6 requests wait for a reply.</p>
    </div>
  );
}
```

## Props

| Component     | Prop        | Type                                                                           | Default     |
| ------------- | ----------- | ------------------------------------------------------------------------------ | ----------- |
| `Badge`       | `variant`   | `"default" \| "secondary"`                                                     | `"default"` |
| `Badge`       | `tone`      | `"success" \| "warning" \| "info" \| "destructive"` — status only              | —           |
| `Badge`       | `size`      | `"sm"` (16px, dot 8px) \| `"default"` (20px, dot 10px)                         | `"default"` |
| `Badge`       | `count`     | `number` — zero, less or `NaN` renders nothing                                 | —           |
| `Badge`       | `max`       | `number` — above it the badge reads "99+"                                      | `99`        |
| `Badge`       | `dot`       | `boolean` — a dot with no text                                                 | `false`     |
| `Badge`       | `label`     | `string` — screen-reader text, required with `dot`                             | —           |
| `BadgeAnchor` | `shape`     | `"circle" \| "rect"`                                                           | `"circle"`  |
| `BadgeAnchor` | `placement` | `"top-end" \| "bottom-end"`                                                    | `"top-end"` |

Both render a `<span>`. `children` on `Badge` shows a word instead of a count. `BadgeAnchor` never outgrows its container: a long label ends in "…", badge still on the corner. Data attributes: badge `data-variant`, `data-tone`, `data-size`, `data-dot`; anchor `data-shape`, `data-placement`. CSS variable: `--badge-cutout` (default `--background`).

## Brand rules

- **Do** keep most badges monochrome. A status colour means its status, nothing else.
- **Do** put a count on the object it counts, with `BadgeAnchor`, not floating beside it.
- **Don't** colour a "NEW" marker or a plain count to make it pop.
- **Don't** use a badge as a label for a thing ("TypeScript", "Draft"). That is a `Tag`.
- **Don't** show a badge for zero.

## Accessibility

- A count on an icon button belongs in the button's `aria-label` ("Notifications, 3 unread"); hide the badge with `aria-hidden` so it is not read twice.
- A standalone badge reads its text; add `label` for context ("2 sent").
- A status dot needs `label` ("Online", "Sync failed"); colour is never the only signal.
- Announce a live count change from the control's label or a `role="status"` region, not the badge.
- The badge ignores the pointer; the control keeps its full click target.

---

- Import: `import { Badge, BadgeAnchor } from "@zonsh/ui"`
- Source: `packages/ui/src/components/badge.tsx`
