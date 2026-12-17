# Toast

```tsx
import { Button, Toaster, toast } from "@zonsh/ui";

export function Types() {
  return (
    <div className="flex flex-wrap gap-3">
      <Toaster />
      <Button
        variant="secondary"
        onClick={() => toast("Draft created", { description: "Find it under Projects → Drafts." })}
      >
        Default
      </Button>
      <Button variant="secondary" onClick={() => toast.success("Your changes are saved.")}>
        Success
      </Button>
      <Button
        variant="secondary"
        onClick={() =>
          toast.warning("Album saved, but 2 photos were skipped.", {
            description: "They are larger than 50 MB.",
          })
        }
      >
        Warning
      </Button>
      <Button variant="secondary" onClick={() => toast.info("A new version is available.")}>
        Info
      </Button>
      <Button
        variant="secondary"
        onClick={() =>
          toast.error("We couldn't send your message.", {
            description: "Check your connection and try again.",
          })
        }
      >
        Error
      </Button>
      <Button
        variant="secondary"
        onClick={() => {
          const id = toast.loading("Syncing your library…");
          setTimeout(() => toast.update(id, { type: "success", title: "Your library is up to date." }), 1800);
        }}
      >
        Loading
      </Button>
    </div>
  );
}
```

A brief message about something that just happened. Toasts stack bottom-right (full width on mobile), expand on hover or focus, and swipe away. Every type sits on its own ground at 12px: a step above the page, near black in dark and near white in light, with the menu's drop shadow and no inset highlight. A status toast (`success`, `warning`, `info`, `error`) carries its colour, `--success`, `--warning`, `--info` or `--destructive`, as light: the icon, a 1px edge tinted toward it and a soft glow that fills the start side, top to bottom, and fades out before the text (its strength is `--status-glow`, 11% light and 18% dark). A default or loading toast gets the same light in the foreground ink at half the strength: lit, but saying nothing. `loading` has a spinner and stays until updated.

## Usage

Mount one `Toaster` near the root; call `toast` from anywhere, even outside React.

```tsx
import { Toaster, toast } from "@zonsh/ui";

<Toaster />;

toast.success("Your changes are saved.");
toast.error("We couldn't send your message.", { description: "Check your connection and try again." });
toast("Photo deleted", { action: { label: "Undo", onClick: restore } });
```

- `description` — a second line: what to do next.
- `action` — one button, usually "Undo".
- `timeout` — ms open; `0` keeps it.

## When to use

- Confirming an action (saved, sent, removed with "Undo") or background work finishing or failing.
- Not for a decision (`AlertDialog`) or anything that must stay visible.

## Examples

### With action

```tsx
import { Button, Toaster, toast } from "@zonsh/ui";

export function WithAction() {
  return (
    <>
      <Toaster />
      <Button
        variant="secondary"
        onClick={() =>
          toast("Calendar disconnected", {
            description: "New events no longer appear in your planner.",
            action: { label: "Undo", onClick: () => toast.success("Calendar connected again.") },
          })
        }
      >
        Disconnect calendar
      </Button>
    </>
  );
}
```

### Promise toast

One toast from loading to success or error.

```tsx
import { Button, Toaster, toast } from "@zonsh/ui";

function sendMessage() {
  return new Promise<string>((resolve, reject) =>
    setTimeout(() => (Math.random() > 0.3 ? resolve("Your message") : reject(new Error("timeout"))), 1500),
  );
}

export function PromiseToast() {
  return (
    <>
      <Toaster />
      <Button
        variant="secondary"
        onClick={() =>
          toast
            .promise(sendMessage(), {
              loading: { title: "Sending your message…" },
              success: (name) => ({
                title: `${name} is sent.`,
                description: "You'll find the reply in your inbox.",
              }),
              error: {
                title: "We couldn't send your message.",
                description: "Nothing was lost. Try again in a moment.",
              },
            })
            .catch(() => {})
        }
      >
        Send message
      </Button>
    </>
  );
}
```

### Hook

`useToast()`: the API bound to the nearest `Toaster` (your tree as its children), plus the live `toasts`; outside one, the global `toast`.

```tsx
import { Button, Toaster, useToast } from "@zonsh/ui";

function SaveButton() {
  const notify = useToast();
  return (
    <Button variant="secondary" onClick={() => notify.success("Your changes are saved.")}>
      Save ({notify.toasts.length} open)
    </Button>
  );
}

export function Hook() {
  return (
    <Toaster>
      <SaveButton />
    </Toaster>
  );
}
```

## Props

**`toast(title, options?)`** returns the id. Also `toast.success`, `.warning`, `.info`, `.error` (high priority), `.loading` (stays until updated), `.promise(promise, { loading, success, error })`, `.update(id, options)`, `.dismiss(id?)`.

| Option                 | Type                                                                    | Default     |
| ---------------------- | ----------------------------------------------------------------------- | ----------- |
| `type`                 | `"default" \| "success" \| "warning" \| "info" \| "error" \| "loading"` | `"default"` |
| `description`          | `ReactNode`                                                             | —           |
| `action`               | `{ label: ReactNode; onClick: () => void }`                             | —           |
| `timeout`              | `number` (ms), `0` keeps it open                                        | `5000`      |
| `priority`             | `"low" \| "high"`                                                       | `"low"`     |
| `id`                   | `string` — reuse to update in place                                     | generated   |
| `onClose` / `onRemove` | callbacks                                                               | —           |
| `actionProps`, `data`  | forwarded to Base UI                                                    | —           |

**`Toaster`**

| Prop           | Type                                                          | Default                                   |
| -------------- | ------------------------------------------------------------- | ----------------------------------------- |
| `limit`        | `number` — older toasts beyond it fade out                    | `3`                                       |
| `timeout`      | `number` (ms)                                                 | `5000`                                    |
| `toastManager` | `Toast.createToastManager()`                                  | the library-wide manager behind `toast()` |
| `labels`       | `{ close?, region? }` — each close button, the stack's region | `"Dismiss"`, `"Notifications"`            |
| `className`    | classes for the fixed viewport                                | —                                         |
| `children`     | your app, to use `useToast()`                                 | —                                         |

Only the first `Toaster` per manager renders, so toasts never double. Right to left the stack mirrors to bottom-left. Motion is in `styles/parts/overlays.css` (`--toast-index`, `--toast-offset-y`, `--toast-swipe-movement-*`); `data-type` on each toast. Put the `Toaster` inside the `LocaleProvider` (`messages.toast`).

## Brand rules

- **Do** write the outcome as a sentence: "Your changes are saved."; in an error, what to do next.
- **Do** use each type only for its status, never for emphasis.
- **Don't** colour the surface or the text, or give a default toast a status colour: colour is the status, nothing else.
- **Don't** toast every click, stack more than three, or put the only path to something in a toast.

## Accessibility

- The viewport is a landmark; F6 moves into the stack, Tab between toasts and buttons.
- Title and description are announced politely (`error` with high priority).
- Hover or focus pauses the timers; each toast has a labelled close button. Reduced motion: the stack moves instantly.

---

- Import: `import { Toaster, toast, useToast } from "@zonsh/ui"`
- Source: `packages/ui/src/components/toast.tsx`
- Primitive: `@base-ui/react/toast` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/toast.md`)
