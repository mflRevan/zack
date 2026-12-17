# Menubar

```tsx
import { Menubar, MenubarCheckboxItem, MenubarContent, MenubarGroup, MenubarGroupLabel, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem, MenubarSeparator, MenubarShortcut, MenubarSub, MenubarSubContent, MenubarSubTrigger, MenubarTrigger } from "@zonsh/ui";
import { FilePlusIcon, FolderOpenIcon, SaveIcon, Trash2Icon } from "lucide-react";
import * as React from "react";

export function Basic() {
  const [grid, setGrid] = React.useState(true);
  const [rulers, setRulers] = React.useState(false);
  const [zoom, setZoom] = React.useState("fit");
  return (
    <Menubar>
      <MenubarMenu>
        <MenubarTrigger>File</MenubarTrigger>
        <MenubarContent>
          <MenubarItem>
            <FilePlusIcon />
            New document
            <MenubarShortcut keys={["mod", "N"]} />
          </MenubarItem>
          <MenubarItem>
            <FolderOpenIcon />
            Open…
            <MenubarShortcut keys={["mod", "O"]} />
          </MenubarItem>
          <MenubarItem>
            <SaveIcon />
            Save
            <MenubarShortcut keys={["mod", "S"]} />
          </MenubarItem>
          <MenubarSeparator />
          <MenubarSub>
            <MenubarSubTrigger>Export as</MenubarSubTrigger>
            <MenubarSubContent>
              <MenubarItem>PDF</MenubarItem>
              <MenubarItem>PNG</MenubarItem>
              <MenubarItem>JSON</MenubarItem>
            </MenubarSubContent>
          </MenubarSub>
          <MenubarSeparator />
          <MenubarItem variant="destructive">
            <Trash2Icon />
            Delete document
          </MenubarItem>
        </MenubarContent>
      </MenubarMenu>
      <MenubarMenu>
        <MenubarTrigger>Edit</MenubarTrigger>
        <MenubarContent>
          <MenubarItem>
            Undo
            <MenubarShortcut keys={["mod", "Z"]} />
          </MenubarItem>
          <MenubarItem>
            Redo
            <MenubarShortcut keys={["mod", "shift", "Z"]} />
          </MenubarItem>
          <MenubarSeparator />
          <MenubarItem>
            Duplicate step
            <MenubarShortcut keys={["mod", "D"]} />
          </MenubarItem>
          <MenubarItem disabled>Paste step</MenubarItem>
        </MenubarContent>
      </MenubarMenu>
      <MenubarMenu>
        <MenubarTrigger>View</MenubarTrigger>
        <MenubarContent>
          <MenubarCheckboxItem checked={grid} onCheckedChange={setGrid}>
            Show grid
          </MenubarCheckboxItem>
          <MenubarCheckboxItem checked={rulers} onCheckedChange={setRulers}>
            Show rulers
          </MenubarCheckboxItem>
          <MenubarSeparator />
          <MenubarGroup>
            <MenubarGroupLabel>Zoom</MenubarGroupLabel>
            <MenubarRadioGroup value={zoom} onValueChange={setZoom}>
              <MenubarRadioItem value="fit">Fit to screen</MenubarRadioItem>
              <MenubarRadioItem value="100">100%</MenubarRadioItem>
              <MenubarRadioItem value="200">200%</MenubarRadioItem>
            </MenubarRadioGroup>
          </MenubarGroup>
        </MenubarContent>
      </MenubarMenu>
      <MenubarMenu>
        <MenubarTrigger>Help</MenubarTrigger>
        <MenubarContent>
          <MenubarItem>Keyboard shortcuts</MenubarItem>
          <MenubarItem>Documentation</MenubarItem>
        </MenubarContent>
      </MenubarMenu>
    </Menubar>
  );
}
```

A desktop-style menu bar: dense 30px triggers in a 38px bar, opening the `Menu` popup and items.

## Usage

```tsx
import {
  Menubar,
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarShortcut,
  MenubarTrigger,
} from "@zonsh/ui";

<Menubar>
  <MenubarMenu>
    <MenubarTrigger>File</MenubarTrigger>
    <MenubarContent>
      <MenubarItem>
        New document
        <MenubarShortcut keys={["mod", "N"]} />
      </MenubarItem>
      <MenubarSeparator />
      <MenubarItem variant="destructive">Delete document</MenubarItem>
    </MenubarContent>
  </MenubarMenu>
</Menubar>;
```

The props you'll use: `MenubarContent align`, `MenubarItem variant` and `MenubarShortcut keys` (`["mod", "N"]`: ⌘N on a Mac, Ctrl+N elsewhere).

## When to use

- The command set of an editor or admin tool, where people expect "File / Edit / View" and shortcuts.
- Not for site navigation (`NavigationMenu`), actions on one thing (`Menu`) or direct commands (`Toolbar`).

## Examples

### In a toolbar row

Menus aligned to the end of a document header.

```tsx
import { Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarShortcut, MenubarTrigger } from "@zonsh/ui";

export function InAToolbar() {
  return (
    <div className="flex w-full max-w-2xl items-center justify-between gap-4 border-b border-border/60 pb-3">
      <span className="font-mono text-xs text-muted-foreground">backup-photos.sh</span>
      <Menubar>
        <MenubarMenu>
          <MenubarTrigger>Run</MenubarTrigger>
          <MenubarContent align="end">
            <MenubarItem>
              Run once
              <MenubarShortcut keys={["mod", "enter"]} />
            </MenubarItem>
            <MenubarItem>Run on schedule…</MenubarItem>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu>
          <MenubarTrigger>Share</MenubarTrigger>
          <MenubarContent align="end">
            <MenubarItem>Copy link</MenubarItem>
            <MenubarItem>Invite a teammate…</MenubarItem>
          </MenubarContent>
        </MenubarMenu>
      </Menubar>
    </div>
  );
}
```

### On a narrow screen

A bar that does not fit its row folds into one menu button. Its menu holds every menu's items, each under its menu's name as a group, in one list a thumb can scroll — no menus opening sideways off a phone's edge. The bar comes back when there is room. Here, beside a file name in a 288px header.

```tsx
import { Menubar, MenubarCheckboxItem, MenubarContent, MenubarItem, MenubarMenu, MenubarShortcut, MenubarTrigger } from "@zonsh/ui";
import { FilePlusIcon, SaveIcon } from "lucide-react";
import * as React from "react";

export function Narrow() {
  const [wrap, setWrap] = React.useState(true);
  return (
    <div className="flex w-full max-w-72 items-center justify-between gap-3 border-b border-border/60 pb-3">
      <span className="shrink-0 font-mono text-xs text-muted-foreground">field-notes.md</span>
      <Menubar>
        <MenubarMenu>
          <MenubarTrigger>File</MenubarTrigger>
          <MenubarContent>
            <MenubarItem>
              <FilePlusIcon />
              New note
              <MenubarShortcut keys={["mod", "N"]} />
            </MenubarItem>
            <MenubarItem>
              <SaveIcon />
              Save
              <MenubarShortcut keys={["mod", "S"]} />
            </MenubarItem>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu>
          <MenubarTrigger>Edit</MenubarTrigger>
          <MenubarContent>
            <MenubarItem>
              Undo
              <MenubarShortcut keys={["mod", "Z"]} />
            </MenubarItem>
            <MenubarItem>Find and replace…</MenubarItem>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu>
          <MenubarTrigger>View</MenubarTrigger>
          <MenubarContent>
            <MenubarCheckboxItem checked={wrap} onCheckedChange={setWrap}>
              Wrap long lines
            </MenubarCheckboxItem>
          </MenubarContent>
        </MenubarMenu>
        <MenubarMenu>
          <MenubarTrigger>Help</MenubarTrigger>
          <MenubarContent>
            <MenubarItem>Keyboard shortcuts</MenubarItem>
          </MenubarContent>
        </MenubarMenu>
      </Menubar>
    </div>
  );
}
```

`collapse="auto"` is the default; `collapse` folds it always (a phone layout of your own), `collapse={false}` never.

## Behaviour

Hover only brightens a trigger, so a closed menu never looks open. One raised highlight marks the open trigger and glides along the bar; with a menu open, moving along opens the next in one shared, resizing surface.

## Props

| Prop                                        | Type                                       | Default        |
| ------------------------------------------- | ------------------------------------------ | -------------- |
| `Menubar.orientation`                       | `"horizontal" \| "vertical"`               | `"horizontal"` |
| `Menubar.loopFocus`                         | `boolean`                                  | `true`         |
| `Menubar.modal`                             | `boolean`                                  | `true`         |
| `Menubar.disabled`                          | `boolean`                                  | `false`        |
| `Menubar.collapse`                          | `boolean \| "auto"` — one menu button, its menus as groups; `"auto"` while the bar would not fit | `"auto"` |
| `Menubar.labels`                            | `{ menu?: string }` — the collapsed button's name | English |
| `MenubarContent.side`                       | `"top" \| "right" \| "bottom" \| "left" …` | `"bottom"`     |
| `MenubarContent.align`                      | `"start" \| "center" \| "end"`             | `"start"`      |
| `MenubarContent.sideOffset`                 | `number`                                   | `8`            |
| `MenubarContent.positioner` / `portal`      | Base UI positioner / portal props          | —              |
| `MenubarItem.variant`                       | `"default" \| "destructive"`               | `"default"`    |
| `MenubarCheckboxItem.checked`               | `boolean`                                  | —              |
| `MenubarRadioGroup.value` / `onValueChange` | `any`                                      | —              |

`MenubarMenu` is Base UI `Menu.Root`; `MenubarSub` is `Menu.SubmenuRoot`. Items are the `Menu` items with their own `data-slot` (`menubar-item` …); every `Menu` prop applies. Triggers expose Base UI's `data-popup-open` and `data-pressed`.

## Brand rules

- **Do** keep menu names to one word: "File", "Edit", "View", "Run".
- **Do** give frequent commands a `MenubarShortcut` with `keys`, and wire the keys yourself.
- **Don't** put a menubar on a marketing or content page; it belongs to tools.
- **Don't** add icons to the bar's triggers or make them 38px; the bar is dense.
- **Don't** colour the open trigger. The raised material is the state.

## Accessibility

- `role="menubar"` with `menuitem` triggers.
- `MenubarShortcut` is decorative (`aria-hidden`); register the shortcut on the page.
- Collapsed, the bar is one menu button named "Menu" (`labels.menu`, `messages.menubar.menu`); each menu is a `group` labelled by its name. The button takes a 44px tap area on a touch screen (`touch-target`).

### Keyboard

| Key               | What it does                                                                                                                   |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| ← / →             | Moves between the triggers, looping at the ends (swapped right to left); with a menu open, opens the neighbouring menu instead |
| Home / End        | Moves to the first or last trigger                                                                                             |
| Enter / Space / ↓ | Opens the focused trigger's menu and highlights its first item                                                                 |
| ↓ / ↑             | Moves the highlight in the open menu, looping at the ends                                                                      |
| Enter / Space     | Runs the highlighted item; a checkbox or radio item toggles and the menu stays open                                            |
| Typing            | Highlights the next item that starts with the letters typed                                                                    |
| Escape            | Closes the menu and returns focus to its trigger                                                                               |
| Tab               | Leaves the menubar: it is one Tab stop                                                                                         |

Submenus inside a menu take → and ← as in `Menu`.

---

- Import: `import { Menubar, MenubarMenu, MenubarTrigger, MenubarContent, MenubarItem, MenubarLinkItem, MenubarCheckboxItem, MenubarRadioGroup } from "@zonsh/ui"`
- Source: `packages/ui/src/components/menubar.tsx`
- Primitive: `@base-ui/react/menubar` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/menubar.md`)
