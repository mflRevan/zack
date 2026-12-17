# Rating

```tsx
import { Field, FieldLabel, Rating } from "@zonsh/ui";

export function Basic() {
  return (
    <Field name="delivery">
      <FieldLabel>How was the delivery?</FieldLabel>
      <Rating defaultValue={4} />
    </Field>
  );
}
```

Stars in the ink — outlines in `--control-muted`, filled in `--foreground`, softer ink under the pointer — in a row as tall as a control (30, 38 or 46px). Underneath is a Base UI radio group, one radio per star (two with `allowHalf`), so keyboard, forms and `Field` work as usual.

## Usage

```tsx
import { Field, FieldLabel, Rating } from "@zonsh/ui";

<Field name="delivery">
  <FieldLabel>How was the delivery?</FieldLabel>
  <Rating defaultValue={4} />
</Field>;
```

- `value` / `defaultValue`, `onValueChange` — a number, or `null` for not rated.
- `readOnly` — a picture of any score.
- `allowHalf` — half stars.

## When to use

- A score given on a feeling: a delivery, a recipe, a support conversation. `readOnly` shows one: an average, a review's score.
- A precise number is a `NumberField` or `Slider`; a yes/no a `Switch`; named options ("Too easy, Just right") a `RadioGroup` or `ToggleGroup`.

## Examples

### Half stars

Each star is two choices; arrows step by a half. On touch a finger can slide along the row and sets the rating where it lifts. A dense (`sm`) rating spaces its stars to 24px targets on touch.

```tsx
import { Field, FieldLabel, Rating } from "@zonsh/ui";
import * as React from "react";

export function Halves() {
  const [value, setValue] = React.useState<number | null>(3.5);
  return (
    <Field name="difficulty" className="items-start">
      <FieldLabel>How hard was the course?</FieldLabel>
      <div className="flex items-center gap-3">
        <Rating allowHalf value={value} onValueChange={setValue} />
        <span className="font-mono text-xs text-muted-foreground tabular-nums">
          {value == null ? "Not rated" : `${value} / 5`}
        </span>
      </div>
    </Field>
  );
}
```

### Clearable

Picking the current rating again clears it, as do Backspace and Delete.

```tsx
import { Field, FieldDescription, FieldLabel, Rating } from "@zonsh/ui";
import * as React from "react";

export function Clearable() {
  const [value, setValue] = React.useState<number | null>(2);
  return (
    <Field name="recipe" className="items-start">
      <FieldLabel>Rate this recipe</FieldLabel>
      <Rating clearable value={value} onValueChange={setValue} />
      <FieldDescription>
        {value == null ? "No rating yet." : "Pick the same star again, or press Backspace, to clear it."}
      </FieldDescription>
    </Field>
  );
}
```

### Read-only

Any score — 3.7 fills most of the fourth star — read out as "3.7 out of 5". Put the review count beside an average.

```tsx
import { Rating } from "@zonsh/ui";

const reviews = [
  { title: "Ceramic mug", rating: 4.5, count: 38 },
  { title: "Linen tote bag", rating: 3.7, count: 12 },
  { title: "Desk lamp", rating: 5, count: 1 },
];

export function ReadOnly() {
  return (
    <ul className="m-0 flex w-full max-w-sm list-none flex-col p-0">
      {reviews.map((product) => (
        <li
          key={product.title}
          className="flex items-center justify-between gap-4 border-t border-border/60 py-2 last:border-b"
        >
          <span className="text-sm text-foreground">{product.title}</span>
          <span className="flex items-center gap-2">
            <Rating readOnly size="sm" value={product.rating} />
            <span className="font-mono text-xs text-muted-foreground tabular-nums">
              {product.rating} · {product.count} {product.count === 1 ? "review" : "reviews"}
            </span>
          </span>
        </li>
      ))}
    </ul>
  );
}
```

### Sizes

`sm` 30px / 16px stars, `default` 38px / 20px, `lg` 46px / 24px.

```tsx
import { Rating } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex flex-col items-start gap-4">
      <Rating size="sm" defaultValue={3} aria-label="Small" />
      <Rating defaultValue={3} aria-label="Default" />
      <Rating size="lg" defaultValue={3} aria-label="Large" />
    </div>
  );
}
```

### In a form

It submits its number under the `Field`'s name; `required` blocks an empty submit, turning the empty stars red with a `FieldError`. Reset restores it.

```tsx
import { Button, Field, FieldError, FieldLabel, Form, FormActions, Rating, Textarea } from "@zonsh/ui";
import * as React from "react";

export function InForm() {
  const [sent, setSent] = React.useState<string | null>(null);
  return (
    <Form
      className="w-full max-w-md"
      onFormSubmit={(values) => setSent(`${values.stars} out of 5`)}
      onReset={() => setSent(null)}
    >
      <Field name="stars">
        <FieldLabel>Your rating</FieldLabel>
        <Rating required />
        <FieldError match="valueMissing">Pick from one to five stars.</FieldError>
      </Field>
      <Field name="review">
        <FieldLabel>What stood out?</FieldLabel>
        <Textarea placeholder="The handle stays cool, the glaze has a small chip on the rim…" />
      </Field>
      <FormActions align="between">
        <Button type="reset" variant="ghost">
          Clear
        </Button>
        <Button type="submit">Post review</Button>
      </FormActions>
      {sent && (
        <p role="status" className="m-0 text-sm text-foreground-soft">
          Posted: {sent}.
        </p>
      )}
    </Form>
  );
}
```

### Another icon

`icon` takes any lucide icon; change `labels.item` to match.

```tsx
import { Field, FieldLabel, Rating } from "@zonsh/ui";
import { HeartIcon } from "lucide-react";

export function Icon() {
  return (
    <Field name="favourite">
      <FieldLabel>How much did you enjoy the walk?</FieldLabel>
      <Rating max={3} defaultValue={2} icon={<HeartIcon />} labels={{ item: (value) => `${value} of 3` }} />
    </Field>
  );
}
```

### Disabled

```tsx
import { Field, FieldLabel, Rating } from "@zonsh/ui";

export function Disabled() {
  return (
    <Field name="locked" disabled>
      <FieldLabel>Rating (closed after 30 days)</FieldLabel>
      <Rating defaultValue={4} />
    </Field>
  );
}
```

## Props

| Prop                                   | Type                                                   | Default        |
| -------------------------------------- | ------------------------------------------------------ | -------------- |
| `value` / `defaultValue`               | `number \| null`                                       | — / `null`     |
| `onValueChange`                        | `(value: number \| null) => void`                      | —              |
| `max`                                  | `number` — how many stars                              | `5`            |
| `allowHalf`                            | `boolean`                                              | `false`        |
| `clearable`                            | `boolean`                                              | `false`        |
| `readOnly`                             | `boolean` — a picture of the score                     | `false`        |
| `size`                                 | `"sm" \| "default" \| "lg"`                            | `"default"`    |
| `icon`                                 | a lucide icon element                                  | `<StarIcon />` |
| `name`, `required`, `disabled`, `form` | as on a `RadioGroup`; `name` defaults to the `Field`'s | —              |
| `labels`                               | `Partial<RatingMessages>`                              | English        |

Other `RadioGroup` props are forwarded. Data attributes: `data-size`, and the Field's `data-invalid`, `data-disabled`, `data-touched` … Names ("1 star", "4.5 out of 5", "Not rated") come from `messages.rating` or `labels`, with numbers in the locale.

## Brand rules

- **Do** keep the stars in the ink: a rating is a value, not a status. No yellow, no green for five.
- **Do** label it with the question ("How was the delivery?"), not "Rating".
- **Do** show the count next to an average.
- **Don't** invent reviews or averages to fill a product page.
- **Don't** add a confirm step: picking a star is the answer.

## Accessibility

- A `radiogroup` named by the `FieldLabel` (or `aria-label`), with a `radio` per star: "1 star" … "5 stars" ("0.5 stars" … with halves).
- The focused star has the 2px outline; invalid is red stars plus the `FieldError` text.
- Read-only, it is one `img` named "4.5 out of 5" or "Not rated", so a product list reads a line each.

### Keyboard

| Key                | What it does                                                                           |
| ------------------ | -------------------------------------------------------------------------------------- |
| Tab                | Moves to the picked star, or the first                                                 |
| ← / →              | Lowers or raises the rating and picks it, wrapping at the ends (swapped right to left) |
| ↑ / ↓              | Raises or lowers the rating: ↑ raises it, ↓ lowers it                                  |
| Space              | Picks the focused star                                                                 |
| Backspace / Delete | Clears the rating, when it is `clearable`                                              |

With `allowHalf`, each key moves a half. ← and → swap right to left (`dir="rtl"` or a `DirectionProvider`); ↑ and ↓ never do. From no rating, ↑ (or → left to right) picks the lowest and ↓ the highest.

---

- Import: `import { Rating } from "@zonsh/ui"`
- Source: `packages/ui/src/components/rating.tsx`
- Primitive: `@base-ui/react/radio-group` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/radio-group.md`)
