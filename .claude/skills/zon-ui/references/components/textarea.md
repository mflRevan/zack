# Textarea

```tsx
import { Field, FieldDescription, FieldLabel, Textarea } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="w-full max-w-lg">
      <FieldLabel>Your review</FieldLabel>
      <Textarea placeholder="What did you like, and what would you change?" />
      <FieldDescription>Two or three sentences are plenty.</FieldDescription>
    </Field>
  );
}
```

`Input`'s recessed field over several lines: at least 140px tall at the default density (110 in a dense theme, 170 in a spacious one), resizable, `w-full` (size the `Field`, 28–36rem). Corners cap at 10px so the handle stays inside.

## Usage

```tsx
import { Field, FieldLabel, Textarea } from "@zonsh/ui";

<Field className="w-full max-w-lg">
  <FieldLabel>A little context</FieldLabel>
  <Textarea />
</Field>;
```

- `rows` — starting height in lines.
- `maxLength` / `required` — native constraints, checked by the `Field`.
- `onValueChange` — the text as it changes.

## When to use

- Anything longer than a sentence. One line: `Input`. With a toolbar under it (a count, a Send button): `InputGroupTextarea`.

## Examples

### Validation

Native constraints, with `FieldError` saying how to fix them.

```tsx
import { Field, FieldError, FieldLabel, Textarea } from "@zonsh/ui";

export function Validation() {
  return (
    <Field invalid className="w-full max-w-lg">
      <FieldLabel>What went wrong?</FieldLabel>
      <Textarea defaultValue="It broke." minLength={20} />
      <FieldError match>A little more detail, please: at least 20 characters.</FieldError>
    </Field>
  );
}
```

### Disabled

```tsx
import { Field, FieldLabel, Textarea } from "@zonsh/ui";

export function Disabled() {
  return (
    <Field disabled className="w-full max-w-lg">
      <FieldLabel>Lesson notes</FieldLabel>
      <Textarea defaultValue="Keep lines between 45 and 75 characters. Set leading at about 1.5 for body text." />
    </Field>
  );
}
```

## Props

No props of its own. Native `<textarea>` props are forwarded (`rows`, `minLength`, `maxLength`, `required` …), plus Base UI `Field.Control` props such as `onValueChange`. Data attributes: `data-invalid`, `data-valid`, `data-disabled`, `data-filled`, `data-focused`.

## Brand rules

- **Do** set the width on the column, not the textarea.
- **Do** keep the minimum height and the resize handle.
- **Don't** fix the height or use `resize-none`.
- **Don't** give it a flat fill or a thick outline.

## Accessibility

- In a `Field` with a visible `FieldLabel`; description and error link via `aria-describedby`.
- Focus: a flush 2px `--control-focus` outline and border.
- 16px text on phones, so iOS doesn't zoom.
- A placeholder is an example, never the instructions.

---

- Import: `import { Textarea } from "@zonsh/ui"`
- Source: `packages/ui/src/components/textarea.tsx`
- Primitive: `@base-ui/react/field` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/field.md`)
