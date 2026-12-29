# Time Field

```tsx
import { Field, FieldDescription, FieldLabel, TimeField } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="max-w-48">
      <FieldLabel>Daily reminder</FieldLabel>
      <TimeField defaultValue="08:30" name="reminder" />
      <FieldDescription>We send the day's notes at this time.</FieldDescription>
    </Field>
  );
}
```

A recessed field (38px, 30px dense) holding the time as mono segments, `14 : 30`, plus seconds or AM/PM when needed. The value is always 24-hour — `"14:30"` or `"14:30:05"` — and `null` until complete.

## Usage

```tsx
import { Field, FieldLabel, TimeField } from "@zonsh/ui";

<Field>
  <FieldLabel>Daily reminder</FieldLabel>
  <TimeField defaultValue="08:30" name="reminder" />
</Field>;
```

- `value` / `onValueChange` — `"HH:mm"` or `null`.
- `step` — minutes per arrow press.
- `min` / `max` — bounds, applied on blur.

Each segment is a spinbutton: arrows step and wrap (59 → 00) with a digit roll, changing in place when held. Typing moves on once no other digit could follow (`7` in the minutes is 07; `1` in the hours waits for 1 or 12). Backspace clears a segment. A pasted `14:30` or `2:30 pm` fills the field; Arabic, Persian and full-width digits count. Right to left it still reads `14 : 30`, at the field's start with the icon on the left. A focused segment takes the hover fill.

## When to use

- A time of day; beside a `DatePicker` for date and time.
- Durations: a `NumberField` per unit — they don't wrap at midnight.
- Not a `Select` of quarter hours: `step={15}`.

## Examples

### 12 and 24 hours

The clock follows `locale` (en-US `04 : 45 PM`, de-DE `16:45`); `hourCycle` overrides it. `seconds`, or a value with seconds, adds that segment.

```tsx
import { Field, FieldLabel, TimeField } from "@zonsh/ui";

export function Clock() {
  return (
    <div className="flex flex-col gap-4">
      <Field className="max-w-48">
        <FieldLabel>Pickup (12-hour)</FieldLabel>
        <TimeField hourCycle={12} locale="en-US" defaultValue="16:45" />
      </Field>
      <Field className="max-w-48">
        <FieldLabel>Abholung (de-DE)</FieldLabel>
        <TimeField locale="de-DE" defaultValue="16:45" />
      </Field>
      <Field className="max-w-48">
        <FieldLabel>Backup starts at</FieldLabel>
        <TimeField hourCycle={24} seconds defaultValue="03:15:00" />
      </Field>
    </div>
  );
}
```

### Steps and bounds

`step={15}` steps 00, 15, 30, 45; typing still takes any minute. A finished time outside `min` / `max` snaps to the nearest bound on blur, as in `NumberField`.

```tsx
import { Field, FieldDescription, FieldLabel, TimeField } from "@zonsh/ui";
import * as React from "react";

export function Steps() {
  const [value, setValue] = React.useState<string | null>("19:00");
  return (
    <Field className="max-w-48">
      <FieldLabel>Table for two</FieldLabel>
      <TimeField hourCycle={24} step={15} min="17:00" max="22:30" value={value} onValueChange={setValue} />
      <FieldDescription>
        {value ? `Booking for ${value}. ` : "Pick a time. "}
        Seatings every quarter hour, 17:00 to 22:30.
      </FieldDescription>
    </Field>
  );
}
```

### Sizes

```tsx
import { Field, FieldLabel, TimeField } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex flex-col gap-4">
      <Field className="max-w-40">
        <FieldLabel>Dense</FieldLabel>
        <TimeField size="sm" hourCycle={24} defaultValue="14:30" />
      </Field>
      <Field className="max-w-40">
        <FieldLabel>Default</FieldLabel>
        <TimeField hourCycle={24} defaultValue="14:30" />
      </Field>
    </div>
  );
}
```

### States

Inside a `Field`, `invalid` gives the red edge and `disabled` dims it. `readOnly` drops the recess but keeps segments focusable, so the time is still read out.

```tsx
import { Field, FieldError, FieldLabel, TimeField } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid className="max-w-48">
      <FieldLabel>Lesson ends</FieldLabel>
      <TimeField hourCycle={24} defaultValue="09:15" />
      <FieldError match>The lesson ends before it starts at 10:00.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled className="max-w-48">
      <FieldLabel>Quiet hours begin</FieldLabel>
      <TimeField hourCycle={24} defaultValue="22:00" />
    </Field>
  );
}

function ReadOnly() {
  return (
    <Field className="max-w-48">
      <FieldLabel>Checkout by</FieldLabel>
      <TimeField hourCycle={24} defaultValue="11:00" readOnly />
    </Field>
  );
}

/** Invalid, disabled and read-only, one under the other. */
export function States() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-8">
      <Invalid />
      <Disabled />
      <ReadOnly />
    </div>
  );
}
```

## Props

| Prop                     | Type                                                          | Default                                    |
| ------------------------ | ------------------------------------------------------------- | ------------------------------------------ |
| `value` / `defaultValue` | `string \| null`: `"HH:mm"` or `"HH:mm:ss"`, 24-hour          | —                                          |
| `onValueChange`          | `(value: string \| null) => void`                             | —                                          |
| `size`                   | `"sm" \| "default"`                                           | `"default"`                                |
| `hourCycle`              | `12 \| 24`                                                    | the locale's                               |
| `locale`                 | `string` (BCP 47)                                             | the `LocaleProvider`'s, else the browser's |
| `seconds`                | `boolean`                                                     | from the value                             |
| `step`                   | `number`: minutes per arrow press on the minutes              | `1`                                        |
| `min` / `max`            | `string`: `"HH:mm"`                                           | —                                          |
| `name`                   | `string`: submits the value in a hidden input (`""` if empty) | —                                          |
| `required`               | `boolean`: a time must be entered                             | `false`                                    |
| `disabled` / `readOnly`  | `boolean`                                                     | `false`                                    |
| `icon`                   | `boolean`: the clock at the end                               | `true`                                     |
| `labels`                 | `{ hour?, minute?, second?, dayPeriod?, empty? }`             | English                                    |
| `inputRef`               | the hidden input, for a form library to focus the field       | —                                          |

Without `locale`, server rendering shows the en-US clock until hydration; pass it from the request.

`required` makes an incomplete field `valueMissing` (blocks submit, focuses the first empty segment). `validate` and `onFormSubmit` get the 24-hour value.

Other props go to the group; a form reset restores `defaultValue`. Data: `data-size`, `data-disabled`, `data-readonly`, `data-invalid` (from a `Field`); on each segment `data-type`, and `data-placeholder` while empty.

A `LocaleProvider` sets `labels` (`messages.timeField`) and the default `locale`.

## Brand rules

- **Do** keep the value 24-hour; the display follows the locale.
- **Do** set `step` and bounds to the business rule.
- **Don't** add AM/PM by hand; use `hourCycle={12}`.
- **Don't** use a long `Select` of times.

## Accessibility

- The field is a `group` named by its `FieldLabel`; each segment is a `spinbutton` named by the label and its own name ("Daily reminder Hours"), with `aria-valuenow` and `aria-valuetext` ("Empty" until filled; on a 12-hour clock the hour reads with its half of the day, "9 PM"). Rename segments with `labels`.
- Clicking the label focuses the first segment.
- Segments are `contenteditable` with `inputmode="numeric"` (a number pad on phones); IME input is applied when composition ends.
- `Field` descriptions and errors are announced per segment, with `aria-required` when required.
- The roll is hidden from assistive tech and still under reduced motion.

### Keyboard

| Key                | What it does                                                           |
| ------------------ | ---------------------------------------------------------------------- |
| Tab / Shift+Tab    | Moves to the next or previous segment                                  |
| ← / →              | Moves to the segment on the left or right                              |
| ↑ / ↓              | Steps the segment up or down, wrapping at the ends (minutes by `step`) |
| Home / End         | Sets the segment to its first or last value                            |
| 0–9                | Types into the segment, and moves on once it is full                   |
| A / P              | Sets the AM/PM segment                                                 |
| : or Space         | Moves on from a filled segment                                         |
| Backspace / Delete | Clears the segment; Backspace in an empty one moves to the previous    |

Segments always run left to right, so ← and → follow what you see. AM/PM also takes the first letter of the locale's names.

---

- Import: `import { TimeField } from "@zonsh/ui"`
- Source: `packages/ui/src/components/time-field.tsx`
