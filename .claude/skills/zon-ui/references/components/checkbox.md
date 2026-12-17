# Checkbox

```tsx
import { Checkbox, Field, FieldLabel } from "@zonsh/ui";

export function Basic() {
  return (
    <Field>
      <FieldLabel>
        <Checkbox defaultChecked />
        Send me a copy of this message
      </FieldLabel>
    </Field>
  );
}
```

An 18px box with 5px corners, **recessed** like a field until ticked, then filled with `--primary`. The check draws in and runs back out in about 110ms; nothing animates on first render, and under reduced motion only the fill changes.

## Usage

```tsx
import { Checkbox, Field, FieldLabel } from "@zonsh/ui";

<Field name="copy">
  <FieldLabel>
    <Checkbox defaultChecked />
    Send me a copy of this message
  </FieldLabel>
</Field>;
```

The props you'll reach for: `checked` / `defaultChecked`, `onCheckedChange`, `value` (in a group). A wrapping `FieldLabel` sets the box beside the text and makes the sentence clickable.

## When to use

- Independent on/off choices applied on submit: "Send me a copy of this message".
- Consent and agreement, always with a visible sentence saying what is agreed to.
- Several non-exclusive choices: a `CheckboxGroup`, optionally with a parent checkbox that ticks them all.
- A setting that applies at once is a `Switch`; one choice of several is a `RadioGroup` or `ToggleGroup`.

## Examples

### States

Unticked, ticked, indeterminate and disabled.

```tsx
import { Checkbox, Field, FieldLabel } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex flex-col gap-3">
      <Field>
        <FieldLabel>
          <Checkbox />
          Unticked
        </FieldLabel>
      </Field>
      <Field>
        <FieldLabel>
          <Checkbox defaultChecked />
          Ticked
        </FieldLabel>
      </Field>
      <Field>
        <FieldLabel>
          <Checkbox indeterminate />
          Some, not all
        </FieldLabel>
      </Field>
      <Field disabled>
        <FieldLabel>
          <Checkbox />
          Disabled
        </FieldLabel>
      </Field>
      <Field disabled>
        <FieldLabel>
          <Checkbox defaultChecked />
          Disabled and ticked
        </FieldLabel>
      </Field>
    </div>
  );
}
```

### With description

Indent descriptions and errors by `pl-7` to line up with the label text, not the box.

```tsx
import { Checkbox, Field, FieldDescription, FieldLabel } from "@zonsh/ui";

export function WithDescription() {
  return (
    <Field className="max-w-md">
      <FieldLabel>
        <Checkbox defaultChecked />
        Weekly reading digest
      </FieldLabel>
      <FieldDescription className="pl-7">
        A short email every Friday with the articles you saved and have not read yet.
      </FieldDescription>
    </Field>
  );
}
```

### Group

Control the group, pass every child value to `allValues` and set `parent` on the parent; it goes indeterminate by itself.

```tsx
import { Checkbox, CheckboxGroup, Field, FieldItem, FieldLabel, Fieldset, FieldsetLegend } from "@zonsh/ui";
import * as React from "react";

const notices = [
  { value: "project-updates", label: "Project updates" },
  { value: "receipts", label: "Receipts" },
  { value: "maintenance", label: "Planned maintenance" },
];

export function Group() {
  const [value, setValue] = React.useState<string[]>(["project-updates"]);
  return (
    <Field name="notifications">
      <Fieldset
        render={
          <CheckboxGroup value={value} onValueChange={setValue} allValues={notices.map((n) => n.value)} />
        }
      >
        <FieldsetLegend>Email me about</FieldsetLegend>
        <FieldItem>
          <FieldLabel>
            <Checkbox parent />
            Everything below
          </FieldLabel>
        </FieldItem>
        {notices.map((notice) => (
          <FieldItem key={notice.value} className="pl-7">
            <FieldLabel>
              <Checkbox value={notice.value} />
              {notice.label}
            </FieldLabel>
          </FieldItem>
        ))}
      </Fieldset>
    </Field>
  );
}
```

### Invalid

A destructive border, a soft 18% ring and a message that says what to do.

```tsx
import { Checkbox, Field, FieldError, FieldLabel } from "@zonsh/ui";

export function Invalid() {
  return (
    <Field invalid className="max-w-md">
      <FieldLabel>
        <Checkbox />I agree that my details are stored to answer this message
      </FieldLabel>
      <FieldError match className="pl-7">
        Tick this box so we can reply to you.
      </FieldError>
    </Field>
  );
}
```

## Props

| Prop              | Type                                     | Default |
| ----------------- | ---------------------------------------- | ------- |
| `checked`         | `boolean`                                | —       |
| `defaultChecked`  | `boolean`                                | `false` |
| `onCheckedChange` | `(checked: boolean, details) => void`    | —       |
| `indeterminate`   | `boolean`                                | `false` |
| `value`           | `string`: identifies it in a group       | —       |
| `parent`          | `boolean`: controls the group's children | `false` |
| `required`        | `boolean`                                | `false` |
| `disabled`        | `boolean`                                | `false` |

`CheckboxGroup` takes `value`, `defaultValue`, `onValueChange` (all `string[]`), `allValues` and `disabled`. Other Base UI props are forwarded. Data attributes: `data-checked`, `data-unchecked`, `data-indeterminate`, `data-disabled`, `data-invalid`.

## Brand rules

- **Do** write the label as a plain sentence about what ticking it does.
- **Do** keep the 18px size, whatever the label's size.
- **Don't** colour the ticked fill. It is the primary material; a status or category colour makes an ordinary choice read as a warning or a label.
- **Don't** pre-tick consent boxes.
- **Don't** use red for anything except an invalid state.

## Accessibility

- Renders `role="checkbox"` with a hidden native input for forms; `aria-checked="mixed"` when indeterminate.
- Every checkbox needs a visible label: wrap it in `FieldLabel` or a native `<label>`.
- The label is the touch target: an 18px box is too small for a finger. Don't leave a checkbox bare in a row people tap.
- Focus shows a flush 2px `--control-focus` outline.
- Errors use colour **and** a `FieldError` message.

### Keyboard

| Key   | What it does                                                                  |
| ----- | ----------------------------------------------------------------------------- |
| Space | Ticks or clears the focused checkbox                                          |
| Enter | Submits the form it sits in, as a native checkbox does; it never toggles      |
| Tab   | Moves to the next checkbox: each one in a `CheckboxGroup` is its own Tab stop |

---

- Import: `import { Checkbox, CheckboxGroup } from "@zonsh/ui"`
- Source: `packages/ui/src/components/checkbox.tsx`
- Primitive: `@base-ui/react/checkbox` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/checkbox.md`)
