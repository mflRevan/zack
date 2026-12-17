# Tippy

```tsx
import { ToggleGroup, ToggleGroupItem } from "@zonsh/ui";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import * as React from "react";

/* Tippy and a few of its moves: each new one grows out of the last. */
export function Basic() {
  const [move, setMove] = React.useState<TippyMove>("wave");
  const moves: [TippyMove, string][] = [
    ["wave", "Wave"],
    ["jump", "Jump"],
    ["think", "Think"],
    ["nod", "Nod"],
    ["success", "Success"],
  ];
  return (
    <div className="flex flex-col items-center gap-4">
      <Tippy move={move} />
      <ToggleGroup
        aria-label="Move"
        value={[move]}
        onValueChange={(next) => next[0] && setMove(next[0] as TippyMove)}
      >
        {moves.map(([value, label]) => (
          <ToggleGroupItem key={value} value={value}>
            {label}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
    </div>
  );
}
```

zon.sh's mascot: the crescent turned over, standing on its horns. A 64-pixel canvas sprite in three inks (near-black, grey, off-white) with an ordered dither and a one-pixel outline, scaled by whole device pixels so pixels stay crisp. An early version, still being drawn.

## Usage

```tsx
import { Tippy } from "@zonsh/ui/tippy";

<Tippy move="wave" />;
```

- `move` — what it does (`tippyMoves` lists them).
- `lookAt` — a page point for its eyes.
- `scale` — CSS px per sprite pixel, at least 1.

As a tour guide:

```tsx
import { Tour } from "@zonsh/ui";
import { TippyGuide } from "@zonsh/ui/tippy";

<Tour steps={steps} open={open} onOpenChange={setOpen} guide={(g) => <TippyGuide {...g} />} />;
```

Its own entry, `@zonsh/ui/tippy`, costs nothing until imported.

The moves: `idle`, `walk`, `run`, `jump`, `sit`, `wave`, `nod`, `shake`, `shrug`, `think`, `look`, `cheer`, `giggle`, `love`, `surprise`, `shy`, `error` and `success`, and for a sign-in form `watch`, `cover` and `away`.

It moves with weight at 24fps: it gathers itself before it goes, squashes on landing and springs back. A new move grows out of the old within a third of a second, the face changing behind a blink; its eyes stay in view, square however far it turns. Each eye turns to `lookAt` on its own, converging on something close, its weight following a beat later; `followPointer` watches the pointer otherwise, and with nothing the eyes ease back to their own glances. Off screen it stops drawing.

## When to use

- To show someone round: `TippyGuide` in a `Tour`.
- To react: `success` after a long task, `error` for a fault not theirs, `think` while working.
- In an empty state, as its illustration.
- Beside a sign-in form; see the Sign in and sign up block, "With Tippy".
- Not as decoration on every screen, nor in serious moments — a failed payment, a deleted account. Once on a screen is plenty.

## Examples

### Reactions

A hop with a check, a flip under a cross, a hand to the chin, a sway under a heart. Each loops; set another move when the moment passes.

```tsx
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";

/* Reactions for what has just happened: something saved, something failed, a question, a thank-you. */
export function Reactions() {
  const reactions: [TippyMove, string][] = [
    ["success", "success"],
    ["error", "error"],
    ["think", "think"],
    ["love", "love"],
  ];
  return (
    <div className="@container w-full overflow-x-clip">
      <div className="grid grid-cols-2 gap-x-6 gap-y-2 @md:grid-cols-4">
        {reactions.map(([move, label]) => (
          <figure key={move} className="m-0 flex flex-col items-center gap-1">
            <Tippy move={move} scale={1.5} />
            <figcaption className="font-mono text-[12px] text-muted-foreground">{label}</figcaption>
          </figure>
        ))}
      </div>
    </div>
  );
}
```

### In an empty state

In `EmptyMedia variant="illustration"` at `scale={1.5}`; `look` glances one way and the other, its body a beat late.

```tsx
import { Button, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle } from "@zonsh/ui";
import { Tippy } from "@zonsh/ui/tippy";

/* In an empty state, where nothing is wrong yet: Tippy looks round for what will be there. */
export function EmptyState() {
  return (
    <Empty>
      <EmptyMedia variant="illustration">
        <Tippy move="look" scale={1.5} />
      </EmptyMedia>
      <EmptyTitle>No saved searches yet</EmptyTitle>
      <EmptyDescription>
        Save a search from the results and it shows up here, with what is new since you last looked.
      </EmptyDescription>
      <EmptyActions>
        <Button>Search flats</Button>
      </EmptyActions>
    </Empty>
  );
}
```

### Watching a field

`followPointer` tracks the pointer; with the field focused it plays `watch` with `lookAt` on the caret, and `keystrokes` (a key count) gives each key a bob. Answer a click on the canvas with a short move (a giggle here).

While a password is shown: `cover` (eyes shut, hands up, one eye peeking) or `away` (face turned, whistling). Both turn from the side `lookAt` is on; alternate them.

```tsx
import { Field, FieldLabel, Input } from "@zonsh/ui";
import { Tippy } from "@zonsh/ui/tippy";
import * as React from "react";

/*
 * Watching a field: Tippy follows the pointer with its eyes, and while the field is in focus it
 * watches the caret, taking each key with a bob. Poke it and it giggles.
 */
export function WatchingAField() {
  const [focused, setFocused] = React.useState(false);
  const [look, setLook] = React.useState<{ x: number; y: number } | null>(null);
  const [keys, setKeys] = React.useState(0);
  const [poked, setPoked] = React.useState(false);
  const caret = (el: HTMLInputElement) => {
    const r = el.getBoundingClientRect();
    // Roughly where the caret is: one average character on for each typed before it.
    const x = r.left + 12 + Math.min(r.width - 24, (el.selectionEnd ?? el.value.length) * 8);
    setLook({ x, y: r.top + r.height / 2 });
  };
  return (
    <div className="flex w-full max-w-md flex-col items-center gap-2">
      <Tippy
        move={poked ? "giggle" : focused ? "watch" : "idle"}
        lookAt={focused ? look : null}
        followPointer
        keystrokes={keys}
        className="cursor-pointer"
        onPointerDown={() => {
          setPoked(true);
          setTimeout(() => setPoked(false), 1500);
        }}
      />
      <Field className="w-full">
        <FieldLabel>Name</FieldLabel>
        <Input
          placeholder="Alex Weber"
          onFocus={(e) => {
            setFocused(true);
            caret(e.currentTarget);
          }}
          onBlur={() => setFocused(false)}
          onInput={(e) => {
            caret(e.currentTarget);
            setKeys((k) => k + 1);
          }}
          onKeyUp={(e) => caret(e.currentTarget)}
        />
      </Field>
    </div>
  );
}
```

### As a tour guide

In a `Tour`'s `guide`, each step becomes Tippy's speech bubble. Tippy stands beside the target pointing at it, never over it; a step without a target puts it mid-screen, waving.

Between steps the bubble goes back into its tail, Tippy leaps in an arc and lands with a puff of dust, and the next bubble comes out as it lands — words in flight can't be read. Done ends with a hop and a check, Skip with a wave goodbye. See [Tour](tour.md), "With Tippy".

## Props

### Tippy

| Prop            | Type                                                                                   | Default   |
| --------------- | -------------------------------------------------------------------------------------- | --------- |
| `move`          | `TippyMove`                                                                            | `"idle"`  |
| `facing`        | `"left" \| "right"`                                                                    | `"right"` |
| `scale`         | `number` — CSS px to a sprite pixel                                                    | `2`       |
| `label`         | `string` — a name; without one, hidden                                                 | —         |
| `paused`        | `boolean` — holds the frame                                                            | `false`   |
| `lookAt`        | `{ x: number; y: number } \| null` — a point on the page, in client pixels, to look at | `null`    |
| `followPointer` | `boolean` — eyes on the pointer when `lookAt` gives nothing                            | `false`   |
| `keystrokes`    | `number` — keys pressed; each change is a bob, for `watch`                             | —         |

The rest go to the `<canvas>`: 128 × 104 sprite pixels, with room to jump, so 256 × 208 CSS pixels at `scale={2}`. `scale` snaps to whole device pixels.

### TippyGuide

| Prop    | Type                                | Default |
| ------- | ----------------------------------- | ------- |
| `scale` | `number` — CSS px to a sprite pixel | `2`     |

plus the `TourGuideState` a `guide` gets: pass it whole, `{...g}`.

Same in both themes. Slots: `data-slot="tippy"` and `data-move`, `data-slot="tippy-guide"`.

## Brand rules

- **Do** keep its three monochrome inks; never tint it.
- **Do** give it room: never below `scale={1}`, and its picture includes the space above for a jump.
- **Don't** turn it up as the logo — that is its `error` move. Use `Logo`.
- **Don't** give it a character voice ("Tippy says…"); in a tour its bubble holds the step's words, written like the rest of the interface.

## Accessibility

- Tippy is decoration unless it has a `label`: without one the canvas is `aria-hidden`. Label it only when it carries unique meaning.
- `TippyGuide` is always decoration, and its layer takes no clicks. Its bubble is the tour's own dialog, so the tour reads the same with Tippy as without.
- Under `prefers-reduced-motion` it holds the clearest frame of its move; its eyes go to what it is told at once, without easing; it goes to the next target without leaping, the bubble just appears, and it leaves at once when the tour ends.
- It never flashes: the fastest change is a blink or a few frames of shaking.

---

- Import: `import { Tippy, TippyGuide, tippyMoves } from "@zonsh/ui/tippy"`
- Source: `packages/ui/src/components/tippy.tsx`
