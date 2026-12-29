# Code block

```tsx
import { CodeBlock } from "@zonsh/ui";

const css = `@import "tailwindcss";
@import "@zonsh/ui/styles.css";
`;

export function WithHeader() {
  return <CodeBlock filename="src/styles.css" language="css" code={css} />;
}
```

Source in Licht Mono 13px, 1.75 line height, tab size 2, scrolling sideways rather than wrapping. By default a **region** (square `surface-container`); `variant="card"` makes it a 20px object. An optional header holds a filename eyebrow over a hairline, sized so the raised copy button sits as far from the top as from the right; it confirms with a check. With a `language` the code is coloured; without, mono.

## Usage

```tsx
import { CodeBlock } from "@zonsh/ui";

<CodeBlock filename="Terminal" language="bash" code="pnpm add @zonsh/ui" />;
```

The props you'll reach for: `code`, `language` and `filename`.

## When to use

- Install commands (one row), configuration and short examples in docs and articles.
- `variant="card"` for a standalone snippet beside prose; the region inside a page section.

## Examples

### Card with line numbers

```tsx
import { CodeBlock } from "@zonsh/ui";

const config = `import { defineConfig } from "vite";


default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
  },
});
`;

export function CardWithLineNumbers() {
  return <CodeBlock variant="card" filename="vite.config.ts" language="ts" lineNumbers code={config} />;
}
```

### Syntax colours

Shiki with VS Code's grammars, in the zon theme: keywords violet, strings lime, numbers orange, functions blue, types aqua, tags magenta, comments and punctuation grey, diff lines in status colours.

```tsx
import { CodeBlock } from "@zonsh/ui";

const component = `import { useState } from "react";

export function Highlighted() {
  return <CodeBlock variant="card" filename="counter.tsx" language="tsx" lineNumbers code={component} />;
}
```

Nothing to set up: Shiki loads the first time a block needs it, each language on first use; until then (and on the server, and for unknown languages) the block is plain mono, so nothing shifts. About 35 languages are built in; `registerCodeLanguage` adds more (see [Code Highlight › Languages](code-highlight.md#languages)). `highlight={false}` keeps a block mono.

Long code appears at once: past 400 lines it is coloured a slice at a time from the top, in 100-line chunks laid out only near the view. Every line stays in the page for find, select and copy.

The colours are custom properties on the block — `--code-keyword`, `--code-string`, `--code-constant`, `--code-function`, `--code-type`, `--code-tag`, `--code-attribute`, `--code-comment`, `--code-punctuation`, `--code-inserted`, `--code-deleted` — so a page can change one. The code is React text, never HTML, so untrusted input is safe.

### One-line commands

One line without a `filename` is `size="sm"`: line and copy button share one 46px row, with no language label. `size="default"` brings the header back; `size="sm"` forces the row.

```tsx
import { CodeBlock } from "@zonsh/ui";

export function Commands() {
  return (
    <div className="flex flex-col gap-3">
      <CodeBlock language="bash" code="pnpm add @zonsh/ui" />
      <CodeBlock language="bash" code="pnpm create zon@latest my-app --next" />
    </div>
  );
}
```

### Minimal

No header: the copy button floats level with the first line.

```tsx
import { CodeBlock } from "@zonsh/ui";

export function Minimal() {
  return (
    <CodeBlock>{`pnpm add @zonsh/ui
cp -r node_modules/@zonsh/ui/dist/skills/zon-ui .claude/skills/`}</CodeBlock>
  );
}
```

## Props

| Prop          | Type                                                                           | Default                                               |
| ------------- | ------------------------------------------------------------------------------ | ----------------------------------------------------- |
| `code`        | `string` — or pass it as the child                                             | —                                                     |
| `variant`     | `"region" \| "card"`                                                           | `"region"`                                            |
| `filename`    | `ReactNode`                                                                    | —                                                     |
| `language`    | `string` — label and grammar, e.g. `"tsx"`                                     | —                                                     |
| `highlight`   | `boolean` — colour by `language`                                               | `true`                                                |
| `lineNumbers` | `boolean`                                                                      | `false`                                               |
| `wrap`        | `boolean` — wrap long lines, for prose such as a prompt                        | `false`                                               |
| `copyable`    | `boolean`                                                                      | `true`                                                |
| `size`        | `"sm" \| "default"` — `sm`: the line and the copy button in one row, no header | `sm` for one line without `filename` or `lineNumbers` |
| `labels`      | `{ copy?, copied?, failed? }`                                                  | English                                               |

Other `<figure>` props are forwarded; a height in `className` scrolls the code under the header. A trailing newline is trimmed. Data attributes: `data-size` (`sm` on a one-row block), `data-highlighted` once the code is coloured, `data-highlight-pending` while the colours load.

The copy button reads `messages.codeBlock.copy` and `messages.copyButton`; `labels` wins.

## Brand rules

- **Do** name the `language`: kinds of token are categories, so they take the category tones.
- **Do** let the mono face, indentation and line numbers carry the structure; colour never carries meaning alone.
- **Do** use a filename or "Terminal" as the header.
- **Don't** bring in an editor theme or colour tokens by hand; change a `--code-*` property if one tone has to differ.
- **Don't** round the region variant or give it a shadow; only `card` is an object.

## Accessibility

- The `<pre>` is focusable, so keyboard users can scroll long lines and tall blocks.
- The copy button has an accessible name and announces "Copied" through a polite live region.
- Line numbers are `aria-hidden` and not selectable, so copying by hand takes only the code.

---

- Import: `import { CodeBlock } from "@zonsh/ui"`
- Source: `packages/ui/src/components/code-block.tsx`
