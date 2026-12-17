# Item

```tsx
import { Button, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@zonsh/ui";
import { ShoppingBagIcon } from "lucide-react";

export function Basic() {
  return (
    <Item variant="outline" className="max-w-xl">
      <ItemMedia variant="icon">
        <ShoppingBagIcon />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>Order emails</ItemTitle>
        <ItemDescription>A receipt goes to the customer as soon as an order is paid.</ItemDescription>
      </ItemContent>
      <ItemActions>
        <Button size="sm" variant="secondary">
          Configure
        </Button>
      </ItemActions>
    </Item>
  );
}
```

A row for one thing — a person, a file, a setting: media, a title over a muted description, actions. As a link or button it lifts on hover; a static item doesn't.

## Usage

```tsx
import { Button, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@zonsh/ui";
import { ShoppingBagIcon } from "lucide-react";

<Item variant="outline">
  <ItemMedia variant="icon">
    <ShoppingBagIcon />
  </ItemMedia>
  <ItemContent>
    <ItemTitle>Order emails</ItemTitle>
    <ItemDescription>A receipt goes to the customer as soon as an order is paid.</ItemDescription>
  </ItemContent>
  <ItemActions>
    <Button size="sm" variant="secondary">
      Configure
    </Button>
  </ItemActions>
</Item>;
```

The props you'll use: `variant`, `size` and `render` (a link, an `<li>`, a `<label>`).

## When to use

- `default` — flat rows divided by `ItemSeparator` hairlines. The usual choice.
- `outline` — a 12px `--field-edge` border, for one row that stands alone.
- `raised` — the key surface, for rows that are actions or destinations.
- `size="sm"` — dense settings and admin screens.
- Columns of data: `Table`. Navigation: `Sidebar` or `NavigationMenu`. A numbered list of features or steps: `FeatureList`.

## Examples

### Variants

```tsx
import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@zonsh/ui";
import { FileTextIcon } from "lucide-react";

export function Variants() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-4">
      {(["default", "outline", "raised"] as const).map((variant) => (
        <Item key={variant} variant={variant}>
          <ItemMedia>
            <FileTextIcon />
          </ItemMedia>
          <ItemContent>
            <ItemTitle>Reading list</ItemTitle>
            <ItemDescription>Updated on 12 September</ItemDescription>
          </ItemContent>
          <ItemActions>
            <span className="font-mono text-xs text-muted-foreground">{variant}</span>
          </ItemActions>
        </Item>
      ))}
    </div>
  );
}
```

### Group

`ItemGroup render={<ul />}`, each `Item render={<li />}`; flat items align with the hairlines.

```tsx
import { Avatar, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemSeparator, ItemTitle, Tag } from "@zonsh/ui";
import * as React from "react";

const people = [
  { name: "Lena Brandt", role: "Engineering", email: "lena@example.com" },
  { name: "Jonas Weber", role: "Support", email: "jonas@example.com" },
  { name: "Aylin Kaya", role: "Design", email: "aylin@example.com" },
];

export function Group() {
  return (
    <ItemGroup render={<ul />} className="max-w-xl gap-0">
      {people.map((person, i) => (
        <React.Fragment key={person.email}>
          {i > 0 && <ItemSeparator />}
          <Item render={<li />} className="px-0">
            <ItemMedia>
              <Avatar name={person.name} size="lg" />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>{person.name}</ItemTitle>
              <ItemDescription>{person.email}</ItemDescription>
            </ItemContent>
            <ItemActions>
              <Tag variant="muted">{person.role}</Tag>
            </ItemActions>
          </Item>
        </React.Fragment>
      ))}
    </ItemGroup>
  );
}
```

### As link

`render={<a href="…" />}` makes the whole row the link; keep buttons out of it.

```tsx
import { Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle, Tag } from "@zonsh/ui";
import { CalendarIcon, ChevronRightIcon, ImageIcon, MailIcon } from "lucide-react";

const integrations = [
  { icon: CalendarIcon, name: "Calendar", detail: "Work and family calendars", status: "Connected" },
  { icon: ImageIcon, name: "Photos", detail: "Backed up every night", status: "Connected" },
  { icon: MailIcon, name: "Mail", detail: "Not set up yet", status: undefined },
];

export function AsLink() {
  return (
    <ItemGroup className="max-w-xl">
      {integrations.map(({ icon: Icon, name, detail, status }) => (
        <Item key={name} variant="raised" render={<a href={`#${name.toLowerCase()}`} />}>
          <ItemMedia variant="icon">
            <Icon />
          </ItemMedia>
          <ItemContent>
            <ItemTitle>
              {name}
              {status && (
                <Tag variant="outline" dot>
                  {status}
                </Tag>
              )}
            </ItemTitle>
            <ItemDescription>{detail}</ItemDescription>
          </ItemContent>
          <ItemActions>
            <ChevronRightIcon className="size-4 text-muted-foreground rtl:rotate-180" />
          </ItemActions>
        </Item>
      ))}
    </ItemGroup>
  );
}
```

### Dense settings

`size="sm"` rows rendered as `<label>`, so a click anywhere toggles the switch.

```tsx
import { Item, ItemActions, ItemContent, ItemGroup, ItemMedia, ItemSeparator, ItemTitle, Switch } from "@zonsh/ui";
import { BellOffIcon, ShieldCheckIcon } from "lucide-react";

export function Dense() {
  return (
    <ItemGroup className="max-w-md gap-0">
      <Item size="sm" render={<label />}>
        <ItemMedia>
          <ShieldCheckIcon className="size-4" />
        </ItemMedia>
        <ItemContent>
          <ItemTitle>Two-step sign-in</ItemTitle>
        </ItemContent>
        <ItemActions>
          <Switch defaultChecked />
        </ItemActions>
      </Item>
      <ItemSeparator />
      <Item size="sm" render={<label />}>
        <ItemMedia>
          <BellOffIcon className="size-4" />
        </ItemMedia>
        <ItemContent>
          <ItemTitle>Pause all notifications</ItemTitle>
        </ItemContent>
        <ItemActions>
          <Switch />
        </ItemActions>
      </Item>
    </ItemGroup>
  );
}
```

### Thumbnail

`ItemMedia variant="image"`.

```tsx
import { Button, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from "@zonsh/ui";
import { LogoMark } from "@zonsh/ui/brand";

export function Thumbnail() {
  return (
    <Item variant="outline" className="max-w-xl">
      <ItemMedia variant="image" className="flex items-center justify-center bg-field-surface">
        <LogoMark size={22} />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>zon-mark.svg</ItemTitle>
        <ItemDescription>SVG · the zon mark</ItemDescription>
      </ItemContent>
      <ItemActions>
        <Button size="sm" variant="ghost">
          Download
        </Button>
      </ItemActions>
    </Item>
  );
}
```

## Props

| Prop      | Type                                                                                     | Default     |
| --------- | ---------------------------------------------------------------------------------------- | ----------- |
| `variant` | `"default" \| "outline" \| "raised"`                                                     | `"default"` |
| `size`    | `"default" \| "sm"`                                                                      | `"default"` |
| `render`  | `ReactElement \| (props) => ReactElement` — e.g. `<a href="…" />`, `<li />`, `<label />` | —           |

| Part              | Renders     | Notes                                                                                     |
| ----------------- | ----------- | ----------------------------------------------------------------------------------------- |
| `ItemMedia`       | `div`       | `variant`: `"default"` (as is: icons 20px; an SVG with its own `size-*`, `h-*` or `w-*` keeps it), `"icon"` (32px raised key), `"image"` (40px, an `<img>` or `<svg>` filling it). |
| `ItemContent`     | `div`       | The text column; takes the remaining width.                                               |
| `ItemTitle`       | `div`       | 14px medium; a `Tag` can sit inline beside it.                                            |
| `ItemDescription` | `p`         | 13px muted, clamped at two lines.                                                         |
| `ItemActions`     | `div`       | Small buttons, a `Switch`, a `Tag`, a chevron.                                            |
| `ItemGroup`       | `div`       | A stack with 4px gaps; accepts `render`.                                                  |
| `ItemSeparator`   | `Separator` | The hairline rule between items.                                                          |

Minimum heights: 46px, `sm` 38px. Data attributes: `data-slot`, `data-variant`, `data-size`.

## Brand rules

- **Do** group with hairlines first; use `outline` or `raised` only for a lone row or an action.
- **Do** keep icons lucide, in the text's ink, one size down a list.
- **Don't** nest interactive controls inside an item that is a link.
- **Don't** colour the media wells; a status goes in a `Tag` with words.
- **Don't** set a height; the sizes use `min-height`.

## Accessibility

- An item rendered as a link or button gets the 2px flush focus outline and needs a clear text name (its title).
- Use `<ul>`/`<li>` through `render` when the items form a list, so screen readers announce the count.
- Decorative media should be `aria-hidden` or have an empty `alt`; an avatar's name is already in the title.

---

- Import: `import { Item, ItemMedia, ItemContent, ItemTitle, ItemDescription, ItemActions, ItemGroup, ItemSeparator } from "@zonsh/ui"`
- Source: `packages/ui/src/components/item.tsx`
