# Markdown Editor

```tsx
import { Button, Field, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import * as React from "react";

export function Basic() {
  const [comment, setComment] = React.useState("");
  return (
    <form
      className="flex w-full max-w-xl flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        setComment("");
      }}
    >
      <Field>
        <FieldLabel>Comment</FieldLabel>
        <MarkdownEditor
          name="comment"
          value={comment}
          onValueChange={setComment}
          placeholder="Review the change, ask a question, or suggest a fix"
        />
      </Field>
      <div className="flex justify-end">
        <Button type="submit" disabled={!comment.trim()}>
          Comment
        </Button>
      </div>
    </form>
  );
}
```

A recessed field for formatted text — a comment, a note, a ticket's description — stored as markdown. It writes like Notion and Slack: bold shows bold, no markdown marks show. `value` and `onValueChange` are markdown strings, so the text renders anywhere with `Response` and diffs cleanly.

## Usage

Its own entry, `@zonsh/ui/markdown-editor`, is built on [Tiptap](https://tiptap.dev), an optional peer — install its packages at one version. If you load styles in parts, add `styles/editor.css`.

```bash
pnpm add @tiptap/core @tiptap/pm @tiptap/react @tiptap/starter-kit @tiptap/extension-list @tiptap/extensions @tiptap/markdown
```

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";

<Field>
  <FieldLabel>Comment</FieldLabel>
  <MarkdownEditor name="comment" placeholder="Leave a comment" />
</Field>;
```

The props you'll reach for: `value` / `onValueChange` (or `name` to submit with the form), `placeholder`, and `toolbar` (`"top"`, `"bottom"`, `"none"`).

The toolbar holds the "Text ▾" block menu, marks, lists and blocks. Selecting text raises a bubble of marks; `/` opens a block menu; typed markdown (`**`, `- `, `# `, `> `, ```` ``` ````) turns into what it means. The field grows from `minRows` to `maxRows` lines, then scrolls.

## When to use

- Text people write and others read formatted: comments, messages, descriptions, notes, release notes.
- `mode="markdown"` for writers at home in markdown (a developer tool), or `modeToggle` to let each person switch.
- For a sentence or plain value, use `Input` or `Textarea`; for an AI chat prompt, `PromptInput`; for files alone, `FileDrop`.

## Examples

### Message composer

`toolbar="bottom"` and `submitOnEnter`: Enter sends, Shift+Enter breaks the line, Enter in a list or code block carries on, and ⌘Enter / Ctrl+Enter always sends. `mentions` takes `Mentions`-shaped triggers; a pick is a chip in the text and its name in the markdown.

```tsx
import { Button, Response } from "@zonsh/ui";
import { MarkdownEditor, type MarkdownEditorMentionOption, type MarkdownEditorMentionTrigger } from "@zonsh/ui/markdown-editor";
import { HashIcon, SendHorizontalIcon } from "lucide-react";
import * as React from "react";

const people: MarkdownEditorMentionOption[] = [
  { id: "u-ines", label: "Inés Moreau", description: "@ines" },
  { id: "u-tomasz", label: "Tomasz Wójcik", description: "@tomasz" },
  { id: "u-amara", label: "Amara Okafor", description: "@amara" },
  { id: "u-kenji", label: "Kenji Sato", description: "@kenji" },
];

const channels: MarkdownEditorMentionOption[] = [
  { id: "c-ceramics", label: "ceramics", icon: <HashIcon /> },
  { id: "c-glazes", label: "glazes", icon: <HashIcon /> },
  { id: "c-kiln-schedule", label: "kiln-schedule", icon: <HashIcon /> },
];

const triggers: MarkdownEditorMentionTrigger[] = [
  { char: "@", items: people, label: "People", allowSpaces: true },
  { char: "#", items: channels, label: "Channels", appearance: "text" },
];

interface Message {
  id: number;
  author: string;
  time: string;
  text: string;
}

export function MessageComposer() {
  const [messages, setMessages] = React.useState<Message[]>([
    {
      id: 1,
      author: "Amara Okafor",
      time: "09:12",
      text: "The **celadon** test tiles are out. Two crazed, the rest look even — photos in #glazes.",
    },
  ]);
  const [draft, setDraft] = React.useState("");
  const send = () => {
    if (!draft.trim()) return;
    setMessages((list) => [
      ...list,
      { id: list.length + 1, author: "Kenji Sato", time: "09:14", text: draft },
    ]);
    setDraft("");
  };
  return (
    <div className="flex w-full max-w-xl flex-col gap-4">
      <ol aria-label="Messages in #ceramics" className="flex flex-col gap-4">
        {messages.map((m) => (
          <li key={m.id} className="flex flex-col gap-1">
            <p className="flex items-baseline gap-2 text-sm">
              <span className="font-medium text-foreground">{m.author}</span>
              <span className="font-mono text-[11px] text-muted-foreground tabular-nums">{m.time}</span>
            </p>
            <Response smooth={false}>{m.text}</Response>
          </li>
        ))}
      </ol>
      <form
        className="flex items-end gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          send();
        }}
      >
        <MarkdownEditor
          aria-label="Message #ceramics"
          placeholder="Message #ceramics"
          value={draft}
          onValueChange={setDraft}
          submitOnEnter
          mentions={triggers}
          toolbar="bottom"
          tools={[
            "bold",
            "italic",
            "strikethrough",
            "link",
            "bulletList",
            "numberedList",
            "code",
            "codeBlock",
          ]}
          minRows={1}
          maxRows={8}
        />
        <Button type="submit" size="icon" aria-label="Send" disabled={!draft.trim()}>
          <SendHorizontalIcon className="rtl:-scale-x-100" />
        </Button>
      </form>
      <p className="text-[13px] text-muted-foreground">
        Enter sends, Shift+Enter starts a new line. Type @ for people, # for channels.
      </p>
    </div>
  );
}
```

### Document

`toolbar="none"`: formatting comes from "/", the selection bubble, typed markdown and shortcuts.

```tsx
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";

export function Document() {
  return (
    <div className="w-full max-w-2xl">
      <MarkdownEditor
        aria-label="Workshop plan"
        toolbar="none"
        minRows={10}
        maxRows={30}
        defaultValue={
          "## Glaze workshop, Saturday\n\nTwo sessions in the studio, ten places each. Bring an apron and clothes that can take a splash.\n\n### Before\n\n- [x] Order test tiles\n- [ ] Mix the celadon and the tenmoku\n- [ ] Book the kiln for Sunday night\n\n> Glazes look nothing like their fired colour. Label every bucket."
        }
      />
    </div>
  );
}
```

### Tables

GFM tables, one line per cell. The table button or `/table` inserts three columns; Tab and Shift+Tab move between cells (Tab in the last adds a row), Enter moves down. A "Table ▾" button adds or deletes rows and columns, or the table. Lists, headings and quotes are off inside a cell.

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";

export function Tables() {
  return (
    <Field className="w-full max-w-xl">
      <FieldLabel>Firing log</FieldLabel>
      <MarkdownEditor
        minRows={8}
        maxRows={20}
        defaultValue={
          "Bisque and glaze firings for the spring term.\n\n| Firing | Cone | Kiln | Done |\n| --- | :---: | --- | --- |\n| Bisque | 04 | Small electric | Yes |\n| Celadon | 10 | Gas | No |\n\nLog each firing on the day it is unloaded."
        }
      />
      <FieldDescription>Tab moves to the next cell; Tab in the last cell adds a row.</FieldDescription>
    </Field>
  );
}
```

### With attachments

Set `files`, `defaultFiles`, `onFilesChange` or `upload` to take files pasted (a screenshot arrives as an image), dropped or picked with the paperclip. `accept`, `maxSize` and `maxFiles` check them as `FileDrop` does; `onFileReject` hears why one was refused. Text copied from a spreadsheet or word processor still pastes as text.

Without `upload`, files are staged below the text (images as thumbnails, others as a row with a mono size) and sent with the form. With `upload`, "Uploading shot.png…" stands at the caret (`![Uploading shot.png…]()`) until the resolved markdown (`![shot.png](https://…)`) replaces it. Resolving to nothing keeps the file staged; a failure is marked below the text.

```tsx
import { Field, FieldDescription, FieldLabel, toast, type FileDropRejection } from "@zonsh/ui";
import { MarkdownEditor, type MarkdownEditorMentionOption } from "@zonsh/ui/markdown-editor";
import * as React from "react";

// people: as in the first example on this page that uses them.

/** Stands in for a real upload: an image comes back as markdown after a moment, anything else stays attached. */
function uploadFile(file: File) {
  return new Promise<string | null>((resolve) =>
    setTimeout(
      () => resolve(file.type.startsWith("image/") ? `![${file.name}](${URL.createObjectURL(file)})` : null),
      900,
    ),
  );
}

const MB = 1024 * 1024;

export function TicketDescription() {
  const [files, setFiles] = React.useState<File[]>(() => [
    new File(["Shelf, 120 × 40 cm, oak veneer"], "cutting-list.csv", { type: "text/csv" }),
  ]);
  return (
    <Field className="w-full max-w-xl">
      <FieldLabel>Description</FieldLabel>
      <MarkdownEditor
        defaultValue={
          "The shelf brackets in the assembly guide don't match the parts in the box.\n\n### What I checked\n\n- [x] The parts list against the box\n- [ ] A photo of the brackets\n\nThe guide shows **L-shaped** brackets; the box has flat plates marked `B-14`."
        }
        minRows={6}
        maxRows={16}
        files={files}
        onFilesChange={setFiles}
        upload={uploadFile}
        maxSize={10 * MB}
        mentions={[{ char: "@", items: people, label: "People", allowSpaces: true }]}
        onFileReject={(rejected: FileDropRejection[]) =>
          toast.error(`${rejected[0]!.file.name} is over 10 MB`, {
            description: "Attach a smaller file, or a link to it.",
          })
        }
      />
      <FieldDescription>
        Paste, drop or attach files. Images go into the text; other files are attached to the ticket.
      </FieldDescription>
    </Field>
  );
}
```

### Markdown view

`mode="markdown"` is a textarea: the toolbar types the marks, Enter continues and renumbers a list, Tab nests it, and a URL pasted over a selection links it. `preview` adds Write and Preview tabs, rendered with `Response` at the text's height so nothing jumps.

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";

export function MarkdownMode() {
  return (
    <Field className="w-full max-w-xl">
      <FieldLabel>Reading notes</FieldLabel>
      <MarkdownEditor
        mode="markdown"
        preview
        minRows={6}
        defaultValue={
          "### Week 3: Typography\n\nRead **chapters 4 and 5** before Thursday. Bring one question about _measure_, the length of a line.\n\n1. Set a paragraph at 45, 66 and 90 characters\n2. Compare them on a phone\n\n> The reader should not notice the type."
        }
      />
    </Field>
  );
}
```

### Switching views

`modeToggle` adds an MD toggle that switches views, keeping value and focus; `mode` / `onModeChange` remember each person's choice.

```tsx
import { Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import * as React from "react";

export function SwitchViews() {
  const [notes, setNotes] = React.useState(
    "Release **2.4** moves exports to the _Share_ menu.\n\n- CSV and JSON stay\n- PDF export is new",
  );
  return (
    <Field className="w-full max-w-xl">
      <FieldLabel>Release note</FieldLabel>
      <MarkdownEditor value={notes} onValueChange={setNotes} modeToggle minRows={4} />
      <FieldDescription>MD, at the end of the toolbar, shows the markdown that is saved.</FieldDescription>
    </Field>
  );
}
```

### Fewer tools

`tools` picks commands and order (`heading` is the block menu, `divider` a rule button); `tools={[]}` hides the toolbar. Shortcuts always work.

```tsx
import { Field, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";

export function Tools() {
  return (
    <Field className="w-full max-w-xl">
      <FieldLabel>Release note</FieldLabel>
      <MarkdownEditor
        tools={["bold", "italic", "code", "link", "bulletList"]}
        minRows={2}
        maxRows={6}
        placeholder="What changed, in a sentence or two"
      />
    </Field>
  );
}
```

### Markdown shortcuts

`markdownShortcuts={false}` leaves typed markdown as typed — for text where `#`, `*` and `-` mean themselves, like a recipe. The toolbar, menus, "/" and pasted markdown still format, and a typed URL still links.

```tsx
import { Field, FieldDescription, FieldLabel, Label, Switch } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import * as React from "react";

export function MarkdownShortcuts() {
  const [on, setOn] = React.useState(false);
  return (
    <div className="flex w-full max-w-xl flex-col gap-3">
      <Label className="self-start">
        <Switch checked={on} onCheckedChange={setOn} />
        Markdown shortcuts
      </Label>
      <Field>
        <FieldLabel>Recipe note</FieldLabel>
        <MarkdownEditor
          markdownShortcuts={on}
          minRows={3}
          placeholder="Try # Title, - item or **bold**"
          defaultValue="Bake at 220 °C for the first 20 minutes, then # 2 rack, lid off."
        />
        <FieldDescription>
          Off, what you type stays as typed — a # or a * is just a character. The toolbar, “/” and pasted
          markdown still format.
        </FieldDescription>
      </Field>
    </div>
  );
}
```

### States

A `Field` gives it label, description, error and the invalid edge. `name` submits the markdown; `required` asks for some. `disabled` dims it and turns the toolbar off; `readOnly` drops the toolbar; `maxLength` refuses typing and pasting past the limit.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import * as React from "react";

export function States() {
  const [text, setText] = React.useState("Fix");
  const short = text.trim().length < 20;
  return (
    // Two columns when the demo itself is wide enough, so a phone-width frame stacks them.
    <div className="@container w-full max-w-3xl">
      <div className="grid gap-6 @xl:grid-cols-2">
        <Field invalid={short}>
          <FieldLabel>Steps to reproduce</FieldLabel>
          <MarkdownEditor value={text} onValueChange={setText} minRows={3} maxLength={2000} />
          {short ? (
            <FieldError match>Write at least 20 characters, so someone else can follow the steps.</FieldError>
          ) : (
            <FieldDescription>A numbered list is easiest to follow.</FieldDescription>
          )}
        </Field>
        <Field disabled>
          <FieldLabel>Description</FieldLabel>
          <MarkdownEditor defaultValue="Locked while the ticket is **in review**." minRows={3} />
          <FieldDescription>Editing opens again when the review is done.</FieldDescription>
        </Field>
        <Field>
          <FieldLabel>Acceptance criteria</FieldLabel>
          <MarkdownEditor
            readOnly
            minRows={2}
            defaultValue={"- [x] Brackets match the guide\n- [ ] The guide is reprinted with **flat plates**"}
          />
          <FieldDescription>Set by the product owner.</FieldDescription>
        </Field>
        <Field>
          <FieldLabel>Summary</FieldLabel>
          <MarkdownEditor minRows={2} placeholder="One or two sentences for the release notes" />
        </Field>
      </div>
    </div>
  );
}
```

## Writing

Toolbar buttons are flat 30px `ToolbarButton`s (38px on touch) that rise when on at the caret; tooltips show the shortcut for the device. The "Text ▾" menu names the line: in a line of text, a pick starts a new line of that kind below; with a selection or on an empty line, it converts those lines. List, quote and code-block buttons toggle. The row never scrolls — divider, table, code block, quote, to-do and numbered lists, code, strikethrough and more fold one by one into a "…" menu.

The text is compact: Licht Sans 14px at 1.5 (16px on touch, to avoid zoom), blocks 6px apart, headings in Licht Light 20 and 17px then Licht Sans semibold 15px, mono inline code on a raised key, en-dash list markers, `Checkbox`-style task boxes, hairline-grid tables.

- **The bubble.** A selection raises the marks over it in the menu material. It never takes focus; Alt+F10 moves into it.
- **"/".** At a line's start or after a space: Text, Heading 1–3, the lists, Quote, Code block, Table, Divider, and Attach files when files are on. What follows filters it ("/h2"); Escape leaves the "/" as text. An empty line hints "Type / for commands"; an empty heading names its level.
- **Markdown as you type.** Inline marks on their closing character; `- `, `1. `, `[ ] `, `> `, `# `–`#### ` and ```` ``` ```` at a line's start; `[text](url)` and bare URLs link. Backspace right after undoes the conversion.
- **Links.** ⌘K, the link button or a click opens a popover to edit, open or remove one. Text typed at a link's end is plain.
- **Images.** Sit in the line; a click picks one and opens a popover to edit its alt text or remove it.
- **Blocks.** Backspace at the start of a heading, quote, code block or list item first removes its formatting, then joins lines.
- **Paste.** Rich text is cleaned to what markdown can hold; pasted markdown is read as markdown.
- ⌘Z / Ctrl+Z undoes any of it; ⇧⌘Z / Ctrl+Y redoes.

## Props

| Prop                     | Type                                                                  | Default    |
| ------------------------ | --------------------------------------------------------------------- | ---------- |
| `value` / `defaultValue` | `string`: markdown                                                    | `""`       |
| `onValueChange`          | `(value: string) => void`: markdown                                   | —          |
| `mode` / `defaultMode`   | `"rich" \| "markdown"`: the formatted text, or its markdown           | `"rich"`   |
| `onModeChange`           | `(mode) => void`                                                      | —          |
| `modeToggle`             | `boolean`: an MD toggle at the end of the toolbar                     | `false`    |
| `minRows` / `maxRows`    | `number`: the height it starts at and grows to, in lines              | `3` / `12` |
| `tools`                  | `MarkdownEditorCommand[]`: the toolbar's commands, in order; `heading` is the block menu, `table` inserts a table | all but `divider` |
| `toolbar`                | `"top" \| "bottom" \| "none"`: where the formatting row sits          | `"top"`    |
| `slashCommands`          | `boolean`: "/" opens the menu of blocks, and an empty line hints at it | `true`     |
| `markdownShortcuts`      | `boolean`: markdown typed as you go turns into what it means         | `true`     |
| `mentions`               | `MarkdownEditorMentionTrigger[]`: the rich view's `@` and `#` triggers | —         |
| `submitOnEnter`          | `boolean`: Enter submits the form, Shift+Enter breaks the line        | `false`    |
| `preview`                | `boolean`: Write and Preview tabs, in the markdown view               | `false`    |
| `files` / `defaultFiles` | `File[]`: the staged files                                            | `[]`       |
| `onFilesChange`          | `(files: File[]) => void`                                             | —          |
| `upload`                 | `(file: File) => Promise<string \| null \| undefined \| void>`        | —          |
| `accept`                 | `string`, as on a file input: `"image/*,.pdf"`                        | any file   |
| `maxSize`                | `number`: bytes per file                                              | —          |
| `maxFiles`               | `number`: files staged at once                                        | —          |
| `onFileReject`           | `(rejected: { file, reason: "type" \| "size" \| "count" }[]) => void` | —          |
| `ref`                    | `MarkdownEditorHandle`: `focus()`, `run(command)`, `insertText(text)`, `editor`, `textarea` | — |
| `textareaRef`            | `Ref<HTMLTextAreaElement>`: the markdown view's textarea              | —          |
| `children`               | parts that work with the editor, such as a mention menu               | —          |
| `labels`                 | `Partial<MarkdownEditorMessages>`                                     | English    |
| `disabled`               | `boolean`                                                             | `false`    |
| `readOnly`               | `boolean`: formatted and selectable, without the toolbar              | `false`    |
| `maxLength`              | `number`: characters of text (in the markdown view, of markdown)      | —          |
| `className`              | `string`: the visible field                                           | —          |

`id`, `name`, `form`, `placeholder`, `required`, `autoFocus`, `aria-label`, `aria-labelledby`, `aria-describedby`, `onFocus`, `onBlur`, `onKeyDown` and `onPaste` go to the text (the contenteditable, or the markdown view's textarea); `style` goes to the writing area. Your `onKeyDown` and `onPaste` run first — `event.preventDefault()` stops the editor acting. A form reset restores an uncontrolled editor's `defaultValue` and `defaultFiles`. Data attributes on the field: `data-mode` (`rich` or `markdown`), `data-tab` (`write` or `preview`), `data-dragging`, `data-disabled`, `data-readonly`. A `LocaleProvider` sets `labels` for every editor (`messages.markdownEditor`), German included.

### Mention triggers

Each trigger is shaped like a `Mentions` trigger: `char`, `items` (a list, or a possibly async function with `debounce`), `itemToString`, `itemToKey`, `renderItem`, `label`, `empty`, `allowSpaces`, `maxLength`, `limit` and `onSelect`, with the same keys. A pick is a mention node drawn as Mentions draws one (`<span data-slot="mention" data-appearance="chip" data-tone="violet" data-trigger="@">`). A trigger adds:

| Prop           | Type                                                         | Default                    |
| -------------- | ------------------------------------------------------------ | -------------------------- |
| `toMarkdown`   | `(item) => string`: what the mention is written as           | `"@" + itemToString(item)` |
| `fromMarkdown` | `(text) => { item, length } \| null`: read written ones back | a list's own items         |
| `appearance`   | `"chip" \| "text"`                                           | `"chip"`                   |
| `tone`         | a category tone, or `(item) => tone`                         | —                          |

Incoming markdown (value, paste, switch from the markdown view) turns mentions back into chips: with a list, by each item's `toMarkdown` text, longest first; with a function, by `fromMarkdown` (`[@ada](/u/ada)`, `<@U123>`). In the markdown view, host `Mentions` on the textarea, as below.

### What the markdown holds

The rich view reads and writes paragraphs, headings 1–4, bold, italic, strikethrough, inline code, links, quotes, bulleted, numbered and nested task lists, code blocks with their language, rules, line breaks, images with alt text, GFM tables with column alignment, and mentions — via [@tiptap/markdown](https://tiptap.dev/docs/editor/markdown), and tables on prosemirror-tables (in `@tiptap/pm`). Other spellings are normalised (`_a_` → `*a*`, `* item` → `- item`, unpadded cells), markdown characters are escaped (`2 \* 3`), and HTML is read as its formatting; anything else is dropped.

### Parts in `children`

`children` render beside the text and reach the editor through `useMarkdownEditor()`: `mode`, `value`, `disabled`, `readOnly`, `run(command)` and `insertText(text)`; in the rich view the Tiptap `editor`, in the markdown view `textareaRef` and `replaceRange(from, to, text)` — edits that keep the undo history. In the markdown view, pass the same ref to `Mentions` and the editor; Mentions then handles Enter, Tab and the arrows before the editor does.

```tsx
const ref = React.useRef<HTMLTextAreaElement>(null);

<MarkdownEditor mode="markdown" textareaRef={ref}>
  <Mentions inputRef={ref} triggers={triggers} />
</MarkdownEditor>;
```

## Brand rules

- **Do** keep the one primary action — Comment, Send, Create ticket — as a `Button` beside or under the field, never in the toolbar row; that row is for formatting.
- **Do** pick one place for formatting: the top row for a form field, under the text for a chat composer, none for long-form writing. The bubble and "/" are there in all three.
- **Do** tell people in a description what happens to a file they add.
- **Do** store and send the markdown. It renders with `Response`, in an email and in a diff.
- **Don't** colour the toolbar or the text. Commands are flat and muted; a mention's tone is the one colour, for kinds people must tell apart, and an error takes the destructive ink, with words.

## Accessibility

- The text is a `textbox` with `aria-multiline`, labelled by the `FieldLabel`, described by the `FieldDescription` and `FieldError`, and `aria-invalid` with the Field; clicking the label puts the caret in it.
- The toolbar is one tab stop before the text (after it with `toolbar="bottom"`), arrows inside. Buttons are named ("Bold"), carry `aria-keyshortcuts` and `aria-pressed`, keep the selection and return focus. The block menu is named for the line ("Turn into: Heading 2") with radio items.
- The selection bubble never takes focus by itself: Alt+F10 enters it, the arrows move along it, Escape returns to the text (Escape in the text closes it).
- The slash menu is a `listbox` named "Blocks", pointed at from the text like the mention list; a polite status says how many blocks match.
- Tab nests only in a list; elsewhere, and after Escape, Tab moves focus on, so the keyboard is never trapped.
- The mention list is a `listbox` the text points at with `aria-controls` and `aria-activedescendant`; a polite status says how many suggestions there are, or that they are loading.
- The link popover has a labelled field; Enter applies, Escape closes and returns focus to the text.
- Enter during IME composition picks its characters; it doesn't continue a list or send.
- An uploading file is read out by its spinner ("Uploading shot.png…"); a failed one says so in words beside a warning icon. Each staged file's remove button is named "Remove {name}".
- A table is a `table` with header cells; its menu button is named "Table" and never takes focus by itself — Alt+F10 moves to it. A picked image's popover has a labelled "Alt text" field.
- Read only, the text is a `textbox` with `aria-readonly`, selectable, its links and task boxes still read as they are.

### Keyboard

On Windows and Linux ⌘ is Ctrl (Ctrl+Shift for the shifted ones); on a Mac, Ctrl+B and Ctrl+K still move the caret. Both views have the same shortcuts.

| Key                        | Does                                                                |
| -------------------------- | ------------------------------------------------------------------- |
| ⌘B / ⌘I / ⇧⌘X / ⌘E          | Bold, italic, strikethrough, code                                   |
| ⌘K                         | Opens the link popover; Enter applies, Escape goes back             |
| ⇧⌘8 / ⇧⌘7 / ⇧⌘9             | Bulleted, numbered, to-do list                                      |
| ⇧⌘.                        | Quote                                                               |
| `/`                        | The menu of blocks: ↑ ↓ move, Enter or Tab picks, Escape closes     |
| Tab / Shift+Tab            | In a list, nests the item or moves it out; in a table, the next or the previous cell (Tab in the last adds a row); elsewhere, and after Escape, moves focus on |
| Enter                      | In a list, the next item; in a table, the cell below; on a picked image, into its alt text |
| Alt+F10                    | Into the bubble over a selection, or the table's menu               |
| Escape                     | Closes the bubble, a menu or a popover, back to the text            |
| ⌘Enter                     | Submits the form; Enter alone with `submitOnEnter`                  |
| ⌘Z / ⇧⌘Z                    | Undo, redo                                                          |

---

- Import: `import { MarkdownEditor, useMarkdownEditor } from "@zonsh/ui/markdown-editor"`
- Source: `packages/ui/src/components/markdown-editor.tsx`
