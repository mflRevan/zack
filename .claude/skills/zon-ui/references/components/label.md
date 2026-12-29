# Label

```tsx
import { Label, Switch } from "@zonsh/ui";

export function Basic() {
  return (
    <Label>
      <Switch defaultChecked />
      Show archived projects
    </Label>
  );
}
```

A plain `<label>` in Licht Sans 14px medium. A wrapped switch or checkbox sits 10px beside the text, and the whole label is the click target. It dims to 55% when its control is disabled — nested, a `peer` just before it, or a `group` ancestor with `data-disabled`.

**Inside forms, use `FieldLabel`:** `Field` wires label, description, error and validation state; `Label` does none of that.

## Usage

```tsx
import { Label, Switch } from "@zonsh/ui";

<Label>
  <Switch defaultChecked />
  Show archived projects
</Label>;
```

Wrap the control, or point at it with `htmlFor`.

## When to use

- A control outside a form: a toolbar switch, a table-header checkbox, a side-panel filter.
- A native or third-party input that cannot sit in `Field` (`htmlFor`).
- Anything submitted, validated or described: `Field` + `FieldLabel`.

## Examples

### Disabled

```tsx
import { Checkbox, Label } from "@zonsh/ui";

export function Disabled() {
  return (
    <div className="flex flex-col gap-4">
      <Label>
        <Checkbox defaultChecked />
        Include draft articles
      </Label>
      <Label>
        <Checkbox disabled />
        Include deleted articles
      </Label>
    </div>
  );
}
```

### Peer control

With `htmlFor`, give the control `peer` and place the label after it (`flex-col-reverse` puts it back on top).

```tsx
import { Input, Label } from "@zonsh/ui";

export function PeerControl() {
  return (
    <div className="flex max-w-xs flex-col-reverse gap-2">
      <Input id="workspace-name" defaultValue="Field notes" disabled className="peer" />
      <Label htmlFor="workspace-name">Workspace name</Label>
    </div>
  );
}
```

## Props

| Prop      | Type                                      | Default |
| --------- | ----------------------------------------- | ------- |
| `htmlFor` | `string` — the id of the control          | —       |
| `render`  | `ReactElement \| (props) => ReactElement` | —       |

All `<label>` props are forwarded. Data attribute: `data-slot="label"`.

## Brand rules

- **Do** use mixed case and say what the control does: "Show archived projects".
- **Do** use `FieldLabel` inside forms.
- **Don't** set labels in Licht Mono or uppercase (that is eyebrows).
- **Don't** hide the label and rely on a placeholder.

## Accessibility

- Every control needs a visible label: wrap the control, or point at it with `htmlFor`.
- `Switch` and `Checkbox` render a hidden native input, so a wrapping label toggles and names them.
- Dimming is visual only; the control itself carries `disabled` / `data-disabled` for assistive technology.

---

- Import: `import { Label } from "@zonsh/ui"`
- Source: `packages/ui/src/components/label.tsx`
