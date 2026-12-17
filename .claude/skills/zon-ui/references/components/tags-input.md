# Tags Input

```tsx
import { Field, FieldDescription, FieldLabel, TagsInput } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="w-full max-w-md">
      <FieldLabel>Topics</FieldLabel>
      <TagsInput name="topics" defaultValue={["typography", "accessibility"]} placeholder="Add a topic" />
      <FieldDescription>Press Enter or type a comma after each one.</FieldDescription>
    </Field>
  );
}
```

One recessed 38px field (30px dense) holding typed values as raised chips — a multiple `Combobox`'s own — then the text input; it grows a row at a time. Enter or a comma adds a tag, a pasted list adds them all, Backspace twice removes the last. Text left typed is added on blur; a duplicate (any case) lights up the existing tag instead.

## Usage

```tsx
import { Field, FieldLabel, TagsInput } from "@zonsh/ui";

<Field>
  <FieldLabel>Topics</FieldLabel>
  <TagsInput name="topics" defaultValue={["typography"]} placeholder="Add a topic" />
</Field>;
```

- `value` / `defaultValue` — the tags, a `string[]`.
- `validate` — returns `false` for a tag that doesn't fit; it is kept and marked.
- `max` — caps the number of tags.

## When to use

- Values people type: topics, keywords, emails to invite, allowed domains.
- Values from a known list: a multiple `Combobox`, which only accepts what's in it. One value: `Input`.

## Examples

### Validation

An invalid tag is kept, in red ink with a red edge and an alert icon, read as "invalid"; the field takes `aria-invalid`. Say what is wrong in a `FieldError`.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, TagsInput } from "@zonsh/ui";
import * as React from "react";

const isEmail = (tag: string) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(tag);

export function Emails() {
  const [emails, setEmails] = React.useState(["mira@example.com", "jonas@example", "ade@example.org"]);
  const wrong = emails.filter((e) => !isEmail(e));
  return (
    <Field invalid={wrong.length > 0} className="w-full max-w-md">
      <FieldLabel>Invite to the workspace</FieldLabel>
      <TagsInput
        name="invite"
        value={emails}
        onValueChange={setEmails}
        validate={isEmail}
        placeholder="name@example.com"
        inputMode="email"
      />
      {wrong.length > 0 ? (
        <FieldError match>
          {wrong.length === 1
            ? `${wrong[0]} isn't a full email address. Fix it or remove it before sending.`
            : `${wrong.length} addresses aren't complete. Fix them or remove them before sending.`}
        </FieldError>
      ) : (
        <FieldDescription>Paste a list separated by commas to add them all.</FieldDescription>
      )}
    </Field>
  );
}
```

### Maximum

When full, typing stops; the rest of a pasted list stays in the input.

```tsx
import { Field, FieldDescription, FieldLabel, TagsInput } from "@zonsh/ui";
import * as React from "react";

export function Max() {
  const [keywords, setKeywords] = React.useState(["sourdough", "rye", "overnight"]);
  return (
    <Field className="w-full max-w-md">
      <FieldLabel>Recipe keywords</FieldLabel>
      <TagsInput value={keywords} onValueChange={setKeywords} max={5} placeholder="Add a keyword" />
      <FieldDescription>
        <span className="font-mono tabular-nums">{keywords.length} / 5</span> keywords used.
      </FieldDescription>
    </Field>
  );
}
```

### Sizes

In the dense field the chips are 24px and the remove buttons 18px.

```tsx
import { Field, FieldLabel, TagsInput } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex w-full max-w-md flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <TagsInput size="sm" defaultValue={["frontend", "design-system"]} placeholder="Add a label" />
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <TagsInput defaultValue={["frontend", "design-system"]} placeholder="Add a label" />
      </Field>
    </div>
  );
}
```

### States

Disabled dims the field and its chips. Read-only drops the recess and the remove buttons.

```tsx
import { Field, FieldDescription, FieldLabel, TagsInput } from "@zonsh/ui";

function Disabled() {
  return (
    <Field disabled>
      <FieldLabel>Allowed domains</FieldLabel>
      <TagsInput defaultValue={["example.com", "example.org"]} />
      <FieldDescription>Set by your organisation's admin.</FieldDescription>
    </Field>
  );
}

function ReadOnly() {
  return (
    <Field>
      <FieldLabel>Course prerequisites</FieldLabel>
      <TagsInput readOnly defaultValue={["Linear algebra", "Intro to Python"]} />
    </Field>
  );
}

/** Disabled and read-only, one under the other. */
export function States() {
  return (
    <div className="flex w-full max-w-md flex-col gap-8">
      <Disabled />
      <ReadOnly />
    </div>
  );
}
```

## Props

| Prop                     | Type                                    | Default          |
| ------------------------ | --------------------------------------- | ---------------- |
| `value` / `defaultValue` | `string[]`                              | `[]`             |
| `onValueChange`          | `(value: string[]) => void`             | —                |
| `size`                   | `"sm" \| "default"`                     | `"default"`      |
| `validate`               | `(tag: string) => boolean`              | —                |
| `max`                    | `number`                                | —                |
| `name`                   | `string`: one hidden input per tag      | the `Field`'s    |
| `required`               | `boolean`: at least one tag             | `false`          |
| `labels`                 | `{ remove?: (tag) => string, invalid? }` | `"Remove {tag}"`, `"(invalid)"` |
| `placeholder`            | `string`: shown while there are no tags | —                |
| `disabled` / `readOnly`  | `boolean`                               | `false`          |
| `className`              | `string`: the visible field             | —                |

Other props (`id`, `aria-label`, `inputMode`, `onBlur` …) go to the text input, which takes its label, descriptions and validity from a `Field`.

- **Forms.** The name goes to the tags, not the typed text: one entry per tag (`formData.getAll("topics")`). In a `Form`, `onFormSubmit` and a `Field`'s `validate` get one comma-separated string, `"typography,colour"`.
- **`required`** means at least one tag: until then `valueMissing`, no submit, `FieldError match="valueMissing"` shows, focus goes to the input.
- `validationMode="onBlur"` validates when focus leaves the field, chips included. A reset restores `defaultValue`.
- Data attributes: `data-size`, `data-readonly`, `data-full` on the field; `data-invalid` on a chip that fails `validate`.
- A `LocaleProvider` sets `labels` for every TagsInput (`messages.tagsInput`).

## Brand rules

- **Do** keep tags short; describe how to add one.
- **Do** say what is wrong with an invalid tag in words, under the field.
- **Don't** colour chips by kind or status. Only an invalid tag takes the destructive ink.
- **Don't** use it to pick from a list. That is a multiple `Combobox`.

## Accessibility

- The text input is labelled by the `FieldLabel`; clicking the label or empty space focuses it; `required` adds `aria-required`. The input holding the tags is hidden from assistive tech.
- Enter while an IME is composing picks its characters; it doesn't add a tag.
- Chips sit in a `toolbar` (screen readers stay in focus mode); each remove button is "Remove {tag}".
- An invalid tag is marked with an icon and read as "invalid", never colour alone.

### Keyboard

| Key         | What it does                                                                                                                        |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Enter / ,   | Adds what was typed as a tag                                                                                                        |
| ⌘V / Ctrl+V | Adds a pasted list, split at commas, semicolons, tabs and new lines                                                                 |
| Backspace   | Moves to the last chip from the empty input; removes the focused chip                                                               |
| ← / →       | Moves to the last chip from the start of the input, and between chips; → past the last returns to the input (swapped right to left) |
| Delete      | Removes the focused chip                                                                                                            |
| Escape      | Returns from a chip to the input, as typing does                                                                                    |
| Tab         | Leaves the field, adding what was typed and not yet added                                                                           |

Chips are reached with the arrows, not Tab. After Backspace focus goes to the chip before, after Delete to the one taking its place; from the last chip both return to the input, so Backspace, Backspace only takes the last tag. Arrows follow the field's direction (`DirectionProvider` or `dir="rtl"`).

---

- Import: `import { TagsInput } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tags-input.tsx`
