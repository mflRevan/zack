# Chart

```tsx
import { chartAnimation, ChartContainer, ChartGradient, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from "recharts";

const requests = [
  { day: "Sep 22", requests: 1240 },
  { day: "Sep 23", requests: 1385 },
  { day: "Sep 24", requests: 1302 },
  { day: "Sep 25", requests: 1518 },
  { day: "Sep 26", requests: 1460 },
  { day: "Sep 27", requests: 690 },
  { day: "Sep 28", requests: 612 },
  { day: "Sep 29", requests: 1410 },
  { day: "Sep 30", requests: 1555 },
  { day: "Oct 1", requests: 1620 },
  { day: "Oct 2", requests: 1498 },
  { day: "Oct 3", requests: 1530 },
  { day: "Oct 4", requests: 720 },
  { day: "Oct 5", requests: 655 },
];

const requestsConfig = {
  requests: { label: "Requests" },
} satisfies ChartConfig;

export function Default() {
  return (
    <ChartContainer config={requestsConfig} className="aspect-auto h-60" aria-label="Requests per day">
      <AreaChart data={requests} margin={{ top: 8, right: 20, left: 4, bottom: 0 }}>
        <ChartGradient id="fill-requests" color="var(--color-requests)" />
        <CartesianGrid />
        <XAxis dataKey="day" tickMargin={8} minTickGap={24} />
        <YAxis width={40} tickMargin={4} />
        <ChartTooltip content={<ChartTooltipContent hideIndicator />} />
        <Area
          {...chartAnimation}
          dataKey="requests"
          type="monotone"
          stroke="var(--color-requests)"
          fill="url(#fill-requests)"
        />
      </AreaChart>
    </ChartContainer>
  );
}
```

Recharts charts inside a `ChartContainer`, which sizes the chart, turns a `config` into one `--color-<key>` variable per series, and themes Recharts: 11px Licht Mono ticks, horizontal hairline grid, no tick marks, a gliding hairline cursor (a band on bars), 1.5px lines with only the active dot. Tooltips are menu material with mono tabular values; legends are mono 11px.

Series are **monochrome by default** — the `--chart-1` … `--chart-5` ramp, told apart by value plus a dash, hatch or gradient. When the categories are the point (storage by file type), `palette="tones"` gives each series a category tone (`--tone-blue`, orange, aqua, magenta, lime, violet, in order). Use the same tone for the same kind across the app, and keep the legend.

## Usage

The kit has its own entry, `@zonsh/ui/chart`, and needs `recharts` v3 (an optional dependency):

```bash
pnpm add recharts
```

```tsx
import {
  chartAnimation,
  ChartContainer,
  ChartGradient,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@zonsh/ui/chart";
import { Area, AreaChart, CartesianGrid, XAxis } from "recharts";

const config = { requests: { label: "Requests" } } satisfies ChartConfig;

<ChartContainer config={config} className="aspect-auto h-60" aria-label="Requests per day">
  <AreaChart data={data}>
    <ChartGradient id="fill-requests" color="var(--color-requests)" />
    <CartesianGrid />
    <XAxis dataKey="day" tickMargin={8} />
    <ChartTooltip content={<ChartTooltipContent hideIndicator />} />
    <Area
      {...chartAnimation}
      dataKey="requests"
      type="monotone"
      stroke="var(--color-requests)"
      fill="url(#fill-requests)"
    />
  </AreaChart>
</ChartContainer>;
```

The props you'll reach for: `config` and an `aria-label` on `ChartContainer`, `className` to size it (`aspect-auto h-60`), and `palette` when categories need tones.

## When to use

- **Area** for one quantity over time; stacked areas for parts of a whole over time.
- **Bar** to compare categories; **horizontal** for long names; values at the tips with `LabelList`.
- **Line** for several series over time, told apart with `dash`; tones only when each line is a kind people know by colour elsewhere.
- **Pie** only for two or three parts; past that, bars. A **donut** puts the total in the middle.
- A single number with no trend is a figure, not a chart (brand guide, Typography → Numbers).
- Rows people search or sort belong in `DataTable`; offer one beside any chart whose exact values matter.

## Examples

### Stacked area

`type="natural"` curves in the category tones, one series dashed so they read apart without colour. Use `natural` for slow trends; `monotone` when values jump — it never overshoots.

```tsx
import { chartAnimation, ChartContainer, ChartGradient, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Area, AreaChart, CartesianGrid, XAxis, YAxis } from "recharts";

const tasks = [
  { week: "W32", online: 362, store: 194 },
  { week: "W33", online: 395, store: 181 },
  { week: "W34", online: 388, store: 186 },
  { week: "W35", online: 431, store: 163 },
  { week: "W36", online: 472, store: 152 },
  { week: "W37", online: 458, store: 158 },
  { week: "W38", online: 506, store: 137 },
  { week: "W39", online: 547, store: 121 },
  { week: "W40", online: 538, store: 126 },
  { week: "W41", online: 584, store: 108 },
];

// No colours here: `palette="tones"` gives each series its category tone, in key order.
const tasksConfig = {
  online: { label: "Online orders" },
  store: { label: "In-store orders", dash: "4 3" },
} satisfies ChartConfig;

export function AreaStacked() {
  return (
    <ChartContainer
      config={tasksConfig}
      palette="tones"
      className="aspect-auto h-64"
      aria-label="Orders per week"
    >
      <AreaChart data={tasks} margin={{ top: 8, right: 20, left: 4, bottom: 0 }}>
        <ChartGradient id="fill-online" color="var(--color-online)" from={0.2} />
        <ChartGradient id="fill-store" color="var(--color-store)" from={0.3} />
        <CartesianGrid />
        <XAxis dataKey="week" tickMargin={8} />
        <YAxis width={40} tickMargin={4} />
        <ChartTooltip content={<ChartTooltipContent indicator="line" />} />
        <Area
          {...chartAnimation}
          dataKey="store"
          type="natural"
          stackId="tasks"
          stroke="var(--color-store)"
          strokeDasharray="4 3"
          fill="url(#fill-store)"
        />
        <Area
          {...chartAnimation}
          dataKey="online"
          type="natural"
          stackId="tasks"
          stroke="var(--color-online)"
          fill="url(#fill-online)"
        />
        <ChartLegend content={<ChartLegendContent />} />
      </AreaChart>
    </ChartContainer>
  );
}
```

### Grouped bars

The second series is hatched with `ChartHatch` and `pattern: "hatch"`, so tooltip and legend swatches match.

```tsx
import { chartAnimation, ChartContainer, ChartHatch, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from "recharts";

const weekdays = [
  { day: "Mon", online: 96, store: 34 },
  { day: "Tue", online: 104, store: 29 },
  { day: "Wed", online: 112, store: 31 },
  { day: "Thu", online: 99, store: 27 },
  { day: "Fri", online: 87, store: 22 },
];

const weekdaysConfig = {
  online: { label: "Online" },
  store: { label: "In store", color: "var(--chart-3)", pattern: "hatch" },
} satisfies ChartConfig;

export function BarGrouped() {
  return (
    <ChartContainer config={weekdaysConfig} className="aspect-auto h-64" aria-label="Orders per weekday">
      <BarChart data={weekdays} barGap={2} margin={{ top: 8, right: 20, left: 4, bottom: 0 }}>
        <ChartHatch id="hatch-store" color="var(--color-store)" />
        <CartesianGrid />
        <XAxis dataKey="day" tickMargin={8} />
        <YAxis width={32} tickMargin={4} />
        <ChartTooltip content={<ChartTooltipContent />} />
        <Bar
          {...chartAnimation}
          dataKey="online"
          fill="var(--color-online)"
          radius={[3, 3, 0, 0]}
          maxBarSize={24}
        />
        <Bar
          {...chartAnimation}
          dataKey="store"
          fill="url(#hatch-store)"
          radius={[3, 3, 0, 0]}
          maxBarSize={24}
        />
        <ChartLegend content={<ChartLegendContent />} />
      </BarChart>
    </ChartContainer>
  );
}
```

### Labelled bars

`grid="vertical"`, values at the bar tips, and no value axis.

```tsx
import { chartAnimation, ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Bar, BarChart, CartesianGrid, LabelList, XAxis, YAxis } from "recharts";

const pages = [
  { page: "Getting started", views: 1204 },
  { page: "Pricing", views: 932 },
  { page: "Changelog", views: 618 },
  { page: "API reference", views: 341 },
  { page: "Careers", views: 52 },
];

const pagesConfig = {
  views: { label: "Views" },
} satisfies ChartConfig;

export function BarHorizontal() {
  return (
    <ChartContainer
      config={pagesConfig}
      grid="vertical"
      className="aspect-auto h-60"
      aria-label="Views per page"
    >
      <BarChart data={pages} layout="vertical" margin={{ top: 0, right: 48, left: 0, bottom: 0 }}>
        <CartesianGrid />
        <XAxis type="number" hide />
        <YAxis type="category" dataKey="page" width={128} tickMargin={8} axisLine={false} />
        <ChartTooltip content={<ChartTooltipContent hideIndicator />} />
        <Bar
          {...chartAnimation}
          dataKey="views"
          fill="var(--color-views)"
          radius={[0, 3, 3, 0]}
          maxBarSize={20}
        >
          <LabelList
            dataKey="views"
            position="right"
            offset={8}
            formatter={(v) => Number(v).toLocaleString()}
          />
        </Bar>
      </BarChart>
    </ChartContainer>
  );
}
```

### Category tones

File types share tones with their tags elsewhere; the axis names every bar, so colour is never the only label.

```tsx
import { chartAnimation, ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Bar, BarChart, CartesianGrid, Cell, LabelList, XAxis, YAxis } from "recharts";

const storage = [
  { type: "documents", gb: 42 },
  { type: "spreadsheets", gb: 18 },
  { type: "images", gb: 126 },
  { type: "audio", gb: 34 },
  { type: "archives", gb: 61 },
  { type: "video", gb: 208 },
];

const storageConfig = {
  documents: { label: "Documents" },
  spreadsheets: { label: "Spreadsheets" },
  images: { label: "Images" },
  audio: { label: "Audio" },
  archives: { label: "Archives" },
  video: { label: "Video" },
} satisfies ChartConfig;

export function BarTones() {
  return (
    <ChartContainer
      config={storageConfig}
      palette="tones"
      grid="vertical"
      className="aspect-auto h-64"
      aria-label="Storage by file type in GB"
    >
      <BarChart data={storage} layout="vertical" margin={{ top: 0, right: 48, left: 0, bottom: 0 }}>
        <CartesianGrid />
        <XAxis type="number" hide />
        <YAxis
          type="category"
          dataKey="type"
          width={104}
          tickMargin={8}
          axisLine={false}
          tickFormatter={(type: keyof typeof storageConfig) => String(storageConfig[type]?.label ?? type)}
        />
        <ChartTooltip
          content={<ChartTooltipContent nameKey="type" hideLabel valueFormatter={(v) => `${v} GB`} />}
        />
        <Bar {...chartAnimation} dataKey="gb" radius={[0, 3, 3, 0]} maxBarSize={20}>
          {storage.map((d) => (
            <Cell key={d.type} fill={`var(--color-${d.type})`} />
          ))}
          <LabelList dataKey="gb" position="right" offset={8} />
        </Bar>
      </BarChart>
    </ChartContainer>
  );
}
```

### Lines with dashes

Told apart by `--chart-1…3` and dash; the config's `dash` shows in the tooltip (`indicator="line"`) and legend.

```tsx
import { chartAnimation, ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts";

const latency = [
  { hour: "00:00", p50: 112, p95: 248, p99: 410 },
  { hour: "03:00", p50: 108, p95: 236, p99: 388 },
  { hour: "06:00", p50: 121, p95: 262, p99: 455 },
  { hour: "09:00", p50: 146, p95: 318, p99: 560 },
  { hour: "12:00", p50: 152, p95: 335, p99: 602 },
  { hour: "15:00", p50: 149, p95: 322, p99: 571 },
  { hour: "18:00", p50: 133, p95: 290, p99: 498 },
  { hour: "21:00", p50: 118, p95: 257, p99: 431 },
];

const latencyConfig = {
  p50: { label: "p50" },
  p95: { label: "p95", color: "var(--chart-2)", dash: "6 3" },
  p99: { label: "p99", color: "var(--chart-3)", dash: "1.5 3" },
} satisfies ChartConfig;

export function LineMultiSeries() {
  return (
    <ChartContainer
      config={latencyConfig}
      className="aspect-auto h-64"
      aria-label="Response time in milliseconds"
    >
      <LineChart data={latency} margin={{ top: 8, right: 20, left: 4, bottom: 0 }}>
        <CartesianGrid />
        <XAxis dataKey="hour" tickMargin={8} />
        <YAxis width={40} tickMargin={4} />
        <ChartTooltip content={<ChartTooltipContent indicator="line" valueFormatter={(v) => `${v} ms`} />} />
        <Line {...chartAnimation} dataKey="p50" type="monotone" stroke="var(--color-p50)" />
        <Line
          {...chartAnimation}
          dataKey="p95"
          type="monotone"
          stroke="var(--color-p95)"
          strokeDasharray="6 3"
        />
        <Line
          {...chartAnimation}
          dataKey="p99"
          type="monotone"
          stroke="var(--color-p99)"
          strokeDasharray="1.5 3"
        />
        <ChartLegend content={<ChartLegendContent />} />
      </LineChart>
    </ChartContainer>
  );
}
```

### Pie

Dark to light, clockwise from twelve. `[--chart-sector-gap:var(--background)]` on the container draws a 2px gap in the colour behind (the card's surface in a card). `activeShape={ChartActiveSector}` lifts the hovered slice 4px out and 3% larger.

```tsx
import { ChartActiveSector, chartAnimation, ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Cell, Pie, PieChart } from "recharts";

const sources = [
  { source: "search", visits: 1460 },
  { source: "direct", visits: 980 },
  { source: "social", visits: 310 },
];

const sourcesConfig = {
  search: { label: "Search", color: "var(--chart-1)" },
  direct: { label: "Direct", color: "var(--chart-3)" },
  social: { label: "Social", color: "var(--chart-5)" },
} satisfies ChartConfig;

export function PieBasic() {
  return (
    <ChartContainer
      config={sourcesConfig}
      className="mx-auto aspect-square max-h-72 [--chart-sector-gap:var(--background)]"
      aria-label="Visits by source"
    >
      <PieChart>
        <ChartTooltip content={<ChartTooltipContent nameKey="source" hideLabel />} />
        <Pie
          {...chartAnimation}
          data={sources}
          dataKey="visits"
          nameKey="source"
          activeShape={ChartActiveSector}
          outerRadius="88%"
          startAngle={90}
          endAngle={-270}
        >
          {sources.map((t) => (
            <Cell key={t.source} fill={`var(--color-${t.source})`} />
          ))}
        </Pie>
        <ChartLegend content={<ChartLegendContent nameKey="source" />} />
      </PieChart>
    </ChartContainer>
  );
}
```

### Donut

`innerRadius`, a 2px `paddingAngle` and the total in Licht at the centre, in tones.

```tsx
import { ChartActiveSector, chartAnimation, ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Cell, Pie, PieChart } from "recharts";

// sources: as in the first example on this page that uses them.

const sourceTotal = sources.reduce((sum, t) => sum + t.visits, 0);

const sourceTones = {
  search: { label: "Search" },
  direct: { label: "Direct" },
  social: { label: "Social" },
} satisfies ChartConfig;

export function PieDonut() {
  return (
    <ChartContainer
      config={sourceTones}
      palette="tones"
      className="mx-auto aspect-square max-h-72"
      aria-label="Visits by source"
    >
      <PieChart>
        <ChartTooltip content={<ChartTooltipContent nameKey="source" hideLabel />} />
        <Pie
          {...chartAnimation}
          data={sources}
          dataKey="visits"
          nameKey="source"
          activeShape={ChartActiveSector}
          innerRadius="62%"
          outerRadius="88%"
          paddingAngle={2}
          startAngle={90}
          endAngle={-270}
        >
          {sources.map((t) => (
            <Cell key={t.source} fill={`var(--color-${t.source})`} />
          ))}
        </Pie>
        <text
          x="50%"
          y="50%"
          textAnchor="middle"
          dominantBaseline="middle"
          className="fill-foreground font-heading text-[28px] font-light"
        >
          {sourceTotal.toLocaleString()}
        </text>
        <ChartLegend content={<ChartLegendContent nameKey="source" />} />
      </PieChart>
    </ChartContainer>
  );
}
```

### Chart card

A `Card` with an eyebrow, a Licht number computed from the chart's data, and a compact chart.

```tsx
import { Card, Eyebrow } from "@zonsh/ui";
import { chartAnimation, ChartContainer, ChartGradient, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Area, AreaChart, CartesianGrid, XAxis } from "recharts";

// requests, requestsConfig: as in the first example on this page that uses them.

const total = requests.reduce((sum, d) => sum + d.requests, 0);

export function ChartCard() {
  return (
    <Card className="max-w-xl gap-5">
      <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
        <div className="flex flex-col gap-3">
          <Eyebrow>Requests · 14 days</Eyebrow>
          <p className="m-0 flex items-baseline gap-2.5 font-heading font-light tracking-[-0.02em] text-foreground">
            <span className="text-[48px] leading-none tabular-nums">{total.toLocaleString()}</span>
            <span className="text-[20px] leading-none text-foreground-soft">requests</span>
          </p>
        </div>
      </div>
      <ChartContainer config={requestsConfig} className="aspect-auto h-40" aria-label="Requests per day">
        <AreaChart data={requests} margin={{ top: 4, right: 20, left: 20, bottom: 0 }}>
          <ChartGradient id="fill-requests-card" color="var(--color-requests)" />
          <CartesianGrid />
          <XAxis dataKey="day" tickMargin={8} minTickGap={32} />
          <ChartTooltip content={<ChartTooltipContent hideIndicator />} />
          <Area
            {...chartAnimation}
            dataKey="requests"
            type="monotone"
            stroke="var(--color-requests)"
            fill="url(#fill-requests-card)"
          />
        </AreaChart>
      </ChartContainer>
    </Card>
  );
}
```

### Loading and empty

`loading` keeps the frame with a sweeping placeholder (`aria-busy`). `empty` keeps the frame and says why there's nothing to plot — write `emptyMessage` as why and what would fill it. Neither draws the chart you pass.

```tsx
import { Eyebrow } from "@zonsh/ui";
import { ChartContainer, type ChartConfig } from "@zonsh/ui/chart";
import { Area, AreaChart } from "recharts";

// requests, requestsConfig: as in the first example on this page that uses them.

/** The same frame while the data loads, and when there is none for the period. */
export function States() {
  return (
    <div className="grid w-full max-w-3xl gap-8 sm:grid-cols-2">
      <div className="flex flex-col gap-3">
        <Eyebrow>Loading</Eyebrow>
        <ChartContainer
          loading
          config={requestsConfig}
          className="aspect-auto h-40"
          aria-label="Requests per day"
        >
          <AreaChart data={requests}>
            <Area dataKey="requests" />
          </AreaChart>
        </ChartContainer>
      </div>
      <div className="flex flex-col gap-3">
        <Eyebrow>Empty</Eyebrow>
        <ChartContainer
          empty
          emptyMessage="No requests in these 14 days. They show here once an API key is used."
          config={requestsConfig}
          className="aspect-auto h-40"
          aria-label="Requests per day"
        >
          <AreaChart data={[]}>
            <Area dataKey="requests" />
          </AreaChart>
        </ChartContainer>
      </div>
    </div>
  );
}
```

### Values as a table

A table gives exact numbers, and is what many screen reader users want. Offer both when values matter.

```tsx
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";
import { chartAnimation, ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from "recharts";

// requests, requestsConfig: as in the first example on this page that uses them.

/** The chart for the shape, and the same values as a table for the exact numbers. */
export function WithTable() {
  return (
    <Tabs defaultValue="chart" className="max-w-xl">
      <TabsList variant="underline" aria-label="Requests per day, shown as">
        <TabsTab value="chart">Chart</TabsTab>
        <TabsTab value="table">Table</TabsTab>
      </TabsList>
      <TabsPanel value="chart" className="pt-4">
        <ChartContainer config={requestsConfig} className="aspect-auto h-56" aria-label="Requests per day">
          <BarChart data={requests} margin={{ top: 4, right: 0, left: 0, bottom: 0 }}>
            <CartesianGrid />
            <XAxis dataKey="day" tickMargin={8} minTickGap={24} />
            <YAxis width={40} tickMargin={4} />
            <ChartTooltip content={<ChartTooltipContent hideIndicator />} />
            <Bar {...chartAnimation} dataKey="requests" fill="var(--color-requests)" radius={[3, 3, 0, 0]} />
          </BarChart>
        </ChartContainer>
      </TabsPanel>
      <TabsPanel value="table" className="pt-4">
        <Table size="sm" variant="plain" containerProps={{ className: "max-h-56" }}>
          <TableHeader>
            <TableRow>
              <TableHead>Day</TableHead>
              <TableHead numeric>Requests</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {requests.map((row) => (
              <TableRow key={row.day}>
                <TableCell>{row.day}</TableCell>
                <TableCell numeric>{row.requests.toLocaleString("en-US")}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </TabsPanel>
    </Tabs>
  );
}
```

## Props

### `ChartContainer`

| Prop           | Type                                                  | Default        |
| -------------- | ----------------------------------------------------- | -------------- |
| `config`       | `ChartConfig` — series key → settings                 | —              |
| `palette`      | `"mono" \| "tones"` — default colours                 | `"mono"`       |
| `grid`         | `"horizontal" \| "vertical" \| "both"`                | `"horizontal"` |
| `loading`      | `boolean` — the frame with a placeholder, `aria-busy` | `false`        |
| `empty`        | `boolean` — the frame with `emptyMessage`             | `false`        |
| `emptyMessage` | `ReactNode`                                           | `labels.empty` |
| `labels`       | `{ loading?, empty? }`                                | English        |
| `className`    | size it: `aspect-auto h-60`, `max-h-72`               | `aspect-video` |
| `children`     | one Recharts chart                                    | —              |

Forwards `div` props; name the chart with `aria-label`. `--chart-sector-gap` separates pie segments with a 2px rule in that colour.

### `ChartConfig` entry (`ChartSeriesConfig`)

| Key       | Type                     | Purpose                                                                   |
| --------- | ------------------------ | ------------------------------------------------------------------------- |
| `label`   | `ReactNode`              | name in tooltip and legend                                                |
| `color`   | CSS colour               | defaults to the palette in key order: `var(--chart-n)` or `var(--tone-…)` |
| `icon`    | lucide component         | replaces the swatch                                                       |
| `dash`    | SVG dash array (`"4 3"`) | shows a dashed line swatch; pass the same to `strokeDasharray`            |
| `pattern` | `"solid" \| "hatch"`     | shows a hatched swatch; fill the mark with `ChartHatch`                   |

A key that isn't a plain CSS name (`"New York"`, `"p99.9"`) is escaped in its variable: write `chartColor("New York")` wherever you'd write the `var()` (`stroke`, a `Cell`'s `fill`, a gradient or hatch `color`). Keep gradient and hatch `id`s plain: they go into `url(#id)`.

### `ChartTooltipContent`

| Prop             | Type                               | Default            |
| ---------------- | ---------------------------------- | ------------------ |
| `indicator`      | `"dot" \| "line" \| "dashed"`      | `"dot"`            |
| `hideLabel`      | `boolean`                          | `false`            |
| `hideIndicator`  | `boolean` — for a single series    | `false`            |
| `labelFormatter` | `(label, payload) => ReactNode`    | —                  |
| `valueFormatter` | `(value, name, item) => ReactNode` | `toLocaleString()` |
| `nameKey`        | payload field naming each item     | —                  |
| `labelKey`       | config key / field for the heading | —                  |

`ChartLegendContent` takes `nameKey` and `hideIcon`. `ChartTooltip` and `ChartLegend` are Recharts' `Tooltip` and `Legend`. `ChartGradient` and `ChartHatch` take `id` and `color` (plus `from`/`to` opacity, or `angle`); use them as `fill="url(#id)"`. `useChart()` returns the config; `chartColor(key)` a series' escaped `var(--color-<key>)`.

## Many points

A chart a few hundred pixels wide shows at most two or three points per pixel, but Recharts processes them all. Past a few thousand:

- **Downsample.** `downsample(data, keys, buckets = 600)` keeps each bucket's first point and each series' low and high, so peaks survive: 100,000 readings become about 3,000.

  ```tsx
  <LineChart data={downsample(readings, ["cpu", "memory"])}>
  ```

- **Give a time or number axis `type="number"`.** A category axis measures every label — seconds at 10,000 points.

## Motion

Recharts' defaults are slow (1.5s, 400ms for bars). Spread `chartAnimation` — 300ms on `--ease` — on every series:

```tsx
<Line {...chartAnimation} dataKey="p95" stroke="var(--color-p95)" />
```

`ChartContainer` can't set it: Recharts reads it from each series element, and rewriting children would break wrapped series. Animation is off under `prefers-reduced-motion`.

## Brand rules

- **Do** leave colours to the palette; in grey, separate series by value plus dash, hatch or opacity.
- **Do** keep lines at 1.5px with no dots, bars at a 3px data-end radius and at most 24px thick.
- **Do** show a legend for two or more series; a single series is named by its title or `aria-label`.
- **Do** label sparingly — bar tips or the line's end, never a number on every point.
- **Don't** colour one series for emphasis, or use a status colour for a series that is not that status — `--destructive` marks errors only.
- **Don't** mix tones and status colours in one chart; they would read as one scale.
- **Don't** add a second y-axis; two measures of different scale are two charts.
- **Don't** add chart junk: tick marks, vertical grid on columns, borders around marks, 3D, shadows.
- **Don't** present invented numbers as measured ones.

## Accessibility

- Name every chart with `aria-label` on `ChartContainer` (or a visible title it sits under).
- Recharts' accessibility layer is on: the chart is focusable and arrow keys move the tooltip; focus shows the 2px `--control-focus` outline.
- Identity never depends on colour or grey alone — legends, axis labels, dashes and hatches carry it. Offer a table when exact numbers matter.
- `loading` is `aria-busy` and says "Loading the chart" (`messages.chart.loading`); `empty` says why in text. `LocaleProvider` sets both.
- Animation is off under `prefers-reduced-motion`, and the tooltip and cursor move instantly there.

---

- Import: `import { ChartContainer, ChartTooltip, ChartTooltipContent, ChartLegend, ChartLegendContent, ChartGradient, ChartHatch, useChart } from "@zonsh/ui/chart"`
- Source: `packages/ui/src/components/chart.tsx`
