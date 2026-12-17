# Alert

```tsx
import { Alert, AlertDescription, AlertTitle } from "@zonsh/ui";
import { CalendarClockIcon } from "lucide-react";

export function Basic() {
  return (
    <Alert className="max-w-xl">
      <CalendarClockIcon />
      <AlertTitle>Sync pauses on Sunday from 02:00 to 04:00</AlertTitle>
      <AlertDescription>
        We are moving the database to a new server. Changes made in that window are queued and sent once the
        sync is back.
      </AlertDescription>
    </Alert>
  );
}
```

An inline message about a part of the page — a notice above a form, a failed export. It is a square **region** in `surface-container`, not an object: an icon column, a medium title, a muted description and an optional action.

## Usage

```tsx
import { Alert, AlertDescription, AlertTitle } from "@zonsh/ui";
import { CalendarClockIcon } from "lucide-react";

<Alert>
  <CalendarClockIcon />
  <AlertTitle>Sync pauses on Sunday from 02:00 to 04:00</AlertTitle>
  <AlertDescription>Changes made in that window are queued and sent afterwards.</AlertDescription>
</Alert>;
```

The props you'll reach for: `tone`, `role`, and a lucide icon as the first child (sized and placed for you).

## When to use

- `default` — a notice with no status.
- `success` — something finished or is set up.
- `warning` — something will need attention: an expiring key, a nearly reached limit.
- `info` — neutral news: a maintenance window.
- `destructive` — something failed or is blocked and needs the reader.
- A short confirmation of what the user just did is a `toast()`; a decision before going on is an `AlertDialog`; a field's validation is a `FieldError`.

## Examples

### With action

`AlertAction` takes one small `secondary` or `ghost` button — never a primary competing with the page's own.

```tsx
import { Alert, AlertAction, AlertDescription, AlertTitle, Button } from "@zonsh/ui";
import { GitBranchIcon } from "lucide-react";

export function WithAction() {
  return (
    <Alert className="max-w-xl">
      <GitBranchIcon />
      <AlertTitle>A newer version of this template is available</AlertTitle>
      <AlertDescription>
        It adds a table of contents and fixes the page numbers in the footer.
      </AlertDescription>
      <AlertAction>
        <Button size="sm" variant="secondary">
          Review changes
        </Button>
      </AlertAction>
    </Alert>
  );
}
```

### Status

Tones colour only the icon and title. Without colour, each alert still says what kind it is, and a `destructive` one what to do next.

```tsx
import { Alert, AlertDescription, AlertTitle } from "@zonsh/ui";
import { CircleAlertIcon, CircleCheckIcon, InfoIcon, TriangleAlertIcon } from "lucide-react";

export function Status() {
  return (
    <div className="flex max-w-xl flex-col gap-3">
      <Alert tone="info">
        <InfoIcon />
        <AlertTitle>Drafts are visible to your team only</AlertTitle>
      </Alert>
      <Alert tone="success">
        <CircleCheckIcon />
        <AlertTitle>Deployment finished</AlertTitle>
        <AlertDescription>
          Version 2.4 is live. <a href="#changelog">Read the change log</a>.
        </AlertDescription>
      </Alert>
      <Alert tone="warning">
        <TriangleAlertIcon />
        <AlertTitle>The API key for your shop expires in 7 days</AlertTitle>
        <AlertDescription>Create a new key in the shop settings and paste it here.</AlertDescription>
      </Alert>
      <Alert tone="destructive">
        <CircleAlertIcon />
        <AlertTitle>The export failed</AlertTitle>
        <AlertDescription>
          Three rows have no date, and the spreadsheet needs one in every row. Fill them in and export again.
        </AlertDescription>
      </Alert>
    </div>
  );
}
```

### Description only

A one-line notice can drop the title.

```tsx
import { Alert, AlertDescription } from "@zonsh/ui";
import { InfoIcon } from "lucide-react";

export function DescriptionOnly() {
  return (
    <Alert className="max-w-xl">
      <InfoIcon />
      <AlertDescription>
        Imports run every night at 01:00. You can also start one by hand from the toolbar.
      </AlertDescription>
    </Alert>
  );
}
```

## Props

| Prop      | Type                                                             | Default                                    |
| --------- | ---------------------------------------------------------------- | ------------------------------------------ |
| `tone`    | `"default" \| "success" \| "warning" \| "info" \| "destructive"` | `"default"`                                |
| `role`    | `string`                                                         | `"status"`, or `"alert"` for `destructive` |

All parts forward `<div>` props. Data attributes: `data-slot="alert"`, `data-tone`.

| Part               | Renders | Notes                                                                    |
| ------------------ | ------- | ------------------------------------------------------------------------ |
| `AlertTitle`       | `div`   | Licht Sans 14px medium, foreground (the status colour in a status tone). |
| `AlertDescription` | `div`   | Muted 14px; links take the brand underline.                              |
| `AlertAction`      | `div`   | End column, vertically centred; small buttons only.                      |

## Brand rules

- **Do** keep the surface monochrome; a status tone colours only the icon and the title.
- **Do** write what happened and what to do next, in plain words.
- **Do** pair each status with its icon: `InfoIcon`, `CircleCheckIcon`, `TriangleAlertIcon`, `CircleAlertIcon`.
- **Don't** add a tinted or coloured fill, or pick a tone for its colour — `warning` is not "important".
- **Don't** round it or give it a shadow; it is part of the page, a square region.
- **Don't** stack several alerts where one would do, or use one as decoration.

## Accessibility

- `destructive` is `role="alert"`; every other tone is `role="status"`. Live regions announce content added after load; an alert present from the start is read in order. Pass `role` to override, e.g. `role="note"` for static guidance.
- Meaning is in the text, never only the red ink: "The export failed", not just a red icon.
- The icon is decorative; lucide icons render `aria-hidden` by default.

---

- Import: `import { Alert, AlertTitle, AlertDescription, AlertAction } from "@zonsh/ui"`
- Source: `packages/ui/src/components/alert.tsx`
