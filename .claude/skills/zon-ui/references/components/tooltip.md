# Tooltip

```tsx
import { Button, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@zonsh/ui";
import { CopyIcon, DownloadIcon, Share2Icon } from "lucide-react";

export function Basic() {
  return (
    <TooltipProvider>
      <div className="flex gap-2">
        {[
          { label: "Copy link", icon: <CopyIcon /> },
          { label: "Download PDF", icon: <DownloadIcon /> },
          { label: "Share project", icon: <Share2Icon /> },
        ].map(({ label, icon }) => (
          <Tooltip key={label}>
            <TooltipTrigger render={<Button variant="secondary" size="icon" aria-label={label} />}>
              {icon}
            </TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
          </Tooltip>
        ))}
      </div>
    </TooltipProvider>
  );
}
```

A label for a control with no visible text: `material-menu` at 7px, 12px Licht Mono (or Licht Sans with `variant="text"`). It opens after 150ms; under one `TooltipProvider`, once one is open its neighbours open at once.

## Usage

```tsx
import { Button, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@zonsh/ui";

<TooltipProvider>
  <Tooltip>
    <TooltipTrigger render={<Button variant="secondary" size="icon" aria-label="Copy link" />}>
      <CopyIcon />
    </TooltipTrigger>
    <TooltipContent>Copy link</TooltipContent>
  </Tooltip>
</TooltipProvider>;
```

- `TooltipContent.side` — where it opens.
- `TooltipContent.variant` — `"text"` for a short sentence.
- `TooltipTrigger.delay` — the wait before opening, in ms.

## When to use

- Naming icon-only buttons; a shortcut or exact value beside a control.
- Not for anything people must read or click (touch has no tooltips): use a `Popover` or the page.

## Examples

### Text variant

```tsx
import { Button, Tooltip, TooltipContent, TooltipTrigger } from "@zonsh/ui";

export function TextVariant() {
  return (
    <Tooltip>
      <TooltipTrigger render={<Button variant="ghost" />}>Opening hours</TooltipTrigger>
      <TooltipContent variant="text" side="bottom">
        Monday to Friday, 9:00 to 18:00.
      </TooltipContent>
    </Tooltip>
  );
}
```

### Delayed

A longer `delay` for controls people pass over (text links, a dense table); `delay={0}` for a label people look for every time. Here: 0, 150 (default) and 700ms.

```tsx
import { Button, Tooltip, TooltipContent, TooltipTrigger } from "@zonsh/ui";

export function Delayed() {
  return (
    <div className="flex flex-wrap gap-3">
      <Tooltip>
        <TooltipTrigger delay={0} render={<Button variant="secondary" />}>
          Instant
        </TooltipTrigger>
        <TooltipContent>Opens at once</TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger render={<Button variant="secondary" />}>Quick</TooltipTrigger>
        <TooltipContent>Opens after 150ms</TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger delay={700} render={<Button variant="secondary" />}>
          Delayed
        </TooltipTrigger>
        <TooltipContent>Opens after 700ms</TooltipContent>
      </Tooltip>
    </div>
  );
}
```

### With arrow

```tsx
import { Button, formatShortcut, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger, useShortcutKeys } from "@zonsh/ui";

/** "Copy" as the device writes it: ⌘C on Apple, Ctrl+C elsewhere. */
function CopyShortcut() {
  const { mod } = useShortcutKeys();
  return <>{formatShortcut(["mod", "C"], mod)}</>;
}

export function WithArrow() {
  return (
    <TooltipProvider>
      <div className="flex flex-wrap gap-3">
        {(["left", "top", "bottom", "right"] as const).map((side) => (
          <Tooltip key={side}>
            <TooltipTrigger render={<Button variant="secondary" size="sm" />}>{side}</TooltipTrigger>
            <TooltipContent side={side} arrow>
              <CopyShortcut />
            </TooltipContent>
          </Tooltip>
        ))}
      </div>
    </TooltipProvider>
  );
}
```

## Props

| Prop                                   | Type                                       | Default                  |
| -------------------------------------- | ------------------------------------------ | ------------------------ |
| `TooltipProvider.delay`                | `number` (ms)                              | `150`                    |
| `TooltipProvider.closeDelay`           | `number` (ms)                              | `0`                      |
| `TooltipProvider.timeout`              | `number` (ms) — window for instant re-open | `400`                    |
| `TooltipContent.variant`               | `"mono" \| "text"`                         | `"mono"`                 |
| `TooltipContent.side`                  | `"top" \| "right" \| "bottom" \| "left" …` | `"top"`                  |
| `TooltipContent.align`                 | `"start" \| "center" \| "end"`             | `"center"`               |
| `TooltipContent.sideOffset`            | `number`                                   | `6`                      |
| `TooltipContent.arrow`                 | `boolean`                                  | `false`                  |
| `TooltipContent.positioner` / `portal` | Base UI positioner / portal props          | —                        |
| `TooltipTrigger.delay` / `closeDelay`  | per-trigger override                       | provider, or `150` / `0` |

`Tooltip` is Base UI `Tooltip.Root` (`open`, `onOpenChange`, `disabled`, `trackCursorAxis` …). Data attributes: `data-variant` on the popup.

## Brand rules

- **Do** keep it to a few words, under one `TooltipProvider` per app or toolbar.
- **Don't** put links, buttons or essential information in it, or repeat a button's visible label.

## Accessibility

- Opens on hover and focus. It describes its trigger, not names it: icon-only triggers still need `aria-label`.
- To explain a disabled button, set `focusableWhenDisabled` on it so it can be hovered and focused; clicks still do nothing.

### Keyboard

| Key    | What it does                                                        |
| ------ | ------------------------------------------------------------------- |
| Tab    | Focusing the trigger opens its tooltip; moving focus away closes it |
| Escape | Closes the tooltip; focus stays on the trigger                      |

---

- Import: `import { TooltipProvider, Tooltip, TooltipTrigger, TooltipContent } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tooltip.tsx`
- Primitive: `@base-ui/react/tooltip` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/tooltip.md`)
