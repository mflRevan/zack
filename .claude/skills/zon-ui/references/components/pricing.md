# Pricing

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Eyebrow, Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow, Text, ToggleGroup, ToggleGroupItem, TwoTone } from "@zonsh/ui";
import { CheckIcon } from "lucide-react";
import * as React from "react";

type Period = "monthly" | "yearly";

type PlanId = "personal" | "team" | "business";

interface Feature {
  /** The amount, set in mono: "20 GB", "90 days". */
  value?: string;
  label: string;
}

interface Plan {
  id: PlanId;
  name: string;
  blurb: string;
  /** Price per member for one month, billed monthly. */
  monthly: number;
  /** Price per member for a year, billed yearly. */
  yearly: number;
  /** Who the price is for, in two short lines beside the figure. */
  unit: [string, string];
  cta: string;
  recommended?: boolean;
  /** The plan it builds on, said once above its list instead of as a feature. */
  builds?: string;
  features: Feature[];
}

const plans: Plan[] = [
  {
    id: "personal",
    name: "Personal",
    blurb: "Your own notes, on every device you use.",
    monthly: 0,
    yearly: 0,
    unit: ["for one person,", "for good"],
    cta: "Start for free",
    features: [
      { label: "Unlimited notes and notebooks" },
      { value: "2 GB", label: "of attachments" },
      { value: "7 days", label: "of version history" },
      { label: "Web, desktop and phone apps" },
      { label: "Export to Markdown and PDF" },
    ],
  },
  {
    id: "team",
    name: "Team",
    blurb: "For a team that writes things down and decides together.",
    monthly: 10,
    yearly: 96,
    unit: ["per member", "per month"],
    cta: "Start with Team",
    recommended: true,
    builds: "Personal",
    features: [
      { label: "Shared notebooks, comments and mentions" },
      { value: "20 GB", label: "of attachments a member" },
      { value: "90 days", label: "of version history" },
      { value: "5", label: "guests in each notebook" },
    ],
  },
  {
    id: "business",
    name: "Business",
    blurb: "For several teams, with admin controls and single sign-on.",
    monthly: 20,
    yearly: 192,
    unit: ["per member", "per month"],
    cta: "Start with Business",
    builds: "Team",
    features: [
      { label: "Single sign-on with SAML" },
      { label: "Admin roles and an audit log" },
      { value: "100 GB", label: "of attachments a member" },
      { label: "Version history with no limit" },
      { label: "Invoices paid by bank transfer" },
    ],
  },
];

const recommended = (plans.find((p) => p.recommended) ?? plans[0]) as Plan;

const euros = (value: number) =>
  new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency: "EUR",
    minimumFractionDigits: Number.isInteger(value) ? 0 : 2,
    maximumFractionDigits: 2,
  }).format(value);

/** What a year costs billed monthly, less what it costs billed yearly. */
const yearlySaving = (plan: Plan) => plan.monthly * 12 - plan.yearly;

/** "20%", or "16–20%" when the paid plans save different amounts: the range, never "up to". */
const savingRange = fewest === most ? `${most}%` : `${fewest}–${most}%`;

/** Each section's ids start with its own prefix, so two on one page do not collide. */
const IdPrefix = React.createContext("pricing");

const useIds = () => {
  const prefix = React.useContext(IdPrefix);
  return { title: `${prefix}-title`, plan: (id: PlanId) => `${prefix}-plan-${id}` };
};

/* ── The price: an odometer ─────────────────────────────────────────────────── */

const digits = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];

/** "€15" → { symbol: "€", number: "15" }: the symbol stays put, only the number rolls. */
function splitEuros(value: number) {
  const parts = new Intl.NumberFormat("en-GB", {
    style: "currency",
    currency: "EUR",
    minimumFractionDigits: Number.isInteger(value) ? 0 : 2,
    maximumFractionDigits: 2,
  }).formatToParts(value);
  return {
    symbol: parts.find((p) => p.type === "currency")?.value ?? "",
    number: parts
      .filter((p) => p.type !== "currency" && p.type !== "literal")
      .map((p) => p.value)
      .join(""),
  };
}

/**
 * A figure whose digits roll like an odometer when it changes: each place is a column of 0–9
 * that slides to its new digit, passing the ones between. The places are lined up from the right,
 * so units meet units; a place that appears or goes (€8 ↔ €10) grows or shrinks its 1ch slot.
 * Mono, tabular digits make every place the same width. The movement runs on `--duration-glide`,
 * which reduced motion sets to 0: the digits change in place. The roll is decoration over the
 * figure as text, which is what is read out. The currency sign is set small and high, like a
 * printed price, so the number carries the weight.
 */
function RollingPrice({ value, values }: { value: number; values: number[] }) {
  const { symbol, number } = splitEuros(value);
  // Every place any of the figures uses, so a place keeps its element (and transitions) on a switch.
  const width = Math.max(...values.map((v) => splitEuros(v).number.length));
  const padded = number.padStart(width, " ");
  // A place that has just gone keeps showing the digit it had while it shrinks away.
  const last = React.useRef(padded);
  React.useEffect(() => {
    last.current = padded;
  }, [padded]);

  return (
    <span className="inline-flex font-mono text-[52px] leading-none tracking-[-0.04em] text-foreground tabular-nums @3xl:text-[60px]">
      <span className="sr-only">{euros(value)}</span>
      {/* A place that comes or goes grows or shrinks its slot, so the unit beside it glides along. */}
      <span aria-hidden dir="ltr" className="inline-flex items-start">
        <span className="me-[0.08em] mt-[0.1em] text-[0.42em] tracking-normal text-muted-foreground">
          {symbol}
        </span>
        {[...padded].map((char, i) => {
          const shown = char !== " ";
          const digit = shown ? char : (last.current[i] ?? " ");
          if (!digits.includes(digit))
            return (
              <span key={i} className={shown ? undefined : "w-0 overflow-hidden"}>
                {digit === " " ? "" : digit}
              </span>
            );
          return (
            <span
              key={i}
              data-place=""
              className={`inline-block h-[1em] overflow-hidden transition-[width,opacity] duration-[var(--duration-glide),var(--duration-fade)] ease-(--ease) ${shown ? "w-[1ch] opacity-100" : "w-0 opacity-0"}`}
            >
              <span
                className="flex flex-col transition-[translate] duration-(--duration-glide) ease-(--ease)"
                style={{ translate: `0 ${-Number(digit)}em` }}
              >
                {digits.map((d) => (
                  <span key={d} className="block h-[1em] text-center">
                    {d}
                  </span>
                ))}
              </span>
            </span>
          );
        })}
      </span>
    </span>
  );
}

/* ── A plan's parts, shared by both layouts ─────────────────────────────────── */

function billingLine(plan: Plan, period: Period) {
  if (plan.monthly === 0) return "No card needed. Invite a team when you want one.";
  return period === "yearly"
    ? `${euros(plan.yearly)} billed once a year, ${euros(yearlySaving(plan))} less than monthly.`
    : `Billed each month. ${euros(plan.yearly)} a year if billed yearly.`;
}

function Price({ plan, period }: { plan: Plan; period: Period }) {
  const perMonth = period === "yearly" ? plan.yearly / 12 : plan.monthly;
  const billing = billingLine(plan, period);
  return (
    <div className="flex flex-col gap-3">
      <p className="m-0 flex items-end gap-3">
        <RollingPrice value={perMonth} values={[plan.monthly, plan.yearly / 12]} />
        <span className="mb-1 flex flex-col font-mono text-12 leading-4 text-muted-foreground">
          <span>{plan.unit[0]}</span>
          <span>{plan.unit[1]}</span>
        </span>
      </p>
      {/* The line under it only fades: it is read, not watched. */}
      <p
        key={billing}
        className="m-0 font-mono text-12 leading-relaxed text-muted-foreground tabular-nums transition-opacity duration-(--duration-fade) ease-(--ease) @3xl:min-h-[2lh] starting:opacity-0"
      >
        {billing}
      </p>
    </div>
  );
}

/** The plan's name, and on the recommended one a quiet mono "Recommended" in the foreground ink. */
function PlanTitle({ plan }: { plan: Plan }) {
  const ids = useIds();
  return (
    <div className="flex min-h-7 flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
      <CardTitle id={ids.plan(plan.id)} className="text-28 sm:text-28">
        {plan.name}
      </CardTitle>
      {plan.recommended && <Eyebrow className="m-0 text-foreground">Recommended</Eyebrow>}
    </div>
  );
}

/** The recommended plan's button is the one primary in view; the others are secondary. */
function PlanButton({ plan }: { plan: Plan }) {
  return (
    <Button
      variant={plan.recommended ? "primary" : "secondary"}
      nativeButton={false}
      render={<a href={`#start-${plan.id}`} />}
      className="w-full"
    >
      {plan.cta}
    </Button>
  );
}

/** What the plan adds: the plan it builds on said once, then each addition, amounts in mono. */
function PlanFeatures({ plan, className }: { plan: Plan; className?: string }) {
  return (
    <div className={`flex flex-col gap-4 ${className ?? ""}`}>
      <p className="m-0 text-sm text-muted-foreground">
        {plan.builds ? `Everything in ${plan.builds}, and` : "Includes"}
      </p>
      <ul aria-label={`What ${plan.name} includes`} className="m-0 flex list-none flex-col gap-3 p-0">
        {plan.features.map((feature) => (
          <li key={feature.label} className="flex items-start gap-3 text-sm leading-5 text-foreground-soft">
            <CheckIcon
              aria-hidden
              strokeWidth={1.75}
              className="mt-0.5 size-4 shrink-0 text-muted-foreground"
            />
            <span>
              {feature.value && (
                <>
                  <span className="font-mono text-13 text-foreground tabular-nums">{feature.value}</span>{" "}
                </>
              )}
              {feature.label}
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/* ── Comparison ────────────────────────────────────────────────────────────── */

/** `true` included, `false` not, or the amount for the plan. */
type Cell = boolean | string;

const comparison: { group: string; rows: { feature: string; cells: Record<PlanId, Cell> }[] }[] = [
  {
    group: "Notes",
    rows: [
      {
        feature: "Notes and notebooks",
        cells: { personal: "Unlimited", team: "Unlimited", business: "Unlimited" },
      },
      {
        feature: "Attachments",
        cells: { personal: "2 GB", team: "20 GB a member", business: "100 GB a member" },
      },
      { feature: "Version history", cells: { personal: "7 days", team: "90 days", business: "No limit" } },
      { feature: "Export to Markdown and PDF", cells: { personal: true, team: true, business: true } },
    ],
  },
  {
    group: "Working together",
    rows: [
      { feature: "Shared notebooks", cells: { personal: false, team: true, business: true } },
      { feature: "Comments and mentions", cells: { personal: false, team: true, business: true } },
      { feature: "Guests", cells: { personal: false, team: "5 a notebook", business: "No limit" } },
    ],
  },
  {
    group: "Admin and security",
    rows: [
      { feature: "Two-step sign-in", cells: { personal: true, team: true, business: true } },
      { feature: "Admin roles", cells: { personal: false, team: false, business: true } },
      { feature: "Audit log", cells: { personal: false, team: false, business: true } },
      { feature: "Single sign-on (SAML)", cells: { personal: false, team: false, business: true } },
      { feature: "Invoices by bank transfer", cells: { personal: false, team: false, business: true } },
    ],
  },
];

function CompareCell({ value }: { value: Cell }) {
  if (value === true)
    return (
      <>
        <CheckIcon aria-hidden strokeWidth={1.75} className="size-4 text-foreground" />
        <span className="sr-only">Included</span>
      </>
    );
  if (value === false)
    return (
      <>
        <span aria-hidden className="text-control-muted">
          —
        </span>
        <span className="sr-only">Not included</span>
      </>
    );
  return <span className="font-mono text-12 text-foreground tabular-nums">{value}</span>;
}

/** The recommended plan's column keeps the ground of its plan, all the way down. */
const band = "bg-foreground/[0.035] dark:bg-foreground/[0.05]";

/**
 * Every plan side by side. `columns` lays the table on the plans' own four-column grid, so each
 * plan's column runs straight down from its price; otherwise the feature column is wider.
 */
function Comparison({ variant, columns = false }: { variant: "card" | "plain"; columns?: boolean }) {
  return (
    <Table aria-label="Compare the plans" variant={variant} className={columns ? "table-fixed" : undefined}>
      <TableHeader>
        <TableRow>
          <TableHead className={columns ? "w-1/4" : "w-[34%] min-w-44"}>Feature</TableHead>
          {plans.map((plan) => (
            <TableHead
              key={plan.id}
              className={`${columns ? "w-1/4 px-6" : "min-w-32"} ${plan.recommended ? `${band} text-foreground` : ""}`}
            >
              {plan.name}
              {plan.recommended && <span className="sr-only">, recommended</span>}
            </TableHead>
          ))}
        </TableRow>
      </TableHeader>
      {comparison.map((section) => (
        <TableGroup key={section.group} collapsible={false}>
          <TableGroupHeader colSpan={plans.length + 1}>{section.group}</TableGroupHeader>
          {section.rows.map((row) => (
            <TableRow key={row.feature}>
              <TableHead className="font-normal text-foreground-soft">{row.feature}</TableHead>
              {plans.map((plan) => (
                <TableCell
                  key={plan.id}
                  className={`${columns ? "px-6" : ""} ${plan.recommended ? band : ""}`}
                >
                  <CompareCell value={row.cells[plan.id]} />
                </TableCell>
              ))}
            </TableRow>
          ))}
        </TableGroup>
      ))}
    </Table>
  );
}

/**
 * On a phone four columns do not fit: one plan at a time, picked from a segmented control that
 * opens on the recommended plan.
 */
function ComparisonOnePlan({ variant }: { variant: "card" | "plain" }) {
  const [shown, setShown] = React.useState<PlanId>(recommended.id);
  const plan = plans.find((p) => p.id === shown) ?? recommended;
  return (
    <div className="flex flex-col gap-4">
      <ToggleGroup
        aria-label="Plan to compare"
        value={[shown]}
        onValueChange={(value) => setShown((value[0] as PlanId) ?? shown)}
        className="w-full"
      >
        {plans.map((p) => (
          <ToggleGroupItem key={p.id} value={p.id}>
            {p.name}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <Table aria-label={`What ${plan.name} includes`} variant={variant}>
        <TableHeader>
          <TableRow>
            <TableHead>Feature</TableHead>
            <TableHead className="w-[40%]">{plan.name}</TableHead>
          </TableRow>
        </TableHeader>
        {comparison.map((section) => (
          <TableGroup key={section.group} collapsible={false}>
            <TableGroupHeader colSpan={2}>{section.group}</TableGroupHeader>
            {section.rows.map((row) => (
              <TableRow key={row.feature}>
                <TableHead className="font-normal whitespace-normal text-foreground-soft">
                  {row.feature}
                </TableHead>
                <TableCell>
                  <CompareCell value={row.cells[plan.id]} />
                </TableCell>
              </TableRow>
            ))}
          </TableGroup>
        ))}
      </Table>
    </div>
  );
}

function CompareSection({ variant, columns = false }: { variant: "card" | "plain"; columns?: boolean }) {
  return (
    <div className="flex flex-col gap-6">
      <h3 className="m-0 font-heading text-28 leading-[1.15] font-light tracking-[-0.02em]">
        Compare the plans
      </h3>
      <div className="hidden @2xl:block">
        <Comparison variant={variant} columns={columns} />
      </div>
      <div className="@2xl:hidden">
        <ComparisonOnePlan variant={variant} />
      </div>
      <p className="m-0 font-mono text-12 text-muted-foreground">
        Prices in euros, per member. Taxes are added at checkout.
      </p>
    </div>
  );
}

/* ── The section ───────────────────────────────────────────────────────────── */

function BillingPeriod({
  period,
  onPeriodChange,
}: {
  period: Period;
  onPeriodChange: (period: Period) => void;
}) {
  return (
    <ToggleGroup
      aria-label="Billing period"
      value={[period]}
      onValueChange={(value) => onPeriodChange((value[0] as Period) ?? period)}
    >
      <ToggleGroupItem value="monthly">Monthly</ToggleGroupItem>
      <ToggleGroupItem value="yearly" aria-label={`Yearly, ${savingRange} less`}>
        Yearly
        <span className="font-mono text-11 font-normal text-muted-foreground tabular-nums">
          −{savingRange}
        </span>
      </ToggleGroupItem>
    </ToggleGroup>
  );
}

function Headline() {
  const ids = useIds();
  return (
    <div className="flex max-w-xl flex-col gap-5">
      <Eyebrow>Pricing</Eyebrow>
      <TwoTone id={ids.title}>
        {"Free for your own notes."}
        {"Paid when your team joins."}
      </TwoTone>
      <Text tone="soft">
        Every plan has the same editor and the same apps. Pay per member, monthly or for a year at a time, and
        change plans whenever you need to.
      </Text>
    </div>
  );
}

/**
 * A plan as a card. Side by side, the three cards share their rows (a subgrid), so the names,
 * prices, buttons and lists line up across them whatever their copy. The recommended card is
 * the one dark object on a light page, its primary the one light button; on a dark page it is
 * lifted a step instead. No tint, no colour: a change of ground.
 */
function PlanCard({ plan, period }: { plan: Plan; period: Period }) {
  const ids = useIds();
  return (
    <Card
      render={<li />}
      aria-labelledby={ids.plan(plan.id)}
      data-recommended={plan.recommended ? "" : undefined}
      className={`min-w-0 gap-8 @3xl:row-span-4 @3xl:grid @3xl:grid-rows-subgrid @3xl:gap-y-8 ${
        plan.recommended
          ? // Light page: the one dark card. Dark page: theme-dark changes nothing there, so the card
            // is lifted instead: a lighter ground and a brighter edge, still no colour.
            "theme-dark [.dark_&]:[--control-surface:#363636]! [.dark_&]:[--field-edge:#7a7a7a]! [.dark_&]:[--field-surface:#282828]!"
          : ""
      }`}
    >
      <CardHeader>
        <PlanTitle plan={plan} />
        <CardDescription className="@3xl:min-h-[2lh]">{plan.blurb}</CardDescription>
      </CardHeader>
      <Price plan={plan} period={period} />
      <PlanButton plan={plan} />
      <PlanFeatures plan={plan} className="border-t border-border pt-6" />
    </Card>
  );
}

export function Pricing() {
  const [period, setPeriod] = React.useState<Period>("yearly");
  const prefix = React.useId();

  return (
    <IdPrefix value={prefix}>
      <section aria-labelledby={`${prefix}-title`} className="@container w-full max-w-6xl">
        <div className="flex flex-col gap-14">
          <div className="flex flex-col gap-8 @3xl:flex-row @3xl:items-end @3xl:justify-between">
            <Headline />
            <BillingPeriod period={period} onPeriodChange={setPeriod} />
          </div>
          <ul aria-label="Plans" className="m-0 grid list-none gap-4 p-0 @3xl:grid-cols-3">
            {plans.map((plan) => (
              <PlanCard key={plan.id} plan={plan} period={period} />
            ))}
          </ul>
          <CompareSection variant="card" />
        </div>
      </section>
    </IdPrefix>
  );
}
```

A pricing section for a fictional notes app: a billing toggle with the yearly saving, three plan cards whose rows line up, and a comparison table under hairline bands. Prices are large Licht Mono figures with a small raised euro sign and a two-line mono unit; each plan's list names the plan it builds on.

## Usage

```tsx
import { Button, Card, CardHeader, CardTitle, Eyebrow, Table, ToggleGroup, ToggleGroupItem } from "@zonsh/ui";

const [period, setPeriod] = React.useState<"monthly" | "yearly">("yearly");

// The recommended card: the one dark object on a light page. On a dark page `theme-dark` alone
// changes nothing, so the card is lifted a step instead: a lighter ground and a brighter edge.
const recommended =
  "theme-dark [.dark_&]:[--control-surface:#363636]! [.dark_&]:[--field-edge:#7a7a7a]! [.dark_&]:[--field-surface:#282828]!";

<ToggleGroup aria-label="Billing period" value={[period]} onValueChange={(v) => setPeriod(v[0] ?? period)}>
  <ToggleGroupItem value="monthly">Monthly</ToggleGroupItem>
  <ToggleGroupItem value="yearly" aria-label="Yearly, 20% less">
    Yearly <span className="font-mono text-[11px] text-muted-foreground">−20%</span>
  </ToggleGroupItem>
</ToggleGroup>;

<ul className="grid gap-4 @3xl:grid-cols-3">
  {plans.map((plan) => (
    // Each card takes four rows of the list's grid, so the parts line up across the cards.
    <Card
      key={plan.id}
      render={<li />}
      className={`@3xl:row-span-4 @3xl:grid @3xl:grid-rows-subgrid ${plan.recommended ? recommended : ""}`}
    >
      <CardHeader>
        <CardTitle>{plan.name}</CardTitle>
        {plan.recommended && <Eyebrow className="text-foreground">Recommended</Eyebrow>}
      </CardHeader>
      <p className="font-mono text-[60px] tabular-nums">
        {euros(period === "yearly" ? plan.yearly / 12 : plan.monthly)}
      </p>
      <Button variant={plan.recommended ? "primary" : "secondary"}>{plan.cta}</Button>
    </Card>
  ))}
</ul>;
```

- `ToggleGroup` — the billing period.
- `Card` with `grid-rows-subgrid` — rows line up across plans.
- `Button variant` — primary only on the recommended plan.

Adapt the `plans` data and keep the saving computed (`plan.monthly * 12 - plan.yearly`), rounded down, as a range ("16–20%"), never "up to".

The recommended plan is the one dark card on a light page; on a dark page (where `theme-dark` changes nothing) it takes a lighter ground and edge. Its comparison column keeps a faint ground.

Switching the period rolls prices like an odometer, place by place from the right; a place that appears or goes (€8 ↔ €10) grows or shrinks its slot, and a price the same in both doesn't move. Under reduced motion digits change in place.

## When to use

- A product with a few plans: its pricing page, or the pricing section of its home page.
- One paid plan: drop the cards for a short section with the price, what it includes and one button.
- Over four plans or usage-based prices: lead with the comparison table or a calculator.

## Examples

### Without cards

The plans on four hairline-divided columns instead of cards; the recommended column's faint ground runs on down through the comparison table, and the plans stack on a phone. For a page where boxes would be the loudest thing.

```tsx
import { Button, CardTitle, Eyebrow, Table, TableCell, TableGroup, TableGroupHeader, TableHead, TableHeader, TableRow, Text, ToggleGroup, ToggleGroupItem, TwoTone } from "@zonsh/ui";
import { CheckIcon } from "lucide-react";
import * as React from "react";

// Period, PlanId, Feature, Plan, plans, recommended, euros, yearlySaving, savingRange, IdPrefix, useIds, digits, splitEuros, RollingPrice, billingLine, Price, PlanTitle, PlanButton, PlanFeatures, Cell, comparison, CompareCell, band, Comparison, ComparisonOnePlan, CompareSection, BillingPeriod, Headline: as in the first example on this page that uses them.

/**
 * A plan as a column on the page: a hairline above it and between it and the next. The
 * recommended column stands on a faint ground under a foreground rule, and the comparison below
 * continues that ground down the same column.
 */
function PlanColumn({ plan, period }: { plan: Plan; period: Period }) {
  const ids = useIds();
  return (
    <li
      aria-labelledby={ids.plan(plan.id)}
      data-recommended={plan.recommended ? "" : undefined}
      className={`flex min-w-0 flex-col gap-8 border-t py-8 @3xl:row-span-4 @3xl:grid @3xl:grid-rows-subgrid @3xl:border-s @3xl:px-6 @3xl:pb-10 ${
        plan.recommended
          ? // Muted text is a step darker on the band, so it still reads at 4.5:1 there.
            `border-t-foreground px-5 ${band} [--muted-foreground:oklch(0.5_0_0)] @3xl:border-s-border/60 dark:[--muted-foreground:oklch(0.7_0_0)]`
          : "border-border/60"
      }`}
    >
      <div className="flex flex-col gap-2">
        <PlanTitle plan={plan} />
        <p className="m-0 text-sm leading-relaxed text-muted-foreground @3xl:min-h-[2lh]">{plan.blurb}</p>
      </div>
      <Price plan={plan} period={period} />
      <PlanButton plan={plan} />
      <PlanFeatures plan={plan} />
    </li>
  );
}

/**
 * The same plans without cards: on a wide page a four-column grid, the billing period in the
 * first column and a plan in each of the others, then the comparison on the same columns.
 */
export function Columns() {
  const [period, setPeriod] = React.useState<Period>("yearly");
  const prefix = React.useId();

  return (
    <IdPrefix value={prefix}>
      <section aria-labelledby={`${prefix}-title`} className="@container w-full max-w-6xl">
        <div className="flex flex-col gap-14">
          <Headline />
          <div className="grid @3xl:grid-cols-4">
            <div className="flex flex-col items-start gap-3 border-t border-border/60 py-8 @3xl:pe-6">
              <Eyebrow className="m-0">Billing</Eyebrow>
              <BillingPeriod period={period} onPeriodChange={setPeriod} />
              <p className="m-0 max-w-[30ch] font-mono text-12 leading-relaxed text-muted-foreground">
                Billed yearly, the paid plans cost {savingRange} less. Prices per member, in euros.
              </p>
            </div>
            <ul
              aria-label="Plans"
              className="m-0 grid list-none p-0 @3xl:col-span-3 @3xl:grid-cols-3 @3xl:grid-rows-[auto_auto_auto_1fr]"
            >
              {plans.map((plan) => (
                <PlanColumn key={plan.id} plan={plan} period={period} />
              ))}
            </ul>
          </div>
          <CompareSection variant="plain" columns />
        </div>
      </section>
    </IdPrefix>
  );
}
```

## The parts

| Part                         | Page         | Job                                                                      |
| ---------------------------- | ------------ | ------------------------------------------------------------------------ |
| `Eyebrow`, `TwoTone`, `Text` | Typography   | The section's label, two-line headline and how billing works             |
| `ToggleGroup`                | Toggle Group | The billing period, and on a phone the plan the comparison shows         |
| `Card`                       | Cards        | Each plan: an object people compare, at 20px; a hairline column without |
| `Eyebrow`                    | Typography   | "Recommended" beside one plan's name, in mono                            |
| `Button`                     | Button       | The recommended plan's primary; secondary for the others                 |
| `Table`, `TableGroup`        | Table        | The comparison: features grouped under bands, each feature its row's header, checks and amounts in mono |

## Brand rules

- **Do** keep one primary in view, the recommended plan's; keep the page's other primaries a screenful away.
- **Do** name the outcome on the buttons: "Start with Team", not "Buy" or "Select".
- **Do** compute savings and say what against ("less than paying monthly").
- **Do** set prices in tabular Licht Mono.
- **Do** mark the recommended plan by ground (the dark card, the faint column) and the one primary; a quiet mono "Recommended" names it.
- **Do** line the plans' parts up in rows.
- **Don't** invent customers, logos, testimonials or claims ("trusted by 10,000 teams"); what the plan includes is the argument.
- **Don't** colour, glow or enlarge the recommended plan.
- **Don't** strike through a "was" price never charged.

## Accessibility

- The billing period is a `ToggleGroup` named "Billing period"; the pressed segment is announced ("Yearly, 20% less"), and arrow keys move between the two.
- On a narrow screen the comparison shows one plan at a time, picked in a `ToggleGroup` named "Plan to compare" that opens on the recommended plan; the table is named for that plan.
- Each plan is a list item named by its title, its features in a list named "What Team includes".
- In the comparison, a check reads "Included" and a dash "Not included"; amounts are text. Each feature is its row's header (`<th scope="row">` via a `TableHead` in the row), and each group band heads the rows under it.
- Prices are text and change without moving focus; rolling digits are hidden, the figure read. The recommended column reads "Team, recommended".
