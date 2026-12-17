# Menu

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuShortcut, MenuTrigger } from "@zonsh/ui";
import { ArchiveIcon, ChevronDownIcon, CopyIcon, PencilIcon, Trash2Icon } from "lucide-react";

export function Basic() {
  return (
    <Menu>
      <MenuTrigger render={<Button variant="secondary" />}>
        Project
        <ChevronDownIcon />
      </MenuTrigger>
      <MenuContent>
        <MenuItem>
          <PencilIcon />
          Rename
          <MenuShortcut keys={["mod", "R"]} />
        </MenuItem>
        <MenuItem>
          <CopyIcon />
          Duplicate
          <MenuShortcut keys={["mod", "D"]} />
        </MenuItem>
        <MenuItem>
          <ArchiveIcon />
          Archive
        </MenuItem>
        <MenuSeparator />
        <MenuItem variant="destructive">
          <Trash2Icon />
          Delete project
        </MenuItem>
      </MenuContent>
    </Menu>
  );
}
```

Actions behind a button, in `material-menu` at 12px: 38px items at 7px that lift on highlight like `SelectItem`, mono group labels and shortcuts.

## Usage

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger } from "@zonsh/ui";

<Menu>
  <MenuTrigger render={<Button variant="secondary" />}>Project</MenuTrigger>
  <MenuContent>
    <MenuItem onClick={rename}>Rename</MenuItem>
    <MenuItem onClick={duplicate}>Duplicate</MenuItem>
    <MenuSeparator />
    <MenuItem variant="destructive" onClick={remove}>
      Delete project
    </MenuItem>
  </MenuContent>
</Menu>;
```

The props you'll use: `MenuTrigger render` (a secondary or ghost `Button`), `MenuItem variant="destructive"` and `MenuContent align`. Icons first (16px lucide), shortcuts last.

## When to use

- Secondary actions on a thing ("Rename", "Delete project"), often from an overflow `…` button.
- View toggles and sort order (`MenuCheckboxItem`, `MenuRadioGroup`).
- Not for choosing a form value — use `Select`. Not for site navigation — use `NavigationMenu`.

## Examples

### Checkbox and radio

They keep the menu open on click.

```tsx
import { Button, Menu, MenuCheckboxItem, MenuContent, MenuGroup, MenuGroupLabel, MenuRadioGroup, MenuRadioItem, MenuSeparator, MenuTrigger } from "@zonsh/ui";
import { ChevronDownIcon } from "lucide-react";
import * as React from "react";

export function CheckboxAndRadio() {
  const [grid, setGrid] = React.useState(true);
  const [notes, setNotes] = React.useState(false);
  const [sort, setSort] = React.useState("updated");
  return (
    <Menu>
      <MenuTrigger render={<Button variant="secondary" />}>
        View
        <ChevronDownIcon />
      </MenuTrigger>
      <MenuContent className="min-w-56">
        <MenuGroup>
          <MenuGroupLabel>Show</MenuGroupLabel>
          <MenuCheckboxItem checked={grid} onCheckedChange={setGrid}>
            Blueprint grid
          </MenuCheckboxItem>
          <MenuCheckboxItem checked={notes} onCheckedChange={setNotes}>
            Margin notes
          </MenuCheckboxItem>
        </MenuGroup>
        <MenuSeparator />
        <MenuRadioGroup value={sort} onValueChange={setSort}>
          <MenuGroupLabel>Sort by</MenuGroupLabel>
          <MenuRadioItem value="updated">Last updated</MenuRadioItem>
          <MenuRadioItem value="name">Name</MenuRadioItem>
          <MenuRadioItem value="owner">Owner</MenuRadioItem>
        </MenuRadioGroup>
      </MenuContent>
    </Menu>
  );
}
```

### Submenu

Submenus open to the inline end on hover or arrow key; `MenuLinkItem` is a real link.

```tsx
import { Button, Menu, MenuContent, MenuItem, MenuLinkItem, MenuSeparator, MenuSub, MenuSubContent, MenuSubTrigger, MenuTrigger } from "@zonsh/ui";
import { EllipsisIcon, ExternalLinkIcon, PencilIcon, Share2Icon } from "lucide-react";

export function Submenu() {
  return (
    <Menu>
      <MenuTrigger render={<Button variant="ghost" size="icon" aria-label="More actions" />}>
        <EllipsisIcon />
      </MenuTrigger>
      <MenuContent>
        <MenuItem>
          <PencilIcon />
          Edit post
        </MenuItem>
        <MenuSub>
          <MenuSubTrigger>
            <Share2Icon />
            Share
          </MenuSubTrigger>
          <MenuSubContent>
            <MenuItem>Copy link</MenuItem>
            <MenuItem>Send by email</MenuItem>
            <MenuItem>Export as PDF</MenuItem>
          </MenuSubContent>
        </MenuSub>
        <MenuSeparator />
        <MenuLinkItem href="#history">
          <ExternalLinkIcon className="rtl:-scale-x-100" />
          Open version history
        </MenuLinkItem>
      </MenuContent>
    </Menu>
  );
}
```

## Behaviour

Checks draw in and out; a radio group's dot glides to the option picked. Popups stay inside their trigger's room: in a narrow panel they shift and narrow, and a submenu with no room beside it opens below its item.

## Props

| Prop                                           | Type                                                       | Default     |
| ---------------------------------------------- | ---------------------------------------------------------- | ----------- |
| `MenuContent.side`                             | `"top" \| "right" \| "bottom" \| "left" …`                 | `"bottom"`  |
| `MenuContent.align`                            | `"start" \| "center" \| "end"`                             | `"start"`   |
| `MenuContent.sideOffset`                       | `number`                                                   | `6`         |
| `MenuContent.positioner` / `portal`            | Base UI positioner / portal props                          | —           |
| `MenuItem.variant`                             | `"default" \| "destructive"`                               | `"default"` |
| `MenuItem.closeOnClick`                        | `boolean`                                                  | `true`      |
| `MenuItem.disabled`                            | `boolean`                                                  | `false`     |
| `MenuCheckboxItem.checked` / `onCheckedChange` | `boolean`                                                  | —           |
| `MenuRadioGroup.value` / `onValueChange`       | `any`                                                      | —           |
| `MenuShortcut.keys`                            | `string[]` — `["mod", "D"]`: ⌘D on Apple, Ctrl+D elsewhere | —           |
| `MenuRadioItem.value`                          | `any` — required                                           | —           |
| `MenuTrigger.openOnHover`                      | `boolean`                                                  | `false`     |
| `MenuSubContent.sideOffset` / `alignOffset`    | `number`                                                   | `2` / `-5`  |

`Menu` is Base UI `Menu.Root`; `MenuSub` is `Menu.SubmenuRoot`. Data attributes: `data-variant` on items, plus Base UI's `data-highlighted`, `data-checked`, `data-disabled`, `data-popup-open`.

## Brand rules

- **Do** write items as verbs: "Rename", "Export as PDF", "Delete project".
- **Do** put destructive items last, after a separator, and confirm them with an `AlertDialog`.
- **Don't** colour icons or the highlight; only destructive ink and a status mark (a dot beside a state) take colour.
- **Don't** shrink items below 38px or change the 7px item radius.
- **Don't** nest more than one level of submenu.

## Accessibility

- `role="menu"` with `menuitem`, `menuitemcheckbox` and `menuitemradio` items.
- Give icon-only triggers an `aria-label`.
- `MenuShortcut` is decorative (`aria-hidden`); wire the shortcut yourself (`event.metaKey || event.ctrlKey` for `mod`). `keys` writes it for the device (⌘D on a Mac, Ctrl+D elsewhere); it is hidden on touch-only devices.
- Label groups with `MenuGroupLabel` so they are announced together.

### Keyboard

On the trigger:

| Key               | What it does                                 |
| ----------------- | -------------------------------------------- |
| Enter / Space / ↓ | Opens the menu and highlights the first item |
| ↑                 | Opens the menu and highlights the last item  |

In the menu:

| Key           | What it does                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------- |
| ↓ / ↑         | Moves the highlight, looping at the ends                                                                |
| Home / End    | Highlights the first or last item                                                                       |
| Enter / Space | Runs the highlighted item and closes the menu; a checkbox or radio item toggles and the menu stays open |
| →             | Opens the highlighted submenu and highlights its first item (← right to left)                           |
| ←             | Closes the submenu and returns to its trigger (→ right to left)                                         |
| Typing        | Highlights the next item that starts with the letters typed                                             |
| Escape        | Closes the menu and returns focus to the trigger                                                        |
| Tab           | Closes the menu and moves focus on                                                                      |

---

- Import: `import { Menu, MenuTrigger, MenuContent, MenuItem, MenuLinkItem, MenuCheckboxItem, MenuRadioGroup, MenuRadioItem } from "@zonsh/ui"`
- Source: `packages/ui/src/components/menu.tsx`
- Primitive: `@base-ui/react/menu` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/menu.md`)
