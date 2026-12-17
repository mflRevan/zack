# Pull to Refresh

```tsx
import { AppBar, PullToRefresh } from "@zonsh/ui";
import * as React from "react";

/** A phone-sized screen: the PullToRefresh inside it is the scroller. */
function Phone({ children }: { children: React.ReactNode }) {
  return (
    <div className="relative mx-auto h-[600px] w-full max-w-[390px] overflow-hidden border border-field-edge">
      {children}
    </div>
  );
}

const episodes = [
  { title: "Why bread goes stale", show: "The Kitchen Science Hour", length: "38 min" },
  { title: "Mapping the tide pools", show: "Field Notes", length: "52 min" },
  { title: "A short history of the pencil", show: "Small Things", length: "27 min" },
  { title: "Learning to sail at forty", show: "Second Starts", length: "44 min" },
  { title: "The night train to Vienna", show: "Slow Travel", length: "61 min" },
  { title: "How bees decide where to live", show: "Field Notes", length: "35 min" },
  { title: "Repairing a sweater", show: "Small Things", length: "22 min" },
  { title: "The first violin lesson", show: "Second Starts", length: "41 min" },
];

const newer = [
  { title: "What makes a good knife", show: "The Kitchen Science Hour", length: "33 min" },
  { title: "Walking the Camino in winter", show: "Slow Travel", length: "57 min" },
];

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function Episodes({ rows }: { rows: typeof episodes }) {
  return (
    <ul className="px-4 pb-8">
      {rows.map((e) => (
        <li key={e.title} className="border-t border-border/60 py-3.5 first:border-t-0">
          <p className="truncate text-15 text-foreground">{e.title}</p>
          <p className="mt-0.5 flex justify-between gap-3 text-13 text-muted-foreground">
            <span className="truncate">{e.show}</span>
            <span className="shrink-0 font-mono text-11">{e.length}</span>
          </p>
        </li>
      ))}
    </ul>
  );
}

export function Basic() {
  const [rows, setRows] = React.useState(episodes);
  const refresh = async () => {
    await wait(1200);
    setRows((list) => {
      const next = newer.find((n) => !list.includes(n));
      return next ? [next, ...list] : list;
    });
  };
  return (
    <Phone>
      <PullToRefresh
        onRefresh={refresh}
        className="h-full"
        header={<AppBar title="Episodes" largeTitle />}
        role="region"
        aria-label="Episodes screen"
      >
        <Episodes rows={rows} />
      </PullToRefresh>
    </Phone>
  );
}
```

A list that fetches what is new when it is pulled down past its top. The list follows the finger, giving less the further it goes: the 64px threshold takes a pull of about 160px, and it never runs away with the finger. Above it, a thin ring fills as the pull nears the threshold and turns to the foreground ink once it is enough. Let go there, and the list rests 64px down with the `Spinner` turning until the promise `onRefresh` returns settles; let go short, and it springs back over 300ms.

It is the scroll container itself (`overflow-y: auto`, `overscroll-behavior: contain`): give it a height. A pull only starts at the very top and only downwards; a list scrolled down scrolls back up first, and a sideways move is left alone.

## When to use

- Feeds and inboxes on a phone that people check for something new: mail, a podcast's episodes, a delivery's status.
- A list that updates on its own (live data, a socket): no pull, which would promise something that is not needed.
- A desktop page: a visible Refresh button, or nothing at all if it refreshes by itself. The pull answers a finger by default (`pointer="touch"`).

## Usage

```tsx
import { AppBar, PullToRefresh } from "@zonsh/ui";

<PullToRefresh
  className="h-dvh"
  header={<AppBar title="Episodes" largeTitle />}
  onRefresh={() => queryClient.refetchQueries({ queryKey: ["episodes"] })}
>
  <EpisodeList />
</PullToRefresh>;
```

`header` stays put inside the same scroller while the list moves: an `AppBar` keeps sticking at the top, and the indicator opens between it and the list.

## Examples

### With a mouse too

`pointer="any"` lets a mouse or a pen drag the list down at its top as well — a kiosk, a tablet with a trackpad, a panel that imitates a phone.

```tsx
import { PullToRefresh } from "@zonsh/ui";
import * as React from "react";

// wait: as in the first example on this page that uses them.

export function AnyPointer() {
  const [count, setCount] = React.useState(0);
  return (
    <div className="mx-auto h-80 w-full max-w-md overflow-hidden surface-container">
      <PullToRefresh
        pointer="any"
        onRefresh={async () => {
          await wait(900);
          setCount((n) => n + 1);
        }}
        className="h-full"
        role="region"
        aria-label="Build log"
      >
        <div className="px-5 py-4">
          <p className="font-mono text-12 text-muted-foreground">
            {count === 0 ? "Pull down with the mouse to check again." : `Checked ${count} ${count === 1 ? "time" : "times"}.`}
          </p>
          <ul className="mt-3 font-mono text-12">
            {["build #412 passed", "build #411 passed", "build #410 failed: lint", "build #409 passed"].map((line) => (
              <li key={line} className="border-t border-border/60 py-2">
                {line}
              </li>
            ))}
          </ul>
        </div>
      </PullToRefresh>
    </div>
  );
}
```

## Props

| Prop        | Type                                | Default   | Notes                                                                                           |
| ----------- | ----------------------------------- | --------- | ----------------------------------------------------------------------------------------------- |
| `onRefresh` | `() => Promise<unknown> \| void`    | —         | Fetches what is new; the spinner stays until the promise settles. Required.                     |
| `threshold` | `number`                            | `64`      | How far, after resistance, the list must be pulled (px).                                        |
| `pointer`   | `"touch" \| "any"`                  | `"touch"` | Which pointers can pull: fingers only, or a mouse and pen too.                                  |
| `disabled`  | `boolean`                           | `false`   | No pull and no button: offline, or nothing to refresh.                                          |
| `header`    | `ReactNode`                         | —         | Content above the list that stays put while it is pulled: an `AppBar`.                          |
| `labels`    | `Partial<PullToRefreshMessages>`    | —         | `refresh` (the button), `refreshing` and `refreshed` (what is read as it starts and ends).      |
| `ref`       | `Ref<HTMLDivElement>`               | —         | The scroller.                                                                                   |

Every other prop goes to the scrolling `<div>`; give it `role="region"` and an `aria-label` when it is the screen's main list.

## Motion

- While pulled, the list follows the finger with no transition; let go, it rests at the threshold or springs back over 2 × `--duration` on `--ease`.
- The ring fills with the pull, not with time, and the spinner turns only while refreshing. Under reduced motion the list jumps to where it rests, and the spinner pulses instead of turning.
- A pull cancels the browser's own bounce and pull-to-reload at the top of the list, nowhere else.

## Brand rules

- **Do** refresh quickly and say nothing more than the list does: new rows appear at the top.
- **Don't** add a message, a logo or a coloured spinner to the indicator; the ring and the `Spinner` in the muted ink are the whole of it.
- **Don't** wrap a list that already refreshes itself, or a page without a list.

## Accessibility

- A pull is never the only way: a Refresh button sits at the top of the list, out of sight until it is focused, and runs the same `onRefresh`. While refreshing it is marked busy and a second press does nothing.
- "Refreshing" and "Up to date" are read in a polite live region, and the list is `aria-busy` while it refreshes.
- The indicator is decoration and hidden from screen readers.

### Keyboard

| Key             | What it does                                                      |
| --------------- | ----------------------------------------------------------------- |
| Tab             | Reaches the Refresh button at the top of the list, shown on focus |
| Enter / Space   | On the Refresh button, refreshes                                  |
| Arrow keys      | Scroll the list as ever, once it has focus                        |

---

- Import: `import { PullToRefresh } from "@zonsh/ui"`
- Source: `packages/ui/src/components/pull-to-refresh.tsx`
