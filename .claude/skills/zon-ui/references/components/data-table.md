# Data Table

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

type DeployStatus = "Succeeded" | "Building" | "Queued" | "Failed" | "Cancelled";

/**
 * Each status in its status colour: done, running, waiting and failed. Cancelled is neither good
 * nor bad — someone stopped it — so it stays monochrome.
 */
const statusTag = {
  Succeeded: { tone: "success" },
  Building: { tone: "info" },
  Queued: { tone: "warning" },
  Failed: { tone: "destructive" },
  Cancelled: { variant: "muted" },
} as const satisfies Record<DeployStatus, Pick<React.ComponentProps<typeof Tag>, "tone" | "variant">>;

interface Deploy {
  id: string;
  project: string;
  status: DeployStatus;
  /** Seconds. */
  duration: number;
  /** ISO timestamp. */
  started: string;
}

const projects = ["Docs site", "Storefront", "Mobile API", "Image resizer", "Status page", "Blog"];

const statuses: DeployStatus[] = [
  "Succeeded",
  "Succeeded",
  "Succeeded",
  "Building",
  "Succeeded",
  "Failed",
  "Queued",
  "Cancelled",
];

const deploys: Deploy[] = Array.from({ length: 48 }, (_, i) => {
  const day = 5 - Math.floor(i / 10);
  const hour = 23 - ((i * 5) % 24);
  const minute = (i * 17) % 60;
  return {
    id: `DEP-${String(1048 - i).padStart(4, "0")}`,
    project: projects[(i * 7) % projects.length]!,
    status: statuses[i % statuses.length]!,
    duration: 4 + ((i * 37) % 290),
    started: `2026-10-0${Math.max(day, 1)}T${String(hour).padStart(2, "0")}:${String(minute).padStart(2, "0")}:00`,
  };
});

function formatDuration(seconds: number) {
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  if (h) return `${h}h ${String(m).padStart(2, "0")}m`;
  return m ? `${m}m ${String(s).padStart(2, "0")}s` : `${s}s`;
}

function formatStarted(iso: string) {
  return iso.slice(0, 16).replace("T", " ");
}

const column = createDataTableColumnHelper<Deploy>();

const columns = column.columns([
  column.accessor("project", {
    header: "Project",
    cell: (info) => <span className="whitespace-nowrap text-foreground">{info.getValue()}</span>,
  }),
  column.accessor("status", {
    header: "Status",
    cell: (info) => {
      const status = info.getValue();
      return (
        <Tag dot {...statusTag[status]}>
          {status}
        </Tag>
      );
    },
  }),
  column.accessor("duration", {
    header: "Duration",
    meta: { numeric: true },
    enableGlobalFilter: false,
    cell: (info) => formatDuration(info.getValue()),
  }),
  column.accessor("started", {
    header: "Started",
    meta: { numeric: true },
    cell: (info) => formatStarted(info.getValue()),
  }),
  column.accessor("id", {
    header: "Deploy ID",
    meta: { numeric: true },
  }),
  column.display({
    id: "actions",
    meta: { label: "Actions", className: "w-0" },
    enableHiding: false,
    header: () => <span className="sr-only">Actions</span>,
    cell: ({ row }) => (
      <Menu>
        <MenuTrigger
          render={<Button variant="ghost" size="icon-sm" aria-label={`Actions for ${row.original.id}`} />}
        >
          <EllipsisIcon />
        </MenuTrigger>
        <MenuContent align="end">
          <MenuItem>
            <FileTextIcon />
            View log
          </MenuItem>
          <MenuItem>
            <RotateCwIcon />
            Redeploy
          </MenuItem>
          <MenuSeparator />
          <MenuItem>
            <Undo2Icon className="rtl:-scale-x-100" />
            Roll back to this deploy
          </MenuItem>
        </MenuContent>
      </Menu>
    ),
  }),
]);

export function Default() {
  return (
    <DataTable
      columns={columns}
      data={deploys}
      getRowId={(deploy) => deploy.id}
      initialSorting={[{ id: "started", desc: true }]}
      initialColumnVisibility={{ id: false }}
      searchPlaceholder="Search deploys…"
      label="Deploys"
    />
  );
}
```

A `Table` card with a data grid's controls: sortable mono headers, a search field, a "Columns" menu, a `Checkbox` column (Shift-click for a range) and a compact pager with a mono "1–10 of 48" count. It runs on TanStack Table v9; you write only the column definitions.

## Usage

Import from `@zonsh/ui/data-table` and add `@tanstack/react-table`, an optional dependency.

```bash
pnpm add @tanstack/react-table
```

```tsx
import { Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";

type Deploy = { id: string; project: string; status: string; duration: number };

const column = createDataTableColumnHelper<Deploy>();

const columns = column.columns([
  column.accessor("project", { header: "Project" }),
  column.accessor("status", { header: "Status", cell: (info) => <Tag dot>{info.getValue()}</Tag> }),
  column.accessor("duration", { header: "Duration", meta: { numeric: true } }),
]);

<DataTable columns={columns} data={deploys} getRowId={(deploy) => deploy.id} label="Deploys" />;
```

The props you'll reach for: `columns`, `data`, `label` (and `getRowId` for a stable selection). Define `columns` at module scope (or in `useMemo`) and keep `data` stable; a new array each render recomputes every model.

## When to use

- Lists people search, sort, select and act on: deploys, orders, files, members.
- `size="sm"` on admin and dashboard screens — rows and every control drop to 30px together.
- Under ~10 rows with nothing to sort or search, a plain `Table`.
- `groupBy` when people work through rows one set at a time — failed deploys first, then queued.
- Thousands of rows need nothing extra (see Large).
- For the same data over time, pair it with a `Chart`.

## Examples

### Plain

`variant="plain"` keeps every feature and drops the card, for a grid that is part of the page. Rules run edge to edge; toolbar and pager line up with the cell text.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, deploys, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

export function Plain() {
  return (
    <DataTable
      variant="plain"
      columns={columns}
      data={deploys}
      getRowId={(deploy) => deploy.id}
      initialSorting={[{ id: "started", desc: true }]}
      initialColumnVisibility={{ id: false }}
      searchPlaceholder="Search deploys…"
      label="Deploys without the card"
    />
  );
}
```

### Dense

`size="sm"`: 30px rows and controls. `searchKey` searches one column; `toolbar` adds a secondary action. Short of room, "Columns" and any toolbar button marked `collapsible` fold to their icons, the last first; the label stays the accessible name.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { DownloadIcon, EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, deploys, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

export function Dense() {
  return (
    <DataTable
      size="sm"
      columns={columns}
      data={deploys}
      getRowId={(deploy) => deploy.id}
      searchKey="project"
      searchPlaceholder="Filter projects…"
      pageSize={20}
      label="Deploys, dense"
      toolbar={
        <Button variant="secondary" size="sm" collapsible>
          <DownloadIcon />
          Export
        </Button>
      }
    />
  );
}
```

### Selection

`onRowSelectionChange` adds the checkbox column and receives the selected rows. The header checkbox selects the page; selection survives paging.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, deploys, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

export function Selection() {
  const [selected, setSelected] = React.useState<Deploy[]>([]);
  return (
    <div className="flex w-full min-w-0 flex-col gap-3">
      <DataTable
        columns={columns}
        data={deploys}
        getRowId={(deploy) => deploy.id}
        onRowSelectionChange={setSelected}
        columnToggle={false}
        label="Select deploys"
      />
      <p className="m-0 font-mono text-xs text-muted-foreground">
        {selected.length ? `Selected: ${selected.map((deploy) => deploy.id).join(", ")}` : "Nothing selected"}
      </p>
    </div>
  );
}
```

### Grouped

`groupBy` renders each group as a `TableGroup`: a collapsible header with the column's own cell for the value (here the status `Tag`), a mono row count and an optional `groupSummary`. Sorting and search apply inside groups. The grouping column starts hidden (the Columns menu shows it). Grouped tables show every row, so the pager becomes a count. `stickyGroupHeaders` with a height on `containerProps` keeps the current group's header in view.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, deploys, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

export function Grouped() {
  return (
    <DataTable
      columns={columns}
      data={deploys}
      getRowId={(deploy) => deploy.id}
      groupBy="status"
      groupSummary={({ rows }) =>
        `${formatDuration(rows.reduce((sum, deploy) => sum + deploy.duration, 0))} total`
      }
      stickyGroupHeaders
      containerProps={{ className: "max-h-[40rem]" }}
      initialSorting={[{ id: "started", desc: true }]}
      searchPlaceholder="Search deploys…"
      label="Deploys by status"
    />
  );
}
```

### Fit to the container

`fit` is the `Table` fit mode. With `meta.priority`, `meta.inline`, `meta.minWidth` and `meta.width`, columns step out, or move inline after the title, as the container narrows. The title is the first data column, or the one with `meta.title`. See [Table](./table.md) for how the fit is worked out.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, deploys, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

/**
 * The same deploys fitted to the container: as it narrows, the duration steps out first, then
 * the deploy ID moves inline after the project, then the start time steps out. Status always
 * stays.
 */
const fitColumns = column.columns([
  column.accessor("project", { header: "Project" }),
  column.accessor("id", {
    header: "Deploy ID",
    meta: { numeric: true, priority: 2, inline: true },
    cell: (info) => <span className="text-12 text-muted-foreground">{info.getValue()}</span>,
  }),
  column.accessor("status", {
    header: "Status",
    cell: (info) => {
      const status = info.getValue();
      return (
        <Tag dot {...statusTag[status]}>
          {status}
        </Tag>
      );
    },
  }),
  column.accessor("duration", {
    header: "Duration",
    meta: { numeric: true, priority: 1 },
    enableGlobalFilter: false,
    cell: (info) => formatDuration(info.getValue()),
  }),
  column.accessor("started", {
    header: "Started",
    meta: { numeric: true, priority: 3 },
    cell: (info) => formatStarted(info.getValue()),
  }),
]);

export function Fit() {
  return (
    <DataTable
      fit
      columns={fitColumns}
      data={deploys}
      getRowId={(deploy) => deploy.id}
      onRowSelectionChange={() => {}}
      initialSorting={[{ id: "started", desc: true }]}
      searchPlaceholder="Search deploys…"
      label="Deploys, fitted to the container"
    />
  );
}
```

### Large

2,000 deploys, grouped. Only the rows in view render — on by itself when more than 100 rows could show at once; `virtualized` overrides it. Selection, sorting and search still cover every row ("Select all rows" selects all 2,000). Rows scroll with the card when it has a height, or with the page. See [Table](./table.md) for the virtual body.

From 20,000 rows, search waits a quarter second for typing to pause. From 50,000 rows (not grouped), the table sorts, searches and pages itself and TanStack builds only the rows drawn: a million rows appear and sort in about a second each, in a sixth of the memory. A grouped table that size still uses TanStack's grouped rows: seconds, and a gigabyte at a million.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

/** 2,000 deploys, one every 17 minutes going back from 5 October, for the Large demo. */
const manyDeploys: Deploy[] = Array.from({ length: 2000 }, (_, i) => ({
  id: `DEP-${String(9000 - i).padStart(4, "0")}`,
  project: projects[(i * 7 + Math.floor(i / 11)) % projects.length]!,
  status: statuses[(i * 3 + Math.floor(i / 7)) % statuses.length]!,
  duration: 4 + ((i * 37) % 290),
  started: new Date(Date.UTC(2026, 9, 5, 23, 40) - i * 17 * 60_000).toISOString().slice(0, 19),
}));

export function Large() {
  return (
    <DataTable
      columns={columns}
      data={manyDeploys}
      getRowId={(deploy) => deploy.id}
      groupBy="status"
      onRowSelectionChange={() => {}}
      stickyGroupHeaders
      containerProps={{ className: "max-h-[40rem]" }}
      initialSorting={[{ id: "started", desc: true }]}
      searchPlaceholder="Search deploys…"
      label="Deploys of the last month"
    />
  );
}
```

### From a server

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper, type DataTableQuery } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

/*
 * A stand-in for an API: 5,000 deploys, sorted and searched "on the server", answering after
 * 300ms. Yours would be a fetch: `fetch(`/api/deploys?${params}`, { signal })`.
 */
const serverDeploys: Deploy[] = Array.from({ length: 5000 }, (_, i) => ({
  id: `DEP-${String(15000 - i).padStart(5, "0")}`,
  project: projects[(i * 7 + Math.floor(i / 13)) % projects.length]!,
  status: statuses[(i * 5 + Math.floor(i / 3)) % statuses.length]!,
  duration: 4 + ((i * 53) % 290),
  started: new Date(Date.UTC(2026, 9, 5, 23, 40) - i * 9 * 60_000).toISOString().slice(0, 19),
}));

async function fetchDeploys({ start, end, sorting, search, signal }: DataTableQuery) {
  await new Promise((resolve, reject) => {
    const timer = setTimeout(resolve, 300);
    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(signal.reason);
    });
  });
  const q = search.toLowerCase();
  const rows = q
    ? serverDeploys.filter((d) => `${d.id} ${d.project} ${d.status}`.toLowerCase().includes(q))
    : [...serverDeploys];
  for (const { id, desc } of [...sorting].reverse()) {
    const key = id as keyof Deploy;
    rows.sort((a, b) => (a[key] < b[key] ? -1 : a[key] > b[key] ? 1 : 0) * (desc ? -1 : 1));
  }
  return { rows: rows.slice(start, end), total: rows.length };
}

export function Server() {
  return (
    <DataTable
      columns={columns}
      fetchRows={fetchDeploys}
      getRowId={(deploy) => deploy.id}
      onRowSelectionChange={() => {}}
      pageSize={10_000}
      pageSizeOptions={[]}
      containerProps={{ className: "max-h-[30rem]" }}
      initialSorting={[{ id: "started", desc: true }]}
      searchPlaceholder="Search deploys…"
      label="Deploys from the server"
    />
  );
}
```

Pass `fetchRows` in place of `data`. The table asks for the rows it is about to show — a page, or runs of 100 as a virtual table scrolls — with the sorting and search, and you return them with the total. Loading rows show as placeholders; a new sort or search aborts the last request (`signal`). Use `getRowId` so a selection survives a new sort. There is no "Select all" with `fetchRows`.

```tsx
<DataTable
  columns={columns}
  getRowId={(deploy) => deploy.id}
  fetchRows={async ({ start, end, sorting, search, signal }) => {
    const params = new URLSearchParams({ start: `${start}`, end: `${end}`, search, sort: JSON.stringify(sorting) });
    const response = await fetch(`/api/deploys?${params}`, { signal });
    return response.json(); // { rows, total }
  }}
/>
```

### Server error

When `fetchRows` rejects, the table shows `labels.loadError` and a "Try again" (`labels.retry`) — in the body if nothing has loaded, in the footer (keeping the rows) otherwise — announced politely. Say what to do in `loadError`: "Check your connection."

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper, type DataTableQuery } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, projects, statuses, formatDuration, formatStarted, column, columns, serverDeploys, fetchDeploys: as in the first example on this page that uses them.

/** Waits as a request would, and stops when the table aborts it. */
function latency(ms: number, signal: AbortSignal) {
  return new Promise<void>((resolve, reject) => {
    const timer = setTimeout(resolve, ms);
    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(signal.reason);
    });
  });
}

/**
 * The first request fails, as one does when the network drops: the table says it couldn't load
 * the rows and offers to try again, and the second attempt goes through.
 */
export function ServerError() {
  const failed = React.useRef(false);
  const fetchRows = React.useCallback(async (query: DataTableQuery) => {
    await latency(300, query.signal);
    if (!failed.current) {
      failed.current = true;
      throw new Error("The server did not answer.");
    }
    return fetchDeploys(query);
  }, []);
  return (
    <DataTable
      columns={columns}
      fetchRows={fetchRows}
      getRowId={(deploy) => deploy.id}
      pageSize={10}
      initialSorting={[{ id: "started", desc: true }]}
      searchPlaceholder="Search deploys…"
      labels={{ loadError: "Couldn't load the deploys. Check your connection." }}
      label="Deploys from the server, after an error"
    />
  );
}
```

### Empty

One full-width row says nothing matches. Write an explanation, not "No data".

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { EllipsisIcon, FileTextIcon, RotateCwIcon, Undo2Icon } from "lucide-react";
import * as React from "react";

// DeployStatus, statusTag, Deploy, formatDuration, formatStarted, column, columns: as in the first example on this page that uses them.

const noDeploys: Deploy[] = [];

export function Empty() {
  return (
    <DataTable
      columns={columns}
      data={noDeploys}
      emptyMessage="No deploys yet. Deploys appear here once you push to a connected branch."
      label="Deploys (empty)"
    />
  );
}
```

### TanStack Table v8, or your own

`DataTable` needs `@tanstack/react-table` **^9** and doesn't run on v8. An app on v8 — as most shadcn data tables are — keeps its own logic and renders with the `Table` parts, which work with any library or none. What `DataTable` draws:

- **Selection:** a `Checkbox` column, the header one `indeterminate` while some rows are selected, and `data-selected` on the selected `TableRow` (or `aria-selected` in a `role="grid"` table). The row takes the selected fill.
- **Sorting:** `aria-sort` on the `TableHead`, and a small button inside it in the eyebrow's mono type, with an arrow for the direction.

```tsx
import { Checkbox, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@zonsh/ui";
import { flexRender, getCoreRowModel, getSortedRowModel, useReactTable, type ColumnDef, type SortingState } from "@tanstack/react-table"; // v8
import { ArrowDownIcon, ArrowUpIcon, ChevronsUpDownIcon } from "lucide-react";

type Task = { id: string; title: string; status: string };

const columns: ColumnDef<Task>[] = [
  {
    id: "select",
    header: ({ table }) => (
      <Checkbox
        aria-label="Select all"
        checked={table.getIsAllPageRowsSelected()}
        indeterminate={table.getIsSomePageRowsSelected()}
        onCheckedChange={(on) => table.toggleAllPageRowsSelected(on)}
      />
    ),
    cell: ({ row }) => (
      <Checkbox aria-label={`Select ${row.original.title}`} checked={row.getIsSelected()} onCheckedChange={(on) => row.toggleSelected(on)} />
    ),
    enableSorting: false,
  },
  { accessorKey: "title", header: "Title" },
  { accessorKey: "status", header: "Status" },
];

function SortButton({ label, sorted, onClick }: { label: React.ReactNode; sorted: false | "asc" | "desc"; onClick: (e: unknown) => void }) {
  const Icon = sorted === "asc" ? ArrowUpIcon : sorted === "desc" ? ArrowDownIcon : ChevronsUpDownIcon;
  return (
    <button
      type="button"
      onClick={onClick}
      className="-ms-2 inline-flex min-h-(--control-h-sm) cursor-pointer items-center gap-1.5 rounded-item material-row px-2 font-mono text-[12px] tracking-[0.18em] uppercase focus-ring"
    >
      <span className={sorted ? "text-foreground" : "text-muted-foreground"}>{label}</span>
      <Icon aria-hidden className={sorted ? "size-3.5" : "size-3.5 opacity-60"} />
    </button>
  );
}

export function Tasks({ data }: { data: Task[] }) {
  const [sorting, setSorting] = React.useState<SortingState>([]);
  const [rowSelection, setRowSelection] = React.useState({});
  const table = useReactTable({
    data,
    columns,
    state: { sorting, rowSelection },
    getRowId: (task) => task.id,
    onSortingChange: setSorting,
    onRowSelectionChange: setRowSelection,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
  });

  return (
    <Table aria-label="Tasks">
      <TableHeader>
        {table.getHeaderGroups().map((group) => (
          <TableRow key={group.id}>
            {group.headers.map((header) => {
              const sorted = header.column.getIsSorted();
              const label = flexRender(header.column.columnDef.header, header.getContext());
              return (
                <TableHead
                  key={header.id}
                  aria-sort={sorted === "asc" ? "ascending" : sorted === "desc" ? "descending" : undefined}
                  className={header.column.id === "select" ? "w-12" : undefined}
                >
                  {header.column.getCanSort() ? (
                    <SortButton label={label} sorted={sorted} onClick={header.column.getToggleSortingHandler()!} />
                  ) : (
                    label
                  )}
                </TableHead>
              );
            })}
          </TableRow>
        ))}
      </TableHeader>
      <TableBody>
        {table.getRowModel().rows.map((row) => (
          <TableRow key={row.id} data-selected={row.getIsSelected() || undefined}>
            {row.getVisibleCells().map((cell) => (
              <TableCell key={cell.id}>{flexRender(cell.column.columnDef.cell, cell.getContext())}</TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
```

For a pager, use `Pagination`; for search, an `InputGroup` with a search icon; for the columns menu, a `Menu` of `MenuCheckboxItem`s.

## Columns

Build columns with `createDataTableColumnHelper<Row>()`:

- `column.accessor("key", { header, cell, meta })` — a data column, sortable and searchable by default.
- `column.display({ id, header, cell })` — a column with no value, such as row actions (a `Menu` on a `ghost` `icon-sm` button). Never sorts.
- `column.columns([...])` — wraps the array so each column keeps its value type.

`cell` receives `{ row, getValue }`; `row.original` is your object. Per column, set `enableSorting: false`, `enableHiding: false` or `enableGlobalFilter: false`. `meta` takes:

| Key         | Type               | Purpose                                                                                                         |
| ----------- | ------------------ | --------------------------------------------------------------------------------------------------------------- |
| `numeric`   | `boolean`          | mono, tabular, right-aligned header and cells                                                                   |
| `label`     | `string`           | the name in the "Columns" menu when `header` is not a string                                                    |
| `className` | `string`           | extra classes on the column's cells (`w-0` for an actions column; not with `fit`, whose tracks size themselves) |
| `align`     | `"start" \| "end"` | `end` right-aligns without mono: people, dates                                                                  |
| `priority`  | `number`           | with `fit`: lower steps out first; without one, never                                                           |
| `inline`    | `boolean`          | with `fit`: step out to after the title instead of hiding                                                       |
| `minWidth`  | `number`           | with `fit`: step out below this container width (rem)                                                           |
| `width`     | `string`           | the column's width; with `fit`, its grid track                                                                  |
| `title`     | `boolean`          | with `fit`: the column that names each row                                                                      |

`getGroupingValue` on a column groups by something other than its value (a month from a date). `DataTableColumnDef<Row>`, `DataTableRow<Row>` and `DataTableCellContext<Row, Value>` are exported for columns written without the helper. `dataTableFeatures` is the TanStack feature set the table registers.

## Props

| Prop                      | Type                                                                                                                                            | Default                     |
| ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| `columns`                 | column definitions                                                                                                                              | —                           |
| `data`                    | `TData[]`                                                                                                                                       | —                           |
| `fetchRows`               | `({ start, end, sorting, search, searchKey, signal }) => Promise<{ rows, total }>` — rows from a server, in place of `data`; not with `groupBy` | —                           |
| `getRowId`                | `(row, index) => string`                                                                                                                        | the index                   |
| `searchKey`               | column id to search                                                                                                                             | every column                |
| `searchPlaceholder`       | `string`                                                                                                                                        | `"Search…"`                 |
| `searchable`              | `boolean`                                                                                                                                       | `true`                      |
| `pageSize`                | `number`                                                                                                                                        | `10`                        |
| `pageSizeOptions`         | `number[]` — `[]` hides the select                                                                                                              | `[10, 20, 50]`              |
| `selectable`              | `boolean`                                                                                                                                       | with `onRowSelectionChange` |
| `onRowSelectionChange`    | `(rows: TData[]) => void`                                                                                                                       | —                           |
| `columnToggle`            | `boolean`                                                                                                                                       | `true`                      |
| `size`                    | `"sm" \| "default"` — `sm`: 30px rows and controls                                                                                              | `"default"`                 |
| `variant`                 | `"card" \| "plain"` — `plain` drops the card                                                                                                    | `"card"`                    |
| `fit`                     | `boolean` — fit the columns to the container                                                                                                    | `false`                     |
| `initialSorting`          | `[{ id, desc }]`                                                                                                                                | `[]`                        |
| `locale`                  | `string` — the order text sorts in                                                                                                              | the Unicode collation order |
| `initialColumnVisibility` | `{ [id]: false }`                                                                                                                               | `{}`                        |
| `emptyMessage`            | `ReactNode`                                                                                                                                     | `"No results."`             |
| `labels`                  | `Partial<DataTableMessages>`                                                                                                                    | English                     |
| `toolbar`                 | `ReactNode` — extra toolbar controls                                                                                                            | —                           |
| `caption`                 | `ReactNode` — visible description                                                                                                               | —                           |
| `label`                   | `string` — accessible name                                                                                                                      | —                           |
| `groupBy`                 | column id to group by                                                                                                                           | —                           |
| `groupSummary`            | `({ value, rows }) => ReactNode`                                                                                                                | —                           |
| `stickyGroupHeaders`      | `boolean`                                                                                                                                       | `false`                     |
| `containerProps`          | props for the table's scrolling card                                                                                                            | —                           |
| `virtualized`             | `boolean` — render only the rows in view                                                                                                        | above 100 rows              |

Other props go to the wrapping `div`. Sorting cycles ascending → descending → off; Shift-click sorts by several columns. Text sorts in Unicode collation order, the same everywhere: accents with their base letter, lower case before upper, numbers in text by value ("item2" before "item10"); `locale="sv"` uses Swedish order instead. Dates sort by time, numbers by value, and empty cells (`null`, `undefined`, `NaN`, `""`) as one block below every value. A column's `sortFn` replaces all of that.

A virtual table can't be searched with find-in-page or printed beyond the rows in view; its own search finds every row.

`labels` (`Partial<DataTableMessages>`) renames the table's words: `search`, `columns`, `showColumns`, `selectAll`, `selectPage`, `selectRow`, `empty`, `loadError`, `retry`, `rowsPerPage`, `previous`, `next`, and the counts `selected(count, total)`, `groupCount(rows, groups)` and `range(first, last, total)`. A `LocaleProvider` sets them for every table (`messages.dataTable`), and its `locale` is the default sorting `locale`.

## Brand rules

- **Do** mark numbers, durations, dates and IDs `numeric` so they align digit for digit.
- **Do** show status with a `Tag` in its status colour: `success` done, `info` running, `warning` waiting, `destructive` failed. A state neither good nor bad (cancelled, skipped) stays monochrome, as `muted`.
- **Do** colour a signed figure by its sign: `text-success` above zero, `text-destructive` below, the ink at zero. Keep the sign in the text, so colour only repeats it.
- **Do** put row actions in a `Menu` behind a `ghost` icon button at the end of the row.
- **Do** use `variant="plain"` inside a `Card` or any other card surface, such as a `Dialog` or `Drawer`. A card table in a card doubles the edge and the shadow.
- **Don't** add a primary button to the toolbar unless it is the view's one primary action.
- **Don't** mix heights: with `size="sm"`, every control around the table is 30px too.
- **Don't** colour whole rows, add zebra stripes or vertical rules; colour stays on the status and the figure.

## Accessibility

- Name the table with `label` (or a visible `caption`).
- Sortable headers are real buttons; the header cell carries `aria-sort` while sorted.
- The search field has a visually hidden label taken from its placeholder.
- Row checkboxes are labelled "Select row", the header checkbox "Select all rows on this page"; give action buttons a label that names the row.
- Selection and page counts are announced politely as they change.
- Group headers are `<th scope="rowgroup">` cells with a real button (`aria-expanded`); while grouped, the header checkbox selects every row.
- A virtual table carries `aria-rowcount` and each rendered row its `aria-rowindex`, so screen readers announce the real row count and position; Tab moves on through the rows, rendering them as focus scrolls them into view.

### Keyboard

| Key                       | What it does                                                                                                     |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Tab                       | Moves through the search field, Columns, the sortable headers, the checkboxes, the cells' controls and the pager |
| Enter / Space             | Sorts by the focused header; pressed again, sorts the other way, then clears the sort                            |
| Enter / Space             | Opens or closes the focused row group; on the previous or next page button, turns the page                       |
| Space                     | Ticks or clears the focused checkbox: one row, or on the header, every row on the page                           |
| Shift+Enter / Shift+Space | Adds the focused header to the sort, after the columns already sorted, as Shift-click does                       |
| Shift+Space               | Ticks or clears the rows from the last checkbox ticked to the focused one, as Shift-click does                   |

Columns opens a `Menu`, with its keys. The checkboxes take Space only, as checkboxes do.

---

- Import: `import { DataTable, createDataTableColumnHelper, dataTableFeatures } from "@zonsh/ui/data-table"`
- Source: `packages/ui/src/components/data-table.tsx`
