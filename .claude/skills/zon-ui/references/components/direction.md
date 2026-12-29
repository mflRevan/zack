# Direction

```tsx
import { Button, DirectionProvider, Menu, MenuContent, MenuItem, MenuTrigger, Slider, Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";
import { ArchiveIcon, ChevronDownIcon, CopyIcon, PencilIcon } from "lucide-react";

/** The menu's popup is portalled outside the `dir` element; it takes the direction from the provider. */
function ProjectMenu() {
  return (
    <Menu>
      <MenuTrigger render={<Button variant="secondary" />}>
        المشروع
        <ChevronDownIcon />
      </MenuTrigger>
      <MenuContent>
        <MenuItem>
          <PencilIcon />
          تعديل
        </MenuItem>
        <MenuItem>
          <CopyIcon />
          نسخ
        </MenuItem>
        <MenuItem>
          <ArchiveIcon />
          أرشفة
        </MenuItem>
      </MenuContent>
    </Menu>
  );
}

export function RightToLeft() {
  return (
    <DirectionProvider direction="rtl">
      <div dir="rtl" lang="ar" className="flex w-full max-w-md flex-col gap-8">
        <Tabs defaultValue="overview">
          <TabsList>
            <TabsTab value="overview">نظرة عامة</TabsTab>
            <TabsTab value="process">العملية</TabsTab>
            <TabsTab value="stack">التقنيات</TabsTab>
          </TabsList>
          <TabsPanel value="overview" />
          <TabsPanel value="process" />
          <TabsPanel value="stack" />
        </Tabs>
        <Slider label="الميزانية" showValue defaultValue={40} />
        <div>
          <ProjectMenu />
        </div>
      </div>
    </DirectionProvider>
  );
}
```

Right-to-left support for Arabic, Hebrew, Persian and Urdu. `DirectionProvider` tells every Base UI component inside which way text runs: arrow keys, slider fill and popup alignment follow it. It changes **behaviour**, not layout — also set `dir="rtl"` on `<html>` (or the region's element) so alignment and logical utilities (`ps-*`, `start-*`) flip.

## Usage

```tsx
import { DirectionProvider } from "@zonsh/ui";

<html dir="rtl" lang="ar">
  <body>
    <DirectionProvider direction="rtl">
      <App />
    </DirectionProvider>
  </body>
</html>;
```

The props you'll reach for: `direction`, plus `dir` and `lang` on the element.

## When to use

- An RTL app: wrap the root once and set `<html dir="rtl" lang="ar">`.
- An RTL region on an LTR page (a quotation, a translated form): wrap it and put `dir="rtl"` on its element.
- `useDirection()` for your own content portalled outside the `dir` element; the library's popups read it themselves.

## Examples

### Switching direction

A range slider in both directions, `useDirection()` reading the value.

```tsx
import { DirectionProvider, Slider, ToggleGroup, ToggleGroupItem, useDirection } from "@zonsh/ui";
import * as React from "react";

function DirectionLabel() {
  const direction = useDirection();
  return (
    <span dir="ltr" className="self-start font-mono text-xs text-muted-foreground">
      useDirection() → "{direction}"
    </span>
  );
}

export function Switching() {
  const [direction, setDirection] = React.useState<"ltr" | "rtl">("rtl");
  return (
    <div className="flex w-full max-w-md flex-col gap-6">
      <ToggleGroup
        aria-label="Text direction"
        value={[direction]}
        onValueChange={(value) => value[0] && setDirection(value[0] as "ltr" | "rtl")}
      >
        <ToggleGroupItem value="ltr">LTR</ToggleGroupItem>
        <ToggleGroupItem value="rtl">RTL</ToggleGroupItem>
      </ToggleGroup>
      <DirectionProvider direction={direction}>
        <div dir={direction} className="flex flex-col gap-4">
          <Slider
            label="Budget"
            showValue
            defaultValue={[20, 70]}
            thumbLabels={["Minimum budget", "Maximum budget"]}
          />
          <DirectionLabel />
        </div>
      </DirectionProvider>
    </div>
  );
}
```

## Props

| Prop        | Type             | Default |
| ----------- | ---------------- | ------- |
| `direction` | `"ltr" \| "rtl"` | `"ltr"` |
| `children`  | `ReactNode`      | —       |

`useDirection(): "ltr" | "rtl"` returns the nearest provider's direction. The `TextDirection` type is exported too.

## Portalled content

Popups portal to the end of `<body>`, outside the `dir` element, so each library popup — menus, context menus, menubars, selects, comboboxes, popovers, tooltips, preview cards, navigation panels, dialogs, alert dialogs, drawers, the command palette, toasts — takes `dir="rtl"` from the provider. A `start`-aligned popup lines up with the trigger's right edge, a dialog's close sits top left, submenus open left, and toasts stack bottom left.

An explicit `dir` on a popup's content wins:

```tsx
<MenuContent dir="ltr">…</MenuContent>
```

Outside an RTL provider popups inherit `<html dir>`. An LTR region in an RTL page needs `<DirectionProvider direction="ltr">` (for the keyboard) and `dir="ltr"` on its popups' content.

## Brand rules

- **Do** use logical utilities (`ps-4`, `ms-auto`, `start-3`, `text-start`) so your markup mirrors for free.
- **Do** mirror directional icons with `rtl:-scale-x-100` (or `rtl:rotate-180`): back/next arrows and chevrons, a link out (`ArrowUpRightIcon`, `ExternalLinkIcon`), undo/redo, sign in/out, send, `PanelLeftIcon`. Leave alone search, check, circular arrows (refresh — clocks turn clockwise everywhere), media controls and physical-key arrows.
- **Don't** mirror the logo, numerals, code or the ASCII artwork.
- **Don't** set the provider without `dir`; the components would behave RTL while the page reads LTR.

## Accessibility

- Set `lang` with `dir` so screen readers choose the right voice and pronunciation.
- Arrow keys follow the reading direction: in RTL, → moves to the previous tab and decreases a horizontal slider.

---

- Import: `import { DirectionProvider, useDirection } from "@zonsh/ui"`
- Source: `packages/ui/src/components/direction.tsx`
- Primitive: `@base-ui/react/direction-provider` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/direction-provider.md`)
