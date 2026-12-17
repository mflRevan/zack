# Phone Input

```tsx
import { Field, FieldDescription, FieldLabel, PhoneInput } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="max-w-80">
      <FieldLabel>Mobile number</FieldLabel>
      <PhoneInput defaultCountry="GB" locale="en-GB" name="phone" placeholder="7700 900123" />
      <FieldDescription>We text a sign-in code to this number.</FieldDescription>
    </Field>
  );
}
```

One recessed field, like `InputGroup`: a flat country button showing `GB +44` in Licht Mono, then the number in mono tabular figures, grouped as typed (`20 7946 0018`). The button opens a list of every country, named and sorted in the locale, searchable by name, ISO code or calling code (`+64`).

## Usage

```tsx
import { Field, FieldLabel, PhoneInput } from "@zonsh/ui";

<Field name="phone">
  <FieldLabel>Mobile number</FieldLabel>
  <PhoneInput defaultCountry="DE" required />
</Field>;
```

The props you'll set: `defaultCountry`, `value` / `onValueChange` and `countries`.

Typing or pasting an international number (`+44 20 7946 0018`, `0044 …`, `+44 (0)20 …`) switches the country, announced to screen readers. A trunk prefix (`020 …` in the UK) is read without it and dropped from the display on blur.

## When to use

- A phone number someone gives you: an account's mobile number, a delivery contact, two-step sign-in.
- Numbers from one country too, with `countries={["DE"]}`: the value stays E.164.
- Not for numbers that aren't phone numbers — a customer number, a PIN, a one-time code (`OtpField`).

## The value

The value is **E.164** — `"+442079460018"` — or `null` with no digits: what SMS, voice and identity providers take. Store it as is; format it where you show it. `onValueChange` also gives the country, the national number and whether its length fits.

The country is separate state (`country` / `onCountryChange` or `defaultCountry`); otherwise it is the value's, then the locale region's (`en-GB` → GB), then US.

## Examples

### The value

Controlled, showing what `onValueChange` reports.

```tsx
import { Field, FieldDescription, FieldLabel, PhoneInput } from "@zonsh/ui";
import * as React from "react";

export function Value() {
  const [value, setValue] = React.useState<string | null>("+442079460018");
  const [details, setDetails] = React.useState({ country: "GB", valid: true });
  return (
    <div className="flex max-w-80 flex-col gap-4">
      <Field>
        <FieldLabel>Pharmacy phone</FieldLabel>
        <PhoneInput
          locale="en-GB"
          value={value}
          onValueChange={(next, d) => {
            setValue(next);
            setDetails({ country: d.country, valid: d.valid });
          }}
        />
        <FieldDescription>Paste +1 415 555 0132 to switch to the United States.</FieldDescription>
      </Field>
      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 font-mono text-[13px] tabular-nums">
        <dt className="text-muted-foreground">value</dt>
        <dd data-testid="phone-value">{value === null ? "null" : `"${value}"`}</dd>
        <dt className="text-muted-foreground">country</dt>
        <dd data-testid="phone-country">{details.country}</dd>
        <dt className="text-muted-foreground">valid</dt>
        <dd data-testid="phone-valid">{String(details.valid)}</dd>
      </dl>
    </div>
  );
}
```

### Countries and language

`countries` limits the list; names follow `locale`, or the `LocaleProvider`'s.

```tsx
import { Field, FieldDescription, FieldLabel, PhoneInput } from "@zonsh/ui";

export function Countries() {
  return (
    <Field className="max-w-80">
      <FieldLabel>Telefon für die Zustellung</FieldLabel>
      <PhoneInput locale="de-DE" defaultCountry="AT" countries={["AT", "CH", "DE", "LI"]} />
      <FieldDescription>
        Wir liefern nach Österreich, Deutschland, Liechtenstein und in die Schweiz.
      </FieldDescription>
    </Field>
  );
}
```

### Sizes

```tsx
import { Field, FieldLabel, PhoneInput } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex max-w-80 flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <PhoneInput size="sm" locale="en-US" defaultValue="+14155550132" />
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <PhoneInput locale="en-US" defaultValue="+14155550132" />
      </Field>
      <Field>
        <FieldLabel>Prominent</FieldLabel>
        <PhoneInput size="lg" locale="en-US" defaultValue="+14155550132" />
      </Field>
    </div>
  );
}
```

### States

```tsx
import { Field, FieldError, FieldLabel, PhoneInput } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex max-w-80 flex-col gap-4">
      <Field invalid>
        <FieldLabel>Emergency contact</FieldLabel>
        <PhoneInput locale="en-GB" defaultValue="+4420794600" />
        <FieldError match>This number is too short for +44 (United Kingdom).</FieldError>
      </Field>
      <Field disabled>
        <FieldLabel>Office line</FieldLabel>
        <PhoneInput locale="en-US" defaultValue="+14155550101" />
      </Field>
      <Field>
        <FieldLabel>Number on file</FieldLabel>
        <PhoneInput locale="en-GB" defaultValue="+442079460018" readOnly />
      </Field>
    </div>
  );
}
```

### In a form

`required`, or a wrong length for the country, stops a `Form`'s submit and shows the `FieldError`.

```tsx
import { Button, Field, FieldError, FieldLabel, Form, FormActions, PhoneInput } from "@zonsh/ui";
import * as React from "react";

export function InAForm() {
  const [sent, setSent] = React.useState<string | null>(null);
  return (
    <Form className="max-w-80" onFormSubmit={(values: { phone: string }) => setSent(values.phone)}>
      <Field name="phone">
        <FieldLabel>Number for delivery updates</FieldLabel>
        <PhoneInput locale="en-US" defaultCountry="US" required />
        <FieldError match="valueMissing">Enter a number we can text.</FieldError>
        <FieldError match="customError" />
      </Field>
      <FormActions>
        <Button type="submit">Save number</Button>
      </FormActions>
      {sent && (
        <p data-testid="phone-sent" className="font-mono text-[13px] text-muted-foreground tabular-nums">
          Submitted {sent}
        </p>
      )}
    </Form>
  );
}
```

## What the length check knows

Country data is [libphonenumber](https://github.com/google/libphonenumber)'s metadata (`PhoneNumberMetadata.xml`, from ITU and national numbering plans) at `v9.0.43` (Apache-2.0), compiled by `pnpm phone:data` into `src/lib/phone-countries.ts` (~10 KB gzipped): calling codes, possible lengths, trunk and international prefixes, 0-ranges, leading digits for shared codes and national format groups. Per-kind patterns are left out:

- **Length only.** A number passes when its length is possible in its country — libphonenumber's "is possible", not "is valid". Some ranges are wide (Germany 4–13 digits); local-only lengths don't count. Confirm a number by sending it a code.
- **Shared calling codes** split by leading digits as libphonenumber does: +1 by area code (Canada, each Caribbean country), +7 by the first digit (Kazakhstan's 7), +44 for Jersey, Guernsey and the Isle of Man, +590 for Saint Barthélemy and Saint Martin, and so on. An ambiguous number (North America's toll-free 800) goes to the main country, unless another is already chosen and the digits still fit it.
- **Grouping follows libphonenumber's national formats** (`6 12 34 56 78`, `90 1234 5678`), a trunk prefix joined to the first group (`020 …`) or apart where the country writes it so (`8 912 345 67 89`). Germany follows DIN 5008 (`30 12345678`, `01511 2345678`). Formats that drop or reorder digits (Argentina's mobile "15") are left out; unmatched numbers group in threes and fours. The value never contains spaces.
- **Numbering plans change.** Bump the pinned tag in `scripts/gen-phone-countries.mjs` and run `pnpm phone:data`: it downloads the XML into `node_modules/.cache`, prints its SHA-256 once for the script to pin, then writes the table. Unit tests check the table and every example number against libphonenumber when the XML is present; CI fetches it (`pnpm phone:data --fetch`).
- **International prefixes.** `+` and `00` everywhere, plus each country's own (`011` North America, `0011` Australia, `010` Japan, `810` Tajikistan …). A prefix that would make 0 a calling code (`000 …`), or that the country's own numbers start with (Russia's `8 10`), isn't read as one.
- **Numbers that start with 0** where 0 is also the trunk prefix are read whole (Rwanda's `06` fixed lines, freephone `000800 …` in India, `00798 …` in Korea, and the like); the value keeps the 0 (`+25006123456`), checked against that range's lengths.

## Props

| Prop                         | Type                                                                                | Default                   |
| ---------------------------- | ----------------------------------------------------------------------------------- | ------------------------- |
| `value` / `defaultValue`     | `string \| null`: E.164, `"+442079460018"`                                          | —                         |
| `onValueChange`              | `(value, { country, nationalNumber, valid }) => void`                               | —                         |
| `country` / `defaultCountry` | `string`: ISO 3166 code, `"DE"`                                                     | the value's, locale's, US |
| `onCountryChange`            | `(country: string) => void`                                                         | —                         |
| `countries`                  | `string[]`: ISO codes to offer                                                      | every country             |
| `locale`                     | `string` (BCP 47), for the country names and the default country                    | the provider's, browser   |
| `size`                       | `"sm" \| "default" \| "lg"`                                                         | `"default"`               |
| `name`                       | `string`: submits the E.164 value                                                   | —                         |
| `required`                   | `boolean`                                                                           | `false`                   |
| `disabled` / `readOnly`      | `boolean`                                                                           | `false`                   |
| `labels`                     | `{ country?, search?, empty?, countryChanged?, tooShort?, tooLong?, unknownCode? }` | English                   |

Other props go to the `<input>`, which is `type="tel"` with `autocomplete="tel"`, so a saved number fills it and picks its country. A form reset returns an uncontrolled field to `defaultValue`.

Messages come from `labels`, or a `LocaleProvider`'s `phoneInput`; `tooShort` and `tooLong` get the country's localised name and calling code. A `FieldError` with `match="customError"` shows them, `match="valueMissing"` an empty required field.

Data attributes: `data-slot="phone-input"` and `data-size` on the root, `data-phone-input-country` on the country button (which keeps `data-slot="input-group-button"`, with `data-popup-open` while the list is open), and the `Field`'s state attributes on the field.

## Brand rules

- **Do** keep the E.164 value from the field to the server, and say in a `FieldDescription` what the number is for.
- **Do** confirm a number that matters by sending it a code; the length check only catches typos.
- **Don't** add flags. Countries are told apart by name and code, in mono; a flag is not a language or a country's name, and emoji flags don't render everywhere.
- **Don't** split the country and the number into two separate fields.

## Accessibility

- The number is a `tel` input named by its `FieldLabel`. The country button is named for what it shows, "Country: United Kingdom, +44", and opens a listbox with a search field.
- A country switched by typing or pasting is announced in a polite live region.
- Errors use the destructive edge and a message, never colour alone.

### Keyboard

| Key                   | What it does                                                                          |
| --------------------- | ------------------------------------------------------------------------------------- |
| Tab                   | Moves from the country button to the number                                           |
| Enter / Space / ↓ / ↑ | Opens the country list, on the country button, with focus in its search               |
| ↑ / ↓                 | Moves through the countries                                                           |
| Enter                 | Picks the highlighted country and returns focus to the number                         |
| Escape                | Closes the list                                                                       |
| Backspace / Delete    | Next to a space in the number, removes the digit beyond it                            |
| ⌘V / Ctrl+V           | Pastes a whole international number ("+44 …") over the field and switches the country |

Typing in the search filters the countries by name, ISO code or calling code ("+44").

---

- Import: `import { PhoneInput } from "@zonsh/ui"`
- Source: `packages/ui/src/components/phone-input.tsx`
- Primitive: `@base-ui/react/combobox` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/combobox.md`)
