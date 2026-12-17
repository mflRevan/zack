# Alert Dialog

```tsx
import { AlertDialog, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Button } from "@zonsh/ui";

export function Destructive() {
  return (
    <AlertDialog>
      <AlertDialogTrigger render={<Button variant="destructive" />}>Remove integration</AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Remove this integration?</AlertDialogTitle>
          <AlertDialogDescription>
            Events will stop syncing from your calendar. Events already imported stay where they are.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
          <AlertDialogClose render={<Button variant="destructive" />}>Remove integration</AlertDialogClose>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
```

A `Dialog` for a decision someone must make before going on. It is announced as an alert, ignores outside clicks and has no close button: the footer holds the two answers.

## Usage

```tsx
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
  Button,
} from "@zonsh/ui";

<AlertDialog>
  <AlertDialogTrigger render={<Button variant="destructive" />}>Remove integration</AlertDialogTrigger>
  <AlertDialogContent>
    <AlertDialogHeader>
      <AlertDialogTitle>Remove this integration?</AlertDialogTitle>
      <AlertDialogDescription>Events will stop syncing.</AlertDialogDescription>
    </AlertDialogHeader>
    <AlertDialogFooter>
      <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
      <AlertDialogClose render={<Button variant="destructive" />} onClick={remove}>
        Remove integration
      </AlertDialogClose>
    </AlertDialogFooter>
  </AlertDialogContent>
</AlertDialog>;
```

The props you'll reach for: `open` / `onOpenChange` on `AlertDialog`, `render` on `AlertDialogClose`, `size` on `AlertDialogContent`.

## When to use

- Confirming what cannot be undone: "Remove this integration?", "Delete workspace?".
- Leaving with unsaved work: "Save your changes first?".
- Not for information (a toast or inline message) or tasks with fields (`Dialog`).

## Examples

### Unsaved changes

Control `open` when the confirm does work before closing.

```tsx
import { AlertDialog, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Button } from "@zonsh/ui";
import * as React from "react";

export function UnsavedChanges() {
  const [open, setOpen] = React.useState(false);
  const [saved, setSaved] = React.useState(false);
  return (
    <div className="flex items-center gap-4">
      <AlertDialog open={open} onOpenChange={setOpen}>
        <AlertDialogTrigger render={<Button variant="secondary" />}>Leave editor</AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Save your changes first?</AlertDialogTitle>
            <AlertDialogDescription>
              You edited the chapter draft. If you leave now, those edits are lost.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="secondary" />}>Discard edits</AlertDialogClose>
            <Button
              onClick={() => {
                setSaved(true);
                setOpen(false);
              }}
            >
              Save and leave
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      {saved && <span className="text-sm text-muted-foreground">Your changes are saved.</span>}
    </div>
  );
}
```

### Pending confirm

When the confirm can fail, keep the dialog open until it settles: the confirm takes `loading`, the other choice is disabled and Escape waits. On failure, say what to do in a `role="alert"` line and keep both choices; close only on success.

```tsx
import { AlertDialog, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Button } from "@zonsh/ui";
import { CircleAlertIcon } from "lucide-react";
import * as React from "react";

const DELETE_LATENCY = 800;

/**
 * The confirm does work before it closes: it shows a spinner, the dialog holds while it runs, and a
 * failure is said in the dialog, which stays open so the person can try again or keep the page.
 * Here the first attempt fails and the second goes through.
 */
export function Pending() {
  const [open, setOpen] = React.useState(false);
  const [pending, setPending] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [deleted, setDeleted] = React.useState(false);
  const attempts = React.useRef(0);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);

  const remove = () => {
    setPending(true);
    setError(null);
    timer.current = setTimeout(() => {
      setPending(false);
      attempts.current += 1;
      if (attempts.current === 1) {
        setError("The page couldn't be deleted: the connection dropped. Try again.");
        return;
      }
      setOpen(false);
      setDeleted(true);
    }, DELETE_LATENCY);
  };

  return (
    <div className="flex items-center gap-4">
      <AlertDialog
        open={open}
        onOpenChange={(next) => {
          // While the delete runs, Escape does not close the dialog: its answer is still to come.
          if (pending) return;
          setOpen(next);
          if (next) setError(null);
        }}
      >
        <AlertDialogTrigger render={<Button variant="destructive" />}>Delete page</AlertDialogTrigger>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Delete “Spring catalogue”?</AlertDialogTitle>
            <AlertDialogDescription>
              The page and its 14 product cards are deleted for everyone. The products themselves stay in the
              shop.
            </AlertDialogDescription>
          </AlertDialogHeader>
          {error && (
            <p role="alert" className="m-0 flex items-start gap-2 text-sm text-destructive">
              <CircleAlertIcon aria-hidden className="mt-0.5 size-4 shrink-0" />
              {error}
            </p>
          )}
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="secondary" />} disabled={pending}>
              Keep page
            </AlertDialogClose>
            <Button variant="destructive" loading={pending} loadingLabel="Deleting page" onClick={remove}>
              Delete page
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      {deleted && (
        <span role="status" className="text-sm text-muted-foreground">
          “Spring catalogue” is deleted.
        </span>
      )}
    </div>
  );
}
```

### Sizes

`sm` fits most questions; `lg` and `xl` show what a confirmation affects. On mobile every size is full width minus a 16px gutter.

```tsx
import { AlertDialog, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Button } from "@zonsh/ui";

const alertSizes = [
  { size: "sm", width: "416px" },
  { size: "default", width: "512px" },
  { size: "lg", width: "704px" },
  { size: "xl", width: "896px" },
] as const;

export function Sizes() {
  return (
    <div className="flex flex-wrap gap-3">
      {alertSizes.map(({ size, width }) => (
        <AlertDialog key={size}>
          <AlertDialogTrigger render={<Button variant="secondary" />}>{size}</AlertDialogTrigger>
          <AlertDialogContent size={size}>
            <AlertDialogHeader>
              <AlertDialogTitle>Archive this project?</AlertDialogTitle>
              <AlertDialogDescription>
                Its pages, notes and files move to the archive and stay readable. This dialog uses size "
                {size}" ({width}).
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
              <AlertDialogClose render={<Button />}>Archive project</AlertDialogClose>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      ))}
    </div>
  );
}
```

## Props

| Prop                               | Type                                                          | Default |
| ---------------------------------- | ------------------------------------------------------------- | ------- |
| `AlertDialog.open` / `defaultOpen` | `boolean`                                                     | —       |
| `AlertDialog.onOpenChange`         | `(open, details) => void`                                     | —       |
| `AlertDialogContent.size`          | `"sm" \| "default" \| "lg" \| "xl"` (416 / 512 / 704 / 896px) | `"sm"`  |
| `AlertDialogContent.portal`        | `AlertDialog.Portal` props                                    | —       |
| `AlertDialogClose.render`          | element, e.g. `<Button variant="secondary" />`                | —       |

`AlertDialog` is Base UI `AlertDialog.Root`; its props are forwarded. `AlertDialogContent` renders Portal → Backdrop → Viewport → Popup with `role="alertdialog"`.

## Brand rules

- **Do** phrase the title as the question, and name the action in the button: "Remove integration", never "OK" or "Yes".
- **Do** say concretely what is lost and what is kept.
- **Do** use `destructive` only when something is really destroyed; red is a status colour, never emphasis.
- **Don't** add icons, illustrations or a coloured header for urgency. The interruption is the urgency.
- **Don't** stack an alert dialog on a toast; if it needs confirming, it isn't a toast.

## Accessibility

- `role="alertdialog"`, labelled by `AlertDialogTitle` and described by `AlertDialogDescription`.
- Focus moves to the first button (the safe choice — put cancel first in the markup) and is trapped.
- Outside presses do not dismiss it, so a stray tap cannot answer the question.

### Keyboard

| Key             | What it does                                                         |
| --------------- | -------------------------------------------------------------------- |
| Enter / Space   | Opens the dialog from its trigger, or presses the focused button     |
| Tab / Shift+Tab | Moves between the two choices; focus stays inside the dialog         |
| Escape          | Closes the dialog without an answer and returns focus to the trigger |

---

- Import: `import { AlertDialog, AlertDialogTrigger, AlertDialogContent, AlertDialogHeader, AlertDialogTitle, AlertDialogDescription, AlertDialogFooter, AlertDialogClose } from "@zonsh/ui"`
- Source: `packages/ui/src/components/alert-dialog.tsx`
- Primitive: `@base-ui/react/alert-dialog` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/alert-dialog.md`)
