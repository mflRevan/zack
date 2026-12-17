# Spinner

```tsx
import { Eyebrow, SPINNER_VARIANTS, Spinner } from "@zonsh/ui";

export function Basic() {
  return (
    // Columns by the room the example has, not the screen, so the names never run together.
    <div className="@container w-full max-w-3xl">
      <ul className="m-0 grid list-none grid-cols-2 gap-x-6 gap-y-10 p-0 @2xs:grid-cols-3 @md:grid-cols-4 @xl:grid-cols-6">
        {SPINNER_VARIANTS.map((variant) => (
          <li key={variant} className="flex flex-col items-center gap-4">
            <Spinner variant={variant} size="lg" label={`Loading (${variant})`} />
            <Eyebrow as="span">{variant}</Eyebrow>
          </li>
        ))}
      </ul>
    </div>
  );
}
```

An indeterminate loading indicator with `role="status"` and a name, in the current text colour. CSS only: no timers, the same on the server, transform and opacity. Under reduced motion each face holds a "busy" pose and breathes in opacity.

## Usage

```tsx
import { Spinner } from "@zonsh/ui";

<Spinner label="Sending message" />
<Spinner variant="dots" size="sm" label="Saving draft" />
```

- `label` — say what is loading: "Sending message".
- `variant` — the face; `ring` by default.
- `size` — `sm` 12px, `default` 16px, `lg` 20px.

| Face       | What it does (still: under reduced motion)               |
| ---------- | -------------------------------------------------------- |
| `ring`     | A lucide `LoaderCircle`, once a second. The default.     |
| `arc`      | An arc growing and shrinking as it turns, over a track.  |
| `dots`     | Three dots lifting in turn. Still: an ellipsis.          |
| `bars`     | Four bars rising and falling, an equaliser.              |
| `pulse`    | A ring widening from a dot. Still: a target.             |
| `orbit`    | A dot circling a hairline orbit.                         |
| `grid`     | A 3×3 grid, a wave from the top-left.                    |
| `cursor`   | A blinking block cursor. Still: a solid block.           |
| `ascii`    | `\| / − \` in Licht Mono. Still: `…`.                    |
| `brackets` | The logo's brackets opening and closing. Still: the mark. |
| `crescent` | A moon waxing and waning, tilted 14°. Still: the crescent. |

## When to use

- A short wait of unknown length: sending, saving, syncing.
- `ring` in controls and copy; `dots` where it is too busy. `arc`, `bars`, `pulse`, `orbit`, `grid` in panels and fetching cards.
- `cursor` and `ascii` beside mono labels: status lines, logs.
- `brackets` and `crescent` for brand moments (a splash, a first load). One per view.
- Known progress: `Progress`. Known layout of the coming content: `Skeleton`.

## Examples

### Sizes

Every face at `sm`, `default` (the icon size inside buttons) and `lg`.

```tsx
import { Eyebrow, SPINNER_VARIANTS, Spinner } from "@zonsh/ui";
import * as React from "react";

export function Sizes() {
  return (
    // The size columns give way to the names in a narrow frame.
    <div className="grid grid-cols-[auto_repeat(3,minmax(min-content,4.5rem))] items-center gap-x-2 gap-y-5">
      <span />
      {(["sm", "default", "lg"] as const).map((size) => (
        <Eyebrow key={size} as="span" className="text-center">
          {size}
        </Eyebrow>
      ))}
      {SPINNER_VARIANTS.map((variant) => (
        <React.Fragment key={variant}>
          <Eyebrow as="span" className="pr-4">
            {variant}
          </Eyebrow>
          {(["sm", "default", "lg"] as const).map((size) => (
            <span key={size} className="flex justify-center">
              <Spinner variant={variant} size={size} label={`Loading (${variant}, ${size})`} />
            </span>
          ))}
        </React.Fragment>
      ))}
    </div>
  );
}
```

### In a button

Use Button's `loading` first ("Send message"): the ring takes the icon's place or covers the label, the width holds, the button is `aria-busy` and inert. For another face ("Save draft"): hide the label with `invisible`, lay the spinner over it `absolute` in a `relative` button, set `aria-busy` and ignore repeat clicks.

```tsx
import { Button, Spinner } from "@zonsh/ui";
import { SendIcon } from "lucide-react";
import * as React from "react";

/** One pending flag per button: each button loads on its own. */
function usePending(ms = 2000) {
  const [pending, setPending] = React.useState(false);
  const timer = React.useRef<number | undefined>(undefined);
  React.useEffect(() => () => window.clearTimeout(timer.current), []);
  const start = () => {
    if (pending) return;
    setPending(true);
    timer.current = window.setTimeout(() => setPending(false), ms);
  };
  return [pending, start] as const;
}

export function InButton() {
  const [sending, send] = usePending();
  const [saving, save] = usePending();

  return (
    <div className="flex flex-wrap items-center gap-3">
      <Button onClick={send} loading={sending} loadingLabel="Sending message">
        <SendIcon className="rtl:-scale-x-100" />
        Send message
      </Button>
      <Button variant="secondary" onClick={save} aria-busy={saving} className="relative">
        <span className={saving ? "invisible" : undefined}>Save draft</span>
        {saving && <Spinner variant="dots" label="Saving draft" className="absolute" />}
      </Button>
    </div>
  );
}
```

### Inline status

```tsx
import { Spinner } from "@zonsh/ui";

export function Inline() {
  return (
    <div className="flex flex-col gap-3">
      <p className="m-0 flex items-center gap-2 font-mono text-xs text-muted-foreground">
        <Spinner variant="ascii" size="sm" label="Syncing" />
        Syncing photos from your phone
      </p>
      <p className="m-0 flex items-center gap-2 font-mono text-xs text-muted-foreground">
        <Spinner variant="cursor" size="sm" label="Running build" />
        Building the site
      </p>
      <p className="m-0 flex items-center gap-2 text-sm text-muted-foreground">
        <Spinner variant="arc" size="sm" label="Checking availability" />
        Checking the calendar for a free slot
      </p>
    </div>
  );
}
```

### Scaled up

Brand faces for a splash, sized with a class; the drawing scales with the box.

```tsx
import { Eyebrow, Spinner } from "@zonsh/ui";

export function Brand() {
  return (
    <div className="flex flex-wrap items-center gap-16">
      <div className="flex flex-col items-center gap-4">
        <Spinner variant="brackets" size="lg" label="Loading zon" className="size-12" />
        <Eyebrow as="span">brackets</Eyebrow>
      </div>
      <div className="flex flex-col items-center gap-4">
        <Spinner variant="crescent" size="lg" label="Loading" className="size-12" />
        <Eyebrow as="span">crescent</Eyebrow>
      </div>
    </div>
  );
}
```

## Motion

- Durations: `ring` 1s, `ascii` 0.52s, `dots` and `bars` 1s, `orbit` and `grid` 1.2s, `arc`, `pulse` and `brackets` 1.6s, `crescent` 2.4s — all looping.
- `brackets` uses the logo's geometry and `--ease`; each half moves 3/24 of the box outward and back.
- `crescent` slides a masked shadow along the mark's 14° axis; a hairline keeps the new moon visible. At rest the shadow matches the mark's cut.
- Keyframes: `styles/parts/feedback.css`. Each part's resting style is its reduced-motion pose, where the spinner fades between 100% and 55% every 0.8s.

## Props

| Prop      | Type                                                                                                                     | Default     |
| --------- | ------------------------------------------------------------------------------------------------------------------------ | ----------- |
| `variant` | `"ring" \| "arc" \| "dots" \| "bars" \| "pulse" \| "orbit" \| "grid" \| "cursor" \| "ascii" \| "brackets" \| "crescent"` | `"ring"`    |
| `size`    | `"sm" \| "default" \| "lg"`                                                                                              | `"default"` |
| `label`   | `string` — the accessible name                                                                                           | `"Loading"` |

Other `<span>` props are forwarded. `SPINNER_VARIANTS` lists every face in gallery order. Data attributes: `data-slot="spinner"`, `data-variant`, `data-size`. Without a `label`, the status reads `messages.spinner.loading`.

## Brand rules

- **Do** keep the spinner in the current ink; never colour it.
- **Do** keep a button's width while it shows a spinner.
- **Do** pick one face per product surface; mixed faces on one screen read as noise.
- **Don't** use braille or box-drawing frames for ASCII: they are not in the Licht Mono subset and fall back to another face.
- **Don't** put a spinner over a whole page; show skeletons for the content.
- **Don't** use `brackets` as the logo. The logo is `Logo` / `LogoMark`.
- **Don't** add a second motion (pulse, glow) alongside it.

## Accessibility

- `role="status"` with `aria-label` from `label`. Say what is loading: "Sending message", not "Loading".
- Remove it when the work ends and confirm the result in text (a toast, the updated content).
- The drawing is `aria-hidden`. Under reduced motion every face stands still and only its opacity breathes.

---

- Import: `import { Spinner } from "@zonsh/ui"`
- Source: `packages/ui/src/components/spinner.tsx`
