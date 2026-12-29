# Color Picker

```tsx
import { ColorPicker, Field, FieldDescription, FieldLabel } from "@zonsh/ui";

export function Basic() {
  return (
    <Field className="w-full max-w-60">
      <FieldLabel>Label colour</FieldLabel>
      <ColorPicker defaultValue="#3f7fd9" name="label-colour" />
      <FieldDescription>Shown on the “Needs review” label in the issue list.</FieldDescription>
    </Field>
  );
}
```

A recessed, `Select`-like trigger with a swatch and the value in mono. It opens the panel people know from design tools: a saturation × brightness area at the colour's hue, a hue slider, an optional opacity slider, the value as text and optional presets. The panel holds hue, saturation and brightness while you pick, so a grey keeps its hue: drag to a corner and back and your colour is still there. The value is written in `format` — hex, or `rgb()`, `hsl()`, `oklch()` for theme work. Everything around the colour stays grey.

## Usage

```tsx
import { ColorPicker, Field, FieldLabel } from "@zonsh/ui";

<Field>
  <FieldLabel>Label colour</FieldLabel>
  <ColorPicker defaultValue="#3f7fd9" name="label-colour" />
</Field>;
```

The props you'll reach for: `value` / `onValueChange`, `format`, `presets`.

## When to use

- People choosing their own colour: a label, a calendar, a highlight, a brand colour, a chart series.
- `presets` when most people want one of a few named colours.
- `ColorPickerPanel` where the picker is the task: a theme panel, an inspector.
- For a few fixed colours that mean something, use a `RadioGroup` or `ToggleGroup` with names, not a picker.

## Examples

### Presets

The current preset carries a tick and `aria-pressed`; each is named by its `label`. A preset that repeats an earlier colour (`#fff` after `rgb(255 255 255)`, or a translucent one without `alpha`) is left out.

```tsx
import { ColorPicker, Field, FieldDescription, FieldLabel } from "@zonsh/ui";
import * as React from "react";

const calendarColours = [
  { value: "#d64545", label: "Tomato" },
  { value: "#e08a2c", label: "Tangerine" },
  { value: "#c9a62a", label: "Mustard" },
  { value: "#3f9b57", label: "Basil" },
  { value: "#2f9aa0", label: "Peacock" },
  { value: "#3f7fd9", label: "Blueberry" },
  { value: "#7a5bd1", label: "Lavender" },
  { value: "#c2468f", label: "Orchid" },
  { value: "#6b6b6b", label: "Graphite" },
];

export function Presets() {
  const [colour, setColour] = React.useState("#3f9b57");
  const name = calendarColours.find((c) => c.value === colour)?.label;
  return (
    <Field className="w-full max-w-60">
      <FieldLabel>Calendar colour</FieldLabel>
      <ColorPicker value={colour} onValueChange={setColour} presets={calendarColours} />
      <FieldDescription>
        {name ? `${name} — ` : ""}Events in “Allotment” take this colour in the week view.
      </FieldDescription>
    </Field>
  );
}
```

### OKLCH and opacity

`format="oklch"` writes `oklch(0.85 0.16 95 / 60%)`; `alpha` adds an opacity slider. The text field accepts any of the four syntaxes and writes back in `format`. An `oklch()` colour outside sRGB loses chroma until it fits, keeping lightness and hue.

```tsx
import { ColorPicker, Field, FieldDescription, FieldLabel } from "@zonsh/ui";

export function OklchWithAlpha() {
  return (
    <Field className="w-full max-w-72">
      <FieldLabel>Highlight</FieldLabel>
      <ColorPicker format="oklch" alpha defaultValue="oklch(0.85 0.16 95 / 60%)" />
      <FieldDescription>Marks the passages readers saved, over the page’s own text.</FieldDescription>
    </Field>
  );
}
```

### Inline panel

`ColorPickerPanel` is the same panel without the popover.

```tsx
import { ColorPickerPanel, ColorSwatch } from "@zonsh/ui";
import * as React from "react";

export function Panel() {
  const [colour, setColour] = React.useState("oklch(0.62 0.17 152)");
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      <div className="flex items-center gap-3 border-b border-border/60 pb-3">
        <ColorSwatch color={colour} className="size-5" />
        <span className="text-sm font-medium">Chart series: Returning customers</span>
      </div>
      <ColorPickerPanel format="oklch" value={colour} onValueChange={setColour} />
    </div>
  );
}
```

### States

`invalid` (or a failed `required`) gives the trigger its red edge, with a `FieldError`; `disabled` keeps it shut, out of the tab order, and submits nothing.

```tsx
import { ColorPicker, Field, FieldDescription, FieldError, FieldLabel } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex w-full max-w-60 flex-col gap-4">
      <Field invalid>
        <FieldLabel>Team colour</FieldLabel>
        <ColorPicker required />
        <FieldError match>Pick a colour for the team’s avatar.</FieldError>
      </Field>
      <Field disabled>
        <FieldLabel>Brand colour</FieldLabel>
        <ColorPicker defaultValue="#2f9aa0" />
        <FieldDescription>Set by your organisation’s brand settings.</FieldDescription>
      </Field>
    </div>
  );
}
```

## Props

| Prop                                    | Type                                                         | Default           |
| --------------------------------------- | ------------------------------------------------------------ | ----------------- |
| `value`                                 | `string` — hex, `rgb()`, `hsl()` or `oklch()`                | — (uncontrolled)  |
| `defaultValue`                          | `string`                                                     | `""`              |
| `onValueChange`                         | `(value: string) => void` — on every step of a drag          | —                 |
| `format`                                | `"hex" \| "rgb" \| "hsl" \| "oklch"`                         | `"hex"`           |
| `alpha`                                 | `boolean` — an opacity slider                                | `false`           |
| `presets`                               | `(string \| { value: string; label: string })[]`             | —                 |
| `labels`                                | `Partial<ColorPickerMessages> & { input? }`                  | English           |
| `disabled`                              | `boolean`                                                    | `false`           |
| `size`                                  | `"sm" \| "default"` (ColorPicker)                            | `"default"`       |
| `name`                                  | `string` — submits the value in a hidden input (ColorPicker) | the `Field`'s     |
| `required`                              | `boolean` — a colour must be picked (ColorPicker)            | `false`           |
| `placeholder`                           | `string` — shown while empty (ColorPicker)                   | `"Pick a colour"` |
| `open` / `defaultOpen` / `onOpenChange` | controlled or initial open state (ColorPicker)               | —                 |
| `popover`                               | `PopoverContent` props: `side`, `align`, `className` …       | `align: "start"`  |

On `ColorPicker`, `className`, `id` and `aria-*` go to the trigger, a Field control. `Form` and `Field` validation get the value. `required` makes an empty picker `valueMissing` like a native input (the form won't submit, `FieldError match="valueMissing"` shows, focus goes to the trigger); with `validationMode="onBlur"` it validates when focus leaves both trigger and popover. Disabled, it submits nothing and isn't validated; a form reset restores `defaultValue`. The panel rereads the value only when it changes from outside. `ColorPickerPanel` forwards `<div>` props. Parts carry `data-slot`: `color-picker-trigger`, `color-picker-value`, `color-picker-content` (the popover), `color-picker-panel`, `color-picker-area`, `color-picker-area-thumb`, `color-picker-hue`, `color-picker-alpha`, `color-picker-input`, `color-picker-presets`, `color-picker-preset` (with `data-current` on the current one), `color-swatch` and, inside it, `color-swatch-fill` (the colour over the checkerboard). `ColorSwatch` takes a CSS `color` and `<span>` props: a 16px square with 5px corners over a checkerboard, `aria-hidden`.

A `LocaleProvider` sets the same words for every picker (`messages.colorPicker`: `area`, `areaRole`, `areaValue`, `hue`, `alpha`, `value` by format, `presets`, `placeholder`).

## Brand rules

- **Do** label the picker with what the colour is for: "Label colour", not "Colour".
- **Do** give presets names people would say: "Basil", "Graphite".
- **Do** keep the chrome monochrome; the colour belongs in the swatch, area, sliders and presets.
- **Don't** use a picker to choose a status or a category; those colours are fixed tokens with a meaning.
- **Don't** put an "Apply" button in the popover; the colour changes as it is picked.

## Accessibility

- The area's thumb is one `role="slider"` named "Saturation and brightness" (`aria-roledescription="2D slider"`), its value text "Saturation 80%, brightness 96%". A press in the area moves, focuses and drags it.
- The hue and opacity sliders are `Slider`s, named "Hue" and "Opacity"; the text field is named by its format ("Hex value"). Rename them with `labels`.
- A value that cannot be read marks the text field `aria-invalid` and keeps the last good colour.
- In forced colours, the area, tracks, presets and swatch keep their colours.
- The trigger is a button, which can't carry `aria-required`: with `required`, say so in the label or description. The form's hidden input is hidden from assistive tech.
- Presets are named buttons with `aria-pressed`. The trigger's swatch is decorative; its name is the label and the value ("Label colour #3f7fd9").

### Keyboard

| Key                 | What it does                                                                         |
| ------------------- | ------------------------------------------------------------------------------------ |
| Enter / Space       | Opens the popover, on the trigger                                                    |
| Tab                 | Moves through the area, the hue and opacity sliders, the text field and the presets  |
| ← / →               | Steps saturation by 1% on the area, the hue by 1° and opacity by 1% on their sliders |
| ↑ / ↓               | Steps brightness by 1% on the area, and the sliders like ← / →                       |
| Shift+arrow         | Steps by 10% on the area, by 10° on the hue and by 10% on opacity                    |
| Page Up / Page Down | Steps brightness by 10% on the area, the hue by 10° and opacity by 10%               |
| Home / End          | Takes saturation to 0% or 100% on the area, and a slider to its ends                 |
| Enter               | Puts the typed value in, from the text field, without submitting the form            |
| Escape              | Puts the value back in the text field; otherwise closes the popover                  |

The area and sliders run left to right in either direction, so the arrows never swap. An IME's Enter only picks its characters.

---

- Import: `import { ColorPicker, ColorPickerPanel, ColorSwatch } from "@zonsh/ui"`
- Source: `packages/ui/src/components/color-picker.tsx`
