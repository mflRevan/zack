# Prompt Input

```tsx
import { PromptInput, PromptInputAttachButton, PromptInputButton, PromptInputSubmit, PromptInputTextarea, PromptInputToolbar, PromptInputTools } from "@zonsh/ui";
import { GlobeIcon } from "lucide-react";
import * as React from "react";

export function Basic() {
  const [sent, setSent] = React.useState<string | null>(null);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <PromptInput onSubmit={(text) => setSent(text)} aria-label="Ask the assistant">
        <PromptInputTextarea placeholder="Ask about your notes" />
        <PromptInputToolbar>
          <PromptInputTools>
            <PromptInputAttachButton onFiles={() => undefined} />
            <PromptInputButton aria-label="Search the web">
              <GlobeIcon />
            </PromptInputButton>
          </PromptInputTools>
          <PromptInputSubmit />
        </PromptInputToolbar>
      </PromptInput>
      <p className="m-0 font-mono text-xs text-muted-foreground">
        {sent ? `Sent: ${sent}` : "Type past the send button, or press Shift + Enter"}
      </p>
    </div>
  );
}
```

The prompt bar of an AI chat, built on `InputGroup`: one 38px line with tools, the prompt and a round send button. When the text reaches the send button or gets a second line, the bar **morphs** — the text takes the full width and the tools glide into a toolbar under it (200ms on `--ease-glide`), the caret staying put — and morphs back when it fits again.

## Usage

```tsx
import {
  PromptInput,
  PromptInputSubmit,
  PromptInputTextarea,
  PromptInputToolbar,
  PromptInputTools,
} from "@zonsh/ui";

<PromptInput status={status} onSubmit={(text) => send(text)} onStop={stop}>
  <PromptInputTextarea placeholder="Ask about your notes" />
  <PromptInputToolbar>
    <PromptInputTools>{/* PromptInputAttachButton, PromptInputButton … */}</PromptInputTools>
    <PromptInputSubmit />
  </PromptInputToolbar>
</PromptInput>;
```

- `onSubmit` gets the trimmed prompt; uncontrolled, the field then clears (`value` / `onValueChange` control it).
- `status` follows the reply: `ready`, `submitted`, `streaming` or `error`.
- `onStop` turns the spinner into a Stop button.

Stacked, the text grows to 240px, then scrolls. On one line a long placeholder ends in "…"; stacked, it wraps.

## When to use

- The input at the bottom of an AI chat, or wherever someone writes a request for a model.
- A one-line search is `Input` or `InputGroup`; a long note that is not sent, `Textarea`.

## Examples

### With attachments

With `onFiles`, the bar takes screenshots pasted with ⌘V / Ctrl+V and dropped files (its edge lights while you drag); `PromptInputAttachButton` opens the picker. Images show as 56px thumbnails that open a preview; other files as a mono key with the name. Copied text still pastes as text, spreadsheet cells included. Keep the files in your state, render a `PromptInputAttachment` per file in `PromptInputHeader`, and set `allowEmpty` while any are attached.

```tsx
import { PromptInput, PromptInputAttachButton, PromptInputAttachment, PromptInputHeader, PromptInputSubmit, PromptInputTextarea, PromptInputToolbar, PromptInputTools } from "@zonsh/ui";
import * as React from "react";

/** A file in the prompt: a picked or pasted `File`, or one already uploaded (`src`). */
type Attached = { id: number; file?: File; name: string; src?: string; type?: string };

export function WithAttachments() {
  // Starts with a screenshot (a picture of one of these docs' own demos) and a PDF already attached.
  const [files, setFiles] = React.useState<Attached[]>([
    {
      id: 1,
      name: "screenshot.png",
      src: `${import.meta.env.BASE_URL}files/package-updates.png`,
      type: "image/png",
    },
    { id: 2, name: "project-brief.pdf", type: "application/pdf" },
  ]);
  const next = React.useRef(3);
  const add = (list: File[]) =>
    setFiles((current) => [
      ...current,
      ...list.map((file) => ({ id: next.current++, file, name: file.name })),
    ]);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <PromptInput onFiles={add} allowEmpty={files.length > 0} aria-label="Ask the assistant">
        {files.length > 0 && (
          <PromptInputHeader>
            {files.map((f) => (
              <PromptInputAttachment
                key={f.id}
                file={f.file}
                name={f.name}
                src={f.src}
                type={f.type}
                onRemove={() => setFiles((list) => list.filter((x) => x.id !== f.id))}
              />
            ))}
          </PromptInputHeader>
        )}
        <PromptInputTextarea placeholder="Does the screenshot match the brief?" />
        <PromptInputToolbar>
          <PromptInputTools>
            <PromptInputAttachButton onFiles={add} accept="image/*,.pdf" />
          </PromptInputTools>
          <PromptInputSubmit />
        </PromptInputToolbar>
      </PromptInput>
      <p className="m-0 font-mono text-xs text-muted-foreground">
        Paste a screenshot, drop files on the bar, or pick them
      </p>
    </div>
  );
}
```

### With a menu

A model picker — a `Menu` on a `PromptInputButton`, opening upwards — in `PromptInputTools side="end"`, and an on/off web search at the start; a tool that is on takes `aria-pressed` and `data-current`. With this much in the toolbar, set `stacked` so a phone keeps room to write (unstacked, it stacks itself when the text gets too narrow). Keep it to one or two menus.

```tsx
import { Menu, MenuContent, MenuGroup, MenuGroupLabel, MenuRadioGroup, MenuRadioItem, MenuTrigger, PromptInput, PromptInputAttachButton, PromptInputButton, PromptInputSubmit, PromptInputTextarea, PromptInputToolbar, PromptInputTools } from "@zonsh/ui";
import { ChevronDownIcon, GlobeIcon } from "lucide-react";
import * as React from "react";

/* Illustrative model names for the picker, not real products. */
const models = [
  { id: "quick", name: "Quick", note: "Short answers, fast" },
  { id: "balanced", name: "Balanced", note: "Everyday questions" },
  { id: "thorough", name: "Thorough", note: "Takes its time, reads everything" },
];

export function WithMenu() {
  const [model, setModel] = React.useState("balanced");
  const [web, setWeb] = React.useState(false);
  const [sent, setSent] = React.useState<string | null>(null);
  const current = models.find((m) => m.id === model)!;
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      {/* Stacked: the text keeps its own row, and the toolbar has room for the picker. */}
      <PromptInput stacked onSubmit={(text) => setSent(text)} aria-label="Ask the assistant">
        <PromptInputTextarea placeholder="Ask about your notes" />
        <PromptInputToolbar>
          <PromptInputTools>
            <PromptInputAttachButton onFiles={() => undefined} />
            {/* An on/off tool: pressed, it sits raised like a current item. */}
            <PromptInputButton
              aria-label="Search the web"
              aria-pressed={web}
              data-current={web ? "" : undefined}
              onClick={() => setWeb((on) => !on)}
            >
              <GlobeIcon />
            </PromptInputButton>
          </PromptInputTools>
          <PromptInputTools side="end">
            {/* The model picker, beside send: a Menu whose trigger is a tool button naming the choice. */}
            <Menu>
              <MenuTrigger render={<PromptInputButton aria-label={`Model: ${current.name}`} />}>
                {current.name}
                <ChevronDownIcon />
              </MenuTrigger>
              <MenuContent side="top" align="end">
                <MenuGroup>
                  <MenuGroupLabel>Model</MenuGroupLabel>
                  <MenuRadioGroup value={model} onValueChange={(v) => setModel(String(v))}>
                    {models.map((m) => (
                      <MenuRadioItem key={m.id} value={m.id}>
                        <span className="flex flex-col gap-0.5 py-1">
                          <span className="text-foreground">{m.name}</span>
                          <span className="text-xs text-muted-foreground">{m.note}</span>
                        </span>
                      </MenuRadioItem>
                    ))}
                  </MenuRadioGroup>
                </MenuGroup>
              </MenuContent>
            </Menu>
          </PromptInputTools>
          <PromptInputSubmit />
        </PromptInputToolbar>
      </PromptInput>
      <p className="m-0 font-mono text-xs text-muted-foreground">
        {sent
          ? `Sent to ${current.name}${web ? " with web search" : ""}: ${sent}`
          : `${current.name} · web search ${web ? "on" : "off"}`}
      </p>
    </div>
  );
}
```

### Streaming

`submitted` shows a spinner, `streaming` a stop square, cross-fading in place. With `onStop` both are a Stop button, which never sends the prompt; without it the button is a disabled "Waiting for the reply". Sending waits for `ready` or `error`.

```tsx
import { PromptInput, PromptInputAttachButton, PromptInputSubmit, PromptInputTextarea, PromptInputToolbar, PromptInputTools, type PromptInputStatus } from "@zonsh/ui";
import * as React from "react";

export function Streaming() {
  const [status, setStatus] = React.useState<PromptInputStatus>("ready");
  const timers = React.useRef<ReturnType<typeof setTimeout>[]>([]);
  React.useEffect(() => () => timers.current.forEach(clearTimeout), []);
  const send = () => {
    setStatus("submitted");
    timers.current.push(setTimeout(() => setStatus("streaming"), 900));
    timers.current.push(setTimeout(() => setStatus("ready"), 4200));
  };
  const stop = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
    setStatus("ready");
  };
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <PromptInput
        defaultValue="Summarise this week's meeting notes"
        status={status}
        onSubmit={send}
        onStop={stop}
        aria-label="Ask the assistant"
      >
        <PromptInputTextarea />
        <PromptInputToolbar>
          <PromptInputTools>
            <PromptInputAttachButton onFiles={() => undefined} />
          </PromptInputTools>
          <PromptInputSubmit />
        </PromptInputToolbar>
      </PromptInput>
      <p className="m-0 font-mono text-xs text-muted-foreground">status: {status}</p>
    </div>
  );
}
```

## Props

| Component                 | Prop                     | Type                                                     | Default                             |
| ------------------------- | ------------------------ | -------------------------------------------------------- | ----------------------------------- |
| `PromptInput`             | `value` / `defaultValue` | `string`                                                 | `""`                                |
|                           | `onValueChange`          | `(value: string) => void`                                | —                                   |
|                           | `onSubmit`               | `(value: string, event) => void`                         | —                                   |
|                           | `status`                 | `"ready" \| "submitted" \| "streaming" \| "error"`       | `"ready"`                           |
|                           | `onStop`                 | `() => void`                                             | —                                   |
|                           | `onFiles`                | `(files: File[]) => void` — pasted and dropped files     | —                                   |
|                           | `allowEmpty`             | `boolean` — send without text                            | `false`                             |
|                           | `stacked`                | `boolean` — always stacked: the text on its own row      | `false`                             |
|                           | `disabled`               | `boolean`                                                | `false`                             |
| `PromptInputTextarea`     | `placeholder`            | `string`                                                 | `"Ask anything"`                    |
| `PromptInputAttachment`   | `file`                   | `File` — images preview, the rest show their name        | —                                   |
|                           | `name` / `src` / `type`  | for a file already uploaded: its name, URL and MIME type | —                                   |
|                           | `onRemove` / `labels`    | `() => void` / `{ remove?, preview? }`                   | Remove · Preview name               |
| `PromptInputAttachButton` | `onFiles`                | `(files: File[]) => void`                                | —                                   |
|                           | `accept` / `multiple`    | as on `<input type="file">`                              | any / `true`                        |
|                           | `label`                  | `string` — accessible name                               | `"Attach files"`                    |
| `PromptInputTools`        | `side`                   | `"start" \| "end"` — `end` sits beside send              | `"start"`                           |
| `PromptInputButton`       | `variant` / `size`       | `InputGroupButton` props                                 | `ghost`, by content                 |
| `PromptInputSubmit`       | `labels`                 | `{ send?, stop?, waiting? }`                             | Send · Stop · Waiting for the reply |

`PromptInput` renders a `<form>` and forwards its props. Data attributes: `data-status` and `data-layout` (`inline` / `stacked`) on the form, `data-dragging` while files are dragged over, `data-kind` (`image` / `file`) on attachments. Default words come from `messages.promptInput`.

## Brand rules

- **Do** keep send the only primary in the bar. Tools are ghost; a model picker is a dense `Select`.
- **Do** write the placeholder as a question someone would ask here ("Ask about your notes"), not "Type a message…".
- **Don't** set a fixed height. The bar is one line until the prompt needs more.
- **Don't** preview documents as images. A PDF is a name; only pictures get a thumbnail.

## Accessibility

- Name the form with `aria-label` ("Ask the assistant").
- The morph never moves focus or the caret; under reduced motion it is instant.
- The bar has no focus edge — the caret marks it; its buttons keep the 2px outline.
- A long placeholder's "…" is an `aria-hidden` copy; screen readers get the whole placeholder.
- Every button has a name. While a reply is on its way it is Stop, or the disabled "Waiting for the reply" without `onStop`; send is also disabled while the prompt is empty (unless `allowEmpty`).
- A thumbnail is a button, "Preview <name>", opening a dialog; each remove button is "Remove <name>".

### Keyboard

| Key           | What it does                                                                      |
| ------------- | --------------------------------------------------------------------------------- |
| Enter         | Sends the prompt, unless it is empty or a reply is on its way                     |
| Shift+Enter   | Adds a line                                                                       |
| Escape        | Stops the reply on its way, as the stop button does, when `onStop` is set         |
| ⌘V / Ctrl+V   | Pastes text; with `onFiles`, attaches a pasted screenshot or image                |
| Tab           | Moves between the attachments' buttons, the prompt, the tools and the send button |
| Enter / Space | Opens an image's preview, on its thumbnail; Escape closes it                      |

The Enter that confirms an input method's text does not send.

---

- Import: `import { PromptInput, PromptInputHeader, PromptInputAttachment, PromptInputAttachButton, PromptInputTextarea, PromptInputToolbar, PromptInputTools, PromptInputButton } from "@zonsh/ui"`
- Source: `packages/ui/src/components/prompt-input.tsx`
