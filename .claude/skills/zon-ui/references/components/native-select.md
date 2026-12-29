# Native Select

```tsx
import { Field, FieldLabel, NativeSelect, NativeSelectOption } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Country</FieldLabel>
      <NativeSelect defaultValue="de" name="country">
        <NativeSelectOption value="de">Germany</NativeSelectOption>
        <NativeSelectOption value="at">Austria</NativeSelectOption>
        <NativeSelectOption value="ch">Switzerland</NativeSelectOption>
        <NativeSelectOption value="nl">Netherlands</NativeSelectOption>
        <NativeSelectOption value="other">Somewhere else</NativeSelectOption>
      </NativeSelect>
    </Field>
  );
}
```

A real `<select>` in the field material, 38px (30px with `size="sm"`), with `Select`'s chevron. The platform draws the list — a wheel or sheet on phones, the OS menu on desktop.

## Usage

```tsx
import { Field, FieldLabel, NativeSelect, NativeSelectOption } from "@zonsh/ui";

<Field>
  <FieldLabel>Country</FieldLabel>
  <NativeSelect name="country" defaultValue="de">
    <NativeSelectOption value="de">Germany</NativeSelectOption>
    <NativeSelectOption value="at">Austria</NativeSelectOption>
  </NativeSelect>
</Field>;
```

The props you'll reach for: `name`, `defaultValue` (or `value` / `onChange`) and `size`.

## When to use

- Plain forms — contact, settings, checkout; the value submits like any field.
- Long lists searched by typing (countries, years), mobile-first screens, and pages that must work before JavaScript loads.
- `Select` when options need icons, descriptions or the menu material; `Combobox` to filter a long list.

## Examples

### Placeholder

A native select has no placeholder; use a disabled, empty first option.

```tsx
import { Field, FieldDescription, FieldLabel, NativeSelect, NativeSelectOption } from "@zonsh/ui";

export function Placeholder() {
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Team size</FieldLabel>
      <NativeSelect defaultValue="" required>
        <NativeSelectOption value="" disabled>
          Choose a range
        </NativeSelectOption>
        <NativeSelectOption value="1-10">1–10 people</NativeSelectOption>
        <NativeSelectOption value="11-50">11–50 people</NativeSelectOption>
        <NativeSelectOption value="51-250">51–250 people</NativeSelectOption>
        <NativeSelectOption value="250+">More than 250</NativeSelectOption>
      </NativeSelect>
      <FieldDescription>A disabled empty first option works as the placeholder.</FieldDescription>
    </Field>
  );
}
```

### Groups

```tsx
import { Field, FieldLabel, NativeSelect, NativeSelectOptGroup, NativeSelectOption } from "@zonsh/ui";

export function Groups() {
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>What is it about?</FieldLabel>
      <NativeSelect defaultValue="problem">
        <NativeSelectOptGroup label="Help">
          <NativeSelectOption value="general">General question</NativeSelectOption>
          <NativeSelectOption value="billing">Billing</NativeSelectOption>
          <NativeSelectOption value="problem">Report a problem</NativeSelectOption>
        </NativeSelectOptGroup>
        <NativeSelectOptGroup label="Ideas">
          <NativeSelectOption value="feedback">Feedback</NativeSelectOption>
          <NativeSelectOption value="feature">A feature request</NativeSelectOption>
        </NativeSelectOptGroup>
      </NativeSelect>
    </Field>
  );
}
```

### Sizes

```tsx
import { Field, FieldLabel, NativeSelect, NativeSelectOption } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex w-full max-w-xs flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <NativeSelect size="sm" defaultValue="25">
          <NativeSelectOption value="25">25 rows</NativeSelectOption>
          <NativeSelectOption value="50">50 rows</NativeSelectOption>
          <NativeSelectOption value="100">100 rows</NativeSelectOption>
        </NativeSelect>
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <NativeSelect defaultValue="25">
          <NativeSelectOption value="25">25 rows</NativeSelectOption>
          <NativeSelectOption value="50">50 rows</NativeSelectOption>
          <NativeSelectOption value="100">100 rows</NativeSelectOption>
        </NativeSelect>
      </Field>
    </div>
  );
}
```

### States

```tsx
import { Field, FieldError, FieldLabel, NativeSelect, NativeSelectOption } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid className="w-full max-w-sm">
      <FieldLabel>Preferred language</FieldLabel>
      <NativeSelect defaultValue="">
        <NativeSelectOption value="" disabled>
          Choose a language
        </NativeSelectOption>
        <NativeSelectOption value="en">English</NativeSelectOption>
        <NativeSelectOption value="de">Deutsch</NativeSelectOption>
      </NativeSelect>
      <FieldError match>Choose a language for the interface.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled className="w-full max-w-sm">
      <FieldLabel>Billing period</FieldLabel>
      <NativeSelect defaultValue="monthly">
        <NativeSelectOption value="monthly">Monthly</NativeSelectOption>
        <NativeSelectOption value="yearly">Yearly</NativeSelectOption>
      </NativeSelect>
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

## Props

| Component      | Prop               | Type                | Default     |
| -------------- | ------------------ | ------------------- | ----------- |
| `NativeSelect` | `size`             | `"sm" \| "default"` | `"default"` |
| `NativeSelect` | `wrapperClassName` | `string`            | —           |

`NativeSelect` takes every `<select>` prop (`name`, `value`, `defaultValue`, `onChange`, `required`, `disabled`). `className` styles the select; `wrapperClassName` the wrapper holding the chevron (width, layout). As a Base UI `Field.Control` it takes a `Field`'s label, description and validation. `NativeSelectOption` is `<option>`, `NativeSelectOptGroup` `<optgroup>`. Data attributes: `data-size`, `data-invalid`, `data-disabled`.

## Brand rules

- **Do** keep option labels short and plain; browsers ignore most `<option>` styling.
- **Do** match the height of the fields beside it.
- **Don't** use `multiple`: the native multi-select cannot take the material. Use `CheckboxGroup` or `Combobox`.

## Accessibility

- Keyboard, typeahead and screen reader support come from the platform.
- Label it with `FieldLabel` inside a `Field`.
- The chevron is decorative and `aria-hidden`.
- Invalid selects show the destructive border and ring, and a `FieldError` message.

---

- Import: `import { NativeSelect, NativeSelectOption, NativeSelectOptGroup } from "@zonsh/ui"`
- Source: `packages/ui/src/components/native-select.tsx`
