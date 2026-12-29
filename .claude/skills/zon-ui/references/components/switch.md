# Switch

```tsx
import { Field, FieldLabel, Switch } from "@zonsh/ui";

export function Basic() {
  return (
    <Field>
      <FieldLabel>
        <Switch defaultChecked />
        Email me when a deployment finishes
      </FieldLabel>
    </Field>
  );
}
```

A recessed 38 × 22px track, a raised 18px thumb; on, the track takes `--primary`. A press stretches the thumb to 25px.

## Usage

```tsx
import { Field, FieldLabel, Switch } from "@zonsh/ui";

<Field>
  <FieldLabel>
    <Switch defaultChecked />
    Email me when a deployment finishes
  </FieldLabel>
</Field>;
```

- `checked` / `onCheckedChange` — control it.
- `disabled` — blocks changes.
- `nativeButton` — with `render={<button type="button" />}`, for a label beside it.

## When to use

- Settings that apply at once. In a form with a submit button, use a `Checkbox`.

## Examples

### Settings list

With the label beside the switch, render it as a native button so the label still works.

```tsx
import { Field, FieldDescription, FieldLabel, Switch } from "@zonsh/ui";

const settings = [
  {
    label: "Deployment emails",
    description: "One message when a release goes live, with a link to the change log.",
    on: true,
  },
  {
    label: "Failed build alerts",
    description: "Tell me straight away when a build stops halfway.",
    on: true,
  },
  {
    label: "Weekly summary",
    description: "Builds, errors and time spent, every Monday morning.",
    on: false,
  },
];

export function SettingsList() {
  return (
    <div className="w-full max-w-lg">
      {settings.map((setting) => (
        <Field
          key={setting.label}
          className="flex-row items-center justify-between gap-6 border-t border-border/60 py-4 last:border-b"
        >
          <div className="flex flex-col gap-1">
            <FieldLabel>{setting.label}</FieldLabel>
            <FieldDescription>{setting.description}</FieldDescription>
          </div>
          <Switch defaultChecked={setting.on} nativeButton render={<button type="button" />} />
        </Field>
      ))}
    </div>
  );
}
```

### States

```tsx
import { Field, FieldLabel, Switch } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex flex-col gap-3">
      <Field>
        <FieldLabel>
          <Switch />
          Off
        </FieldLabel>
      </Field>
      <Field>
        <FieldLabel>
          <Switch defaultChecked />
          On
        </FieldLabel>
      </Field>
      <Field disabled>
        <FieldLabel>
          <Switch />
          Disabled
        </FieldLabel>
      </Field>
      <Field disabled>
        <FieldLabel>
          <Switch defaultChecked />
          Disabled and on
        </FieldLabel>
      </Field>
    </div>
  );
}
```

## Props

| Prop              | Type                                      | Default |
| ----------------- | ----------------------------------------- | ------- |
| `checked`         | `boolean`                                 | —       |
| `defaultChecked`  | `boolean`                                 | `false` |
| `onCheckedChange` | `(checked: boolean, details) => void`     | —       |
| `disabled`        | `boolean`                                 | `false` |
| `readOnly`        | `boolean`                                 | `false` |
| `nativeButton`    | `boolean`: set with `render={<button />}` | `false` |

Other Base UI props are forwarded. Data attributes: `data-checked`, `data-unchecked`, `data-disabled`, `data-invalid`.

## Brand rules

- **Do** label the setting ("Failed job alerts"), not the state.
- **Don't** flatten it: the track stays recessed, the thumb raised.
- **Don't** put "On"/"Off" or colour in the track.
- **Don't** use it for a value saved on submit.

## Accessibility

- `role="switch"` with `aria-checked`; a flush 2px `--control-focus` outline on focus.
- Still under reduced motion.

### Keyboard

| Key           | What it does                |
| ------------- | --------------------------- |
| Space / Enter | Turns the setting on or off |

---

- Import: `import { Switch } from "@zonsh/ui"`
- Source: `packages/ui/src/components/switch.tsx`
- Primitive: `@base-ui/react/switch` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/switch.md`)
