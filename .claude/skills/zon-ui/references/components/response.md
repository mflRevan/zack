# Response

```tsx
import { Response } from "@zonsh/ui";

/* An illustrative reply, not real data. */
const reply = `## Three packages have updates

Two are patch releases; one changes its options.

| Package | Installed | Latest |
| --- | --- | --- |
| image-tools | 2.3.1 | 2.3.4 |
| search-index | 0.9.0 | 0.9.2 |
| charts | 2.4.0 | 3.0.0 |

The **charts** update renames the \`size\` option to \`dimensions\`. To stay on version 2 until you have moved over, hold it back:

\`\`\`ts
await packages.update("charts", { version: "2.4.0", note: "Held until the options move" });
\`\`\`

> A held package misses its patch releases too, so look at it again next month.

See [the upgrade rules](#rules) for when a package is held back instead.`;

export function Basic() {
  return (
    <div className="w-full max-w-2xl">
      <Response>{reply}</Response>
    </div>
  );
}
```

An assistant's reply, rendered from markdown with [marked](https://marked.js.org) in the brand's reading type: Licht Light headings, mono inline code, hairline tables, fenced code as a coloured `CodeBlock`. A table wider than the reply scrolls sideways in its own block; cells wrap between words, never inside one.

## Usage

```tsx
import { Response } from "@zonsh/ui";

<Response streaming={status === "streaming"}>{message.text}</Response>;
```

The props you'll use: `children` (markdown), `streaming`, and `highlight`.

## When to use

- The assistant's content in a `Message`, or any generated text that may contain markdown.
- For text you wrote yourself, use `Prose` or plain elements; Response is for output you do not control.

## Examples

### Streaming

Models send replies in bursts. While `streaming`, Response writes them out evenly — at the arrival pace plus a share of what is waiting, so it never falls behind — a word at a time, each coming into focus from a 2px blur (a plain fade on touch screens). Half-written markdown renders as it will end up: an open fence, a table, a link still arriving. No cursor; the words arriving show it is writing. Only the last blocks are re-parsed, so a long reply stays cheap. `smooth={false}` shows bursts as they arrive.

```tsx
import { Response } from "@zonsh/ui";
import * as React from "react";

// reply: as in the first example on this page that uses them.

/*
 * How a model API delivers a reply: in bursts of uneven size at uneven intervals. The same
 * schedule plays every time.
 */
const bursts = [
  [24, 120],
  [70, 260],
  [16, 90],
  [118, 380],
  [38, 140],
  [92, 300],
  [12, 70],
  [64, 220],
] as const;

/** How long the finished reply stays before it is written out again. */
const REST_MS = 2000;

export function Streaming() {
  // Starts part-way through, so the half-written table shows at once. Under reduced motion it
  // stays there; otherwise the reply writes itself out, rests, and starts again, for as long as
  // the page is open.
  const start = Math.round(reply.length * 0.42);
  const [length, setLength] = React.useState(start);
  React.useEffect(() => {
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
    let delivered = start;
    let step = 0;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      if (delivered >= reply.length) {
        timer = setTimeout(() => {
          delivered = 0;
          setLength(0);
          next();
        }, REST_MS);
        return;
      }
      const [size, wait] = bursts[step++ % bursts.length]!;
      timer = setTimeout(() => {
        delivered = Math.min(reply.length, delivered + size);
        setLength(delivered);
        next();
      }, wait);
    };
    next();
    return () => clearTimeout(timer);
  }, [start]);
  return (
    <div className="w-full max-w-2xl">
      <Response streaming={length < reply.length}>{reply.slice(0, length)}</Response>
    </div>
  );
}
```

### Safe with model output

A model repeats what it read, and that text can attack the app showing it (prompt injection): a script, a `javascript:` link, an image whose address leaks the conversation. So every reply is untrusted: raw HTML shows as text, links keep only `http(s)`, `mailto`, in-page and relative targets (external ones open in a new tab with no opener), and images become links instead of loading.

A reply can also be slow to parse — thousands of unclosed `*`, `_` or `[`, deep nesting — and a stream is re-parsed every word. Response judges each paragraph first: one that would take too long shows as plain text with its line breaks, and nesting stops at 24 levels. Normal replies never trip this, and server and browser draw the same thing.

```tsx
import { Response } from "@zonsh/ui";

export function SafeOutput() {
  return (
    <div className="w-full max-w-2xl">
      <Response>
        {
          'Raw HTML is shown as text: <img src="x" onerror="alert(1)">. So is a <kbd> tag, and the <img/src=x onerror=alert(2)> after it.\n\nA [javascript: link](javascript:alert(1)) keeps only its text, a [web link](https://zon.sh) opens in a new tab, and an image becomes a link instead of loading: ![Brand guide](https://zon.sh/ui/brand.md).'
        }
      </Response>
    </div>
  );
}
```

## Props

| Prop        | Type                                                                                    | Default |
| ----------- | --------------------------------------------------------------------------------------- | ------- |
| `children`  | `string` — the reply as markdown                                                        | —       |
| `streaming` | `boolean` — close unfinished markdown and write the reply out evenly                    | `false` |
| `smooth`    | `boolean` — a word at a time, each coming into focus; a fade alone under reduced motion | `true`  |
| `highlight` | `boolean` — colour fenced code by its fence language                                    | `true`  |

It forwards `div` props. Data attributes: `data-streaming` while it is still writing. Task list boxes are named from `messages.response` (`done`, `todo`).

## Brand rules

- **Do** let the model write markdown; headings, lists and tables read better than walls of text.
- **Do** leave fenced code to `CodeBlock`: coloured in the zon theme by the fence's language (` ```tsx `), mono without one.
- **Don't** render model output with your own `dangerouslySetInnerHTML` without the same rules.

## Accessibility

- The reply is real HTML: headings, lists and tables keep their semantics.
- A table's block takes focus, so a table that scrolls sideways can be scrolled with the arrow keys.
- `aria-busy` is set while it writes, so assistive tech reads the reply once it is complete.
- Under reduced motion the reply keeps its even pace, and each word fades in without the blur.

---

- Import: `import { Response } from "@zonsh/ui"`
- Source: `packages/ui/src/components/response.tsx`
