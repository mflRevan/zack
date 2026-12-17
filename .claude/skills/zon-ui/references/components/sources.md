# Sources

```tsx
import { Source, Sources, SourcesContent, SourcesTrigger } from "@zonsh/ui";

const sources = [
  { href: "https://zon.sh/ui/brand", title: "Brand guide — zon/ui" },
  { href: "https://zon.sh/licht", title: "Licht Serif — a soft serif typeface" },
  { href: "https://zon.sh/gallery", title: "Gallery — zon" },
];

export function Basic() {
  return (
    <div className="w-full max-w-xl">
      <Sources defaultOpen>
        <SourcesTrigger count={sources.length} />
        <SourcesContent>
          {sources.map((s) => (
            <Source key={s.href} href={s.href} title={s.title} />
          ))}
        </SourcesContent>
      </Sources>
    </div>
  );
}
```

An answer's citations under a mono count; each opens in a new tab.

## Usage

```tsx
import { Source, Sources, SourcesContent, SourcesTrigger } from "@zonsh/ui";

<Sources>
  <SourcesTrigger count={sources.length} />
  <SourcesContent>
    {sources.map((s) => (
      <Source key={s.url} href={s.url} title={s.title} />
    ))}
  </SourcesContent>
</Sources>;
```

- `count` — the n in "Used n sources".
- `href` / `title` — the link and its title.
- `defaultOpen` — on `Sources`: open at once.

## When to use

- Under a `Response` that searched.

## Examples

### Open from the start

```tsx
<Sources defaultOpen>
  <SourcesTrigger count={2} />
  <SourcesContent>
    <Source href="https://developer.mozilla.org/docs/Web/CSS/aspect-ratio" title="aspect-ratio — CSS" />
    <Source href="https://www.w3.org/TR/css-sizing-4/" title="CSS Box Sizing Module Level 4" />
  </SourcesContent>
</Sources>
```

### Your own label

Children replace "Used n sources".

```tsx
<SourcesTrigger>Searched 3 documents</SourcesTrigger>
```

## Props

| Component        | Prop       | Type               | Default        |
| ---------------- | ---------- | ------------------ | -------------- |
| `SourcesTrigger` | `count`    | `number`           | —              |
|                  | `children` | replaces the label | Used n sources |
| `Source`         | `href`     | `string`           | —              |
|                  | `title`    | `ReactNode`        | the address    |

`Sources` takes `Collapsible` props, `Source` `<a>` props. Words: `labels` (`used(count)`, `newTab`) or `LocaleProvider` `messages.sources`.

## Brand rules

- **Do** list what the answer used, in citation order.
- **Don't** add favicons.

## Accessibility

- The trigger is a button with `aria-expanded`; sources are a list of links, each saying it opens a new tab.

### Keyboard

| Key           | What it does                                                  |
| ------------- | ------------------------------------------------------------- |
| Enter / Space | Opens or closes the list from the trigger                     |
| Tab           | Moves through the open list's links; a closed list is skipped |
| Enter         | Opens the focused source in a new tab                         |

---

- Import: `import { Sources, SourcesTrigger, SourcesContent, Source } from "@zonsh/ui"`
- Source: `packages/ui/src/components/sources.tsx`
