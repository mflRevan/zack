# Typography

```tsx
import { Display, Eyebrow, Lead } from "@zonsh/ui";

export function Hero() {
  return (
    <div className="flex max-w-4xl flex-col gap-6">
      <Eyebrow>zon.sh</Eyebrow>
      <Display>Less noise. More signal.</Display>
      <Lead>
        A quiet corner of the internet, built and kept by malik — a typeface, a gallery and the components
        this page is made of.
      </Lead>
    </div>
  );
}
```

Three faces, one job each: **Licht** (Light 300 only) for headlines, **Licht Sans** for reading, controls and navigation, **Licht Mono** for labels, numbers, indices and the wordmark. Hierarchy comes from scale and whitespace, never weight.

## Usage

```tsx
import { Display, Eyebrow, Lead } from "@zonsh/ui";

<Eyebrow>zon.sh</Eyebrow>
<Display>Less noise. More signal.</Display>
<Lead>Quiet, precise components for interfaces of any kind — documented once, for people and agents.</Lead>
```

- `level` — `Heading`'s tag and size, 2–4.
- `as` — another element, same size.
- `tone` — `Text`'s ink: default, soft, muted.

## The scale

| Role        | Component           | Face       | Size                         | Line height | Tracking |
| ----------- | ------------------- | ---------- | ---------------------------- | ----------- | -------- |
| Hero        | `Display`           | Licht 300  | 48px → 60px `sm` → 72px `md` | 1.03        | -0.02em  |
| Section     | `Heading level={2}` | Licht 300  | 30px → 36px `sm` → 48px `md` | 1.1 → 1.05  | -0.02em  |
| App page    | `PageHeader`        | Licht 300  | 30px → 36px `sm`             | 1.08 → 1.06 | -0.02em  |
| Sub-section | `Heading level={3}` | Licht 300  | 24px → 28px `md`             | 1.15 → 1.1  | -0.02em  |
| Group title | `Heading level={4}` | Licht 300  | 20px                         | 1.25        | -0.02em  |
| Lead        | `Lead`              | Licht Sans      | 18px → 20px `md`, max 60ch   | 1.55        | —        |
| Body        | `Text`              | Licht Sans      | 17px (`sm`: 15px)            | 1.6         | —        |
| Label       | `Eyebrow`           | Licht Mono | 12px, uppercase              | 1.4         | 0.18em   |
| Index       | `Index`             | Licht Mono | 12px, tabular figures        | 1.4         | 0.08em   |

```tsx
import { Display, Eyebrow, Heading, Lead, Mono, Text } from "@zonsh/ui";

export function Scale() {
  const rows = [
    { label: "Hero · 48–72 / 1.03", node: <Display as="p">More signal</Display> },
    { label: "Section · 30–48 / 1.05–1.1", node: <Heading as="p">Components for people and agents</Heading> },
    {
      label: "Sub-section · 24–28",
      node: (
        <Heading level={3} as="p">
          Accessible by default
        </Heading>
      ),
    },
    {
      label: "Group · 20",
      node: (
        <Heading level={4} as="p">
          Documented once, read everywhere
        </Heading>
      ),
    },
    {
      label: "Lead · 18–20 / 1.55",
      node: <Lead>Quiet, precise components for interfaces of any kind.</Lead>,
    },
    {
      label: "Body · 17 / 1.6",
      node: <Text>Install the package and import the components you need.</Text>,
    },
    { label: "Label · 12 mono", node: <Eyebrow>Components</Eyebrow> },
  ];
  return (
    <div className="@container flex w-full flex-col">
      {rows.map((row) => (
        <div
          key={row.label}
          className="grid gap-2 border-t border-border/70 py-6 first:border-t-0 first:pt-0 @2xl:grid-cols-[200px_1fr] @2xl:gap-8"
        >
          <Mono className="pt-1 text-[12px] text-muted-foreground">{row.label}</Mono>
          {row.node}
        </div>
      ))}
    </div>
  );
}
```

## When to use

- `Display` — the page's one statement, its `h1`.
- `Heading` — section and sub-section titles.
- `PageHeader` — an app screen's title block with actions; not for marketing pages.
- `TwoTone` — two parallel phrases, the second muted.
- `Eyebrow` — a short label above a heading.
- `Lead` — the paragraph introducing a Display or section.
- `Text` — every other paragraph.
- `Mono` — inline file names, commands, identifiers.
- `Index` — aligned step numbers: "01", "02".
- `Prose` — Markdown or CMS output.

## Examples

### Section intro

`Heading` and `Text` in three tones.

```tsx
import { Eyebrow, Heading, Text } from "@zonsh/ui";

export function SectionIntro() {
  return (
    <div className="flex max-w-2xl flex-col gap-4">
      <Eyebrow>How it is built</Eyebrow>
      <Heading>Familiar behaviour, a material of its own.</Heading>
      <Text>
        Every component wraps a Base UI primitive, so focus, keyboard and screen readers work the way the
        platform expects, and dresses it in the zon material.
      </Text>
      <Text tone="soft">
        Each one is documented once, in Markdown with live examples, and that single source feeds the docs,
        the package and the files agents read.
      </Text>
      <Text tone="muted" size="sm">
        Install it from npm as @zonsh/ui, with React 19 and Tailwind CSS 4.
      </Text>
    </div>
  );
}
```

### App page header

`PageHeader`: eyebrow, `h1` at 30/36px so content starts high, a line, and actions (one primary at most) that wrap when narrow. Lower sections take `Heading level={3}` or `{4}`, never hand-copied `font-heading text-[36px] …`.

```tsx
import { Button, Heading, PageHeader, Text } from "@zonsh/ui";
import { DownloadIcon, PlusIcon } from "lucide-react";

export function AppPageHeader() {
  return (
    <div className="flex w-full max-w-4xl flex-col gap-10">
      <PageHeader
        eyebrow="Invoices"
        title="November 2026"
        description="Twelve invoices, three of them still open. Sent invoices can be changed until they are paid."
        actions={
          <>
            <Button variant="secondary">
              <DownloadIcon />
              Export
            </Button>
            <Button>
              <PlusIcon />
              New invoice
            </Button>
          </>
        }
      />
      <section aria-labelledby="open-invoices" className="flex flex-col gap-2 pt-6 hairline">
        <Heading level={4} id="open-invoices" as="h2">
          Open
        </Heading>
        <Text size="sm" tone="muted">
          A section inside the page takes a smaller Heading under a hairline.
        </Text>
      </section>
    </div>
  );
}
```

### Two tone headline

Each child is a line; lines after the first are muted.

```tsx
import { TwoTone } from "@zonsh/ui";

export function TwoToneHeadline() {
  return (
    <div className="flex flex-col gap-12">
      <TwoTone>
        <span>Less noise.</span>
        <span>More signal.</span>
      </TwoTone>
      <TwoTone size="display" as="p">
        <span>Fewer settings.</span>
        <span>Better defaults.</span>
      </TwoTone>
    </div>
  );
}
```

### Steps

`Index` keeps the figures aligned.

```tsx
import { Heading, Index, Text } from "@zonsh/ui";

export function Steps() {
  const steps = [
    ["Draft", "Write the article in one go, without stopping to fix every sentence."],
    ["Edit", "Read it aloud, cut what repeats and check every fact and name."],
    ["Review", "Share a preview link and collect comments in one place."],
    ["Publish", "Schedule it, or send it out now, and update it later if you need to."],
  ] as const;
  return (
    <ol className="flex max-w-2xl flex-col">
      {steps.map(([title, body], i) => (
        <li key={title} className="grid grid-cols-[48px_1fr] gap-4 border-t border-border/70 py-6">
          <Index n={i + 1} className="pt-1.5" />
          <div className="flex flex-col gap-1">
            <Heading level={4} as="h3">
              {title}
            </Heading>
            <Text tone="soft">{body}</Text>
          </div>
        </li>
      ))}
    </ol>
  );
}
```

### German

A word longer than the line (a compound, a URL) breaks instead of overflowing.

```tsx
import { Display, Eyebrow, Text, TwoTone } from "@zonsh/ui";

export function German() {
  return (
    <div className="flex max-w-3xl flex-col gap-6">
      <Eyebrow>zon.sh</Eyebrow>
      <Display as="h2">Ein ruhiger Ort im Internet.</Display>
      <TwoTone>
        <span>Weniger Rauschen.</span>
        <span>Mehr Signal.</span>
      </TwoTone>
      <Text tone="soft">
        Eine Schrift, eine Galerie und die Komponenten, aus denen diese Seite gebaut ist.
      </Text>
    </div>
  );
}
```

### Rich text

Licht h2/h3, 17/1.6 paragraphs, mono list markers, underlined links, inline code, a hairline blockquote.

```tsx
import { Prose } from "@zonsh/ui";

export function RichText() {
  return (
    <Prose>
      <h2>How a component is made</h2>
      <p>
        A component starts from a Base UI primitive, which already handles focus, keyboard and the
        accessibility tree. What it adds is the look: the material, the type and the motion.
      </p>
      <ul>
        <li>
          Every part carries a <code>data-slot</code>, so it can be styled from outside.
        </li>
        <li>Classes are composed so a consumer's own classes always win.</li>
        <li>Motion follows the system's ease, and stops under reduced motion.</li>
      </ul>
      <h3>What you get</h3>
      <p>
        A component that looks like the rest of zon/ui and behaves like the platform. Read more in{" "}
        <a href="#authoring">the authoring guide</a>.
      </p>
      <blockquote>
        <p>Less noise. More signal.</p>
      </blockquote>
      <ol>
        <li>Wrap the primitive</li>
        <li>Write the docs and examples</li>
        <li>Regenerate the agent files</li>
      </ol>
    </Prose>
  );
}
```

## Props

| Component                 | Prop    | Type                                                     | Default     |
| ------------------------- | ------- | -------------------------------------------------------- | ----------- |
| `Display`                 | `as`    | `"h1" \| "h2" \| "h3" \| "h4" \| "p" \| "div" \| "span"` | `"h1"`      |
| `Heading`                 | `level` | `2 \| 3 \| 4` — sets the tag and the size                | `2`         |
| `Heading`                 | `as`    | tag override, keeps the level's size                     | `h{level}`  |
| `PageHeader`              | `title`       | `ReactNode` — the title, Licht 30/36px                      | —           |
| `PageHeader`              | `eyebrow`     | `ReactNode` — mono label above the title                    | —           |
| `PageHeader`              | `description` | `ReactNode` — a line or two under it, softer foreground     | —           |
| `PageHeader`              | `actions`     | `ReactNode` — buttons at the end of the row                 | —           |
| `PageHeader`              | `as`          | `"h1" \| "h2"` — the title's element                         | `"h1"`      |
| `PageHeader`              | `titleId`     | `string` — id on the title, for `aria-labelledby`           | —           |
| `TwoTone`                 | `size`  | `"section" \| "display"`                                 | `"section"` |
| `TwoTone`                 | `as`    | tag                                                      | `"h2"`      |
| `Text`                    | `tone`  | `"default" \| "soft" \| "muted"`                         | `"default"` |
| `Text`                    | `size`  | `"base" \| "sm"`                                         | `"base"`    |
| `Index`                   | `n`     | `number` — zero-padded to two digits                     | —           |
| `Eyebrow`, `Lead`, `Text` | `as`    | `"p" \| "div" \| "span"`                                 | `"p"`       |
| `Mono`                    | `as`    | `"span" \| "code" \| "samp"`                             | `"span"`    |
| `Prose`                   | `as`    | `"div" \| "article" \| "section"`                        | `"div"`     |

Other HTML attributes are forwarded; `className` merges. `PageHeader` renders a `<header>` with slots (`page-header-title`, `page-header-description`, `page-header-actions`). Data attributes: `data-slot`, plus `data-level` (Heading), `data-tone` / `data-size` (Text), `data-size` (TwoTone).

## Brand rules

- **Do** use mixed-case headlines; all caps only via Eyebrow.
- **Do** keep long copy in Licht Sans (`Text`, `Lead`).
- **Do** preserve German characters: Ä Ö Ü ä ö ü ß.
- **Don't** add any weight utility to Licht: headlines are Light (300) only, and one would override the 300 that `font-heading`, `display` and headings set.
- **Don't** set the wordmark or eyebrows in Licht; they are mono.
- **Don't** use `tone="muted"` for text people must read.
- **Don't** skip heading levels for a size; use `as`.

## Accessibility

- `Display` is an `h1`, `Heading` `h2`–`h4`: the outline follows the visual hierarchy.
- `TwoTone` is one heading, read as one sentence.
- `Eyebrow` uppercases with CSS; write labels in normal case.
- A `<pre>` in `Prose` wider than the column scrolls sideways and becomes a tab stop (unless it has its own `tabindex`), also for HTML set on Prose and blocks added later.
- Check muted ink's contrast at its final size, especially over imagery or texture.

---

- Import: `import { Display, Heading, TwoTone, PageHeader, Eyebrow, Lead, Text, Mono } from "@zonsh/ui"`
- Source: `packages/ui/src/components/typography.tsx`
