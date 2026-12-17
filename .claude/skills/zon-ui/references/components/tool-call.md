# Tool Call

```tsx
import { ToolCall, ToolCallInput, ToolCallOutput } from "@zonsh/ui";
import { PackageSearchIcon } from "lucide-react";

/* Illustrative tool calls, not real data. */
const found = [
  { order: "#1048", customer: "Ana Ruiz", items: 2, waitingFor: "Packing" },
  { order: "#1051", customer: "Tom Becker", items: 1, waitingFor: "Stock" },
  { order: "#1053", customer: "Mei Lin", items: 3, waitingFor: "Address check" },
];

export function Basic() {
  return (
    <div className="w-full max-w-2xl">
      <ToolCall name="search_orders" status="completed" icon={<PackageSearchIcon />} defaultOpen>
        <ToolCallInput input={{ status: "not_shipped", limit: 10 }} />
        <ToolCallOutput output={found} />
      </ToolCall>
    </div>
  );
}
```

A tool the model called, as a folding card: the name in mono, the status as a tag. Opened: the parameters and result as coloured code, or your own rendering.

## Usage

```tsx
import { ToolCall, ToolCallInput, ToolCallOutput } from "@zonsh/ui";

<ToolCall name="search_orders" status="completed">
  <ToolCallInput input={part.input} />
  <ToolCallOutput output={part.output} />
</ToolCall>;
```

- `ToolCall.status` — pending, running, completed or error.
- `ToolCallOutput.output` — the result; `errorText` for a failure.
- `ToolCallInput.language` — colours a string input.

## When to use

- One per tool used in a reply; thinking between tools is `Reasoning`.

## Examples

### States

A failed call shows its error in words, with an icon.

```tsx
import { ToolCall, ToolCallInput, ToolCallOutput } from "@zonsh/ui";
import { MailIcon, PackageSearchIcon } from "lucide-react";

// found: as in the first example on this page that uses them.

export function States() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <ToolCall name="email_customer" status="pending" icon={<MailIcon />}>
        <ToolCallInput input={{ order: "#1051", template: "back_in_stock_soon" }} />
      </ToolCall>
      <ToolCall name="search_orders" status="running" icon={<PackageSearchIcon />}>
        <ToolCallInput input={{ status: "not_shipped" }} />
      </ToolCall>
      <ToolCall name="search_orders" status="completed" icon={<PackageSearchIcon />}>
        <ToolCallInput input={{ status: "not_shipped" }} />
        <ToolCallOutput output={found} />
      </ToolCall>
      <ToolCall name="refund_order" status="error" defaultOpen>
        <ToolCallInput input={{ order: "#1046", amount: 24.9 }} />
        <ToolCallOutput errorText="The payment provider did not answer. Nothing was refunded; the order is unchanged." />
      </ToolCall>
    </div>
  );
}
```

### A command

A string shows as is; `language` colours it.

```tsx
import { ToolCall, ToolCallInput, ToolCallOutput } from "@zonsh/ui";
import { TerminalIcon } from "lucide-react";

/** A command and what it printed: a string input in its own language. */
export function Command() {
  return (
    <div className="w-full max-w-2xl">
      <ToolCall name="run_command" status="completed" icon={<TerminalIcon />} defaultOpen>
        <ToolCallInput label="Command" language="bash" input={'git log --oneline -3 -- "src/orders"'} />
        <ToolCallOutput
          label="Output"
          output={`a41c9e2 Hold back orders waiting for stock
7d03b18 Show the packing step on the order page
c92f5a0 Check addresses before an order ships`}
        />
      </ToolCall>
    </div>
  );
}
```

## Props

| Component        | Prop        | Type                                                                                                       | Default                               |
| ---------------- | ----------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| `ToolCall`       | `name`      | `string`                                                                                                   | —                                     |
|                  | `status`    | `"pending" \| "running" \| "completed" \| "error"`                                                         | —                                     |
|                  | `icon`      | `ReactNode` — 14px                                                                                         | a wrench                              |
|                  | `labels`    | `Partial<ToolCallMessages>` — the status labels, and `parameters`, `result` and `failure` for the headings | Pending · Running · Completed · Error |
|                  | `highlight` | `boolean` — colour the input and output as code                                                            | `true`                                |
| `ToolCallInput`  | `input`     | `unknown` — objects show as JSON                                                                           | —                                     |
|                  | `language`  | `string` — for a string input, e.g. `"bash"`                                                               | —                                     |
|                  | `label`     | `ReactNode` — the heading                                                                                  | Parameters                            |
| `ToolCallOutput` | `output`    | `unknown`, or `children` for your own rendering                                                            | —                                     |
|                  | `errorText` | `string`                                                                                                   | —                                     |
|                  | `language`  | `string` — for a string output, e.g. `"html"`                                                              | —                                     |
|                  | `label`     | `ReactNode` — the heading                                                                                  | Result, or Error with `errorText`     |

`ToolCall` takes Base UI `Collapsible` props (`defaultOpen`, `open`); `data-status`. A `LocaleProvider` sets the labels (`messages.toolCall`).

## Brand rules

- **Do** keep calls folded: they are for checking, not reading first.
- **Do** say in an error what it means: "Nothing was refunded; the order is unchanged."
- **Don't** colour pending or running.

## Accessibility

- The header is a button with `aria-expanded`; the status is text in it, and the spinner announces its label. Errors use colour, an icon and words.

### Keyboard

| Key           | What it does                                                                                                                                |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Enter / Space | Opens or closes the parameters and result from the header                                                                                   |
| Tab           | Moves from the header into the open panel — its code blocks scroll with the arrow keys and have their copy buttons — or on to the next call |

---

- Import: `import { ToolCall, ToolCallInput, ToolCallOutput } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tool-call.tsx`
