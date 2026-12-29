# Code Highlight

```tsx
import { CodeBlock, Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

/* Illustrative sources. */
const samples = [
  {
    language: "tsx",
    filename: "use-online.ts",
    code: `import { useSyncExternalStore } from "react";

/** The same zon theme across languages. */
export function Languages() {
  return (
    <Tabs defaultValue="tsx" className="w-full max-w-2xl">
      <TabsList>
        {samples.map((s) => (
          <TabsTab key={s.language} value={s.language}>
            {s.language}
          </TabsTab>
        ))}
      </TabsList>
      {samples.map((s) => (
        <TabsPanel key={s.language} value={s.language}>
          <CodeBlock variant="card" filename={s.filename} language={s.language} code={s.code} />
        </TabsPanel>
      ))}
    </Tabs>
  );
}
```

Syntax colours for `CodeBlock`, a `Response`'s fenced code and a `ToolCall`'s parameters and result, with [Shiki](https://shiki.style) and VS Code's own grammars. The zon theme gives one category tone per kind of token, greys for comments and punctuation, status colours for diff lines, in light and dark.

## Usage

Nothing to set up: Shiki comes with `@zonsh/ui`.

```tsx
import { CodeBlock } from "@zonsh/ui";

<CodeBlock language="tsx" code={source} />;
```

The props you'll reach for: `language` and `highlight` on `CodeBlock` (`highlight` also on `Response` and `ToolCall`), and `registerCodeLanguage` for a language not in the list.

Shiki (JavaScript regex engine, no WebAssembly) loads the first time a block asks for colour, each grammar on first use. Until then, on the server, and for an unknown language, the block is plain mono, so nothing shifts. A page without a coloured block never loads Shiki; a build without the three components leaves it out. Once loaded, tokenising is synchronous, so a streaming reply colours as it is written.

## When to use

- Always, unless a block has a reason to be plain: it is the default.
- `highlight={false}` keeps a block mono, e.g. one that shows output rather than code.

## Languages

Coloured, under their usual names: JavaScript (`js`, `mjs`, `cjs`), TypeScript (`ts`), JSX, TSX, JSON, JSONC, HTML, CSS, SCSS, Markdown (`md`), MDX, YAML (`yml`), TOML, XML (`svg`), shell (`bash`, `sh`, `shell`, `zsh`), shell sessions (`console`), PowerShell, Dockerfile, diff, SQL, GraphQL, Python (`py`), Go, Rust (`rs`), Java, Kotlin, Swift, C, C++, C# (`cs`), PHP, Ruby (`rb`), INI, dotenv (`env`), Vue and Svelte. `codeLanguages()` lists every name. Any other language stays mono.

Each grammar is its own lazy chunk, not one of Shiki's 230-odd. To colour another, register it once in client code before the blocks render: the grammar's id, then other fence names. It stays lazy.

```ts
import { registerCodeLanguage } from "@zonsh/ui";

registerCodeLanguage(["elixir", "ex"], () => import("shiki/langs/elixir.mjs"));
registerCodeLanguage("terraform", () => import("shiki/langs/terraform.mjs"));
```

With pnpm, `pnpm add shiki` to import its grammars yourself.

## Shiki HTML of your own

For highlighted HTML of your own — on the server or in a Markdown pipeline — use Shiki with `zonCodeTheme`. Its colours are the `--code-*` properties, set on every `pre.shiki` too, so output follows light and dark. It is plain data, usable in a server component.

```ts
import { codeToHtml } from "shiki";
import { zonCodeTheme } from "@zonsh/ui";

const html = await codeToHtml(source, { lang: "tsx", theme: zonCodeTheme });
```

`highlight` (default `true`) and `language` are props of `CodeBlock`; `highlight` is also on `Response` and `ToolCall`.

## The zon code theme

| Token                          | Property                       | Colour                        |
| ------------------------------ | ------------------------------ | ----------------------------- |
| Keywords, `this`               | `--code-keyword`               | `--tone-violet`               |
| Strings                        | `--code-string`                | `--tone-lime`                 |
| Template parts, regex, escapes | `--code-string-expression`     | `--tone-aqua`                 |
| Numbers, constants             | `--code-constant`              | `--tone-orange`               |
| Functions, headings            | `--code-function`              | `--tone-blue`                 |
| Types, classes                 | `--code-type`                  | `--tone-aqua`                 |
| Tags, components               | `--code-tag`                   | `--tone-magenta`              |
| Attributes, keys, properties   | `--code-attribute`             | `--tone-blue`                 |
| Comments                       | `--code-comment`               | `--muted-foreground`          |
| Punctuation, operators         | `--code-punctuation`           | `--foreground-soft`           |
| Added / removed lines          | `--code-inserted` / `-deleted` | `--success` / `--destructive` |

Each colour is mixed 18% toward `--foreground`, so 13px code clears 4.5:1 in light and dark (5.8:1 and up). Set per block, so a forced `.theme-dark` region gets its own; override one on a block or ancestor.

## Brand rules

- **Do** keep the zon theme: kinds of token are categories, so they take the category tones.
- **Do** name the language of every block.
- **Don't** bring in an editor theme or colour tokens by hand; change a `--code-*` property if one tone has to differ.

## Accessibility

- Every token colour, comments included, clears 4.5:1 against the code surface in light and dark.
- Colour never carries meaning alone: the code reads the same in mono, and a screen reader hears only the text.
- The code is rendered as React text, never as HTML, so it is safe with untrusted input such as model output.
- Until its grammar loads, a block shows plain mono; colours arrive in place, nothing moving or announced. Long code is coloured a slice at a time.
- Code keeps `dir="ltr"` on a right-to-left page.
- The block is focusable, so overflowing code scrolls with the arrow keys; focus is the usual 2px `--control-focus` outline.

---

- Import: `import { zonCodeTheme, registerCodeLanguage, codeLanguages } from "@zonsh/ui"`
