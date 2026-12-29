# Input Group

```tsx
import { InputGroup, InputGroupAddon, InputGroupInput, KbdShortcut } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

export function Basic() {
  return (
    <InputGroup className="w-full max-w-sm">
      <InputGroupInput type="search" placeholder="Search components" aria-label="Search components" />
      <InputGroupAddon>
        <SearchIcon />
      </InputGroupAddon>
      <InputGroupAddon align="inline-end">
        <KbdShortcut keys={["mod", "K"]} />
      </InputGroupAddon>
    </InputGroup>
  );
}
```

One recessed field — 10px corners, 38px (30px with `size="sm"`) — with addons inside its edge: a 16px icon, a Licht Mono prefix, a `Kbd`, or a small raised button. The input has no border of its own; on focus the whole group takes the softer edge of a focused field, halfway to `--control-focus`, with no ring, so it reads as one object.

## Usage

```tsx
import { InputGroup, InputGroupAddon, InputGroupInput } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

<InputGroup>
  <InputGroupInput placeholder="Search components" aria-label="Search components" />
  <InputGroupAddon>
    <SearchIcon />
  </InputGroupAddon>
</InputGroup>;
```

- `align` on `InputGroupAddon` — `inline-start` (default), `inline-end`, `block-start` / `block-end` for a toolbar. Keep the control first in the source; `align` places the addons.
- `size` on `InputGroup` — `"sm"` for the dense field.
- `size` / `variant` on `InputGroupButton` — `"icon"` is a 30px round button for the 38px field.

## When to use

- A hint inside the field: a search icon, `https://`, a unit, a domain suffix.
- A small action on the value: copy, clear, show password.
- A textarea with a toolbar under it: a count and a Send button.
- A form action (Submit, Save) is a `Button` beside the field; to join them edge to edge, `ButtonGroup`. No addons: `Input`.

## Examples

### Prefix

A mono `InputGroupText` for a fixed part of the value.

```tsx
import { Field, FieldDescription, FieldLabel, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from "@zonsh/ui";

export function Prefix() {
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Your website</FieldLabel>
      <InputGroup>
        <InputGroupInput placeholder="example.com" inputMode="url" />
        <InputGroupAddon>
          <InputGroupText>https://</InputGroupText>
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>Shown on your public profile, next to your name.</FieldDescription>
    </Field>
  );
}
```

### Copy button

```tsx
import { Field, FieldLabel, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@zonsh/ui";
import { CheckIcon, CopyIcon } from "lucide-react";
import * as React from "react";

export function CopyButton() {
  const [copied, setCopied] = React.useState(false);
  const value = "https://zon.sh/ui/brand.md";

  React.useEffect(() => {
    if (!copied) return;
    const timeout = window.setTimeout(() => setCopied(false), 2000);
    return () => window.clearTimeout(timeout);
  }, [copied]);

  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Brand portal</FieldLabel>
      <InputGroup>
        <InputGroupInput readOnly value={value} className="font-mono text-[13px] pointer-coarse:text-base" />
        <InputGroupAddon align="inline-end">
          <InputGroupButton
            size="icon"
            aria-label={copied ? "Copied" : "Copy link"}
            onClick={() => {
              void navigator.clipboard?.writeText(value);
              setCopied(true);
            }}
          >
            {copied ? <CheckIcon /> : <CopyIcon />}
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
    </Field>
  );
}
```

### Textarea toolbar

`align="block-end"` puts a toolbar under the textarea, at least 140px tall together, with no resize handle. The textarea grows to 240px, then scrolls (`field-sizing: content`; elsewhere it keeps its height).

```tsx
import { Field, FieldLabel, InputGroup, InputGroupAddon, InputGroupButton, InputGroupText, InputGroupTextarea } from "@zonsh/ui";
import { ArrowUpIcon } from "lucide-react";
import * as React from "react";

export function Composer() {
  const [text, setText] = React.useState("");
  const max = 500;

  return (
    <Field className="w-full max-w-lg">
      <FieldLabel>Leave a comment</FieldLabel>
      <InputGroup>
        <InputGroupTextarea
          value={text}
          onValueChange={(next) => setText(String(next))}
          maxLength={max}
          placeholder="The section on night trains was useful. Is the Vienna route still running in winter?"
        />
        <InputGroupAddon align="block-end">
          <InputGroupText className="pl-1.5">
            {text.length}/{max}
          </InputGroupText>
          <InputGroupButton variant="primary" className="ml-auto" disabled={text.trim().length === 0}>
            Send
            <ArrowUpIcon />
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
    </Field>
  );
}
```

### Clear button

`InputGroupClearButton` erases the text right to left (150ms), clears the value and returns focus to the field. While the field is empty it fades out and can't be clicked or tabbed to. Pass `onClear` to clear your state; without it, it empties an uncontrolled input and fires its change event. Name it with `label` ("Clear search"). Enter, Space and reduced motion clear at once.

```tsx
import { InputGroup, InputGroupAddon, InputGroupClearButton, InputGroupInput } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";
import * as React from "react";

export function ClearButton() {
  const [query, setQuery] = React.useState("Night trains");

  return (
    <InputGroup className="w-full max-w-sm">
      <InputGroupInput
        value={query}
        onValueChange={(next) => setQuery(String(next))}
        placeholder="Search articles"
        aria-label="Search articles"
      />
      <InputGroupAddon>
        <SearchIcon />
      </InputGroupAddon>
      <InputGroupAddon align="inline-end">
        <InputGroupClearButton label="Clear search" onClear={() => setQuery("")} />
      </InputGroupAddon>
    </InputGroup>
  );
}
```

### Password

`InputGroupPasswordToggle` is a ghost icon button whose eye takes a slash while the password shows, uncovering the text left to right (about 330ms; never blocking input; skipped under reduced motion). Its name stays "Show password" (`label`) and `aria-pressed` gives the state. Switch the input's `type` with the same state.

```tsx
import { Field, FieldLabel, InputGroup, InputGroupAddon, InputGroupInput, InputGroupPasswordToggle } from "@zonsh/ui";
import * as React from "react";

export function Password() {
  const [visible, setVisible] = React.useState(false);
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Password</FieldLabel>
      <InputGroup>
        <InputGroupInput
          type={visible ? "text" : "password"}
          autoComplete="current-password"
          spellCheck={false}
          defaultValue="correct horse"
        />
        <InputGroupAddon align="inline-end">
          <InputGroupPasswordToggle visible={visible} onVisibleChange={setVisible} />
        </InputGroupAddon>
      </InputGroup>
    </Field>
  );
}
```

### Sizes

Dense groups take 24px buttons (`size="sm"` / `"icon-sm"`). Corners stay concentric: 10 − 3 = 7px at 38px, 10 − 2 = 8px at 30px, from `--radius-control`, `--control-inset` and `--control-inset-sm`.

```tsx
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@zonsh/ui";
import { SearchIcon } from "lucide-react";

export function Sizes() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      <InputGroup size="sm">
        <InputGroupInput placeholder="Filter rows" aria-label="Filter rows" />
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupAddon align="inline-end">
          <InputGroupButton size="sm">Apply</InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
      <InputGroup>
        <InputGroupInput placeholder="Filter rows" aria-label="Filter rows" />
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupAddon align="inline-end">
          <InputGroupButton>Apply</InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
    </div>
  );
}
```

### States

Inside `Field invalid`, the group shows the destructive border and ring.

```tsx
import { Field, FieldError, FieldLabel, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from "@zonsh/ui";

function Invalid() {
  return (
    <Field invalid className="w-full max-w-sm">
      <FieldLabel>Team size</FieldLabel>
      <InputGroup>
        <InputGroupInput defaultValue="0" inputMode="numeric" className="font-mono tabular-nums" />
        <InputGroupAddon align="inline-end">
          <InputGroupText>people</InputGroupText>
        </InputGroupAddon>
      </InputGroup>
      <FieldError match>Enter at least one person.</FieldError>
    </Field>
  );
}

function Disabled() {
  return (
    <Field disabled className="w-full max-w-sm">
      <FieldLabel>Workspace address</FieldLabel>
      <InputGroup>
        <InputGroupInput defaultValue="cologne-office" />
        <InputGroupAddon align="inline-end">
          <InputGroupText>.zon.sh</InputGroupText>
        </InputGroupAddon>
      </InputGroup>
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

| Component                  | Prop                          | Type                                                             | Default           |
| -------------------------- | ----------------------------- | ---------------------------------------------------------------- | ----------------- |
| `InputGroup`               | `size`                        | `"sm" \| "default"`                                              | `"default"`       |
| `InputGroupAddon`          | `align`                       | `"inline-start" \| "inline-end" \| "block-start" \| "block-end"` | `"inline-start"`  |
| `InputGroupButton`         | `variant`                     | `"secondary" \| "ghost" \| "primary"`                            | `"secondary"`     |
| `InputGroupButton`         | `size`                        | `"default"` (30px) \| `"sm"` (24px) \| `"icon"` \| `"icon-sm"`   | `"default"`       |
| `InputGroupPasswordToggle` | `visible` / `onVisibleChange` | `boolean` / `(visible) => void`                                  | —                 |
| `InputGroupPasswordToggle` | `label`                       | `string` — one name for both states                              | `"Show password"` |
| `InputGroupClearButton`    | `onClear`                     | `() => void` — clear your state; omit for an uncontrolled input  | —                 |
| `InputGroupClearButton`    | `label`                       | `string`                                                         | `"Clear"`         |

`InputGroupInput` takes every Base UI `Input` prop (`value`, `defaultValue`, `onValueChange`, …). `InputGroupTextarea` takes Base UI `Field.Control` props. `InputGroupButton` takes Base UI `Button` props. `InputGroupText` is a `<span>`. Data attributes: group `data-size`; addon `data-align`; button `data-variant` and `data-size`; the control has `data-slot="input-group-control"`.

The password toggle's and the clear button's default names come from `messages.inputGroup` (`showPassword`, `clear`).

## Brand rules

- **Do** keep addons quiet: muted icons and mono text. The value is what people read.
- **Do** size inner buttons to the field: 30px in the 38px group, 24px in the 30px group.
- **Don't** give an inner button its own radius.
- **Do** use `primary` only for the view's one action, such as Send in a composer.
- **Don't** give the inner input its own border, background or focus ring.
- **Don't** put more than two buttons in a group; use a textarea toolbar.

## Accessibility

- The group is `role="group"`; the input or textarea is the labelled control — use a `Field` with a `FieldLabel`, or `aria-label`.
- Icon-only buttons need an `aria-label`. A button whose icon changes (copy → check) changes its label; a toggle keeps its name and sets `aria-pressed`.
- Clicking an addon's icon or padding focuses the control.
- Focus gives the whole group the softer edge of a focused field (halfway to `--control-focus`), no ring; its buttons keep the 2px ring for keyboard focus.

### Keyboard

| Key           | What it does                                                                                       |
| ------------- | -------------------------------------------------------------------------------------------------- |
| Tab           | Moves to the control and to each button in the addons, in order                                    |
| Enter / Space | Presses the focused addon button; the clear button clears at once and returns focus to the control |

The control keeps its own keys. The clear button leaves the Tab order while the field is empty.

---

- Import: `import { InputGroup, InputGroupInput, InputGroupTextarea, InputGroupAddon, InputGroupText, InputGroupButton, InputGroupPasswordToggle, InputGroupClearButton } from "@zonsh/ui"`
- Source: `packages/ui/src/components/input-group.tsx`
- Primitive: `@base-ui/react/input` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/input.md`)
