# Radio Group

```tsx
import { Field, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Radio, RadioGroup } from "@zonsh/ui";

export function Basic() {
  return (
    <Field name="shipping">
      <Fieldset render={<RadioGroup defaultValue="standard" />}>
        <FieldsetLegend>Shipping method</FieldsetLegend>
        <FieldItem>
          <FieldLabel>
            <Radio value="standard" />
            Standard, 3–5 working days
          </FieldLabel>
        </FieldItem>
        <FieldItem>
          <FieldLabel>
            <Radio value="express" />
            Express, next working day
          </FieldLabel>
        </FieldItem>
        <FieldItem>
          <FieldLabel>
            <Radio value="pickup" />
            Pick up in store
          </FieldLabel>
        </FieldItem>
      </Fieldset>
    </Field>
  );
}
```

An 18px round control, recessed until chosen, then `--primary` with a small dot.

## Usage

```tsx
import { Field, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Radio, RadioGroup } from "@zonsh/ui";

<Field name="shipping">
  <Fieldset render={<RadioGroup defaultValue="standard" />}>
    <FieldsetLegend>Shipping method</FieldsetLegend>
    <FieldItem>
      <FieldLabel>
        <Radio value="standard" />
        Standard, 3–5 working days
      </FieldLabel>
    </FieldItem>
    <FieldItem>
      <FieldLabel>
        <Radio value="express" />
        Express, next working day
      </FieldLabel>
    </FieldItem>
  </Fieldset>
</Field>;
```

The props you'll reach for: `defaultValue` (or `value` / `onValueChange`) on the group, `value` on each `Radio`, and `name` on the `Field`.

## When to use

- One of 2–7 options that each need a sentence or description.
- 2–5 short options chosen side by side, often and fast (an answer to a check, a view, a period): `variant="capsule"`.
- 2–5 short labels that switch a toolbar or a view's setting: `ToggleGroup`.
- Long lists: `Select`, or `Combobox` when typing helps.

## Examples

### With descriptions

`FieldItem` takes a description per option; indent it `pl-7` to align with the label.

```tsx
import { Field, FieldDescription, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Radio, RadioGroup } from "@zonsh/ui";

const options = [
  {
    value: "private",
    label: "Private",
    description: "Only you can see the project and its preview links.",
  },
  {
    value: "team",
    label: "Team",
    description: "Everyone in the workspace can open it; only editors can change it.",
  },
  {
    value: "public",
    label: "Public",
    description: "Anyone with the link can view the deployed site and its source.",
  },
];

export function WithDescriptions() {
  return (
    <Field name="visibility" className="max-w-md">
      <Fieldset render={<RadioGroup defaultValue="team" />}>
        <FieldsetLegend>Who can see this project?</FieldsetLegend>
        {options.map((option) => (
          <FieldItem key={option.value} className="gap-1">
            <FieldLabel>
              <Radio value={option.value} />
              {option.label}
            </FieldLabel>
            <FieldDescription className="pl-7">{option.description}</FieldDescription>
          </FieldItem>
        ))}
      </Fieldset>
    </Field>
  );
}
```

### States

`<FieldItem disabled>` disables one option; say why in its label.

```tsx
import { Field, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Radio, RadioGroup } from "@zonsh/ui";

function Disabled() {
  return (
    <Field name="hosting">
      <Fieldset render={<RadioGroup defaultValue="eu" />}>
        <FieldsetLegend>Hosting region</FieldsetLegend>
        <FieldItem>
          <FieldLabel>
            <Radio value="eu" />
            European Union
          </FieldLabel>
        </FieldItem>
        <FieldItem disabled>
          <FieldLabel>
            <Radio value="us" />
            United States (not available for this project)
          </FieldLabel>
        </FieldItem>
      </Fieldset>
    </Field>
  );
}

function Invalid() {
  return (
    <Field name="timeline" invalid>
      <Fieldset render={<RadioGroup />}>
        <FieldsetLegend>When do you need it?</FieldsetLegend>
        <FieldItem>
          <FieldLabel>
            <Radio value="soon" />
            As soon as possible
          </FieldLabel>
        </FieldItem>
        <FieldItem>
          <FieldLabel>
            <Radio value="quarter" />
            Within three months
          </FieldLabel>
        </FieldItem>
        <FieldItem>
          <FieldLabel>
            <Radio value="later" />
            Later this year
          </FieldLabel>
        </FieldItem>
      </Fieldset>
      <FieldError match>Pick the closest option. A rough idea is fine.</FieldError>
    </Field>
  );
}

/** The invalid and disabled states, one under the other. */
export function States() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-8">
      <Invalid />
      <Disabled />
    </div>
  );
}
```

### Capsule

`variant="capsule"` sets the options side by side in a capsule on the field's track, the chosen one on a raised pill. The pill glides to the next choice; pressed, it swells, and dragged it follows the finger as a lens and chooses the option it is let go over, as a capsule `BottomNav`. It is still a radio group: one Tab stop, arrow keys, a form value and `required`. Nothing is chosen until someone picks, so a checklist starts unanswered. Each `Radio` holds an icon, a word or both; an icon alone needs an `aria-label`. Name the group with `aria-labelledby` or `aria-label`.

```tsx
import { CheckIcon, MinusIcon, XIcon } from "lucide-react";
import { Radio, RadioGroup } from "@zonsh/ui";

const checks = [
  { id: "extinguisher", label: "Fire extinguisher in place" },
  { id: "exit", label: "Emergency exit clear" },
  { id: "first-aid", label: "First-aid kit stocked" },
];

export function Capsule() {
  return (
    <div className="w-full max-w-md divide-y divide-border/(--hairline-opacity)">
      {checks.map((check) => (
        <div key={check.id} className="flex items-center justify-between gap-4 py-3">
          <span id={`check-${check.id}`} className="min-w-0 font-body text-sm">
            {check.label}
          </span>
          {/* Nothing chosen until someone answers. */}
          <RadioGroup variant="capsule" name={check.id} aria-labelledby={`check-${check.id}`}>
            <Radio value="ok" aria-label="OK">
              <CheckIcon />
            </Radio>
            <Radio value="defect" aria-label="Defect">
              <XIcon />
            </Radio>
            <Radio value="na" aria-label="Not applicable">
              <MinusIcon />
            </Radio>
          </RadioGroup>
        </div>
      ))}
    </div>
  );
}
```

`size` sets its height, 30, 38 or 46px. The options share its width equally, each as wide as the widest.

```tsx
import { Radio, RadioGroup } from "@zonsh/ui";

export function CapsuleSizes() {
  return (
    <div className="flex flex-col items-start gap-4">
      {(["sm", "default", "lg"] as const).map((size) => (
        <RadioGroup
          key={size}
          variant="capsule"
          size={size}
          defaultValue="week"
          aria-label={`Period, ${size}`}
        >
          <Radio value="day">Day</Radio>
          <Radio value="week">Week</Radio>
          <Radio value="month">Month</Radio>
        </RadioGroup>
      ))}
    </div>
  );
}
```

## Props

`RadioGroup`: `value`, `defaultValue`, `onValueChange`, `name`, `required`, `disabled`, `readOnly`, `variant` (`"default"` or `"capsule"`) and, in a capsule, `size` (`"sm"`, `"default"`, `"lg"`). `Radio`: `value` (required), `disabled`, `readOnly`. The group stacks its options with a 12px gap; a capsule lines them up in a row. A capsule's `RadioGroup` carries `data-variant="capsule"`, `data-size` and `data-dragging` while its pill is held; its `Radio`s `data-variant="capsule"`, and `data-under` for the one under the lens. Other Base UI props are forwarded. Data attributes: `data-checked`, `data-unchecked`, `data-disabled`, `data-invalid`.

## Brand rules

- **Do** start with a sensible `defaultValue`, or make the choice `required`.
- **Do** write parallel options that are easy to scan.
- **Don't** lay radios out in a row when the labels wrap. Use a column.
- **Don't** use radios for actions. Choosing one never submits anything.
- **Do** keep a capsule's options short and alike: an icon, or a word or two each, no more than five.
- **Don't** use a capsule to move between pages: that is `BottomNav` or `Tabs`.

## Accessibility

- The legend names the group (`Fieldset` + `FieldsetLegend`); each option keeps a visible label.
- A capsule is a radio group like any other: the chosen option is read as checked, never as the current page. Its segments are at least 44px to touch on a touch screen, and dragging is never the only way: a tap or the arrow keys choose too.
- The wrapping `FieldLabel` is the touch target: the whole line chooses the option, not just the 18px radio.
- Errors show a destructive border and ring on each radio, plus a `FieldError` message.

### Keyboard

| Key   | What it does                                                                                          |
| ----- | ----------------------------------------------------------------------------------------------------- |
| Tab   | Moves into the group, onto the chosen option (or the first), and out again: the group is one Tab stop |
| ↓ / → | Moves to the next option and chooses it, looping at the end (← and → swapped right to left)           |
| ↑ / ← | Moves to the previous option and chooses it, looping at the start                                     |
| Space | Chooses the focused option, when none is chosen yet                                                   |

---

- Import: `import { RadioGroup, Radio } from "@zonsh/ui"`
- Source: `packages/ui/src/components/radio-group.tsx`
- Primitive: `@base-ui/react/radio-group` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/radio-group.md`)
