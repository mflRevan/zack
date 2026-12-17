# Navigation menu

```tsx
import { NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger } from "@zonsh/ui";

const product = [
  { href: "#projects", title: "Projects", description: "Create, organise and share your work." },
  {
    href: "#deploys",
    title: "Deploys",
    description: "A preview for every branch, production on merge.",
  },
  {
    href: "#analytics",
    title: "Analytics",
    description: "Visits and performance, without cookies.",
  },
];

const docs = [
  { href: "#start", title: "Getting started", description: "Install, sign in and deploy a first project." },
  { href: "#guides", title: "Guides", description: "Step-by-step walkthroughs for common tasks." },
  { href: "#reference", title: "API reference", description: "Every endpoint, parameter and response." },
];

export function Header() {
  return (
    <NavigationMenu>
      <NavigationMenuList>
        <NavigationMenuItem>
          <NavigationMenuTrigger>Product</NavigationMenuTrigger>
          <NavigationMenuContent>
            <ul className="m-0 grid list-none gap-1 p-0 sm:w-[440px]">
              {product.map((item) => (
                <li key={item.href}>
                  <NavigationMenuLink variant="row" href={item.href}>
                    {item.title}
                    <small>{item.description}</small>
                  </NavigationMenuLink>
                </li>
              ))}
            </ul>
          </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuTrigger>Docs</NavigationMenuTrigger>
          <NavigationMenuContent>
            <ul className="m-0 grid list-none gap-1 p-0 sm:w-[380px]">
              {docs.map((item) => (
                <li key={item.href}>
                  <NavigationMenuLink variant="row" href={item.href}>
                    {item.title}
                    <small>{item.description}</small>
                  </NavigationMenuLink>
                </li>
              ))}
            </ul>
          </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#pricing" active>
            Pricing
          </NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#blog">Blog</NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#about">About</NavigationMenuLink>
        </NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  );
}
```

Site-header links that brighten on hover, when open, or on the current page. A panel opens in one `material-menu` popup that resizes and slides between items; its rows (`variant="row"`) take a title and a `<small>` description.

## Usage

```tsx
import {
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  NavigationMenuTrigger,
} from "@zonsh/ui";

<NavigationMenu>
  <NavigationMenuList>
    <NavigationMenuItem>
      <NavigationMenuTrigger>Product</NavigationMenuTrigger>
      <NavigationMenuContent>
        <NavigationMenuLink variant="row" href="/product/deploys">
          Deploys
        </NavigationMenuLink>
      </NavigationMenuContent>
    </NavigationMenuItem>
    <NavigationMenuItem>
      <NavigationMenuLink href="/about">About</NavigationMenuLink>
    </NavigationMenuItem>
  </NavigationMenuList>
</NavigationMenu>;
```

The props you'll use: `variant` on the root, and `active` (the current page) and `render` (your router's link) on links.

## When to use

- A desktop header with a few sections, some grouping several pages ("Product").
- For a whole site header (logo, actions, mobile panel) use `SiteHeader`, built on this; use it directly only for what SiteHeader cannot express.
- Not for in-page views (`Tabs`) or app navigation (`Sidebar`).

## Examples

### Pill

One raised surface glides to the hovered item, the open trigger, or the current page.

```tsx
import { NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger } from "@zonsh/ui";

// product: as in the first example on this page that uses them.

export function Pill() {
  return (
    <NavigationMenu variant="pill">
      <NavigationMenuList>
        <NavigationMenuItem>
          <NavigationMenuTrigger>Product</NavigationMenuTrigger>
          <NavigationMenuContent>
            <ul className="m-0 grid list-none gap-1 p-0 sm:w-[440px]">
              {product.map((item) => (
                <li key={item.href}>
                  <NavigationMenuLink variant="row" href={item.href}>
                    {item.title}
                    <small>{item.description}</small>
                  </NavigationMenuLink>
                </li>
              ))}
            </ul>
          </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#pricing" active>
            Pricing
          </NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#blog">Blog</NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#about">About</NavigationMenuLink>
        </NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  );
}
```

### Underline

A 1px foreground rule, gliding the same way.

```tsx
import { NavigationMenu, NavigationMenuContent, NavigationMenuItem, NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger } from "@zonsh/ui";

// docs: as in the first example on this page that uses them.

export function Underline() {
  return (
    <NavigationMenu variant="underline">
      <NavigationMenuList>
        <NavigationMenuItem>
          <NavigationMenuTrigger>Docs</NavigationMenuTrigger>
          <NavigationMenuContent>
            <ul className="m-0 grid list-none gap-1 p-0 sm:w-[380px]">
              {docs.map((item) => (
                <li key={item.href}>
                  <NavigationMenuLink variant="row" href={item.href}>
                    {item.title}
                    <small>{item.description}</small>
                  </NavigationMenuLink>
                </li>
              ))}
            </ul>
          </NavigationMenuContent>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#pricing" active>
            Pricing
          </NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#blog">Blog</NavigationMenuLink>
        </NavigationMenuItem>
        <NavigationMenuItem>
          <NavigationMenuLink href="#about">About</NavigationMenuLink>
        </NavigationMenuItem>
      </NavigationMenuList>
    </NavigationMenu>
  );
}
```

## Props

| Prop                                     | Type                                                                     | Default         |
| ---------------------------------------- | ------------------------------------------------------------------------ | --------------- |
| `NavigationMenu.variant`                 | `"text" \| "pill" \| "underline"` — the bar's design                     | `"text"`        |
| `NavigationMenu.positioner`              | Base UI `Positioner` props (`sideOffset`, `align`, `collisionPadding` …) | `sideOffset: 8` |
| `NavigationMenu.value` / `onValueChange` | controlled open item                                                     | —               |
| `NavigationMenu.delay` / `closeDelay`    | `number` (ms)                                                            | `50`            |
| `NavigationMenuLink.variant`             | `"bar" \| "row"`                                                         | `"bar"`         |
| `NavigationMenuLink.active`              | `boolean` — the current page                                             | `false`         |
| `NavigationMenuLink.closeOnClick`        | `boolean`                                                                | `false`         |
| `NavigationMenuLink.render`              | `ReactElement` — your router's link                                      | `<a>`           |

`NavigationMenu` renders the portal, positioner, popup and viewport for you. Data attributes: `data-variant` on the root and links, `data-popup-open` on triggers, `data-active` on the current link.

## Brand rules

- **Do** keep top-level labels to one word, and about five of them: "Product Docs Pricing Blog About".
- **Do** give panel rows a short description of the page.
- **Don't** put actions ("Sign up") in the menu; use a `Button` in the header's actions.
- **Don't** fill top-level items on hover; in `pill` one surface glides between them.
- **Don't** add more than one level of panels.

## Accessibility

- Base UI provides the disclosure semantics and `aria-expanded`.
- `active` sets `aria-current="page"` on the link.
- On small screens, switch to a full panel (see `SiteHeader`) rather than a hover menu.

### Keyboard

| Key             | What it does                                                               |
| --------------- | -------------------------------------------------------------------------- |
| Tab / Shift+Tab | Moves between the links and triggers; from an open trigger, into its panel |
| ← / →           | Moves between the links and triggers (swapped right to left)               |
| Enter / Space   | Opens or closes the focused trigger's panel, or follows the focused link   |
| ↓               | Opens the focused trigger's panel                                          |
| Escape          | Closes the open panel and returns focus to its trigger                     |

Tabbing out of an open panel closes it.

---

- Import: `import { NavigationMenu, NavigationMenuList, NavigationMenuItem, NavigationMenuTrigger, NavigationMenuContent, NavigationMenuLink } from "@zonsh/ui"`
- Source: `packages/ui/src/components/navigation-menu.tsx`
- Primitive: `@base-ui/react/navigation-menu` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/navigation-menu.md`)
