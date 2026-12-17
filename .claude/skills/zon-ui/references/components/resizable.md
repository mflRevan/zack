# Resizable

```tsx
import type { ReactNode } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";

function Pane({ label, children }: { label: string; children?: ReactNode }) {
  return (
    <div className="flex h-full flex-col gap-2 p-5">
      <span className="eyebrow">{label}</span>
      {children}
    </div>
  );
}

export function Basic() {
  return (
    <div className="h-80 w-full max-w-3xl surface-container">
      <ResizablePanelGroup aria-label="Course editor">
        <ResizablePanel defaultSize="30%" minSize="20%">
          <Pane label="Lessons">
            <p className="m-0 text-sm text-foreground-soft">
              Welcome, setting up, a first sketch, sharing your work.
            </p>
          </Pane>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel minSize="30%">
          <Pane label="Preview">
            <p className="m-0 text-sm text-foreground-soft">
              Drag the hairline, or Tab to it and use the arrow keys.
            </p>
          </Pane>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
```

Panes people resize, divided by a 1px hairline that turns `--control-focus` when hovered, dragged or focused; its hit area is 10px (20px on touch).

## Usage

Import from `@zonsh/ui/resizable`; it needs the optional peer `react-resizable-panels`:

```bash
pnpm add react-resizable-panels
```

```tsx
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";

<div className="h-96 surface-container">
  <ResizablePanelGroup>
    <ResizablePanel defaultSize="30%" minSize="20%">
      Steps
    </ResizablePanel>
    <ResizableHandle />
    <ResizablePanel>Preview</ResizablePanel>
  </ResizablePanelGroup>
</div>;
```

The group fills its parent, so give the parent a height. The props you'll use: `defaultSize` and `minSize` per panel, and `orientation` on the group.

## When to use

- Tools balancing two or three views (editors, inspectors), or a collapsible log or terminal pane.
- Not for page layout — use `Grid`. Not to show and hide a region — use `Collapsible` or `Drawer`.

## Examples

### With handle

`withHandle` adds a raised grip, for a split that isn't obviously draggable.

```tsx
import type { ReactNode } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";

// Pane: as in the first example on this page that uses them.

export function WithHandle() {
  return (
    <div className="h-80 w-full max-w-3xl surface-container">
      <ResizablePanelGroup>
        <ResizablePanel defaultSize="50%" minSize="25%">
          <Pane label="Source" />
        </ResizablePanel>
        <ResizableHandle withHandle />
        <ResizablePanel defaultSize="50%" minSize="25%">
          <Pane label="Result" />
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
```

### Vertical

The bottom pane is `collapsible`: drag past its minimum, or press Enter on the handle.

```tsx
import type { ReactNode } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";

// Pane: as in the first example on this page that uses them.

export function Vertical() {
  return (
    <div className="h-96 w-full max-w-3xl surface-container">
      <ResizablePanelGroup orientation="vertical">
        <ResizablePanel defaultSize="65%" minSize="30%">
          <Pane label="Canvas" />
        </ResizablePanel>
        <ResizableHandle withHandle />
        <ResizablePanel defaultSize="35%" minSize="15%" collapsible collapsedSize="0%">
          <Pane label="Build log">
            <p className="m-0 font-mono text-xs text-muted-foreground">
              12:04:31 · 48 pages built · 1 broken link
            </p>
          </Pane>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
```

### Nested

Groups nest inside panels.

```tsx
import type { ReactNode } from "react";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";

// Pane: as in the first example on this page that uses them.

export function Nested() {
  return (
    <div className="h-96 w-full max-w-3xl surface-container">
      <ResizablePanelGroup>
        <ResizablePanel defaultSize="25%" minSize="15%">
          <Pane label="Files" />
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel minSize="40%">
          <ResizablePanelGroup orientation="vertical">
            <ResizablePanel defaultSize="70%" minSize="30%">
              <Pane label="Editor" />
            </ResizablePanel>
            <ResizableHandle />
            <ResizablePanel minSize="15%">
              <Pane label="Terminal" />
            </ResizablePanel>
          </ResizablePanelGroup>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}
```

## Props

| Prop                                  | Type                                                         | Default        |
| ------------------------------------- | ------------------------------------------------------------ | -------------- |
| `ResizablePanelGroup.orientation`     | `"horizontal" \| "vertical"`                                 | `"horizontal"` |
| `ResizablePanelGroup.defaultLayout`   | `{ [panelId]: percent }` — restore a saved layout            | —              |
| `ResizablePanelGroup.onLayoutChanged` | `(layout, meta) => void` — after a drag ends; save from here | —              |
| `ResizablePanelGroup.groupRef`        | imperative `getLayout()` / `setLayout()`                     | —              |
| `ResizablePanel.defaultSize`          | `number` (px) or `"30%"`, `"240px"`, `"16rem"`               | auto           |
| `ResizablePanel.minSize` / `maxSize`  | same units                                                   | `0%` / `100%`  |
| `ResizablePanel.collapsible`          | `boolean`                                                    | `false`        |
| `ResizablePanel.collapsedSize`        | same units                                                   | `0%`           |
| `ResizablePanel.panelRef`             | imperative `collapse()`, `expand()`, `resize()`              | —              |
| `ResizableHandle.withHandle`          | `boolean` — show the raised grip                             | `false`        |
| `ResizableHandle.disabled`            | `boolean`                                                    | `false`        |

Everything else goes to `react-resizable-panels` v4 (`Group`, `Panel`, `Separator`). Numbers are pixels; percentages are strings. Give panels an `id` when you persist the layout. The handle carries `data-separator="inactive" | "hover" | "active" | "focus" | "disabled"`; group and handle carry `data-orientation`. The handle's default name comes from `messages.resizable.handle`.

## Brand rules

- **Do** put the material on the group (`surface-container` or `surface-card`); hairlines divide it.
- **Do** set a `minSize` on every panel, so no pane becomes an unusable sliver.
- **Don't** box each pane or add gaps between panels.
- **Don't** thicken or colour the hairline; `--control-focus` is its only state.

## Accessibility

- Every handle is a focusable `role="separator"` with `aria-valuenow`, `aria-valuemin` and `aria-valuemax`.
- Handles are named "Resize" by default; pass `aria-label` ("Resize preview") when a group has several.
- Focus shows as a 2px `--control-focus` line along the handle.

### Keyboard

| Key           | What it does                                                                            |
| ------------- | --------------------------------------------------------------------------------------- |
| ← / →         | Shrinks or grows the panel before the focused handle by 5% (side-by-side panels)        |
| ↑ / ↓         | Shrinks or grows the panel above the focused handle by 5% (stacked panels)              |
| Home / End    | Shrinks the panel before the handle to its minimum, or grows it to its maximum          |
| Enter         | Collapses or expands the panel before the handle, when it is collapsible                |
| F6 / Shift+F6 | Moves the focus to the next or previous handle in the group, round to the first or last |

Each handle is one Tab stop. The arrows are not swapped right to left.

---

- Import: `import { ResizablePanelGroup, ResizablePanel, ResizableHandle } from "@zonsh/ui/resizable"`
- Source: `packages/ui/src/components/resizable.tsx`
