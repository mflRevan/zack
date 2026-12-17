# Money Input

```tsx
import { Field, FieldDescription, FieldLabel, MoneyInput } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="max-w-72">
      <FieldLabel>Amount to send</FieldLabel>
      <MoneyInput currency="EUR" locale="en-IE" name="amount" defaultValue="250.00" />
      <FieldDescription>Arrives in the recipient's account within one working day.</FieldDescription>
    </Field>
  );
}
```

A recessed field like `Input` holding an amount in Licht Mono tabular figures, with the currency's symbol as a muted addon on the side the locale writes it (`€ 1,234.50` en-US, `1.234,50 €` de-DE). Focused, the amount is plain (`1234.50`); on blur it is grouped the locale's way (`1 234,50`, `12,34,567.00` in en-IN). Decimal places are the currency's — 0 for yen, 2 for euros, 3 for Kuwaiti dinars — and an extra digit is refused as typed, so nothing is rounded.

## Usage

```tsx
import { Field, FieldLabel, MoneyInput } from "@zonsh/ui";

<Field name="amount">
  <FieldLabel>Amount to send</FieldLabel>
  <MoneyInput currency="EUR" required max="10000" />
</Field>;
```

The props you'll set: `currency`, `value` / `onValueChange` and `min` / `max`.

## When to use

- Any amount of money someone enters: a transfer, a refund, a price, a limit, a budget line.
- One currency per field; to let people choose, pair it with a currency `Select` in a `ButtonGroup`.
- Not for a quantity or a percentage: `NumberField`. Not for showing an amount: format it with `Intl.NumberFormat` and set it in Licht Mono.

## The value

The value is an **exact decimal string** with exactly the currency's decimal places — `"1234.50"`, `"-0.05"`, `"15000"` for yen — or `null` when empty or not an amount. Never a JavaScript number, which can't hold 0.10 exactly and loses digits past 2^53; a string stays exact and goes straight into a decimal column or a JSON body.

`onValueChange` also gives **minor units** (cents, pence, fils) as a `bigint` (`"12.34"` → `1234n`); `toMinorUnits("12.34", "EUR")` and `fromMinorUnits(1234n, "EUR")` convert either way. Send a `bigint` in JSON as `String(minor)`.

Forms submit the decimal string under the field's name; `onFormSubmit` and a `Field`'s `validate` get it too, never the formatted text.

`NumberField` with `format={{ style: "currency" }}` is not a substitute: its value is a float, it reads a lone separator only the locale's way (`1,234.56` pasted into a German field is 1.23), and it keeps thousands separators while editing. Use it for quantities, this for money.

## Examples

### Currencies

`fractionDigits` overrides the currency's decimal places — whole euros on a price list, say.

```tsx
import { Field, FieldDescription, FieldLabel, MoneyInput } from "@zonsh/ui";

export function Currencies() {
  return (
    <div className="@container w-full max-w-xl">
      <div className="grid gap-4 @md:grid-cols-2">
        <Field>
          <FieldLabel>Hotel deposit</FieldLabel>
          <MoneyInput currency="JPY" locale="ja-JP" defaultValue="15000" />
          <FieldDescription>Yen have no decimal places.</FieldDescription>
        </Field>
        <Field>
          <FieldLabel>Rent</FieldLabel>
          <MoneyInput currency="KWD" locale="en-KW" defaultValue="425.750" />
          <FieldDescription>Kuwaiti dinars have three.</FieldDescription>
        </Field>
        <Field>
          <FieldLabel>Course fee</FieldLabel>
          <MoneyInput currency="USD" locale="en-US" defaultValue="1290" />
        </Field>
        <Field>
          <FieldLabel>Kaution</FieldLabel>
          <MoneyInput currency="EUR" locale="de-DE" defaultValue="1850.5" />
        </Field>
      </div>
    </div>
  );
}
```

### Locales

Formatting follows `locale`, else the `LocaleProvider`'s, else the browser's.

```tsx
import { Field, FieldLabel, MoneyInput } from "@zonsh/ui";

export function Locales() {
  return (
    <div className="@container w-full max-w-xl">
      <div className="grid gap-4 @md:grid-cols-2">
        <Field>
          <FieldLabel>en-US</FieldLabel>
          <MoneyInput currency="EUR" locale="en-US" defaultValue="1234567.89" />
        </Field>
        <Field>
          <FieldLabel>de-DE</FieldLabel>
          <MoneyInput currency="EUR" locale="de-DE" defaultValue="1234567.89" />
        </Field>
        <Field>
          <FieldLabel>fr-CH</FieldLabel>
          <MoneyInput currency="CHF" locale="fr-CH" defaultValue="1234567.89" />
        </Field>
        <Field>
          <FieldLabel>en-IN</FieldLabel>
          <MoneyInput currency="INR" locale="en-IN" defaultValue="1234567.89" />
        </Field>
      </div>
    </div>
  );
}
```

### Minor units

Controlled, showing what `onValueChange` reports.

```tsx
import { Field, FieldLabel, MoneyInput } from "@zonsh/ui";
import * as React from "react";

export function Value() {
  const [value, setValue] = React.useState<string | null>("49.90");
  const [minor, setMinor] = React.useState<bigint | null>(4990n);
  return (
    <div className="flex max-w-72 flex-col gap-4">
      <Field>
        <FieldLabel>Refund to the customer</FieldLabel>
        <MoneyInput
          currency="GBP"
          locale="en-GB"
          value={value}
          onValueChange={(next, details) => {
            setValue(next);
            setMinor(details.minorUnits);
          }}
        />
      </Field>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 font-mono text-[13px] tabular-nums">
        <dt className="text-muted-foreground">value</dt>
        <dd data-testid="money-value">{value === null ? "null" : `"${value}"`}</dd>
        <dt className="text-muted-foreground">minorUnits</dt>
        <dd data-testid="money-minor">{minor === null ? "null" : `${minor}n`}</dd>
      </dl>
    </div>
  );
}
```

### Bounds and negatives

Outside `min` / `max` the field is invalid with a message ("Enter €5,000.00 or less.") for `FieldError`; the amount is never changed for you. Negatives need `allowNegative`.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, MoneyInput } from "@zonsh/ui";

export function Bounds() {
  return (
    <div className="flex max-w-72 flex-col gap-5">
      <Field validationMode="onChange">
        <FieldLabel>Daily card limit</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" min="50" max="5000" defaultValue="750" />
        <FieldDescription>Between €50 and €5,000.</FieldDescription>
        <FieldError />
      </Field>
      <Field validationMode="onChange">
        <FieldLabel>Correction to the ledger</FieldLabel>
        <MoneyInput currency="USD" locale="en-US" allowNegative defaultValue="-12.40" />
        <FieldDescription>Negative takes the amount off the balance.</FieldDescription>
        <FieldError />
      </Field>
    </div>
  );
}
```

### Sizes

```tsx
import { Field, FieldLabel, MoneyInput } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex max-w-72 flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <MoneyInput size="sm" currency="EUR" locale="en-IE" defaultValue="18.00" />
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" defaultValue="18.00" />
      </Field>
      <Field>
        <FieldLabel>Prominent</FieldLabel>
        <MoneyInput size="lg" currency="EUR" locale="en-IE" defaultValue="18.00" />
      </Field>
    </div>
  );
}
```

### States

`readOnly` drops the recess and keeps the amount selectable.

```tsx
import { Field, FieldError, FieldLabel, MoneyInput } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex max-w-72 flex-col gap-4">
      <Field invalid>
        <FieldLabel>Top up</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" defaultValue="2000" />
        <FieldError match>Your balance allows €1,500.00 today.</FieldError>
      </Field>
      <Field disabled>
        <FieldLabel>Membership fee</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" defaultValue="60" />
      </Field>
      <Field>
        <FieldLabel>Invoice total</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" defaultValue="1180.25" readOnly />
      </Field>
    </div>
  );
}
```

### In a form

`required`, `min` and `max` stop a `Form`'s submit, focus the field and show its `FieldError`.

```tsx
import { Button, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, MoneyInput, toMinorUnits } from "@zonsh/ui";
import * as React from "react";

export function InAForm() {
  const [sent, setSent] = React.useState<string | null>(null);
  return (
    <Form
      className="max-w-80"
      onFormSubmit={(values: { amount: string }) =>
        setSent(`${values.amount} (${toMinorUnits(values.amount, "CHF")} Rappen)`)
      }
    >
      <Field name="amount">
        <FieldLabel>Transfer</FieldLabel>
        <MoneyInput currency="CHF" locale="de-CH" required min="1" max="10000" />
        <FieldDescription>Up to CHF 10’000 a day.</FieldDescription>
        <FieldError match="valueMissing">Enter the amount to transfer.</FieldError>
        <FieldError match="customError" />
      </Field>
      <FormActions>
        <Button type="submit">Review transfer</Button>
      </FormActions>
      {sent && (
        <p data-testid="money-sent" className="font-mono text-[13px] text-muted-foreground tabular-nums">
          Submitted {sent}
        </p>
      )}
    </Form>
  );
}
```

## Typing and pasting

- **Typing.** Digits in any script (Arabic-Indic, Devanagari, full-width), the decimal separator and, with `allowNegative`, a leading minus. Phones show the decimal keypad (`inputmode="decimal"`), or the full keyboard with `allowNegative`, as the pad has no minus.
- **Either separator.** Both `.` and `,` are read, since a keypad offers only its region's: the locale's decimal always as the decimal, the other as a thousands separator only before exactly three digits. In en-US `12,5` is 12.50 and `1,250` is 1250.00; in de-DE `12.5` is 12.50.
- **Pasting** reads either convention and drops a surrounding currency symbol or code: `1.234,56`, `1,234.56`, `€ 12`, `CHF 1'234.50`, `12,50 kr.` and the accounting `(12.00)` all read as you'd expect. With both `.` and `,`, the last one is the decimal.
- **Never guessed.** The locale's own decimal is never read as a thousands separator: `1.234` pasted into an en-US euro field is too many decimal places, and the field says so ("Use no more than 2 decimal places.") rather than making it 1,234.00.

## Props

| Prop                     | Type                                                                   | Default                 |
| ------------------------ | ---------------------------------------------------------------------- | ----------------------- |
| `currency`               | `string`: ISO 4217 code                                                | —                       |
| `value` / `defaultValue` | `string \| null`: a decimal string, `"1234.50"`                        | —                       |
| `onValueChange`          | `(value: string \| null, { minorUnits: bigint \| null }) => void`      | —                       |
| `locale`                 | `string` (BCP 47)                                                      | the provider's, browser |
| `currencyDisplay`        | `"symbol" \| "narrowSymbol" \| "code"`                                 | `"symbol"`              |
| `fractionDigits`         | `number`                                                               | the currency's          |
| `allowNegative`          | `boolean`                                                              | `false`                 |
| `min` / `max`            | `string \| number`                                                     | —                       |
| `size`                   | `"sm" \| "default" \| "lg"`                                            | `"default"`             |
| `name`                   | `string`: submits the decimal string                                   | —                       |
| `required`               | `boolean`                                                              | `false`                 |
| `disabled` / `readOnly`  | `boolean`                                                              | `false`                 |
| `labels`                 | `{ invalid?, precision?, negative?, rangeUnderflow?, rangeOverflow? }` | English                 |

Other props (`placeholder`, `aria-*`, `onFocus`, `onBlur`, …) go to the visible `<input>`. A value with more decimal places than the currency (`"1.005"` for euros) is not an amount and shows as empty: the field doesn't round what you give it either. A form reset returns an uncontrolled field to its `defaultValue`.

`FieldError` messages come from `labels`, or a `LocaleProvider`'s `moneyInput`; `rangeUnderflow` and `rangeOverflow` get the bound formatted with the currency. A `FieldError` with `match="customError"` shows them; `match="valueMissing"` shows the empty required field.

On the server without `locale` it formats en-US until hydration; pass `locale` from the request to avoid the switch.

Data attributes: `data-slot="money-input"` and `data-size` on the field, `data-slot="money-input-currency"` on the symbol, and the `Field`'s `data-invalid`, `data-dirty`, `data-touched`, `data-filled` and `data-focused`.

## Brand rules

- **Do** keep the decimal string, or its minor units, from the field to the server. Never `parseFloat` it.
- **Do** name the currency in the field, not in the label: "Amount to send", with the € beside the number.
- **Do** set `min` and `max` to the real rule — a daily limit, a balance — and say it in a `FieldDescription`.
- **Don't** clamp or round an amount for people. Show the message and let them change it.
- **Don't** colour the amount. A negative amount is marked by its minus sign; status colour is for the message.

## Accessibility

- The input is a text field named by its `FieldLabel`, described by the `Field`'s description and error and by the currency's full name ("Euro", "Swiss Franc"), not its symbol.
- Errors use the destructive edge and a message, never colour alone.
- Clicking the currency addon focuses the field. The input stays at least 16px on phones, so iOS doesn't zoom.

### Keyboard

| Key         | What it does                                                                                    |
| ----------- | ----------------------------------------------------------------------------------------------- |
| Tab         | Moves into the field with the amount ungrouped and selected; leaving it groups the amount again |
| 0–9 / . / , | Types the amount; letters and other symbols are not typed                                       |
| - (minus)   | Makes the amount negative, typed in front, with `allowNegative`                                 |
| ⌘V / Ctrl+V | Pastes an amount written in either convention, around a currency symbol or code                 |

Both `.` and `,` are read as described under Typing and pasting.

---

- Import: `import { MoneyInput, toMinorUnits, fromMinorUnits } from "@zonsh/ui"`
- Source: `packages/ui/src/components/money-input.tsx`
- Primitive: `@base-ui/react/field` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/field.md`)
