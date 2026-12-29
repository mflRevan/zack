# App Bar

```tsx
import { AppBar, AppBarAction, AppBarSearch } from "@zonsh/ui";
import { PlusIcon } from "lucide-react";
import * as React from "react";

/**
 * A phone-sized screen for the demos: 390px wide, its content scrolling inside. The AppBar sticks
 * to the top of this scroller, as it would to the top of a phone's page.
 */
function Phone({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="relative mx-auto h-[600px] w-full max-w-[390px] overflow-hidden border border-field-edge">
      {/* Focusable, so the screen scrolls from the keyboard too. */}
      <div
        role="region"
        aria-label={label}
        tabIndex={0}
        data-slot="demo-phone-screen"
        className="h-full overflow-y-auto focus-ring"
      >
        {children}
      </div>
    </div>
  );
}

const notes = [
  { title: "Sourdough schedule", meta: "Feed the starter at 8, bake at 18:00", when: "Today" },
  { title: "Flat viewing questions", meta: "Heating costs, the bike room, notice period", when: "Today" },
  { title: "Reading list", meta: "The Overstory, Piranesi, A Swim in a Pond in the Rain", when: "Yesterday" },
  { title: "Allotment plan", meta: "Beans along the fence, squash in the far bed", when: "Mon" },
  { title: "Gift ideas", meta: "Linen apron for Jun, a fountain pen for Theo", when: "Sun" },
  { title: "Trip to Porto", meta: "Train from Lisbon 09:39, two nights in Ribeira", when: "Sat" },
  { title: "Running log", meta: "5 km easy on Tuesday, intervals on Thursday", when: "Fri" },
  { title: "Kitchen shelves", meta: "Measure the alcove: 84 cm wide, 30 deep", when: "Thu" },
  { title: "Spanish verbs", meta: "Ser and estar, with ten example sentences", when: "Wed" },
  { title: "Bike service", meta: "Brake pads, chain, the rear wheel is out of true", when: "Oct 12" },
  { title: "Book club, November", meta: "Tomorrow, and Tomorrow, and Tomorrow — at Ana's", when: "Oct 9" },
  { title: "Tax return", meta: "Receipts for the desk and the train pass", when: "Oct 2" },
];

/** Whether a row's words contain what was typed, ignoring case and the spaces around it. */
const matches = (query: string, ...fields: string[]) =>
  fields.join(" ").toLowerCase().includes(query.trim().toLowerCase());

function NoMatch({ children }: { children: React.ReactNode }) {
  return (
    <p className="px-4 py-8 text-center text-13 text-muted-foreground" aria-live="polite">
      {children}
    </p>
  );
}

function NoteRows({ query }: { query: string }) {
  const shown = notes.filter((note) => matches(query, note.title, note.meta));
  if (!shown.length) return <NoMatch>No notes match “{query.trim()}”.</NoMatch>;
  return (
    <ul className="px-4 pb-8">
      {shown.map((note) => (
        <li key={note.title} className="border-t border-border/60 py-3.5 first:border-t-0">
          <div className="flex items-baseline justify-between gap-3">
            <p className="truncate text-15 text-foreground">{note.title}</p>
            <span className="shrink-0 font-mono text-11 text-muted-foreground">{note.when}</span>
          </div>
          <p className="mt-0.5 truncate text-13 text-muted-foreground">{note.meta}</p>
        </li>
      ))}
    </ul>
  );
}

export function Basic() {
  const [query, setQuery] = React.useState("");
  return (
    <Phone label="Notes screen">
      <AppBar
        title="Notes"
        largeTitle
        actions={<AppBarAction icon={<PlusIcon />} label="New note" />}
        search={<AppBarSearch value={query} onChange={(event) => setQuery(event.target.value)} />}
      />
      <NoteRows query={query} />
    </Phone>
  );
}
```

The top of a phone screen: what you can go back to at the start, the screen's title in the middle, and up to three actions at the end. It sticks to the top of whatever scrolls, clear of the status bar and the rounded corners of the screen (the safe-area insets). At the top it is part of the page; as soon as the content runs under it, it takes the page ground and, once the title has gone under, a hairline — tied to the scroll position itself, as a scrolled `SiteHeader` is, never to a timer.

With `largeTitle` the title starts large under the bar, in Licht, and the bar's own small title fades in as the large one goes under it. `search` puts a field under the title that scrolls away with it. The field reports what is typed through `onChange`, and the screen filters its own list: the demo above filters its notes as you type. Once there is text, a round clear button empties the field and keeps the keyboard up.

Every button in the bar answers a finger the moment it lands: the ghost material sinks at once rather than once the browser is sure the touch is not a scroll, and lets go if the finger moves.

## When to use

- The top of every phone screen in an app: a list's top level with `largeTitle` (Inbox, Notes, Library), a screen pushed from it with `AppBarBack` and the title in the bar.
- A desktop page or a marketing site: `SiteHeader`. In an app shell on a wide screen, the `Sidebar` and the page's own heading.
- Switching between top-level places: a `BottomNav` at the bottom, never tabs in the bar.

## Usage

```tsx
import { AppBar, AppBarAction, AppBarBack, AppBarSearch } from "@zonsh/ui";
import { PlusIcon } from "lucide-react";

<main className="h-dvh overflow-y-auto">
  <AppBar
    title="Notes"
    largeTitle
    actions={<AppBarAction icon={<PlusIcon />} label="New note" />}
    search={<AppBarSearch value={query} onChange={(e) => setQuery(e.target.value)} />}
  />
  …the list…
</main>;
```

Put the bar first in the element that scrolls (or the page), beside the content, not in a wrapper of its own: it renders the sticky bar and, with `largeTitle`, the large title after it, so the bar stays while the title scrolls away. It follows the nearest scrolling ancestor, or the window. The safe areas need `viewport-fit=cover` in the viewport meta.

## Examples

### A pushed screen

`AppBarBack` with the previous screen's title beside the chevron ("Notes"); its name reads "Back to Notes". The title is in the bar from the start, and the hairline comes in as the text scrolls under it.

```tsx
import { AppBar, AppBarAction, AppBarBack, Text } from "@zonsh/ui";
import { EllipsisIcon, ShareIcon } from "lucide-react";
import * as React from "react";

// Phone: as in the first example on this page that uses them.

export function Detail() {
  return (
    <Phone label="Note screen">
      <AppBar
        title="Sourdough schedule"
        back={<AppBarBack>Notes</AppBarBack>}
        actions={
          <>
            <AppBarAction icon={<ShareIcon />} label="Share" />
            <AppBarAction icon={<EllipsisIcon />} label="More" />
          </>
        }
      />
      <div className="flex flex-col gap-4 px-5 pt-4 pb-10">
        {[
          "Feed the starter at 8 in the morning: 50 g flour, 50 g water, and leave it by the radiator.",
          "Mix the dough at noon — 500 g flour, 350 g water, 100 g starter — and rest it for an hour before the salt.",
          "Four sets of stretch and fold, half an hour apart. Then let it rise until it has grown by half.",
          "Shape it, put it in the banneton and into the fridge overnight, or for two hours if baking today.",
          "Bake at 250 °C in the cast-iron pot: 20 minutes with the lid on, 25 without, until it sounds hollow.",
          "Let it cool for an hour before cutting, however good it smells.",
          "Next time: try 10% rye, and a little less water if the kitchen is warm.",
        ].map((line) => (
          <Text key={line} size="sm">
            {line}
          </Text>
        ))}
      </div>
    </Phone>
  );
}
```

### Search in the bar

Without `largeTitle`, `search` sits in the bar itself, under the title, and stays: for a screen that is mostly a search. `AppBarBack` with no children is the chevron alone, named "Back".

```tsx
import { AppBar, AppBarAction, AppBarBack, AppBarSearch } from "@zonsh/ui";
import { SlidersHorizontalIcon } from "lucide-react";
import * as React from "react";

// Phone, matches, NoMatch: as in the first example on this page that uses them.

const ceramics = [
  ["Speckled mug, 350 ml", "€24"],
  ["Shallow bowl, oat glaze", "€32"],
  ["Serving plate, 28 cm", "€48"],
  ["Bud vase, celadon", "€18"],
  ["Teapot, 1 litre", "€64"],
  ["Pasta bowls, set of two", "€44"],
  ["Butter dish with lid", "€29"],
  ["Espresso cups, set of four", "€38"],
  ["Pitcher, 600 ml", "€36"],
  ["Salad bowl, 30 cm", "€58"],
] as const;

export function Filters() {
  const [query, setQuery] = React.useState("");
  const shown = ceramics.filter(([title]) => matches(query, title));
  return (
    <Phone label="Shop screen">
      <AppBar
        title="Ceramics"
        back={<AppBarBack />}
        actions={<AppBarAction icon={<SlidersHorizontalIcon />} label="Filter" />}
        search={
          <AppBarSearch
            placeholder="Search ceramics"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        }
      />
      {shown.length === 0 && <NoMatch>Nothing in ceramics matches “{query.trim()}”.</NoMatch>}
      <ul className="px-4 pb-8">
        {shown.map(([title, price]) => (
          <li
            key={title}
            className="flex items-baseline justify-between gap-3 border-t border-border/60 py-3.5 first:border-t-0"
          >
            <span className="truncate text-15">{title}</span>
            <span className="font-mono text-13 text-muted-foreground tabular-nums">{price}</span>
          </li>
        ))}
      </ul>
    </Phone>
  );
}
```

### Router links

`AppBarBack` takes `href` for a plain link, or the router's link as `render`:

```tsx
import { Link } from "react-router";

<AppBar title="Sourdough schedule" back={<AppBarBack render={<Link to="/notes" />}>Notes</AppBarBack>} />;
```

## Props

### AppBar

| Prop           | Type                         | Default | Notes                                                                                                 |
| -------------- | ---------------------------- | ------- | ----------------------------------------------------------------------------------------------------- |
| `title`        | `ReactNode`                  | —       | The screen's name, one short line. Its heading.                                                       |
| `largeTitle`   | `boolean`                    | `false` | The title large under the bar, folding into it as the content scrolls. For a screen's top level.      |
| `back`         | `ReactNode`                  | —       | The leading control: an `AppBarBack`, or one `AppBarAction`.                                          |
| `actions`      | `ReactNode`                  | —       | One to three `AppBarAction`s, or a text `Button` ("Done").                                            |
| `search`       | `ReactNode`                  | —       | An `AppBarSearch` under the title: under the large title it scrolls away with it; otherwise it stays. |
| `headingLevel` | `1 \| 2 \| 3 \| 4 \| 5 \| 6` | `1`     | The title's heading level.                                                                            |
| `scrolled`     | `boolean`                    | —       | Force the scrolled look (ground, hairline, small title) on or off instead of following the scroll.    |
| `ref`          | `Ref<HTMLElement>`           | —       | The `<header>`.                                                                                       |

Every other prop goes to the `<header>`.

### AppBarBack

| Prop       | Type                      | Default | Notes                                                                         |
| ---------- | ------------------------- | ------- | ----------------------------------------------------------------------------- |
| `children` | `ReactNode`               | —       | The previous screen's title beside the chevron. Without it, the chevron only. |
| `href`     | `string`                  | —       | Renders an `<a>`.                                                             |
| `render`   | `ReactElement`            | —       | A router link.                                                                |
| `labels`   | `Partial<AppBarMessages>` | —       | `back` ("Back") and `backTo(title)` ("Back to Notes"), its name.              |

Every other prop goes to the `Button`.

### AppBarAction

| Prop    | Type        | Default | Notes                               |
| ------- | ----------- | ------- | ----------------------------------- |
| `icon`  | `ReactNode` | —       | A lucide icon, drawn at 20px.       |
| `label` | `string`    | —       | What it does, read aloud. Required. |

Every other prop goes to the round ghost `Button`.

### AppBarSearch

| Prop             | Type                      | Default | Notes                                                                                  |
| ---------------- | ------------------------- | ------- | -------------------------------------------------------------------------------------- |
| `labels`         | `Partial<AppBarMessages>` | —       | `search`: the placeholder and name; `clear`: the clear button's name ("Clear search"). |
| `groupClassName` | `string`                  | —       | Classes for the field around the input.                                                |

Every other prop goes to the `<input type="search">`: `value` or `defaultValue`, `onChange`, `placeholder`. The clear button calls `onChange` with an empty value, as typing would, so a controlled field empties too.

## Brand rules

- **Do** keep the bar to a back button, a title and at most three actions, icons people know. Anything more goes behind one "More" action in a `Menu` or an `ActionSheet`.
- **Do** name the large title as the screen's place, one or two words, in Licht; the bar never takes a logo or a colour.
- **Don't** draw a fill, a shadow or a blur on it: it is the page ground behind a hairline, and only once something runs under it.
- **Don't** put a primary button in the bar. A screen's one main action is a `BottomNavAction`, or a text "Done" or "Save" as a ghost `Button` in `actions`.

## Accessibility

- A `<header>` with the title as a heading (`h1` by default). With `largeTitle` the large title is the heading and the bar's small copy is hidden from screen readers, so the title is read once.
- `AppBarBack` is named "Back", or "Back to Notes" when it shows the previous title; its chevron mirrors right to left. Each `AppBarAction` is named by its `label`.
- `AppBarSearch` is a search field named by its placeholder, at 16px so a phone does not zoom in, with the keyboard's Search key. Its clear button is named "Clear search" and leaves focus in the field.
- Round 36px buttons take a 44px tap area on a touch screen; focus shows the 2px outline.
- In forced colours the scrolled hairline is drawn in `CanvasText`.

### Keyboard

| Key             | What it does                                                    |
| --------------- | --------------------------------------------------------------- |
| Tab / Shift+Tab | Moves through the back button, the actions and the search field |
| Enter / Space   | Presses the focused button, or follows the back link            |
| Escape          | In the search field: empties it; on an empty field, leaves it   |

---

- Import: `import { AppBar, AppBarBack, AppBarAction, AppBarSearch } from "@zonsh/ui"`
- Source: `packages/ui/src/components/app-bar.tsx`
