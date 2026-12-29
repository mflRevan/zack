# Command

```tsx
import { Button, CommandDialog, KbdShortcut, Toaster, toast, useCommandShortcut, type CommandEntry } from "@zonsh/ui";
import { BookOpenIcon, FilePlusIcon, FileTextIcon, MailIcon, MoonIcon, SearchIcon } from "lucide-react";
import * as React from "react";

const go = (page: string) => () => toast(`Opening ${page}`);

const entries: CommandEntry[] = [
  {
    value: "start",
    label: "Getting started",
    group: "Pages",
    keywords: ["install", "setup"],
    icon: <FileTextIcon />,
    onSelect: go("Getting started"),
  },
  {
    value: "changelog",
    label: "Changelog",
    group: "Pages",
    keywords: ["releases", "what's new"],
    icon: <FileTextIcon />,
    onSelect: go("Changelog"),
  },
  {
    value: "brand",
    label: "Brand guide",
    group: "Pages",
    keywords: ["logo", "fonts"],
    icon: <BookOpenIcon />,
    onSelect: go("Brand guide"),
  },
  { value: "button", label: "Button", group: "Components", hint: "controls", onSelect: go("Button") },
  {
    value: "dialog",
    label: "Dialog",
    group: "Components",
    hint: "overlays",
    keywords: ["modal"],
    onSelect: go("Dialog"),
  },
  {
    value: "menu",
    label: "Menu",
    group: "Components",
    hint: "overlays",
    keywords: ["dropdown"],
    onSelect: go("Menu"),
  },
  {
    value: "toast",
    label: "Toast",
    group: "Components",
    hint: "overlays",
    keywords: ["notification", "snackbar"],
    onSelect: go("Toast"),
  },
  {
    value: "new",
    label: "New document",
    group: "Actions",
    icon: <FilePlusIcon />,
    onSelect: () => toast.success("Created “Untitled document”."),
  },
  {
    value: "email",
    label: "Email the team",
    group: "Actions",
    icon: <MailIcon />,
    onSelect: go("your mail app"),
  },
  {
    value: "theme",
    label: "Toggle dark mode",
    group: "Actions",
    icon: <MoonIcon />,
    hint: <KbdShortcut keys={["mod", "shift", "L"]} />,
    onSelect: go("dark mode"),
  },
];

export function GlobalSearch() {
  const [open, setOpen] = React.useState(false);
  // ⌘J / Ctrl+J here because the docs site already owns K; in an app use useCommandShortcut(() => …)
  // for ⌘K / Ctrl+K. KbdShortcut writes the keys for the device: ⌘ J on a Mac, Ctrl J elsewhere.
  useCommandShortcut("j", () => setOpen((value) => !value));
  return (
    <>
      <Toaster />
      <CommandDialog
        open={open}
        onOpenChange={setOpen}
        items={entries}
        label="Search the docs"
        placeholder="Search pages, components and actions…"
        trigger={
          <Button variant="secondary" className="w-64 justify-between">
            <span className="inline-flex items-center gap-2 text-muted-foreground">
              <SearchIcon />
              Search
            </span>
            <KbdShortcut keys={["mod", "J"]} />
          </Button>
        }
      />
    </>
  );
}
```

Press ⌘K (Ctrl+K), type, press Enter. The palette is a dialog **object** — 20px corners, card material, about 640px wide in the top third of the screen — with a borderless 46px search field, results under mono eyebrows, 38px items that rise when highlighted, and a footer of key hints. Built on Base UI `Dialog` with an inline `Autocomplete`, so the input keeps focus while the arrows move. Unlike other popups it has no motion: it is summoned many times a day. (The demo opens with ⌘J / Ctrl+J; the docs site owns ⌘K.)

## Usage

Describe entries as data; each entry's `onSelect` runs on click or Enter, then the palette closes.

```tsx
import { Button, CommandDialog, useCommandShortcut, type CommandEntry } from "@zonsh/ui";

const items: CommandEntry[] = [
  {
    value: "dialog",
    label: "Dialog",
    group: "Components",
    keywords: ["modal"],
    onSelect: () => navigate("/dialog"),
  },
  { value: "new", label: "New document", group: "Actions", onSelect: createDocument },
];

function Search() {
  const [open, setOpen] = React.useState(false);
  useCommandShortcut(() => setOpen((value) => !value));
  return (
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      items={items}
      trigger={<Button variant="secondary">Search</Button>}
    />
  );
}
```

The props you'll reach for: `items`, `open` / `onOpenChange` and `trigger`.

Every query word must match. The label ranks highest (equal, starts with, a word starts with, contains), then `keywords`, the group, then `description`: "side" finds Sidebar first, "modal" finds Dialog by keyword. Groups follow their best entry.

## When to use

- Global search for a docs site or app: pages, components, settings.
- A quick launcher for frequent actions: "New document", "Toggle dark mode".
- Not as the only route to anything; it is a shortcut over the visible navigation.
- Thousands of entries are fine: it lists the 200 best matches (the first 200 before anything is typed).

## Examples

### Custom composition

Pass children to compose the parts yourself; `CommandList` and `CommandGroup` take render functions over the grouped items.

```tsx
import { Button, CommandDialog, CommandEmpty, CommandFooter, CommandGroup, CommandInput, CommandItem, CommandList, KbdShortcut, Toaster, toast, type CommandEntry, type CommandGroupData } from "@zonsh/ui";
import { BookOpenIcon, FilePlusIcon, FileTextIcon, MailIcon, MoonIcon } from "lucide-react";

// go, entries: as in the first example on this page that uses them.

export function CustomComposition() {
  return (
    <>
      <Toaster />
      <CommandDialog items={entries} label="Jump to" trigger={<Button variant="secondary">Jump to…</Button>}>
        <CommandInput placeholder="Type a page or component…" />
        <CommandEmpty>No page or component by that name.</CommandEmpty>
        <CommandList>
          {(group: CommandGroupData) => (
            <CommandGroup key={group.value} items={group.items} label={group.value}>
              {(entry: CommandEntry) => (
                <CommandItem key={entry.value} value={entry}>
                  <span className="min-w-0 flex-1 truncate">{entry.label}</span>
                  <span className="font-mono text-xs text-muted-foreground">{entry.group}</span>
                </CommandItem>
              )}
            </CommandGroup>
          )}
        </CommandList>
        <CommandFooter>Results update as you type · Esc to close</CommandFooter>
      </CommandDialog>
    </>
  );
}
```

### Async results

Fetch in `onQueryChange`, pass the results as `items`, and set `loading` meanwhile: a "Searching…" row appears, the palette is `aria-busy`, and "Nothing matches" waits for the answer. `filter={() => true}` keeps the server's order over `scoreCommandEntry`. In your own composition, put a `CommandStatus` between input and list.

```tsx
import { Button, CommandDialog, KbdShortcut, Toaster, toast, scoreCommandEntry, type CommandEntry } from "@zonsh/ui";
import { BookOpenIcon, FilePlusIcon, FileTextIcon, LifeBuoyIcon, MailIcon, MoonIcon } from "lucide-react";
import * as React from "react";

// go, entries: as in the first example on this page that uses them.

/** The help centre of a notebook app, standing in for a search server. */
const articles: CommandEntry[] = [
  ["share", "Share a notebook with your team", ["invite", "permissions"]],
  ["export", "Export notes as Markdown", ["download", "backup"]],
  ["restore", "Restore a deleted page", ["trash", "undo", "recover"]],
  ["sync", "Sync notes across your devices", ["offline", "phone"]],
  ["two-step", "Turn on two-step sign-in", ["security", "2fa", "code"]],
  ["import", "Import a folder of Markdown files", ["migrate", "zip"]],
].map(([value, label, keywords]) => ({
  value: `help-${value}`,
  label: label as string,
  keywords: keywords as string[],
  group: "Help articles",
  icon: <LifeBuoyIcon />,
  onSelect: go(label as string),
}));

const quickActions = entries.filter((entry) => entry.group === "Actions");

const SEARCH_LATENCY = 600;

/**
 * Results that come from a server: the actions are at hand, the help articles arrive a moment
 * after each query. While they are on their way the palette says "Searching…" and holds back
 * "Nothing matches". A timer stands in for the request here; a newer query replaces an older one.
 */
export function AsyncResults() {
  const [found, setFound] = React.useState<CommandEntry[]>([]);
  const [loading, setLoading] = React.useState(false);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  const items = React.useMemo(() => [...quickActions, ...found], [found]);

  const search = (query: string) => {
    clearTimeout(timer.current);
    if (!query.trim()) {
      setFound([]);
      setLoading(false);
      return;
    }
    setLoading(true);
    timer.current = setTimeout(() => {
      setFound(articles.filter((article) => scoreCommandEntry(article, query) > 0));
      setLoading(false);
    }, SEARCH_LATENCY);
  };

  return (
    <>
      <Toaster />
      <CommandDialog
        items={items}
        loading={loading}
        onQueryChange={search}
        label="Search help"
        placeholder="Search actions and help articles…"
        emptyMessage="No action or article matches. Try one word, like “export”."
        trigger={<Button variant="secondary">Search help…</Button>}
      />
    </>
  );
}
```

## Props

**`CommandEntry`** — `value` (unique), `label`, `group?`, `keywords?`, `description?` (searched with the lowest weight, not shown), `onSelect?`, `icon?` (16px lucide), `hint?` (muted trailing text; on a narrow row label and hint each keep half and end in "…"), `disabled?`. `scoreCommandEntry(entry, query)` exposes the ranking.

| Prop                                                  | Type                                                                         | Default                                                      |
| ----------------------------------------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------ |
| `CommandDialog.items`                                 | `CommandEntry[]` — grouped by `group` in first-seen order                    | —                                                            |
| `CommandDialog.open` / `defaultOpen` / `onOpenChange` | dialog state                                                                 | —                                                            |
| `CommandDialog.filter`                                | `(entry, query) => boolean` — replaces the ranking; matches keep their order | ranked by `scoreCommandEntry` (case- and accent-insensitive) |
| `CommandDialog.trigger`                               | element that opens it, e.g. `<Button />`                                     | —                                                            |
| `CommandDialog.label`                                 | accessible name                                                              | `"Search"`                                                   |
| `CommandDialog.placeholder`                           | `string`                                                                     | `"Search pages and actions…"`                                |
| `CommandDialog.emptyMessage`                          | `ReactNode`                                                                  | `"Nothing matches that search."`                             |
| `CommandDialog.children`                              | replace the default input / list / footer                                    | —                                                            |
| `CommandDialog.loading`                               | `boolean` — "Searching…" with a spinner, `aria-busy`, no empty message       | `false`                                                      |
| `CommandDialog.onQueryChange`                         | `(query) => void` — as it is typed, and `""` once the palette closes         | —                                                            |
| `CommandStatus.loading`                               | `boolean` — a spinner and `labels.loading`, unless it has children           | `false`                                                      |
| `CommandItem.value`                                   | `CommandEntry` — required                                                    | —                                                            |
| `CommandItem.onItemSelect`                            | `(entry) => void`, after the entry's `onSelect`                              | —                                                            |
| `CommandItem.closeOnSelect`                           | `boolean`                                                                    | `true`                                                       |
| `CommandGroup.items` / `label`                        | the group's entries / heading                                                | —                                                            |
| `CommandFooter.children`                              | replaces the default "↑↓ navigate · ↵ open"                                  | —                                                            |

**`useCommandShortcut(onOpen)`** or **`useCommandShortcut(key, onOpen)`** — calls `onOpen` on ⌘ + `key` on Apple devices, Ctrl + `key` elsewhere (default `"k"`), preventing the browser default. Never the other modifier: on a Mac, Ctrl+K deletes to the end of the line.

`CommandDialog` takes `labels` (`Partial<CommandMessages>`: `label`, `placeholder`, `empty`, `close`, `navigate`, `open`, `loading`); `label`, `placeholder` and `emptyMessage` win. A `LocaleProvider` sets them for every palette (`messages.command`).

## Brand rules

- **Do** label entries as the navigation does, and add `keywords` for the words people type.
- **Do** keep groups few and plainly named: "Pages", "Actions".
- **Don't** change the 20px radius or the card material — it is an object, not a menu.
- **Don't** colour the highlight; it is the raised treatment.

## Accessibility

- Focus lands in the search field and stays there; the highlighted option is `aria-activedescendant`.
- The `Esc` key in the field is a real close button ("Close search") for touch and screen-reader users. On a touch-only device it is a round × and the keyboard-hint footer is left out.
- The field has focus the whole time the palette is open, so the caret marks it (its hairline matches the footer's `--border`). The empty state and the "Searching…" row are live regions; the spinner is hidden, the words carry it.
- Show the shortcut on the visible trigger so people find it.

### Keyboard

| Key         | What it does                                                                        |
| ----------- | ----------------------------------------------------------------------------------- |
| ⌘K / Ctrl+K | Opens or closes the palette, with `useCommandShortcut` (⌘ on a Mac, Ctrl elsewhere) |
| Typing      | Filters the results; the first match is highlighted                                 |
| ↓ / ↑       | Moves the highlight, looping at the ends                                            |
| Enter       | Runs the highlighted entry's `onSelect` and closes the palette                      |
| Escape      | Closes the palette and returns focus to where it was                                |

---

- Import: `import { CommandDialog, CommandInput, CommandList, CommandGroup, CommandGroupLabel, CommandItem, CommandEmpty, CommandFooter } from "@zonsh/ui"`
- Source: `packages/ui/src/components/command.tsx`
- Primitive: `@base-ui/react/autocomplete` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/autocomplete.md`)
