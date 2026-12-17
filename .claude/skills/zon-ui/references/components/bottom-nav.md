# Bottom Nav

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading } from "@zonsh/ui";
import { HouseIcon, LibraryIcon, SearchIcon, UserIcon } from "lucide-react";
import * as React from "react";

/**
 * A phone-sized screen for the demos: 390px wide, its content scrolling inside, and the bar
 * pinned to its bottom with `position="absolute"`. The content keeps the bar's height free, and a
 * floating capsule's gaps too.
 */
function Phone({
  label,
  children,
  nav,
  floating = false,
}: {
  label: string;
  children: React.ReactNode;
  nav: React.ReactNode;
  floating?: boolean;
}) {
  return (
    <div className="relative mx-auto h-[600px] w-full max-w-[390px] overflow-hidden border border-field-edge">
      {/* Focusable, so the screen scrolls from the keyboard too. */}
      <div
        role="region"
        aria-label={label}
        tabIndex={0}
        data-slot="demo-phone-screen"
        className={
          floating
            ? "h-full overflow-y-auto px-5 pt-8 pb-[calc(var(--bottom-nav-bar)+40px)] focus-ring"
            : "h-full overflow-y-auto px-5 pt-8 pb-[calc(var(--bottom-nav-bar)+1px)] focus-ring"
        }
      >
        {children}
      </div>
      {nav}
    </div>
  );
}

function Rows({ rows }: { rows: { title: string; meta: string }[] }) {
  return (
    <ul className="mt-6">
      {rows.map((row) => (
        <li key={row.title} className="border-t border-border/60 py-4 last:border-b">
          <p className="text-[15px] leading-snug text-foreground">{row.title}</p>
          <p className="mt-1 font-mono text-xs text-muted-foreground">{row.meta}</p>
        </li>
      ))}
    </ul>
  );
}

const screens: Record<string, { eyebrow: string; title: string; rows: { title: string; meta: string }[] }> = {
  home: {
    eyebrow: "Continue reading",
    title: "Good evening",
    rows: [
      { title: "The Overstory", meta: "Chapter 14 · 62%" },
      { title: "A Field Guide to Getting Lost", meta: "Essay 3 · 18%" },
      { title: "Braiding Sweetgrass", meta: "Chapter 2 · 9%" },
    ],
  },
  search: {
    eyebrow: "Search",
    title: "Find a book",
    rows: [
      { title: "Recently searched: Ursula K. Le Guin", meta: "12 results" },
      { title: "Recently searched: tide pools", meta: "4 results" },
    ],
  },
  library: {
    eyebrow: "Library",
    title: "Your shelves",
    rows: [
      { title: "Reading", meta: "3 books" },
      { title: "Want to read", meta: "17 books" },
      { title: "Finished this year", meta: "9 books" },
    ],
  },
  account: {
    eyebrow: "Account",
    title: "Mara Okafor",
    rows: [
      { title: "Reading goal", meta: "12 books in 2026" },
      { title: "Downloads", meta: "On this phone only" },
    ],
  },
};

export function Basic() {
  const [value, setValue] = React.useState("home");
  const screen = screens[value]!;
  return (
    <Phone
      label="Reading app screen"
      nav={
        <BottomNav position="absolute" aria-label="Reading app" value={value} onValueChange={setValue}>
          <BottomNavItem value="home" icon={<HouseIcon />} label="Home" />
          <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
          <BottomNavItem value="library" icon={<LibraryIcon />} label="Library" />
          <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
        </BottomNav>
      }
    >
      <Eyebrow>{screen.eyebrow}</Eyebrow>
      <Heading level={3} className="mt-2">
        {screen.title}
      </Heading>
      <Rows rows={screen.rows} />
    </Phone>
  );
}
```

The places of a phone app, fixed to the bottom of the screen above the home indicator. Each item is an icon alone, its label read by screen readers. The current item is in the foreground ink, the rest muted; its mark glides to the item you pick in 240ms (`--duration-glide`), and a tap answers on touch-down — the icon presses in and springs back. Two variants, either one can be frosted:

- **`bar`** (default): full width on the page ground behind a hairline, 22px icons; a 32px, 2px rule marks the current place.
- **`capsule`**: floats over the page, up to 28rem wide; the current item sits on a pill in the secondary button's material. It can take one round primary `action`.

## Usage

```tsx
import { BottomNav, BottomNavItem } from "@zonsh/ui";
import { HouseIcon, LibraryIcon, SearchIcon, UserIcon } from "lucide-react";

const [view, setView] = React.useState("home");

<main className="pb-(--bottom-nav-h)">…</main>

<BottomNav value={view} onValueChange={setView}>
  <BottomNavItem value="home" icon={<HouseIcon />} label="Home" />
  <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
  <BottomNavItem value="library" icon={<LibraryIcon />} label="Library" />
  <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
</BottomNav>
```

The props you'll reach for: `value` / `onValueChange`, `variant`, and `icon` + `label` on each item.

The bar is `position: fixed` and sets `--bottom-nav-h` on the root to its height (safe area included; `0px` while hidden). Reserve it with `pb-(--bottom-nav-h)`, `scroll-pb` or a sticky footer's `bottom-(--bottom-nav-h)`. The root's `scroll-padding-bottom` follows it, so a field focused by Tab scrolls above the bar, and `Toaster` lifts its toasts over it. The safe area needs `viewport-fit=cover` in the viewport meta.

## When to use

- Three to five top-level places people switch between all day (Home, Search, Library, Account), each one short word.
- More places, or ones visited now and then: a `Sidebar`, whose mobile sheet holds the rest — see [With a sidebar](#with-a-sidebar).
- Views of one thing (a project's Overview, Activity, Settings): `Tabs`. A bottom nav changes where you are; tabs change what you see.
- An action is never an item. The one thing people make all day can be a capsule's `action`; Log out or Share is a `Button` on the page.
- It is hidden from `md` up: give the same places to a `Sidebar` or `SiteHeader` there.

## Examples

### Capsule

Floats 16px above the bottom edge or the home indicator; the page around it stays touchable.

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading } from "@zonsh/ui";
import { HouseIcon, LibraryIcon, SearchIcon, UserIcon } from "lucide-react";
import * as React from "react";

// Phone, Rows, screens: as in the first example on this page that uses them.

export function Capsule() {
  const [value, setValue] = React.useState("home");
  const screen = screens[value]!;
  return (
    <Phone
      floating
      label="Reading app screen, capsule"
      nav={
        <BottomNav
          variant="capsule"
          position="absolute"
          aria-label="Reading app"
          value={value}
          onValueChange={setValue}
        >
          <BottomNavItem value="home" icon={<HouseIcon />} label="Home" />
          <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
          <BottomNavItem value="library" icon={<LibraryIcon />} label="Library" />
          <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
        </BottomNav>
      }
    >
      <Eyebrow>{screen.eyebrow}</Eyebrow>
      <Heading level={3} className="mt-2">
        {screen.title}
      </Heading>
      <Rows rows={screen.rows} />
    </Phone>
  );
}
```

### Capsule and action

`action` puts one `BottomNavAction` — a round icon-only primary named by `label` — beside the capsule, for the screen's main job. A bar takes no action.

```tsx
<BottomNav
  variant="capsule"
  value={view}
  onValueChange={setView}
  action={<BottomNavAction icon={<PlusIcon />} label="New note" onClick={createNote} />}
>
  <BottomNavItem value="notes" icon={<NotebookPenIcon />} label="Notes" />…
</BottomNav>
```

```tsx
import { BottomNav, BottomNavAction, BottomNavItem, Eyebrow, Heading, Text } from "@zonsh/ui";
import { NotebookPenIcon, PlusIcon, SearchIcon, SettingsIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// Phone, Rows: as in the first example on this page that uses them.

export function CapsuleAction() {
  const [value, setValue] = React.useState("notes");
  const [notes, setNotes] = React.useState([
    { title: "Glaze recipes to try", meta: "Edited today" },
    { title: "Kiln log, November", meta: "Edited yesterday" },
    { title: "Market stall checklist", meta: "Edited 3 days ago" },
  ]);
  return (
    <Phone
      floating
      label="Notebook screen, capsule and action"
      nav={
        <BottomNav
          variant="capsule"
          position="absolute"
          aria-label="Notebook"
          value={value}
          onValueChange={setValue}
          action={
            <BottomNavAction
              icon={<PlusIcon />}
              label="New note"
              onClick={() => {
                setValue("notes");
                setNotes((all) => [{ title: `Untitled note ${all.length - 2}`, meta: "Just now" }, ...all]);
              }}
            />
          }
        >
          <BottomNavItem value="notes" icon={<NotebookPenIcon />} label="Notes" />
          <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
          <BottomNavItem value="shared" icon={<UsersIcon />} label="Shared" badge={2} />
          <BottomNavItem value="settings" icon={<SettingsIcon />} label="Settings" />
        </BottomNav>
      }
    >
      <Eyebrow>Notebook</Eyebrow>
      <Heading level={3} className="mt-2">
        {value === "notes" ? "All notes" : value[0]!.toUpperCase() + value.slice(1)}
      </Heading>
      {value === "notes" ? (
        <Rows rows={notes} />
      ) : (
        <Text tone="muted" size="sm" className="mt-3">
          Nothing here yet.
        </Text>
      )}
    </Phone>
  );
}
```

### Frosted

`frosted` lets the page show through, blurred, with a stronger resting ink. Use it where photos, a map or covers scroll under; over text it only greys the page. Without `backdrop-filter` it is nearly opaque.

```tsx
import { BottomNav, BottomNavAction, BottomNavItem, Eyebrow, Heading } from "@zonsh/ui";
import { ImagesIcon, PlusIcon, SearchIcon, SparklesIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// Phone: as in the first example on this page that uses them.

/** Stand-ins for photos: soft fields of colour, so the glass has something to show. */
const photos = [
  "radial-gradient(70% 90% at 30% 30%, oklch(0.74 0.11 58), transparent), oklch(0.62 0.06 40)",
  "radial-gradient(80% 80% at 70% 60%, oklch(0.6 0.09 250), transparent), oklch(0.8 0.03 230)",
  "radial-gradient(70% 70% at 40% 70%, oklch(0.7 0.1 140), transparent), oklch(0.86 0.04 110)",
  "radial-gradient(60% 80% at 60% 30%, oklch(0.82 0.08 85), transparent), oklch(0.66 0.05 60)",
  "radial-gradient(70% 90% at 30% 70%, oklch(0.55 0.08 300), transparent), oklch(0.78 0.04 320)",
  "radial-gradient(80% 70% at 50% 40%, oklch(0.72 0.07 200), transparent), oklch(0.52 0.05 220)",
];

function PhotoGrid() {
  return (
    <>
      <Eyebrow>Library</Eyebrow>
      <Heading level={3} className="mt-2">
        November
      </Heading>
      <ul className="mt-6 grid grid-cols-3 gap-1">
        {Array.from({ length: 24 }, (_, i) => (
          <li key={i}>
            <div
              role="img"
              aria-label={`Photo ${i + 1}`}
              className="aspect-square"
              style={{ background: photos[(i * 5) % photos.length] }}
            />
          </li>
        ))}
      </ul>
    </>
  );
}

export function Frosted() {
  const [value, setValue] = React.useState("library");
  return (
    <Phone
      floating
      label="Photos screen, frosted capsule"
      nav={
        <BottomNav
          variant="capsule"
          frosted
          position="absolute"
          aria-label="Photos"
          value={value}
          onValueChange={setValue}
          action={<BottomNavAction icon={<PlusIcon />} label="Add photos" />}
        >
          <BottomNavItem value="library" icon={<ImagesIcon />} label="Library" />
          <BottomNavItem value="memories" icon={<SparklesIcon />} label="Memories" />
          <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
          <BottomNavItem value="shared" icon={<UsersIcon />} label="Shared" badge />
        </BottomNav>
      }
    >
      <PhotoGrid />
    </Phone>
  );
}
```

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading } from "@zonsh/ui";
import { ImagesIcon, SearchIcon, SparklesIcon, UserIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// Phone, photos, PhotoGrid: as in the first example on this page that uses them.

export function FrostedBar() {
  const [value, setValue] = React.useState("library");
  return (
    <Phone
      label="Photos screen, frosted bar"
      nav={
        <BottomNav frosted position="absolute" aria-label="Photos" value={value} onValueChange={setValue}>
          <BottomNavItem value="library" icon={<ImagesIcon />} label="Library" />
          <BottomNavItem value="memories" icon={<SparklesIcon />} label="Memories" />
          <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
          <BottomNavItem value="shared" icon={<UsersIcon />} label="Shared" badge />
          <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
        </BottomNav>
      }
    >
      <PhotoGrid />
    </Phone>
  );
}
```

### Drag to choose

Press the current item and drag: the pill lifts and trails your finger on a spring, stretching with speed, and the icon under it swells (with a haptic tick where supported). Let go and the item under it is chosen as by a tap — or, let go while still moving, the one the finger was heading for — a link navigates, `onValueChange` fires, and the pill sets down in one motion: it carries on from its own speed, shrinks, loses its lift and lands on the item together, on one spring, and ends on the very pixel where it then rests. On a bar the rule does the same. A press that stays put is a tap, a vertical swipe still scrolls, and mouse and pen drag too. Under reduced motion there are no springs or stretch.

### With badges

`badge` takes a count ("99+" above 99, nothing at zero) or `true` for a dot, read after the label as "3 new" / "New", or your `badgeLabel`.

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading } from "@zonsh/ui";
import { HeartIcon, PackageIcon, ShoppingBagIcon, ShoppingBasketIcon, UserIcon } from "lucide-react";
import * as React from "react";

// Phone, Rows: as in the first example on this page that uses them.

export function Badges() {
  const [value, setValue] = React.useState("shop");
  return (
    <Phone
      label="Shop screen"
      nav={
        <BottomNav position="absolute" aria-label="Shop" value={value} onValueChange={setValue}>
          <BottomNavItem value="shop" icon={<ShoppingBagIcon />} label="Shop" />
          <BottomNavItem value="saved" icon={<HeartIcon />} label="Saved" />
          <BottomNavItem
            value="basket"
            icon={<ShoppingBasketIcon />}
            label="Basket"
            badge={2}
            badgeLabel="2 in your basket"
          />
          <BottomNavItem
            value="orders"
            icon={<PackageIcon />}
            label="Orders"
            badge
            badgeLabel="An order has shipped"
          />
          <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
        </BottomNav>
      }
    >
      <Eyebrow>Autumn ceramics</Eyebrow>
      <Heading level={3} className="mt-2">
        Stoneware for the table
      </Heading>
      <Rows
        rows={[
          { title: "Speckled mug, 350 ml", meta: "€24" },
          { title: "Shallow bowl, oat glaze", meta: "€32" },
          { title: "Serving plate, 28 cm", meta: "€48" },
        ]}
      />
    </Phone>
  );
}
```

### Router links

Pass the router's link as `render` and set `current` from the pathname, so `/notes/42` still marks Notes. `href` alone renders an `<a>`; neither, a `<button>`.

```tsx
import { Link, useLocation } from "react-router";

const { pathname } = useLocation();

<BottomNav>
  <BottomNavItem
    icon={<NotebookPenIcon />}
    label="Notes"
    current={pathname.startsWith("/notes")}
    render={<Link to="/notes" />}
  />
  …
</BottomNav>;
```

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading, Text } from "@zonsh/ui";
import { NotebookPenIcon, SearchIcon, SettingsIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// Phone: as in the first example on this page that uses them.

/** Stands in for a router's link (`<Link to>` in React Router, TanStack Router or Next.js). */
function Link({
  to,
  navigate,
  ...props
}: React.ComponentProps<"a"> & { to: string; navigate: (to: string) => void }) {
  return (
    <a
      href={to}
      {...props}
      onClick={(event) => {
        props.onClick?.(event);
        // A router navigates on the client instead of loading the page.
        event.preventDefault();
        navigate(to);
      }}
    />
  );
}

export function RouterLinks() {
  const [pathname, navigate] = React.useState("/notes");
  const pages = [
    { to: "/notes", icon: <NotebookPenIcon />, label: "Notes" },
    { to: "/search", icon: <SearchIcon />, label: "Search" },
    { to: "/shared", icon: <UsersIcon />, label: "Shared" },
    { to: "/settings", icon: <SettingsIcon />, label: "Settings" },
  ];
  const page = pages.find((p) => p.to === pathname)!;
  return (
    <Phone
      label="Notebook screen"
      nav={
        <BottomNav position="absolute" aria-label="Notebook">
          {pages.map((p) => (
            <BottomNavItem
              key={p.to}
              icon={p.icon}
              label={p.label}
              current={pathname.startsWith(p.to)}
              render={<Link to={p.to} navigate={navigate} />}
            />
          ))}
        </BottomNav>
      }
    >
      <Eyebrow>{pathname}</Eyebrow>
      <Heading level={3} className="mt-2">
        {page.label}
      </Heading>
      <Text tone="muted" size="sm" className="mt-3">
        Each item is a link; the router decides which one is current.
      </Text>
    </Phone>
  );
}
```

### Hide on scroll

`hideOnScroll` slides the bar away on scroll down and back on scroll up, at the top, or on focus. Its space stays reserved, so nothing jumps.

```tsx
import { BottomNav, BottomNavItem, Eyebrow, Heading, Text } from "@zonsh/ui";
import { BookOpenIcon, CalendarDaysIcon, UserIcon } from "lucide-react";
import * as React from "react";

// Phone, Rows: as in the first example on this page that uses them.

const lessons = [
  "Reading a chord chart",
  "Open chords: C, G and D",
  "Strumming in four",
  "Changing chords on the beat",
  "The minor chords: Am, Em, Dm",
  "Fingerpicking the bass note",
  "Barre chords without the ache",
  "Playing with a capo",
  "Slides and hammer-ons",
  "Your first song, start to finish",
  "Keeping time with a metronome",
  "Tuning by ear",
  "Power chords and palm muting",
  "The twelve-bar blues",
  "Your first riff",
  "Bending a note in tune",
  "The pentatonic box",
  "Playing along with a band",
  "Writing a chord progression",
  "Practising without getting bored",
];

export function HideOnScroll() {
  const [value, setValue] = React.useState("lessons");
  return (
    <Phone
      label="Guitar course screen"
      nav={
        <BottomNav
          position="absolute"
          aria-label="Guitar course"
          hideOnScroll
          value={value}
          onValueChange={setValue}
        >
          <BottomNavItem value="lessons" icon={<BookOpenIcon />} label="Lessons" />
          <BottomNavItem value="schedule" icon={<CalendarDaysIcon />} label="Schedule" />
          <BottomNavItem value="profile" icon={<UserIcon />} label="Profile" />
        </BottomNav>
      }
    >
      <Eyebrow>Beginner guitar</Eyebrow>
      <Heading level={3} className="mt-2">
        Twenty lessons
      </Heading>
      <Text tone="muted" size="sm" className="mt-3">
        Scroll down: the bar slides away. Scroll up a little and it comes back.
      </Text>
      <Rows rows={lessons.map((title, i) => ({ title, meta: `Lesson ${String(i + 1).padStart(2, "0")}` }))} />
    </Phone>
  );
}
```

### In a preview

`position="absolute"` pins the bar to its positioned parent — a phone-sized preview or embedded screen. It then shows at every width and sets no `--bottom-nav-h`: pad the scroller with `pb-[calc(var(--bottom-nav-bar)+1px)]` (`+40px` under a capsule).

```tsx
<div className="relative h-[600px] overflow-hidden">
  <div className="h-full overflow-y-auto pb-[calc(var(--bottom-nav-bar)+1px)]">…</div>
  <BottomNav position="absolute">…</BottomNav>
</div>
```

### With a sidebar

Both switch at `md` (48rem): below it the `Sidebar` is a sheet and the bar shows; above, the sidebar is a panel and the bar is gone. `SidebarInset` already reserves `--bottom-nav-h`. Give the bar the four daily places and a last item, "More", that opens the sheet and is current on any of the sheet's places. Put the bar inside `SidebarProvider`.

```tsx
import { BottomNav, BottomNavItem, Sidebar, SidebarInset, SidebarProvider, useSidebar } from "@zonsh/ui";

const daily = ["inbox", "today", "projects", "search"];

function MoreItem({ page }: { page: string }) {
  const { openMobile, setOpenMobile } = useSidebar();
  return (
    <BottomNavItem
      icon={<MenuIcon />}
      label="More"
      current={!daily.includes(page)}
      aria-haspopup="dialog"
      aria-expanded={openMobile}
      onClick={() => setOpenMobile(true)}
    />
  );
}

<SidebarProvider>
  <Sidebar aria-label="Workspace">…every place, the four daily ones included…</Sidebar>
  <SidebarInset>…</SidebarInset>
  <BottomNav aria-label="Workspace shortcuts">
    <BottomNavItem href="/inbox" current={page === "inbox"} icon={<InboxIcon />} label="Inbox" />
    {/* … today, projects, search … */}
    <MoreItem page={page} />
  </BottomNav>
</SidebarProvider>;
```

Never make "More" the only way to a daily place.

## Props

### BottomNav

| Prop            | Type                            | Default                 | Notes                                                                                   |
| --------------- | ------------------------------- | ----------------------- | --------------------------------------------------------------------------------------- |
| `value`         | `string`                        | —                       | The current item's `value`, for app state. Router-driven bars set `current` per item.   |
| `defaultValue`  | `string`                        | —                       | The item current at first, uncontrolled.                                                |
| `onValueChange` | `(value: string) => void`       | —                       | Called with an item's `value` when it is chosen.                                        |
| `variant`       | `"bar" \| "capsule"`            | `"bar"`                 | A full-width bar behind a hairline, or a capsule floating over the page.                |
| `frosted`       | `boolean`                       | `false`                 | Frosted glass: the page shows through, blurred. For pictures scrolling under it.        |
| `action`        | `ReactNode`                     | —                       | A `BottomNavAction` beside a capsule. Capsule only.                                     |
| `position`      | `"fixed" \| "absolute"`         | `"fixed"`               | `absolute` pins it to its positioned parent: previews, embedded screens.                |
| `breakpoint`    | `"sm" \| "md" \| "lg" \| false` | `"md"` (fixed), `false` | Hidden at and above this width (40, 48, 64rem). `false` shows it at every width.        |
| `hideOnScroll`  | `boolean`                       | `false`                 | Slides away while scrolling down, back on the way up, at the top and on focus.          |
| `labels`        | `Partial<BottomNavMessages>`    | —                       | `nav` (the landmark's name, "Main"), `count(n)` ("3 new") and `dot` ("New").            |
| `aria-label`    | `string`                        | `"Main"`                | Name the bar for the app ("Reading app") when the page has another navigation landmark. |
| `ref`           | `Ref<HTMLElement>`              | —                       | The `<nav>`.                                                                            |

Every other prop goes to the `<nav>`.

### BottomNavItem

| Prop         | Type                | Default | Notes                                                                                      |
| ------------ | ------------------- | ------- | ------------------------------------------------------------------------------------------ |
| `icon`       | `ReactNode`         | —       | A lucide icon, drawn at 22px in a bar and 20px in a capsule.                               |
| `label`      | `ReactNode`         | —       | One short word: the item's name, read aloud, not drawn. Required.                          |
| `value`      | `string`            | —       | Matched against the bar's `value`; choosing the item reports it.                           |
| `current`    | `boolean`           | —       | The current page (`aria-current="page"`). Wins over the bar's `value`.                     |
| `badge`      | `number \| boolean` | —       | A count on the icon, or `true` for a dot.                                                  |
| `badgeLabel` | `string`            | —       | What is read for the badge, instead of "3 new" or "New".                                   |
| `disabled`   | `boolean`           | `false` | Dimmed and inert to the pointer and to Enter, but still focusable and read as unavailable. |
| `href`       | `string`            | —       | Renders an `<a>`. Without `href` or `render`, a `<button>`.                                |
| `render`     | `ReactElement`      | —       | A router link, e.g. `render={<Link to="/notes" />}`.                                       |
| `ref`        | `Ref<HTMLElement>`  | —       | The rendered `<a>` or `<button>`.                                                          |

### BottomNavAction

| Prop     | Type               | Default | Notes                                           |
| -------- | ------------------ | ------- | ----------------------------------------------- |
| `icon`   | `ReactNode`        | —       | A lucide icon, drawn at 24px.                   |
| `label`  | `string`           | —       | What it does, read aloud: "New note". Required. |
| `render` | `ReactElement`     | —       | A router link instead of the `<button>`.        |
| `ref`    | `Ref<HTMLElement>` | —       | The rendered `<button>` or link.                |

Every other prop goes to the `<button>`.

## Brand rules

- **Do** keep to three to five places with icons people know (a house, a magnifier, a person) and one-word labels. An icon nobody can name belongs in a sidebar, with words.
- **Do** let the rule or the raised pill mark the current place in the foreground ink, the others muted — never a coloured icon, a filled pill or a heavier stroke.
- **Do** keep badges to counts and news people act on — unread messages, a basket — in the monochrome primary fill.
- **Don't** put an action among the items, or more than one beside a capsule; it is the screen's main job, never Settings or Log out.
- **Don't** add your own fill, shadow or blur: the bar is the page ground behind a hairline, the capsule the menu material, and `frosted` the one glass, only over pictures.
- **Don't** let content run under it: reserve `--bottom-nav-h`.

## Accessibility

- A `<nav>` landmark named "Main" by default; name it for the app with `aria-label` when the page has another navigation landmark.
- Items are links or buttons in reading order; the current one carries `aria-current="page"`. In a bar the whole cell is the target, at least 58px tall; in a capsule each item is 48 by 46px and the action 58px round.
- Each item's `label` is its accessible name in visually hidden text; badges are read in words after it ("Inbox, 3 new") and the drawn number is hidden. A `BottomNavAction` is named by its `label`.
- Focus shows the 2px `--control-focus` outline on the item's tile and around the action. With `hideOnScroll`, focus moving into a hidden bar brings it back.
- Right to left, the items run from the right and the mark glides the mirrored way.
- In forced colours the current mark is drawn with a `Highlight` edge.

### Keyboard

| Key             | What it does                                            |
| --------------- | ------------------------------------------------------- |
| Tab / Shift+Tab | Moves to the next or previous item, and to the action   |
| Enter           | Follows the focused link, or presses the focused button |
| Space           | Presses the focused button                              |

No arrow keys: each item is its own Tab stop, like links in a nav.

---

- Import: `import { BottomNav, BottomNavItem, BottomNavAction } from "@zonsh/ui"`
- Source: `packages/ui/src/components/bottom-nav.tsx`
