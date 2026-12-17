# Calendar

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import { addDays, startOfToday } from "date-fns";
import * as React from "react";

/** A calendar shown inline is an object on the page, so it sits on a card. */
const card = "surface-card w-fit [--card-padding:4px]";

export function Basic() {
  const [date, setDate] = React.useState<Date | undefined>(() => addDays(startOfToday(), 3));
  return (
    <div className={card}>
      <Calendar mode="single" selected={date} onSelect={setDate} />
    </div>
  );
}
```

react-day-picker v10 in the zon material: a Licht caption, mono weekday eyebrows and 38px days with 7px corners. Today has a dot, the selection takes the primary fill, a range's middle sits on the hover fill, and disabled days are struck through. It has no surface of its own: in a `DatePicker` it sits in the popover; inline on a page, put it on a card.

## Usage

Calendar has its own entry, `@zonsh/ui/calendar`, and needs the optional dependency `react-day-picker`.

```bash
pnpm add react-day-picker
```

```tsx
import { Calendar } from "@zonsh/ui/calendar";

const [date, setDate] = React.useState<Date>();

<Calendar mode="single" selected={date} onSelect={setDate} />;
```

The props you'll reach for: `mode`, `selected` / `onSelect`, `disabled`.

## When to use

- A date where the weekday and its neighbours matter: a call, a delivery, a workshop; a range (`mode="range"`) or several days (`mode="multiple"`).
- In a form, use `DatePicker`, which opens the calendar from a field.
- Dates people know by heart (a birthday) are faster typed; if you must use a calendar, use `captionLayout="dropdown"`.

## Examples

### Range

Two months side by side; where they do not fit they stack, each arrow staying with its month.

```tsx
import { Calendar, type DateRange } from "@zonsh/ui/calendar";
import { addDays, startOfToday } from "date-fns";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function Range() {
  const [range, setRange] = React.useState<DateRange | undefined>(() => ({
    from: addDays(startOfToday(), 2),
    to: addDays(startOfToday(), 9),
  }));
  return (
    <div className={card}>
      <Calendar mode="range" numberOfMonths={2} selected={range} onSelect={setRange} />
    </div>
  );
}
```

### Multiple days

`max` limits how many days can be picked.

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import { addDays, startOfToday } from "date-fns";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function Multiple() {
  const [days, setDays] = React.useState<Date[] | undefined>(() => [
    addDays(startOfToday(), 1),
    addDays(startOfToday(), 3),
    addDays(startOfToday(), 8),
  ]);
  return (
    <div className={card}>
      <Calendar
        mode="multiple"
        max={5}
        selected={days}
        onSelect={setDays}
        footer={`${days?.length ?? 0} of 5 workshop days picked.`}
      />
    </div>
  );
}
```

### Month and year menus

`captionLayout="dropdown"` replaces the caption with month and year dropdowns; set `startMonth` and `endMonth` to the range people need. By default (`dropdown="native"`) they are dense `NativeSelect`s, so phones show their own picker.

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function Dropdowns() {
  const [date, setDate] = React.useState<Date | undefined>();
  return (
    <div className={card}>
      <Calendar
        mode="single"
        captionLayout="dropdown"
        startMonth={new Date(2015, 0)}
        endMonth={new Date(2030, 11)}
        selected={date}
        onSelect={setDate}
      />
    </div>
  );
}
```

### Custom dropdowns

`dropdown="custom"` draws them with our `Select`, for desktop surfaces where the native list looks out of place. Months outside `startMonth`/`endMonth` are disabled in both.

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function CustomDropdowns() {
  const [date, setDate] = React.useState<Date | undefined>();
  return (
    <div className={card}>
      <Calendar
        mode="single"
        captionLayout="dropdown"
        dropdown="custom"
        startMonth={new Date(2015, 0)}
        endMonth={new Date(2030, 11)}
        selected={date}
        onSelect={setDate}
      />
    </div>
  );
}
```

### Locale and week start

A `react-day-picker/locale` locale sets the names, the first weekday (Monday in German) and the accessible labels; `date-fns/locale` locales work but keep English labels. `weekStartsOn` overrides the first day.

Weekdays are tracked capitals only in scripts with case (Latin, Greek, Cyrillic, Armenian); others stay untracked so joined letters hold together. Short names too wide for the column (Arabic's) switch to narrow ones: س ح ن. Your own `formatters.formatWeekdayName` is left alone.

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import { startOfToday } from "date-fns";
import { de } from "react-day-picker/locale";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function Locale() {
  const [date, setDate] = React.useState<Date | undefined>(() => startOfToday());
  return (
    <div className="flex flex-wrap gap-6">
      <figure className="m-0 flex flex-col gap-2">
        <figcaption className="text-center eyebrow">US · weeks start Sunday</figcaption>
        <div className={card}>
          <Calendar mode="single" selected={date} onSelect={setDate} />
        </div>
      </figure>
      <figure className="m-0 flex flex-col gap-2">
        <figcaption className="text-center eyebrow">DE · weeks start Monday</figcaption>
        <div className={card}>
          <Calendar mode="single" locale={de} selected={date} onSelect={setDate} />
        </div>
      </figure>
    </div>
  );
}
```

### Disabled days

`disabled` takes matchers: `{ before: date }`, `{ dayOfWeek: [0, 6] }`, a date, a range or a function.

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import { startOfToday } from "date-fns";
import * as React from "react";

// card: as in the first example on this page that uses them.

export function DisabledDays() {
  const [date, setDate] = React.useState<Date | undefined>();
  return (
    <div className={card}>
      <Calendar
        mode="single"
        selected={date}
        onSelect={setDate}
        weekStartsOn={1}
        disabled={[{ before: startOfToday() }, { dayOfWeek: [0, 6] }]}
        footer="Calls run Monday to Friday."
      />
    </div>
  );
}
```

### Week numbers

```tsx
import { Calendar } from "@zonsh/ui/calendar";
import { de } from "react-day-picker/locale";

// card: as in the first example on this page that uses them.

export function WeekNumbers() {
  return (
    <div className={card}>
      <Calendar locale={de} showWeekNumber />
    </div>
  );
}
```

## Props

`Calendar` takes every react-day-picker `DayPicker` prop and sets these defaults:

| Prop              | Type                                                             | Default     |
| ----------------- | ---------------------------------------------------------------- | ----------- |
| `mode`            | `"single" \| "multiple" \| "range"`                              | —           |
| `selected`        | `Date` \| `Date[]` \| `DateRange`                                | —           |
| `onSelect`        | `(selected, triggerDate, modifiers, event) => void`              | —           |
| `showOutsideDays` | `boolean`                                                        | `true`      |
| `captionLayout`   | `"label" \| "dropdown" \| "dropdown-months" \| "dropdown-years"` | `"label"`   |
| `dropdown`        | `"native" \| "custom"` — how the caption dropdowns are drawn     | `"native"`  |
| `numberOfMonths`  | `number`                                                         | `1`         |
| `locale`          | a date-fns or `react-day-picker/locale` locale                   | `enUS`      |
| `weekStartsOn`    | `0`–`6`                                                          | from locale |
| `disabled`        | `Matcher \| Matcher[]`                                           | —           |

Also forwarded: `month` / `defaultMonth` / `onMonthChange`, `startMonth` / `endMonth`, `min` / `max`, `required`, `showWeekNumber`, `fixedWeeks`, `footer`, `timeZone`, `modifiers`, `components` and `classNames` (merged with ours per part). The module also exports the `DateRange`, `CalendarLocale` and `CalendarMatcher` types. Data attributes on each day button: `data-selected-single`, `data-range-start`, `data-range-middle`, `data-range-end`, `data-today`, `data-outside`, `data-disabled`.

## Brand rules

- **Do** keep the selected day on the primary fill — the one dark object in the grid.
- **Do** put an inline calendar on a card; inside a popover it needs nothing more.
- **Do** use `react-day-picker/locale` locales so labels match the page.
- **Do** keep `dropdown="native"` for forms used mostly on phones; `custom` for desktop surfaces where the native list breaks the material.
- **Don't** fill day cells with colour. Use `disabled` or a `modifiers` class; to tell event kinds apart, a small category-colour dot named in a legend.
- **Don't** make cells smaller than 38px — they are the tap targets.

## Accessibility

- The month is a `grid`, one Tab stop.
- Right to left (a `DirectionProvider` or `dir="rtl"`), the grid, the previous/next buttons and the arrow keys all mirror.
- Each day has a full label ("Today, Monday, October 5th, 2026, selected") from the locale's `labels`.
- The caption is a live region: month changes are announced.
- Disabled days are not focusable, and struck through, not only muted.
- The today dot is decorative; "Today" is part of the label.
- In forced colours, selected days and ranges take the system Highlight; the today dot keeps its ink.

### Keyboard

| Key                             | What it does                                                               |
| ------------------------------- | -------------------------------------------------------------------------- |
| Tab                             | Moves between the month buttons, the month and year dropdowns and the grid |
| Enter / Space                   | Picks the focused day (in a range, its start, then its end)                |
| ← / →                           | Moves a day back or forward (swapped right to left)                        |
| ↑ / ↓                           | Moves a week back or forward                                               |
| Shift+← / Shift+→               | Moves a month back or forward (swapped right to left)                      |
| Shift+↑ / Shift+↓               | Moves a year back or forward                                               |
| Page Up / Page Down             | Moves a month back or forward                                              |
| Shift+Page Up / Shift+Page Down | Moves a year back or forward                                               |
| Home / End                      | Moves to the first or last day of the week                                 |

The grid's Tab stop is the day last focused, the selected day, today, or else the first day that can be picked. Moving past the month turns the page; disabled days are skipped.

---

- Import: `import { Calendar } from "@zonsh/ui/calendar"`
- Source: `packages/ui/src/components/calendar.tsx`
