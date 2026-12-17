# Field

```tsx
import { Field, FieldDescription, FieldLabel, Input } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>Your name</FieldLabel>
      <Input placeholder="Alex Weber" autoComplete="name" />
      <FieldDescription>Shown on your profile and next to your comments.</FieldDescription>
    </Field>
  );
}
```

The frame around any control — `Input`, `Select`, `Checkbox`, `Combobox` and the rest: a label that names it, a muted description and an error that describe it, stacked 8px apart. `Fieldset` groups related fields under a mono legend.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, Input } from "@zonsh/ui";

/** One part of the field, outlined, with its name beside it — a spec sheet of the Field. */
function Part({ name, children }: { name: string; children: React.ReactNode }) {
  return (
    <div className="grid grid-cols-[minmax(0,1fr)_7.5rem] items-center gap-4">
      <div className="rounded-item border border-dashed border-field-edge px-3 py-2.5">{children}</div>
      <span className="font-mono text-[10.5px] leading-snug tracking-[0.04em] text-muted-foreground">
        {name}
      </span>
    </div>
  );
}

/**
 * What a Field is made of: the label, the control, the description and the error, each outlined
 * and named. The Field connects them; the control can be any zon control.
 */
export function Anatomy() {
  return (
    <Field invalid className="w-full max-w-xl gap-2.5">
      <Part name="FieldLabel">
        <FieldLabel>Website</FieldLabel>
      </Part>
      <Part name="Input · any control">
        <Input defaultValue="example" />
      </Part>
      <Part name="FieldDescription">
        <FieldDescription>Shown on your public profile.</FieldDescription>
      </Part>
      <Part name="FieldError">
        <FieldError match>Start the address with https://, for example https://example.com.</FieldError>
      </Part>
    </Field>
  );
}
```

## Usage

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, Input } from "@zonsh/ui";

<Field name="name">
  <FieldLabel>Your name</FieldLabel>
  <Input required />
  <FieldDescription>Shown on your profile and next to your comments.</FieldDescription>
  <FieldError match="valueMissing">Tell us what to call you.</FieldError>
</Field>;
```

The props you'll reach for: `name`, `validationMode`, and `FieldError.match`. A `FieldLabel` wrapping a `Checkbox`, `Radio` or `Switch` places the control beside its text, in a regular weight.

## When to use

- Around every form control; every control needs a visible label.
- `Fieldset` for related fields (an address) or a radio or checkbox group.
- `FieldItem` for each option in a radio or checkbox group that has its own description.

## Examples

### Validation

`validationMode="onBlur"` checks on blur. One `FieldError` per `match` replaces the browser's messages; a bare `<FieldError />` after them shows a server error from `Form`, or the browser's message for anything unmatched.

```tsx
import { Field, FieldError, FieldLabel, Input } from "@zonsh/ui";

export function Validation() {
  return (
    <Field name="email" validationMode="onBlur" className="max-w-sm">
      <FieldLabel>Email</FieldLabel>
      <Input required type="email" placeholder="alex@example.com" />
      <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
      <FieldError match="typeMismatch">
        That does not look like an email address. Check the @ part.
      </FieldError>
    </Field>
  );
}
```

### States

`invalid` forces the invalid state (pair it with `<FieldError match>`); `disabled` dims control and label.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, Input } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid className="max-w-sm">
      <FieldLabel>Website</FieldLabel>
      <Input defaultValue="example" />
      <FieldError match>Start the address with https://, for example https://example.com.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled className="max-w-sm">
      <FieldLabel>Project ID</FieldLabel>
      <Input defaultValue="prj-2026-014" />
      <FieldDescription>Assigned when the project is created.</FieldDescription>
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

### Fieldset group

```tsx
import { Field, FieldLabel, Fieldset, FieldsetLegend, Input } from "@zonsh/ui";

export function FieldsetGroup() {
  return (
    <Fieldset className="w-full max-w-md">
      <FieldsetLegend>Shipping address</FieldsetLegend>
      <Field>
        <FieldLabel>Street and number</FieldLabel>
        <Input autoComplete="address-line1" placeholder="Hauptstraße 12" />
      </Field>
      <Field>
        <FieldLabel>Postcode and city</FieldLabel>
        <Input autoComplete="address-level2" placeholder="50667 Köln" />
      </Field>
    </Fieldset>
  );
}
```

## With form libraries

When a library or your own state owns validation, pass its error to `error` and end with a bare `<FieldError />`. `error` takes a message, a `{ message }` (React Hook Form's `fieldState.error`) or a list (TanStack Form's `field.state.meta.errors`). It marks the field invalid, sets `aria-invalid` and links the message; in a `Form`, the next submit goes back to the library.

```tsx
<Field error={fieldState.error}>
  <FieldLabel>Workshop</FieldLabel>
  <Select value={field.value ?? null} onValueChange={field.onChange} inputRef={field.ref}>
    …
  </Select>
  <FieldError />
</Field>
```

Full examples in Form: [React Hook Form](./form.md#react-hook-form), [TanStack Form](./form.md#tanstack-form), [server actions](./form.md#server-actions) and [binding each control](./form.md#binding-each-control).

## Props

| Component    | Prop             | Type                                                                          |
| ------------ | ---------------- | ----------------------------------------------------------------------------- |
| `Field`      | `name`           | `string`: the key for `Form` values and `errors`                              |
|              | `validationMode` | `"onSubmit" \| "onBlur" \| "onChange"`                                        |
|              | `validate`       | `(value, formValues) => string \| string[] \| null \| Promise<…>`             |
|              | `error`          | `string \| { message } \| (string \| { message })[]`: an error from a library |
|              | `invalid`        | `boolean`: force the invalid state                                            |
|              | `disabled`       | `boolean`                                                                     |
| `FieldError` | `match`          | `true \| "valueMissing" \| "typeMismatch" \| "tooShort" \| …`                 |

`FieldValidity` takes a function child that receives the validity state, for custom messages. Data attributes: `data-invalid`, `data-valid`, `data-disabled`, `data-dirty`, `data-touched`.

## Brand rules

- **Do** write labels as plain questions or nouns: "Your name", "What is it about?".
- **Do** write errors that say how to fix it: "That does not look like an email address. Check the @ part."
- **Don't** use placeholder text as a label.
- **Don't** colour anything red except invalid fields and their messages.

## Accessibility

- The label is a real `<label>` linked to the control; description and error are linked through `aria-describedby`.
- Invalid controls get `aria-invalid`, a destructive border and a soft 3px ring, and the message appears as text.
- A `Fieldset` renders `<fieldset>`, named by its legend.

---

- Import: `import { Field, FieldLabel, FieldDescription, FieldError, Fieldset, FieldsetLegend, FieldItem, FieldValidity } from "@zonsh/ui"`
- Source: `packages/ui/src/components/field.tsx`
- Primitive: `@base-ui/react/field` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/field.md`)
