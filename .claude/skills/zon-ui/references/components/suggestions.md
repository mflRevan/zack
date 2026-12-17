# Suggestions

```tsx
import { Suggestion, Suggestions } from "@zonsh/ui";
import * as React from "react";

const prompts = [
  "Which assignments are due this week?",
  "Quiz me on chapter 3",
  "Explain recursion with a short example",
];

export function Basic() {
  const [picked, setPicked] = React.useState<string | null>(null);
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <Suggestions>
        {prompts.map((prompt) => (
          <Suggestion key={prompt} suggestion={prompt} onClick={setPicked} />
        ))}
      </Suggestions>
      <p className="m-0 font-mono text-xs text-muted-foreground">
        {picked ? `Picked: ${picked}` : "Nothing picked yet"}
      </p>
    </div>
  );
}
```

Prompts as 30px raised buttons that wrap. Picking one calls `onClick` with the prompt, to send or to edit first.

## Usage

```tsx
import { Suggestion, Suggestions } from "@zonsh/ui";

<Suggestions>
  <Suggestion suggestion="Which assignments are due this week?" onClick={send} />
</Suggestions>;
```

- `suggestion` — the prompt.
- `onClick` — send it, or fill the prompt bar.
- `disabled` — on `Suggestions`, while a reply streams.

## When to use

- In an empty chat, or under the last reply. Actions that aren't prompts are `Button`s.

## Examples

### While a reply streams

The row dims but stays in place and in the tab order; focus stays on the one just picked. Disable the prompt bar's send too.

```tsx
import { Suggestion, Suggestions } from "@zonsh/ui";
import * as React from "react";

const followUps = ["Make it shorter", "Add a packing list", "What if it rains?"];

const REPLY_TIME = 1500;

/**
 * Picking a follow-up sends it; while the reply streams the row is disabled, so a second prompt
 * can't jump the queue. The suggestions stay where they are, and focus stays on the one picked.
 */
export function WhileStreaming() {
  const [asked, setAsked] = React.useState<string | null>(null);
  const [streaming, setStreaming] = React.useState(false);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  const send = (prompt: string) => {
    setAsked(prompt);
    setStreaming(true);
    timer.current = setTimeout(() => setStreaming(false), REPLY_TIME);
  };
  return (
    <div className="flex w-full max-w-2xl flex-col gap-3">
      <Suggestions disabled={streaming} aria-label="Follow-up questions">
        {followUps.map((prompt) => (
          <Suggestion key={prompt} suggestion={prompt} onClick={send} />
        ))}
      </Suggestions>
      <p aria-live="polite" className="m-0 font-mono text-xs text-muted-foreground">
        {streaming
          ? `Answering “${asked}”…`
          : asked
            ? `Answered “${asked}”`
            : "Plan for a day walk on the coast"}
      </p>
    </div>
  );
}
```

### Fill the prompt instead

For a start rather than a whole question.

```tsx
<Suggestions>
  <Suggestion suggestion="Summarise this week's changes to " onClick={setPrompt}>
    Summarise changes…
  </Suggestion>
  <Suggestion suggestion="Write release notes for " onClick={setPrompt}>
    Release notes…
  </Suggestion>
</Suggestions>
```

### Under a reply

```tsx
<Suggestions>
  {followUps.map((prompt) => (
    <Suggestion key={prompt} suggestion={prompt} onClick={send} />
  ))}
</Suggestions>
```

## Props

| Component     | Prop         | Type                           | Default    |
| ------------- | ------------ | ------------------------------ | ---------- |
| `Suggestions` | `disabled`   | `boolean` — disables every one | `false`    |
| `Suggestion`  | `suggestion` | `string` — the prompt          | —          |
|               | `onClick`    | `(suggestion: string) => void` | —          |
|               | `children`   | a shorter label                | the prompt |

`Suggestion` forwards `Button` props (`disabled` for one alone). `Suggestions` forwards `<div>` props and writes `data-disabled`.

## Brand rules

- **Do** write them as the person would ask: "Which assignments are due this week?", not "Assignment status".
- **Don't** show more than four, or under every reply.

## Accessibility

- Each is a button named by its full prompt, even when truncated or relabelled.
- Disabled, each is `aria-disabled` and stays focusable, so focus isn't lost while the reply streams.

---

- Import: `import { Suggestions, Suggestion } from "@zonsh/ui"`
- Source: `packages/ui/src/components/suggestions.tsx`
