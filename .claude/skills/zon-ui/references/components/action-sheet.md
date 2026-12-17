# Action Sheet

```tsx
import { ActionSheet, ActionSheetAction, ActionSheetContent, ActionSheetTrigger, Button, Eyebrow, Heading } from "@zonsh/ui";
import { EllipsisIcon } from "lucide-react";
import * as React from "react";

/**
 * A phone-sized screen. Its layout containment makes it the box a sheet's fixed backdrop and
 * viewport fill, so the sheet opens inside the screen rather than across the docs page.
 */
function Phone({
  label,
  screen,
  children,
}: {
  label: string;
  screen: React.RefObject<HTMLDivElement | null>;
  children: React.ReactNode;
}) {
  return (
    <div
      ref={screen}
      className="relative mx-auto h-[600px] w-full max-w-[390px] overflow-hidden border border-field-edge [contain:layout_paint]"
    >
      <div role="region" aria-label={label} className="h-full overflow-y-auto px-5 pt-8">
        {children}
      </div>
    </div>
  );
}

const photos = [
  { name: "Harbour at dawn", meta: "IMG_2041 · 4.2 MB" },
  { name: "Market in Ribeira", meta: "IMG_2057 · 3.8 MB" },
  { name: "Tram 28", meta: "IMG_2063 · 5.1 MB" },
];

export function Basic() {
  const screen = React.useRef<HTMLDivElement>(null);
  const [done, setDone] = React.useState("");
  const toast = (words: string) => setDone(words);
  return (
    <Phone label="Photos screen" screen={screen}>
      <Eyebrow>Album</Eyebrow>
      <Heading level={3} className="mt-2">
        Porto, October
      </Heading>
      <ul className="mt-6">
        {photos.map((photo) => (
          <li
            key={photo.name}
            className="flex items-center justify-between gap-3 border-t border-border/60 py-3 last:border-b"
          >
            <div className="min-w-0">
              <p className="truncate text-15">{photo.name}</p>
              <p className="mt-0.5 font-mono text-11 text-muted-foreground">{photo.meta}</p>
            </div>
            <ActionSheet presentation="sheet">
              <ActionSheetTrigger
                render={<Button variant="ghost" size="icon-sm" aria-label={`Options for ${photo.name}`} />}
              >
                <EllipsisIcon />
              </ActionSheetTrigger>
              <ActionSheetContent
                portal={{ container: screen }}
                title={photo.name}
                description="Deleted photos stay in Recently deleted for 30 days."
              >
                <ActionSheetAction onClick={() => toast("Link copied")}>Share link</ActionSheetAction>
                <ActionSheetAction onClick={() => toast("Duplicated")}>Duplicate</ActionSheetAction>
                <ActionSheetAction onClick={() => toast("Moved to Favourites")}>
                  Move to Favourites
                </ActionSheetAction>
                <ActionSheetAction variant="destructive" onClick={() => toast("Photo deleted")}>
                  Delete photo
                </ActionSheetAction>
              </ActionSheetContent>
            </ActionSheet>
          </li>
        ))}
      </ul>
      <p className="mt-4 text-13 text-muted-foreground" aria-live="polite">
        {done}
      </p>
    </Phone>
  );
}
```

The choices for one thing — a photo, a message, a file — rising from the bottom of a phone screen where the thumb already is. A 20px card in the menu material holds an optional title and one sentence about what happens, then the actions, each a full-width 46px row with its label centred; apart from it, a second card holds Cancel. It sits 8px in from the screen's edges and above the home indicator.

The choices run edge to edge across their card, nothing inset: a choice's highlight fills the card's width, square where two choices meet and following the card's 20px corners at its top and bottom. The Cancel card is the button itself, so its highlight and its focus ring are the card's own shape. A choice lights up under the finger the moment it lands, a shade of its own ink (the destructive one deepens its red), and its card gives a little, to 98.5%, springing back when let go; Cancel does the same. Under reduced motion only the shade shows.

It is a Base UI Drawer underneath: it slides up over 300ms, follows the finger 1:1 when swiped down and closes past a flick, and the backdrop lightens as it goes. Escape, a tap on the backdrop, Cancel or any action closes it, and focus goes back to what opened it.

**On a desktop it is a dialog.** `presentation="auto"` (the default) shows the sheet on a phone — a coarse pointer under 768px — and the same two cards as a small centred dialog everywhere else. A sheet stuck to the bottom of a wide window is far from the pointer that opened it. A `Menu` was the other candidate; it was not chosen because a menu is anchored to its trigger and reads its items as menu items with arrow-key focus only, while an action sheet's title and message must be read, and the same content and focus order should hold in both forms.

## When to use

- Two to six actions on one thing, on a phone, where the thing's own screen has no room for them: Share, Duplicate, Move, Delete.
- Confirming a destructive action that has a gentler alternative ("Pause until January" or "Leave the course").
- A pointer on a desktop, near the trigger: a `Menu`. A yes-or-no confirmation with nothing else: an `AlertDialog`.
- Anything to fill in or read at length: a `Drawer`.

## Usage

```tsx
import { ActionSheet, ActionSheetAction, ActionSheetContent, ActionSheetTrigger, Button } from "@zonsh/ui";

<ActionSheet>
  <ActionSheetTrigger render={<Button variant="secondary" />}>Manage file</ActionSheetTrigger>
  <ActionSheetContent title="quarterly-plan.pdf">
    <ActionSheetAction onClick={share}>Share</ActionSheetAction>
    <ActionSheetAction onClick={duplicate}>Make a copy</ActionSheetAction>
    <ActionSheetAction variant="destructive" onClick={remove}>
      Delete
    </ActionSheetAction>
  </ActionSheetContent>
</ActionSheet>;
```

An action closes the sheet after its `onClick`; call `event.preventDefault()` there to keep it open. Cancel is added for you.

## Examples

### Auto

A sheet on a phone, a small dialog here. Icons go before every label or none.

```tsx
import { ActionSheet, ActionSheetAction, ActionSheetContent, ActionSheetTrigger, Button } from "@zonsh/ui";
import { CopyIcon, FolderInputIcon, ShareIcon, Trash2Icon } from "lucide-react";
import * as React from "react";

export function Auto() {
  const [done, setDone] = React.useState("");
  const toast = (words: string) => setDone(words);
  return (
    <div className="flex flex-col items-start gap-3">
    <ActionSheet>
      <ActionSheetTrigger render={<Button variant="secondary" />}>Manage file</ActionSheetTrigger>
      <ActionSheetContent title="quarterly-plan.pdf">
        <ActionSheetAction icon={<ShareIcon />} onClick={() => toast("Share sheet opened")}>
          Share
        </ActionSheetAction>
        <ActionSheetAction icon={<CopyIcon />} onClick={() => toast("Copy made")}>
          Make a copy
        </ActionSheetAction>
        <ActionSheetAction icon={<FolderInputIcon />} onClick={() => toast("Moved to Archive")}>
          Move to Archive
        </ActionSheetAction>
        <ActionSheetAction variant="destructive" icon={<Trash2Icon />} onClick={() => toast("File deleted")}>
          Delete
        </ActionSheetAction>
      </ActionSheetContent>
    </ActionSheet>
      <p className="text-13 text-muted-foreground" aria-live="polite">
        {done}
      </p>
    </div>
  );
}
```

### Controlled

`open` and `onOpenChange` open it from anywhere — after a swipe, a long press, or as here, a plain button.

```tsx
import { ActionSheet, ActionSheetAction, ActionSheetContent, Button } from "@zonsh/ui";
import * as React from "react";

export function Controlled() {
  const [open, setOpen] = React.useState(false);
  const [choice, setChoice] = React.useState("Nothing chosen yet.");
  return (
    <div className="flex flex-col items-start gap-3">
      <Button variant="secondary" onClick={() => setOpen(true)}>
        Leave the course
      </Button>
      <p className="text-13 text-muted-foreground" aria-live="polite">
        {choice}
      </p>
      <ActionSheet open={open} onOpenChange={setOpen}>
        <ActionSheetContent
          title="Leave Watercolour basics?"
          description="Your sketches stay in your library; your place in the class goes to the waiting list."
        >
          <ActionSheetAction onClick={() => setChoice("Paused until January.")}>
            Pause until January
          </ActionSheetAction>
          <ActionSheetAction variant="destructive" onClick={() => setChoice("You left the course.")}>
            Leave the course
          </ActionSheetAction>
        </ActionSheetContent>
      </ActionSheet>
    </div>
  );
}
```

### Inside a preview

A sheet's backdrop and viewport are fixed to the screen. In a phone-sized preview, render it into the preview with `portal={{ container }}` and give the preview `contain: layout paint`, so the sheet fills the preview instead of the window — as the first example does.

## Props

### ActionSheet

| Prop                   | Type                            | Default  | Notes                                                             |
| ---------------------- | ------------------------------- | -------- | ----------------------------------------------------------------- |
| `open`                 | `boolean`                       | —        | Controlled.                                                       |
| `defaultOpen`          | `boolean`                       | `false`  | Uncontrolled.                                                     |
| `onOpenChange`         | `(open, eventDetails?) => void` | —        | Opening and closing, by any means.                                |
| `onOpenChangeComplete` | `(open: boolean) => void`       | —        | After the motion has finished.                                    |
| `presentation`         | `"auto" \| "sheet" \| "dialog"` | `"auto"` | A sheet on a phone and a dialog elsewhere, or always one of them. |
| `children`             | `ReactNode`                     | —        | The trigger and the content.                                      |

### ActionSheetContent

| Prop          | Type                           | Default | Notes                                                                              |
| ------------- | ------------------------------ | ------- | ---------------------------------------------------------------------------------- |
| `title`       | `ReactNode`                    | —       | What the actions act on, one short line. The sheet's name.                         |
| `description` | `ReactNode`                    | —       | One sentence on what happens.                                                      |
| `cancel`      | `boolean`                      | `true`  | The separate Cancel card.                                                          |
| `labels`      | `Partial<ActionSheetMessages>` | —       | `cancel` ("Cancel"), and `actions` ("Actions"), the name without a title.          |
| `portal`      | `{ container?, keepMounted? }` | —       | Where it renders: a preview's element, say.                                        |
| `dir`         | `string`                       | —       | The popup's direction; inside a right-to-left `DirectionProvider` it follows that. |

### ActionSheetAction

| Prop           | Type                         | Default     | Notes                                                 |
| -------------- | ---------------------------- | ----------- | ----------------------------------------------------- |
| `variant`      | `"default" \| "destructive"` | `"default"` | The destructive ink, for the one action that deletes. |
| `icon`         | `ReactNode`                  | —           | A lucide icon before the label.                       |
| `closeOnClick` | `boolean`                    | `true`      | Closes the sheet after `onClick`.                     |

Every other prop goes to the `<button>`. `ActionSheetTrigger` takes Base UI's trigger props, `render` among them.

## Brand rules

- **Do** name each action by what it does to the thing ("Delete photo", "Move to Favourites"), with at most one destructive, last before Cancel.
- **Do** keep the title to what the sheet is about and the message to one sentence; no headline, no icon in the header.
- **Don't** put a primary button in a sheet, colour a row, or add a fill: the menu material and the destructive ink are the only marks.
- **Don't** reach for it for more than six actions, or for settings: that is a screen of its own or a `Drawer`.

## Accessibility

- A modal dialog named by its `title` (or "Actions"), described by its `description`. Focus moves to the first action when it opens, stays inside while it is open, and returns to the trigger when it closes.
- Actions are buttons in reading order; the destructive one says what it destroys in words, not only in red.
- Swiping down is never the only way out: Cancel, Escape and the backdrop close it too.
- Under reduced motion the sheet and the dialog fade in place instead of travelling.

### Keyboard

| Key             | What it does                                    |
| --------------- | ----------------------------------------------- |
| Enter / Space   | On the trigger, opens it; on an action, runs it |
| Tab / Shift+Tab | Moves through the actions and Cancel, inside it |
| Arrow Down / Up | Moves to the next or previous action, wrapping  |
| Escape          | Closes it without choosing                      |

---

- Import: `import { ActionSheet, ActionSheetTrigger, ActionSheetContent, ActionSheetAction } from "@zonsh/ui"`
- Source: `packages/ui/src/components/action-sheet.tsx`
- Primitive: `@base-ui/react/drawer` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/drawer.md`)
