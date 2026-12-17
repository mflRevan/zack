# Dashboard

```tsx
import { PageHeader, Avatar, Breadcrumb, Button, Heading, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemSeparator, ItemTitle, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Meter, Separator, Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarMenuBadge, SidebarProvider, SidebarRail, SidebarSeparator, SidebarTrigger, Stat, StatGroup, Tag, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { chartAnimation, ChartContainer, ChartGradient, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { ArrowRightIcon, BanIcon, ChevronsUpDownIcon, CircleAlertIcon, CreditCardIcon, EllipsisIcon, FileTextIcon, InboxIcon, LayoutGridIcon, LifeBuoyIcon, LogOutIcon, MailIcon, PackageIcon, PackageOpenIcon, PercentIcon, SettingsIcon, TriangleAlertIcon, UserRoundIcon, UsersIcon } from "lucide-react";
import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from "recharts";
import * as React from "react";

/** Your product's mark — a placeholder for "Acme". Replace it and the name with your own; never zon's Logo. */
function AcmeMark() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M3.5 20.5 12 3.5l8.5 17z" />
      <path d="M8 14.5h8" />
    </svg>
  );
}

/* A fictional online shop, fixed so every render is the same. */

const products = ["Linen tote bag", "Ceramic mug", "Dotted notebook", "Wool scarf", "Desk lamp", "A3 print"];

/**
 * Orders per day for September 2026, split by channel, with the cancelled orders and the
 * takings in euros. 1 September 2026 is a Tuesday.
 */
const daily = Array.from({ length: 30 }, (_, i) => {
  const weekday = (2 + i) % 7;
  const weekend = weekday === 0 || weekday === 6;
  const web = 42 + ((i * 13) % 17);
  const app = weekend ? 34 + ((i * 7) % 9) : 12 + ((i * 29) % 13);
  return {
    day: `Sep ${i + 1}`,
    web,
    app,
    cancelled: (i * 11) % 5 === 0 ? 3 : (i * 7) % 4,
    takings: (web + app) * (31 + ((i * 5) % 9)),
  };
});

/** What each product sells of the orders in a period. */
const productShare = [0.24, 0.21, 0.18, 0.15, 0.13, 0.09];

/**
 * The two channels are kinds people tell apart, so each takes a category tone — the same one in the
 * chart, its legend and the table's channel column. Violet and aqua, because the status colours on
 * this page (info blue, success green, warning, destructive) already have their meanings. The app
 * keeps its dash, so the series still read apart without colour.
 */
const ordersConfig = {
  web: { label: "Web shop", color: "var(--tone-violet)" },
  app: { label: "App", color: "var(--tone-aqua)", dash: "4 3" },
} satisfies ChartConfig;

const channelColor = { "Web shop": "bg-tone-violet", App: "bg-tone-aqua" } as const;

type OrderStatus = "Processing" | "Shipped" | "Payment failed" | "Refunded";

/** Every status in its own colour, the same wherever it appears: in progress in the info colour,
 *  shipped in the success colour, failed in the destructive colour, and a refund in the warning colour,
 *  because someone may want to look at why. The text always names the status. */
const statusTone = {
  Processing: "info",
  Shipped: "success",
  "Payment failed": "destructive",
  Refunded: "warning",
} as const satisfies Record<OrderStatus, React.ComponentProps<typeof Tag>["tone"]>;

interface Order {
  id: string;
  product: string;
  status: OrderStatus;
  channel: "Web shop" | "App";
  /** Total in euro cents. */
  total: number;
  /** ISO timestamp. */
  placed: string;
}

/** The latest orders on 30 September, newest first, 37 minutes apart. */
const recentOrders: Order[] = Array.from({ length: 24 }, (_, i) => {
  const minutes = 23 * 60 + 58 - i * 37;
  const hh = String(Math.floor(minutes / 60)).padStart(2, "0");
  const mm = String(minutes % 60).padStart(2, "0");
  return {
    id: `#${4812 - i}`,
    product: products[(i * 5) % products.length]!,
    status:
      i === 0 ? "Processing" : i === 5 || i === 14 ? "Payment failed" : i === 9 ? "Refunded" : "Shipped",
    channel: i % 3 === 1 ? "App" : "Web shop",
    total: 1290 + ((i * 3700) % 18000),
    placed: `2026-09-30T${hh}:${mm}:00`,
  };
});

const number = new Intl.NumberFormat("en-US");

const euros = new Intl.NumberFormat("en-GB", { style: "currency", currency: "EUR" });

const wholeEuros = new Intl.NumberFormat("en-GB", {
  style: "currency",
  currency: "EUR",
  maximumFractionDigits: 0,
});

const column = createDataTableColumnHelper<Order>();

const orderColumns = column.columns([
  column.accessor("product", {
    header: "Product",
    cell: (info) => <span className="whitespace-nowrap text-foreground">{info.getValue()}</span>,
  }),
  column.accessor("status", {
    header: "Status",
    cell: (info) => {
      const status = info.getValue();
      return (
        <Tag dot tone={statusTone[status]}>
          {status}
        </Tag>
      );
    },
  }),
  column.accessor("channel", {
    header: "Channel",
    cell: (info) => (
      <span className="flex items-center gap-2 font-mono text-xs whitespace-nowrap text-muted-foreground">
        <span aria-hidden className={`size-1.5 shrink-0 rounded-full ${channelColor[info.getValue()]}`} />
        {info.getValue()}
      </span>
    ),
  }),
  column.accessor("total", {
    header: "Total",
    meta: { numeric: true },
    enableGlobalFilter: false,
    cell: (info) => euros.format(info.getValue() / 100),
  }),
  column.accessor("placed", {
    header: "Placed",
    meta: { numeric: true },
    cell: (info) => `Sep 30, ${info.getValue().slice(11, 16)}`,
  }),
  column.accessor("id", {
    header: "Order",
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
          render={
            <Button variant="ghost" size="icon-sm" aria-label={`Actions for order ${row.original.id}`} />
          }
        >
          <EllipsisIcon />
        </MenuTrigger>
        <MenuContent align="end">
          <MenuItem>
            <FileTextIcon />
            View order
          </MenuItem>
          <MenuItem>
            <MailIcon />
            Resend receipt
          </MenuItem>
          <MenuSeparator />
          <MenuItem>
            <BanIcon />
            Cancel order
          </MenuItem>
        </MenuContent>
      </Menu>
    ),
  }),
]);

const navigation = [
  {
    label: "Shop",
    rows: [
      { id: "overview", label: "Overview", icon: LayoutGridIcon },
      { id: "orders", label: "Orders", icon: InboxIcon, count: 3 },
      { id: "products", label: "Products", icon: PackageIcon },
      { id: "customers", label: "Customers", icon: UsersIcon },
    ],
  },
  {
    label: "Store",
    rows: [
      { id: "discounts", label: "Discounts", icon: PercentIcon },
      { id: "pages", label: "Pages", icon: FileTextIcon },
      { id: "payments", label: "Payments", icon: CreditCardIcon },
    ],
  },
];

const periods = [
  { value: "7", label: "7 days" },
  { value: "14", label: "14 days" },
  { value: "30", label: "30 days" },
];

type Day = (typeof daily)[number];

const sum = (days: Day[], pick: (day: Day) => number) => days.reduce((total, day) => total + pick(day), 0);

const ordersOf = (day: Day) => day.web + day.app;

const fulfilledOf = (days: Day[]) => {
  const orders = sum(days, ordersOf);
  return ((orders - sum(days, (d) => d.cancelled)) / orders) * 100;
};

interface Figure {
  label: string;
  value: string;
  /** The figure day by day, for the sparkline. */
  series: number[];
}

/** What sold most in the period, each against the best seller. */
function TopProducts({ orders, days }: { orders: number; days: number }) {
  const rows = products.map((name, i) => ({ name, units: Math.round(orders * productShare[i]!) }));
  const best = rows[0]!.units;
  return (
    <section aria-labelledby="dashboard-products-title" className="flex flex-col gap-4">
      <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
        <Heading level={4} as="h3" id="dashboard-products-title">
          Top products
        </Heading>
        <span className="font-mono text-xs text-muted-foreground">Units sold, last {days} days</span>
      </div>
      <ol className="m-0 flex list-none flex-col gap-4 border-t border-border/60 p-0 pt-5">
        {rows.slice(0, 5).map((row) => (
          <li key={row.name}>
            <Meter
              label={row.name}
              value={row.units}
              max={best}
              showValue
              format={{ style: "decimal" }}
              getAriaValueText={(_, value) => `${value} sold`}
            />
          </li>
        ))}
      </ol>
    </section>
  );
}

/** "A", "A and B", "A, B and C": the order numbers as a sentence reads them. */
const listOf = (values: string[]) => new Intl.ListFormat("en", { type: "conjunction" }).format(values);

/** One count and its noun, singular or plural by the count: "1 payment", "2 payments". */
const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`;

/** The few things someone should act on today, each with its status colour and a way to it. */
function NeedsAttention() {
  const failed = recentOrders.filter((order) => order.status === "Payment failed");
  const processing = recentOrders.filter((order) => order.status === "Processing");
  const items = [
    {
      id: "payments",
      icon: <CircleAlertIcon className="text-destructive" />,
      title: `${count(failed.length, "payment", "payments")} failed`,
      description: `${listOf(failed.map((order) => order.id))} ${failed.length === 1 ? "is" : "are"} waiting for another card.`,
      action: "Review",
    },
    {
      id: "stock",
      icon: <TriangleAlertIcon className="text-warning" />,
      title: "Desk lamp is running low",
      description: "4 left. At this month's pace they last about three days.",
      action: "Restock",
    },
    {
      id: "packing",
      icon: <PackageOpenIcon className="text-info" />,
      title: `${count(processing.length, "order", "orders")} to pack`,
      description:
        processing.length === 1
          ? `${processing[0]?.id} came in at 23:58 and goes out with the first pickup.`
          : `${listOf(processing.map((order) => order.id))} go out with the first pickup.`,
      action: "Open",
    },
  ];
  return (
    <section aria-labelledby="dashboard-attention-title" className="flex flex-col gap-4">
      <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
        <Heading level={4} as="h3" id="dashboard-attention-title">
          Needs attention
        </Heading>
        <span className="font-mono text-xs text-muted-foreground">Today</span>
      </div>
      <ItemGroup render={<ul />} className="gap-0 border-t border-border/60 pt-1">
        {items.map((item, i) => (
          <React.Fragment key={item.id}>
            {i > 0 && <ItemSeparator />}
            <Item render={<li />} size="sm" className="px-0">
              <ItemMedia variant="icon" className="self-start">
                {item.icon}
              </ItemMedia>
              <ItemContent>
                <ItemTitle>{item.title}</ItemTitle>
                <ItemDescription>{item.description}</ItemDescription>
              </ItemContent>
              <ItemActions>
                <Button variant="ghost" size="sm" aria-label={`${item.action}: ${item.title}`}>
                  {item.action}
                  <ArrowRightIcon className="rtl:-scale-x-100" />
                </Button>
              </ItemActions>
            </Item>
          </React.Fragment>
        ))}
      </ItemGroup>
    </section>
  );
}

/** The signed-in person at the foot of the sidebar, with their own menu. */
function AccountMenu() {
  return (
    <Menu>
      <MenuTrigger
        render={
          <SidebarItem
            render={<button type="button" />}
            tooltip={false}
            // A 24px avatar in place of a 16px icon: (row - avatar - border) / 2 a side in the icon rail.
            className="group-data-[collapsible=icon]/sidebar:px-[6px]"
          />
        }
      >
        {/* Named by what it shows, so voice control reaches it by any word on it. */}
        <span className="sr-only">Account: </span>
        <Avatar size="sm" name="Alex Weber" aria-hidden />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5 text-start">
          <span className="truncate leading-tight">Alex Weber</span>
          <span className="truncate text-xs leading-tight text-muted-foreground">alex@example.com</span>
        </span>
        <ChevronsUpDownIcon className="text-muted-foreground" />
      </MenuTrigger>
      <MenuContent side="top" align="start" className="min-w-56">
        <MenuItem>
          <UserRoundIcon />
          Your profile
        </MenuItem>
        <MenuItem>
          <SettingsIcon />
          Shop settings
        </MenuItem>
        <MenuSeparator />
        <MenuItem>
          <LogOutIcon className="rtl:-scale-x-100" />
          Sign out
        </MenuItem>
      </MenuContent>
    </Menu>
  );
}

export function Dashboard() {
  const [period, setPeriod] = React.useState<string[]>(["14"]);
  const days = Number(period[0] ?? "14");
  const range = daily.slice(-days);

  const orders = sum(range, ordersOf);
  const figures: Figure[] = [
    { label: "Orders", value: number.format(orders), series: range.map(ordersOf) },
    {
      label: "Fulfilled",
      value: `${fulfilledOf(range).toFixed(1)}%`,
      series: range.map((d) => fulfilledOf([d])),
    },
    {
      label: "Cancelled",
      value: number.format(sum(range, (d) => d.cancelled)),
      series: range.map((d) => d.cancelled),
    },
    {
      label: "Takings",
      value: wholeEuros.format(sum(range, (d) => d.takings)),
      series: range.map((d) => d.takings),
    },
  ];

  return (
    <SidebarProvider
      collapsible="icon"
      storageKey={null}
      className="h-[760px] min-h-0 w-full overflow-hidden surface-container"
    >
      <Sidebar aria-label="Shop">
        <SidebarHeader>
          <div className="flex min-h-(--control-h) items-center gap-2.5 overflow-hidden px-[7px] whitespace-nowrap">
            <Wordmark mark={<AcmeMark />} size={24}>
              Acme
            </Wordmark>
          </div>
        </SidebarHeader>
        <SidebarSeparator />
        <SidebarContent>
          {navigation.map((group) => (
            <SidebarGroup key={group.label}>
              <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
              {group.rows.map((row) => (
                <SidebarItem
                  key={row.id}
                  href={`#${row.id}`}
                  current={row.id === "overview"}
                  onClick={(event) => event.preventDefault()}
                >
                  <row.icon />
                  {row.label}
                  {"count" in row && row.count ? <SidebarMenuBadge>{row.count}</SidebarMenuBadge> : null}
                </SidebarItem>
              ))}
            </SidebarGroup>
          ))}
        </SidebarContent>
        <SidebarFooter>
          <SidebarItem href="#help" onClick={(event) => event.preventDefault()}>
            <LifeBuoyIcon />
            Help
          </SidebarItem>
          <SidebarSeparator />
          <AccountMenu />
        </SidebarFooter>
        <SidebarRail />
      </Sidebar>

      {/* The header stays put and the page scrolls under it, so the header needs no fill of its own:
          it sits on the same ground as the rest, divided from it by a hairline. */}
      <SidebarInset className="@container min-h-0 overflow-hidden">
        <header className="flex shrink-0 items-center gap-3 border-b border-border/60 py-2 ps-2 pe-4 @xl:py-1.5">
          <SidebarTrigger variant="bare" />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <Breadcrumb items={[{ label: "Shop", href: "#shop" }, { label: "Overview" }]} />
          <Button size="sm" className="ms-auto">
            Add product
          </Button>
        </header>

        <div className="@container flex min-h-0 flex-1 flex-col gap-10 overflow-y-auto px-4 py-6 @xl:px-8 @xl:py-8">
          <PageHeader
            as="h2"
            eyebrow="Shop"
            title="Overview"
            description={
              <span className="font-mono text-xs text-muted-foreground">
                Last {days} days, to Sep 30, 2026
              </span>
            }
            actions={
              <ToggleGroup aria-label="Reporting period" value={period} onValueChange={setPeriod}>
                {periods.map((p) => (
                  <ToggleGroupItem key={p.value} value={p.value}>
                    {p.label}
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            }
          />

          <StatGroup className="grid-cols-2 @3xl:grid-cols-4">
            {figures.map((figure) => (
              <Stat key={figure.label} label={figure.label} value={figure.value} series={figure.series} />
            ))}
          </StatGroup>

          <section aria-labelledby="dashboard-orders-title" className="flex flex-col gap-4">
            <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
              <Heading level={4} as="h3" id="dashboard-orders-title">
                Orders per day
              </Heading>
              <span className="font-mono text-xs text-muted-foreground">By channel</span>
            </div>
            <ChartContainer
              config={ordersConfig}
              className="aspect-auto h-60"
              aria-label={`Orders per day by channel, last ${days} days`}
            >
              <AreaChart data={range} margin={{ top: 8, right: 8, left: 0, bottom: 0 }}>
                <ChartGradient id="fill-dashboard-web" color="var(--color-web)" from={0.2} />
                <ChartGradient id="fill-dashboard-app" color="var(--color-app)" from={0.3} />
                <CartesianGrid />
                <XAxis dataKey="day" tickMargin={8} minTickGap={24} />
                <YAxis width={36} tickMargin={4} />
                <ChartTooltip content={<ChartTooltipContent indicator="line" />} />
                <Area
                  {...chartAnimation}
                  dataKey="app"
                  type="monotone"
                  stackId="orders"
                  stroke="var(--color-app)"
                  strokeDasharray="4 3"
                  fill="url(#fill-dashboard-app)"
                />
                <Area
                  {...chartAnimation}
                  dataKey="web"
                  type="monotone"
                  stackId="orders"
                  stroke="var(--color-web)"
                  fill="url(#fill-dashboard-web)"
                />
                <ChartLegend content={<ChartLegendContent />} />
              </AreaChart>
            </ChartContainer>
          </section>

          <div className="grid grid-cols-[minmax(0,1fr)] gap-10 @4xl:grid-cols-2 @4xl:gap-12">
            <TopProducts orders={orders} days={days} />
            <NeedsAttention />
          </div>

          <section aria-labelledby="dashboard-recent-title" className="flex flex-col gap-4">
            <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
              <Heading level={4} as="h3" id="dashboard-recent-title">
                Recent orders
              </Heading>
              <span className="font-mono text-xs text-muted-foreground">Sep 30, newest first</span>
            </div>
            <DataTable
              size="sm"
              columns={orderColumns}
              data={recentOrders}
              getRowId={(order) => order.id}
              initialColumnVisibility={{ id: false }}
              searchKey="product"
              searchPlaceholder="Filter products…"
              pageSize={6}
              pageSizeOptions={[]}
              label="Recent orders"
            />
          </section>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

An overview for a fictional online shop: the `Sidebar` shell, a period `ToggleGroup`, four `Stat`s with sparklines, a stacked area `Chart`, best sellers as `Meter`s, today's to-dos as `Item` rows and a dense `DataTable` — all computed from the same rows, so all follow the period.

## Usage

- **`SidebarProvider` + `SidebarInset`** — the app shell; the header bar sits on the page ground with a hairline under it, and the page scrolls beneath.
- **`StatGroup` / `Stat`** — the figures as type in a size container (`@container`), two columns to four by the page's width, not the window's.
- **`ChartContainer` + `DataTable`** — the days, and the latest rows.

- **Grids of panels** — two columns from `@4xl` of the page's container; below that one column written `grid-cols-[minmax(0,1fr)]`, never a bare `grid`, whose single `auto` track lets a table's or chart's minimum width push the page sideways on a phone. Section titles are `Heading level={4} as="h3"` under the `PageHeader`.

To adapt it, swap the rows (orders, sign-ups, deploys) and compute every figure from what the chart and table show, never a separate constant, so the page can't disagree with itself.


## Colour

One meaning per colour, everywhere on the page. Statuses belong to orders — processing info, shipped success, failed payment destructive, refund warning — as icons in "Needs attention" (with a sentence and a ghost button) and dotted tags in the table. The two channels are kinds, in tones no status uses: web shop violet, app aqua, in chart, legend and table alike. The rest stays in the ink.

## When to use

- The first page of a tool or admin area: what came in, what went wrong, what happened last.
- One metric on a marketing or report page: `Chart`'s `ChartCard`. A dashboard is for daily visitors.
- Working through a long list: make the `DataTable` the page; a dashboard links to it.

## The parts

| Part                | Page         | Job                                                                        |
| ------------------- | ------------ | -------------------------------------------------------------------------- |
| `SidebarProvider`   | Sidebar      | The app shell: collapses to an icon rail, a sheet on phones                |
| `Breadcrumb`        | Breadcrumb   | Where the page sits, in the toolbar row                                    |
| `ToggleGroup`       | Toggle Group | The reporting period the figures and chart follow                          |
| `StatGroup`, `Stat` | Stat         | A few figures: eyebrow labels, mono tabular values, a sparkline under each |
| `ChartContainer`    | Chart        | Orders per day, stacked by channel in two category tones, with a legend    |
| `Meter`             | Meter        | The best sellers, each against the best one                                |
| `Item`              | Item         | What needs attention: a status icon, a sentence, a way to it               |
| `Menu`, `Avatar`    | Menu         | The account at the foot of the sidebar                                     |
| `DataTable`         | Data Table   | The latest orders, dense, with status tags and row actions                 |
| `Tag`               | Tag          | Order status, one status colour each; `destructive` only for a failure     |
| `Button`            | Button       | The one primary action of the view, "Add product"                          |

## Brand rules

- **Do** set figures as type with `Stat`: eyebrow label, mono `tabular-nums` value, top hairline. No cards around them.
- **Do** keep sparklines one line in the ink, no axis, no colour; the figure is what is read.
- **Do** say where the numbers come from — the period and the date they run to.
- **Do** keep one colour per status and one tone per channel across chart, tags and list; words and legend name them.
- **Do** keep one primary action in view. Period, table and row actions are segmented, raised or ghost.
- **Don't** add a change to every figure or colour the figures. A change belongs where the period before is comparable and the direction matters (`Stat` colours it by `better`); here periods end on the same day, so there is none.
- **Don't** invent figures to fill the row. Four honest numbers beat eight decorative ones.
- **Don't** box the sections. Headings, whitespace and hairlines carry the structure; the table is the only card.

## Accessibility

- The sidebar is a named `<nav>`; the trigger reports `aria-expanded`, and on phones the sheet traps focus and closes on Esc.
- The figures are a description list, each value read with its label; keep the unit in the value's text. Sparklines are hidden; the chart carries the days.
- Each best seller is a meter named by its product, its value read as "275 sold".
- Each "Needs attention" button names what it opens ("Review: 2 payments failed"); the icons are decorative, the sentence says the status.
- The account menu's trigger is a button named "Account: Alex Weber"; the menu opens upwards and closes on Esc.
- The reporting period is a named toggle group; arrow keys move between periods, the pressed one is `aria-pressed`.
- The chart is named with `aria-label`, period included; focusable, arrow keys step through the days. The figures give the totals in text.
- Each section has a heading to navigate by; the table is named with `label`, and every row action button names its order.
