# Button Group

```tsx
import { Button, ButtonGroup } from "@zonsh/ui";
import { ArchiveIcon, CopyIcon, PencilIcon } from "lucide-react";

export function Basic() {
  return (
    <ButtonGroup aria-label="Project actions">
      <Button variant="secondary">
        <PencilIcon />
        Edit
      </Button>
      <Button variant="secondary">
        <CopyIcon />
        Duplicate
      </Button>
      <Button variant="secondary">
        <ArchiveIcon />
        Archive
      </Button>
    </ButtonGroup>
  );
}
```

Joins controls edge to edge: inner corners collapse to 0, outer corners keep their radius (12px buttons, 10px fields), and neighbours share one edge. The control in use rises above the rest, so its focus outline is never covered.

## Usage

```tsx
import { Button, ButtonGroup } from "@zonsh/ui";

<ButtonGroup aria-label="Project actions">
  <Button variant="secondary">Edit</Button>
  <Button variant="secondary">Duplicate</Button>
  <Button variant="secondary">Archive</Button>
</ButtonGroup>;
```

The props you'll reach for: `aria-label`, `orientation`, and `className` for width (`max-w-full`).

## When to use

- A split button, a few actions on one object (Edit, Duplicate, Archive), or a pager.
- A field with the control it needs: a country code `Select` and a phone `Input`, an email `Input` and Subscribe.
- Choosing one of 2–5 options is a `ToggleGroup`; a button group holds actions, not a selection.
- An addon inside one field (an icon, `https://`) is an `InputGroup`.

## Examples

### Split button

The menu half is a square segment (`w-(--control-h) px-0`) whose chevron turns while open; the halves share one 1px seam. `ButtonGroupSeparator` is no longer needed and renders nothing visible. To fit a narrow column, give the group `max-w-full` and the long button `min-w-0`; its label then ends in "…".

```tsx
import { Button, ButtonGroup, Menu, MenuContent, MenuItem, MenuTrigger } from "@zonsh/ui";
import { ChevronDownIcon } from "lucide-react";

/** The menu half of a split button: a square segment whose chevron turns while the menu is open. */
const splitTrigger =
  "w-(--control-h) px-0 [&_svg]:transition-transform [&_svg]:duration-(--duration) [&_svg]:ease-(--ease) data-popup-open:[&_svg]:rotate-180";

export function SplitButton() {
  return (
    <div className="flex flex-wrap items-center gap-4">
      <ButtonGroup aria-label="Publish the article">
        <Button>Publish</Button>
        <Menu>
          <MenuTrigger render={<Button aria-label="More ways to publish" className={splitTrigger} />}>
            <ChevronDownIcon />
          </MenuTrigger>
          <MenuContent align="end">
            <MenuItem>Schedule for later</MenuItem>
            <MenuItem>Publish to members only</MenuItem>
          </MenuContent>
        </Menu>
      </ButtonGroup>
      <ButtonGroup aria-label="Export the notes">
        <Button variant="secondary">Export as PDF</Button>
        <Menu>
          <MenuTrigger
            render={<Button variant="secondary" aria-label="More export formats" className={splitTrigger} />}
          >
            <ChevronDownIcon />
          </MenuTrigger>
          <MenuContent align="end">
            <MenuItem>Export as Markdown</MenuItem>
            <MenuItem>Copy a share link</MenuItem>
          </MenuContent>
        </Menu>
      </ButtonGroup>
    </div>
  );
}
```

### With fields

Give the field `flex-1` to fill the row.

```tsx
import { Button, ButtonGroup, Field, FieldLabel, Input, Label, Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@zonsh/ui";
import * as React from "react";

const codes = [
  { value: "+49", label: "+49" },
  { value: "+43", label: "+43" },
  { value: "+41", label: "+41" },
];

export function WithFields() {
  // A Field gives its one id to every control inside it, so the joined pair is labelled by
  // hand: "Phone" names the number, and the country code names itself.
  const phone = React.useId();
  return (
    <div className="flex w-full max-w-md flex-col gap-6">
      <div className="flex flex-col gap-2">
        <Label htmlFor={phone}>Phone</Label>
        <ButtonGroup aria-label="Phone number" className="w-full">
          <Select items={codes} defaultValue="+49">
            <SelectTrigger aria-label="Country code" className="w-24 min-w-0 font-mono tabular-nums">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {codes.map((code) => (
                <SelectItem key={code.value} value={code.value} className="font-mono">
                  {code.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Input id={phone} type="tel" placeholder="221 1234567" className="flex-1" />
        </ButtonGroup>
      </div>
      <Field>
        <FieldLabel>Project notes by email</FieldLabel>
        <ButtonGroup aria-label="Subscribe to project notes" className="w-full">
          <Input type="email" placeholder="you@example.com" className="flex-1" />
          <Button variant="secondary">Subscribe</Button>
        </ButtonGroup>
      </Field>
    </div>
  );
}
```

### Pager

```tsx
import { Button, ButtonGroup } from "@zonsh/ui";
import { ChevronLeftIcon, ChevronRightIcon } from "lucide-react";

export function Pager() {
  return (
    <ButtonGroup aria-label="Articles">
      <Button variant="secondary" size="sm">
        <ChevronLeftIcon className="rtl:-scale-x-100" />
        Previous
      </Button>
      <Button variant="secondary" size="sm">
        Next
        <ChevronRightIcon className="rtl:-scale-x-100" />
      </Button>
    </ButtonGroup>
  );
}
```

### Vertical

```tsx
import { Button, ButtonGroup } from "@zonsh/ui";
import { MinusIcon, PlusIcon } from "lucide-react";

export function Vertical() {
  return (
    <ButtonGroup orientation="vertical" aria-label="Zoom">
      <Button variant="secondary" aria-label="Zoom in" className="w-(--control-h) px-0">
        <PlusIcon />
      </Button>
      <Button variant="secondary" aria-label="Zoom out" className="w-(--control-h) px-0">
        <MinusIcon />
      </Button>
    </ButtonGroup>
  );
}
```

## Props

| Component              | Prop          | Type                         | Default        |
| ---------------------- | ------------- | ---------------------------- | -------------- |
| `ButtonGroup`          | `orientation` | `"horizontal" \| "vertical"` | `"horizontal"` |
| `ButtonGroupSeparator` | `orientation` | `"vertical" \| "horizontal"` | `"vertical"`   |

Both render a `<div>` and take its props. Data attributes: `data-orientation` on both.

## Brand rules

- **Do** join controls of the same height; a 30px button beside a 38px input won't line up.
- **Do** keep one primary per view; both halves of a split button share a variant.
- **Do** make a split button's menu half a square chevron segment labelled with what it holds ("More ways to publish").
- **Don't** join unrelated actions to save space; they stay separate buttons with a gap.
- **Don't** add your own radius or border to collapse the corners; the group does it.

## Accessibility

- The group is a `role="group"`; give it an `aria-label` naming what the controls act on.
- Each control keeps its own label and focus; Tab moves through them in order.
- `ButtonGroupSeparator` renders a hidden `role="separator"`, kept for existing markup.

---

- Import: `import { ButtonGroup, ButtonGroupSeparator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/button-group.tsx`
