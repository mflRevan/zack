# Pagination

```tsx
import { Pagination } from "@zonsh/ui";
import * as React from "react";

export function Default() {
  const [page, setPage] = React.useState(4);
  return <Pagination page={page} pageCount={12} onPageChange={setPage} />;
}
```

A long list, a page at a time. Pages are raised squares, 38px or 30px (`sm`), with mono tabular numbers; the current one carries the `--control-focus` edge, which glides on change. Gaps collapse into an ellipsis, so the width stays constant.

## Usage

```tsx
import { Pagination } from "@zonsh/ui";

const [page, setPage] = React.useState(1);

<Pagination page={page} pageCount={12} onPageChange={setPage} />;
```

The props you'll reach for: `page`, `pageCount` and `onPageChange` (or `getHref` for links).

## When to use

- Long result lists, archives and tables where loading everything is impractical.
- `size="sm"` under a `dense` table or on admin screens.
- On a phone it narrows by itself: first the neighbours of the current page go (1 … 4 … 12), then the page numbers (`compact`).
- Not for short lists — under roughly 50 rows, show them all.

## Examples

### Dense

```tsx
import { Pagination } from "@zonsh/ui";
import * as React from "react";

export function Dense() {
  const [page, setPage] = React.useState(1);
  return <Pagination size="sm" page={page} pageCount={8} onPageChange={setPage} />;
}
```

### Compact

Previous, the position in mono and Next. A pager turns compact on its own where even its shortest row (1 … 4 … 12) would not fit on one line — a phone, a narrow card — and `compact` sets it always.

```tsx
import { Pagination } from "@zonsh/ui";
import * as React from "react";

export function Compact() {
  const [page, setPage] = React.useState(3);
  return <Pagination compact page={page} pageCount={12} onPageChange={setPage} />;
}
```

### As links

With `getHref` every page is a real link — good for crawlable archives.

```tsx
import { Pagination } from "@zonsh/ui";

export function AsLinks() {
  return <Pagination page={2} pageCount={5} getHref={(p) => `#page-${p}`} />;
}
```

## Props

| Prop           | Type                                               | Default     |
| -------------- | -------------------------------------------------- | ----------- |
| `page`         | `number` — 1-based                                 | required    |
| `pageCount`    | `number` — a decimal rounds up; NaN, ∞ or < 0 is 0 | required    |
| `onPageChange` | `(page: number) => void`                           | —           |
| `getHref`      | `(page: number) => string` — render links          | —           |
| `compact`      | `boolean \| "auto"` — Previous, "3 / 12" and Next only; `"auto"` where the row would not fit | `"auto"` |
| `siblingCount` | `number` — pages either side of the current; none where the row would not fit on one line | `1` |
| `size`         | `"sm" \| "default"`                                | `"default"` |
| `labels`       | `{ nav?, previous?, next?, page?: (n) => string, status?: (n, count) => string }` | English     |

Other `<nav>` props are forwarded.

## Brand rules

- **Do** keep numbers mono and tabular.
- **Do** match the surface: `sm` with dense tables, default elsewhere.
- **Don't** mark the current page with a primary (dark) fill; it is raised with the focus edge.
- **Don't** add "First" / "Last" buttons; the first and last pages are always shown.

## Accessibility

- Renders `<nav aria-label="Pagination">` with a list of buttons or links.
- Each page has a name ("Page 4"); the current one has `aria-current="page"`.
- "Previous page" / "Next page" are disabled at the ends but stay focusable, so Next onto the last page keeps focus.
- A `page` outside `1…pageCount` (a filter shrank the list), or fractional, shows as the nearest page; choosing a page reports it whenever it differs from `page`.
- The compact form's "3 / 12" is read as "Page 3 of 12" (`labels.status`).
- On a touch screen every page and arrow takes a 44px tap area (`touch-target`), with nothing drawn.
- A `pageCount` from a division (95 / 10) rounds up to 10; `NaN` (loading), infinite or negative shows only the disabled arrows.

---

- Import: `import { Pagination } from "@zonsh/ui"`
- Source: `packages/ui/src/components/pagination.tsx`
