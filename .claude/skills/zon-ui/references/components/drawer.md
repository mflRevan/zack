# Drawer

```tsx
import { Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger } from "@zonsh/ui";

export function BottomSheet() {
  return (
    <Drawer>
      <DrawerTrigger render={<Button variant="secondary" />}>Add photos</DrawerTrigger>
      <DrawerContent>
        <DrawerHeader>
          <DrawerTitle>Add photos to "Lisbon, May"</DrawerTitle>
          <DrawerDescription>
            Upload from this device, or pick from photos you already have.
          </DrawerDescription>
        </DrawerHeader>
        <DrawerFooter>
          <DrawerClose render={<Button variant="secondary" />}>Choose from library</DrawerClose>
          <DrawerClose render={<Button />}>Upload photos</DrawerClose>
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  );
}
```

A panel that slides in from an edge and follows the finger. It wears the card material; its geometry says where it lives: the **bottom sheet** has 20px top corners and a grab handle, the **side panel** a square edge against the viewport. The backdrop fades with the swipe (`--drawer-swipe-progress`); content clears the bottom safe area.

## Usage

```tsx
import {
  Button,
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
  DrawerTrigger,
} from "@zonsh/ui";

<Drawer side="right">
  <DrawerTrigger render={<Button variant="secondary" />}>Notification settings</DrawerTrigger>
  <DrawerContent>
    <DrawerHeader>
      <DrawerTitle>Notifications</DrawerTitle>
      <DrawerDescription>Choose what reaches your inbox.</DrawerDescription>
    </DrawerHeader>
    …
    <DrawerFooter>
      <DrawerClose render={<Button />}>Done</DrawerClose>
    </DrawerFooter>
  </DrawerContent>
</Drawer>;
```

The props you'll reach for: `side` and `open` / `onOpenChange` on `Drawer`, and `size` on `DrawerContent`.

There is no `DrawerBody`: `DrawerContent` stacks its children 24px apart, pads them (24px, 32px from `sm`) and scrolls them, so header, content and footer go straight inside. Don't add `px-6` or a scroll wrapper. Pull edge-to-edge content out with `-mx-6 sm:-mx-8`. `DrawerFooter` sits at the bottom of a side panel.

## When to use

- `side="bottom"` — mobile tasks from the thumb: share options, filters, a short form.
- `size="full"` — a bottom sheet edge to edge, for wide content and tables. Add `snapPoints` (with `fullHeight`) for a peek-then-expand sheet.
- `side="right"` / `"left"` — settings, filters or a detail view on desktop. 416px wide, 480px from 1280px; a `w-*` class sets your own.
- Not when nothing needs a gesture: a centred task is a `Dialog`.
- On phones, in place of a `Dialog` or a `Popover` that holds a form or a long list (see "On phones" in [Dialog](dialog.md) and [Popover](popover.md)); `FilterBar` opens its editors in one there.

## Examples

### Full width

Edge to edge, with handle and top corners. Keep reading content in a centred `max-w-3xl` column.

```tsx
import { Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger } from "@zonsh/ui";

const releaseSections = [
  [
    "New",
    "Folders can now be shared with people outside your workspace. They see only that folder, and you can revoke access at any time.",
  ],
  [
    "Improved",
    "Search looks inside attachments as well as notes, and results appear as you type instead of after you press Enter.",
  ],
  [
    "Fixed",
    "Notes edited offline on two devices no longer overwrite each other; both versions are kept and marked for you to merge.",
  ],
  [
    "Changed",
    "The old export format is gone. Export now writes Markdown files with your folders kept as directories.",
  ],
  [
    "Upgrading",
    "Nothing to do: the app updates itself the next time it starts. Notes stay exactly where they are.",
  ],
  [
    "Known issues",
    "Very large attachments can take a while to index after the update. Search fills in as indexing finishes.",
  ],
] as const;

export function FullWidth() {
  return (
    <Drawer>
      <DrawerTrigger render={<Button variant="secondary" />}>Read the release notes</DrawerTrigger>
      <DrawerContent size="full">
        <DrawerHeader className="mx-auto w-full max-w-3xl">
          <DrawerTitle>Version 2.4</DrawerTitle>
          <DrawerDescription>What changed in this release.</DrawerDescription>
        </DrawerHeader>
        <div className="mx-auto grid w-full max-w-3xl gap-6 text-[15px] leading-relaxed text-foreground-soft sm:grid-cols-2">
          {releaseSections.map(([title, body], index) => (
            <section key={index} className="flex flex-col gap-1">
              <h3 className="m-0 font-body text-[15px] font-medium text-foreground">{title}</h3>
              <p className="m-0">{body}</p>
            </section>
          ))}
        </div>
        <DrawerFooter className="mx-auto w-full max-w-3xl">
          <DrawerClose render={<Button variant="secondary" />}>Close</DrawerClose>
          <DrawerClose render={<Button />}>Update now</DrawerClose>
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  );
}
```

### Side panel

`side` sets the placement and the swipe direction. Sides are the screen's, also right to left, where only the panel's contents mirror.

```tsx
import { Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger, Switch } from "@zonsh/ui";

export function SidePanel() {
  return (
    <div className="flex flex-wrap gap-3">
      {(["left", "right"] as const).map((side) => (
        <Drawer key={side} side={side}>
          <DrawerTrigger render={<Button variant="secondary" />}>
            Notification settings ({side})
          </DrawerTrigger>
          <DrawerContent>
            <DrawerHeader>
              <DrawerTitle>Notifications</DrawerTitle>
              <DrawerDescription>
                Choose what reaches your inbox. Swipe the panel away to close it.
              </DrawerDescription>
            </DrawerHeader>
            <div className="flex flex-col gap-4 text-sm">
              <label className="flex items-center justify-between gap-4">
                Weekly project summary
                <Switch defaultChecked />
              </label>
              <label className="flex items-center justify-between gap-4">
                A sync fails
                <Switch defaultChecked />
              </label>
              <label className="flex items-center justify-between gap-4">
                Someone comments on your article
                <Switch />
              </label>
            </div>
            <DrawerFooter>
              <DrawerClose render={<Button />}>Done</DrawerClose>
            </DrawerFooter>
          </DrawerContent>
        </Drawer>
      ))}
    </div>
  );
}
```

### Snap points

0–1 are fractions of the viewport height; larger numbers or `"px"`/`"rem"` strings are fixed heights. Pair with `fullHeight` so the body scrolls to its end at the peek height.

```tsx
import { Button, Drawer, DrawerContent, DrawerDescription, DrawerHeader, DrawerTitle, DrawerTrigger, Field, FieldLabel, Input } from "@zonsh/ui";

const snapPoints = ["220px", 1];

export function SnapPoints() {
  return (
    <Drawer snapPoints={snapPoints}>
      <DrawerTrigger render={<Button variant="secondary" />}>Trip notes</DrawerTrigger>
      <DrawerContent fullHeight>
        <DrawerHeader>
          <DrawerTitle>Trip notes</DrawerTitle>
          <DrawerDescription>Drag the sheet up for the full view, or down to dismiss it.</DrawerDescription>
        </DrawerHeader>
        <div className="flex flex-col gap-4 text-[15px] leading-relaxed text-foreground-soft">
          {Array.from({ length: 8 }, (_, index) => (
            <p key={index} className="m-0">
              Day {index + 1}: the old town in the morning, lunch by the river, and an early night before the
              next train.
            </p>
          ))}
        </div>
        <Field>
          <FieldLabel>Add a note</FieldLabel>
          <Input placeholder="What did you do today?" />
        </Field>
      </DrawerContent>
    </Drawer>
  );
}
```

## Dragging

The sheet follows the pointer 1:1 (an inline transform, plus `--drawer-swipe-movement-*`). On release it settles, snaps to the nearest point, or leaves — past half its size or on a flick — over a duration scaled by `--drawer-swipe-strength`. Dragging past the top is damped.

- **Touch** drags from anywhere; a scrolling body scrolls first and hands over at its top.
- **Mouse** drags from anywhere but a control (buttons, links, inputs, labels) or a scrolling body, so text stays selectable. The 28px handle band always starts a drag.
- `data-base-ui-swipe-ignore` keeps an element (a chart, a map) from starting a swipe.

Motion: `styles/parts/overlays.css`. Data attributes: `data-side` and `data-size` (bottom sheets) on the popup, plus Base UI's `data-swiping`, `data-expanded`, `data-swipe-direction`.

## Props

| Prop                                     | Type                                                                          | Default                 |
| ---------------------------------------- | ----------------------------------------------------------------------------- | ----------------------- |
| `Drawer.side`                            | `"bottom" \| "right" \| "left"`                                               | `"bottom"`              |
| `Drawer.swipeDirection`                  | `"down" \| "up" \| "left" \| "right"` — overrides the one derived from `side` | from `side`             |
| `Drawer.snapPoints`                      | `(number \| string)[]`                                                        | —                       |
| `Drawer.snapPoint` / `onSnapPointChange` | controlled snap point                                                         | —                       |
| `Drawer.open` / `onOpenChange`           | controlled state                                                              | —                       |
| `DrawerContent.size`                     | `"default" \| "full"` — bottom sheets: centred (≤672px) or full width         | `"default"`             |
| `DrawerContent.fullHeight`               | `boolean` — bottom sheets: fixed full height, body scrolls (for snap points)  | `false`                 |
| `DrawerContent.showCloseButton`          | `boolean`                                                                     | `true`                  |
| `DrawerContent.showHandle`               | `boolean`                                                                     | `true` on bottom sheets |
| `DrawerContent.labels`                   | `{ close? }` — the close button's name                                        | `"Close"`               |
| `DrawerContent.portal`                   | `Drawer.Portal` props                                                         | —                       |

`Drawer` wraps Base UI `Drawer.Root` and forwards its props (`modal`, `snapToSequentialPoints`, `handle`, …). `DrawerContent` renders Portal → Backdrop → Viewport → Popup → handle band → body.

The close button's name defaults to `messages.drawer.close`.

## Brand rules

- **Do** use the bottom sheet on mobile and the side panel on desktop.
- **Do** keep the card material; inputs share its `--field-edge`.
- **Don't** round the edge against the viewport or float the panel off it.
- **Don't** add blur to the backdrop or a heavier shadow.
- **Don't** hide the only way to close behind a gesture; keep the close button unless the footer has a close action.

## Accessibility

- Modal by default: focus is trapped, the page is inert and scroll-locked, and focus returns to the trigger on close.
- Swipe is never the only way out; keep `DrawerClose` or the corner button.
- `DrawerTitle` labels the panel; the grab handle is decorative (`aria-hidden`).
- Under reduced motion the slide is instant (`--duration` is 0).

### Keyboard

| Key             | What it does                                                                        |
| --------------- | ----------------------------------------------------------------------------------- |
| Enter / Space   | Opens the drawer from its trigger                                                   |
| Tab / Shift+Tab | Moves through the panel's controls; in the default modal drawer, focus stays inside |
| Escape          | Closes the drawer and returns focus to the trigger                                  |

Swiping and snap points have no keys of their own; the panel's controls reach every state.

---

- Import: `import { Drawer, DrawerTrigger, DrawerContent, DrawerHeader, DrawerTitle, DrawerDescription, DrawerFooter, DrawerClose } from "@zonsh/ui"`
- Source: `packages/ui/src/components/drawer.tsx`
- Primitive: `@base-ui/react/drawer` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/drawer.md`)
