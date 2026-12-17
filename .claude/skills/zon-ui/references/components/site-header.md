# Site header

```tsx
import { Button, SiteHeader, ThemeProvider, ThemeToggle } from "@zonsh/ui";
import { Logo } from "@zonsh/ui/brand";

const links = [
  { label: "Licht", href: "#licht" },
  { label: "Gallery", href: "#gallery" },
  { label: "UI", href: "#ui", current: true },
  { label: "Brand", href: "#brand" },
  { label: "Contact", href: "#contact" },
];

function Actions() {
  return (
    <>
      <Button
        variant="ghost"
        size="sm"
        className="font-mono text-[13px] font-normal"
        lang="de"
        title="Deutsch"
      >
        DE
      </Button>
      <ThemeToggle />
    </>
  );
}

/*
 * Each demo brings its own `ThemeProvider` so the toggle works on its own; in an app the provider
 * sits once at the root, and the header only holds the `ThemeToggle`.
 */

export function Default() {
  return (
    <ThemeProvider>
      <SiteHeader
        logo={<Logo variant="compact" href="#top" />}
        links={links}
        actions={<Actions />}
        className="relative"
      />
    </ThemeProvider>
  );
}
```

A site's sticky top bar: your logo, Licht Sans links, a hairline divider and actions. Transparent at the top, it takes the page ground and a hairline once scrolled. Below 48rem (768px) of its own width the links move into a full-height menu panel — narrow the frame to see it.

## Usage

```tsx
import { SiteHeader, ThemeToggle } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";

<SiteHeader
  // Your product's mark and name — not zon's Logo.
  logo={
    <Wordmark href="/" mark={<img src="/mark.svg" alt="" />}>
      Acme
    </Wordmark>
  }
  links={[
    { label: "Product", href: "/product" },
    { label: "Docs", href: "/docs" },
    { label: "Pricing", href: "/pricing" },
  ]}
  actions={<ThemeToggle />}
/>;
```

- `logo` — your home link: your own mark and name.
- `links` — `{ label, href }`, or `{ label, items }` for a dropdown panel.
- `actions` — locale, theme, at most one call to action as a `secondary` or `ghost` button ("Sign in"), never the primary: the page's one primary is in its opening view. In the menu panel on phones.

**The logo slot is your product's:** `<Wordmark mark={<YourMark />}>Your name</Wordmark>` (see [Logo](logo.md)), never zon's crescent.

**`SiteHeader` is a pattern on `NavigationMenu`:** the links and panels are its parts; SiteHeader adds the slots, scroll treatment and mobile panel.

## How it behaves

- **Scroll.** The ground is the page's own (with `brand.css`, its grain and light, lined up), so content passes under the bar, not through a band. It fades in over the bar's height of scroll, solid before content reaches it.
- **Phone panel.** A Base UI `Dialog`: large Licht links, mono indices, dropdown pages listed under each. Links rise 8px, 30ms apart, all in within 300ms, tappable at once.
- **Container query.** It measures its own width, so it switches in a narrow column too.
- **Right to left.** The bar mirrors; the portalled panel takes its direction from the `DirectionProvider` (or the header's `dir`).

## When to use

- Every marketing and content page, once. Sections grouping pages take `items`.
- Compose `NavigationMenu` yourself only for a header this can't express — then you own the mobile panel.

## Examples

### With dropdowns

Each of `items` takes an optional one-line `description`. In the mobile panel they are listed under their section.

```tsx
import { Button, SiteHeader, type SiteHeaderLink, ThemeProvider, ThemeToggle } from "@zonsh/ui";
import { Logo } from "@zonsh/ui/brand";

// links, Actions: as in the first example on this page that uses them.

const linksWithPanels: SiteHeaderLink[] = [
  {
    label: "Made here",
    items: [
      { label: "Licht", href: "#licht", description: "The typeface: set Light, for headlines." },
      { label: "Gallery", href: "#gallery", description: "zon.sh/gallery." },
      { label: "zon/ui", href: "#ui", description: "The components this page is made of." },
    ],
  },
  {
    label: "Elsewhere",
    items: [
      { label: "openpanel", href: "#openpanel", description: "openpanel.app" },
      { label: "eigenpair", href: "#eigenpair", description: "eigenpair.com" },
    ],
  },
  { label: "UI", href: "#ui", current: true },
  { label: "Contact", href: "#contact" },
];

export function WithDropdowns() {
  return (
    <ThemeProvider>
      <SiteHeader
        logo={<Logo variant="compact" href="#top" />}
        links={linksWithPanels}
        actions={<Actions />}
        className="relative"
      />
    </ThemeProvider>
  );
}
```

### Links at the start

`align="start"` puts links after the logo, actions alone at the end — an app bar. With `menu={false}`, links leave the bar below 48rem and actions stay, for an app with its own tab bar on phones.

```tsx
import { Avatar, Button, SiteHeader, ThemeProvider } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { SearchIcon } from "lucide-react";

// links: as in the first example on this page that uses them.

/** Your product's mark — a placeholder for "Acme". Replace it and the name with your own; never zon's Logo. */
function AcmeMark() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M3.5 20.5 12 3.5l8.5 17z" />
      <path d="M8 14.5h8" />
    </svg>
  );
}

/* An app's sections. */
const sections = [
  { label: "Home", href: "#home", current: true },
  { label: "Series", href: "#series" },
  { label: "Films", href: "#films" },
  { label: "My list", href: "#list" },
];

/** Links beside the logo, with search and the account on their own at the end. */
export function LinksAtStart() {
  return (
    <ThemeProvider>
      <SiteHeader
        align="start"
        logo={
          <Wordmark href="#top" mark={<AcmeMark />}>
            Acme
          </Wordmark>
        }
        links={sections}
        actions={
          <>
            <Button variant="ghost" size="icon" aria-label="Search">
              <SearchIcon />
            </Button>
            <Avatar name="Mara Lindqvist" />
          </>
        }
        className="relative"
      />
    </ThemeProvider>
  );
}
```

### Actions that stay on phones

On a phone `actions` move into the panel; `pinned` (a cart, the account, sign in) stays in the bar beside the menu button. The logo is a placeholder brand.

```tsx
import { Badge, BadgeAnchor, Button, SiteHeader, ThemeProvider, ThemeToggle } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { ShoppingBagIcon } from "lucide-react";

// AcmeMark, links: as in the first example on this page that uses them.

/* A shop's sections. */
const shop = [
  { label: "Coffee", href: "#coffee", current: true },
  { label: "Brewing", href: "#brewing" },
  { label: "Subscriptions", href: "#subscriptions" },
  { label: "Visit us", href: "#visit" },
];

/** A shop: the theme toggle folds into the menu on a phone, the cart stays in the bar. */
export function PinnedActions() {
  return (
    <ThemeProvider>
      <SiteHeader
        logo={
          <Wordmark href="#top" mark={<AcmeMark />}>
            Acme
          </Wordmark>
        }
        links={shop}
        actions={<ThemeToggle />}
        pinned={
          <BadgeAnchor>
            <Button variant="ghost" size="icon" aria-label="Cart, 2 items">
              <ShoppingBagIcon />
            </Button>
            <Badge count={2} aria-hidden />
          </BadgeAnchor>
        }
        className="relative"
      />
    </ThemeProvider>
  );
}
```

### Scrolled

Forced with `scrolled`, for pages without a hero.

```tsx
import { Button, SiteHeader, ThemeProvider, ThemeToggle } from "@zonsh/ui";
import { Logo } from "@zonsh/ui/brand";

// links, Actions: as in the first example on this page that uses them.

export function Scrolled() {
  return (
    <ThemeProvider>
      <SiteHeader
        scrolled
        logo={<Logo variant="compact" href="#top" />}
        links={links}
        actions={<Actions />}
        className="relative"
      />
    </ThemeProvider>
  );
}
```

## Props

| Prop              | Type                                                                                  | Default  |
| ----------------- | ------------------------------------------------------------------------------------- | -------- |
| `logo`            | `ReactNode` — your home link: `<Wordmark>` with your mark and name                    | required |
| `links`           | `{ label; href?; current?; items?; render? }[]` — `href` or `items`                   | required |
| `actions`         | `ReactNode` — locale, theme, one secondary CTA at most; in the menu panel on phones   | —        |
| `pinned`          | `ReactNode` — a cart, the account: stays in the bar at every width                    | —        |
| `scrolled`        | `boolean` — force the scrolled treatment, e.g. for a page that scrolls in a container | auto     |
| `scrollThreshold` | `number` (px)                                                                         | `8`      |
| `labels`          | `{ nav?, openMenu?, closeMenu?, menu? }` — the `<nav>`'s name and the phone menu's    | English  |
| `align`           | `"start" \| "end"` — the links beside the logo, or with the actions at the end        | `"end"`  |
| `menu`            | `boolean` — `false`: no phone menu; the actions stay in the bar at every width        | `true`   |

Each of `items` is `{ label; href; description?; current?; render? }`. `render` takes a router link (`<Link to="/pricing" />`) so the entry navigates client-side, in the bar and the mobile panel alike. Other `<header>` props are forwarded. Data attributes: `data-scrolled` once scrolled. Slots: `site-header-logo`, `site-header-actions`, `site-header-pinned`. Defaults come from `messages.siteHeader` (`nav`, `openMenu`, `closeMenu`, `menu`); `labels` wins over them.

## Brand rules

- **Do** keep to about five top-level links, named for what people look for: Product, Docs, Pricing.
- **Do** keep the actions slot quiet: locale ("DE"), theme toggle, at most one CTA, `secondary` or `ghost`. The header never holds the page's primary.
- **Do** pin only one or two controls needed on every page (cart, account).
- **Don't** put zon's `Logo` in another product's header.
- **Don't** give the bar a background or shadow at the top; it earns its ground on scroll.
- **Don't** set the links in Licht Mono or uppercase; navigation is Licht Sans, mixed case, like every other control.

## Accessibility

- Links live in a `<nav>` with an accessible name; `current` sets `aria-current="page"`.
- The menu and close buttons have accessible names; the panel is a modal dialog with a hidden title, focus trap and Escape to close.
- Choosing a link in the panel closes it, and so does growing the viewport into the desktop layout.

---

- Import: `import { SiteHeader } from "@zonsh/ui"`
- Source: `packages/ui/src/components/site-header.tsx`
- Primitive: `@base-ui/react/navigation-menu` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/navigation-menu.md`)
