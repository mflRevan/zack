# Stepper

```tsx
import { Button, Stepper, type StepperStep } from "@zonsh/ui";
import { ArrowLeftIcon } from "lucide-react";
import * as React from "react";

const checkout: StepperStep[] = [
  { title: "Basket" },
  { title: "Delivery" },
  { title: "Payment" },
  { title: "Review" },
];

export function Basic() {
  const [step, setStep] = React.useState(1);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-8">
      <Stepper steps={checkout} value={step} aria-label="Checkout" />
      <div className="flex justify-between gap-3">
        <Button variant="ghost" disabled={step === 0} onClick={() => setStep((s) => Math.max(s - 1, 0))}>
          <ArrowLeftIcon className="rtl:-scale-x-100" />
          Back
        </Button>
        <Button
          disabled={step === checkout.length}
          onClick={() => setStep((s) => Math.min(s + 1, checkout.length))}
        >
          {step === checkout.length - 1 ? "Place order" : "Continue"}
        </Button>
      </div>
    </div>
  );
}
```

Mono indices on 24px round markers joined by hairlines: upcoming recessed and muted, current raised with the focus-grey edge, finished filled with a check, an error a red "!" with its text. Below about 8rem per step the row becomes the step in mono over a `Progress` track: "02 / 04 · Delivery".

## Usage

```tsx
import { Stepper } from "@zonsh/ui";

const steps = [{ title: "Basket" }, { title: "Delivery" }, { title: "Payment" }, { title: "Review" }];

<Stepper steps={steps} value={1} aria-label="Checkout" />;
```

- `steps` — the steps, each with a `title` (and optional `description`, `error`, `content`).
- `value` — the current step, from 0; earlier steps are complete, `steps.length` finishes all.
- `onValueChange` — makes finished steps buttons that go back.

## When to use

- Three to six steps done once, in order: checkout, setup, import. `vertical` when each step's form sits under its title; `compact` in a small card or dialog.
- Not for pages in any order (`Tabs`, `Sidebar`), two steps (one form), or a long form people want whole (sections on one page).

## Examples

### Descriptions

A line under each title says what the step asks for.

```tsx
import { Stepper } from "@zonsh/ui";

export function Descriptions() {
  return (
    <div className="w-full max-w-3xl">
      <Stepper
        aria-label="Import a notebook"
        value={2}
        steps={[
          { title: "Choose a file", description: "Markdown, HTML or a .zip export" },
          { title: "Map the folders", description: "Pick where each section goes" },
          { title: "Check the links", description: "Fix the ones that point nowhere" },
          { title: "Import", description: "Takes about a minute per thousand pages" },
        ]}
      />
    </div>
  );
}
```

### Vertical

The current step's `content` shows under it; each Continue moves on.

```tsx
import { Button, Stepper, type StepperStep } from "@zonsh/ui";
import * as React from "react";

const course: StepperStep[] = [
  { title: "Your details", description: "Name and email for the certificate" },
  { title: "Pick a cohort", description: "Starts on the first Monday of each month" },
  { title: "Prepare", description: "Install the tools before the first session" },
  { title: "First session", description: "A one-hour live introduction" },
];

export function Vertical() {
  const [step, setStep] = React.useState(1);
  const steps = course.map((s, i) =>
    i === step
      ? {
          ...s,
          content: (
            <div className="flex flex-col gap-4">
              <p className="m-0 text-sm text-foreground-soft">
                {i === 1
                  ? "The November cohort meets on Tuesdays and Thursdays at 18:00 CET."
                  : i === 2
                    ? "You need Git, a code editor and Node 22 or later."
                    : i === 3
                      ? "The link to the session arrives by email the day before."
                      : "Use the address you check most: the course sends its reminders there."}
              </p>
              <div className="flex gap-2">
                <Button size="sm" onClick={() => setStep(i + 1)}>
                  Continue
                </Button>
                {i > 0 && (
                  <Button size="sm" variant="ghost" onClick={() => setStep(i - 1)}>
                    Back
                  </Button>
                )}
              </div>
            </div>
          ),
        }
      : s,
  );
  return (
    <div className="w-full max-w-md">
      <Stepper orientation="vertical" steps={steps} value={step} aria-label="Course enrolment" />
    </div>
  );
}
```

### Going back

Finished steps go back on click; steps ahead stay plain — forward is the step's Continue.

```tsx
import { Stepper } from "@zonsh/ui";
import * as React from "react";

export function GoBack() {
  const [step, setStep] = React.useState(3);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-6">
      <Stepper
        aria-label="Publish a course"
        steps={[{ title: "Outline" }, { title: "Lessons" }, { title: "Pricing" }, { title: "Publish" }]}
        value={step}
        onValueChange={setStep}
      />
      <p className="m-0 text-sm text-muted-foreground">
        Pick a finished step to go back to it. Steps ahead open from the step before them.
      </p>
    </div>
  );
}
```

### Errors

`error` shows its text under the title, read after "Needs attention" — never only red.

```tsx
import { Stepper } from "@zonsh/ui";

export function Errors() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-10">
      <Stepper
        aria-label="Deploy"
        value={3}
        steps={[
          { title: "Build" },
          { title: "Test", error: "2 of 148 tests failed" },
          { title: "Preview" },
          { title: "Release" },
        ]}
      />
      <Stepper
        aria-label="Order a print"
        orientation="vertical"
        value={1}
        steps={[
          { title: "Upload", description: "poster-final.pdf, 4.2 MB" },
          {
            title: "Check the file",
            error: "The image is 72 dpi; a print at A2 needs at least 150.",
          },
          { title: "Paper and size" },
          { title: "Pay" },
        ]}
      />
    </div>
  );
}
```

### Compact

Always the step over a track, read as "Step 2 of 3".

```tsx
import { Button, Field, FieldLabel, Input, Stepper } from "@zonsh/ui";
import * as React from "react";

export function Compact() {
  const [step, setStep] = React.useState(1);
  return (
    <div className="flex w-full max-w-sm flex-col gap-6">
      <Stepper
        compact
        steps={[{ title: "Account" }, { title: "Profile" }, { title: "Interests" }]}
        value={step}
        aria-label="Sign-up"
      />
      <Field>
        <FieldLabel>Display name</FieldLabel>
        <Input defaultValue="Ines Duarte" />
      </Field>
      <div className="flex justify-between gap-3">
        <Button variant="ghost" disabled={step === 0} onClick={() => setStep((s) => Math.max(s - 1, 0))}>
          Back
        </Button>
        <Button disabled={step === 3} onClick={() => setStep((s) => Math.min(s + 1, 3))}>
          {step >= 2 ? "Finish sign-up" : "Continue"}
        </Button>
      </div>
    </div>
  );
}
```

## Props

| Prop            | Type                                                        | Default                            |
| --------------- | ----------------------------------------------------------- | ---------------------------------- |
| `steps`         | `StepperStep[]`                                             | required                           |
| `value`         | `number` — the current step, 0-based                        | required                           |
| `onValueChange` | `(index: number) => void` — makes finished steps links back | —                                  |
| `orientation`   | `"horizontal" \| "vertical"`                                | `"horizontal"`                     |
| `compact`       | `boolean \| "auto"`                                         | `"auto"` in a row, `false` stacked |
| `aria-label`    | `string` — names the list and the compact track             | —                                  |
| `labels`        | `Partial<StepperMessages>`                                  | English                            |

Each `StepperStep` has `title`, and optionally `description`, `error` (text; marks the step), `status` (`"upcoming" | "current" | "complete" | "error"`, overriding what `value` implies — a step done out of order), `disabled` (no link back) and `content` (under the current step, vertical only).

Other `<div>` props go to the root. Data attributes: `data-orientation` on the root, `data-status` on each `stepper-item` and `stepper-marker`, `data-complete` on a darkened `stepper-connector`. Interface text ("Completed", "Needs attention", "Step 2 of 4", "Done") comes from a `LocaleProvider` (`messages.stepper`) or `labels`.

## Brand rules

- **Do** name steps with a noun or two: "Delivery", "Payment". The step's heading can say more.
- **Do** keep one primary per step: "Continue", and on the last what it does — "Place order".
- **Do** put an error on the step it is about, in words, even after people have moved past it.
- **Don't** colour the markers; red is only for an error.
- **Don't** let people jump ahead to steps whose answers depend on earlier ones.
- **Don't** use a stepper for more than about six steps. Group them, or split the flow.

## Accessibility

- The steps are an ordered list; the current one has `aria-current="step"`. Name it with `aria-label` ("Checkout") when the page has more than one flow.
- Finished steps are read with "Completed", errors with "Needs attention" and the text. Markers are hidden.
- Steps that go back are buttons named by their title, with the 2px focus outline; the others are not focusable.
- The compact track is a `progressbar` named "02 / 04 · Delivery", valued "Step 2 of 4"; only one form is shown at a time.
- Move focus to the new step's heading when the step changes (see the Onboarding block).

### Keyboard

| Key           | What it does                               |
| ------------- | ------------------------------------------ |
| Tab           | Moves to each finished step that goes back |
| Enter / Space | Goes back to the focused step              |

The other steps are not focusable, and the compact track has no keys.

---

- Import: `import { Stepper } from "@zonsh/ui"`
- Source: `packages/ui/src/components/stepper.tsx`
