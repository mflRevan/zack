# Motion

How zon/ui moves, and how to decide whether something should move at all. It is the motion part of
the brief (`docs/brand.md`, section 06) worked out in detail, and it describes the library as it
is: every value below is one the code uses. Agents follow it when they build or review a component
(`docs/authoring.md`, rule 7).

Much of it is learned from Emil Kowalski's skills for designers and engineers
([emilkowalski/skills](https://github.com/emilkowalski/skills), MIT). The skills we use are copied
into `.claude/skills/` (see `.claude/skills/EMIL-KOWALSKI.md`). They go further than this page.
Where they and this page differ, this page decides for zon/ui, and the reasons are given at the end.

## Should it move?

Motion has to answer "why does this move?". Valid answers:

- **Where it came from.** A popover grows from its trigger. A step enters from the side it is
  coming from.
- **What changed.** The current tab's tile travels to the new tab. A copy icon turns into a check.
- **That we heard you.** A button sinks when pressed.
- **So nothing jumps.** Content that would appear in one frame and shift the page fades in instead.

"It looks good" is not an answer for something people see all day. How often a thing is seen
decides how much it may move:

| Seen                                                                             | Motion                                 |
| -------------------------------------------------------------------------------- | -------------------------------------- |
| A hundred times a day, or from the keyboard (⌘K, arrow keys, shortcuts)          | None, but for the two signatures below |
| Tens of times a day (hovers, list navigation, a highlight following the pointer) | Little and fast                        |
| Now and then (dialogs, drawers, toasts, menus)                                   | The standard motion below              |
| Rarely (a first run, a hero, a confirmation)                                     | Room for a little more                 |

**Nothing the keyboard does animates**, with two exceptions. The command palette opens at once. The
sidebar's ⌘B folds at once, and the trigger click still glides. A Tree folds at once from the arrow
keys. A focused expandable button unfolds at once. Parts mark these moments with `data-instant`,
which turns their transitions off.

The exceptions are two signatures that show what a key just changed: digits roll when an arrow key
steps a NumberField or a TimeField, and an OtpField's ring glides to the slot the next character
goes in. Neither restarts on a held key. A NumberField step that comes while its digits still roll
carries on from where each digit is to the new value, so a held key or stepper keeps rolling and
lands exactly on the last value; a TimeField segment's steps closer together than the roll change
in place.

## Curves and durations

All motion uses the tokens in `packages/ui/src/styles/tokens.css`. Never hand-type a curve or a
millisecond value.

| Token               | Value                               | For                                                                                                                                                                                                                                                                                               |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--ease`            | `cubic-bezier(0.16, 1, 0.3, 1)`     | Things entering and leaving, and colour. A strong ease-out: the movement starts at once, where the eye already is. Tailwind: `ease-(--ease)` (`ease-brand` is an older name for it, kept for code that uses it).                                                                                  |
| `--ease-glide`      | `cubic-bezier(0.33, 1, 0.68, 1)`    | Things that travel under the eye and land softly: the gliding indicators (tabs, segments, the sidebar's current row, the bottom nav tile), a height that opens, a value that follows the pointer, a pressed material rising back. A milder ease-out, so a long glide doesn't jump and then crawl. |
| `--ease-move`       | `cubic-bezier(0.77, 0, 0.175, 1)`   | Moves the interface makes on its own from one place to another (a graph tidying itself), and loops (a skeleton's sweep, an indeterminate bar, a spinner's reduced-motion pulse, the glow orb's breathing, the stars' twinkle).                                                                    |
| `--ease-pop`        | `cubic-bezier(0.34, 1.56, 0.64, 1)` | An overshoot, for a small mark that lands with a little give: a stepper's finished check, BottomNav's icon springing back. Only on a mark a few pixels across.                                                                                                                                    |
| `--ease-in`         | `cubic-bezier(0.32, 0, 0.67, 0)`    | Something going away that nobody is watching: BottomNav sliding off as the page scrolls, a Tour bubble going back into its tail. Never on something someone did.                                                                                                                                  |
| `--duration`        | 150ms                               | Controls, popups, movement.                                                                                                                                                                                                                                                                       |
| `--duration-glide`  | 240ms (1.6 × `--duration`)          | Every gliding indicator, at the same speed, and opening heights.                                                                                                                                                                                                                                  |
| `--duration-exit`   | 105ms (0.7 × `--duration`)          | Leaving. Leaving is quicker than arriving: the person has already moved on.                                                                                                                                                                                                                       |
| `--duration-fade`   | 150ms                               | Opacity and colour only. Unlike the others, it is kept under reduced motion.                                                                                                                                                                                                                      |
| `--duration-reveal` | 420ms                               | Reveals that answer nothing, such as a spec sheet's light coming on, and a page's one entrance (`ep-reveal`, below).                                                                                                                                                                              |
| `--duration-settle` | 700ms                               | Decoration's long settle: which part of an illustration is lit, the blueprint grid's light under the pointer. Never for anything that answers an action.                                                                                                                                          |

Longer motion is built from `--duration` by a factor, so it still turns to 0 under reduced motion.
The factors in use:

| Factor                  | Time  | Where                                                                                                                                      |
| ----------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 0.6 × `--duration-fade` | 90ms  | A material going down when pressed (Toolbar buttons too); a phone part shrinking under the finger                                          |
| 0.6 ×                   | 90ms  | BottomNav's icon pressing in                                                                                                               |
| 1.2 ×                   | 180ms | A chart's cursor, active dot and tooltip following the pointer                                                                             |
| 4/3 ×                   | 200ms | A Sortable copy landing; the PromptInput growing into its stacked bar                                                                      |
| 1.5 ×                   | 225ms | An expandable button unfolding its label                                                                                                   |
| 1.6 ×                   | 240ms | A checkbox drawing its tick; a stepper's connector filling                                                                                 |
| 1.7 × `--duration-fade` | 255ms | A material rising back after a press                                                                                                       |
| 2 ×                     | 300ms | Large travel: drawers, toasts, a graph tidying, BottomNav sliding away; BottomNav's icon springing back; VideoPlayer's play or pause flash |
| 3.5 × `--duration-fade` | 525ms | A streamed word coming into focus (a reading pace, kept under reduced motion)                                                              |

300ms is the ceiling for anything that answers an action.

Never ease-in on something someone did: it starts slow at the moment they are watching. The
exception is something going away that nobody is looking at, on `--ease-in`: a bar that slides away
as the page scrolls (BottomNav's `hideOnScroll`), a Tour bubble going back into its tail. It should
start gently and go.

Reading time is not motion. A readout that stays to be read (VideoPlayer's "+20s" after a jump,
held for a second) answers the press within the budget, and only then waits.

Faster feels faster: a 180ms menu feels quicker than a 400ms one, even though both open as soon as
they are asked.

## What moves, and how

### State changes: hover, press, focus

A state change is a change of material, not of place.

- **Hover** changes the fill and the ink, on `--duration-fade` with `--ease`. Rows, menu items and
  nav items "lift" into the raised material: a fill, never a movement. Every hover is behind
  `@media (hover: hover)`, so a tap never leaves one behind.
- **Press** sinks the material. Pressed, the fill dips and the inset shadow deepens in 90ms (0.6 ×
  `--duration-fade`). Released, it rises back over 255ms (1.7 ×) on `--ease-glide`, so even a quick
  click is seen to press and settle. Buttons, rows, toolbar buttons, segments and tabs answer a
  press this way. Tabs and segments don't show it: their tile is already on its way, and a press
  under it reads as lag.
- **On a phone, the press lands with the finger.** The browser shows `:active` on a touch only once
  it is sure the touch is not a scroll, and iOS Safari not at all without a touch listener. The
  phone parts (AppBar, ActionSheet, SwipeActions, BottomNav, PullToRefresh) mark what they press
  with `data-press`; `lib/press.ts` sets `data-pressing` on it at pointer-down and takes it away on
  release, or at once, with no ease, when the finger moves 8px or anything scrolls, so a list being
  scrolled never lights its rows. A tap holds the press for its 90ms, so even a quick one is seen.
  The materials sink on `data-pressing` as on `:active`; a flat row or tile that has no material
  takes `press-shade`, a 10% shade of its own ink over it (a red tile deepens its red). A button
  inside a pressable row presses itself, not the row.
- **On a phone, what the finger presses also gives.** Everything marked `data-press` (AppBar
  actions, ActionSheet choices and Cancel, SwipeActions rows and tiles, BottomNav items,
  PullToRefresh's button, and so the Inbox block's rows) shrinks a little as it is pressed: to 97%
  for a small target, 98.5% for a row or a card 200px and wider, in 90ms (0.6 ×
  `--duration-fade`), and springs back over `--duration` on `--ease` when it is let go, from
  wherever it had got to. It is written once, in `lib/press.ts`, on a scripted animation of
  `scale`: transform only, so nothing around it moves, and no component has CSS of its own for it.
  A choice in a card of choices (`data-press-group`) shrinks its whole card, so its shade still
  meets the card's edge. A part with a press scale of its own sets `--press-scale: 1`
  (BottomNavAction gives like a key, to 92%). Under reduced motion nothing shrinks; the shade
  stays.
- **Focus** never animates. The 2px `--control-focus` outline is there at once, and a text field's
  softer edge changes colour on `--duration-fade`.
- **A control's geometry stays fixed.** Controls don't scale on press, hover or focus. The
  exceptions are the phone parts, above, which a finger presses, and BottomNav's icon, below.
- **A theme change is instant.** Transitions are switched off for the moment the theme flips, so
  the page never shows two themes at once.
- **Small turns** are on `--duration` with `--ease`: a chevron turning as its panel opens, an
  accordion's plus turning into ×, a checkbox's tick drawing in 240ms and undrawing in about 110ms.
- **Face swaps** cross-fade in one grid cell, so the control never changes size: CopyButton's copy
  icon and check, ToolCall's status, PromptInput's arrow, spinner and stop. The old face fades out
  and the new one grows from 85%, with a 2px blur on CopyButton to hide the moment both are half
  there.
- **Figures roll.** NumberRoll (and a Stat with `roll`) rolls the digits of a figure that changed
  in front of someone, like a cart total: up as it grows, down as it falls, on `--duration-glide`
  with `--ease`, the least significant digit first and the next 20ms after, three steps at most.
  A place that comes or goes opens or closes; separators and currency signs only fade. A change
  that comes mid-roll rolls on from where each digit is, never snapping or starting over, so fast
  clicks keep rolling and land on the last value. NumberField draws its steps with the same
  engine.

### Popups: menus, popovers, selects, tooltips, dialogs

Popups use the `popup-motion` utility, and nothing else.

- **They grow from their trigger.** From Base UI's `--transform-origin`, from 97% and transparent,
  never from nothing. Dialogs have no trigger, so they grow from the centre.
- **They arrive in `--duration` and leave in `--duration-exit`.** Opacity on `--duration-fade` in,
  0.7 of it out. Every popup is quicker going than coming.
- **The backdrop only dims.** `bg-black/40` (60% in dark) fades in and out. No blur: the page stays
  legible, it just recedes.
- **Tooltips wait 150ms**, so passing over a control on the way somewhere doesn't flash one. A
  `TooltipProvider` shares the delay, so moving along a row of tooltips shows the next at once.
- **One surface for a menu bar and a navigation menu.** Moving from one trigger's menu to the next,
  the open surface travels and resizes instead of closing and opening, as a gliding indicator does:
  `--duration-glide` on `--ease-glide`, for Menubar's surface and NavigationMenu's panel alike. The
  new contents fade in under it.
- **Keyboard opens are instant.** The command palette, opened with ⌘K, appears without motion; its
  backdrop too.

### Drawers and toasts

Drawers and toasts travel further than a popup, so they take twice as long: 300ms on `--ease`. A
drawer closed by a button or Escape, and a toast leaving, take 0.7 of that, 210ms.

- **A drawer slides from its edge.** A bottom sheet rises from below; a side panel comes in from its
  side. Its backdrop fades with it, and lightens as the sheet is pulled down.
- **Gestures follow the finger exactly.** While a drawer or a toast is swiped, its transition is
  off and it tracks the pointer 1:1. Let go, it finishes at the pace of the release, not the
  default duration. A flick is enough to dismiss (about 0.11px per millisecond), whatever the
  distance. Past an edge, the drag slows rather than stops.
- **Toasts rise from below the stack**, 150% of their height, and leave the way they are swiped.
  Behind the front toast, each one is 5% smaller and peeks 10px out; their contents fade out until
  the stack expands on hover.

### Gliding indicators

One indicator travels between items to show what changed: the current tab (Tabs), the current
segment (ToggleGroup), the current page (Pagination), the sidebar's current row, the bottom nav
tile, the menu bar's hover, the OTP ring, a menu's radio dot, and, at the same speed, the shared
surface of a menu bar or navigation menu, a stepper's connector filling, and a Tour's popover and
spotlight moving to the next target.

- **One speed for all of them**: `--duration-glide` on `--ease-glide`. They move translate, width
  and height, never `left` or `top`.
- **They are built on `useGlide`** (`packages/ui/src/lib/glide.ts`) and its `glideMotion` classes,
  with no duration of their own on top.
  The hook measures the target, and marks the indicator `data-instant` before its first placement
  and when it comes back after having no target, so it never flies in from a stale place.
- **Only the indicator moves.** The items under it change ink on `--duration-fade`.

### Layout changes: heights, folds and columns

Animate a size only when nothing else can say it: a panel that opens and pushes the content down.

- **Collapsible, Accordion and the Reasoning panel** open and close their height over
  `--duration-glide` on `--ease-glide`, from Base UI's measured panel height. A tall panel
  collapsing in 150ms reads as a jump.
- **Sidebar** folds its width over `--duration`. Its inset page moves its margin with it.
- **Table groups** show their rows at once when opened, then fade them in, each dropping 4px, the
  first three 15ms apart. Closing is instant: the rows go as they were asked to.
- **A fitting Table** rearranges its columns as one beat of `--duration-glide`: a leaving cell
  fades and drifts 8px to its side while its neighbours close the gap; an entering one grows from
  90% a moment later; rows follow each other 30ms apart, three at most, so the table settles
  within 300ms.
- **A Graph tidying itself** moves every node and the camera together, twice `--duration` on
  `--ease-move`.

### Drag

Dragging is the person's own motion. The interface keeps up and stays out of the way.

- **The copy is lifted, not moved.** Sortable's copy under the pointer grows to 102% and takes its
  shadow as it is picked up, on `--duration`. It is placed by the pointer every frame, with no
  transition.
- **The others slide aside** with their own translate on `--duration`, opening a gap where the
  item will land.
- **Drop lands it.** Released, the copy glides into its place over 4/3 × `--duration` (200ms) and
  sets down to its size. Put back, everything glides home.
- **A drop zone takes the copy in.** Over a zone, the copy glides to the zone's middle and shrinks
  to fit 8px inside its edges; out again, it glides back under the pointer.
- **Autoscroll** near an edge runs at the same speed per millisecond at 60Hz and 120Hz.

### Springs

Springs are for things a finger holds, where the motion must carry on from the hand's speed. They
are written frame by frame in script, never as a CSS curve.

- **BottomNav's liquid mark.** Pressed, the mark swells past the capsule and lifts. Dragged, it
  trails the finger on a slightly under-damped spring (stiffness 420, damping 30), stretching along
  its path by its speed and squashing across it so it keeps its volume, rubber-banding past the
  ends. Let go, one spring a touch under critical damping (stiffness 320, damping 34) takes over
  from where it is and how fast it moves: it carries on to the item the finger was heading for,
  shrinks back and sets its lift down together, and ends on the pixel where it then rests. The
  shadow of its lift is drawn from its size each frame, never on a transition of its own.
- **Slider's `squash`.** A held thumb pinches wider and flatter, stretches as it moves, and springs
  round again with a small wobble when let go. Only for pointer drags; keyboard steps leave it
  alone.
- **Illustrations** follow the pointer on a spring, and change which part is chosen on a separate,
  long 700ms ease (below).

An overshoot curve, `--ease-pop`, is used for a few small, celebratory marks: a stepper's finished
check popping in, BottomNav's icon springing back after a tap (300ms, 2 × `--duration`). Keep it to
a mark a few pixels across.

### Streaming text

A reply streamed from a model arrives in bursts. Response shows it at an even pace instead.

- **Paced, a word at a time.** Every frame reveals text at the pace it has been arriving at (an
  average of the last bursts), plus a share of what is waiting, and never slower than 32 characters
  a second. When the stream ends, what is left is revealed quickly.
- **Each word comes into focus**, from transparent and at most 2px blurred to sharp, over 3.5 ×
  `--duration-fade` (525ms).
  The words don't rise: they are inline, and moving them would lay the line out every frame.
- **The log follows.** Conversation eases its view to the end each frame while the reply grows,
  stops when the reader scrolls up, and offers a round button to come back.
- **Thinking says so in words.** Reasoning's "Thinking…" label carries a soft 1.6s shimmer while it
  runs, and its panel closes itself when the thinking is done, on the glide.

### Loading

Something busy keeps moving for as long as it is busy. These are the only motions that loop in a
product interface, and they use keyframes.

- **Spinner** has eleven faces, all CSS, each 0.5 to 2.4 seconds a cycle. Turning faces (the ring,
  the orbit, the crescent) turn linearly; the others pulse, step or draw.
- **Skeleton** sweeps a soft highlight across its block every 1.6s on `--ease-move`.
- **Progress**, indeterminate, sweeps its bar every 1.4s on `--ease-move`.
- **A Graph's flowing edges** run their dashes linearly while the flow is on.

### Arrival and reveal

A page may arrive with a little ceremony, once, where nobody is waiting on it.

- **The docs home page** brings its hero in, in reading order: each piece fades in and rises 12px
  over 600ms, and comes into focus out of a deep blur over 1.6s. The headline starts, the lead
  follows at 400ms and the buttons at 800ms. The page below only fades in, from 1.4s, because
  moving or blurring that much at once would stutter. It waits for the fonts and the first paint,
  and never more than 1.2s.
- **A spec sheet's light** comes on over `--duration-reveal`.
- **A marketing page's entrance** uses the `ep-reveal` keyframes (`expressive.css`): a piece rises
  `--reveal-distance` (16px by default) as it fades in, over `--duration-reveal` on `--ease`, with
  delays written as fractions of `--duration-reveal` (`docs/marketing.md`). `ep-draw` draws a
  stroke in from `--len`, its dash length, the same way. Both are 0 under reduced motion, so the
  page is simply there.
- **One-off sequences may use keyframes.** A transition can't say "pop in past its size, then
  settle", so a stepper's marker (its check popping in, an error's shake, the next step settling
  as the line reaches it) runs keyframes once on `--ease-pop` or `--ease`, timed on `--duration`.
  Keep them within 300ms and to small marks.
- **A sticky SiteHeader** takes the page ground and a hairline as the page scrolls past, tied to
  the scroll position itself, not to a timer. Its mobile panel's links come in 30ms apart, four
  steps at most, rising 8px, so all of them are in within 300ms. Each link is usable at once.
- **Stagger never blocks a click.** A list may stagger in by 30ms an item, for four items at most.

### Decorative motion

Decoration moves slowly, answers the pointer at most, and stops when it is not seen.

- **Grain.** The page's grain is still. The `grain` utility and `Grain` flicker in five steps every
  0.8s, on a desktop only.
- **AsciiField** re-rolls its characters slowly at about 30 frames a second and brightens near the
  pointer. It pauses off screen.
- **Illustrations** answer the pointer: a spring follows where it is, and `--duration-settle`
  (700ms) on `--ease` settles which part is chosen, spreading from the pointer 30 to 60ms a part.
  A lit part fills fast (0.8 × `--duration-fade`, 120ms) and fades back over `--duration-settle`.
  Only ambient figures move without input, and only on screen.
- **The blueprint grid** lights a patch under a fine pointer, fading over `--duration-settle`.
- **The glow orb** breathes, 3.5% larger and back over 16 seconds. **Stars** twinkle in opacity
  over about six. Both loop on `--ease-move`.

## Distances and sizes

Motion that answers someone travels a little. These are the distances the library uses; stay
within them.

| What                                     | How far                         |
| ---------------------------------------- | ------------------------------- |
| A popup arriving or leaving              | From and to 97%                 |
| A face swapping in a control             | From 85%                        |
| A Sortable copy picked up                | To 102%                         |
| A pie slice marked                       | 4px out and 103%                |
| A row, a step's content, a link arriving | 4 to 8px                        |
| A fitting table's cell leaving           | Drifts 8px; enters from 90%     |
| A hero piece arriving                    | 12px                            |
| A drawer, a toast                        | Their own size, from off screen |

Nothing that someone uses all day grows past its size. A control's height and radius never change
in motion.

## Reduced motion

Reduced motion means less movement, not no change. Under `prefers-reduced-motion: reduce`,
`--duration`, `--duration-glide`, `--duration-exit`, `--duration-reveal` and `--duration-settle`
are 0, and `--duration-fade` stays. So, by kind:

| Kind                    | Under reduced motion                                                                                                                                                                   |
| ----------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Hover, press, focus     | Fills and inks still fade (`--duration-fade`); turns and draws happen at once                                                                                                          |
| Popups                  | Fade in place, no scale                                                                                                                                                                |
| Drawers, toasts         | Fade where they rest, leaving in 0.7 of the fade; no travel                                                                                                                            |
| Gliding indicators      | Jump to the new item; the ink still fades                                                                                                                                              |
| Heights, folds, columns | At once; Table groups' rows only fade in                                                                                                                                               |
| Drag                    | The copy is simply lifted; the others move aside at once; a drop lands at once                                                                                                         |
| Springs                 | None: BottomNav's lens moves without springs or swelling; Slider's squash is off; a tapped icon only changes ink                                                                       |
| Streaming text          | Still paced, so it doesn't jerk; words fade in without the blur; the log jumps to the end instead of easing                                                                            |
| Loading                 | Spinners (a loading toast's ring too), skeletons and indeterminate bars pulse their opacity gently instead of travelling                                                               |
| Text                    | Never pulses: for part of each beat it would fall below a readable contrast. Reasoning's shimmer stops, and "Thinking…" says it in words                                               |
| Arrival, reveal         | None: the page is there from its first paint (the docs home hero too)                                                                                                                  |
| Decoration              | Still: grain, AsciiField, the orb, the stars, the blueprint's light, the figures' motion (they still answer, landing at once)                                                          |
| Scrolling               | Carousels, the conversation, a Tour, a jump to a section and a table of contents keeping its entry in view jump instead of gliding. Nothing sets `scroll-behavior: smooth` on the page |

Script that animates reads the token, not the media query alone, from
`packages/ui/src/lib/motion.ts`: `cssDuration()` returns `--duration` in milliseconds as the
element sees it, 0 under reduced motion; `cssTime(name)` reads any time token the same way
(`--duration-glide`, `--duration-fade` …, calc() included); `cssEase(name)` returns a curve for an
animation's `easing`. Where a movement's time is 0, skip it, and fade on `--duration-fade` instead
if something would otherwise pop in or out.

One value can't be read: Recharts takes its timing as plain props, so `chartAnimation` (`@zonsh/ui/chart`)
writes 300ms and the `--ease` curve out, mirroring 2 × `--duration`. Recharts turns it off under
reduced motion itself. A figure (`lib/figure/kernel.ts`) has no DOM to read from either; it copies
`--duration-settle` and `--ease`.

## Phones and touch

A phone is held close, often on battery, and has no hover. What stays still there:

- **Hover.** Every hover effect is behind `@media (hover: hover)`. Anything that moves on hover (an
  expandable button's label) also needs a fine pointer.
- **Backdrops and decoration.** Grain, AsciiField, the glow orb and the blueprint's light move only
  on a desktop (a fine pointer, 768px or wider). On a phone they are a still picture.
- **Filters.** No continuous blur or filter animation on a phone. Response blurs new words only
  with a fine pointer on a wide screen; on a phone they fade. Modal backdrops never blur.
- **What the finger holds moves with it.** Drawers, toasts, BottomNav's mark and Sortable follow
  the finger 1:1, and a long press picks a Sortable item up.

## Doing it right

When a new part moves:

1. Ask why it moves. If the answer is not "where it came from", "what changed", "we heard you" or
   "so nothing jumps", leave it still.
2. Use the tokens: `--ease`, `--ease-glide`, `--ease-move`, and the durations or a factor of
   `--duration`. Never hand-type a curve or a time.
3. Colour and opacity on `--duration-fade`; movement on `--duration`. Then reduced motion works
   without a line of its own.
4. Popups: `popup-motion`. Gliding indicators: `useGlide` and `glideMotion`. Heights:
   `--duration-glide` on `--ease-glide`.
5. Leave quicker than you arrive (`--duration-exit`, or 0.7 of the time).
6. Answer an action within 300ms, delays included, on an ease-out.
7. Transitions for anything that can be interrupted. Keyframes only for loops, a one-off sequence
   on a small mark (a stepper's check), and a page's one entrance (`ep-reveal`).
8. Animate transform and opacity. Change size only where content must be pushed.
9. Nothing from the keyboard animates: mark it `data-instant`.
10. Hover only behind `(hover: hover)`; decorative motion only on a desktop.
11. Under reduced motion, check that nothing pops in or out, and that anything busy still pulses.
12. In script, read `cssDuration()`, `cssTime()` and `cssEase()`; skip the movement when it is 0.

## Do and don't

Do: let a popover grow from 97% at its trigger.

Don't: scale a popup from 0, or slide it in from far away.

Do: show a press as the material sinking: a darker fill, a deeper inset.

Don't: scale a button down when it is pressed, on a desktop. On a phone the phone parts give a
little under the finger, through `lib/press.ts`, never a scale of a component's own.

Do: fade a colour change on `--duration-fade`.

Don't: put a hover's colour on `--duration`, which reduced motion turns into a snap.

Do: glide the current tab's tile to the new tab over `--duration-glide`.

Don't: fade one tab out and the next in, or give each indicator a speed of its own.

Do: open the command palette at once from ⌘K.

Don't: animate what the keyboard does, because it is done a hundred times a day.

Do: close a dialog in 0.7 of the time it took to open.

Don't: let anything that answers an action run past 300ms.

Do: pulse a skeleton's opacity under reduced motion.

Don't: stop a loading indicator dead, or pulse text.

Do: keep a hero's grain and glow still on a phone.

Don't: animate a large blur or filter on a mobile page.

## Where we differ from Emil's skills

- **Scale on press only on a phone.** He scales pressed elements to 97%. On a desktop our
  materials show the press in the fill and the inset shadow, and the brand keeps control geometry
  fixed. On a phone, where the finger hides the fill, the phone parts give as he has it: 97% for a
  small target, 98.5% for a full-width row or card, as well as the shade.
- **One ease-out, and a softer one for glides.** His curves are a strong ease-out for UI and a
  strong ease-in-out for movement on screen. Our `--ease` is close to his ease-out, so we kept it
  rather than add a second, nearly identical curve. Our glides follow the pointer, so they ease out
  softly (`--ease-glide`). Moves the interface makes on its own use his ease-in-out (`--ease-move`).
- **Some keys still animate.** He never animates a keyboard action. We keep the digit roll and the
  OTP ring's glide on keys, because they show what changed. A held key carries the roll on from
  where it is instead of restarting it.
- **A stricter cap.** He allows 200–500ms for modals and drawers. We keep anything that answers an
  action within 300ms. Drawers glide over twice `--duration`, 300ms.
- **The sticky header keeps its hairline.** His Apple notes prefer a fading scroll edge to a
  divider. Our brand groups content with hairlines.
