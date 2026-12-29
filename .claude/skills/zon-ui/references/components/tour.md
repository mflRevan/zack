# Tour

```tsx
import { Button, InputGroup, InputGroupAddon, InputGroupInput, Tour, type TourStep } from "@zonsh/ui";
import { FolderIcon, PlusIcon, SearchIcon, Share2Icon, StarIcon } from "lucide-react";
import * as React from "react";

/* A notes app's first screen, and a tour of the four things new people look for. */
export function Basic() {
  const [open, setOpen] = React.useState(false);
  const newNote = React.useRef<HTMLButtonElement>(null);
  const steps: TourStep[] = [
    {
      title: "Welcome to your notebook",
      body: "Four things to know before you start writing. It takes half a minute; skip it whenever you like.",
    },
    {
      target: newNote,
      title: "Start a note",
      body: "Every note starts here. It saves as you type, so there is no save button.",
    },
    {
      target: "[data-tour-basic=search]",
      title: "Find anything",
      body: "Search reads titles and the text of every note, attachments included.",
      side: "bottom",
      align: "start",
    },
    {
      // Not on this page: the tour skips it, and the count leaves it out.
      target: "[data-tour-basic=archive]",
      title: "Archive",
      body: "Notes you are done with.",
    },
    {
      target: "[data-tour-basic=folders]",
      title: "Folders",
      body: "Drag a note onto a folder to file it. A note can be in one folder at a time.",
      side: "right",
    },
    {
      target: "[data-tour-basic=share]",
      title: "Share a notebook",
      body: "Invite people to read or edit. You can take access back at any time.",
      side: "bottom",
      align: "end",
    },
  ];

  return (
    <div className="@container flex w-full max-w-3xl flex-col gap-4">
      <div className="grid min-h-80 grid-cols-[10rem_1fr] overflow-hidden surface-container @max-xl:grid-cols-1">
        <nav
          aria-label="Folders"
          data-tour-basic="folders"
          className="flex flex-col gap-1 border-e border-border/60 p-3 @max-xl:hidden"
        >
          <span className="px-2 pb-1 eyebrow">Folders</span>
          {["Recipes", "Garden", "Reading"].map((folder) => (
            <span
              key={folder}
              className="flex items-center gap-2 rounded-item px-2 py-1.5 text-[13px] text-foreground-soft"
            >
              <FolderIcon aria-hidden className="size-4" />
              {folder}
            </span>
          ))}
        </nav>
        <div className="flex min-w-0 flex-col">
          <div className="flex flex-wrap items-center gap-2 border-b border-border/60 p-3">
            <Button ref={newNote} size="sm" variant="secondary">
              <PlusIcon />
              New note
            </Button>
            <InputGroup size="sm" data-tour-basic="search" className="w-auto min-w-0 flex-1 basis-40">
              <InputGroupAddon>
                <SearchIcon />
              </InputGroupAddon>
              <InputGroupInput aria-label="Search notes" placeholder="Search notes" />
            </InputGroup>
            <Button size="sm" variant="ghost" data-tour-basic="share">
              <Share2Icon />
              Share
            </Button>
          </div>
          <ul className="m-0 flex list-none flex-col p-0">
            {[
              ["Sourdough timings", "Feed at 8, mix at noon, bake the next morning."],
              ["Tomato seedlings", "Pot on when the second leaves show."],
              ["To read in November", "Three novels and the bread book."],
            ].map(([title, line]) => (
              <li
                key={title}
                className="flex flex-col gap-0.5 border-b border-border/60 px-4 py-3 last:border-b-0"
              >
                <span className="flex items-center gap-2 text-sm font-medium text-foreground">
                  {title}
                  {title === "Sourdough timings" && (
                    <StarIcon aria-label="Starred" className="size-3.5 text-muted-foreground" />
                  )}
                </span>
                <span className="truncate text-[13px] text-muted-foreground">{line}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
      <div>
        <Button variant="secondary" onClick={() => setOpen(true)}>
          Take the tour
        </Button>
      </div>
      <Tour steps={steps} open={open} onOpenChange={setOpen} />
    </div>
  );
}
```

A short walk through a screen for newcomers. Each step is a menu-material popover anchored to what it explains, with a mono "02 / 05", a title, a sentence, and Back, Next (Done) and Skip. A step without a target sits mid-screen, for a welcome.

## Usage

```tsx
import { Button, Tour, type TourStep } from "@zonsh/ui";

const steps: TourStep[] = [
  { title: "Welcome to your notebook", body: "Four things to know before you start writing." },
  { target: newNoteRef, title: "Start a note", body: "It saves as you type." },
  { target: "[data-tour=search]", title: "Find anything", side: "bottom", align: "start" },
];

const [open, setOpen] = React.useState(false);

<Button onClick={() => setOpen(true)}>Take the tour</Button>
<Tour steps={steps} open={open} onOpenChange={setOpen} />;
```

- `steps` — what each step says and points at.
- `open` / `onOpenChange` — start and stop it.
- `spotlight` — dim the page around the target (default `true`).

Clicks on the dim do nothing; clicks in the hole reach the target. Popover and hole follow the target through scroll and resize. Between steps the popover glides, its height easing and words cross-fading, and the hole takes the new target's size and corners; an off-screen target is scrolled to first, the popover faded out until the page stops. A step whose target isn't on the page is skipped and not counted.

## When to use

- A first visit to a screen where things aren't where people expect, or do more than they show.
- After moving something used daily: one or two steps.
- Not for what a label, description or empty state should say.
- Three to six steps, from a findable "Take the tour" button; Skip on every step.

## Examples

### Controlled, no spotlight

`step` / `onStepChange` control the step; `onComplete` fires on Done, `onSkip` on Skip or Escape with the step.

```tsx
import { Button, Label, Switch, Tour, type TourStep } from "@zonsh/ui";
import * as React from "react";

/* Two settings explained in place, without the spotlight; the page keeps its colour. */
export function Controlled() {
  const [open, setOpen] = React.useState(false);
  const [step, setStep] = React.useState(0);
  const [outcome, setOutcome] = React.useState("Not started");
  const steps: TourStep[] = [
    {
      target: "[data-tour-settings=digest]",
      title: "A weekly digest",
      body: "One email on Monday morning with the changes to the pages you follow.",
      side: "top",
      align: "start",
    },
    {
      target: "[data-tour-settings=offline]",
      title: "Work offline",
      body: "Keeps the last 50 pages you opened on this device, and syncs your edits when you are back online.",
      side: "top",
      align: "start",
    },
  ];
  return (
    <div className="flex w-full max-w-md flex-col gap-5">
      <div className="flex flex-col">
        <div
          data-tour-settings="digest"
          className="flex items-center justify-between gap-4 border-b border-border/60 py-3"
        >
          <Label htmlFor="digest">Weekly digest</Label>
          <Switch id="digest" defaultChecked />
        </div>
        <div data-tour-settings="offline" className="flex items-center justify-between gap-4 py-3">
          <Label htmlFor="offline">Work offline</Label>
          <Switch id="offline" />
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <Button
          variant="secondary"
          size="sm"
          onClick={() => {
            setStep(0);
            setOpen(true);
          }}
        >
          Explain these settings
        </Button>
        <span className="font-mono text-[12px] text-muted-foreground" aria-live="polite">
          {outcome}
        </span>
      </div>
      <Tour
        steps={steps}
        open={open}
        onOpenChange={setOpen}
        step={step}
        onStepChange={setStep}
        spotlight={false}
        onComplete={() => setOutcome("Finished")}
        onSkip={(at) => setOutcome(`Skipped at step ${at + 1}`)}
      />
    </div>
  );
}

/* A pottery course's lesson page, shown round by Tippy: it waves on the welcome, leaps to each
   stop and says it in a speech bubble, pointing at it, and hops with a check on Done. */
```

### With Tippy

`TippyGuide` from `@zonsh/ui/tippy` in `guide` makes each step the mascot's speech bubble, Tippy beside the target pointing at it and leaping between steps. The bubble is still the tour's dialog — read, focused and worked the same — and Tippy is decoration. See [Tippy](tippy.md).

```tsx
import { Button, Progress, Tour, type TourStep } from "@zonsh/ui";
import { TippyGuide } from "@zonsh/ui/tippy";
import { CheckIcon, CirclePlayIcon, DownloadIcon, MessageCircleQuestionIcon } from "lucide-react";
import * as React from "react";

export function WithTippy() {
  const [open, setOpen] = React.useState(false);
  const steps: TourStep[] = [
    {
      title: "Welcome to Wheel-throwing basics",
      body: "Four things to know about this page. It takes half a minute, and you can skip it at any stop.",
    },
    {
      target: "[data-tour-course=lessons]",
      title: "Your lessons",
      body: "Six short lessons, in order. A tick marks the ones you have watched to the end.",
      side: "right",
      align: "start",
    },
    {
      target: "[data-tour-course=progress]",
      title: "How far you are",
      body: "Counted by lessons finished, not minutes watched, so skimming ahead does not move it.",
      side: "bottom",
      align: "start",
    },
    {
      target: "[data-tour-course=ask]",
      title: "Ask the teacher",
      body: "Questions go to the course's teacher, who answers within two working days.",
      side: "top",
      align: "end",
    },
    {
      target: "[data-tour-course=notes]",
      title: "Notes to keep",
      body: "Each lesson's clay weights and timings, as a PDF to print and keep by the wheel.",
      side: "top",
      align: "end",
    },
  ];
  const lessons = [
    ["Wedging the clay", true],
    ["Centring", true],
    ["Opening", false],
    ["Pulling walls", false],
    ["Trimming", false],
    ["Glazing", false],
  ] as const;

  return (
    <div className="@container flex w-full max-w-3xl flex-col gap-4">
      <div className="grid min-h-80 grid-cols-[14rem_1fr] overflow-hidden surface-container @max-xl:grid-cols-1">
        <nav
          aria-label="Lessons"
          data-tour-course="lessons"
          className="flex flex-col gap-1 border-e border-border/60 p-3 @max-xl:border-e-0 @max-xl:border-b"
        >
          <span className="px-2 pb-1 eyebrow">Lessons</span>
          {lessons.map(([lesson, done], i) => (
            <span
              key={lesson}
              aria-current={i === 2 ? "step" : undefined}
              className="flex items-center gap-2 rounded-item px-2 py-1.5 text-[13px] text-foreground-soft aria-[current]:bg-control-hover aria-[current]:text-foreground"
            >
              <span className="w-5 font-mono text-[11px] text-foreground-soft tabular-nums">
                {String(i + 1).padStart(2, "0")}
              </span>
              <span className="flex-1">{lesson}</span>
              {done && <CheckIcon aria-label="Watched" className="size-3.5 text-muted-foreground" />}
            </span>
          ))}
        </nav>
        <div className="flex min-w-0 flex-col gap-4 p-4">
          <div className="flex flex-col gap-1">
            <span className="eyebrow">Lesson 03</span>
            <h3 className="m-0 font-heading text-[26px] leading-tight font-light text-foreground">Opening</h3>
          </div>
          <div
            aria-hidden
            className="flex aspect-video max-h-44 items-center justify-center rounded-card bg-control-surface text-muted-foreground"
          >
            <CirclePlayIcon className="size-8" />
          </div>
          <div data-tour-course="progress" className="max-w-72">
            <Progress label="2 of 6 lessons" value={33} />
          </div>
          <div className="mt-auto flex flex-wrap items-center gap-2">
            <Button size="sm" variant="secondary" data-tour-course="ask">
              <MessageCircleQuestionIcon />
              Ask the teacher
            </Button>
            <Button size="sm" variant="ghost" data-tour-course="notes">
              <DownloadIcon />
              Lesson notes
            </Button>
          </div>
        </div>
      </div>
      <div>
        <Button variant="secondary" onClick={() => setOpen(true)}>
          Show me around
        </Button>
      </div>
      <Tour steps={steps} open={open} onOpenChange={setOpen} guide={(g) => <TippyGuide {...g} />} />
    </div>
  );
}
```

## Guide

`guide` renders a companion in a click-through layer hidden from assistive technology, called with a `TourGuideState` while open and briefly after, to play its way out:

| Field      | Type                                         | What it is                                                     |
| ---------- | -------------------------------------------- | -------------------------------------------------------------- |
| `step`     | `number`                                     | The step shown, 0-based                                        |
| `position` | `number`                                     | Its place among the steps on the page, 0-based                 |
| `count`    | `number`                                     | How many steps are on the page                                 |
| `target`   | `Element \| null`                            | The step's target; `null` for a step in the middle             |
| `popover`  | `HTMLElement \| null`                        | The popover, to stand beside                                   |
| `moving`   | `boolean`                                    | The popover is on its way to a new step (gliding or scrolling) |
| `status`   | `"open" \| "complete" \| "skip" \| "closed"` | How the tour ended, once it has                                |
| `release`  | `() => void`                                 | Take the guide away now; it goes after four seconds anyway     |
| `place`    | `(placement \| null) => void`                | Make the popover the guide's speech bubble (below)             |

It reads the boxes itself each frame, so the Tour doesn't re-render on scroll.

### A guide that says the steps

`place({ step, anchor, side?, align?, ready })` makes the popover a speech bubble pointing at `anchor` (an element, or a box with `getBoundingClientRect()` and a `contextElement`) on `side` (`top`), with a tail for the arrow.

On a step change the bubble retracts (`moving` while scrolling) and the next waits hidden: `ready: false` places it hidden, `ready: true` shows it; under reduced motion it just appears. On open the Tour waits 100ms for a placement. `place(null)` reverts.

## Props

| Prop           | Type                         | Default |
| -------------- | ---------------------------- | ------- |
| `steps`        | `TourStep[]`                 | —       |
| `open`         | `boolean`                    | —       |
| `defaultOpen`  | `boolean`                    | `false` |
| `onOpenChange` | `(open) => void`             | —       |
| `step`         | `number` — 0-based           | —       |
| `defaultStep`  | `number`                     | `0`     |
| `onStepChange` | `(step) => void`             | —       |
| `onComplete`   | `() => void` — Done          | —       |
| `onSkip`       | `(step) => void` — Skip, Esc | —       |
| `spotlight`    | `boolean`                    | `true`  |
| `guide`        | `(state) => ReactNode`       | —       |
| `labels`       | `Partial<TourMessages>`      | English |
| `className`    | `string` — on the popover    | —       |

`TourStep` is `{ target?, title, body?, side?, align? }`. `target` is a selector, ref or function; omit it for mid-screen. `side` (`top`, `bottom`, `left`, `right`, `inline-start`, `inline-end`) and `align` (`start`, `center`, `end`) place the popover, which flips and shifts to stay on screen and is never wider than a phone's.

Slots: `tour-content` (with `data-step`, `data-tour-glide`, `data-tour-bubble`, `data-tour-hidden`), `tour-step`, `tour-progress`, `tour-title`, `tour-body`, `tour-footer`, `tour-next`, `tour-arrow`, `tour-tail`, `tour-spotlight` and `tour-guide`.

## Brand rules

- **Do** make each step one thing to know: what it is and why it helps.
- **Do** let people leave at any step, and start the tour from a button they can find again.
- **Don't** colour the spotlight or popover; the dim is a dialog backdrop's black.
- **Don't** open a tour on every visit, or over a task someone has already started.

## Accessibility

- The popover is a non-modal dialog named by the title, described by the body, and focused at every step; the count reads "Step 2 of 5".
- On end, focus returns to where it was.
- The spotlight is `aria-hidden`; the page under it stays in the accessibility tree.
- Under reduced motion targets scroll into view at once, and nothing glides, fades or scales: popover and hole go straight to the next target, and a guide's bubble appears there.
- As a guide's bubble it is the same dialog; hidden between steps, it takes no clicks.
- While gliding, the previous step's fading words are hidden from assistive technology.
- The words come from `labels` or a `LocaleProvider` (`messages.tour`).

### Keyboard

| Key             | What it does                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------- |
| → / ←           | Moves to the next or previous step (swapped right to left); on the last step, → finishes the tour |
| Escape          | Skips the tour                                                                                    |
| Tab / Shift+Tab | Moves through Skip, Back and Next                                                                 |
| Enter / Space   | Presses the focused button                                                                        |

The arrows work anywhere except with a modifier, in anything editable, or in a widget that uses them: a slider, a splitter, tabs, a radio group, a listbox, a menu, a menubar, a grid, a tree, a toolbar, a toggle group, a carousel, or a Sortable item lifted to be moved.

---

- Import: `import { Tour } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tour.tsx`
- Primitive: `@base-ui/react/popover` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/popover.md`)
