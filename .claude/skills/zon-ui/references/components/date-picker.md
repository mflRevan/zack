# Date Picker

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";
import { startOfToday } from "date-fns";

export function Basic() {
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Delivery date</FieldLabel>
      <DatePicker calendar={{ disabled: { before: startOfToday() } }} />
      <FieldDescription>You can change it until the day before.</FieldDescription>
    </Field>
  );
}
```

A recessed trigger like `Select`'s, with a calendar icon and the date formatted by date-fns, that opens a `Calendar` in a popover, with optional presets beside it. It follows the room in the nearest scrolling panel or window: under 640px presets move above and a range shows one month. The popover stays inside that panel across but may pass its edge up and down, so a short panel never crops the calendar.

## Usage

Import from `@zonsh/ui/date-picker` and add its optional dependencies:

```bash
pnpm add react-day-picker date-fns
```

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";

<Field>
  <FieldLabel>Delivery date</FieldLabel>
  <DatePicker name="delivery" />
</Field>;
```

The props you'll reach for: `value` / `onValueChange` (`null` is no date), `name`, `presets`.

## When to use

- `DatePicker` for one date in a form: a delivery date, a deadline, an appointment.
- `DateRangePicker` for a period: a report, a trip, a course.
- `DateTimePicker` for a moment: a meeting, a pickup, a scheduled send. Something that lasts all day — a deadline, a holiday — is a `DatePicker`.
- Presets when a few dates cover most choices: "Today", "Next Monday", "Last 30 days".
- A date people know by heart (a birthday) is faster typed. A calendar on the page is `Calendar`.

## Examples

### Presets

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DatePicker, type DatePickerPreset } from "@zonsh/ui/date-picker";
import { addDays, addMonths, nextMonday, startOfToday } from "date-fns";

export function Presets() {
  const today = startOfToday();
  const presets: DatePickerPreset[] = [
    { label: "Today", value: today },
    { label: "Tomorrow", value: addDays(today, 1) },
    { label: "Next Monday", value: nextMonday(today) },
    { label: "In a month", value: addMonths(today, 1) },
  ];
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Remind me on</FieldLabel>
      <DatePicker presets={presets} />
    </Field>
  );
}
```

### Range

Two months; stays open for both ends, closes on a preset, Escape or an outside click.

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DateRangePicker } from "@zonsh/ui/date-picker";
import { addDays, startOfToday } from "date-fns";

export function Range() {
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Trip dates</FieldLabel>
      <DateRangePicker
        defaultValue={{ from: addDays(startOfToday(), 7), to: addDays(startOfToday(), 9) }}
        calendar={{ disabled: { before: startOfToday() } }}
      />
    </Field>
  );
}
```

### Range with presets

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DateRangePicker, type DateRangePickerPreset } from "@zonsh/ui/date-picker";
import { addMonths, endOfMonth, startOfMonth, startOfToday, subDays } from "date-fns";

export function RangePresets() {
  const today = startOfToday();
  const presets: DateRangePickerPreset[] = [
    { label: "Last 7 days", value: { from: subDays(today, 6), to: today } },
    { label: "Last 30 days", value: { from: subDays(today, 29), to: today } },
    { label: "This month", value: { from: startOfMonth(today), to: endOfMonth(today) } },
    {
      label: "Last month",
      value: { from: startOfMonth(addMonths(today, -1)), to: endOfMonth(addMonths(today, -1)) },
    },
  ];
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Report period</FieldLabel>
      <DateRangePicker presets={presets} calendar={{ disabled: { after: today } }} />
    </Field>
  );
}
```

### German

`locale` formats the trigger and calendar; one from `react-day-picker/locale` translates its labels too. `format` takes a date-fns pattern.

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";
import { format } from "date-fns";
import { de } from "react-day-picker/locale";

export function German() {
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Wunschtermin</FieldLabel>
      <DatePicker locale={de} placeholder="Datum wählen" format="PPP" />
    </Field>
  );
}
```

### Controlled

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { type DateRange } from "@zonsh/ui/calendar";
import { DatePicker, DateRangePicker } from "@zonsh/ui/date-picker";
import { addDays, format, startOfToday } from "date-fns";
import * as React from "react";

export function Controlled() {
  const [date, setDate] = React.useState<Date | null>(() => addDays(startOfToday(), 14));
  const [range, setRange] = React.useState<DateRange | null>(null);
  return (
    <div className="flex w-full max-w-sm flex-col gap-6">
      <Field>
        <FieldLabel>Publish on</FieldLabel>
        <DatePicker value={date} onValueChange={setDate} name="publishOn" />
        <FieldDescription>
          Value: <span className="font-mono tabular-nums">{date ? format(date, "yyyy-MM-dd") : "none"}</span>
        </FieldDescription>
      </Field>
      <Field>
        <FieldLabel>Course runs</FieldLabel>
        <DateRangePicker value={range} onValueChange={setRange} />
        <FieldDescription>
          Value:{" "}
          <span className="font-mono tabular-nums">
            {range?.from ? format(range.from, "yyyy-MM-dd") : "none"}
            {range?.to ? ` → ${format(range.to, "yyyy-MM-dd")}` : ""}
          </span>
        </FieldDescription>
      </Field>
    </div>
  );
}
```

### Sizes

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";

export function Sizes() {
  return (
    <div className="flex w-full max-w-xs flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <DatePicker size="sm" />
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <DatePicker />
      </Field>
    </div>
  );
}
```

### Date and time

`DateTimePicker` puts a `TimeField` under the calendar. A picked day keeps the time set, or takes `defaultTime`; with neither, focus moves to the time, and there is a value once both are set, like `datetime-local`. `min` and `max` are moments that bound days and, on their own day, the time. Here `step={15}` moves by quarter hours.

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { DateTimePicker } from "@zonsh/ui/date-picker";
import { addDays, addMonths, startOfToday } from "date-fns";

export function DateTime() {
  const today = startOfToday();
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Workshop starts</FieldLabel>
      <DateTimePicker
        min={addDays(today, 1)}
        max={addMonths(today, 3)}
        step={15}
        defaultTime="09:00"
        name="startsAt"
      />
      <FieldDescription>Within the next three months, in your own time zone.</FieldDescription>
    </Field>
  );
}
```

### Date-time, controlled

The value is a local-time `Date`, `null` until both are picked. `hourCycle` sets 12 or 24 hours; otherwise the locale decides.

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { DateTimePicker } from "@zonsh/ui/date-picker";
import { addDays, format, startOfToday } from "date-fns";
import * as React from "react";

export function DateTimeControlled() {
  const [value, setValue] = React.useState<Date | null>(() => {
    const date = addDays(startOfToday(), 3);
    date.setHours(14, 30);
    return date;
  });
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Send the newsletter</FieldLabel>
      <DateTimePicker value={value} onValueChange={setValue} hourCycle={24} />
      <FieldDescription>
        Value:{" "}
        <span className="font-mono tabular-nums">{value ? format(value, "yyyy-MM-dd'T'HH:mm") : "none"}</span>
      </FieldDescription>
    </Field>
  );
}
```

### Date-time in German

The trigger uses `Intl.DateTimeFormat` for the `locale` (or the `LocaleProvider`'s): "10.11.2026, 18:00". Here `format` takes `Intl.DateTimeFormat` options; the placeholder and time label come from `messages.dateTimePicker` or `labels`.

```tsx
import { Field, FieldLabel, LocaleProvider } from "@zonsh/ui";
import { DateTimePicker } from "@zonsh/ui/date-picker";
import { addDays, startOfToday } from "date-fns";
import { de } from "react-day-picker/locale";

export function DateTimeGerman() {
  const value = addDays(startOfToday(), 5);
  value.setHours(18, 0);
  return (
    <LocaleProvider
      locale="de-DE"
      messages={{ dateTimePicker: { placeholder: "Datum und Uhrzeit wählen", time: "Uhrzeit" } }}
    >
      <Field className="w-full max-w-xs">
        <FieldLabel>Abholung</FieldLabel>
        <DateTimePicker locale={de} defaultValue={value} />
      </Field>
    </LocaleProvider>
  );
}
```

### Date and time sizes

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DateTimePicker } from "@zonsh/ui/date-picker";

export function DateTimeSizes() {
  return (
    <div className="flex w-full max-w-xs flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <DateTimePicker size="sm" />
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <DateTimePicker />
      </Field>
    </div>
  );
}
```

### Invalid

```tsx
import { Field, FieldError, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";

export function Invalid() {
  return (
    <Field invalid className="w-full max-w-xs">
      <FieldLabel>Due date</FieldLabel>
      <DatePicker />
      <FieldError match>Pick the date the assignment is due.</FieldError>
    </Field>
  );
}
```

### Disabled

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";
import { addMonths, startOfMonth, startOfToday } from "date-fns";

export function Disabled() {
  return (
    <Field disabled className="w-full max-w-xs">
      <FieldLabel>Membership renews</FieldLabel>
      <DatePicker defaultValue={startOfMonth(addMonths(startOfToday(), 1))} />
    </Field>
  );
}
```

### Read-only

`readOnly` shows a date that can't change here: the trigger loses its recess, stays in the tab order, opens nothing, and still submits.

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";
import { startOfToday, subDays } from "date-fns";

export function ReadOnly() {
  return (
    <Field className="w-full max-w-xs">
      <FieldLabel>Order placed</FieldLabel>
      <DatePicker readOnly defaultValue={subDays(startOfToday(), 3)} name="placed" />
      <FieldDescription>Set when the order came in. It can't be changed.</FieldDescription>
    </Field>
  );
}
```

### On phones

Custom popover on the desktop, the platform's picker on a phone: by default (`native="touch"`) a `DatePicker` on a coarse pointer under 768px wide is a real `<input type="date">` in the field material, and a `DateTimePicker` a `datetime-local` one, so a tap opens the system's own wheel or calendar. Same `value`, `onValueChange`, `min` / `max`, `name`, `required`, `disabled`, `readOnly` and `Field`; a form gets the same `2026-10-05` (or `2026-10-05T14:30`). The platform's field has no placeholder or presets and writes the date in the device's language. `native` uses it everywhere; `native={false}` keeps the popover on phones too. `DateRangePicker` keeps its popover (one month wide): phones have no range picker.

## Props

| Prop                                    | Type                                                                          | Default                                 |
| --------------------------------------- | ----------------------------------------------------------------------------- | --------------------------------------- |
| `value`                                 | `Date \| null` (range: `DateRange \| null`)                                   | — (uncontrolled)                        |
| `defaultValue`                          | `Date \| null` (range: `DateRange \| null`)                                   | `null`                                  |
| `onValueChange`                         | `(value) => void`                                                             | —                                       |
| `presets`                               | `{ label: string; value: Date }[]` (range: `value: DateRange`)                | —                                       |
| `native`                                | `boolean \| "touch"` — the platform's date field; `"touch"` on phones only    | `"touch"` (not DateRangePicker)         |
| `min` / `max`                           | `Date` (DatePicker) — days before or after can't be picked                    | —                                       |
| `placeholder`                           | `string`                                                                      | `"Pick a date"` / `"Pick a date range"` |
| `locale`                                | a date-fns or `react-day-picker/locale` locale                                | `enUS`                                  |
| `format`                                | date-fns format string                                                        | `"PP"`                                  |
| `size`                                  | `"sm" \| "default"`                                                           | `"default"`                             |
| `name`                                  | `string`: submits `2026-10-05` (range: `2026-10-05/2026-10-12`)               | the `Field`'s `name`                    |
| `required`                              | `boolean`: a date (a range: both ends) must be picked                         | `false`                                 |
| `disabled`                              | `boolean`                                                                     | `false`                                 |
| `readOnly`                              | `boolean`: shows the value, opens no calendar, still submits                  | `false`                                 |
| `open` / `defaultOpen` / `onOpenChange` | controlled or initial open state                                              | —                                       |
| `closeOnSelect`                         | `boolean` (DatePicker only)                                                   | `true`                                  |
| `numberOfMonths`                        | `number` (DateRangePicker only) — one month with under 640px of room          | `2`                                     |
| `calendar`                              | `Calendar` props: `disabled`, `captionLayout`, `startMonth`, `weekStartsOn` … | —                                       |
| `popover`                               | `PopoverContent` props: `side`, `align`, `className` …                        | `align: "start"`                        |
| `ref`                                   | the trigger, for a form library to focus (React Hook Form's `field.ref`)      | —                                       |
| `onBlur`                                | `() => void`: focus has left the trigger and the popover                      | —                                       |

`DateTimePicker` takes the same trigger, popover and calendar props, and:

| Prop                     | Type                                                                   | Default                                       |
| ------------------------ | ---------------------------------------------------------------------- | --------------------------------------------- |
| `value` / `defaultValue` | `Date \| null`                                                         | — / `null`                                    |
| `onValueChange`          | `(value: Date \| null) => void` — once both the day and time are there | —                                             |
| `min` / `max`            | `Date` — the earliest and latest moments                               | —                                             |
| `hourCycle`              | `12 \| 24`                                                             | the locale's                                  |
| `step`                   | `number` — minutes per arrow press in the time field                   | `1`                                           |
| `defaultTime`            | `"HH:mm"` — the time a picked day takes while none is set              | —                                             |
| `format`                 | `Intl.DateTimeFormatOptions`                                           | `{ dateStyle: "medium", timeStyle: "short" }` |
| `placeholder`            | `string`                                                               | `"Pick a date and time"`                      |
| `name`                   | `string`: submits `2026-10-05T14:30`                                   | the `Field`'s `name`                          |
| `labels`                 | `Partial<DateTimePickerMessages>` — `placeholder`, `time`              | English                                       |

`className`, `id` and `aria-*` go to the trigger. Data attributes on the trigger: `data-size`, `data-placeholder`, `data-popup-open`, `data-invalid`, `data-disabled`, `data-readonly`. Each preset has `data-current` when it matches the value.

In a form, the value goes in a hidden input under `name`; `onFormSubmit` and `validate` get the same string. A half-picked range submits nothing. `required` makes an empty picker `valueMissing`: the form won't submit, `FieldError match="valueMissing"` shows and focus goes to the trigger. `validationMode="onBlur"` validates when focus leaves trigger and popover. A disabled picker submits nothing; a form reset restores `defaultValue`.

The placeholders default to `messages.datePicker` (`placeholder`, `rangePlaceholder`). A `LocaleProvider` does not set the date-fns `locale`: pass it beside the provider (see Locale).

## Brand rules

- **Do** label every picker with a `FieldLabel`. The trigger text is the value, not the label.
- **Do** use `disabled` matchers for dates that cannot be chosen, instead of an error after the fact.
- **Do** keep preset labels short and honest: "Next Monday", not "ASAP".
- **Don't** put a primary button in the popover. A picked day is the commit.
- **Don't** format dates in mono. The trigger is a control: Licht Sans with tabular figures.

## Accessibility

- The trigger is the `Field`'s control (outside one, give it an `aria-label`). Its name is the label then the value ("Delivery date, Oct 5, 2026").
- It is a button with `aria-haspopup` and `aria-expanded`.
- Presets are buttons with `aria-pressed` when they match the value.
- A button can't carry `aria-required`: say "required" in the label or description. The hidden form input is hidden from assistive tech.
- In a `DateTimePicker`, the time field is labelled "Time"; its hours, minutes and AM/PM are spinbuttons (see `TimeField`).
- In a right-to-left `DirectionProvider`, the popover's calendar runs right to left too, though it renders outside the page's `dir`.

### Keyboard

| Key           | What it does                                                                                                          |
| ------------- | --------------------------------------------------------------------------------------------------------------------- |
| Enter / Space | Opens the popover from the trigger, with focus on the selected day, or today; inside, picks the focused day or preset |
| Tab           | Moves through the presets, the calendar and, in a DateTimePicker, the time field                                      |
| Enter         | Closes the popover from the time field, back on the trigger                                                           |
| Escape        | Closes the popover and returns focus to the trigger                                                                   |

Inside the calendar, arrows, Page Up / Page Down and Home / End move the day (see `Calendar`). A DatePicker closes on a pick (unless `closeOnSelect` is false); a DateRangePicker stays open for both ends. Tabbing out closes the popover.

---

- Import: `import { DatePicker, DateRangePicker, DateTimePicker } from "@zonsh/ui/date-picker"`
- Source: `packages/ui/src/components/date-picker.tsx`
