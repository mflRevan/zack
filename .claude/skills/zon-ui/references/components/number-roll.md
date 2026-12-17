# Number Roll

```tsx
import { Field, FieldDescription, FieldLabel, Mono, NumberField, NumberRoll } from "@zonsh/ui";
import * as React from "react";

export function Basic() {
  const [tickets, setTickets] = React.useState(2);
  return (
    <div className="flex w-80 max-w-full flex-col gap-5">
      <Field>
        <FieldLabel>Tickets</FieldLabel>
        <NumberField value={tickets} onValueChange={(v) => setTickets(v ?? 1)} min={1} max={40} />
        <FieldDescription>€24.50 each, up to 40 per order.</FieldDescription>
      </Field>
      <div className="flex items-baseline justify-between gap-4 border-t border-border/60 pt-4">
        <span className="text-[15px] font-medium">Total</span>
        <Mono className="text-[20px]">
          <NumberRoll value={tickets * 24.5} format={{ style: "currency", currency: "EUR" }} />
        </Mono>
      </div>
    </div>
  );
}
```

A number formatted with `Intl.NumberFormat` in the `LocaleProvider`'s locale, whose changed digits roll to their new value: as the value grows the old digit leaves upward and the new one rises from below, and the reverse as it falls. Digits that stay are still. A digit that comes or goes (€9.99 → €10.99) opens or closes its place, and so does a group separator (999 → 1,000); separators, the decimal sign and the currency never roll. It takes the font of where it sits, with tabular figures, so set it in Licht Mono (`Mono`, `font-mono`) for an amount.

## Usage

```tsx
import { Mono, NumberRoll } from "@zonsh/ui";

<Mono className="text-[20px]">
  <NumberRoll value={total} format={{ style: "currency", currency: "EUR" }} />
</Mono>;
```

The props you'll reach for: `value`, `format`.

## When to use

- A figure that changes in front of someone because of what they did: a cart's total and its lines, a quantity, a count on a button, a price that follows a chosen size.
- A `Stat` that updates live takes `roll` and draws its value with it.
- Not for figures that simply load or tick on their own (a page of data, a clock, a stock price): the motion is only noise there. Use the formatted text.
- For a value someone types or steps, use `NumberField`, whose steps roll with the same engine.

## Examples

### Counter

A count stepped by two buttons, with `announce`: each new value is read out politely, since the buttons don't say it.

```tsx
import { Button, Mono, NumberRoll } from "@zonsh/ui";
import { MinusIcon, PlusIcon } from "lucide-react";
import * as React from "react";

export function Counter() {
  const [count, setCount] = React.useState(9);
  return (
    <div className="flex items-center gap-4">
      <Button size="icon" variant="secondary" aria-label="One fewer" onClick={() => setCount((c) => c - 1)}>
        <MinusIcon />
      </Button>
      <Mono className="min-w-[5ch] text-center text-3xl">
        <NumberRoll value={count} announce />
      </Mono>
      <Button size="icon" variant="secondary" aria-label="One more" onClick={() => setCount((c) => c + 1)}>
        <PlusIcon />
      </Button>
    </div>
  );
}
```

### Places and separators

The same amounts in four locales, one with Arabic-Indic digits. A digit that comes or goes opens its place, a group separator fades in with the thousands, and the currency stays where the locale writes it.

```tsx
import { Button, Mono, NumberRoll } from "@zonsh/ui";
import * as React from "react";

const steps = [9.99, 10.99, 99.5, 1250, 999.99, 1000];

export function Grouping() {
  const [i, setI] = React.useState(0);
  const value = steps[i % steps.length]!;
  return (
    <div className="flex flex-col items-start gap-4">
      <div className="grid grid-cols-[auto_1fr] items-baseline gap-x-6 gap-y-2">
        <span className="eyebrow">en-US</span>
        <Mono className="text-xl">
          <NumberRoll value={value} locale="en-US" format={{ style: "currency", currency: "USD" }} />
        </Mono>
        <span className="eyebrow">de-DE</span>
        <Mono className="text-xl">
          <NumberRoll value={value} locale="de-DE" format={{ style: "currency", currency: "EUR" }} />
        </Mono>
        <span className="eyebrow">fr-CH</span>
        <Mono className="text-xl">
          <NumberRoll value={value} locale="fr-CH" format={{ style: "currency", currency: "CHF" }} />
        </Mono>
        <span className="eyebrow">ar-EG</span>
        <Mono className="text-xl">
          <NumberRoll value={value} locale="ar-EG" format={{ style: "currency", currency: "EGP" }} />
        </Mono>
      </div>
      <Button variant="secondary" size="sm" onClick={() => setI((n) => n + 1)}>
        Next amount
      </Button>
    </div>
  );
}
```

### In a Stat

`Stat` with `roll` passes its value and `format` to NumberRoll.

```tsx
import { Button, Stat } from "@zonsh/ui";
import * as React from "react";

export function InAStat() {
  const [orders, setOrders] = React.useState(1284);
  return (
    <div className="flex max-w-72 flex-col items-start gap-4">
      <Stat label="Orders today" value={orders} roll description="Updates as each order comes in" />
      <Button variant="secondary" size="sm" onClick={() => setOrders((n) => n + 1)}>
        Record an order
      </Button>
    </div>
  );
}
```

## Props

| Prop       | Type                                                          | Default                                    |
| ---------- | ------------------------------------------------------------- | ------------------------------------------ |
| `value`    | `number`                                                      | required                                   |
| `format`   | `Intl.NumberFormatOptions`: `{ style: "currency", currency }` | —                                          |
| `locale`   | `string` — a BCP 47 locale                                    | the `LocaleProvider`'s, else the browser's |
| `announce` | `boolean` — read each new value out politely                  | `false`                                    |

Other `span` props are forwarded. Data attributes: `data-rolling` while digits roll. The parts: `number-roll` (the element), `number-roll-face` (what is drawn).

## Motion

- Each changed digit rolls on `--duration-glide` (240ms) with `--ease`. The least significant moves first and the next 20ms after it, three steps at most, so the roll is over within 300ms.
- Up as the value grows, down as it falls, whatever the digit: 19 → 20 rolls both places up.
- Places that come or go open from and close to nothing, in any font's widths; separators and currency signs only fade.
- A change that comes mid-roll (fast clicks, a held arrow key on a NumberField beside it) rolls on from where each digit is: the characters in view stay, the new one joins on the side the value moves to, and the roll continues to it. It never snaps or starts over, so a fast count keeps rolling and lands exactly on the last value.
- Under reduced motion it never rolls: the new value is there at once.

## Brand rules

- **Do** set it in Licht Mono for an amount, as the figures around it are.
- **Do** keep it for figures people change; one change, one roll.
- **Don't** roll a page's figures as it loads, or animate a value nobody touched.
- **Don't** colour it or give it a box: the motion is the only change.

## Accessibility

- The formatted value is the element's text, in a visually hidden copy; the rolling characters are drawn as generated content inside an `aria-hidden` face. Screen readers, `textContent`, a find in the page and an accessible name built from it (a button's "Place order · €84.00") all read the value once.
- Off by default, `announce` makes the hidden copy a polite live region. Leave it off where the control that changed the value already says so, or where another live region does.
- Right to left: the number's own digits and separators always run left to right in an isolated box, and the currency sits on the side the locale writes it, as in the formatted text.
- Any locale's grouping and digits: the value is split with `formatToParts`, so Arabic-Indic digits, a narrow no-break space or an apostrophe as the group sign roll the same way.

---

- Import: `import { NumberRoll } from "@zonsh/ui"`
- Source: `packages/ui/src/components/number-roll.tsx`
