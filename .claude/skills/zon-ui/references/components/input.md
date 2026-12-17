# Input

```tsx
import { Input } from "@zonsh/ui";

/** The input on its own: only the box. It is named by aria-label here; in a form, by a Field. */
export function Basic() {
  return (
    <div className="w-full max-w-md">
      <Input type="email" aria-label="Email" autoComplete="email" placeholder="alex@example.com" />
    </div>
  );
}
```

Single-line entry in the recessed **field material**, 38px tall (30px with `size="sm"`). It fills its column (28–36rem suits most forms). It has no label or error of its own: in a form it goes in a `Field`; alone (a toolbar search, a table filter) it needs an `aria-label`.

## Usage

```tsx
import { Field, FieldLabel, Input } from "@zonsh/ui";

// In a form: the Field gives it its label.
<Field>
  <FieldLabel>Email</FieldLabel>
  <Input type="email" autoComplete="email" />
</Field>;

// On its own: name it with aria-label.
<Input type="search" aria-label="Search orders" />;
```

The props you'll reach for: `type`, `autoComplete` and `size`.

## When to use

- Short, single-line answers: a name, an email, a URL, a filter.
- Longer than a sentence: `Textarea`. Numbers: `NumberField`. Choosing from a list: `Select` or `Combobox`.

## Examples

### Types

`type` sets the phone keyboard, the browser's checks and autofill; pair it with `autoComplete` (`"current-password"` or `"new-password"` for passwords). A show/hide toggle is `InputGroup` with `InputGroupPasswordToggle`.

```tsx
import { Input } from "@zonsh/ui";
import * as React from "react";

/** A mono note under an example, naming what it shows. Not a label: the inputs name themselves. */
function Note({ children }: { children: React.ReactNode }) {
  return <p className="m-0 font-mono text-[11px] tracking-[0.04em] text-muted-foreground">{children}</p>;
}

function Example({ note, children }: { note: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-2">
      {children}
      <Note>{note}</Note>
    </div>
  );
}

export function Types() {
  return (
    // Columns by the room the example has, not the screen: one column in a narrow frame.
    <div className="@container w-full max-w-2xl">
      <div className="grid gap-6 @lg:grid-cols-2">
        <Example note='type="text"'>
          <Input aria-label="Full name" autoComplete="name" placeholder="Alex Weber" />
        </Example>
        <Example note='type="email"'>
          <Input type="email" aria-label="Email" autoComplete="email" placeholder="alex@example.com" />
        </Example>
        <Example note='type="password"'>
          <Input
            type="password"
            aria-label="Password"
            autoComplete="current-password"
            defaultValue="correct horse"
          />
        </Example>
        <Example note='type="url"'>
          <Input type="url" aria-label="Website" autoComplete="url" placeholder="https://example.com" />
        </Example>
        <Example note='type="tel"'>
          <Input type="tel" aria-label="Phone" autoComplete="tel" placeholder="+49 221 123456" />
        </Example>
        <Example note='type="search"'>
          <Input type="search" aria-label="Search orders" placeholder="Search orders…" />
        </Example>
        <div className="@lg:col-span-2">
          <Example note='type="file"'>
            <Input type="file" aria-label="Attachment" />
          </Example>
        </div>
      </div>
    </div>
  );
}
```

### Sizes

30px only when the whole surface is dense.

```tsx
import { Input } from "@zonsh/ui";
import * as React from "react";

// Note, Example: as in the first example on this page that uses them.

export function Sizes() {
  return (
    <div className="flex w-full max-w-md flex-col gap-6">
      <Example note='size="sm" · 30px, for dense surfaces'>
        <Input size="sm" aria-label="Filter orders" placeholder="Filter orders" />
      </Example>
      <Example note="default · 38px, everywhere else">
        <Input aria-label="Filter orders" placeholder="Filter orders" />
      </Example>
    </div>
  );
}
```

### States

Read-only is quieter, not dimmed — no fill, softer ink — and still focusable and copyable. Disabled is dimmed and skipped by the keyboard. `aria-invalid` gives the destructive border (a `Field`'s `invalid` sets it, with a message).

```tsx
import { Input } from "@zonsh/ui";
import * as React from "react";

// Note, Example: as in the first example on this page that uses them.

export function States() {
  return (
    // Columns by the room the example has, not the screen: one column in a narrow frame.
    <div className="@container w-full max-w-2xl">
      <div className="grid gap-6 @lg:grid-cols-2">
        <Example note="empty, with a placeholder">
          <Input aria-label="Project name" placeholder="my-app" />
        </Example>
        <Example note="filled">
          <Input aria-label="Project name" defaultValue="storefront" />
        </Example>
        <Example note="readOnly">
          <Input aria-label="Project ID" readOnly defaultValue="prj-2026-014" />
        </Example>
        <Example note="disabled">
          <Input aria-label="Project ID" disabled defaultValue="prj-2026-014" />
        </Example>
        <Example note='aria-invalid="true"'>
          <Input aria-label="Email" aria-invalid defaultValue="alex@example" />
        </Example>
      </div>
    </div>
  );
}
```

## Props

| Component | Prop   | Type                | Default     |
| --------- | ------ | ------------------- | ----------- |
| `Input`   | `size` | `"sm" \| "default"` | `"default"` |

Every native `<input>` prop is forwarded, plus Base UI's `onValueChange`. Data attributes: `data-size`, `data-invalid`, `data-valid`, `data-disabled`.

## Brand rules

- **Do** keep 16px text on mobile, which avoids iOS zoom (built in).
- **Do** use `type` and `autoComplete` so browsers can help.
- **Do** set the width on the column (`Field` or `Form`), not on the input.
- **Don't** set the height with `h-*` or padding. Use `size`.
- **Don't** give fields a flat fill or a thick outline. They are recessed.

## Accessibility

- In a form, always inside a `Field` with a visible `FieldLabel`; on its own, give it an `aria-label`.
- Focus takes a softer edge, halfway from `--field-edge` to `--control-focus`, with no ring.
- Placeholder text is `--control-muted`: use it for examples, never for instructions people need.

---

- Import: `import { Input } from "@zonsh/ui"`
- Source: `packages/ui/src/components/input.tsx`
- Primitive: `@base-ui/react/input` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/input.md`)
