# Filter Bar

```tsx
import { FilterBar, type FilterField } from "@zonsh/ui/filter-bar";
import { CalendarIcon, CircleDotIcon, EuroIcon, UserIcon } from "lucide-react";

/** A status dot in the option list: the colour with the label beside it. */
const dot = (tone: string) => <span aria-hidden className={`size-1.5 rounded-full ${tone}`} />;

const orderFields: FilterField[] = [
  {
    id: "status",
    label: "Status",
    kind: "select",
    icon: <CircleDotIcon />,
    options: [
      { value: "unpaid", label: "Unpaid", icon: dot("bg-warning") },
      { value: "paid", label: "Paid", icon: dot("bg-info") },
      { value: "shipped", label: "Shipped", icon: dot("bg-success") },
      { value: "refunded", label: "Refunded", icon: dot("bg-muted-foreground") },
    ],
  },
  { id: "customer", label: "Customer", kind: "text", icon: <UserIcon />, placeholder: "Name or email" },
  {
    id: "total",
    label: "Total",
    kind: "number",
    icon: <EuroIcon />,
    min: 0,
    step: 5,
    format: { style: "currency", currency: "EUR", maximumFractionDigits: 0 },
  },
  { id: "placed", label: "Placed", kind: "date", icon: <CalendarIcon /> },
];

export function Basic() {
  return (
    <FilterBar
      fields={orderFields}
      locale="en-GB"
      defaultValue={[
        { field: "status", operator: "is", value: ["paid", "shipped"] },
        { field: "total", operator: "gte", value: 50 },
      ]}
    />
  );
}

/* Driving a Table: the rows are filtered on the client with matchesFilters. */
```

The filters on a list or table, above it. Each is a raised chip that reads as a sentence — "Status is Paid, Shipped", "Total ≥ €50" — with a × to remove it. A chip opens a popover to edit the condition (a small `Select`) and the value (a checked list, text, a `NumberField` or a range `Calendar`). The ghost "Filter" button opens a `Menu` of fields; picking one adds its chip and opens it. "Clear all" appears when there is something to clear.

## Usage

```tsx
import { FilterBar, matchesFilters, type Filter, type FilterField } from "@zonsh/ui/filter-bar";

// Your rows: any object type, here an order.
type Order = { status: string; customer: string; total: number; placed: Date };
declare const orders: Order[];

const fields: FilterField<Order>[] = [
  {
    id: "status",
    label: "Status",
    kind: "select",
    options: [
      { value: "paid", label: "Paid" },
      { value: "shipped", label: "Shipped" },
    ],
  },
  { id: "customer", label: "Customer", kind: "text" },
  { id: "total", label: "Total", kind: "number", format: { style: "currency", currency: "EUR" } },
  { id: "placed", label: "Placed", kind: "date" },
];

const [filters, setFilters] = React.useState<Filter[]>([]);
const rows = orders.filter((order) => matchesFilters(order, filters, fields));

<FilterBar fields={fields} value={filters} onValueChange={setFilters} />;
```

The props you'll reach for: `fields`, `value` / `onValueChange`, `size`.

## When to use

- Lists and tables people narrow by several properties: orders, products, issues, deploys.
- With a `Table` or a list, filter the rows with `matchesFilters`; with a `DataTable`, filter its `data` the same way (it keeps its own search, sorting and pager).
- With server data, send `value` — a plain array of `{ field, operator, value }` — as the query, and keep it in the URL.
- A few fixed choices ("All / Open / Closed") are a `ToggleGroup` or `Tabs`; a single search is an `Input`.

## Examples

### With a table

One state for the bar and a `Table`, with a mono count beside the bar and a line for when nothing matches.

```tsx
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tag } from "@zonsh/ui";
import { FilterBar, matchesFilters, type Filter, type FilterField } from "@zonsh/ui/filter-bar";
import { EuroIcon, FolderIcon, PackageIcon, TextIcon } from "lucide-react";
import * as React from "react";

interface Product {
  name: string;
  category: string;
  stock: number;
  price: number;
  /** ISO date of the last restock. */
  restocked: string;
}

const products: Product[] = [
  { name: "Stoneware mug, oat", category: "Kitchen", stock: 42, price: 18, restocked: "2026-09-24" },
  { name: "Linen tea towel", category: "Kitchen", stock: 0, price: 12, restocked: "2026-08-30" },
  { name: "Beeswax candle, tall", category: "Home", stock: 7, price: 22, restocked: "2026-09-12" },
  { name: "Walnut serving board", category: "Kitchen", stock: 3, price: 64, restocked: "2026-09-02" },
  { name: "Wool throw, moss", category: "Home", stock: 11, price: 120, restocked: "2026-09-28" },
  { name: "Notebook, dot grid", category: "Stationery", stock: 85, price: 9, restocked: "2026-09-18" },
  { name: "Brass desk lamp", category: "Home", stock: 2, price: 145, restocked: "2026-07-21" },
  { name: "Fountain pen, black", category: "Stationery", stock: 14, price: 38, restocked: "2026-09-26" },
];

const productFields: FilterField<Product>[] = [
  { id: "name", label: "Product", kind: "text", icon: <TextIcon /> },
  {
    id: "category",
    label: "Category",
    kind: "select",
    icon: <FolderIcon />,
    options: ["Kitchen", "Home", "Stationery"].map((c) => ({ value: c, label: c })),
  },
  { id: "stock", label: "Stock", kind: "number", icon: <PackageIcon />, min: 0 },
  {
    id: "price",
    label: "Price",
    kind: "number",
    icon: <EuroIcon />,
    min: 0,
    format: { style: "currency", currency: "EUR", maximumFractionDigits: 0 },
  },
];

const euro = new Intl.NumberFormat("en-GB", { style: "currency", currency: "EUR", maximumFractionDigits: 0 });

export function WithTable() {
  const [filters, setFilters] = React.useState<Filter[]>([
    { field: "category", operator: "is", value: ["Kitchen", "Home"] },
    { field: "stock", operator: "lte", value: 10 },
  ]);
  const rows = products.filter((p) => matchesFilters(p, filters, productFields));
  return (
    <div className="flex w-full flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <FilterBar fields={productFields} value={filters} onValueChange={setFilters} locale="en-GB" />
        <span className="font-mono text-xs text-muted-foreground tabular-nums" aria-live="polite">
          {rows.length} of {products.length} products
        </span>
      </div>
      <Table size="sm">
        <TableHeader>
          <TableRow>
            <TableHead>Product</TableHead>
            <TableHead>Category</TableHead>
            <TableHead numeric>Stock</TableHead>
            <TableHead numeric>Price</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {rows.map((p) => (
            <TableRow key={p.name}>
              <TableCell className="text-foreground">{p.name}</TableCell>
              <TableCell>{p.category}</TableCell>
              <TableCell numeric>{p.stock === 0 ? <Tag tone="warning">Sold out</Tag> : p.stock}</TableCell>
              <TableCell numeric>{euro.format(p.price)}</TableCell>
            </TableRow>
          ))}
          {rows.length === 0 && (
            <TableRow>
              <TableCell colSpan={4} className="py-6 text-center text-muted-foreground">
                No products match these filters. Remove one to see more.
              </TableCell>
            </TableRow>
          )}
        </TableBody>
      </Table>
    </div>
  );
}

/* A long list gets a search field over its options. */
```

### Searchable options

A `select` field with 8 or more options gets a search field (`searchable` forces it on or off).

```tsx
import { FilterBar, type FilterField } from "@zonsh/ui/filter-bar";
import { HashIcon, TagIcon, UserIcon } from "lucide-react";

const labels = [
  "bug",
  "docs",
  "performance",
  "accessibility",
  "design",
  "good first issue",
  "help wanted",
  "needs repro",
  "regression",
  "security",
  "tests",
  "windows",
  "macos",
  "linux",
];

const issueFields: FilterField[] = [
  {
    id: "labels",
    label: "Label",
    kind: "select",
    icon: <TagIcon />,
    options: labels.map((l) => ({ value: l, label: l })),
  },
  {
    id: "milestone",
    label: "Milestone",
    kind: "select",
    icon: <HashIcon />,
    options: ["v2.4", "v2.5", "v3.0"].map((m) => ({ value: m, label: m })),
  },
  { id: "author", label: "Author", kind: "text", icon: <UserIcon /> },
];

export function Searchable() {
  return (
    <FilterBar
      fields={issueFields}
      defaultValue={[{ field: "labels", operator: "is", value: ["bug", "regression", "windows"] }]}
    />
  );
}

/* Dates: a date field edits its range in the Calendar. */
```

### Dates in a calendar

A `date` field edits a range of ISO days (`{ from: "2026-10-05", to: "2026-10-18" }`, either end optional) in a range `Calendar`. For presets ("Last 7 days") or two months, give the field your own `editor`.

```tsx
import { FilterBar, type FilterField } from "@zonsh/ui/filter-bar";
import { CalendarIcon, FolderIcon } from "lucide-react";

const bookingFields: FilterField[] = [
  {
    id: "date",
    label: "Class date",
    kind: "date",
    icon: <CalendarIcon />,
  },
  {
    id: "course",
    label: "Course",
    kind: "select",
    icon: <FolderIcon />,
    options: ["Wheel throwing", "Hand building", "Glazing"].map((c) => ({ value: c, label: c })),
  },
];

export function DateCalendar() {
  return (
    <FilterBar
      fields={bookingFields}
      locale="en-GB"
      defaultValue={[{ field: "date", operator: "between", value: { from: "2026-10-05", to: "2026-10-18" } }]}
    />
  );
}

/* Driving a DataTable: filter `data` before it goes in; the table keeps its search, sort and pager. */
```

### With a DataTable

`DataTable` takes the filtered rows as `data`; its search, sorting and pager work on what is left.

```tsx
import { Tag } from "@zonsh/ui";
import { createDataTableColumnHelper, DataTable } from "@zonsh/ui/data-table";
import { FilterBar, matchesFilters, type Filter, type FilterField } from "@zonsh/ui/filter-bar";
import { CircleDotIcon, FolderIcon, HashIcon } from "lucide-react";
import * as React from "react";

// dot: as in the first example on this page that uses them.

type DeployStatus = "Succeeded" | "Building" | "Failed" | "Cancelled";

interface Deploy {
  id: string;
  project: string;
  status: DeployStatus;
  /** Seconds. */
  duration: number;
}

const deployStatuses: DeployStatus[] = [
  "Succeeded",
  "Succeeded",
  "Building",
  "Succeeded",
  "Failed",
  "Cancelled",
];

const deployProjects = ["Docs site", "Storefront", "Mobile API", "Image resizer"];

const deploys: Deploy[] = Array.from({ length: 24 }, (_, i) => ({
  id: `DEP-${String(1024 - i).padStart(4, "0")}`,
  project: deployProjects[(i * 3) % deployProjects.length]!,
  status: deployStatuses[i % deployStatuses.length]!,
  duration: 20 + ((i * 37) % 280),
}));

const statusTag = {
  Succeeded: { tone: "success" },
  Building: { tone: "info" },
  Failed: { tone: "destructive" },
  Cancelled: { variant: "muted" },
} as const;

const deployFields: FilterField<Deploy>[] = [
  {
    id: "project",
    label: "Project",
    kind: "select",
    icon: <FolderIcon />,
    options: deployProjects.map((p) => ({ value: p, label: p })),
  },
  {
    id: "status",
    label: "Status",
    kind: "select",
    icon: <CircleDotIcon />,
    options: (Object.keys(statusTag) as DeployStatus[]).map((s) => ({ value: s, label: s })),
  },
  { id: "duration", label: "Duration (s)", kind: "number", icon: <HashIcon />, min: 0, step: 10 },
];

const column = createDataTableColumnHelper<Deploy>();

const deployColumns = column.columns([
  column.accessor("project", {
    header: "Project",
    cell: (info) => <span className="whitespace-nowrap text-foreground">{info.getValue()}</span>,
  }),
  column.accessor("status", {
    header: "Status",
    cell: (info) => (
      <Tag dot {...statusTag[info.getValue()]}>
        {info.getValue()}
      </Tag>
    ),
  }),
  column.accessor("duration", {
    header: "Duration",
    meta: { numeric: true },
    enableGlobalFilter: false,
    cell: (info) => `${info.getValue()}s`,
  }),
  column.accessor("id", { header: "Deploy ID", meta: { numeric: true } }),
]);

export function WithDataTable() {
  const [filters, setFilters] = React.useState<Filter[]>([
    { field: "status", operator: "is-not", value: ["Cancelled"] },
  ]);
  const data = React.useMemo(
    () => deploys.filter((d) => matchesFilters(d, filters, deployFields)),
    [filters],
  );
  return (
    <div className="flex w-full flex-col gap-3">
      <FilterBar fields={deployFields} value={filters} onValueChange={setFilters} />
      <DataTable
        columns={deployColumns}
        data={data}
        getRowId={(deploy) => deploy.id}
        size="sm"
        pageSize={5}
        pageSizeOptions={[]}
        searchPlaceholder="Search deploys"
        label="Deploys"
        emptyMessage="No deploys match these filters."
      />
    </div>
  );
}
```

### On a phone

On a phone — a coarse pointer and a screen under 768px — a chip opens its editor in a bottom sheet instead of a popover: the field's name as the title, the condition beside it and the options at full width, where a thumb can reach them. `sheet` sets it always (as here, to show it on any screen) or never.

```tsx
import { FilterBar, type FilterField } from "@zonsh/ui/filter-bar";
import { CalendarIcon, CircleDotIcon, EuroIcon, UserIcon } from "lucide-react";

// dot, orderFields: as in the first example on this page that uses them.

export function OnAPhone() {
  return (
    <FilterBar
      sheet
      fields={orderFields}
      locale="en-GB"
      defaultValue={[{ field: "status", operator: "is", value: ["unpaid"] }]}
    />
  );
}
```

## Fields and filters

| `kind`   | The chip reads                  | Operators                             | `value`                | Field options                  |
| -------- | ------------------------------- | ------------------------------------- | ---------------------- | ------------------------------ |
| `select` | Status is Paid, Shipped         | `is`, `is-not`                        | `string[]`             | `options`, `searchable`        |
| `text`   | Customer contains “berg”        | `contains`, `does-not-contain`        | `string`               | `placeholder`                  |
| `number` | Total ≥ €50                     | `gte`, `lte`, `gt`, `lt`, `eq`, `neq` | `number \| null`       | `min`, `max`, `step`, `format` |
| `date`   | Placed 5 Oct 2026 – 18 Oct 2026 | `between`                             | `{ from?, to? }` (ISO) | `editor`                       |

Every field has `id`, `label`, an optional menu `icon` and an optional `accessor(row)` for `matchesFilters` (default `row[id]`). A `select` row value may be an array (tags); `is` matches when any is picked. Text matches case-insensitively. Dates compare as local days (`Date`, timestamp or ISO string), both ends inclusive; a reversed range is read the right way round, and a non-ISO end is ignored. A value no option has (from a URL) shows on the chip as is.

A new filter is in `value` while its popover is open, matches every row, and is dropped if it closes empty. One chip per field: picking a field again opens its chip.

## Props

| Prop                                       | Type                                      | Default                                    |
| ------------------------------------------ | ----------------------------------------- | ------------------------------------------ |
| `fields`                                   | `FilterField[]`                           | —                                          |
| `value` / `defaultValue` / `onValueChange` | `Filter[]`                                | `[]`                                       |
| `size`                                     | `"sm" \| "default"`                       | `"sm"`                                     |
| `locale`                                   | `string` — dates and numbers on the chips | the `LocaleProvider`'s, else the browser's |
| `labels`                                   | `Partial<FilterBarMessages>`              | English                                    |
| `sheet`                                    | `boolean \| "phone"` — edit in a bottom sheet; `"phone"` on a phone only | `"phone"`                    |

`matchesFilters(row, filters, fields)` returns `true` when the row passes every filter. The root is a `<div role="group">` and forwards its props. Parts carry `data-slot`: `filter-bar`, `filter-bar-chip`, `filter-bar-chip-trigger`, `filter-bar-chip-remove`, `filter-bar-editor`, `filter-bar-add`, `filter-bar-clear`.

`labels` renames everything the bar writes; a `LocaleProvider` sets them for every bar (`messages.filterBar`) and supplies the default `locale`.

## Brand rules

- **Do** name fields as the column headers name them, so "Status is Paid" matches the table below.
- **Do** show the rows left beside the bar, in mono, and say what to do when none are.
- **Do** align the bar with the table's start; the count or a secondary action goes at the other end.
- **Don't** colour the chips. A status option may carry its dot beside its label in the list, but the chip stays grey.
- **Don't** make "Filter" a primary button.
- **Don't** add a field for every column; offer the few people actually narrow by.

## Accessibility

- The bar is a group labelled "Filters"; each chip is a group labelled "Status filter" holding the chip button and "Remove Status filter".
- A chip's popover (or sheet) is labelled by the field's name and opens with focus on the value, not the condition. Closing returns focus to the chip, or to "Filter" if the filter was dropped.
- Option lists are a listbox.
- Removing a filter or clearing all moves focus to "Filter", so it is never lost.

### Keyboard

| Key           | What it does                                                                                                                              |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Tab           | Moves through the chips and their remove buttons, "Filter" and "Clear all"                                                                |
| Enter / Space | Opens a chip's popover or the "Filter" menu, or presses remove or "Clear all"                                                             |
| ↑ / ↓         | Moves through the fields in the "Filter" menu, and the options in a chip's list                                                           |
| Enter         | Adds the highlighted field and opens its popover; in a list, checks or unchecks the option; in a text or number field, closes the popover |
| Escape        | Closes the popover or the menu                                                                                                            |

In a chip's popover, Shift+Tab reaches the condition. A date filter's calendar takes the `Calendar` keys, a number field the `NumberField` keys. Typing searches a list that has a search field.

---

- Import: `import { FilterBar, matchesFilters } from "@zonsh/ui/filter-bar"`
- Source: `packages/ui/src/components/filter-bar.tsx`
