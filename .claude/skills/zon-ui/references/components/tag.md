# Tag

```tsx
import { Tag } from "@zonsh/ui";

export function Variants() {
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Tag>TypeScript</Tag>
      <Tag variant="muted">Internal tool</Tag>
      <Tag variant="outline">Integration</Tag>
      <Tag tone="info">New</Tag>
      <Tag tone="destructive">Error</Tag>
    </div>
  );
}
```

A 22px label in Licht Mono 11px on a raised key surface, 7px corners. Tones are tints: the colour's ink, deepened for 4.5:1, on a 10% wash in a 30% edge. Labels, not controls: no hover.

## Usage

```tsx
import { Tag } from "@zonsh/ui";

<Tag>TypeScript</Tag>
<Tag variant="muted" dot>Draft</Tag>
```

- `variant` — `default`, `muted`, `outline` (on raised surfaces).
- `tone` — a status or category tint.
- `dot` — a leading status dot.

## When to use

- Metadata by a title or in a cell: "TypeScript", "Draft".
- A status `tone` (`success`, `warning`, `info`, `destructive`) for a state: "Published", "Failed".
- A category `tone` (`blue`, `aqua`, `violet`, `magenta`, `orange`, `lime`) for kinds people tell apart at a glance, one tone per kind across the app.
- Not for actions or filters: `Button` or `ToggleGroup`.

## Examples

### Status

```tsx
import { Tag } from "@zonsh/ui";

export function Status() {
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Tag dot>Running</Tag>
      <Tag dot variant="muted">
        Paused
      </Tag>
      <Tag dot tone="success">
        Published
      </Tag>
      <Tag dot tone="warning">
        Expires in 3 days
      </Tag>
      <Tag dot tone="info">
        Syncing
      </Tag>
      <Tag dot tone="destructive">
        Failed
      </Tag>
    </div>
  );
}
```

### Category tones

```tsx
import { Tag } from "@zonsh/ui";

export function Tones() {
  return (
    <div className="flex flex-wrap items-center gap-2">
      <Tag tone="blue">Document</Tag>
      <Tag tone="orange">Spreadsheet</Tag>
      <Tag tone="aqua">Image</Tag>
      <Tag tone="magenta">Audio</Tag>
      <Tag tone="lime">Archive</Tag>
      <Tag tone="violet">Video</Tag>
    </div>
  );
}
```

## Props

| Prop      | Type                                                 | Default     |
| --------- | ---------------------------------------------------- | ----------- |
| `variant` | `"default" \| "muted" \| "outline"`                                          | `"default"` |
| `tone`    | status `"success" \| "warning" \| "info" \| "destructive"` · category `"blue" \| "aqua" \| "violet" \| "magenta" \| "orange" \| "lime"` | — |
| `dot`     | `boolean` — 6px dot in the current ink | `false` |

Those three are all it adds: `<span>` props are forwarded, and there is no `size` (one height, 22px) and no `render` (a tag is always a `<span>`, never a link or a button; link the row's title beside it instead). Icons inside are 12px. Text (one `tag-text` span) truncates with "…" rather than overflow; `min-w-0` lets a tag shrink in a row.

## Brand rules

- **Do** keep text short, mixed case; keep most tags grey.
- **Don't** colour for decoration or give a tone two meanings.
- **Don't** use `destructive` for "important": it means failed.
- **Don't** make tags clickable; use `Button size="sm"`.

## Accessibility

- Meaning lives in the text ("Failed"), not only the colour or dot; the dot is `aria-hidden`.

---

- Import: `import { Tag } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tag.tsx`
