# Number Field

```tsx
import { Field, FieldDescription, FieldLabel, NumberField } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="max-w-60">
      <FieldLabel>Tickets</FieldLabel>
      <NumberField defaultValue={2} min={1} max={10} />
      <FieldDescription>Up to ten per order.</FieldDescription>
    </Field>
  );
}
```

A recessed 38px field (30px dense): the number centred in Licht Mono tabular figures, a raised round − and + on either side.

## Usage

```tsx
import { Field, FieldLabel, NumberField } from "@zonsh/ui";

<Field>
  <FieldLabel>Tickets</FieldLabel>
  <NumberField defaultValue={2} min={1} max={10} />
</Field>;
```

The props you'll use: `min` / `max`, `step`, and `format` for currency and units.

## When to use

- Exact counts, quantities and amounts: tickets, seats, a monthly budget.
- For a rough position or a range, use `Slider`.

## Examples

### Stacked steppers

`steppers="stacked"` puts the number at the start and ▲ ▼ in one split key at the end (mirrored right to left), for settings packed in a column. The halves are small, so keep `sides` for touch.

```tsx
import { Field, FieldLabel, NumberField } from "@zonsh/ui";

export function Stacked() {
  return (
    <div className="flex flex-col gap-4">
      <Field className="max-w-48">
        <FieldLabel>Width (px)</FieldLabel>
        <NumberField steppers="stacked" defaultValue={320} min={0} step={10} />
      </Field>
      <Field className="max-w-48">
        <FieldLabel>Columns</FieldLabel>
        <NumberField steppers="stacked" size="sm" defaultValue={12} min={1} max={24} />
      </Field>
    </div>
  );
}
```

### Scrub label

`label` is a scrub area: drag across it. Leave it out under a `FieldLabel`.

```tsx
import { NumberField } from "@zonsh/ui";

export function ScrubLabel() {
  return (
    <div className="max-w-60">
      <NumberField label="Seats" defaultValue={12} min={1} max={250} />
    </div>
  );
}
```

### Currency

`format` writes currency and units.

```tsx
import { Field, FieldLabel, NumberField } from "@zonsh/ui";

export function Currency() {
  return (
    <Field className="max-w-60">
      <FieldLabel>Monthly budget</FieldLabel>
      <NumberField
        defaultValue={4000}
        min={0}
        step={500}
        format={{ style: "currency", currency: "EUR", maximumFractionDigits: 0 }}
      />
    </Field>
  );
}
```

### Sizes

Dense steppers are flat until hovered.

```tsx
import { Field, FieldLabel, NumberField } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex flex-col gap-4">
      <Field className="max-w-48">
        <FieldLabel>Dense</FieldLabel>
        <NumberField size="sm" defaultValue={3} min={0} />
      </Field>
      <Field className="max-w-48">
        <FieldLabel>Default</FieldLabel>
        <NumberField defaultValue={3} min={0} />
      </Field>
    </div>
  );
}
```

### States

```tsx
import { Field, FieldError, FieldLabel, NumberField } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid className="max-w-60">
      <FieldLabel>Copies</FieldLabel>
      <NumberField defaultValue={0} min={0} />
      <FieldError match>Order at least one copy.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled className="max-w-60">
      <FieldLabel>Storage included (GB)</FieldLabel>
      <NumberField defaultValue={10} />
    </Field>
  );
}

/** The invalid and disabled states, one under the other. */
export function States() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-8">
      <Invalid />
      <Disabled />
    </div>
  );
}
```

## Motion

A step (stepper, arrow key, wheel) rolls the changed digits: up rises from below, down drops from above. A digit that appears or disappears (9 → 10) grows or shrinks its place, so the value never jumps. Typing, pasting and scrubbing don't roll. A step that comes while the digits still roll (a held key or stepper, a fast wheel) rolls on from where they are, so a held key keeps counting visibly and lands on the last value. The roll is NumberRoll's: drawn over the input while it moves, and the input, with its caret and selection, shows again once the digits land.

## Props

| Prop          | Type                                           | Default                                      |
| ------------- | ---------------------------------------------- | -------------------------------------------- |
| `size`        | `"sm" \| "default"`                            | `"default"`                                  |
| `steppers`    | `"sides" \| "stacked"`                         | `"sides"`                                    |
| `label`       | `ReactNode`: renders a scrub-area label        | —                                            |
| `placeholder` | `string`                                       | —                                            |
| `labels`      | `{ decrement?, increment?, roleDescription? }` | `"Decrease"`, `"Increase"`, `"Number field"` |
| `min` / `max` | `number`                                       | —                                            |
| `step`        | `number \| "any"`                              | `1`                                          |
| `format`      | `Intl.NumberFormatOptions`                     | —                                            |

`value`, `defaultValue`, `onValueChange`, `onValueCommitted`, `smallStep`, `largeStep`, `allowWheelScrub`, `name`, `required`, `disabled` and `readOnly` go to Base UI's `NumberField.Root`. A form reset returns an uncontrolled field to its `defaultValue`. Data attributes: `data-size`, `data-steppers`, `data-disabled`, `data-invalid`, `data-scrubbing`.

`labels` (`Partial<NumberFieldMessages>`) names the steppers and the field's role; a `LocaleProvider` sets them for every NumberField (`messages.numberField`), and its `locale` formats the number unless `locale` is given.

## Brand rules

- **Do** set `min` and `max` to the business rule, so the steppers stop where they should.
- **Do** keep digits mono and tabular.
- **Don't** type units into the input by hand. Use `format`.

## Accessibility

- The input is a text field with `aria-roledescription="Number field"`. While an IME composes, its keys don't step or commit.
- Pressing a stepper or the scrub label focuses the input, so the arrows keep stepping; no caret shows until the number is clicked or edited.
- The steppers have accessible names; change them with `labels.decrement` and `labels.increment`.
- Focus shows the field's 2px `--control-focus` outline and border.
- The digit roll is an overlay hidden from assistive tech; the input keeps the value and name. Under `prefers-reduced-motion` the value changes without moving.

### Keyboard

| Key                 | What it does                                                        |
| ------------------- | ------------------------------------------------------------------- |
| ↑ / ↓               | Steps the value by `step`                                           |
| Shift+↑ / ↓         | Steps by `largeStep` (10 by default)                                |
| Page Up / Page Down | Steps by `largeStep`, as Shift+↑ / ↓ do                             |
| Alt+↑ / ↓           | Steps by `smallStep` (0.1 by default)                               |
| Home / End          | Sets the value to `min` or `max`, when that bound is set            |
| Enter               | Puts the typed number in, and the focus stays; a form still submits |

Typed numbers are clamped and formatted on Enter or blur. Only digits, the locale's separators and a sign (when negatives are allowed) can be typed.

---

- Import: `import { NumberField } from "@zonsh/ui"`
- Source: `packages/ui/src/components/number-field.tsx`
- Primitive: `@base-ui/react/number-field` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/number-field.md`)
