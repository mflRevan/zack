# Reasoning

```tsx
import { Reasoning, ReasoningContent, ReasoningTrigger } from "@zonsh/ui";

/* Illustrative reasoning, not real data. */
const thoughts = `The question is what can be cooked tonight with what is in the fridge.
There are eggs, spinach, feta and half a bag of rice.
A frittata uses the eggs, spinach and feta, and takes about twenty minutes.
Fried rice needs soy sauce, which is not on the list — so suggest the frittata first.`;

export function Basic() {
  return (
    <div className="w-full max-w-2xl">
      <Reasoning duration={4}>
        <ReasoningTrigger />
        <ReasoningContent>{thoughts}</ReasoningContent>
      </Reasoning>
    </div>
  );
}
```

The model's thinking, folded under a mono trigger; open, it is muted text beside a hairline. The answer is the `Response` under it.

## Usage

```tsx
import { Reasoning, ReasoningContent, ReasoningTrigger } from "@zonsh/ui";

<Reasoning streaming={part.state === "streaming"}>
  <ReasoningTrigger />
  <ReasoningContent>{part.text}</ReasoningContent>
</Reasoning>;
```

The props you'll reach for: `streaming`, `duration`, and `open` / `onOpenChange` to control it.

## When to use

- Above the reply, for models that expose reasoning. Pass the text, or a `Response` for markdown.
- Steps taken with tools are `ToolCall`s; reasoning is the thinking between them.

## Examples

### Streaming

While `streaming`, "Thinking…" shimmers and the panel opens. When it ends, the label gives the time taken (`duration`, or measured) and a second later the panel folds on the slower glide — unless the reader opened or closed it. This demo keeps thinking.

```tsx
import { Reasoning, ReasoningContent, ReasoningTrigger } from "@zonsh/ui";

// thoughts: as in the first example on this page that uses them.

/** Thinking, for as long as the page is open: the finished state is the example above. */
export function Streaming() {
  return (
    <div className="w-full max-w-2xl">
      <Reasoning streaming>
        <ReasoningTrigger />
        <ReasoningContent>{thoughts}</ReasoningContent>
      </Reasoning>
    </div>
  );
}
```

## Props

| Component          | Prop                                    | Type                                      | Default                           |
| ------------------ | --------------------------------------- | ----------------------------------------- | --------------------------------- |
| `Reasoning`        | `streaming`                             | `boolean`                                 | `false`                           |
|                    | `duration`                              | `number` — seconds; measured if not given | —                                 |
|                    | `open` / `defaultOpen` / `onOpenChange` | Base UI `Collapsible` props               | open while streaming              |
| `ReasoningTrigger` | `children`                              | replaces the label                        | Thinking… / Thought for n seconds |

Data attributes: `data-streaming` on the root and the label; `data-panel-open` on the trigger.

`ReasoningTrigger` takes `labels` (`Partial<ReasoningMessages>`: `thinking`, `thoughtBriefly`, `thoughtFor(seconds)`); a `LocaleProvider` sets them for every trigger (`messages.reasoning`).

## Brand rules

- **Do** keep it folded once the answer is there. Readers who want it can open it.
- **Don't** style the reasoning like the answer. It stays muted and smaller.
- **Don't** invent a duration. Pass the real one or let it measure.

## Accessibility

- The trigger is a button with `aria-expanded`; open, the panel's content stays in the reading order.
- Under reduced motion the label breathes in opacity instead of shimmering, and the panel opens and closes instantly.

### Keyboard

| Key           | What it does                                                          |
| ------------- | --------------------------------------------------------------------- |
| Enter / Space | Opens or closes the reasoning from the trigger                        |
| Tab           | Moves from the trigger into the open panel; a closed panel is skipped |

---

- Import: `import { Reasoning, ReasoningTrigger, ReasoningContent } from "@zonsh/ui"`
- Source: `packages/ui/src/components/reasoning.tsx`
