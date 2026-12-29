# Context Menu

```tsx
import { ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger, ContextMenuTrigger } from "@zonsh/ui";
import { CopyIcon, PencilIcon, Share2Icon, Trash2Icon } from "lucide-react";
import * as React from "react";

export function Basic() {
  const [pinned, setPinned] = React.useState(false);
  return (
    <ContextMenu>
      <ContextMenuTrigger className="flex h-40 w-full max-w-md items-center justify-center rounded-card border border-dashed border-field-edge font-mono text-xs text-muted-foreground">
        Right-click or long-press this note
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem>
          <PencilIcon />
          Edit note
          <ContextMenuShortcut>E</ContextMenuShortcut>
        </ContextMenuItem>
        <ContextMenuItem>
          <CopyIcon />
          Duplicate
          <ContextMenuShortcut keys={["mod", "D"]} />
        </ContextMenuItem>
        <ContextMenuSub>
          <ContextMenuSubTrigger>
            <Share2Icon />
            Share
          </ContextMenuSubTrigger>
          <ContextMenuSubContent>
            <ContextMenuItem>Copy link</ContextMenuItem>
            <ContextMenuItem>Send by email</ContextMenuItem>
          </ContextMenuSubContent>
        </ContextMenuSub>
        <ContextMenuCheckboxItem checked={pinned} onCheckedChange={setPinned}>
          Pin to dashboard
        </ContextMenuCheckboxItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="destructive">
          <Trash2Icon />
          Delete note
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}
```

A `Menu` that opens at the pointer on right click or long press of an area: `material-menu` at 12px, 38px items that lift on highlight, mono labels and shortcuts. The `ContextMenu*` item parts are the `Menu*` parts renamed, so either set works inside it.

## Usage

```tsx
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuTrigger } from "@zonsh/ui";

<ContextMenu>
  <ContextMenuTrigger>…the note card…</ContextMenuTrigger>
  <ContextMenuContent>
    <ContextMenuItem onClick={edit}>Edit note</ContextMenuItem>
    <ContextMenuItem variant="destructive" onClick={remove}>
      Delete note
    </ContextMenuItem>
  </ContextMenuContent>
</ContextMenu>;
```

The props you'll reach for: `ContextMenuTrigger.render`, `ContextMenuItem.variant`, `ContextMenu.onOpenChange`.

## When to use

- Shortcuts on a thing that already has visible controls: a card, a row, a file, a canvas object.
- Not as the only way to reach an action — touch and keyboard users may never open it.

## Examples

### A row in a list

With `render`, each row of a file list is its own trigger and the menu acts on that row. Keep the row's own buttons for the same actions.

```tsx
<ul>
  {files.map((file) => (
    <ContextMenu key={file.id}>
      <ContextMenuTrigger render={<li />} className="flex h-(--control-h) items-center px-3">
        {file.name}
      </ContextMenuTrigger>
      <ContextMenuContent>
        <ContextMenuItem onClick={() => rename(file)}>Rename</ContextMenuItem>
        <ContextMenuItem onClick={() => download(file)}>Download</ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem variant="destructive" onClick={() => remove(file)}>
          Delete
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  ))}
</ul>
```

### A choice

A radio group under a mono label; the menu stays open so the change shows.

```tsx
<ContextMenuContent>
  <ContextMenuGroup>
    <ContextMenuGroupLabel>Sort by</ContextMenuGroupLabel>
    <ContextMenuRadioGroup value={sort} onValueChange={setSort}>
      <ContextMenuRadioItem value="name">Name</ContextMenuRadioItem>
      <ContextMenuRadioItem value="modified">Last modified</ContextMenuRadioItem>
      <ContextMenuRadioItem value="size">Size</ContextMenuRadioItem>
    </ContextMenuRadioGroup>
  </ContextMenuGroup>
</ContextMenuContent>
```

## Props

| Prop                                                               | Type                                             | Default                                        |
| ------------------------------------------------------------------ | ------------------------------------------------ | ---------------------------------------------- |
| `ContextMenuTrigger`                                               | the area; renders a `<div>` (`render` to change) | —                                              |
| `ContextMenuContent.side` / `align` / `sideOffset` / `alignOffset` | positioning relative to the pointer              | Base UI defaults (start-aligned at the cursor) |
| `ContextMenuContent.positioner` / `portal`                         | Base UI positioner / portal props                | —                                              |
| `ContextMenuItem.variant`                                          | `"default" \| "destructive"`                     | `"default"`                                    |

`ContextMenu` is Base UI `ContextMenu.Root` (`open`, `onOpenChange`, `disabled`). All item parts take the same props as their `Menu*` counterparts — see `Menu`.

## Brand rules

- **Do** mirror actions that exist elsewhere in the UI, in the same words.
- **Do** keep the list short and put destructive items last after a separator.
- **Don't** style the trigger area as a button; it is the thing itself.
- **Don't** override the browser's context menu on text people need to copy.

## Accessibility

- Opens with right click or long press on the trigger area.
- Hidden by nature: every action must also be on a visible control.

### Keyboard

| Key                          | What it does                                                                        |
| ---------------------------- | ----------------------------------------------------------------------------------- |
| Context-menu key / Shift+F10 | Opens the menu under the focused element, while the focus is inside the area        |
| ↓ / ↑                        | Moves the highlight, looping at the ends                                            |
| Home / End                   | Highlights the first or last item                                                   |
| Enter / Space                | Runs the highlighted item; a checkbox or radio item toggles and the menu stays open |
| → / ←                        | Opens a submenu, or closes it and returns to its trigger (swapped right to left)    |
| Typing                       | Highlights the next item that starts with the letters typed                         |
| Escape                       | Closes the menu                                                                     |

The menu opens on the `contextmenu` event, under the focused element's start corner. The area itself takes no focus: give the things in it a tab stop (a button, a link, `tabIndex={0}` on a row) to put the menu in reach of the keyboard. A Mac keyboard has no context-menu key, so keep every action on a visible control as well.

---

- Import: `import { ContextMenu, ContextMenuTrigger, ContextMenuContent, ContextMenuItem, ContextMenuLinkItem, ContextMenuCheckboxItem, ContextMenuRadioGroup, ContextMenuRadioItem } from "@zonsh/ui"`
- Source: `packages/ui/src/components/context-menu.tsx`
- Primitive: `@base-ui/react/context-menu` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/context-menu.md`)
