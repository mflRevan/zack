# Breadcrumb

```tsx
import { Breadcrumb } from "@zonsh/ui";

export function Default() {
  return (
    <Breadcrumb
      items={[
        { label: "Shop", href: "#shop" },
        { label: "Outerwear", href: "#outerwear" },
        { label: "Waxed cotton jacket" },
      ]}
    />
  );
}
```

Where the page sits in the site, as a muted 12px mono trail with `/` separators. Ancestors are links; the current page is foreground and not a link.

## Usage

```tsx
import { Breadcrumb } from "@zonsh/ui";

<Breadcrumb
  items={[
    { label: "Shop", href: "/shop" },
    { label: "Outerwear", href: "/shop/outerwear" },
    { label: "Waxed cotton jacket" },
  ]}
/>;
```

The one prop you need is `items`; the last item is the current page.

## When to use

- Pages two or more levels deep.
- Not on top-level pages — it would only repeat the header.

## Examples

### With router link

Pass a router link through `render`; it gets `href`, `className` and the label.

```tsx
import { Breadcrumb } from "@zonsh/ui";

/** Stand-in for a router's `Link`. */
function RouterLink(props: React.ComponentProps<"a">) {
  return <a {...props} />;
}

export function WithRouterLink() {
  return (
    <Breadcrumb
      items={[
        { label: "Docs", href: "#docs", render: <RouterLink /> },
        { label: "Components", href: "#components", render: <RouterLink /> },
        { label: "Breadcrumb" },
      ]}
    />
  );
}
```

### Folded

A trail too long for its row keeps the first page and the current one and folds the pages between into a "…" menu, as many as it takes to stay on one line — on a phone, or here in a 288px column. It unfolds again when there is room.

```tsx
import { Breadcrumb } from "@zonsh/ui";

export function Folded() {
  return (
    <div className="w-full max-w-72">
      <Breadcrumb
        items={[
          { label: "Notebook", href: "#notebook" },
          { label: "Courses", href: "#courses" },
          { label: "Spring term", href: "#spring" },
          { label: "Organic chemistry", href: "#chemistry" },
          { label: "Week 6 lab notes" },
        ]}
      />
    </div>
  );
}
```

### At most three pages

`maxItems` folds by count instead: the first page and the last ones, whatever the width.

```tsx
import { Breadcrumb } from "@zonsh/ui";

export function MaxItems() {
  return (
    <Breadcrumb
      maxItems={3}
      items={[
        { label: "Repository", href: "#repo" },
        { label: "packages", href: "#packages" },
        { label: "ui", href: "#ui" },
        { label: "src", href: "#src" },
        { label: "button.tsx" },
      ]}
    />
  );
}
```

## Props

| Prop        | Type                                                           | Default  |
| ----------- | -------------------------------------------------------------- | -------- |
| `items`     | `{ label: ReactNode; href?: string; render?: ReactElement }[]` | required |
| `separator` | `ReactNode`                                                    | `"/"`    |
| `maxItems`  | `number \| "auto"` — fold the middle into "…"; `"auto"` keeps one line, `Infinity` never folds | `"auto"` |

Other `<nav>` props are forwarded. The landmark's name comes from `messages.breadcrumb` (`BreadcrumbMessages`); your own `aria-label` wins.

## Brand rules

- **Do** keep it above the page title, small and muted.
- **Do** use the page names people see in the navigation.
- **Don't** swap the `/` for chevrons or arrows.
- **Don't** set it in Licht Sans or uppercase it.

## Accessibility

- Renders `<nav aria-label="Breadcrumb">` with an ordered list.
- The current page carries `aria-current="page"`.
- Separators are `aria-hidden`.
- The "…" button is named for what it holds ("Show 2 more pages", `messages.breadcrumb.more`) and opens a menu of the folded pages as links; Escape closes it and returns focus to it. On a touch screen it takes a 44px tap area (`touch-target`).

---

- Import: `import { Breadcrumb } from "@zonsh/ui"`
- Source: `packages/ui/src/components/breadcrumb.tsx`
