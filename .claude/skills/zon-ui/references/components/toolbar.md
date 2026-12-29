# Toolbar

```tsx
import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from "@zonsh/ui";
import { BoldIcon, ItalicIcon, LinkIcon, ListIcon, ListOrderedIcon, UnderlineIcon } from "lucide-react";
import * as React from "react";

export function Formatting() {
  const [marks, setMarks] = React.useState<Record<string, boolean>>({ bold: true });
  const toggle = (key: string) => setMarks((m) => ({ ...m, [key]: !m[key] }));
  return (
    // In a narrow frame the link button keeps only its icon, so the toolbar stays on one line.
    <div className="@container flex w-full justify-center">
      <Toolbar aria-label="Formatting">
        <ToolbarGroup aria-label="Text style">
          <ToolbarButton aria-label="Bold" aria-pressed={!!marks.bold} onClick={() => toggle("bold")}>
            <BoldIcon />
          </ToolbarButton>
          <ToolbarButton aria-label="Italic" aria-pressed={!!marks.italic} onClick={() => toggle("italic")}>
            <ItalicIcon />
          </ToolbarButton>
          <ToolbarButton
            aria-label="Underline"
            aria-pressed={!!marks.underline}
            onClick={() => toggle("underline")}
          >
            <UnderlineIcon />
          </ToolbarButton>
        </ToolbarGroup>
        <ToolbarSeparator />
        <ToolbarGroup aria-label="Lists">
          <ToolbarButton aria-label="Bulleted list">
            <ListIcon />
          </ToolbarButton>
          <ToolbarButton aria-label="Numbered list">
            <ListOrderedIcon />
          </ToolbarButton>
        </ToolbarGroup>
        <ToolbarSeparator />
        <ToolbarButton aria-label="Insert link">
          <LinkIcon />
          <span className="hidden @[20rem]:inline">Insert link</span>
        </ToolbarButton>
      </Toolbar>
    </div>
  );
}
```

A dense row of related commands on a 12px surface. 30px buttons are flat and muted; hover brightens the label, and a button that is on (`aria-pressed`) rises. Hairlines split groups. The toolbar is one Tab stop; arrows move inside.

## Usage

```tsx
import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from "@zonsh/ui";

<Toolbar aria-label="Formatting">
  <ToolbarGroup>
    <ToolbarButton aria-label="Bold">
      <BoldIcon />
    </ToolbarButton>
    <ToolbarButton aria-label="Italic">
      <ItalicIcon />
    </ToolbarButton>
  </ToolbarGroup>
  <ToolbarSeparator />
  <ToolbarButton>Insert link</ToolbarButton>
</Toolbar>;
```

- `aria-pressed` — a toggle that rises while on.
- `overflow` — fold what doesn't fit into "…".
- `orientation` — `"vertical"` for a tool rail.

## When to use

- Repeated commands on one thing: formatting, acting on selected rows.
- Not for navigation or a single action.

## Examples

### Table actions

Text buttons for table actions.

```tsx
import { Toolbar, ToolbarButton, ToolbarSeparator } from "@zonsh/ui";

export function TableActions() {
  return (
    <Toolbar aria-label="Selected rows">
      <ToolbarButton>Assign</ToolbarButton>
      <ToolbarButton>Export CSV</ToolbarButton>
      <ToolbarSeparator />
      <ToolbarButton disabled>Archive</ToolbarButton>
    </Toolbar>
  );
}
```

### Toggles

Name each group of toggles.

```tsx
<ToolbarGroup aria-label="Text style">
  <ToolbarButton aria-label="Bold" aria-pressed={bold} onClick={() => setBold(!bold)}>
    <BoldIcon />
  </ToolbarButton>
  <ToolbarButton aria-label="Italic" aria-pressed={italic} onClick={() => setItalic(!italic)}>
    <ItalicIcon />
  </ToolbarButton>
</ToolbarGroup>
```

### A menu in the toolbar

`render` makes a button a `Menu` trigger in the arrow-key order; Enter, Space or ↓ opens it.

```tsx
<Toolbar aria-label="Document">
  <ToolbarButton>Share</ToolbarButton>
  <Menu>
    <ToolbarButton render={<MenuTrigger />}>
      Export
      <ChevronDownIcon />
    </ToolbarButton>
    <MenuContent>
      <MenuItem>PDF</MenuItem>
      <MenuItem>Markdown</MenuItem>
    </MenuContent>
  </Menu>
</Toolbar>
```

### Vertical

Stacks the buttons; arrows become ↑ and ↓.

```tsx
<Toolbar aria-label="Tools" orientation="vertical">
  <ToolbarButton aria-label="Select"><MousePointer2Icon /></ToolbarButton>
  <ToolbarButton aria-label="Draw"><PencilIcon /></ToolbarButton>
  <ToolbarSeparator />
  <ToolbarButton aria-label="Erase"><EraserIcon /></ToolbarButton>
</Toolbar>
```

### Overflow

Buttons that don't fit move into a "…" menu with their names and shortcuts, toggles as checked items. `overflowPriority`: lower goes first, then from the end; `false` stays. Narrow the frame to see it.

```tsx
import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from "@zonsh/ui";
import { BoldIcon, CodeIcon, ItalicIcon, LinkIcon, ListChecksIcon, ListIcon, ListOrderedIcon, QuoteIcon, StrikethroughIcon, UnderlineIcon } from "lucide-react";
import * as React from "react";

export function Overflow() {
  const [marks, setMarks] = React.useState<Record<string, boolean>>({});
  const toggle = (key: string) => setMarks((m) => ({ ...m, [key]: !m[key] }));
  const mark = (
    key: string,
    label: string,
    Icon: typeof BoldIcon,
    shortcut?: string[],
    priority?: number,
  ) => (
    <ToolbarButton
      aria-label={label}
      aria-pressed={!!marks[key]}
      onClick={() => toggle(key)}
      overflowShortcut={shortcut}
      overflowPriority={priority}
    >
      <Icon />
    </ToolbarButton>
  );
  return (
    // The frame is resizable: narrow it and the commands at the end move into "…".
    <div className="w-full max-w-md min-w-0 resize-x overflow-hidden p-1">
      <Toolbar aria-label="Formatting" overflow>
        <ToolbarGroup aria-label="Text style">
          {mark("bold", "Bold", BoldIcon, ["mod", "B"], 2)}
          {mark("italic", "Italic", ItalicIcon, ["mod", "I"], 2)}
          {mark("underline", "Underline", UnderlineIcon, ["mod", "U"], 1)}
          {mark("strike", "Strikethrough", StrikethroughIcon, ["mod", "shift", "X"])}
          {mark("code", "Code", CodeIcon, ["mod", "E"])}
        </ToolbarGroup>
        <ToolbarSeparator />
        <ToolbarGroup aria-label="Blocks">
          <ToolbarButton aria-label="Bulleted list" overflowPriority={1}>
            <ListIcon />
          </ToolbarButton>
          <ToolbarButton aria-label="Numbered list">
            <ListOrderedIcon />
          </ToolbarButton>
          <ToolbarButton aria-label="To-do list">
            <ListChecksIcon />
          </ToolbarButton>
          <ToolbarButton aria-label="Quote">
            <QuoteIcon />
          </ToolbarButton>
        </ToolbarGroup>
        <ToolbarSeparator />
        <ToolbarButton aria-label="Insert link" overflowPriority={1}>
          <LinkIcon />
        </ToolbarButton>
      </Toolbar>
    </div>
  );
}
```

## Props

| Prop                                  | Type                                             | Default        |
| ------------------------------------- | ------------------------------------------------ | -------------- |
| `Toolbar.orientation`                 | `"horizontal" \| "vertical"`                     | `"horizontal"` |
| `Toolbar.loopFocus`                   | `boolean`                                        | `true`         |
| `Toolbar.disabled`                    | `boolean`                                        | —              |
| `Toolbar.overflow`                    | `boolean`: fold what doesn't fit into "…"        | `false`        |
| `Toolbar.variant`                     | `"surface" \| "plain"`: `plain` for a row inside another surface | `"surface"` |
| `Toolbar.labels`                      | `{ more?: string }`: the "…" button's name       | English        |
| `ToolbarButton.overflowPriority`      | `number \| false`: lower folds first; `false` never | `0`         |
| `ToolbarButton.overflowLabel`         | `string`: its name in the "…" menu               | `aria-label`   |
| `ToolbarButton.overflowShortcut`      | `string[]`: `KbdShortcut` keys in the "…" menu   | —              |
| `ToolbarButton.disabled`              | `boolean`                                        | `false`        |
| `ToolbarButton.focusableWhenDisabled` | `boolean`                                        | `true`         |
| `ToolbarButton.render`                | `ReactElement` — e.g. a `Toggle` or menu trigger | —              |
| `ToolbarGroup.disabled`               | `boolean`                                        | `false`        |

Other Base UI `Toolbar` props are forwarded. A `LocaleProvider` sets `labels` for every Toolbar (`messages.toolbar`).

## Brand rules

- **Do** keep everything at 30px (`size="sm"`).
- **Do** separate groups with `ToolbarSeparator`.
- **Don't** fill pressed buttons; set `aria-pressed`.
- **Don't** add a hover fill; raised means "on".
- **Don't** put the page's primary action in a toolbar.

## Accessibility

- Label the toolbar and icon-only buttons.
- Disabled buttons stay focusable and hoverable, so a tooltip can say why; clicks are inert.
- The "…" button is named "More"; its items carry names and toggle states.

### Keyboard

| Key           | What it does                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------- |
| ← / →         | Moves to the previous or next control, looping at the ends (swapped right to left; ↑ / ↓ when vertical) |
| Enter / Space | Presses the focused button, or opens the "…" menu                                                       |
| Tab           | Leaves the toolbar: it is one Tab stop                                                                  |

---

- Import: `import { Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/toolbar.tsx`
- Primitive: `@base-ui/react/toolbar` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/toolbar.md`)
