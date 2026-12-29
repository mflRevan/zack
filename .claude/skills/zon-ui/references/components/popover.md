# Popover

```tsx
import { Button, Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger } from "@zonsh/ui";

export function Basic() {
  return (
    <Popover>
      <PopoverTrigger render={<Button variant="secondary" />}>When will it arrive?</PopoverTrigger>
      <PopoverContent>
        <PopoverTitle>After you order</PopoverTitle>
        <PopoverDescription>
          Orders placed before 14:00 leave the same day and usually arrive in two to three working days.
        </PopoverDescription>
      </PopoverContent>
    </Popover>
  );
}
```

A small panel attached to the control that opened it, in `material-menu` at 12px, scaling in from its trigger. Across, it stays within its trigger's room — in a narrow panel it shifts and narrows to fit; up and down it may use the window.

## Usage

```tsx
import {
  Button,
  Popover,
  PopoverContent,
  PopoverDescription,
  PopoverTitle,
  PopoverTrigger,
} from "@zonsh/ui";

<Popover>
  <PopoverTrigger render={<Button variant="secondary" />}>When will it arrive?</PopoverTrigger>
  <PopoverContent>
    <PopoverTitle>After you order</PopoverTitle>
    <PopoverDescription>Orders placed before 14:00 leave the same day.</PopoverDescription>
  </PopoverContent>
</Popover>;
```

The props you'll reach for: `render` on the trigger (to make it a `Button`), `side` / `align` on the content, and `arrow`.

## When to use

- A hint that needs more than a tooltip: a sentence and a link.
- A short inline form — invite someone, rename a tag.
- Not for a list of actions (`Menu`), nor a task with a heading, scroll and footer (`Dialog`).
- Not for a glance at where a link goes (`PreviewCard`, which never opens on touch). A popover is a panel you act in, opened by a button and announced as a dialog.

## Examples

### With arrow

Base UI flips the side when there is no room.

```tsx
import { Button, Popover, PopoverContent, PopoverDescription, PopoverTrigger } from "@zonsh/ui";
import { InfoIcon } from "lucide-react";

export function WithArrow() {
  return (
    <div className="flex flex-wrap gap-3">
      {(["left", "top", "bottom", "right"] as const).map((side) => (
        <Popover key={side}>
          <PopoverTrigger
            render={<Button variant="secondary" size="icon" aria-label={`Details (${side})`} />}
          >
            <InfoIcon />
          </PopoverTrigger>
          <PopoverContent side={side} arrow className="w-60">
            <PopoverDescription>Opens on the {side}. The notch points at the trigger.</PopoverDescription>
          </PopoverContent>
        </Popover>
      ))}
    </div>
  );
}
```

### With form

```tsx
import { Button, Field, FieldLabel, Input, Popover, PopoverClose, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger } from "@zonsh/ui";

export function WithForm() {
  return (
    <Popover>
      <PopoverTrigger render={<Button variant="secondary" />}>Invite a colleague</PopoverTrigger>
      <PopoverContent align="start" className="w-80 gap-4">
        <div className="flex flex-col gap-1.5">
          <PopoverTitle>Invite a colleague</PopoverTitle>
          <PopoverDescription>They get read access to this project.</PopoverDescription>
        </div>
        <Field>
          <FieldLabel>Work email</FieldLabel>
          <Input type="email" placeholder="name@company.com" />
        </Field>
        <div className="flex justify-end gap-2">
          <PopoverClose render={<Button variant="ghost" size="sm" />}>Cancel</PopoverClose>
          <PopoverClose render={<Button size="sm" />}>Send invite</PopoverClose>
        </div>
      </PopoverContent>
    </Popover>
  );
}
```

### Open on hover

`openOnHover` on the trigger: hover intent as well as click.

```tsx
import { Button, Popover, PopoverContent, PopoverDescription, PopoverTrigger } from "@zonsh/ui";

export function OpenOnHover() {
  return (
    <Popover>
      <PopoverTrigger openOnHover delay={200} render={<Button variant="ghost" />}>
        Returns
      </PopoverTrigger>
      <PopoverContent side="top">
        <PopoverDescription>Send anything back within 30 days, in its original packaging.</PopoverDescription>
      </PopoverContent>
    </Popover>
  );
}
```

## On phones

A popover is fine on a phone for what a glance takes in: a sentence, a link, a short list. It opens beside its trigger and keeps inside the screen, flipping when there is no room. A popover that holds a form, a long list or anything a thumb must work through is cramped there: open a [`Drawer`](drawer.md) (`side="bottom"`) on phones instead — `FilterBar` does that with its editors (`sheet`), and a `Select` opens the platform's own picker with `native="touch"`. Don't open a popover on hover alone on a touch screen; give it a trigger that a tap opens.

## Props

| Prop                         | Type                                                                       | Default    |
| ---------------------------- | -------------------------------------------------------------------------- | ---------- |
| `PopoverContent.side`        | `"top" \| "right" \| "bottom" \| "left" \| "inline-start" \| "inline-end"` | `"bottom"` |
| `PopoverContent.align`       | `"start" \| "center" \| "end"`                                             | `"center"` |
| `PopoverContent.sideOffset`  | `number \| OffsetFunction`                                                 | `8`        |
| `PopoverContent.alignOffset` | `number \| OffsetFunction`                                                 | `0`        |
| `PopoverContent.arrow`       | `boolean`                                                                  | `false`    |
| `PopoverContent.positioner`  | other `Popover.Positioner` props (`collisionPadding`, `anchor`, `sticky`)  | —          |
| `PopoverContent.portal`      | `Popover.Portal` props                                                     | —          |
| `PopoverTrigger.openOnHover` | `boolean`, with `delay` / `closeDelay`                                     | `false`    |

`Popover` is Base UI `Popover.Root` (`open`, `onOpenChange`, `modal`, `handle` …). `PopoverContent` renders Portal → Positioner → Popup and forwards Popup props. It is 288px wide (never wider than the room); override with `className="w-80"`.

## Brand rules

- **Do** keep it to a title, a sentence or two and at most two small actions.
- **Do** use `PopoverClose` with `Button size="sm"` for actions.
- **Don't** change the radius or swap `material-menu` for a flat fill.
- **Don't** open a popover from a popover.

## Accessibility

- The trigger gets `aria-expanded` and `aria-controls`; `PopoverTitle` and `PopoverDescription` label and describe the popup.
- Focus moves into the popup if it has focusable content and returns to the trigger on close. Outside clicks close it.
- Hover-opened popovers still open on click and keyboard; never make hover the only way in.

### Keyboard

| Key             | What it does                                                                         |
| --------------- | ------------------------------------------------------------------------------------ |
| Enter / Space   | Opens or closes the popover from its trigger                                         |
| Tab / Shift+Tab | Moves through the popup's controls; tabbing past the last one closes it and moves on |
| Escape          | Closes the popover and returns focus to the trigger                                  |

---

- Import: `import { Popover, PopoverTrigger, PopoverContent, PopoverTitle, PopoverDescription, PopoverClose } from "@zonsh/ui"`
- Source: `packages/ui/src/components/popover.tsx`
- Primitive: `@base-ui/react/popover` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/popover.md`)
