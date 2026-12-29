# Select

```tsx
import { Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

const topics = [
  { value: "drawing", label: "Drawing" },
  { value: "photography", label: "Photography" },
  { value: "typography", label: "Typography" },
  { value: "writing", label: "Writing" },
  { value: "unsure", label: "Not sure yet" },
];

export function Basic() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>What would you like to learn?</FieldLabel>
      <Select items={topics}>
        <SelectTrigger>
          <SelectValue placeholder="Choose the closest fit" />
        </SelectTrigger>
        <SelectContent>
          {topics.map((topic) => (
            <SelectItem key={topic.value} value={topic.value}>
              {topic.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <FieldDescription>We use it to suggest a first course. You can change it any time.</FieldDescription>
    </Field>
  );
}
```

A recessed trigger — 10px corners, 38px (30px with `size="sm"`), a two-way chevron — opening a 12px menu-material list below it (`popup-motion`), at least as wide. Items are 38px with 7px corners, lift when highlighted, and the chosen one has a check at the end (the left, right to left).

## Usage

```tsx
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

<Select items={topics}>
  <SelectTrigger>
    <SelectValue placeholder="Choose the closest fit" />
  </SelectTrigger>
  <SelectContent>
    {topics.map((topic) => (
      <SelectItem key={topic.value} value={topic.value}>
        {topic.label}
      </SelectItem>
    ))}
  </SelectContent>
</Select>;
```

- `items` (`{ value, label }[]`) — so `SelectValue` shows the chosen label.
- `value` / `defaultValue`, `onValueChange` — `multiple` makes the value an array.
- `placeholder` on `SelectValue`.

## When to use

- One choice from 5–15 options. On a phone it opens the platform's own picker by default (see On phones).
- `multiple` for several from a short list. Many options, or chips: `Combobox` with `multiple`.
- 2–5 short options to compare: `ToggleGroup`. More than ~15: `Combobox`, which also draws only the options in view — a Select with a thousand takes most of a second to open.

## Examples

### Dense

For filter bars and tables; items stay 38px.

```tsx
import { Field, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

const statuses = [
  { value: "all", label: "All statuses" },
  { value: "running", label: "Running" },
  { value: "paused", label: "Paused" },
  { value: "failed", label: "Failed" },
];

export function Dense() {
  return (
    <Field className="max-w-48">
      <FieldLabel>Status</FieldLabel>
      <Select items={statuses} defaultValue="all">
        <SelectTrigger size="sm">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {statuses.map((status) => (
            <SelectItem key={status.value} value={status.value}>
              {status.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  );
}
```

### Over the trigger

`alignItemWithTrigger` lays the chosen option exactly on the value, as macOS does — for short lists of settings. Opened by touch, or near the window's edge, it opens below.

```tsx
import { Field, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

const fonts = [
  { value: "licht", label: "Licht" },
  { value: "licht-sans", label: "Licht Sans" },
  { value: "licht-mono", label: "Licht Mono" },
  { value: "system", label: "System font" },
];

/** Opens over the trigger, the chosen option laid on the value. With a mouse; touch opens below. */
export function OverTheTrigger() {
  return (
    <Field className="max-w-48">
      <FieldLabel>Reading font</FieldLabel>
      <Select items={fonts} defaultValue="licht-sans">
        <SelectTrigger>
          <SelectValue />
        </SelectTrigger>
        <SelectContent alignItemWithTrigger>
          {fonts.map((font) => (
            <SelectItem key={font.value} value={font.value}>
              {font.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  );
}
```

### Multiple

The list stays open while people pick. A function child of `SelectValue` writes the trigger's text — here the first choice and a count.

```tsx
import { Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

// topics: as in the first example on this page that uses them.

const labels: Record<string, string> = Object.fromEntries(topics.map((topic) => [topic.value, topic.label]));

/** The first choice by name, the rest as a count, so the trigger keeps one line. */
function chosen(value: string[]) {
  if (value.length === 0) return "Choose any that apply";
  const more = value.length > 1 ? ` +${value.length - 1}` : "";
  return `${labels[value[0]!]}${more}`;
}

export function Multiple() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>Interests</FieldLabel>
      <Select items={topics} multiple defaultValue={["drawing", "typography"]}>
        <SelectTrigger>
          <SelectValue>{chosen}</SelectValue>
        </SelectTrigger>
        <SelectContent>
          {topics.map((topic) => (
            <SelectItem key={topic.value} value={topic.value}>
              {topic.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <FieldDescription>
        The list stays open while you pick; press Escape or click outside to close it.
      </FieldDescription>
    </Field>
  );
}
```

### Grouped

```tsx
import { Field, FieldLabel, Select, SelectContent, SelectGroup, SelectGroupLabel, SelectItem, SelectSeparator, SelectTrigger, SelectValue } from "@zonsh/ui";

const slots = [
  { value: "mon-am", label: "Monday morning" },
  { value: "mon-pm", label: "Monday afternoon" },
  { value: "wed-am", label: "Wednesday morning" },
  { value: "wed-pm", label: "Wednesday afternoon" },
  { value: "any", label: "Any time works" },
];

export function Grouped() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>Delivery window</FieldLabel>
      <Select items={slots}>
        <SelectTrigger>
          <SelectValue placeholder="Pick a slot" />
        </SelectTrigger>
        <SelectContent>
          <SelectGroup>
            <SelectGroupLabel>Monday</SelectGroupLabel>
            <SelectItem value="mon-am">Monday morning</SelectItem>
            <SelectItem value="mon-pm">Monday afternoon</SelectItem>
          </SelectGroup>
          <SelectGroup>
            <SelectGroupLabel>Wednesday</SelectGroupLabel>
            <SelectItem value="wed-am">Wednesday morning</SelectItem>
            <SelectItem value="wed-pm">Wednesday afternoon</SelectItem>
          </SelectGroup>
          <SelectSeparator />
          <SelectItem value="any">Any time works</SelectItem>
        </SelectContent>
      </Select>
    </Field>
  );
}
```

### On phones

Custom popup on the desktop, the platform's picker on a phone: by default (`native="touch"`) a Select renders a real `<select>` (a `NativeSelect`) on a coarse pointer under 768px wide; `native` uses it everywhere, and `native={false}` keeps the popup on phones too — for a list whose rows need icons or descriptions that `items` can't say. Same API — `items`, `value`, `defaultValue`, `onValueChange`, `name`, `required`, `disabled`, `Field`; size, width and `aria-*` from `SelectTrigger`, placeholder from `SelectValue`, groups from grouped `items`. It needs text labels: `multiple` or element labels keep the popup. `Select` holds the value, so it survives a phone turning. Element labels in `items` keep the popup on their own.

```tsx
import { Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

// topics: as in the first example on this page that uses them.

/** On a phone the platform's own picker opens (the default, `native="touch"`); elsewhere the popup. */
export function NativeOnPhones() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>What would you like to learn?</FieldLabel>
      <Select items={topics} defaultValue="typography">
        <SelectTrigger>
          <SelectValue placeholder="Choose the closest fit" />
        </SelectTrigger>
        <SelectContent>
          {topics.map((topic) => (
            <SelectItem key={topic.value} value={topic.value}>
              {topic.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <FieldDescription>Open it on a phone: the list is the phone's own.</FieldDescription>
    </Field>
  );
}
```

### States

```tsx
import { Field, FieldError, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";

// topics: as in the first example on this page that uses them.

export function States() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      <Field disabled>
        <FieldLabel>Disabled</FieldLabel>
        <Select items={topics} defaultValue="photography">
          <SelectTrigger>
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {topics.map((topic) => (
              <SelectItem key={topic.value} value={topic.value}>
                {topic.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </Field>
      <Field invalid>
        <FieldLabel>Invalid</FieldLabel>
        <Select items={topics}>
          <SelectTrigger>
            <SelectValue placeholder="Choose the closest fit" />
          </SelectTrigger>
          <SelectContent>
            {topics.map((topic) => (
              <SelectItem key={topic.value} value={topic.value}>
                {topic.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <FieldError match>Pick one. "Not sure yet" is a fine answer.</FieldError>
      </Field>
    </div>
  );
}
```

## Props

| Component       | Prop                   | Type                                                                 | Default         |
| --------------- | ---------------------- | -------------------------------------------------------------------- | --------------- |
| `Select`        | `native`               | `boolean \| "touch"` — a native `<select>`; `"touch"` on phones only | `"touch"`       |
| `SelectTrigger` | `size`                 | `"sm" \| "default"`                                                  | `"default"`     |
| `SelectValue`   | `placeholder`          | `ReactNode`                                                          | —               |
| `SelectValue`   | `children`             | `ReactNode \| (value) => ReactNode`                                  | the label(s)    |
| `SelectContent` | `alignItemWithTrigger` | `boolean` — open over the trigger                                    | `false`         |
| `SelectContent` | `positioner`           | Base UI `Positioner` props (`side`, `align`, `sideOffset`)           | `sideOffset: 6` |

`Select` is Base UI's `Select.Root` and takes `items`, `value`, `defaultValue`, `onValueChange`, `multiple`, `name`, `required` and `disabled`. The trigger fills its column (`w-full`, `min-w-40`); for a narrow one — a page size, a unit — set `className="w-20 min-w-0"`. Data attributes: trigger `data-popup-open`, `data-invalid`, `data-disabled`; item `data-highlighted`, `data-selected`.

## Brand rules

- **Do** write a placeholder that helps ("Choose the closest fit"), and offer "Not sure yet" when that is honest.
- **Do** keep items at 38px with 7px corners. A long option wraps to two lines, then ends in "…"; the popup grows past the trigger only up to 24rem.
- **Don't** restyle the popup with a different radius, a heavier shadow or a flat fill.
- **Don't** hide two or three options in a select; use `ToggleGroup` or `RadioGroup`.

## Accessibility

- The trigger is a button with `aria-haspopup="listbox"`; the list is a `listbox` of `option`s, `aria-multiselectable` with `multiple`.
- Label it with `FieldLabel` in a `Field`; invalid shows the destructive border, ring and a `FieldError`.

### Keyboard

On the closed trigger:

| Key                   | What it does                                                                                               |
| --------------------- | ---------------------------------------------------------------------------------------------------------- |
| Enter / Space / ↓ / ↑ | Opens the list with the chosen option highlighted                                                          |
| Typing                | Chooses the next option that starts with the letters typed, without opening the list (not with `multiple`) |

In the open list:

| Key           | What it does                                                                                                    |
| ------------- | --------------------------------------------------------------------------------------------------------------- |
| ↓ / ↑         | Moves the highlight                                                                                             |
| Home / End    | Highlights the first or last option                                                                             |
| Typing        | Highlights the next option that starts with the letters typed                                                   |
| Enter / Space | Chooses the highlighted option and closes the list; with `multiple`, adds or removes it and the list stays open |
| Escape        | Closes the list and returns focus to the trigger; the value stays as it was                                     |

While typing, a space is part of the search, not a choice. On a phone, the platform's own picker opens instead (see On phones).

---

- Import: `import { Select, SelectTrigger, SelectValue, SelectContent, SelectItem, SelectGroup, SelectGroupLabel, SelectSeparator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/select.tsx`
- Primitive: `@base-ui/react/select` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/select.md`)
