# Cards

```tsx
import { Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "@zonsh/ui";
import { ArrowRightIcon } from "lucide-react";

export function ObjectCard() {
  return (
    <Card render={<article />} className="max-w-md">
      <CardHeader>
        <CardTitle>Typography basics</CardTitle>
        <CardDescription>Six short lessons on choosing and pairing typefaces.</CardDescription>
      </CardHeader>
      <CardContent>
        Learn how to set a readable line length, build a type scale and pair a serif with a sans. Each lesson
        takes about ten minutes and ends with a small exercise you can check yourself.
      </CardContent>
      <CardFooter>
        <Button>
          Start course
          <ArrowRightIcon className="rtl:-scale-x-100" />
        </Button>
      </CardFooter>
    </Card>
  );
}
```

A `Card` is an object with its own padding, a 20px radius and the one soft shadow; its footer holds one primary at most. `variant` gives three kinds, in the order to reach for them:

1. **`plain` — no box.** A top hairline and whitespace. The default way to group content.
2. **`region` — a part of the page** (a section panel, a specimen sheet, a cover): the `surface-container` material with **square** corners, no shadow.
3. **`card` — an object** _on_ the page (a quote, a pricing option, a form panel): the same material, a 20px radius, 24/32/40px padding and `0 4px 16px #0000000a`, the only drop shadow in the system.

## Usage

```tsx
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@zonsh/ui";

<Card>
  <CardHeader>
    <CardTitle>Typography basics</CardTitle>
    <CardDescription>Six short lessons on choosing and pairing typefaces.</CardDescription>
  </CardHeader>
  <CardContent>…</CardContent>
</Card>;

<Card variant="region" render={<section />}>…</Card>;

<Card variant="plain">…</Card>;
```

The props you'll reach for: `variant`, `render` (`<article />`, `<section />`), and `[--card-padding:0]` for full-bleed contents.

## When to use

| Ask, in this order                               | If yes   | It looks like                                      |
| ------------------------------------------------ | -------- | -------------------------------------------------- |
| Would a hairline rule and whitespace do?         | `plain`  | a top rule and space — no box                      |
| Is it a part _of_ the page — a section, a sheet? | `region` | the material, square, no shadow                    |
| Is it a thing _on_ the page — a quote, a form?   | `card`   | the material, 20px, its own padding, a soft shadow |

Could it be picked up and moved elsewhere on its own? A quote, a pricing card, a data table could — `card`. A section panel or page cover could not — `region`. When unsure, prefer a region. For features and steps in a grid, `FeatureList` adds a mono index and an icon to `plain`. A card holding inputs shares their `--field-edge` border.

## Examples

### Kinds

The same content as each kind.

```tsx
import { Card, CardDescription, CardHeader, CardTitle } from "@zonsh/ui";

const kinds = [
  { variant: "card", caption: "card · an object on the page" },
  { variant: "region", caption: "region · a part of the page" },
  { variant: "plain", caption: "plain · no box, a hairline" },
] as const;

/** The same content as each kind of card. */
export function Kinds() {
  return (
    // Columns by the room the example has, not the window: one per row in a narrow frame.
    <div className="@container w-full max-w-5xl">
      <div className="grid gap-6 @2xl:grid-cols-3">
        {kinds.map((k) => (
          <figure key={k.variant} className="m-0 flex flex-col gap-3">
            <figcaption className="eyebrow">{k.caption}</figcaption>
            <Card variant={k.variant} className="flex-1">
              <CardHeader>
                <CardTitle>Shared folders</CardTitle>
                <CardDescription>
                  Invite people to a folder and decide who can edit and who can only read.
                </CardDescription>
              </CardHeader>
            </Card>
          </figure>
        ))}
      </div>
    </div>
  );
}
```

### Form panel

```tsx
import { Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Field, FieldLabel, Input } from "@zonsh/ui";

export function FormPanel() {
  return (
    <Card className="max-w-md">
      <CardHeader>
        <CardTitle>New project</CardTitle>
        <CardDescription>Give it a name now; you can change it later.</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <Field>
          <FieldLabel>Project name</FieldLabel>
          <Input placeholder="my-app" />
        </Field>
      </CardContent>
      <CardFooter>
        <Button>Create project</Button>
      </CardFooter>
    </Card>
  );
}
```

## Props

| Prop               | Type                                                                                                 | Default  |
| ------------------ | ---------------------------------------------------------------------------------------------------- | -------- |
| `Card.variant`     | `"card" \| "region" \| "plain"`                                                                  | `"card"` |
| `Card.render`      | `ReactElement` — e.g. `<article />`, `<section />`                                                   | `<div>`  |
| `CardTitle.render` | `ReactElement` — another heading level                                                               | `<h3>`   |

`CardHeader`, `CardDescription`, `CardContent` and `CardFooter` are plain elements; all forward props. Padding comes from `--card-padding`: set `[--card-padding:0]` for full bleed, never `p-0`. Data attributes: `data-slot="card"` with `data-variant`.

## Brand rules

- **Do** default to a hairline and whitespace (`plain`); box only when the thing is an object or a part of the page.
- **Do** let the card own its padding — never pad a `Card` at the call site.
- **Don't** round a part of the page or give it a shadow — it would look detachable. It is a `region`.
- **Don't** put `plain` cards inside a card, or "upgrade" a `plain` group to a `card`.
- **Don't** use `--border` for a card's edge; it is `--field-edge`, like the inputs inside it.
- **Don't** make a whole card hoverable with a flat fill. Link its title, or use the raised material.

## Accessibility

- Give a standalone card a `CardTitle`, and render self-contained content as `<article>`.
- Render a `region` as `<section>` with a heading, so it appears in the outline.

---

- Import: `import { Card, CardHeader, CardTitle, CardDescription, CardContent, CardFooter } from "@zonsh/ui"`
- Source: `packages/ui/src/components/card.tsx`
