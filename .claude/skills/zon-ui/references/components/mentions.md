# Mentions

```tsx
import { Avatar, Field, FieldDescription, FieldLabel, Mentions, type MentionsTrigger, Textarea } from "@zonsh/ui";
import { AlarmClockIcon, CircleDotIcon, UserPlusIcon } from "lucide-react";
import * as React from "react";

interface Person {
  id: string;
  label: string;
  description: string;
}

const people: Person[] = [
  { id: "mira", label: "Mira Okafor", description: "@mira" },
  { id: "jonas", label: "Jonas Weber", description: "@jonas" },
  { id: "ada", label: "Ada Lindqvist", description: "@ada" },
  { id: "tomas", label: "Tomás Ibarra", description: "@tomas" },
  { id: "lena", label: "Lena Hofmann", description: "@lena" },
  { id: "kofi", label: "Kofi Mensah", description: "@kofi" },
];

const mention: MentionsTrigger<Person> = {
  char: "@",
  label: "People",
  items: people,
  // The handle goes into the text; the list shows the name.
  insert: (person) => `@${person.id} `,
  // Finds the handles already in the text, so a saved draft shows its mentions too.
  pattern: new RegExp(`@(${people.map((p) => p.id).join("|")})`),
  renderItem: (person) => (
    <>
      <Avatar size="sm" name={person.label} aria-hidden />
      <span className="min-w-0 flex-1 truncate">{person.label}</span>
      <span className="shrink-0 font-mono text-xs text-muted-foreground">{person.description}</span>
    </>
  ),
};

interface Issue {
  id: string;
  label: string;
  description: string;
}

const issues: Issue[] = [
  { id: "412", label: "Footnotes are dropped in the EPUB export", description: "#412" },
  { id: "409", label: "Table of contents skips level-three headings", description: "#409" },
  { id: "398", label: "Smart quotes break inline code", description: "#398" },
  { id: "377", label: "Spellcheck ignores the project dictionary", description: "#377" },
  { id: "351", label: "Images lose their alt text on paste", description: "#351" },
  { id: "322", label: "Word count includes front matter", description: "#322" },
];

/** A stand-in for a search endpoint: answers after a moment, and stops when the query changes. */
function searchIssues(query: string, { signal }: { signal: AbortSignal }) {
  return new Promise<Issue[]>((resolve, reject) => {
    const timer = setTimeout(() => {
      const q = query.toLowerCase();
      resolve(issues.filter((i) => i.id.startsWith(q) || i.label.toLowerCase().includes(q)));
    }, 400);
    signal.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(signal.reason);
    });
  });
}

const issueTrigger: MentionsTrigger<Issue> = {
  char: "#",
  label: "Issues",
  items: searchIssues,
  debounce: 150,
  insert: (issue) => `#${issue.id} `,
  pattern: /#\d+/,
  renderItem: (issue) => (
    <>
      <CircleDotIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      <span className="min-w-0 flex-1 truncate">{issue.label}</span>
      <span className="shrink-0 font-mono text-xs text-muted-foreground tabular-nums">
        {issue.description}
      </span>
    </>
  ),
  empty: "No open issue matches. Try a number or another word.",
};

interface Action {
  id: string;
  label: string;
  description: string;
  icon: React.ReactNode;
}

const actions: Action[] = [
  { id: "remind", label: "Remind me", description: "/remind", icon: <AlarmClockIcon /> },
  { id: "assign", label: "Assign", description: "/assign", icon: <UserPlusIcon /> },
];

// Three kinds, three looks: people boxed, actions in a tone, issue numbers as text. Each trigger's
// `pattern` also finds its mentions in text nobody picked here — the saved draft in the field.
const looks: MentionsTrigger<any>[] = [
  mention,
  {
    char: "/",
    label: "Actions",
    items: actions,
    itemToString: (action: Action) => action.id,
    insert: (action: Action) => `/${action.id} `,
    appearance: "text",
    tone: "violet",
    pattern: new RegExp(`/(${actions.map((a) => a.id).join("|")})`),
  },
  {
    ...issueTrigger,
    items: issues,
    debounce: 0,
    appearance: "text",
  },
];

export function Basic() {
  return (
    <Field className="w-full max-w-md">
      <FieldLabel>Review note</FieldLabel>
      <Mentions triggers={looks}>
        <Textarea defaultValue="The EPUB export still drops footnotes, see #412. @mira can you take a look? /remind Friday " />
      </Mentions>
      <FieldDescription>Type @ for a person, # for an issue, / for an action.</FieldDescription>
    </Field>
  );
}
```

Suggestions at the caret of a field you already have — the list `MarkdownEditor` uses for mentions and "/". Type a trigger (`@`, `#`, `/` or any other) at a word start and a menu-material list with 38px rows opens under that line, filtered by what follows. Focus never leaves the field.

## Usage

```tsx
import { Mentions, Textarea } from "@zonsh/ui";

const people = [
  { id: "mira", label: "Mira Okafor", description: "@mira" },
  { id: "jonas", label: "Jonas Weber", description: "@jonas" },
];

<Mentions triggers={[{ char: "@", items: people, insert: (p) => `@${p.id} ` }]}>
  <Textarea aria-label="Comment" />
</Mentions>;
```

The props you'll reach for: `triggers` (`char`, `items`, `insert`), the field as `children` or `inputRef`, and `onSelect`. For a component that renders its own textarea, pass a ref:

```tsx
const ref = React.useRef<HTMLTextAreaElement>(null);

<textarea ref={ref} />
<Mentions inputRef={ref} triggers={triggers} onOpenChange={setSuggesting} />
```

The list sits under the trigger, not the caret, so it stays put as the query grows; it flips above when there is no room, follows scrolling, and opens leftward in right-to-left text.

## When to use

- References in free text: people in a comment, issues in a pull request, a `/` block menu, `:` for emoji — in any field, including `PromptInput` or `InputGroupTextarea` via `inputRef`.
- One value for the whole field is a `Combobox`; free-typed chips are `TagsInput`.

## Examples

### Async results

A function source gets the query and an `AbortSignal` and returns matches or a promise. The last results stay up under "Loading…"; a newer query aborts the older request. `debounce` waits for a pause; `empty` says what to try.

```tsx
import { Avatar, Field, FieldDescription, FieldLabel, Mentions, type MentionsTrigger, Textarea } from "@zonsh/ui";
import { CircleDotIcon } from "lucide-react";

// Person, people, mention, Issue, issues, searchIssues, issueTrigger: as in the first example on this page that uses them.

export function Issues() {
  return (
    <Field className="w-full max-w-md">
      <FieldLabel>Pull request description</FieldLabel>
      <Mentions triggers={[issueTrigger, mention]}>
        <Textarea defaultValue="Keeps footnote markers when exporting to EPUB. Fixes #412, reviewed by @jonas. " />
      </Mentions>
      <FieldDescription># links an open issue, searched as you type; @ mentions a reviewer.</FieldDescription>
    </Field>
  );
}
```

### Commands in another field

A ref to the `InputGroup` uses its first textarea. `insert` returns what replaces `/todo` — a Markdown block; return `""` to only remove it and act in `onSelect`.

```tsx
import { Field, FieldLabel, InputGroup, InputGroupAddon, InputGroupText, InputGroupTextarea, Mentions } from "@zonsh/ui";
import { CheckSquareIcon, HeadingIcon, MinusIcon, QuoteIcon } from "lucide-react";
import * as React from "react";

interface Block {
  id: string;
  label: string;
  description: string;
  icon: React.ReactNode;
  text: string;
}

const blocks: Block[] = [
  { id: "todo", label: "To-do", description: "/todo", icon: <CheckSquareIcon />, text: "- [ ] " },
  { id: "heading", label: "Heading", description: "/heading", icon: <HeadingIcon />, text: "## " },
  { id: "quote", label: "Quote", description: "/quote", icon: <QuoteIcon />, text: "> " },
  { id: "divider", label: "Divider", description: "/divider", icon: <MinusIcon />, text: "---\n" },
];

export function Commands() {
  // The field belongs to another component (an InputGroup here, an editor elsewhere): pass a ref
  // to it, or to an element around it.
  const ref = React.useRef<HTMLDivElement>(null);
  return (
    <Field className="w-full max-w-md">
      <FieldLabel>Recipe notes</FieldLabel>
      <InputGroup ref={ref}>
        <InputGroupTextarea
          placeholder="Type / for a block"
          defaultValue={"## Sourdough\n- [ ] Feed the starter the night before\n> Keep the dough at 24 °C\n"}
        />
        <InputGroupAddon align="block-end">
          <InputGroupText>Markdown</InputGroupText>
        </InputGroupAddon>
      </InputGroup>
      <Mentions
        inputRef={ref}
        triggers={[
          {
            char: "/",
            label: "Blocks",
            items: blocks,
            itemToString: (block: Block) => block.id,
            insert: (block: Block) => block.text,
          },
        ]}
      />
    </Field>
  );
}
```

### Styles and tones

Both appearances in the ink and the six category tones.

```tsx
import { Eyebrow, MentionToken, type MentionTone } from "@zonsh/ui";

const tones: { tone: MentionTone; label: string }[] = [
  { tone: "default", label: "Ink · default" },
  { tone: "blue", label: "Blue" },
  { tone: "aqua", label: "Aqua" },
  { tone: "violet", label: "Violet" },
  { tone: "magenta", label: "Magenta" },
  { tone: "orange", label: "Orange" },
  { tone: "lime", label: "Lime" },
];

/** Every appearance × tone, the same sentence in each, to compare them side by side. */
export function AppearancesAndTones() {
  return (
    <div className="@container w-full max-w-2xl">
      <div className="grid grid-cols-1 gap-x-6 text-[15px] text-foreground-soft @md:grid-cols-[7rem_minmax(0,1fr)_minmax(0,1fr)]">
        <div className="hidden @md:contents">
          <span />
          <Eyebrow className="pb-2">Chip</Eyebrow>
          <Eyebrow className="pb-2">Text</Eyebrow>
        </div>
        {tones.map(({ tone, label }) => (
          <div
            key={tone}
            className="grid gap-1.5 border-t border-border/60 py-2.5 @md:col-span-3 @md:grid-cols-subgrid @md:items-baseline"
          >
            <Eyebrow>{label}</Eyebrow>
            <p>
              <MentionToken trigger="@" tone={tone}>
                @mira
              </MentionToken>{" "}
              reviewed the draft.
            </p>
            <p>
              Fixed in{" "}
              <MentionToken trigger="#" appearance="text" tone={tone}>
                #412
              </MentionToken>{" "}
              on Friday.
            </p>
          </div>
        ))}
      </div>
    </div>
  );
}
```

### Read-only text

`MentionToken` draws the same mark in a message, a comment or a reply.

```tsx
import { MentionToken } from "@zonsh/ui";

export function ReadOnly() {
  return (
    <p className="max-w-md text-[15px] leading-relaxed text-foreground-soft">
      <MentionToken trigger="@">@jonas</MentionToken> moved the chapter draft to review and linked{" "}
      <MentionToken trigger="#" appearance="text">
        #398
      </MentionToken>
      .{" "}
      <MentionToken trigger="/" appearance="text" tone="violet">
        /remind
      </MentionToken>{" "}
      is set for Friday.
    </p>
  );
}
```

### States

The field keeps its own `Field` states; `disabled` stops suggesting.

```tsx
import { Avatar, Field, FieldDescription, FieldError, FieldLabel, Mentions, type MentionsTrigger, Textarea } from "@zonsh/ui";
import { AlarmClockIcon, CircleDotIcon, UserPlusIcon } from "lucide-react";
import * as React from "react";

// Person, people, mention, Issue, issues, searchIssues, issueTrigger, Action, actions, looks: as in the first example on this page that uses them.

export function States() {
  const [note, setNote] = React.useState("@mira ");
  const tooShort = note.trim().length < 12;
  return (
    // Two columns when the demo itself is wide enough, so a phone-width frame stacks them.
    <div className="@container w-full max-w-3xl">
      <div className="grid gap-6 @xl:grid-cols-2">
        <Field invalid={tooShort}>
          <FieldLabel>Hand-over note</FieldLabel>
          <Mentions triggers={looks}>
            <Textarea value={note} onChange={(event) => setNote(event.currentTarget.value)} />
          </Mentions>
          {tooShort ? (
            <FieldError match>Say what is left to do, not only who takes it.</FieldError>
          ) : (
            <FieldDescription>Type @ for the person who takes it over.</FieldDescription>
          )}
        </Field>
        <Field disabled>
          <FieldLabel>Review note</FieldLabel>
          <Mentions triggers={looks} disabled>
            <Textarea defaultValue="Signed off by @jonas, see #398." />
          </Mentions>
          <FieldDescription>Closed with the review.</FieldDescription>
        </Field>
      </div>
    </div>
  );
}
```

## How mentions look

A picked mention stays marked. Each trigger sets its `appearance`:

- `"chip"` — a raised key hugging the text, 5px corners, in the control material. The default for `@`.
- `"text"` — the text in a medium weight. The default for other triggers.
- `"none"` — plain text, as typed.

`tone` gives a trigger a category tone — a chip's 10% tint in a 30% edge, or the text's ink.

A mention is the text a pick inserted ("@mira", without the trailing space), from a word start to a word end, and moves with the text. Editing it or typing a letter right after makes it plain; undo, or retyping or pasting the same text, restores it. A pick that inserts something else (a Markdown block, nothing) is not a mention. For mentions nobody picked — the initial value, a paste, a typed handle — give the trigger a `pattern`, matched at word starts only.

### Choosing a look

Start in the ink — shape and trigger character mark a mention. Use a tone only when kinds must be told apart at a glance, one per kind, never per person. A good pairing: people as ink chips, channels blue text, commands violet text.

```tsx
const triggers: MentionsTrigger<any>[] = [
  { char: "@", items: people, appearance: "chip" }, // in the ink: the kind that matters most is boxed
  { char: "#", items: channels, appearance: "text", tone: "blue" },
  { char: "/", items: commands, appearance: "text", tone: "violet" },
];

<Mentions triggers={triggers}>
  <Textarea aria-label="Message" />
</Mentions>;

// The same looks where the message is only read:
<MentionToken trigger="@">@mira</MentionToken>
<MentionToken trigger="#" appearance="text" tone="blue">#launch</MentionToken>
<MentionToken trigger="/" appearance="text" tone="violet">/remind</MentionToken>
```

### In text that is only read

`MentionToken`'s look lives in the stylesheet, on the span

```html
<span data-slot="mention" data-appearance="chip" data-tone="violet" data-trigger="/">/remind</span>
```

so any rich-text editor rendering that span gets it too. `data-tone` is omitted (or `default`) for the ink, or a tone name; `data-trigger` is for your own styles.

### How it is drawn in a field

A field can't style part of its text, so Mentions keeps an `aria-hidden` copy right behind it (`data-slot="mentions-highlight"`) with the same font, padding, wrapping, size and scroll, each mention in the span above. The field turns transparent (`data-mentions-highlight`) and the copy takes its fill. With only ink chips, the field draws its own text and the copy only the boxes; when a mention needs colour or weight, the field's letters go transparent (caret and selection stay) and the copy draws every letter — `text` heavier by a hairline stroke, chips' padding taken back by a margin, so no letter moves.

Limits: a value set from outside without an event or render (`field.value = …` in a timer) catches up on the next keystroke. The copy sits in the field's parent, gives a static field `position: relative`, and does not follow a transformed field. Under forced colours the system draws the text and the copy outlines mentions.

## Props

| Prop           | Type                                                    | Default    |
| -------------- | ------------------------------------------------------- | ---------- |
| `triggers`     | `MentionsTrigger[]`                                     | required   |
| `children`     | the field, or an element holding one                    | —          |
| `inputRef`     | `RefObject` to the field, or an element holding one     | —          |
| `onSelect`     | `(item, { trigger, text }) => void`                     | —          |
| `onOpenChange` | `(open: boolean) => void`                               | —          |
| `disabled`     | `boolean`                                               | `false`    |
| `side`         | `"bottom" \| "top"`: before it flips                    | `"bottom"` |
| `sideOffset`   | `number`                                                | `6`        |
| `positioner`   | Base UI Positioner props (`collisionPadding` …)         | —          |
| `portal`       | Base UI Portal props (`container`)                      | —          |
| `labels`       | `{ label?, loading?, empty?, results?: (n) => string }` | English    |
| `className`    | `string`: the popup                                     | —          |

A child gets a ref merged with its own; if it is a wrapper, the first textarea or text input inside is used. With `inputRef`, children render as they are. A `LocaleProvider` sets `labels` for every Mentions (`messages.mentions`).

### `MentionsTrigger`

| Prop           | Type                                                                           | Default                         |
| -------------- | ------------------------------------------------------------------------------ | ------------------------------- |
| `char`         | `string`: `"@"`, `"#"`, `"/"`, `"::"`                                          | required                        |
| `items`        | `T[]`, or `(query, { signal }) => T[] \| Promise<T[]>`                         | required                        |
| `itemToString` | `(item) => string`: filtered by, inserted by default                           | `item.label`, or the item       |
| `itemToKey`    | `(item) => string`                                                             | `item.id`, or `itemToString`    |
| `insert`       | `(item) => string`                                                             | trigger + text + a space        |
| `renderItem`   | `(item) => ReactNode`: a row's content                                         | icon, label, mono description   |
| `onSelect`     | `(item) => void`                                                               | —                               |
| `label`        | `string`: the list's accessible name                                           | `"Suggestions"`                 |
| `empty`        | `ReactNode`, or `null` to close instead                                        | `"No matches"`                  |
| `allowSpaces`  | `boolean`: "@Ada Lov" stays one query                                          | `false`                         |
| `maxLength`    | `number`: the longest query looked for                                         | `50`                            |
| `limit`        | `number`: the most items shown                                                 | `50`                            |
| `debounce`     | `number`: ms before a function source is called                                | `0`                             |
| `appearance`   | `"chip" \| "text" \| "none"`: how its mentions look                            | `"chip"` for `@`, else `"text"` |
| `tone`         | `"default" \| "blue" \| "aqua" \| "violet" \| "magenta" \| "orange" \| "lime"` | `"default"`, the ink            |
| `pattern`      | `RegExp`: text that is a mention though nobody picked it                       | —                               |

Lists are filtered ignoring case and accents — prefix matches first, then word starts, then anywhere. A function filters itself.

### `MentionsOption`

The item shape the default row knows: `id`, `label`, `description` (mono, at the end) and `icon`. Any item works with `itemToString` and `renderItem`.

### `MentionToken`

The same mark as a span, for read-only text. Children are the mention's text, trigger included.

| Prop         | Type                                                                           | Default              |
| ------------ | ------------------------------------------------------------------------------ | -------------------- |
| `appearance` | `"chip" \| "text"`                                                             | `"chip"`             |
| `tone`       | `"default" \| "blue" \| "aqua" \| "violet" \| "magenta" \| "orange" \| "lime"` | `"default"`, the ink |
| `trigger`    | `string`: written to `data-trigger`                                            | —                    |

Other span props pass through. It does not wrap.

Data attributes: `data-slot="mentions-highlight"` on the copy behind the field, with `data-mode="box"` or `"ink"`, and `data-mentions-highlight` with the same value on the field; `data-slot="mention"` with `data-appearance`, `data-tone` and `data-trigger` on each mention. `data-slot="mentions-content"` on the popup, `mentions-list` on the listbox, `mentions-item` with `data-highlighted` on each option, `mentions-loading` and `mentions-empty` on those rows.

## Brand rules

- **Do** show what tells items apart: a name and a mono handle, a title and a mono issue number.
- **Do** insert something stable — a handle or an id — when the label could change.
- **Do** keep mentions in the ink unless kinds must be told apart; then one tone per kind, the same everywhere.
- **Don't** colour rows by kind. A small muted icon says what an item is.
- **Don't** give every trigger a chip. Box the one that matters most (people); let the rest be text.
- **Don't** make a trigger of a character people type mid-word; it only opens at a word start, so `ada@example.com` stays an address.

## Accessibility

- The field becomes a combobox (`role="combobox"`, `aria-autocomplete="list"`) with `aria-expanded`, `aria-controls` on the `listbox` and `aria-activedescendant` on the highlighted `option`, so screen readers read each option while focus stays in the text. Its own attributes return when Mentions unmounts or is disabled.
- A polite status reads the number of suggestions, "Loading…" or "No matches".
- Modified Enter passes through to the field, as does Enter with nothing to pick. Keys are handled before the field's `onKeyDown`, so a host's Enter-to-send doesn't fire on a pick; a host's `onKeyDownCapture` runs first and can check `onOpenChange`'s state.
- While an IME is composing, nothing is looked up and Enter confirms the composition.
- What is read is the field's text as typed; the copy is hidden. A mention is never marked by colour alone — it keeps its trigger character.
- A pick goes through the browser's editing, so one undo takes it back; failing that, the text is set and an `input` event dispatched for a controlled `onChange`.
- On a phone the list is at most 18rem, never wider than the screen, and flips above the line when the keyboard leaves no room.

### Keyboard

| Key                 | Does                                                                       |
| ------------------- | -------------------------------------------------------------------------- |
| a trigger (`@`)     | At a word start, opens the list under it                                   |
| ↓ / ↑               | Moves the highlight, wrapping at the ends                                  |
| Enter / Tab         | Inserts the highlighted item in place of the trigger and query            |
| Escape              | Closes the list and keeps the text; it stays closed for that trigger       |
| ⌘Z / Ctrl+Z         | Takes a pick back                                                          |

---

- Import: `import { Mentions, MentionToken } from "@zonsh/ui"`
- Source: `packages/ui/src/components/mentions.tsx`
- Primitive: `@base-ui/react/popover` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/popover.md`)
