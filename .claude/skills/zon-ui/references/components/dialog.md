# Dialog

```tsx
import { Button, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@zonsh/ui";

export function Basic() {
  return (
    <Dialog>
      <DialogTrigger render={<Button variant="secondary" />}>Share album</DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Share this album</DialogTitle>
          <DialogDescription>
            Anyone with the link can view the 48 photos in "Lisbon, May". They can download them, but not edit
            or delete anything.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose render={<Button variant="secondary" />}>Not now</DialogClose>
          <DialogClose render={<Button />}>Copy link</DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
```

A focused task on top of the page: a Licht title, a sentence or two, actions, and a round close button in the corner. A dialog is an **object**: card geometry (20px corners, `--field-edge` border, 160° gradient, inset highlight) plus the menu float shadow, over a plain `black/40` backdrop (`black/60` dark), no blur. It fades and scales from 0.97 over 150ms.

## Usage

```tsx
import {
  Button,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@zonsh/ui";

<Dialog>
  <DialogTrigger render={<Button variant="secondary" />}>Share album</DialogTrigger>
  <DialogContent>
    <DialogHeader>
      <DialogTitle>Share this album</DialogTitle>
      <DialogDescription>Anyone with the link can view the photos.</DialogDescription>
    </DialogHeader>
    <DialogFooter>
      <DialogClose render={<Button variant="secondary" />}>Not now</DialogClose>
      <DialogClose render={<Button />}>Copy link</DialogClose>
    </DialogFooter>
  </DialogContent>
</Dialog>;
```

The props you'll reach for: `open` / `onOpenChange` on `Dialog`, and `size` on `DialogContent`.

## When to use

- A short task that keeps the page behind it: rename a project, share an album, edit a record.
- A detail view quicker to dismiss than to navigate back from.
- Not for confirmations — use `AlertDialog`. Not for panels with gestures — use `Drawer`. Not for long flows — give them a page.

## Examples

### With form

Control `open` to close after a submit. Put the `<form>` inside `DialogContent` with `className="contents"` so the dialog's layout still applies.

```tsx
import { Button, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Field, FieldLabel, Input } from "@zonsh/ui";
import * as React from "react";

export function WithForm() {
  const [open, setOpen] = React.useState(false);
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="secondary" />}>Rename project</DialogTrigger>
      <DialogContent size="sm">
        <form
          className="contents"
          onSubmit={(event) => {
            event.preventDefault();
            setOpen(false);
          }}
        >
          <DialogHeader>
            <DialogTitle>Rename this project</DialogTitle>
            <DialogDescription>The new name shows up for everyone on your team.</DialogDescription>
          </DialogHeader>
          <Field>
            <FieldLabel>Project name</FieldLabel>
            <Input name="name" defaultValue="Marketing site" />
          </Field>
          <DialogFooter>
            <DialogClose render={<Button variant="secondary" />}>Cancel</DialogClose>
            <Button type="submit">Save name</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
```

### Form in a dialog

Past about four fields, use the width: the form in `DialogBody` as a `@container`, two columns when there is room (`grid gap-5 @md:grid-cols-2`), long fields across both (`@md:col-span-2`). The footer sits outside the `<form>`, so give the `Form` an `id` and the submit button `form="…"`; the actions stay in view while the body scrolls.

```tsx
import { Button, Dialog, DialogBody, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Field, FieldDescription, FieldError, FieldLabel, Form, Input, NativeSelect, NativeSelectOption } from "@zonsh/ui";
import * as React from "react";

export function FormInDialog() {
  const [open, setOpen] = React.useState(false);
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger render={<Button variant="secondary" />}>Add address</DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Add a delivery address</DialogTitle>
          <DialogDescription>
            Orders placed before 2 pm leave for this address the same day.
          </DialogDescription>
        </DialogHeader>
        {/* The body is the container: two columns once it is wide enough, one on a phone. */}
        <DialogBody className="@container">
          <Form
            id="delivery-address"
            className="grid gap-5 @md:grid-cols-2"
            onFormSubmit={() => setOpen(false)}
          >
            <Field name="name">
              <FieldLabel>Full name</FieldLabel>
              <Input required autoComplete="name" />
              <FieldError match="valueMissing">Whose name goes on the label?</FieldError>
            </Field>
            <Field name="company">
              <FieldLabel>Company (optional)</FieldLabel>
              <Input autoComplete="organization" />
            </Field>
            <Field name="street" className="@md:col-span-2">
              <FieldLabel>Street and number</FieldLabel>
              <Input required autoComplete="address-line1" />
              <FieldError match="valueMissing">We need a street to deliver to.</FieldError>
            </Field>
            <Field name="postcode">
              <FieldLabel>Postcode</FieldLabel>
              <Input required autoComplete="postal-code" />
              <FieldError match="valueMissing">Add the postcode.</FieldError>
            </Field>
            <Field name="city">
              <FieldLabel>City</FieldLabel>
              <Input required autoComplete="address-level2" />
              <FieldError match="valueMissing">Add the city.</FieldError>
            </Field>
            <Field name="country">
              <FieldLabel>Country</FieldLabel>
              <NativeSelect defaultValue="de" autoComplete="country">
                <NativeSelectOption value="at">Austria</NativeSelectOption>
                <NativeSelectOption value="de">Germany</NativeSelectOption>
                <NativeSelectOption value="nl">Netherlands</NativeSelectOption>
                <NativeSelectOption value="ch">Switzerland</NativeSelectOption>
              </NativeSelect>
            </Field>
            <Field name="phone">
              <FieldLabel>Phone (optional)</FieldLabel>
              <Input type="tel" autoComplete="tel" />
              <FieldDescription>Only for the courier, if they can't find you.</FieldDescription>
            </Field>
          </Form>
        </DialogBody>
        <DialogFooter>
          <DialogClose render={<Button variant="secondary" />}>Cancel</DialogClose>
          {/* Outside the <form>, so it names it: `form` submits the form by its id. */}
          <Button type="submit" form="delivery-address">
            Save address
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
```

### Scrolling body

`DialogBody` scrolls between a fixed header and footer once the dialog reaches the viewport height; a `max-h` on `DialogContent` scrolls sooner.

```tsx
import { Button, Dialog, DialogBody, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@zonsh/ui";

const sections = [
  [
    "Delivery times",
    "Orders placed before 2 pm leave the warehouse the same day and usually arrive in two to four working days.",
  ],
  [
    "Shipping costs",
    "Shipping is calculated at checkout from the weight of the parcel and where it is going.",
  ],
  [
    "Returns",
    "Send anything back within 30 days, unused and in its original packaging. The return label is in the box.",
  ],
  ["Refunds", "We refund to the original payment method within five working days of the parcel arriving."],
  [
    "Damaged items",
    "Send us a photo of the damage and we will replace the item or refund it, whichever you prefer.",
  ],
  ["Tracking", "You get a tracking link by email as soon as the parcel is handed to the carrier."],
] as const;

export function ScrollingBody() {
  return (
    <Dialog>
      <DialogTrigger render={<Button variant="secondary" />}>Shipping and returns</DialogTrigger>
      {/* Capped, so the body scrolls on tall screens too; without it the dialog grows to the viewport.
          `min(…, 100%)` keeps the cap from outgrowing a short screen (a phone on its side). */}
      <DialogContent className="max-h-[min(32rem,100%)]">
        <DialogHeader>
          <DialogTitle>Shipping and returns</DialogTitle>
          <DialogDescription>The header and footer stay put; the body scrolls.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <div className="flex flex-col gap-6">
            {[...sections, ...sections].map(([title, body], index) => (
              <section key={index} className="flex flex-col gap-1">
                <h3 className="m-0 font-body text-[15px] font-medium text-foreground">{title}</h3>
                <p className="m-0">{body}</p>
              </section>
            ))}
          </div>
        </DialogBody>
        <DialogFooter>
          <DialogClose render={<Button />}>Got it</DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
```

### Sizes

Pick the size by the content. From 1280px each size but `sm` steps up.

| Size      | Max width                                             | For                                                              |
| --------- | ----------------------------------------------------- | ---------------------------------------------------------------- |
| `sm`      | 416px                                                 | One field or a short message: rename, a single choice            |
| `default` | 576px, 704px from 1280px                              | Most tasks: a short read, a form in two columns, a list of files |
| `lg`      | 768px, 960px from 1280px                              | A table, a longer form, settings with several groups             |
| `xl`      | 960px, 1216px from 1280px                             | Side by side: a comparison, a preview next to its form           |
| `full`    | The screen but an 8px gutter, rounded like the others | A workspace: an editor, a reader, a gallery                      |

On phones every size but `full` is full width minus a 16px gutter. The description keeps a 640px measure. A `max-w-*` class replaces the size at every breakpoint.

```tsx
import { Button, Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@zonsh/ui";

export function Sizes() {
  return (
    <div className="flex flex-wrap gap-3">
      {(["sm", "default", "lg", "xl", "full"] as const).map((size) => (
        <Dialog key={size}>
          <DialogTrigger render={<Button variant="secondary" />}>{size}</DialogTrigger>
          <DialogContent size={size}>
            <DialogHeader>
              <DialogTitle>Your changes are saved.</DialogTitle>
              <DialogDescription>This dialog uses size "{size}".</DialogDescription>
            </DialogHeader>
          </DialogContent>
        </Dialog>
      ))}
    </div>
  );
}
```

## On phones

A dialog stays a centred card on a phone, full width less a 16px gutter, and its body scrolls inside it. That suits a confirmation, a short message, a choice of two. A form or a task that wants the thumb — filters, a share sheet, an address — reads better as a bottom sheet: use a [`Drawer`](drawer.md) (`side="bottom"`) there, or both, a `Dialog` from `md` up and a `Drawer` below it. The close button takes a 44px tap area on a touch screen (`touch-target`); a dialog with fields keeps their 16px text, so the phone does not zoom in.

## Props

| Prop                                          | Type                                                      | Default         |
| --------------------------------------------- | --------------------------------------------------------- | --------------- |
| `Dialog.open` / `defaultOpen`                 | `boolean`                                                 | —               |
| `Dialog.onOpenChange`                         | `(open, details) => void`                                 | —               |
| `Dialog.modal`                                | `boolean \| "trap-focus"`                                 | `true`          |
| `DialogContent.size`                          | `"sm" \| "default" \| "lg" \| "xl" \| "full"` (see Sizes) | `"default"`     |
| `DialogContent.showCloseButton`               | `boolean`                                                 | `true`          |
| `DialogContent.labels`                        | `{ close? }` — the close button's name                    | `"Close"`       |
| `DialogContent.portal`                        | `Dialog.Portal` props (`container`, `keepMounted`)        | —               |
| `DialogContent.initialFocus` / `finalFocus`   | ref, boolean or function                                  | Base UI default |
| `DialogTrigger.render` / `DialogClose.render` | element to render as, e.g. `<Button />`                   | —               |

`Dialog` is Base UI `Dialog.Root` with all its props (`handle`, `actionsRef`, `disablePointerDismissal`, …). `DialogContent` renders Portal → Backdrop → Viewport → Popup and forwards Popup props. The size sets `--dialog-width`. Data attributes: `data-size` on the popup, plus Base UI's `data-open`, `data-nested`, `data-starting-style`, `data-ending-style`.

The close button's name defaults to `messages.dialog.close`.

## Brand rules

- **Do** pick the size by the content; past four fields, two columns.
- **Do** lead the title with the outcome: "Rename this project", not "Project settings".
- **Do** keep one primary in the footer; cancel is `secondary`.
- **Do** keep the card material; the `--field-edge` border ties the dialog to its inputs.
- **Don't** add a blur to the backdrop or a heavier shadow to the popup.
- **Don't** change the radius: dialogs are objects at 20px.
- **Don't** nest a dialog in a dialog for a confirmation — open an `AlertDialog`.

## Accessibility

- Focus moves to the first tabbable element, is trapped, and returns to the trigger on close.
- `DialogTitle` labels and `DialogDescription` describes it; always render a title.
- Keep a visible close control inside (the corner button or a `DialogClose`) so touch screen-reader users can leave.
- Every focusable element keeps the flush 2px `--control-focus` outline.

### Keyboard

| Key             | What it does                                                                 |
| --------------- | ---------------------------------------------------------------------------- |
| Enter / Space   | Opens the dialog from its trigger                                            |
| Tab / Shift+Tab | Moves through the dialog's controls; focus wraps and never leaves the dialog |
| Escape          | Closes the dialog and returns focus to the trigger                           |

---

- Import: `import { Dialog, DialogTrigger, DialogContent, DialogHeader, DialogTitle, DialogDescription, DialogBody, DialogFooter } from "@zonsh/ui"`
- Source: `packages/ui/src/components/dialog.tsx`
- Primitive: `@base-ui/react/dialog` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/dialog.md`)
