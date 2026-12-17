# Scheduler

```tsx
import { Avatar, Tag } from "@zonsh/ui";
import { Scheduler, type SchedulerItem } from "@zonsh/ui/scheduler";
import * as React from "react";

/** The demos' today: the moment the tests freeze the clock at. */
const today = new Date(2026, 9, 1, 10);

/** A day in October 2026 (or the months either side, with an overflowing number). */
const oct = (day: number, hour = 0, minute = 0) => new Date(2026, 9, day, hour, minute);

const phases = {
  Plan: { tone: "violet", label: "Plan" },
  Build: { tone: "blue", label: "Build" },
  Launch: { tone: "orange", label: "Launch" },
} as const;

type Phase = keyof typeof phases;

type Task = SchedulerItem & { owner: string; group: Phase };

const plan: Omit<Task, "tone">[] = [
  {
    id: "brief",
    title: "Write the launch brief",
    group: "Plan",
    owner: "Maya Brandt",
    start: oct(1),
    end: oct(3),
    progress: 100,
  },
  {
    id: "pricing",
    title: "Settle the prices",
    group: "Plan",
    owner: "Jonas Weber",
    start: oct(2),
    end: oct(7),
    progress: 60,
  },
  {
    id: "site",
    title: "Product page",
    group: "Build",
    owner: "Lea Hoffmann",
    start: oct(5),
    end: oct(14),
    progress: 30,
    dependsOn: ["brief"],
  },
  {
    id: "checkout",
    title: "Checkout flow",
    group: "Build",
    owner: "Tom Kraus",
    start: oct(7),
    end: oct(17),
    progress: 10,
    dependsOn: ["pricing"],
  },
  {
    id: "docs",
    title: "Help articles",
    group: "Build",
    owner: "Maya Brandt",
    start: oct(12),
    end: oct(19),
    dependsOn: ["site"],
  },
  {
    id: "freeze",
    title: "Code freeze",
    group: "Build",
    owner: "Tom Kraus",
    start: oct(19),
    end: oct(19),
    milestone: true,
    dependsOn: ["checkout"],
  },
  {
    id: "press",
    title: "Press kit",
    group: "Launch",
    owner: "Jonas Weber",
    start: oct(14),
    end: oct(21),
    dependsOn: ["site"],
  },
  {
    id: "go",
    title: "Launch day",
    group: "Launch",
    owner: "Lea Hoffmann",
    start: oct(22),
    end: oct(22),
    milestone: true,
    dependsOn: ["freeze", "press"],
  },
];

const launch: Task[] = plan.map((task) => ({ ...task, tone: phases[task.group].tone }));

/**
 * A small product launch: phases, owners, dependencies and two milestones. Add a task from the list
 * (or a phase's +), drag from a bar's end to another bar to make it wait, and open a row's menu to
 * rename or delete it.
 */
export function ProjectGantt() {
  const [items, setItems] = React.useState<SchedulerItem[]>(launch);
  return (
    <Scheduler
      aria-label="Product launch plan"
      items={items}
      onItemsChange={(next) =>
        // A new task takes its phase's colour.
        setItems(next.map((t) => (t.group && !t.tone ? { ...t, tone: phases[t.group as Phase]?.tone } : t)))
      }
      editor
      // The colour is the phase's: the editor offers no other.
      categories={[]}
      today={today}
      columns={[
        {
          id: "owner",
          header: "Owner",
          width: 72,
          cell: (_row, [task]) => {
            const owner = (task as { owner?: string } | undefined)?.owner;
            return owner ? <Avatar size="sm" name={owner} /> : null;
          },
        },
        {
          id: "phase",
          header: "Phase",
          width: 88,
          cell: (_row, [task]) =>
            task?.group ? <Tag tone={phases[task.group as Phase].tone}>{task.group}</Tag> : null,
        },
      ]}
      defaultListWidth={360}
      toolbar={<span className="truncate text-15 font-medium">Spring collection launch</span>}
    />
  );
}
```

Work and time on one surface, in three layouts that take the same items. A **Gantt chart** lists tasks on the left beside a timeline under a two-row Licht Mono axis, with dependencies, milestones and phases. A **resource timeline** lists people or rooms, and their bookings stack in lanes. A **calendar** puts days across and the hours down — a day, a few days, the working week or a week — or shows a month of weeks. Drag anything to move it, or its end to resize it; it snaps as it goes and shows where it would land. Escape puts it back. With `editor`, it is edited in place: draw over empty time (or right click it) for a new event or booking, click one to change its title, time, row and category, add and delete tasks and rows from the list, and draw a dependency from a bar's end to another bar.

## Usage

```tsx
import { Scheduler, type SchedulerItem } from "@zonsh/ui/scheduler";

const [items, setItems] = React.useState<SchedulerItem[]>([
  { id: "brief", title: "Write the brief", start: new Date(2026, 9, 1), end: new Date(2026, 9, 3) },
  {
    id: "site",
    title: "Product page",
    start: new Date(2026, 9, 5),
    end: new Date(2026, 9, 14),
    dependsOn: ["brief"],
  },
  {
    id: "go",
    title: "Launch day",
    start: new Date(2026, 9, 22),
    end: new Date(2026, 9, 22),
    milestone: true,
  },
]);

<Scheduler aria-label="Launch plan" items={items} onItemsChange={setItems} />;
```

A calendar is the same component with `layout="calendar"`. With `editor`, new events, edits and deletions all come back through `onItemsChange`:

```tsx
<Scheduler
  aria-label="Team calendar"
  layout="calendar"
  items={events}
  onItemsChange={setEvents}
  editor
  categories={[
    { id: "focus", label: "Focus", tone: "violet" },
    { id: "hiring", label: "Hiring", tone: "orange" },
  ]}
/>
```

- `items` + `onItemsChange` — handed back with new `start`, `end` and `row`; your own fields are kept.
- `editor` — editing in place; `categories` are the kinds of item it offers (the six category tones by name without them).
- `layout` — `"gantt"` (default), `"resource"` with `rows`, or `"calendar"` with `view`.
- `aria-label` — the frame needs a name.

`end` is exclusive, as in most calendars: a task through Friday ends Saturday 00:00 and is read out as "Oct 5 – 9". The scheduler fills its width and is 576px tall (at most 80% of the viewport); set a height with a class — `h-full` to fill a frame, or `grow` in a flex column. A timeline's columns stretch when its range is narrower than the frame, so a Week or Month never ends before the frame does. It is its own entry, `@zonsh/ui/scheduler`, so it costs nothing until imported, and needs no other library to show and drag items. The editor (`editor`) needs react-day-picker and date-fns, like `DatePicker`: its days are DatePickers. It loads the first time it opens, so a read-only or drag-only scheduler never asks for them; with `editor`, install both (`pnpm add react-day-picker date-fns`). On a phone the editor's day and row are the platform's own pickers.

## When to use

- A **project plan** — dates, progress, dependencies, milestones: `layout="gantt"`.
- **Bookings and capacity** — rooms, desks, vehicles, people through a day or week: `layout="resource"`.
- **Events and meetings** — a person's or a team's days by the hour, or a month at a glance: `layout="calendar"`.
- A plan people should not change here: `readOnly` (items still open their details).
- One view only — an agenda of a day, a month on a wall: `views={["day"]}` or `views={["month"]}` with the same `defaultView`, and the header offers no switch.
- Not for picking a date (`DatePicker`, `Calendar`), what already happened (`Timeline`) or steps without dates (`Kanban`, `Table`).

## Examples

### Project plan

The chart at the top is edited in place with `editor`: "Add task" at the end of the list (or a phase's +) adds a task from today and puts its name in a field — type it and press Enter. A row's ⋯ menu renames, edits or deletes the task; Delete removes the bar in focus. To link two tasks, hover a bar (or click it): a round handle appears just after its end, with the hint "Drag to another task to link". Drag from it — a dashed line follows the pointer, the tasks it may go to are outlined, held near an edge the timeline scrolls — and let go on another bar: that one now waits for it. Click a dependency line to pick it, Delete to remove it; from the keyboard, a bar's menu (Shift+F10, or the menu key) lists the tasks it may wait for. A loop is never drawn. `categories={[]}` leaves the colour to the phase.

### Team week

A calendar of a team's week: stand-ups, meetings and focus time by the hour, two all-day items on top, and overlapping events that cascade where one starts later. The kinds of event are the `categories`, in a legend under the frame. Drag an event to another day or time, or its bottom edge to change its end. A click on empty time makes nothing: drag over it to draw an event, or right click it (long press on touch) for "New event here". Either opens the editor beside it — title, person, date, start and end, all day, category — and so does a click on an event, which can also be deleted there. The header offers every view: Day, Work week, Week, Month and the people as a timeline; `views` limits them, so `views={["day"]}` is a single day's agenda and `views={["month"]}` a month to look at.

```tsx
import { Avatar } from "@zonsh/ui";
import { Scheduler, type SchedulerItem, type SchedulerRow } from "@zonsh/ui/scheduler";
import * as React from "react";

// today, oct: as in the first example on this page that uses them.

/** A legend under a calendar: what each colour stands for, as a dot and a word. */
function Legend({ label, items }: { label: string; items: { tone: keyof typeof dots; label: string }[] }) {
  return (
    <ul
      aria-label={label}
      className="flex flex-wrap items-center gap-x-4 gap-y-1 px-1 text-12 text-foreground-soft"
    >
      {items.map((item) => (
        <li key={item.label} className="flex items-center gap-1.5">
          <span aria-hidden className={`size-2 rounded-full ${dots[item.tone]}`} />
          {item.label}
        </li>
      ))}
    </ul>
  );
}

const dots = {
  violet: "bg-tone-violet",
  orange: "bg-tone-orange",
  blue: "bg-tone-blue",
  aqua: "bg-tone-aqua",
  lime: "bg-tone-lime",
  warning: "bg-warning",
} as const;

const kinds = {
  focus: { tone: "violet", label: "Focus" },
  hiring: { tone: "orange", label: "Hiring" },
  external: { tone: "blue", label: "External" },
} as const;

type Kind = keyof typeof kinds;

/** The kinds of event and booking, as the editor offers them. */
const teamCategories = Object.entries(kinds).map(([id, kind]) => ({ id, ...kind }));

const sep = (day: number, hour = 0, minute = 0) => new Date(2026, 8, day, hour, minute);

const people: SchedulerRow[] = [
  { id: "maya", title: "Maya Brandt", description: "Design", icon: <Avatar size="sm" name="Maya Brandt" /> },
  { id: "tom", title: "Tom Kraus", description: "Engineering", icon: <Avatar size="sm" name="Tom Kraus" /> },
  {
    id: "lea",
    title: "Lea Hoffmann",
    description: "Product",
    icon: <Avatar size="sm" name="Lea Hoffmann" />,
  },
];

type TeamEvent = SchedulerItem & { kind?: Kind };

const teamEvents: Omit<TeamEvent, "tone">[] = [
  { id: "off", title: "Offsite prep", row: "lea", start: sep(29), end: oct(1), allDay: true },
  { id: "out", title: "Maya away", row: "maya", start: oct(2), end: oct(3), allDay: true },
  ...[28, 29, 30, 31, 32].map((day) => ({
    id: `standup-${day}`,
    title: "Stand-up",
    row: "tom",
    start: sep(day, 9),
    end: sep(day, 9, 20),
  })),
  { id: "plan", title: "Sprint planning", row: "lea", start: sep(28, 10), end: sep(28, 11, 30) },
  { id: "crit", title: "Design critique", row: "maya", start: sep(28, 14), end: sep(28, 15) },
  {
    id: "int1",
    title: "Interview: frontend",
    row: "tom",
    start: sep(29, 11),
    end: sep(29, 12),
    kind: "hiring",
  },
  {
    id: "sup",
    title: "Supplier call",
    row: "lea",
    start: sep(29, 13),
    end: sep(29, 14, 30),
    kind: "external",
  },
  { id: "pair", title: "Pairing: checkout", row: "tom", start: sep(30, 10), end: sep(30, 12), kind: "focus" },
  { id: "review", title: "Review the pricing page", row: "maya", start: sep(30, 10, 30), end: sep(30, 11) },
  {
    id: "panel",
    title: "Hiring panel",
    row: "lea",
    start: sep(30, 11),
    end: sep(30, 12, 30),
    kind: "hiring",
  },
  { id: "one", title: "1:1 Maya and Tom", row: "maya", start: oct(1, 10, 30), end: oct(1, 11, 15) },
  { id: "shop", title: "Workshop: onboarding", row: "lea", start: oct(1, 13), end: oct(1, 15) },
  { id: "check", title: "Release check", row: "tom", start: oct(1, 14), end: oct(1, 14, 30) },
  {
    id: "write",
    title: "Write the help article",
    row: "maya",
    start: oct(1, 15, 30),
    end: oct(1, 17),
    kind: "focus",
  },
  { id: "dinner", title: "Team dinner", row: "lea", start: oct(1, 18, 30), end: oct(1, 20, 30) },
  { id: "demo", title: "Sprint demo", row: "lea", start: oct(2, 15), end: oct(2, 16) },
  { id: "retro", title: "Retro", row: "tom", start: oct(2, 16), end: oct(2, 17) },
  { id: "int2", title: "Interview: design", row: "maya", start: oct(8, 11), end: oct(8, 12), kind: "hiring" },
  { id: "offsite", title: "Team offsite", row: "lea", start: oct(14), end: oct(17), allDay: true },
  {
    id: "review-q",
    title: "Quarterly review",
    row: "lea",
    start: oct(21, 14),
    end: oct(21, 16),
    kind: "external",
  },
];

const teamWeek: SchedulerItem[] = teamEvents.map(({ kind, ...e }) => ({
  ...e,
  category: kind,
  tone: kind ? kinds[kind].tone : undefined,
}));

/**
 * A team's week as a calendar, with every view: drag to move, draw over empty time (or right click
 * it) for a new event, and click one to edit it.
 */
export function TeamWeek() {
  const [items, setItems] = React.useState<SchedulerItem[]>(teamWeek);
  return (
    <div className="flex h-full w-full flex-col gap-2.5">
      <Scheduler
        aria-label="Team calendar"
        layout="calendar"
        views={["day", "work-week", "week", "month", "timeline"]}
        rows={people}
        items={items}
        onItemsChange={setItems}
        editor
        categories={teamCategories}
        labels={{ resourceColumn: "Person" }}
        today={today}
        className="grow"
      />
      <Legend label="Kinds of event" items={Object.values(kinds)} />
    </div>
  );
}
```

The Month view lays out whole weeks: an event of a day or more as a bar across its days, a timed one as a dot, its time and its name; a day with more than fits says "+2 more", which opens the rest in a popover. On a phone the month is numbers with a dot for each event, and the picked day's events are listed under the weeks.

### Room booking

A resource timeline in the Day zoom, with a month of bookings around it — busy days, quiet days, free weekends: rooms with their capacity, quarter-hour snapping (`step={15}`), stacked overlaps. Draw over a room's free time (or right click it) to book it in the editor, click a booking to change its title, room, time or category. With `onRowsChange`, "Add room" ends the list and each room's ⋯ menu renames or deletes it (with its bookings). In the Week zoom a resource timeline shows one week across the frame (a day at least 120px wide, scrolling sideways on a phone), where a booking is a chip in the days it touches, its name and start time inside, stacked under the day's earlier ones. The Month zoom shows the booked months, each across the frame (a day at least 28px): a day with bookings is one cell with how many, in Licht Mono on a fill that is light or heavy by how much of the day is booked (four hours or more), with a dot for each category; a click or Enter lists them in a popover, named "Atlas, Oct 1: 3 bookings". "Focus time" is `disabled`: it shows in a dashed edge and opens, but does not move.

```tsx
import { Scheduler, type SchedulerItem, type SchedulerRow } from "@zonsh/ui/scheduler";
import * as React from "react";

// Legend, dots, kinds, Kind, teamCategories, today, oct: as in the first example on this page that uses them.

const rooms: SchedulerRow[] = [
  { id: "atlas", title: "Atlas", description: "12 seats" },
  { id: "birch", title: "Birch", description: "6 seats" },
  { id: "cove", title: "Cove", description: "4 seats" },
  { id: "dock", title: "Dock", description: "2 seats" },
];

/** The first day's bookings: the Day view opens on them. */
const firstDay: SchedulerItem[] = [
  { id: "b1", row: "atlas", title: "All-hands", start: oct(1, 9), end: oct(1, 10, 30) },
  { id: "b2", row: "atlas", title: "Quarterly planning", start: oct(1, 13), end: oct(1, 17) },
  { id: "b3", row: "atlas", title: "Client workshop", start: oct(1, 15), end: oct(1, 16) },
  { id: "b4", row: "birch", title: "Design review", start: oct(1, 10), end: oct(1, 11) },
  { id: "b5", row: "birch", title: "Hiring panel", start: oct(1, 11), end: oct(1, 13) },
  { id: "b6", row: "cove", title: "1:1 Maya and Tom", start: oct(1, 9, 30), end: oct(1, 10) },
  { id: "b7", row: "cove", title: "Supplier call", start: oct(1, 14), end: oct(1, 15) },
  { id: "b8", row: "dock", title: "Focus time", start: oct(1, 8), end: oct(1, 12), disabled: true },
  { id: "b9", row: "birch", title: "Course recording", start: oct(2, 9), end: oct(2, 12) },
];

/**
 * The rest of the month around it: a weekly kickoff, a few busy days (the 7th, 14th and 22nd),
 * quiet ones, and weekends left free — all in October, so the Month zoom shows one month. [day of
 * October, room, from, to, title, kind]; times are hours, 9.5 for half past nine.
 */
const month: [number, string, number, number, string, (Kind | "locked")?][] = [
  [16, "atlas", 10, 11, "Sprint review"],
  [9, "birch", 14, 15, "Interview: frontend", "hiring"],
  [29, "cove", 9, 9.5, "1:1 Ana and Jon"],
  [29, "atlas", 13, 15, "Board prep"],
  [2, "atlas", 10, 11, "Product demo", "external"],
  [2, "cove", 15, 16, "Sprint retro"],
  [5, "atlas", 9, 9.5, "Weekly kickoff"],
  [5, "birch", 11, 12, "Interview: designer", "hiring"],
  [5, "dock", 13, 15, "Deep work", "locked"],
  [6, "cove", 10, 11, "Vendor call", "external"],
  [6, "atlas", 14, 16, "Pricing workshop"],
  [7, "atlas", 9, 10.5, "Investor update", "external"],
  [7, "atlas", 11, 12, "Roadmap review"],
  [7, "birch", 9.5, 11, "Interview loop", "hiring"],
  [7, "birch", 13, 14, "Design critique"],
  [7, "cove", 10, 10.5, "1:1 Lea and Sam"],
  [7, "cove", 15, 16, "Customer interview", "external"],
  [7, "dock", 8, 12, "Deep work", "locked"],
  [8, "birch", 10, 12, "Lesson recording"],
  [9, "atlas", 16, 17, "Friday demo"],
  [12, "atlas", 9, 9.5, "Weekly kickoff"],
  [12, "cove", 14, 15, "Agency check-in", "external"],
  [14, "atlas", 9, 17, "Planning day"],
  [14, "birch", 10, 11, "Interview: data analyst", "hiring"],
  [14, "birch", 14, 16, "Hiring debrief", "hiring"],
  [14, "cove", 11, 12, "Legal review", "external"],
  [14, "cove", 16, 17, "1:1 Ana and Jon"],
  [14, "dock", 9, 11, "Deep work", "locked"],
  [15, "birch", 13, 14, "Copy review"],
  [16, "atlas", 15, 16, "Client onboarding", "external"],
  [19, "atlas", 9, 9.5, "Weekly kickoff"],
  [19, "dock", 13, 16, "Deep work", "locked"],
  [20, "cove", 10, 11, "Supplier follow-up", "external"],
  [20, "birch", 15, 16, "Accessibility review"],
  [22, "atlas", 9, 12, "Quarterly business review", "external"],
  [22, "atlas", 13, 14, "Town hall"],
  [22, "birch", 9, 10, "Interview: support lead", "hiring"],
  [22, "birch", 11, 12.5, "Workshop recording"],
  [22, "cove", 10, 10.5, "1:1 Lea and Sam"],
  [22, "cove", 14, 15, "Partner call", "external"],
  [22, "dock", 8, 11, "Deep work", "locked"],
  [23, "atlas", 16, 17, "Friday demo"],
  [26, "atlas", 9, 9.5, "Weekly kickoff"],
  [26, "birch", 10, 11, "Menu tasting"],
  [27, "cove", 13, 14, "Customer interview", "external"],
  [28, "atlas", 10, 12, "Launch rehearsal"],
  [28, "birch", 14, 15, "Offer review", "hiring"],
  [30, "atlas", 15, 16.5, "Month-end review"],
];

const at = (day: number, hours: number) => oct(day, Math.floor(hours), (hours % 1) * 60);

const bookings: SchedulerItem[] = [
  ...firstDay,
  ...month.map(([day, row, from, to, title, kind], i) => ({
    id: `m${i + 1}`,
    row,
    title,
    start: at(day, from),
    end: at(day, to),
    ...(kind === "locked" ? { disabled: true } : kind ? { category: kind, tone: kinds[kind].tone } : {}),
  })),
];

const roomBookings: SchedulerItem[] = bookings.map((b) => {
  const category = ({ b3: "external", b5: "hiring", b7: "external" } as Record<string, Kind>)[b.id];
  return category ? { ...b, category, tone: kinds[category].tone } : b;
});

/**
 * Rooms booked through the month: overlapping bookings stack, and a booking moves between rooms. Draw
 * over a room's free time (or right click it) to book it, click a booking to edit it, and add or
 * rename rooms from the list.
 */
export function RoomBooking() {
  const [items, setItems] = React.useState(roomBookings);
  const [rows, setRows] = React.useState(rooms);
  return (
    <div className="flex h-full w-full flex-col gap-2.5">
      <Scheduler
        aria-label="Meeting rooms"
        layout="resource"
        rows={rows}
        onRowsChange={setRows}
        items={items}
        onItemsChange={setItems}
        editor
        categories={teamCategories}
        labels={{ resourceColumn: "Room", addRow: "Add room", newRow: "New room" }}
        defaultZoom="day"
        step={15}
        defaultDate={oct(1, 8)}
        today={today}
        defaultListWidth={180}
        className="grow"
      />
      <Legend label="Kinds of booking" items={Object.values(kinds)} />
    </div>
  );
}
```

### Read-only

A course term in the Month zoom; nothing moves, arrow keys still go from item to item.

```tsx
import { Scheduler, type SchedulerItem } from "@zonsh/ui/scheduler";

// today, oct: as in the first example on this page that uses them.

const semester: SchedulerItem[] = [
  { id: "m1", title: "Module 1 · Foundations", start: oct(1), end: oct(15) },
  { id: "m2", title: "Module 2 · Practice", start: oct(15), end: oct(36) },
  { id: "e1", title: "Mid-term essay", start: oct(36), end: oct(36), milestone: true },
  { id: "m3", title: "Module 3 · Projects", start: oct(36), end: oct(64) },
  { id: "e2", title: "Final presentation", start: oct(64), end: oct(64), milestone: true },
];

/** A course term to look at, in months: nothing moves, items still open. */
export function ReadOnly() {
  return (
    <Scheduler
      aria-label="Autumn term"
      items={semester}
      readOnly
      defaultZoom="month"
      today={today}
      className="h-80"
    />
  );
}
```

### Empty and loading

`loading` shows placeholders and sets `aria-busy`. With no rows a timeline says nothing is scheduled; `empty` takes your own empty state with the action that fills it.

```tsx
import { Scheduler } from "@zonsh/ui/scheduler";

// today: as in the first example on this page that uses them.

/** Before there is anything to show: loading placeholders, then the empty state. */
export function EmptyAndLoading({ state = "empty" }: { state?: "empty" | "loading" }) {
  return (
    <Scheduler
      aria-label="Release plan"
      items={[]}
      loading={state === "loading"}
      today={today}
      className="h-80"
    />
  );
}

/* ── Calendar ──────────────────────────────────────────────────────────────── */
```

## Views

| Layout              | View               | Shows                                                                                                                | Snaps to            |
| ------------------- | ------------------ | -------------------------------------------------------------------------------------------------------------------- | ------------------- |
| `gantt`, `resource` | `zoom="day"`       | an hour a column, 64px, under the day                                                                                | an hour, or `step`  |
| `gantt`, `resource` | `zoom="week"`      | a day a column, 48px, under "W40 · Sep 28 – Oct 4"                                                                   | a day               |
| `resource`          | `zoom="week"`      | one week across the frame, a day at least 120px, bookings as chips in their days                                     | a day               |
| `resource`          | `zoom="month"`     | each booked month across the frame, a cell a day with how many                                                       | a day               |
| `gantt`, `resource` | `zoom="month"`     | a day of 16px, under week labels and the month                                                                       | a day               |
| `calendar`          | `view="day"`       | one day by the hour, 48px an hour                                                                                    | `step` (15 minutes) |
| `calendar`          | `view="days"`      | `days` days from `date` (3)                                                                                          | `step`              |
| `calendar`          | `view="work-week"` | the week without the locale's weekend                                                                                | `step`              |
| `calendar`          | `view="week"`      | seven days from the locale's first                                                                                   | `step`              |
| `calendar`          | `view="month"`     | the weeks of `date`'s month                                                                                          | a day               |
| `calendar`          | `view="timeline"`  | the items as a timeline: a resource timeline with `rows`, a Gantt chart without, in the zoom nearest the view before | as that zoom        |

`views` sets what the calendar's header offers (Day, Week and Month by default). The header holds Today, the previous and next period and the period's name in Licht; `date`, `defaultDate` and `onDateChange` set the period. Pressing a day's heading opens that day when `views` has `"day"`.

**Timelines.** Changing zoom keeps the moment in the middle in place. The axis covers everything scheduled and today, plus a period before and two after; `range` sets it. The period's name stays in view as the timeline scrolls, and the bars fade into an edge they run on past. Today is a pill on the axis and a quiet line down the rows. A name too long for its bar sits after it — in a resource row only where its lane is free that far, otherwise it ends in "…" and the whole of it, with when, shows on hover. In the Day zoom a bar says when it starts beside its name, where there is room.

**Calendars.** Events of a whole day or more (midnight to midnight, 24 hours or longer, or `allDay`) sit in the all-day row; the rest in the time grid, split at midnight. Overlapping events are laid as Apple and Google Calendar lay them: events that start within half an hour of each other sit side by side, so both names show; one that starts later is drawn over the lower part of the earlier one, cascading, with a line of the ground around it — the earlier name stays in view above it. No event is drawn narrower than 64px: past that the columns overlap in steps. A name wraps at its words and ends in "…" on its last line; the time under it shows as a range, its start, or not at all as the event narrows; an event of half an hour or less says "Stand-up, 9 AM" on one line. A coloured event is a stripe of its tone on its leading edge over a light tint of it; one without a tone sits in the raised material; past events are drawn a little quieter, and an open or dragged one is lifted. The grid opens at the start of `workHours` (8 to 18) or the first event before it, and shades the hours outside them. The now line is drawn in the ink across today, with a dot where it begins, over the events, and as a hairline across the other days; its time is in the margin.

Weeks start on the locale's first day (or `weekStartsOn`); weekends, date and time formats are the locale's (12 or 24 hours, or `hour12`), week numbers ISO 8601. Time is counted in calendar days and hours, so a day keeps its length when the clocks change and an item moved a day keeps its time of day.

## Creating

Drag over empty space — a calendar's time grid, all-day row or month, or a resource timeline's row — and a dashed "New event" (or "New booking") follows the pointer, snapping to `step` (or whole days). A click alone makes nothing. A right click on empty space, or a long press on touch, opens its menu with "New event here", an hour (or a day) at that point. On touch, a long press then a drag draws, so a swipe still scrolls.

With `editor`, what is drawn opens in the editor and comes back through `onItemsChange` (`details.change` `"create"`, an id from `createId`) when it is saved. Without it, `onItemCreate` gets `{ start, end, allDay, row }` to add — at once, or after asking for a title. From the keyboard, give people a button of your own that adds an item and opens it.

## Editing

`editor` turns on the built-in editor, a popover beside the item (a drawer on a phone), loaded the first time it opens:

- **Title**, the **row** (a room, a person — with `rows`), the **date** with a start and end time (`DatePicker`, `TimeField`; an end before the start runs past midnight), or the dates of a task or an all-day event (`DateRangePicker`), **All day** on a calendar, and the **category**: a dot of its tone with its name, never the colour alone.
- **Save** (Enter in the title), **Cancel** or Escape, and **Delete** for an item that exists. Delete (or Backspace) on an item in focus deletes it too, and a right click or the menu key opens its menu: Edit and Delete, and on a Gantt chart the tasks it may wait for.
- Every change comes back through `onItemsChange`, with `details.change` `"create"`, `"edit"`, `"delete"` or `"dependency"` and `details.source` `"editor"`, `"pointer"` or `"keyboard"`. Deleting a task takes it out of the `dependsOn` of the tasks that waited for it.
- A Gantt chart (without `rows`) ends its list with "Add task", each phase has its own +, and a row's ⋯ menu renames, edits or deletes the task. A resource timeline does the same for its rows with `onRowsChange`: "Add row" (`labels.addRow`), rename and delete, the bookings in a deleted row deleted with it.
- A category sets the item's `tone`, and with your own `categories` its `category` id too. Locked (`disabled`) items and a `readOnly` schedule open `renderDetails` instead.

## Details

`renderDetails` shows what you return in a popover beside an item when it is clicked, tapped or opened with Enter — on a phone, in a bottom drawer. With `editor`, items that can change open in the editor instead. `onItemOpen` is called either way, for a page or dialog of your own.

## On a phone

Under 640px a timeline's list keeps only its first column, at most 40% of the width; the timeline scrolls both ways under one finger. A calendar's week keeps its days at least 88px wide and scrolls sideways, and its header puts the views under the period — as a select when there are more than three. The month becomes a phone calendar's: the weeks as numbers with up to three dots a day, and the picked day's events (today's at first) listed under them; a tap picks a day, another opens an event, and the arrow keys still move a focused one, the list following it. A long press (400ms) picks an item up, so a swipe still scrolls; held near an edge it scrolls. A tap opens details in a drawer. Resize handles are wider on touch.

## Props

| Prop               | Type                                                                            | Default                               |
| ------------------ | ------------------------------------------------------------------------------- | ------------------------------------- |
| `layout`           | `"gantt" \| "resource" \| "calendar"`                                           | `"gantt"`                             |
| `items`            | `SchedulerItem[]` — controlled                                                  | —                                     |
| `defaultItems`     | `SchedulerItem[]` — uncontrolled                                                | `[]`                                  |
| `onItemsChange`    | `(items, details: SchedulerChangeDetails) => void`                              | —                                     |
| `onItemCreate`     | `(draft: SchedulerDraft) => void` — a drawn event or booking, without `editor`  | —                                     |
| `editor`           | `boolean` — edit in place: create, edit, delete, add tasks, draw dependencies   | `false`                               |
| `categories`       | `SchedulerCategory[]` — the kinds the editor offers                             | the six category tones                |
| `onRowsChange`     | `(rows, details: SchedulerRowChangeDetails) => void` — add, rename, delete rows | —                                     |
| `createId`         | `() => string` — a new item's or row's id                                       | `crypto.randomUUID()`                 |
| `rows`             | `SchedulerRow[]` — required for `resource`                                      | a row per item                        |
| `columns`          | `SchedulerColumn[]` — more list columns after the title                         | `[]`                                  |
| `zoom`             | `"day" \| "week" \| "month"`                                                    | —                                     |
| `defaultZoom`      | `SchedulerZoom`                                                                 | `"week"`                              |
| `onZoomChange`     | `(zoom: SchedulerZoom) => void`                                                 | —                                     |
| `zooms`            | `SchedulerZoom[]` — the zoom levels offered                                     | all three                             |
| `view`             | `SchedulerView` — a calendar's, controlled                                      | —                                     |
| `defaultView`      | `SchedulerView`                                                                 | `"week"`                              |
| `onViewChange`     | `(view: SchedulerView) => void`                                                 | —                                     |
| `views`            | `SchedulerView[]` — the views offered; one alone hides the switch               | `["day", "week", "month"]`            |
| `days`             | `number` — the `"days"` view's length                                           | `3`                                   |
| `date`             | `Date` — a calendar's period, controlled                                        | —                                     |
| `onDateChange`     | `(date: Date) => void`                                                          | —                                     |
| `defaultDate`      | `Date` — in view first                                                          | the earliest item (a calendar: today) |
| `step`             | `number` — minutes a calendar (and the Day zoom) snaps to                       | `15` (Day zoom: `60`)                 |
| `workHours`        | `{ start: number; end: number }` — hours                                        | `{ start: 8, end: 18 }`               |
| `hour12`           | `boolean`                                                                       | the locale's                          |
| `range`            | `{ start: Date; end: Date }`                                                    | what is scheduled, and today          |
| `today`            | `Date` — where the today and now lines are                                      | now                                   |
| `weekStartsOn`     | `0`–`6`, Sunday to Saturday                                                     | the locale's                          |
| `readOnly`         | `boolean`                                                                       | `false`                               |
| `loading`          | `boolean`                                                                       | `false`                               |
| `empty`            | `ReactNode`                                                                     | `labels.empty`                        |
| `toolbar`          | `ReactNode` — the start of the header row                                       | —                                     |
| `controls`         | `boolean` — Today, the zoom or views, and a calendar's previous and next        | `true`                                |
| `renderDetails`    | `(item) => ReactNode`                                                           | —                                     |
| `onItemOpen`       | `(item) => void`                                                                | —                                     |
| `size`             | `"default" \| "sm"` — 38 or 30px rows                                           | `"default"`                           |
| `variant`          | `"region" \| "card"`                                                            | `"region"`                            |
| `defaultListWidth` | `number` — px                                                                   | 240, plus the columns                 |
| `labels`           | `Partial<SchedulerMessages>`                                                    | —                                     |

`SchedulerItem`: `id`, `title`, `start`, `end`, `row` (resource), `group` (a Gantt chart without `rows`), `progress` (0–100), `tone`, `category`, `milestone`, `disabled`, `allDay` (calendar), `dependsOn` (ids). `SchedulerRow`: `id`, `title`, `description`, `icon`, `group`. `SchedulerColumn`: `id`, `header`, `cell(row, items)`, `width`. `SchedulerChangeDetails`: `item`, `previous`, `change` (`"move"`, `"start"`, `"end"`, `"row"`, `"create"`, `"edit"`, `"delete"` or `"dependency"`) and `source` (`"pointer"`, `"keyboard"` or `"editor"`). `SchedulerRowChangeDetails`: `row`, `change` (`"create"`, `"edit"` or `"delete"`). `SchedulerCategory`: `id`, `label`, `tone`. `SchedulerDraft`: `start`, `end`, `allDay`, `row`. `SchedulerView`: `"day"`, `"days"`, `"work-week"`, `"week"`, `"month"` or `"timeline"`.

Other `<div>` props go to the frame. Editing parts: `scheduler-editor` (the form, `data-kind`, `data-new`), `scheduler-draft`, `scheduler-add`, `scheduler-add-to-group`, `scheduler-row-actions`, `scheduler-row-name`, `scheduler-item-connector`, `scheduler-link` (`data-link="from>to"`, `data-selected`). Data attributes: `data-slot="scheduler"` with `data-layout`, `data-zoom` (timelines), `data-view` (calendars), `data-dragging`, `data-narrow`, `data-empty`; items `data-slot="scheduler-item"` with `data-id`, `data-tone`, `data-milestone`, `data-all-day`, `data-disabled`, `data-dragging`, and on a calendar `data-past` and `data-stacked` (drawn over an earlier event).

`labels` renames the controls, column headers and everything read out; a `LocaleProvider` sets them for every scheduler (`messages.scheduler`), and the German pack has them.

## Brand rules

- **Do** keep items in the material. A `tone` marks a kind of work (category tone) or a state (status colour: late, blocked, due) — one meaning each — with the same words in a column or a legend (a dot and a word for each, under the frame, as the calendar demos do).
- **Do** name items as the work is named: "Product page", "Hiring panel". The dates are on the axis and read out with the item.
- **Do** use the Week zoom for plans, the Day zoom for bookings, and a calendar's week for meetings; start where the work is (`defaultDate`).
- **Don't** colour every item, or mix category tones and status colours on one chart: they would read as one scale.
- **Don't** invent progress, owners or dates in sample data presented as real.

## Accessibility

- A timeline's rows are a list, each placed in the whole ("3 of 8") even while only those on screen are drawn. Each bar is a button named with its title, its row (resource), its dates, its progress and "Locked" when disabled, described by the keyboard instructions, and read as a "task" or a "booking". One bar is in the tab order; the focused bar scrolls into view clear of the axis and the list.
- A calendar's events are buttons in reading order — the all-day row, then by start — named with the title, the date and time and "Locked", read as an "event". Each is in the tab order once, however many days or weeks it is drawn across. A day's heading is a button that opens it; today's is `aria-current="date"`. The period's name is a polite live heading, so Previous and Next say where they went.
- Every pickup, move, resize, row change, new event, cancel and unchanged drop is said in a polite live region: "Design moved to Oct 9 – 15.", "Interview moved to South room, Oct 6.", "Sprint planning moved to Sep 28, 10:15 – 11:45 AM.", "Move cancelled. Design stays Oct 8 – 14." Nothing the keyboard does animates.
- The axis, the grid, weekend and off-hours shading, the today and now lines and dependency lines are decoration, hidden from screen readers; what they show is in each item's name.

### Keyboard

On a timeline's bar:

| Key                       | What it does                                                         |
| ------------------------- | -------------------------------------------------------------------- |
| ↑ / ↓                     | The item before or after                                             |
| Home / End                | The first or last item                                               |
| ← / →                     | Moves the bar a unit (mirrored right to left)                        |
| Shift + ← / →             | Moves its end                                                        |
| Alt + Shift + ← / →       | Moves its start                                                      |
| Alt + ↑ / ↓               | Moves a booking to the row above or below                            |
| Enter / Space             | Opens the item (in the editor, with `editor`)                        |
| Delete / Backspace        | Deletes it, with `editor`                                            |
| Shift + F10, the menu key | Its menu: edit, the tasks it waits for, delete                       |
| Escape                    | Puts a dragged bar back                                              |
| ← / → on the list handle  | Resizes the list; Shift for bigger steps, Home and End to its limits |

On a calendar's event in the time grid:

| Key                 | What it does                                                                              |
| ------------------- | ----------------------------------------------------------------------------------------- |
| Tab / Shift + Tab   | The next or previous event                                                                |
| Home / End          | The first or last event                                                                   |
| ↑ / ↓               | Moves it a `step` earlier or later                                                        |
| ← / →               | Moves it to the day before or after (mirrored right to left), bringing that day into view |
| Shift + ↑ / ↓       | Moves its end                                                                             |
| Alt + Shift + ↑ / ↓ | Moves its start                                                                           |
| Enter / Space       | Opens the event (in the editor, with `editor`)                                            |
| Delete / Backspace  | Deletes it, with `editor`                                                                 |
| Escape              | Puts a dragged event back                                                                 |

In the all-day row and on the month:

| Key                 | What it does                                   |
| ------------------- | ---------------------------------------------- |
| ← / →               | Moves it a day                                 |
| ↑ / ↓               | Moves it a week                                |
| Shift + ← / →       | Moves its end a day                            |
| Alt + Shift + ← / → | Moves its start a day                          |
| Enter / Space       | Opens the event (in the editor, with `editor`) |
| Delete / Backspace  | Deletes it, with `editor`                      |

---

- Import: `import { Scheduler } from "@zonsh/ui/scheduler"`
- Source: `packages/ui/src/components/scheduler.tsx`
