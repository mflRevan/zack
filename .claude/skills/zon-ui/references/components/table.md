# Table

```tsx
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";

const rows = [
  { name: "Trip itinerary.pdf", folder: "Travel", status: "Synced", updated: "2026-09-28" },
  { name: "Kitchen plan.png", folder: "Home", status: "Syncing", updated: "2026-09-27" },
  { name: "Tax return 2025.pdf", folder: "Paperwork", status: "Paused", updated: "2026-09-21" },
  { name: "Birthday video.mov", folder: "Photos", status: "Sync failed", updated: "2026-09-19" },
];

export function Default() {
  return (
    <Table>
      <TableCaption>Example files in a synced folder.</TableCaption>
      <TableHeader>
        <TableRow>
          <TableHead>File</TableHead>
          <TableHead>Folder</TableHead>
          <TableHead>Status</TableHead>
          <TableHead numeric>Last change</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map((row) => (
          <TableRow key={row.name}>
            <TableCell className="text-foreground">{row.name}</TableCell>
            <TableCell>{row.folder}</TableCell>
            <TableCell>
              <Tag
                dot
                variant={row.status === "Paused" ? "muted" : "default"}
                tone={row.status === "Sync failed" ? "destructive" : undefined}
              >
                {row.status}
              </Tag>
            </TableCell>
            <TableCell numeric>{row.updated}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
```

A 20px `surface-card` object that scrolls sideways when columns don't fit: hairline rows with a subtle hover, eyebrow headers, numbers in tabular Licht Mono. Cells carry the card's padding, so rules run edge to edge.

## Usage

```tsx
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zonsh/ui";

<Table>
  <TableHeader>
    <TableRow>
      <TableHead>Folder</TableHead>
      <TableHead numeric>Files</TableHead>
    </TableRow>
  </TableHeader>
  <TableBody>
    <TableRow>
      <TableCell>Photos</TableCell>
      <TableCell numeric>1,204</TableCell>
    </TableRow>
  </TableBody>
</Table>;
```

- `numeric` — on `TableHead` and `TableCell`: mono, tabular, right-aligned. `align="end"` sets a column at the end without mono (people, dates); in a `fit` table set it on the `TableHead`, which carries it to the column's cells.
- `size` — `"sm"` for 30px rows on dense screens.
- `variant` — `"plain"` drops the card, for a table that is part of the page.

### Row headers

When one cell names its row (a feature in a plan comparison, a month in a report), make it a `TableHead`: in a body or footer row it is a `<th scope="row">` in the foreground ink, announced with every cell in the row.

```tsx
<TableRow>
  <TableHead>Custom domains</TableHead>
  <TableCell>1</TableCell>
  <TableCell>10</TableCell>
</TableRow>
```

## When to use

- `size="sm"` on admin and dashboard screens, with `size="sm"` controls around it. Under a dense theme (`density: "dense"`), every size is smaller already: keep the default size, or `sm` only for a table of plain text, since a 22px `Tag` fills a dense `sm` row.
- `TableGroup` for a few meaningful sets (by status, owner, month) scanned one at a time.
- `fit` where you don't control the width (a split pane, a sidebar, a tile): columns give way to the title instead of scrolling. Typical: work items by status.
- `TableVirtualBody` from a few hundred rows on; below that render all rows, so they can be searched and printed.
- Not for layout or a few facts: use a definition list or `FeatureList`.

## Examples

### Plain

`variant="plain"` drops the card (edge, corners, shadow, ground) for a table that is part of the page: a list in a settings section, a report beside its text. Everything else stays.

```tsx
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";

// rows: as in the first example on this page that uses them.

/** The same table without the card: part of the page, across its column. */
export function Plain() {
  return (
    <Table variant="plain">
      <TableHeader>
        <TableRow>
          <TableHead>File</TableHead>
          <TableHead>Folder</TableHead>
          <TableHead>Status</TableHead>
          <TableHead numeric>Last change</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map((row) => (
          <TableRow key={row.name}>
            <TableCell className="text-foreground">{row.name}</TableCell>
            <TableCell>{row.folder}</TableCell>
            <TableCell>
              <Tag
                dot
                variant={row.status === "Paused" ? "muted" : "default"}
                tone={row.status === "Sync failed" ? "destructive" : undefined}
              >
                {row.status}
              </Tag>
            </TableCell>
            <TableCell numeric>{row.updated}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
```

### Empty

Keep the column heads and give the body one row whose cell spans every column (`colSpan`) and holds an `Empty`: what is missing, why, and the action that fills it. Drop the row's hover (`hover:bg-transparent`) and the cell's padding (`p-0`). `DataTable` does this with `emptyMessage`.

```tsx
import { Button, Empty as EmptyState, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zonsh/ui";
import { FolderSyncIcon } from "lucide-react";

/** No rows yet: one row across every column holds the empty state, under the column heads. */
export function Empty() {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>File</TableHead>
          <TableHead>Folder</TableHead>
          <TableHead>Status</TableHead>
          <TableHead numeric>Last change</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow className="hover:bg-transparent">
          <TableCell colSpan={4} className="p-0">
            <EmptyState className="py-10 md:py-12">
              <EmptyMedia>
                <FolderSyncIcon />
              </EmptyMedia>
              <EmptyTitle>No synced files yet</EmptyTitle>
              <EmptyDescription>
                Choose a folder on this computer and its files appear here as they sync.
              </EmptyDescription>
              <EmptyActions>
                <Button variant="secondary">Choose a folder</Button>
              </EmptyActions>
            </EmptyState>
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  );
}
```

### Dense

`size="sm"`: 30px rows for data-heavy screens.

```tsx
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zonsh/ui";

export function Dense() {
  return (
    <Table size="sm" aria-label="Workspace members">
      <TableHeader>
        <TableRow>
          <TableHead>ID</TableHead>
          <TableHead>Role</TableHead>
          <TableHead numeric>Seats</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow>
          <TableCell className="font-mono tabular-nums">WS-0012</TableCell>
          <TableCell>Admin</TableCell>
          <TableCell numeric>2</TableCell>
        </TableRow>
        <TableRow data-selected="">
          <TableCell className="font-mono tabular-nums">WS-0013</TableCell>
          <TableCell>Editor</TableCell>
          <TableCell numeric>6</TableCell>
        </TableRow>
        <TableRow>
          <TableCell className="font-mono tabular-nums">WS-0014</TableCell>
          <TableCell>Viewer</TableCell>
          <TableCell numeric>14</TableCell>
        </TableRow>
      </TableBody>
    </Table>
  );
}
```

### Grouped rows

One `TableGroup` per set in place of `TableBody`, each opened by a `TableGroupHeader`: a quiet `--control-surface` band with the label (text or a `Tag`), a mono count and an optional mono summary. The label is a button with a turning chevron; `defaultOpen={false}` starts closed, `collapsible={false}` makes it a plain label. Opening fades rows in as each rises 4px, a beat apart, within 300ms (a fade alone under reduced motion); closing is instant.

```tsx
import { Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";

// rows: as in the first example on this page that uses them.

const groups = [
  {
    status: "Shipped",
    rows: [
      { customer: "Maya Okafor", order: "#1042", items: 3, placed: "2026-09-28" },
      { customer: "Lucas Moreau", order: "#1041", items: 1, placed: "2026-09-27" },
      { customer: "Hana Sato", order: "#1039", items: 2, placed: "2026-09-26" },
    ],
  },
  {
    status: "On hold",
    rows: [{ customer: "Priya Nair", order: "#1038", items: 4, placed: "2026-09-21" }],
  },
  {
    status: "Payment failed",
    rows: [
      { customer: "Daniel Kim", order: "#1036", items: 1, placed: "2026-09-19" },
      { customer: "Sofia Rossi", order: "#1035", items: 2, placed: "2026-09-18" },
    ],
  },
];

export function Grouped() {
  return (
    <Table aria-label="Shop orders by status">
      <TableHeader>
        <TableRow>
          <TableHead>Customer</TableHead>
          <TableHead>Order</TableHead>
          <TableHead numeric>Items</TableHead>
          <TableHead numeric>Placed</TableHead>
        </TableRow>
      </TableHeader>
      {groups.map((group) => (
        <TableGroup key={group.status} defaultOpen={group.status !== "On hold"}>
          <TableGroupHeader
            colSpan={4}
            count={group.rows.length}
            summary={`${group.rows.reduce((sum, row) => sum + row.items, 0)} items`}
          >
            <Tag
              dot
              variant={group.status === "On hold" ? "muted" : "default"}
              tone={group.status === "Payment failed" ? "destructive" : undefined}
            >
              {group.status}
            </Tag>
          </TableGroupHeader>
          {group.rows.map((row) => (
            <TableRow key={row.order}>
              <TableCell className="text-foreground">{row.customer}</TableCell>
              <TableCell className="font-mono tabular-nums">{row.order}</TableCell>
              <TableCell numeric>{row.items}</TableCell>
              <TableCell numeric>{row.placed}</TableCell>
            </TableRow>
          ))}
        </TableGroup>
      ))}
    </Table>
  );
}
```

### Sticky group headers

With `sticky`, a group's header stays at the top of the card while its rows scroll under it. Give the card a height through `containerProps` (`max-h-80` here).

```tsx
import { Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow } from "@zonsh/ui";

const months = [
  { month: "October 2026", days: ["10-05", "10-04", "10-03", "10-02", "10-01"] },
  { month: "September 2026", days: ["09-30", "09-29", "09-28", "09-27", "09-26", "09-25", "09-24"] },
  { month: "August 2026", days: ["08-31", "08-30", "08-29", "08-28"] },
];

export function StickyGroups() {
  return (
    <Table size="sm" aria-label="Daily course activity" containerProps={{ className: "max-h-80" }}>
      <TableHeader>
        <TableRow>
          <TableHead>Date</TableHead>
          <TableHead numeric>Lessons completed</TableHead>
          <TableHead numeric>Questions asked</TableHead>
        </TableRow>
      </TableHeader>
      {months.map((group) => (
        <TableGroup key={group.month}>
          <TableGroupHeader sticky colSpan={3} count={group.days.length}>
            {group.month}
          </TableGroupHeader>
          {group.days.map((day, i) => (
            <TableRow key={day}>
              <TableCell className="font-mono whitespace-nowrap tabular-nums">2026-{day}</TableCell>
              <TableCell numeric>{40 + ((i * 7) % 23)}</TableCell>
              <TableCell numeric>{1 + ((i * 3) % 5)}</TableCell>
            </TableRow>
          ))}
        </TableGroup>
      ))}
    </Table>
  );
}

/* ── Fit ───────────────────────────────────────────────────────────────────── */
```

### Fit to the container

With `fit`, the table follows **its container's** width instead of scrolling. Titles stay on one line: when the widest no longer fits, the next column by `priority` steps out, or, if `inline`, moves into the title cell after the title. Titles wrap only once every column that can step out has. Changes glide (see How fit works); narrow the stage with its handle to watch.

Set each column's behaviour on its `TableHead`; a row has one cell per column, as direct children, each following its header by position.

```tsx
<Table fit aria-label="Project tasks" containerProps={{ className: "h-[30rem]" }}>
  <TableHeader>
    <TableRow>
      <TableHead>Task</TableHead>
      {/* Steps out second, and then rides inline after the title. */}
      <TableHead priority={2} inline>
        Ticket
      </TableHead>
      {/* Steps out first (screen readers still hear it). */}
      <TableHead priority={1}>Area</TableHead>
      {/* No priority: always its own column. */}
      <TableHead align="end">Due</TableHead>
    </TableRow>
  </TableHeader>
  <TableGroup>
    <TableGroupHeader sticky icon={<CircleDotIcon />} count={2}>
      In progress
    </TableGroupHeader>
    {/* <TableRow><TableCell>…</TableCell> × 4</TableRow> */}
  </TableGroup>
</Table>
```

```tsx
import { Avatar, AvatarGroup, Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";
import { CircleCheckIcon, CircleDashedIcon, CircleDotIcon, GitPullRequestIcon, SignalHighIcon, SignalLowIcon, SignalMediumIcon, TimerIcon } from "lucide-react";

type Status = "review" | "progress" | "planned" | "done";

interface Task {
  id: string;
  title: string;
  status: Status;
  priority: "high" | "medium" | "low";
  area: string;
  /** Estimated effort in working days. */
  effort: number;
  due: string;
  owners: string[];
}

const tasks: Task[] = [
  {
    id: "EP-231",
    title: "Let customers save items to a wishlist",
    status: "review",
    priority: "high",
    area: "Mobile",
    effort: 3,
    due: "Oct 06",
    owners: ["Anna Becker", "Jonas Weber"],
  },
  {
    id: "EP-228",
    title: "Retry failed payments with a backoff",
    status: "review",
    priority: "medium",
    area: "Payments",
    effort: 2,
    due: "Oct 07",
    owners: ["Jonas Weber"],
  },
  {
    id: "EP-224",
    title: "Write an audit log entry for every refund",
    status: "review",
    priority: "medium",
    area: "Backend",
    effort: 2,
    due: "Oct 09",
    owners: ["Lea Schmitz", "Tom Fischer"],
  },
  {
    id: "EP-252",
    title: "Warn when a photo upload is too large",
    status: "review",
    priority: "high",
    area: "Mobile",
    effort: 2,
    due: "Oct 08",
    owners: ["Lea Schmitz"],
  },
  {
    id: "EP-250",
    title: "Show a preview beside the product editor",
    status: "review",
    priority: "medium",
    area: "Frontend",
    effort: 3,
    due: "Oct 08",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-247",
    title: "Send a reminder for a forgotten basket",
    status: "review",
    priority: "medium",
    area: "Mobile",
    effort: 1,
    due: "Oct 10",
    owners: ["Anna Becker"],
  },
  {
    id: "EP-245",
    title: "Refund to the card that was charged",
    status: "review",
    priority: "high",
    area: "Payments",
    effort: 3,
    due: "Oct 10",
    owners: ["Jonas Weber", "Lea Schmitz"],
  },
  {
    id: "EP-243",
    title: "Keep a copy of every original upload",
    status: "review",
    priority: "low",
    area: "Backend",
    effort: 1,
    due: "Oct 11",
    owners: ["Mia Wagner"],
  },
  {
    id: "EP-236",
    title: "Offline mode for the order history",
    status: "progress",
    priority: "high",
    area: "Mobile",
    effort: 5,
    due: "Oct 14",
    owners: ["Anna Becker"],
  },
  {
    id: "EP-233",
    title: "Role-based access for the admin area",
    status: "progress",
    priority: "high",
    area: "Frontend",
    effort: 4,
    due: "Oct 16",
    owners: ["Mia Wagner", "Lea Schmitz"],
  },
  {
    id: "EP-219",
    title: "Move the nightly export to the new storage bucket",
    status: "progress",
    priority: "low",
    area: "Data",
    effort: 1,
    due: "Oct 10",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-238",
    title: "Dark theme for the mobile app",
    status: "progress",
    priority: "high",
    area: "Mobile",
    effort: 3,
    due: "Oct 15",
    owners: ["Anna Becker", "Jonas Weber"],
  },
  {
    id: "EP-237",
    title: "Check out as a guest in one step",
    status: "progress",
    priority: "medium",
    area: "Frontend",
    effort: 4,
    due: "Oct 16",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-235",
    title: "Show prices in the local currency",
    status: "progress",
    priority: "medium",
    area: "Payments",
    effort: 2,
    due: "Oct 16",
    owners: ["Jonas Weber"],
  },
  {
    id: "EP-234",
    title: "Rebuild the search index every hour",
    status: "progress",
    priority: "high",
    area: "Data",
    effort: 5,
    due: "Oct 17",
    owners: ["Lea Schmitz", "Mia Wagner"],
  },
  {
    id: "EP-232",
    title: "Rate-limit the public API by key",
    status: "progress",
    priority: "low",
    area: "Backend",
    effort: 2,
    due: "Oct 18",
    owners: ["Anna Becker"],
  },
  {
    id: "EP-241",
    title: "Accept bank transfers for large orders",
    status: "planned",
    priority: "medium",
    area: "Payments",
    effort: 3,
    due: "Oct 23",
    owners: ["Jonas Weber", "Mia Wagner"],
  },
  {
    id: "EP-244",
    title: "Share a product straight from the mobile app",
    status: "planned",
    priority: "low",
    area: "Mobile",
    effort: 2,
    due: "Oct 28",
    owners: ["Anna Becker"],
  },
  {
    id: "EP-246",
    title: "Release notes for the 2.4 update",
    status: "planned",
    priority: "low",
    area: "Docs",
    effort: 1,
    due: "Nov 04",
    owners: ["Lea Schmitz"],
  },
  {
    id: "EP-248",
    title: "Load-test the checkout before the sale",
    status: "planned",
    priority: "medium",
    area: "Backend",
    effort: 3,
    due: "Nov 06",
    owners: ["Tom Fischer", "Jonas Weber", "Anna Becker"],
  },
  {
    id: "EP-251",
    title: "Import last year's orders for reporting",
    status: "planned",
    priority: "medium",
    area: "Data",
    effort: 3,
    due: "Oct 22",
    owners: ["Lea Schmitz"],
  },
  {
    id: "EP-253",
    title: "Show customers where their parcel is",
    status: "planned",
    priority: "low",
    area: "Frontend",
    effort: 5,
    due: "Oct 24",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-254",
    title: "Split one payment across two cards",
    status: "planned",
    priority: "medium",
    area: "Payments",
    effort: 3,
    due: "Oct 27",
    owners: ["Jonas Weber"],
  },
  {
    id: "EP-255",
    title: "Write the runbook for a failed deploy",
    status: "planned",
    priority: "low",
    area: "Docs",
    effort: 2,
    due: "Oct 29",
    owners: ["Anna Becker", "Mia Wagner"],
  },
  {
    id: "EP-207",
    title: "Single sign-on for the internal tools",
    status: "done",
    priority: "high",
    area: "Backend",
    effort: 4,
    due: "Sep 26",
    owners: ["Mia Wagner"],
  },
  {
    id: "EP-211",
    title: "Charge VAT by the buyer's country",
    status: "done",
    priority: "medium",
    area: "Payments",
    effort: 3,
    due: "Sep 29",
    owners: ["Jonas Weber", "Anna Becker"],
  },
  {
    id: "EP-214",
    title: "Push a notice when an order ships",
    status: "done",
    priority: "medium",
    area: "Mobile",
    effort: 2,
    due: "Sep 30",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-201",
    title: "Sign in with a passkey in the app",
    status: "done",
    priority: "high",
    area: "Mobile",
    effort: 3,
    due: "Sep 22",
    owners: ["Anna Becker"],
  },
  {
    id: "EP-203",
    title: "Set up the staging environment",
    status: "done",
    priority: "medium",
    area: "Backend",
    effort: 2,
    due: "Sep 23",
    owners: ["Tom Fischer"],
  },
  {
    id: "EP-204",
    title: "Agree the returns policy with support",
    status: "done",
    priority: "medium",
    area: "Docs",
    effort: 1,
    due: "Sep 24",
    owners: ["Lea Schmitz"],
  },
  {
    id: "EP-209",
    title: "Connect the card payment provider",
    status: "done",
    priority: "high",
    area: "Payments",
    effort: 4,
    due: "Sep 25",
    owners: ["Jonas Weber", "Tom Fischer"],
  },
  {
    id: "EP-216",
    title: "Store each order with its receipts",
    status: "done",
    priority: "medium",
    area: "Data",
    effort: 2,
    due: "Sep 30",
    owners: ["Mia Wagner"],
  },
];

const statuses: { id: Status; label: string; icon: React.ReactNode }[] = [
  { id: "review", label: "In review", icon: <GitPullRequestIcon /> },
  { id: "progress", label: "In progress", icon: <CircleDotIcon /> },
  { id: "planned", label: "Planned", icon: <CircleDashedIcon /> },
  { id: "done", label: "Done", icon: <CircleCheckIcon className="text-success" /> },
];

const priorityIcon = {
  high: SignalHighIcon,
  medium: SignalMediumIcon,
  low: SignalLowIcon,
} as const;

function Priority({ task }: { task: Task }) {
  const Icon = priorityIcon[task.priority];
  return (
    <span
      role="img"
      aria-label={`${task.priority[0]!.toUpperCase()}${task.priority.slice(1)} priority`}
      className="inline-flex h-5.5 w-6 items-center align-top text-muted-foreground [&_svg]:size-3.5"
    >
      <Icon aria-hidden />
    </span>
  );
}

/**
 * When the titles stop fitting on one line, the area steps out first, then effort and the
 * ticket move inline after the title, then the owners step out. The due date always keeps its
 * column.
 */
function TaskTable({
  label,
  className,
  variant,
}: {
  label: string;
  className?: string;
  variant?: "card" | "plain";
}) {
  return (
    <Table fit variant={variant} aria-label={label} containerProps={{ className }}>
      <TableHeader>
        <TableRow>
          <TableHead>Task</TableHead>
          <TableHead priority={3} inline>
            Ticket
          </TableHead>
          <TableHead priority={2} inline align="end">
            Effort
          </TableHead>
          <TableHead priority={1}>Area</TableHead>
          <TableHead align="end">Due</TableHead>
          <TableHead priority={4} align="end">
            Owners
          </TableHead>
        </TableRow>
      </TableHeader>
      {statuses.map((status) => {
        const items = tasks.filter((t) => t.status === status.id);
        return (
          <TableGroup key={status.id}>
            <TableGroupHeader sticky icon={status.icon} count={items.length}>
              {status.label}
            </TableGroupHeader>
            {items.map((t) => (
              <TableRow key={t.id}>
                <TableCell>
                  <Priority task={t} />
                  {t.title}
                </TableCell>
                <TableCell className="font-mono text-12 text-muted-foreground tabular-nums">{t.id}</TableCell>
                <TableCell className="gap-1 font-mono text-12 text-muted-foreground tabular-nums">
                  <TimerIcon aria-hidden className="size-3" />
                  {t.effort} d
                </TableCell>
                <TableCell>
                  <Tag variant="muted">{t.area}</Tag>
                </TableCell>
                <TableCell className="font-mono text-12 tabular-nums">{t.due}</TableCell>
                <TableCell>
                  <AvatarGroup size="sm" max={2} className="*:outline-field-surface">
                    {t.owners.map((name) => (
                      <Avatar key={name} size="sm" name={name} />
                    ))}
                  </AvatarGroup>
                </TableCell>
              </TableRow>
            ))}
          </TableGroup>
        );
      })}
    </Table>
  );
}

export function Fit() {
  return <TaskTable label="Project tasks" className="h-[30rem]" />;
}
```

At 34rem everything that can has stepped out; only this final layout lets titles wrap.

```tsx
import { Avatar, AvatarGroup, Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";
import { CircleCheckIcon, CircleDashedIcon, CircleDotIcon, GitPullRequestIcon, SignalHighIcon, SignalLowIcon, SignalMediumIcon, TimerIcon } from "lucide-react";

// Status, Task, tasks, statuses, priorityIcon, Priority, TaskTable: as in the first example on this page that uses them.

/** In a 34rem column everything that can step out has: the final layout, where titles wrap. */
export function FitNarrow() {
  return (
    <div className="w-full max-w-[34rem]">
      <TaskTable label="Project tasks, narrow" className="h-96" />
    </div>
  );
}

/* ── Virtual ───────────────────────────────────────────────────────────────── */
```

### Virtual rows

For thousands of rows, `TableVirtualBody` in place of `TableBody` takes the rows and a function that renders one `TableRow`; only rows in view are in the page (all 10,000 scroll here). Dense, fit, groups and sticky headers still work.

```tsx
<Table aria-label="Photo library" containerProps={{ className: "max-h-[30rem]" }}>
  <TableHeader>{/* <TableRow><TableHead>…</TableHead></TableRow> */}</TableHeader>
  <TableVirtualBody
    rows={photos}
    getRowKey={(photo) => photo.id}
    renderRow={(photo) => (
      <TableRow>
        <TableCell>{photo.id}.jpg</TableCell>
        <TableCell>{photo.album}</TableCell>
      </TableRow>
    )}
  />
</Table>
```

```tsx
import { Table, TableCell, TableHead, TableHeader, TableRow, TableVirtualBody } from "@zonsh/ui";

// rows: as in the first example on this page that uses them.

const albums = [
  "Lisbon trip",
  "Garden",
  "Kitchen renovation",
  "Birthdays",
  "Receipts",
  "Hiking",
  "Screenshots",
];

/** 10,000 photos, the newest first: every 23 minutes over most of a year. */
const photos = Array.from({ length: 10000 }, (_, i) => ({
  id: `IMG_${String(20000 - i)}`,
  album: albums[(i * 7 + Math.floor(i / 13)) % albums.length]!,
  taken: new Date(Date.UTC(2026, 9, 1, 18) - i * 23 * 60_000).toISOString().slice(0, 16).replace("T", " "),
  /** Megabytes. */
  size: 0.4 + ((i * 7919) % 8600) / 1000,
}));

/**
 * 10,000 rows in a card 30rem tall: only the rows in view, and a few beyond, are rendered as it
 * scrolls.
 */
export function Virtual() {
  return (
    <Table aria-label="Photo library" containerProps={{ className: "max-h-[30rem]" }}>
      <TableHeader>
        <TableRow>
          <TableHead>File</TableHead>
          <TableHead>Album</TableHead>
          <TableHead numeric>Taken</TableHead>
          <TableHead numeric>Size</TableHead>
        </TableRow>
      </TableHeader>
      <TableVirtualBody
        rows={photos}
        getRowKey={(photo) => photo.id}
        renderRow={(photo) => (
          <TableRow>
            <TableCell className="font-mono text-13 text-foreground tabular-nums">{photo.id}.jpg</TableCell>
            <TableCell>{photo.album}</TableCell>
            <TableCell numeric>{photo.taken}</TableCell>
            <TableCell numeric>{photo.size.toFixed(1)} MB</TableCell>
          </TableRow>
        )}
      />
    </Table>
  );
}
```

## How fit works

- **Fit, not breakpoints.** Every title and cell is measured once on one line (clones in a hidden `nowrap` probe), and again when rows, content, columns or fonts change. On resize the table sums what each layout needs (widest title with its inline cells, every track, gaps, padding) and picks the one with the fewest columns stepped out that fits. A column steps out the moment it stops fitting and returns only with 8px to spare, so nothing flickers.
- **Priority.** Lowest `priority` steps out first (on a tie, the later column). `inline` columns move into the title in the same order and are drawn right after it at every width, so reading order matches what is seen. Without `priority`, `inline` or `minWidth` a column never steps out; `minWidth` (rem) is a floor below which it steps out anyway.
- **The title.** The first column or `titleColumn` (a checkbox column may precede it): never steps out, is each row's `rowheader`, and stays `nowrap` until the final layout.
- **Rows are grids.** The table is a CSS grid of the title and the columns that keep their own track (`width`, default `auto`); groups and rows are subgrids, so a column is as wide as its widest cell in every group.
- **The glide (FLIP).** Cells are measured before and after each layout change (mid-glide included) and animate `translate` from their old place over `--duration-glide` (240ms) on `var(--ease)`. The first three rows start 30ms apart, settling within 300ms. Leaving cells fade out in place, easing to 90% and drifting 8px toward their side; entering cells fade and grow in from 90% on `--ease-glide`. Only transform and opacity animate. Nothing glides in the first half second or before fonts have drawn.
- **Reduced motion.** The layout changes without animating.

## Virtual rows

- **When.** A plain table lays out every cell: 10,000 rows take seconds to appear and again on every resize. `TableVirtualBody` renders the rows in view and 8 beyond each edge (`overscan`), the rest as space. Use it from a few hundred rows; `DataTable` does it above 100.
- **What scrolls.** The nearest scrolling box (the card with a height, `containerProps={{ className: "max-h-96" }}`; a dialog's body; an app shell's main area), else the page.
- **Groups.** Pass `groups` in place of `rows`: `{ key, header, rows }` with `header` a `TableGroupHeader`, plus optional `open`, `defaultOpen`, `onOpenChange`, `collapsible`. A closed group keeps only its header; the header of the group in view is always rendered, so a `sticky` one stays put.
- **Column widths.** `sizeRows` render out of view with no height and keep each column as wide as theirs: by default the two rows with the longest value per field and the two longest overall. Pass your own when a cell shows more than its field (a name built from two). `fit` is measured on them.
- **Heights.** Rows are measured as drawn; undrawn ones are assumed as tall as most drawn ones.
- **A million rows.** Past about 15 million pixels (some 300,000 rows of 46px) the space shrinks to what browsers can draw: the scrollbar still covers every row, rows in view keep their height, and they scroll a little faster than the wheel. Past 50,000 rows `sizeRows` defaults to an even sample; pass your own for the exact widest.
- **Server rendering.** The first 40 rows render on the server; rows in view follow before first paint.
- **What it gives up.** Unrendered rows are not in the page: find-in-page misses them, print shows only the rows in view, and a surrounding form holds only rendered fields, so keep edits in state. Give large tables a search field and an export.

## Props

| Prop                               | Type                                                                                                               | Default      |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------ | ------------ |
| `Table.size`                       | `"sm" \| "default"` — `sm`: 30px rows, 30px header                                                                 | `"default"`  |
| `Table.variant`                    | `"card" \| "plain"` — `plain` drops the card                                                                       | `"card"`     |
| `Table.containerProps`             | props for the scrolling card wrapper                                                                               | —            |
| `Table.fit`                        | `boolean` — fit the columns to the container (above)                                                               | `false`      |
| `TableHead.align`                  | `"start" \| "end"` — `end` without mono: people, dates                                                             | by `numeric` |
| `TableHead.width`                  | CSS width; with `fit`, the column's grid track                                                                     | `auto`       |
| `TableHead.priority`               | `number` — with `fit`, lower steps out first                                                                       | never        |
| `TableHead.inline`                 | `boolean` — with `fit`, step out to after the title                                                                | `false`      |
| `TableHead.minWidth`               | `number` (rem) — with `fit`, step out below this width                                                             | —            |
| `TableHead.titleColumn`            | `boolean` — with `fit`, the column that names each row                                                             | first        |
| `TableHead.numeric`                | `boolean` — right-align                                                                                            | `false`      |
| `TableCell.align`                  | `"start" \| "end"` — `end` without mono; in a `fit` table the `TableHead`'s `align` sets the column                | by `numeric` |
| `TableCell.numeric`                | `boolean` — mono, tabular, right-aligned                                                                           | `false`      |
| `TableGroup.defaultOpen`           | `boolean`                                                                                                          | `true`       |
| `TableGroup.open` / `onOpenChange` | controlled                                                                                                         | —            |
| `TableGroup.collapsible`           | `boolean` — the header opens and closes the group                                                                  | `true`       |
| `TableGroupHeader.icon`            | `ReactNode` — a 16px lucide icon before the label                                                                  | —            |
| `TableGroupHeader.count`           | `ReactNode` — mono, after the label                                                                                | —            |
| `TableGroupHeader.summary`         | `ReactNode` — mono, at the row's end                                                                               | —            |
| `TableGroupHeader.colSpan`         | `number` — pass the column count                                                                                   | `100`        |
| `TableGroupHeader.sticky`          | `boolean` — stick to the top of the card's scroll area                                                             | `false`      |
| `TableVirtualBody.rows`            | `TRow[]` — the rows                                                                                                | —            |
| `TableVirtualBody.groups`          | `{ key, header, rows, open?, defaultOpen?, onOpenChange?, collapsible? }[]` — in place of `rows`                   | —            |
| `TableVirtualBody.renderRow`       | `(row, index) => ReactNode` — one `TableRow`                                                                       | —            |
| `TableVirtualBody.getRowKey`       | `(row, index) => Key` — a stable id                                                                                | index        |
| `TableVirtualBody.sizeRows`        | `TRow[]` — the rows that size the columns                                                                          | longest      |
| `TableVirtualBody.overscan`        | `number` — rows rendered beyond each edge of the view                                                              | `8`          |
| `TableVirtualBody.scrollResetKey`  | changes bring the first row back into view (a search)                                                              | —            |
| `TableVirtualBody.onRangeChange`   | `(from, to) => void` — the rows rendered, `[from, to)`; load them when they come from a server (not with `groups`) | —            |

Every part forwards its element's props. `TableGroup` is a `<tbody>` with `data-open` / `data-closed`; `TableGroupHeader` is a `<tr>` whose single `<th scope="rowgroup">` spans the row. Mark a selected row with `aria-selected` or `data-selected`. A checkbox selection column and sortable headers with your own table logic (TanStack Table v8, say) are under [Data Table › TanStack Table v8, or your own](data-table.md#tanstack-table-v8-or-your-own). Default rows are 46px, headers 38px.

With `fit` the parts are `div`s with table roles on a grid. The container carries `data-fit` and `data-tier` (columns still in their own column; 0 is final, with `data-final`); cells carry `data-column` (index) and `data-mode` (`column`, `inline`, `hidden`).

## Brand rules

- **Do** set numbers with `numeric` so columns align digit for digit.
- **Do** use `TableCaption` for a short description below the data.
- **Do** use `variant="plain"` inside a `Card`, `Dialog` or `Drawer`; a card in a card doubles the edge and shadow.
- **Don't** add zebra stripes, vertical rules or a second border.
- **Don't** pad the table at the call site; the cells carry the card's padding.
- **Do** show a status as a `Tag` in its colour (`success` done, `info` running, `warning` waiting, `destructive` failed, `muted` cancelled), and colour a signed figure by sign: `text-success` above zero, `text-destructive` below, ink at zero, the sign kept in the text.
- **Don't** colour whole rows or cells for decoration; colour stays on the status and the figure.
- **Don't** group sets of one, nest groups, or put actions in a group header.
- **Do**, with `fit`, keep to four or five columns: one or two `inline` facts (an id, an estimate), the rest step out. A short eyebrow or an icon header (with a visually hidden name) keeps a narrow column narrow.
- **Don't**, with `fit`, give a cell a different width in another state; the fit is measured from what is drawn.

## Accessibility

- A `TableHead` renders `<th scope="col">` in the `TableHeader` and `<th scope="row">` in a body or footer row. Give a row a `TableHead` when one cell names it.
- Name the table with a `TableCaption` or `aria-label`.
- With `fit` it is one table at every width: `role="table"` with `rowgroup`s, `row`s, `columnheader`s, a `rowheader` (the title) and `cell`s in stable DOM order. Stepped-out columns stay in the accessibility tree, visually hidden; inline cells are still cells. Name it with `aria-label`.
- A group header is a `<th scope="rowgroup">`, the header of the rows under it. Its trigger is a button with `aria-expanded`; a closed group's rows leave the accessibility tree. A row scrolled into view on focus stops below a sticky header, never under it.
- With `TableVirtualBody` the table carries `aria-rowcount` and each rendered row `aria-rowindex`, so the real size and position are announced. Tab scrolls on with the focus, rendering the next rows; the last focused row stays rendered when you scroll away, so focus is never lost. Sizer rows and spacers are hidden and inert.

### Keyboard

| Key           | What it does                                                     |
| ------------- | ---------------------------------------------------------------- |
| Tab           | Moves through the links, buttons and group triggers in the table |
| Enter / Space | Opens or closes the focused row group                            |
| ↑ / ↓ / ← / → | Scrolls the table while it has the focus, when it scrolls        |

A table that scrolls takes the focus itself, before its content, so it can be scrolled from the keyboard. Rows don't take the focus; sorting and selection are `DataTable`'s.

---

- Import: `import { Table, TableHeader, TableBody, TableFooter, TableRow, TableHead, TableCell, TableCaption } from "@zonsh/ui"`
- Source: `packages/ui/src/components/table.tsx`
