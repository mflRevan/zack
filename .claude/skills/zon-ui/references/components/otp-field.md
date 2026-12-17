# OTP Field

```tsx
import { Field, FieldDescription, FieldLabel, OtpField } from "@zonsh/ui";

export function Basic() {
  return (
    <Field>
      <FieldLabel>Verification code</FieldLabel>
      <OtpField length={6} />
      <FieldDescription>Enter the 6-digit code we sent to your email address.</FieldDescription>
    </Field>
  );
}
```

One recessed square per character with mono digits. A focus ring glides to the slot that takes the next character; in a narrow row the slots narrow rather than overflow.

## Usage

```tsx
import { Field, FieldDescription, FieldLabel, OtpField } from "@zonsh/ui";

<Field>
  <FieldLabel>Verification code</FieldLabel>
  <OtpField length={6} />
  <FieldDescription>Enter the 6-digit code we sent to your email address.</FieldDescription>
</Field>;
```

The props you'll use: `length`, `onValueComplete` (verify once filled) and `groupSize`.

## When to use

- Verification, sign-in and invite codes with a fixed length.
- Not for passwords or free text.

## Examples

### Grouped

Use `size="lg"` when the code is the whole screen.

```tsx
import { Field, FieldDescription, FieldLabel, OtpField } from "@zonsh/ui";

export function Grouped() {
  return (
    <Field>
      <FieldLabel>Sign-in code</FieldLabel>
      <OtpField length={6} groupSize={3} size="lg" />
      <FieldDescription>Paste the whole code at once if that is easier.</FieldDescription>
    </Field>
  );
}
```

### Alphanumeric

`validationType="alphanumeric"`; `normalizeValue` can uppercase.

```tsx
import { Field, FieldDescription, FieldLabel, OtpField } from "@zonsh/ui";

export function Alphanumeric() {
  return (
    <Field>
      <FieldLabel>Invite code</FieldLabel>
      <OtpField
        length={8}
        groupSize={4}
        validationType="alphanumeric"
        normalizeValue={(value) => value.toUpperCase()}
      />
      <FieldDescription>Letters and numbers, as printed in your invitation email.</FieldDescription>
    </Field>
  );
}
```

### States

```tsx
import { Field, FieldError, FieldLabel, OtpField } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid>
      <FieldLabel>Verification code</FieldLabel>
      <OtpField length={6} defaultValue="482913" />
      <FieldError match>That code has expired. We have sent you a new one.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled>
      <FieldLabel>Verification code</FieldLabel>
      <OtpField length={6} />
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

| Prop                     | Type                                                 | Default     |
| ------------------------ | ---------------------------------------------------- | ----------- |
| `length`                 | `number` (required)                                  | —           |
| `size`                   | `"default" \| "lg"`                                  | `"default"` |
| `groupSize`              | `number`: chunk the generated slots                  | —           |
| `validationType`         | `"numeric" \| "alpha" \| "alphanumeric" \| "none"`   | `"numeric"` |
| `value` / `defaultValue` | `string`                                             | —           |
| `onValueChange`          | `(value: string, details) => void`                   | —           |
| `onValueComplete`        | `(value: string, details) => void`                   | —           |
| `autoSubmit`             | `boolean`: submit the form once all slots are filled | `false`     |
| `mask`                   | `boolean`                                            | `false`     |
| `inputRef`               | the first slot, for a form library to focus the code | —           |

For custom layouts, pass `OtpFieldSlot` and `OtpFieldSeparator` children. Data attributes: `data-size`, `data-complete`, `data-disabled`, `data-invalid`. A form reset returns an uncontrolled field to its `defaultValue`. `labels.character(index, length)` names the generated slots; a `LocaleProvider` sets it for every OtpField (`messages.otpField`).

## Brand rules

- **Do** say where the code was sent and what to do if it does not arrive.
- **Do** keep the slots square, recessed and mono.
- **Don't** block paste, and don't split a code across separate inputs you manage yourself.

## Accessibility

- `autoComplete="one-time-code"` lets phones suggest the code from a message.
- The first slot takes the field label; the others are announced as "Character n of N".
- Focus shows the field's 2px `--control-focus` outline and border on the active slot.
- On a right-to-left page the code still reads left to right, at the field's start, and screen readers hear it first to last.

### Keyboard

| Key                         | What it does                                                        |
| --------------------------- | ------------------------------------------------------------------- |
| Typing                      | Fills the slot and moves to the next                                |
| ← / →                       | Moves to the previous or next slot                                  |
| ⌘← / ⌘→ · Ctrl+← / Ctrl+→   | Moves to the first slot, or to the first empty one                  |
| Home / ↑                    | Moves to the first slot                                             |
| End / ↓                     | Moves to the first empty slot, or the last                          |
| Backspace                   | Clears the slot, or the one before when it is empty, and moves back |
| ⌘Backspace / Ctrl+Backspace | Clears the whole code                                               |
| Delete                      | Removes the slot's character; the ones after it move up             |
| Tab                         | Leaves the field: the slots are one Tab stop                        |

Pasting fills every slot. ← and → keep their direction right to left.

---

- Import: `import { OtpField, OtpFieldSlot, OtpFieldSeparator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/otp-field.tsx`
- Primitive: `@base-ui/react/otp-field` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/otp-field.md`)
