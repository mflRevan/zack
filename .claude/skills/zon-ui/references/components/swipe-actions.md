# Swipe Actions

```tsx
import { Item, ItemContent, ItemDescription, ItemTitle, SwipeActions } from "@zonsh/ui";
import { ArchiveIcon, CheckIcon, MailIcon, Trash2Icon } from "lucide-react";
import * as React from "react";

/** A phone-sized screen for the demos: 390px wide, its list scrolling inside. */
function Phone({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="relative mx-auto h-[600px] w-full max-w-[390px] overflow-hidden border border-field-edge">
      <div
        role="region"
        aria-label={label}
        tabIndex={0}
        data-slot="demo-phone-screen"
        className="h-full overflow-y-auto pt-6 focus-ring"
      >
        {children}
      </div>
    </div>
  );
}

const messages = [
  { id: "m1", from: "Ines Moreau", subject: "Kiln booking for Saturday", time: "09:41" },
  { id: "m2", from: "Theo Lindqvist", subject: "Notes from the reading group", time: "08:15" },
  { id: "m3", from: "Allotment society", subject: "Water is back on at the east gate", time: "Yesterday" },
  { id: "m4", from: "Jun Park", subject: "Photos from the coast walk", time: "Yesterday" },
  { id: "m5", from: "Library", subject: "Two books are due on Friday", time: "Mon" },
  { id: "m6", from: "Ana Ribeiro", subject: "Porto — train times", time: "Sun" },
];

export function Basic() {
  const [rows, setRows] = React.useState(messages);
  const [unread, setUnread] = React.useState<Set<string>>(() => new Set(["m1", "m2"]));
  const [status, setStatus] = React.useState("");
  const remove = (id: string, verb: string) => {
    const row = rows.find((r) => r.id === id);
    setRows((list) => list.filter((r) => r.id !== id));
    setStatus(`${verb}: ${row?.subject}`);
  };
  const toggleUnread = (id: string) =>
    setUnread((set) => {
      const next = new Set(set);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  return (
    <Phone label="Mail screen">
      <ul aria-label="Inbox">
        {rows.map((m) => (
          <li key={m.id} className="border-b border-border/60">
            <SwipeActions
              label={m.subject}
              leading={[
                {
                  label: unread.has(m.id) ? "Read" : "Unread",
                  icon: unread.has(m.id) ? <CheckIcon /> : <MailIcon />,
                  tone: "info",
                  onSelect: () => toggleUnread(m.id),
                },
              ]}
              trailing={[
                { label: "Archive", icon: <ArchiveIcon />, onSelect: () => remove(m.id, "Archived") },
                {
                  label: "Delete",
                  icon: <Trash2Icon />,
                  tone: "destructive",
                  onSelect: () => remove(m.id, "Deleted"),
                },
              ]}
            >
              <Item render={<a href={`#${m.id}`} />} className="rounded-none">
                <ItemContent>
                  <ItemTitle className="flex w-full items-baseline gap-2">
                    {unread.has(m.id) && (
                      <span className="size-2 shrink-0 self-center rounded-full bg-info">
                        <span className="sr-only">Unread</span>
                      </span>
                    )}
                    <span className="min-w-0 flex-1 truncate">{m.from}</span>
                    <span className="shrink-0 font-mono text-11 font-normal text-muted-foreground">
                      {m.time}
                    </span>
                  </ItemTitle>
                  <ItemDescription className="truncate">{m.subject}</ItemDescription>
                </ItemContent>
              </Item>
            </SwipeActions>
          </li>
        ))}
      </ul>
      <p className="px-4 pt-4 text-13 text-muted-foreground" aria-live="polite">
        {rows.length === 0 ? "Inbox zero." : status}
      </p>
    </Phone>
  );
}
```

A row of a list — an `Item`, a link, a mail — that slides aside under the finger to uncover its actions. Swipe it a little and let go to keep them open; on a side with a single action, swipe on through more than 60% of the row and that action takes the whole strip and runs when you let go; let go short and the row springs back over 300ms. A flick is enough either way. Opening one row shuts the last; scrolling the list or tapping elsewhere shuts it too.

**A full swipe runs an action only on a side with one.** With two or more on a side — Archive and Delete — no action is the obvious one to run, and a long swipe meant to show Archive must never delete: swiping on through, however far, only opens the row to show the tiles, rubber-banding past them, and you tap the one you want.

Each action is a tile as tall as the row, an icon over a short label in Licht Sans. They stay monochrome but for meaning: `destructive` Delete in the destructive ink on a 15% tint, the status tones for what they mean (an `info` Unread, a `success` Done).

**It never fights a scroll.** The row only answers a press that has moved 8px and more sideways than up or down; anything steeper is the list's scroll, which the browser keeps (`touch-action: pan-y`). Touch and pen swipe; a mouse keeps selecting text and uses the menu button.

## When to use

- Lists people triage with a thumb: mail, notifications, tasks, a basket — one or two actions a side, the one done most often outermost.
- One action on a side when a full swipe should run it (Done, Read). Two or three open the row and wait for a tap; more, or actions that need a look first, belong in an `ActionSheet` from the row, or the row's own screen.
- A table on a desktop: row actions in a `Menu` at the row's end (here `menu="always"`).

## Usage

```tsx
import { Item, ItemContent, ItemTitle, SwipeActions } from "@zonsh/ui";
import { ArchiveIcon, Trash2Icon } from "lucide-react";

<SwipeActions
  label={mail.subject}
  trailing={[
    { label: "Archive", icon: <ArchiveIcon />, onSelect: () => archive(mail.id) },
    { label: "Delete", icon: <Trash2Icon />, tone: "destructive", onSelect: () => remove(mail.id) },
  ]}
>
  <Item render={<a href={`/mail/${mail.id}`} />}>…</Item>
</SwipeActions>;
```

`trailing` sits at the line's end, its last action outermost. `leading` sits at the start, its first action outermost. Here the single leading action runs from a full swipe; the two trailing ones only open. Right to left the sides follow the reading direction: trailing actions are on the left, revealed by a swipe to the right.

## Examples

### Always a menu

`menu="always"` keeps the menu button beside the row for a mouse: a list that is used on a desktop too. On a phone the swipe is the shortcut and the button the way everyone can see.

```tsx
import { Item, ItemContent, ItemDescription, ItemTitle, SwipeActions } from "@zonsh/ui";
import { CheckIcon, PinIcon } from "lucide-react";
import * as React from "react";

const tasks = [
  { id: "t1", title: "Glaze the test tiles", meta: "Studio · due Thursday" },
  { id: "t2", title: "Order more clay", meta: "Supplies · 2 bags of stoneware" },
  { id: "t3", title: "Photograph the mugs for the shop", meta: "Shop · before the market" },
];

export function MenuButton() {
  const [rows, setRows] = React.useState(tasks);
  const [pinned, setPinned] = React.useState<string | null>(null);
  return (
    <ul aria-label="Tasks" className="mx-auto w-full max-w-md">
      {rows.map((t) => (
        <li key={t.id} className="border-b border-border/60 first:border-t">
          <SwipeActions
            menu="always"
            label={t.title}
            leading={[
              {
                label: pinned === t.id ? "Unpin" : "Pin",
                icon: <PinIcon />,
                onSelect: () => setPinned((p) => (p === t.id ? null : t.id)),
              },
            ]}
            trailing={[
              {
                label: "Done",
                icon: <CheckIcon />,
                tone: "success",
                onSelect: () => setRows((list) => list.filter((r) => r.id !== t.id)),
              },
            ]}
          >
            <Item size="sm" className="rounded-none">
              <ItemContent>
                <ItemTitle>
                  {pinned === t.id && (
                    <>
                      <PinIcon aria-hidden className="size-3.5 text-muted-foreground" />
                      <span className="sr-only">Pinned:</span>
                    </>
                  )}
                  {t.title}
                </ItemTitle>
                <ItemDescription>{t.meta}</ItemDescription>
              </ItemContent>
            </Item>
          </SwipeActions>
        </li>
      ))}
    </ul>
  );
}
```

### Three actions on a side

With three trailing actions the row only opens, as with two: swipe as far as you like, let go and
the tiles stay on screen for a tap. The single leading action still runs from a full swipe.

```tsx
import { Item, ItemContent, ItemDescription, ItemTitle, SwipeActions } from "@zonsh/ui";
import { ArchiveIcon, CheckIcon, FlagIcon, Trash2Icon } from "lucide-react";
import * as React from "react";

// Phone: as in the first example on this page that uses them.

const alerts = [
  { id: "a1", title: "Kiln reached 1240 °C", meta: "Studio · 2 min ago" },
  { id: "a2", title: "Ines shared “Glaze tests”", meta: "Shared · 1 h ago" },
  { id: "a3", title: "Market stall confirmed", meta: "Events · Yesterday" },
  { id: "a4", title: "Clay order shipped", meta: "Supplies · Mon" },
];

/** Three trailing actions: a swipe opens the row and waits for a tap; it never runs one by itself. */
export function ManyActions() {
  const [rows, setRows] = React.useState(alerts);
  const [flagged, setFlagged] = React.useState<Set<string>>(() => new Set());
  const [status, setStatus] = React.useState("");
  const remove = (id: string, verb: string) => {
    const row = rows.find((r) => r.id === id);
    setRows((list) => list.filter((r) => r.id !== id));
    setStatus(`${verb}: ${row?.title}`);
  };
  return (
    <Phone label="Notifications screen">
      <ul aria-label="Notifications">
        {rows.map((a) => (
          <li key={a.id} className="border-b border-border/60">
            <SwipeActions
              label={a.title}
              leading={[
                { label: "Done", icon: <CheckIcon />, tone: "success", onSelect: () => remove(a.id, "Done") },
              ]}
              trailing={[
                {
                  label: flagged.has(a.id) ? "Unflag" : "Flag",
                  icon: <FlagIcon />,
                  tone: "warning",
                  onSelect: () =>
                    setFlagged((set) => {
                      const next = new Set(set);
                      if (next.has(a.id)) next.delete(a.id);
                      else next.add(a.id);
                      return next;
                    }),
                },
                { label: "Archive", icon: <ArchiveIcon />, onSelect: () => remove(a.id, "Archived") },
                {
                  label: "Delete",
                  icon: <Trash2Icon />,
                  tone: "destructive",
                  onSelect: () => remove(a.id, "Deleted"),
                },
              ]}
            >
              <Item className="rounded-none">
                <ItemContent>
                  <ItemTitle className="flex w-full items-center gap-2">
                    {flagged.has(a.id) && (
                      <FlagIcon aria-label="Flagged" className="size-3.5 shrink-0 text-warning" />
                    )}
                    <span className="min-w-0 flex-1 truncate">{a.title}</span>
                  </ItemTitle>
                  <ItemDescription className="truncate">{a.meta}</ItemDescription>
                </ItemContent>
              </Item>
            </SwipeActions>
          </li>
        ))}
      </ul>
      <p className="px-4 pt-4 text-13 text-muted-foreground" aria-live="polite">
        {rows.length === 0 ? "All caught up." : status}
      </p>
    </Phone>
  );
}
```

## Props

| Prop           | Type                                              | Default  | Notes                                                                                                                                       |
| -------------- | ------------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `children`     | `ReactNode`                                       | —        | The row: an `Item`, a link, a list entry.                                                                                                   |
| `leading`      | `SwipeAction[]`                                   | —        | At the line's start, revealed by a swipe towards its end. The first is outermost.                                                           |
| `trailing`     | `SwipeAction[]`                                   | —        | At the line's end. The last is outermost.                                                                                                   |
| `fullSwipe`    | `boolean \| "leading" \| "trailing"`              | `true`   | A swipe through 60% of the row runs that side's action. Only on a side with a single action; with two or more the swipe only opens the row. |
| `menu`         | `"auto" \| "always" \| false`                     | `"auto"` | The menu button with every action: shown on focus and hover (`auto`), always, or not at all.                                                |
| `label`        | `string`                                          | —        | What the row is: the menu button reads "Actions for {label}".                                                                               |
| `disabled`     | `boolean`                                         | `false`  | No swipe and no menu.                                                                                                                       |
| `onOpenChange` | `(side: "leading" \| "trailing" \| null) => void` | —        | Called as the row opens on a side or shuts.                                                                                                 |
| `labels`       | `Partial<SwipeActionsMessages>`                   | —        | `menu(label?)` and `revealed(actions)`, what is read when a swipe opens the row.                                                            |
| `ref`          | `Ref<HTMLDivElement>`                             | —        | The root.                                                                                                                                   |

Every other prop goes to the root `<div>`.

### SwipeAction

| Field      | Type                                                             | Notes                                             |
| ---------- | ---------------------------------------------------------------- | ------------------------------------------------- |
| `label`    | `string`                                                         | One short word, under the icon and in the menu.   |
| `icon`     | `ReactNode`                                                      | A lucide icon.                                    |
| `onSelect` | `() => void`                                                     | Runs it, from the tile, a full swipe or the menu. |
| `tone`     | `"default" \| "destructive" \| "info" \| "success" \| "warning"` | The ink and tint, for what the action means.      |

## Motion

- While the finger holds it the row follows 1:1, with no transition, and rubber-bands against a side with no actions and past what a side can reach.
- Let go, it settles over 2 × `--duration` (300ms) on `--ease`, and so does the strip of actions. Under reduced motion it jumps to where it rests.
- Crossing into a full swipe gives a haptic tick where the device has one, and the tile takes the whole strip. A side of two or more never crosses into one.
- Pressed, a row and a tile darken at once, in 90ms, and give a little: a row to 98.5%, a tile to 97%. Let go, they ease back. A press that moves (a scroll, a swipe) lets go of the shade at once. Under reduced motion only the shade shows.

## Brand rules

- **Do** put the action people take most often outermost, and Delete at the trailing end.
- **Do** keep each label one word, with an icon people know.
- **Don't** colour a tile for decoration: monochrome, or the tone the action means.
- **Don't** hide an action in the swipe alone: the menu, or the row's own screen, must offer it too.

## Accessibility

- The swipe is a shortcut. Every action is also in a menu button at the row's end, named "Actions for {label}": in the reading order always, drawn when it is focused or the row is hovered (`menu="auto"`), or always drawn (`menu="always"`).
- The tiles stay out of the reading order and the accessibility tree until a swipe opens them; then they are buttons, Tab reaches them, and "Actions shown: Archive, Delete" is read. A full swipe on a side of one reads the action it ran.
- Escape shuts an open row; a tap on the open row shuts it without following its link.
- Right to left the sides swap with the reading direction, and the swipe mirrors.

### Keyboard

| Key             | What it does                                                |
| --------------- | ----------------------------------------------------------- |
| Tab             | Moves from the row to its menu button, which shows on focus |
| Enter / Space   | On the menu button, opens the actions                       |
| Arrow Down / Up | In the menu, moves between the actions                      |
| Escape          | Closes the menu, or shuts a row a swipe has opened          |

---

- Import: `import { SwipeActions } from "@zonsh/ui"`
- Source: `packages/ui/src/components/swipe-actions.tsx`
