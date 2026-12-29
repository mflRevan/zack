# Copy Button

```tsx
import { CopyButton } from "@zonsh/ui";

export function Basic() {
  return (
    <div className="flex items-center gap-2">
      <span className="font-mono text-sm text-foreground-soft">Order ord_4812_kq2m</span>
      <CopyButton value="ord_4812_kq2m" labels={{ copy: "Copy order ID" }} />
    </div>
  );
}
```

A raised 30px circle with a copy icon. Pressed, it copies the value, the icon turns into a check for 1.5 seconds, and a polite live region says "Copied". The icons cross-fade in place, so the size never changes. Where the Clipboard API is blocked (`http:`, an iframe without permission) it falls back to the older copy command; if that fails, it shows a cross and says "Couldn't copy". `CodeBlock` uses it.

## Usage

```tsx
import { CopyButton } from "@zonsh/ui";

<CopyButton value="ord_4812_kq2m" labels={{ copy: "Copy order ID" }} />;
```

The props you'll reach for: `value`, `labels`, `variant`.

## When to use

- Beside a value people paste elsewhere: an ID, an API key, an invite link, a command, a colour.
- Icon-only beside the value; labelled (`children`) when it stands apart, or is a small panel's main action.
- In an `InputGroup`: `render={<InputGroupButton size="icon" />}`.
- For code, `CodeBlock` has one built in.

## Examples

### In an input group

An API key in a read-only `InputGroup`. The button takes `InputGroupButton`'s inset size and icon; CopyButton adds the click and the name.

```tsx
import { CopyButton, Field, FieldDescription, FieldLabel, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@zonsh/ui";

export function ApiKey() {
  const key = "zon_test_8Hq2Lm4Vx7PaR3sT";
  return (
    <Field className="w-full max-w-sm">
      <FieldLabel>Test API key</FieldLabel>
      <InputGroup>
        <InputGroupInput readOnly value={key} className="font-mono text-[13px] pointer-coarse:text-base" />
        <InputGroupAddon align="inline-end">
          <CopyButton
            value={key}
            labels={{ copy: "Copy API key" }}
            render={<InputGroupButton variant="ghost" size="icon" />}
          />
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>
        Works against the test workspace only. Keep it out of your repository.
      </FieldDescription>
    </Field>
  );
}
```

### Labelled

With children: a 30px labelled button whose label reads `labels.copied` for a moment, keeping the width of the longer label.

```tsx
import { CopyButton } from "@zonsh/ui";

export function InviteLink() {
  const link = "https://notes.example.com/join/garden-club";
  return (
    <div className="flex w-full max-w-md flex-col gap-3">
      <div className="flex flex-col gap-1">
        <span className="text-sm font-medium text-foreground">Invite to “Garden club”</span>
        <span className="text-[13px] text-muted-foreground">
          Anyone with the link can read and comment on the notebook.
        </span>
      </div>
      <div className="flex items-center gap-2">
        <span className="min-w-0 flex-1 truncate font-mono text-[13px] text-foreground-soft">{link}</span>
        <CopyButton value={link} labels={{ copied: "Link copied" }}>
          Copy link
        </CopyButton>
      </div>
    </div>
  );
}
```

### Ghost, in a list

`variant="ghost"` for dense rows. `value` can be a function, read at the click. It may return a promise, but a slow one can lose the click's permission to write, so prefer text you already have. If it throws or rejects: the cross, the announcement and `onError`.

```tsx
import { CopyButton } from "@zonsh/ui";

export function Ghost() {
  const commits = [
    { sha: "9f3c2e1", message: "Fix the totals row in the export" },
    { sha: "4b81d07", message: "Add the reading list to the course page" },
    { sha: "e27a5c9", message: "Bump the image cache to a day" },
  ];
  return (
    <ul className="m-0 flex w-full max-w-md list-none flex-col p-0">
      {commits.map((commit) => (
        <li
          key={commit.sha}
          className="flex items-center gap-3 border-b border-border/60 py-1.5 last:border-b-0"
        >
          <span className="font-mono text-xs text-muted-foreground tabular-nums">{commit.sha}</span>
          <span className="min-w-0 flex-1 truncate text-sm">{commit.message}</span>
          <CopyButton
            variant="ghost"
            value={() => commit.sha}
            labels={{ copy: `Copy commit ${commit.sha}` }}
          />
        </li>
      ))}
    </ul>
  );
}
```

## Props

| Prop      | Type                                                                            | Default                                 |
| --------- | ------------------------------------------------------------------------------- | --------------------------------------- |
| `value`   | `string \| () => string \| Promise<string>` — a function is read on the click   | required                                |
| `labels`  | `{ copy?, copied?, failed? }`                                                   | `"Copy"`, `"Copied"`, `"Couldn't copy"` |
| `timeout` | `number` — ms the check or cross stays                                          | `1500`                                  |
| `onCopy`  | `(text) => void`                                                                | —                                       |
| `onError` | `(error) => void` — the clipboard refused, or `value` threw or rejected         | —                                       |
| `variant` | `Button` variants                                                               | `"secondary"`                           |
| `size`    | `Button` sizes                                                                  | `"icon-sm"`, or `"sm"` with children    |
| `render`  | an element to draw instead of `Button`, e.g. `<InputGroupButton size="icon" />` | —                                       |

Other `Button` props are forwarded. Data attributes: `data-copied` while the check shows, `data-copy-failed` after a failure; through `render` it keeps that element's `data-slot` and adds `data-copy-button`.

A `LocaleProvider` sets the three labels for every CopyButton (`messages.copyButton`); `labels` wins for one in particular.

## Brand rules

- **Do** name what it copies: "Copy API key", "Copy invite link" — a page often has several.
- **Do** keep it beside the value it copies.
- **Don't** add a toast: the check and announcement confirm it.
- **Don't** make it the primary; copying is never a view's outcome.

## Accessibility

- An icon-only button is named by `labels.copy` and keeps that name; after a click a polite live region says `labels.copied` (or `labels.failed`) once. A labelled one is named by its label.
- The icons are `aria-hidden`.
- A failure is shown with a cross and announced in words, never colour alone.

---

- Import: `import { CopyButton } from "@zonsh/ui"`
- Source: `packages/ui/src/components/copy-button.tsx`
