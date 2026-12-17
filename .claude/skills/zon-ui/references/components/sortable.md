# Sortable

```tsx
import { cn, Item, ItemActions, ItemContent, ItemDescription, ItemTitle, Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";
import * as React from "react";

/* The lessons of a fictional evening course on bread baking. */
const lessons: Record<string, { title: string; summary: string; minutes: number }> = {
  starter: { title: "Feeding a starter", summary: "Flour, water and a warm shelf", minutes: 18 },
  mix: { title: "Mixing and autolyse", summary: "Why the dough rests before the salt", minutes: 24 },
  fold: { title: "Stretch and fold", summary: "Four sets, thirty minutes apart", minutes: 21 },
  shape: { title: "Shaping a boule", summary: "Tension without tearing", minutes: 16 },
  bake: { title: "Baking in a pot", summary: "Lid on, lid off, and when to stop", minutes: 27 },
};

export function Basic() {
  const [order, setOrder] = React.useState(["starter", "mix", "fold", "shape", "bake"]);
  return (
    <Sortable value={order} onValueChange={setOrder} className="w-full max-w-md">
      <SortableList label="Lessons" className="m-0 flex list-none flex-col gap-2 p-0">
        {order.map((id, index) => (
          <SortableItem key={id} value={id} label={lessons[id]!.title} className="group/lesson">
            <Item
              variant="raised"
              size="sm"
              className={cn(
                "ps-1.5 transition-[box-shadow,translate] duration-[var(--duration-fade),var(--duration)] ease-(--ease)",
                // Lifted with the keyboard, and as the copy under the pointer: off the page.
                "group-data-lifted/lesson:-translate-y-0.5 group-data-lifted/lesson:shadow-overlay",
                "group-data-sortable-overlay/lesson:shadow-overlay",
              )}
            >
              <SortableHandle />
              <span className="w-5 font-mono text-[12px] text-muted-foreground tabular-nums">
                {String(index + 1).padStart(2, "0")}
              </span>
              <ItemContent>
                <ItemTitle>{lessons[id]!.title}</ItemTitle>
                <ItemDescription>{lessons[id]!.summary}</ItemDescription>
              </ItemContent>
              <ItemActions>
                <span className="font-mono text-[12px] text-muted-foreground tabular-nums">
                  {lessons[id]!.minutes} min
                </span>
              </ItemActions>
            </Item>
          </SortableItem>
        ))}
      </SortableList>
    </Sortable>
  );
}
```

A list people put in their own order. Drag an item, or its handle: a mouse drag starts after a few pixels (a click stays a click), touch after a long press (a swipe still scrolls; the handle drags at once). A lifted copy follows the pointer while the others slide aside to open a gap where it will land; near an edge it autoscrolls. From the keyboard, Space on a handle picks up, the arrows move, Space drops, Escape puts back, each step read out. The items are yours; no drag-and-drop library, slides 150ms on `--ease`.

## Usage

```tsx
import { Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";

const [order, setOrder] = React.useState(["starter", "mix", "fold"]);

<Sortable value={order} onValueChange={setOrder}>
  <SortableList label="Lessons" className="flex flex-col gap-2">
    {order.map((id) => (
      <SortableItem key={id} value={id} label={lessons[id].title}>
        <SortableHandle />
        {lessons[id].title}
      </SortableItem>
    ))}
  </SortableList>
</Sortable>;
```

Render items in the order of `value`; Sortable never moves your elements itself.

- `value` / `onValueChange` — the ids, and the new order on every step.
- `SortableItem.label` — its name in announcements.
- `onMoveEnd` — once an item is put down: save there.

## When to use

- An order people choose: a course's lessons, a queue's priority; or lists items move between (the Kanban block).
- Not for sorting by a value: sort a Data Table column.
- In a long list, add a "Move to" menu with `useSortable().move`.

## Examples

### In a row

Left and Right move items (mirrored right to left); a handle without children turns its grip.

```tsx
import { Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";
import { CalendarIcon, FileTextIcon, InboxIcon, SearchIcon, StarIcon } from "lucide-react";
import * as React from "react";

/* The shortcuts on the start screen of a notes app. */
const shortcuts: Record<string, { label: string; icon: React.ReactNode }> = {
  inbox: { label: "Inbox", icon: <InboxIcon /> },
  today: { label: "Today", icon: <CalendarIcon /> },
  starred: { label: "Starred", icon: <StarIcon /> },
  search: { label: "Search", icon: <SearchIcon /> },
  drafts: { label: "Drafts", icon: <FileTextIcon /> },
};

export function Horizontal() {
  const [order, setOrder] = React.useState(["inbox", "today", "starred", "search", "drafts"]);
  return (
    <Sortable value={order} onValueChange={setOrder} className="@container w-full max-w-2xl">
      <SortableList
        orientation="horizontal"
        label="Start screen shortcuts"
        className="m-0 flex list-none gap-2 overflow-x-auto p-1"
      >
        {order.map((id) => (
          <SortableItem key={id} value={id} label={shortcuts[id]!.label} className="shrink-0">
            <div className="flex w-28 flex-col items-start gap-3 surface-card [--card-padding:10px]">
              <SortableHandle className="-ms-1 -mt-1" />
              <span aria-hidden className="flex text-foreground-soft [&_svg]:size-5">
                {shortcuts[id]!.icon}
              </span>
              <span className="text-[13px] font-medium text-foreground">{shortcuts[id]!.label}</span>
            </div>
          </SortableItem>
        ))}
      </SortableList>
    </Sortable>
  );
}
```

### In a grid

For items in rows that wrap. A dragged item takes the slot under the pointer and the rest shift in reading order. Left and Right move by one, Up and Down by a row. Wrapping items move as a grid whatever the `orientation`; `grid` keeps grid keys at one row. Give the items one size. The handle's grip is a square of dots.

```tsx
import { cn, Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";
import { CalendarIcon, ChartLineIcon, CheckSquareIcon, FileTextIcon, FolderIcon, InboxIcon, MessageSquareIcon, StarIcon, UsersIcon } from "lucide-react";
import * as React from "react";

/* The panels on a team's home page, in the order they are shown. */
const panels: Record<string, { title: string; summary: string; icon: React.ReactNode }> = {
  inbox: { title: "Inbox", summary: "Messages waiting for a reply", icon: <InboxIcon /> },
  calendar: { title: "Calendar", summary: "Today and the next two days", icon: <CalendarIcon /> },
  tasks: { title: "Tasks", summary: "Assigned to you", icon: <CheckSquareIcon /> },
  docs: { title: "Documents", summary: "Opened this week", icon: <FileTextIcon /> },
  chat: { title: "Discussions", summary: "Threads you follow", icon: <MessageSquareIcon /> },
  people: { title: "People", summary: "Who is in today", icon: <UsersIcon /> },
  files: { title: "Files", summary: "Shared with the team", icon: <FolderIcon /> },
  metrics: { title: "Metrics", summary: "The numbers you pinned", icon: <ChartLineIcon /> },
  starred: { title: "Starred", summary: "Anything you marked", icon: <StarIcon /> },
};

export function Grid() {
  const [order, setOrder] = React.useState(Object.keys(panels));
  return (
    <Sortable value={order} onValueChange={setOrder} className="@container w-full max-w-2xl">
      <SortableList
        orientation="grid"
        label="Home page panels"
        className="m-0 grid list-none grid-cols-2 gap-3 p-0 @lg:grid-cols-3"
      >
        {order.map((id, index) => (
          <SortableItem key={id} value={id} label={panels[id]!.title} className="group/panel">
            <div
              className={cn(
                "flex h-full flex-col gap-3 surface-card [--card-padding:12px]",
                "transition-[box-shadow,translate] duration-[var(--duration-fade),var(--duration)] ease-(--ease)",
                "group-data-lifted/panel:-translate-y-0.5 group-data-lifted/panel:shadow-overlay",
                "group-data-sortable-overlay/panel:shadow-overlay",
              )}
            >
              <div className="-ms-1 -me-1 -mt-1 flex items-center justify-between">
                <SortableHandle />
                <span className="font-mono text-[12px] text-muted-foreground tabular-nums">
                  {String(index + 1).padStart(2, "0")}
                </span>
              </div>
              <span aria-hidden className="flex text-foreground-soft [&_svg]:size-5">
                {panels[id]!.icon}
              </span>
              <div className="flex flex-col gap-0.5">
                <span className="text-[13px] font-medium text-foreground">{panels[id]!.title}</span>
                <span className="text-[12px] text-muted-foreground">{panels[id]!.summary}</span>
              </div>
            </div>
          </SortableItem>
        ))}
      </SortableList>
    </Sortable>
  );
}
```

### Between lists

A `value` of `{ [listId]: ids }`, one `SortableList id` per key. Items cross by pointer and by ArrowLeft / ArrowRight (see Keyboard). An empty list takes a drop at its top. Over a list of another width, the copy takes that width.

```tsx
import { Item, ItemActions, ItemContent, ItemTitle, Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";
import * as React from "react";

/* A week's dinners, picked from a list of recipes saved for later. */
const recipes: Record<string, { title: string; time: string }> = {
  dal: { title: "Red lentil dal", time: "35 min" },
  risotto: { title: "Mushroom risotto", time: "45 min" },
  tacos: { title: "Black bean tacos", time: "25 min" },
  soup: { title: "Leek and potato soup", time: "40 min" },
  gnocchi: { title: "Gnocchi with sage butter", time: "20 min" },
  curry: { title: "Chickpea curry", time: "30 min" },
};

type Plan = { week: string[]; ideas: string[] };

export function Lists() {
  const [plan, setPlan] = React.useState<Plan>({
    week: ["dal", "tacos"],
    ideas: ["risotto", "soup", "gnocchi", "curry"],
  });
  const columns = [
    { id: "week", label: "This week" },
    { id: "ideas", label: "Saved recipes" },
  ] as const;
  return (
    // The week is the wider column: over the saved recipes, a dragged dinner narrows to fit them.
    <Sortable
      value={plan}
      onValueChange={setPlan}
      className="grid w-full max-w-2xl gap-6 @lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]"
    >
      {columns.map((column) => (
        <section key={column.id} aria-labelledby={`plan-${column.id}`} className="flex flex-col gap-3">
          <h3
            id={`plan-${column.id}`}
            className="m-0 flex items-baseline justify-between border-b border-border/60 pb-2 font-body text-[13px] font-medium text-foreground"
          >
            {column.label}
            <span className="font-mono text-[12px] font-normal text-muted-foreground tabular-nums">
              {plan[column.id].length}
            </span>
          </h3>
          <SortableList
            id={column.id}
            label={column.label}
            aria-labelledby={`plan-${column.id}`}
            className="m-0 flex min-h-24 list-none flex-col gap-2 p-0"
          >
            {plan[column.id].map((id) => (
              <SortableItem key={id} value={id} label={recipes[id]!.title} className="group/recipe">
                <Item
                  variant="raised"
                  size="sm"
                  className="ps-1.5 group-data-lifted/recipe:shadow-overlay group-data-sortable-overlay/recipe:shadow-overlay"
                >
                  <SortableHandle />
                  <ItemContent>
                    <ItemTitle>{recipes[id]!.title}</ItemTitle>
                  </ItemContent>
                  <ItemActions>
                    <span className="font-mono text-[12px] text-muted-foreground tabular-nums">
                      {recipes[id]!.time}
                    </span>
                  </ItemActions>
                </Item>
              </SortableItem>
            ))}
            {plan[column.id].length === 0 && (
              <li className="rounded-button border border-dashed border-field-edge px-4 py-5 text-center text-[13px] text-muted-foreground">
                Drag a recipe here
              </li>
            )}
          </SortableList>
        </section>
      ))}
    </Sortable>
  );
}
```

### From the handle only

So the items' text can be selected.

```tsx
import { cn, Sortable, SortableHandle, SortableItem, SortableList } from "@zonsh/ui";
import { NotebookPenIcon } from "lucide-react";
import * as React from "react";

/* A font stack, in the order the browser tries it. */
export function HandleOnly() {
  const [stack, setStack] = React.useState(["Licht Sans", "Inter", "system-ui", "Helvetica Neue", "Arial"]);
  // The stack is saved once an item is put down, not on every arrow key while it is held.
  const [saved, setSaved] = React.useState(stack);
  const latest = React.useRef(stack);
  return (
    <div className="flex w-full max-w-md flex-col gap-3">
      <Sortable
        value={stack}
        onValueChange={(next) => {
          latest.current = next;
          setStack(next);
        }}
        onMoveEnd={() => setSaved(latest.current)}
        handleOnly
      >
        <SortableList label="Font stack" className="m-0 flex list-none flex-col p-0">
          {stack.map((font, index) => (
            <SortableItem
              key={font}
              value={font}
              className={cn(
                "flex items-center gap-2 border-b border-border/60 py-1 last:border-b-0",
                "data-lifted:bg-control-hover",
              )}
            >
              <SortableHandle />
              <span className="w-5 font-mono text-[12px] text-muted-foreground tabular-nums">
                {index + 1}
              </span>
              <code className="font-mono text-[13px] text-foreground">{font}</code>
            </SortableItem>
          ))}
        </SortableList>
      </Sortable>
      <p className="m-0 flex items-center gap-2 text-[13px] text-muted-foreground">
        <NotebookPenIcon aria-hidden className="size-4 shrink-0" />
        <code className="min-w-0 truncate font-mono text-[12px]">
          font-family: {saved.map((f) => (f.includes(" ") ? `"${f}"` : f)).join(", ")};
        </code>
      </p>
    </div>
  );
}
```

## Props

### Sortable

| Prop            | Type                                                        | Default                      |
| --------------- | ----------------------------------------------------------- | ---------------------------- |
| `value`         | `string[]` (one list) or `Record<string, string[]>` (lists) | —                            |
| `defaultValue`  | the same, uncontrolled                                      | `[]`                         |
| `onValueChange` | `(value, { item, from, to, source }) => void`               | —                            |
| `onMoveEnd`     | `({ item, from, to, cancelled }) => void`                   | —                            |
| `overlay`       | `(item) => ReactNode` — the copy under the pointer          | a copy of the item's element |
| `handleOnly`    | `boolean`                                                   | `false`                      |
| `labels`        | `Partial<SortableMessages>`                                 | English; see Accessibility   |
| `render`        | an element to draw instead of the `div`                     | —                            |

`onValueChange` fires on each arrow key, drop and cancel; `source` is `"pointer"`, `"keyboard"`, `"api"` or `"cancel"`.

### SortableList

| Prop          | Type                                                                         | Default      |
| ------------- | ---------------------------------------------------------------------------- | ------------ |
| `id`          | `string` — the list's key in a value of several lists                        | `""`         |
| `orientation` | `"vertical"` \| `"horizontal"` \| `"grid"`                                   | `"vertical"` |
| `label`       | `string` — its name in announcements, and its `aria-label` if it has no name | —            |
| `render`      | an element to draw instead of the `<ol>`                                     | —            |

`data-over` while a dragged item would land in it.

### SortableItem, SortableHandle

`SortableItem` takes `value`, `label` (defaults to `value`), `disabled` and `render` (instead of the `<li>`); `data-dragging` while its copy is out, `data-lifted` while held from the keyboard. The slides use its `translate`: leave that alone. The copy has `data-sortable-overlay` (`group-data-sortable-overlay/item:shadow-overlay`). `SortableHandle` is a ghost `Button` at `icon-sm`.

### Hooks and helpers

- `useSortable()` — `{ move(item, { list?, index? }, { focus? }), dragging, lifted }`: `move` places an item (default: the list's end) and announces it; `focus` is a selector to focus after it remounts.
- `useSortableItem()` — `{ value, label, dragging, lifted, overlay }` inside an item or your `overlay`.
- `moveSortableItem(value, item, { list?, index })` — the move as a pure function.

## Brand rules

- **Do** let the gap show where an item lands: no line or placeholder of your own.
- **Do** give every item a handle (the keyboard's way in) and make items raised rows or cards; the copy takes `shadow-overlay`, nothing heavier.
- **Don't** make dragging the only way to reach a far place, or take over touch scrolling.

## Accessibility

- Each handle is a button ("Move Feeding a starter") described by the instructions, `aria-pressed` while held; focus stays on it, even into another list. A click elsewhere drops the item; past the lists' edge, puts it back.
- Every pickup, move, drop and cancel is announced politely ("Moved to Saved recipes, position 1 of 5."), in words from `labels` or `messages.sortable`.
- Escape, an interrupted touch or a release 32px past the lists cancels a drag. Unmounting mid-drag cleans up silently.
- The copy is `aria-hidden` and inert. Under reduced motion nothing slides.

### Keyboard

| Key           | What it does                                                                                                                                                                        |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Space / Enter | Picks up the item whose handle has the focus; pressed again, drops it                                                                                                               |
| ↑ / ↓         | Moves the held item one place in a list; in a row, to the list before or after; in a grid, to the item above or below, and past the first or last row into the list before or after |
| ← / →         | Moves the held item one place in a row or a grid; in a list, to the list before or after (swapped right to left)                                                                    |
| Home / End    | Moves the held item to the start or end of its list                                                                                                                                 |
| Escape        | Puts the held item back where it was picked up; also cancels a pointer drag                                                                                                         |
| Tab           | Drops the held item where it is, and moves on                                                                                                                                       |

Arrows work only while an item is held. In another list an item keeps its position, or goes last.

---

- Import: `import { Sortable, SortableList, SortableItem, SortableHandle, useSortable, useSortableItem, moveSortableItem } from "@zonsh/ui"`
- Source: `packages/ui/src/components/sortable.tsx`
