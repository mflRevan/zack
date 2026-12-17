# Conversation

```tsx
import { Conversation, ConversationContent, ConversationScrollButton, Message, MessageContent, MessageText, Response } from "@zonsh/ui";

/* An illustrative conversation, not real data. */
const turns: { from: "user" | "assistant"; text: string }[] = [
  { from: "user", text: "Why did last night's deploy of the docs site fail?" },
  {
    from: "assistant",
    text: "The build stopped at the image step:\n\n- **Install** — finished in 41 seconds.\n- **Build** — failed: `hero.avif` is larger than the 5 MB limit.\n- **Deploy** — skipped, so the site still serves Tuesday's version.",
  },
  { from: "user", text: "When did the image get that big?" },
  {
    from: "assistant",
    text: "It was replaced yesterday at 18:12 with an uncompressed export. The previous file was 640 KB. Nothing else in that commit touches the build.",
  },
  { from: "user", text: "Who replaced it?" },
  {
    from: "assistant",
    text: 'Lea, in the commit "New hero for the autumn release". The message mentions a placeholder, so the large file may not be the final one.',
  },
  { from: "user", text: "Ask Lea for a smaller export, and rerun the deploy once it's in." },
  {
    from: "assistant",
    text: "Done. Lea has a comment on the commit asking for a compressed export, and the deploy will run again when a new version of the file lands. I'll tell you when it's live.",
  },
];

export function Basic() {
  return (
    <div className="flex h-[28rem] w-full max-w-3xl flex-col surface-card [--card-padding:0]">
      <Conversation className="rounded-card" aria-label="Conversation with the assistant">
        <ConversationContent>
          {turns.map((turn, index) => (
            <Message key={index} from={turn.from}>
              <MessageContent>
                {turn.from === "user" ? (
                  <MessageText>{turn.text}</MessageText>
                ) : (
                  <Response>{turn.text}</Response>
                )}
              </MessageContent>
            </Message>
          ))}
        </ConversationContent>
        <ConversationScrollButton />
      </Conversation>
    </div>
  );
}
```

The column of messages in an AI chat. At the end it follows a streaming reply, gliding rather than jumping; scrolled up, it stays put and a round button brings back the latest message.

## Usage

```tsx
import { Conversation, ConversationContent, ConversationScrollButton } from "@zonsh/ui";

<div className="flex h-[40rem] flex-col">
  <Conversation aria-label="Conversation with the assistant">
    <ConversationContent>{/* Message … */}</ConversationContent>
    <ConversationScrollButton />
  </Conversation>
  {/* PromptInput */}
</div>;
```

The props you'll reach for: `aria-label`, `aria-busy` (while a reply streams) and `className`. It fills a flex column (`flex-1 min-h-0`): give the column a height.

## When to use

- Above a `PromptInput`, holding `Message`s. The conversation scrolls; the prompt bar stays in view.
- A fixed list that does not grow needs only `Item`s.

## Examples

### In a card, above the prompt bar

The prompt bar sits under the conversation; mark the log busy while a reply streams.

```tsx
<div className="flex h-[40rem] flex-col surface-card [--card-padding:0]">
  <Conversation aria-label="Conversation with the assistant" aria-busy={streaming} className="rounded-t-card">
    <ConversationContent>
      {messages.map((m) => (
        <Message key={m.id} from={m.from}>
          <MessageContent>
            {m.from === "user" ? <MessageText>{m.text}</MessageText> : <Response>{m.text}</Response>}
          </MessageContent>
        </Message>
      ))}
    </ConversationContent>
    <ConversationScrollButton />
  </Conversation>
  <PromptInput onSubmit={send}>{/* PromptInputTextarea, PromptInputToolbar … */}</PromptInput>
</div>
```

### Another language

The scroll button's name comes from `messages.conversation.scrollToLatest`, or from `label` on one button.

```tsx
<ConversationScrollButton label="Zur neuesten Nachricht" />
```

## Props

| Component                  | Prop         | Type                              | Default                          |
| -------------------------- | ------------ | --------------------------------- | -------------------------------- |
| `Conversation`             | `aria-label` | `string` — name the log           | —                                |
|                            | `aria-busy`  | `boolean` — while a reply streams | —                                |
| `ConversationScrollButton` | `label`      | `string`                          | `"Scroll to the latest message"` |

`Conversation` forwards `div` props — `aria-label`, `ref`, `onScroll` — to the scrolling `log`; `className` and `style` go to its outer element, whose corners the log takes. In a card, give the conversation its corners (`rounded-card`, or `rounded-t-card` above a prompt bar) rather than clipping the card with `overflow-hidden`, which would hide the log's focus ring. `ConversationContent` and the button forward their props.

## Brand rules

- **Do** keep the prompt bar outside the conversation, always in view.
- **Do** let the reader stay where they scrolled. Jumping back down while someone reads is the most common chat bug.
- **Don't** animate each new message in. The reply writing itself out is motion enough.

## Accessibility

- The scrolling area is a focusable `log` region, so it scrolls with the keyboard. Name it with `aria-label`.
- Set `aria-busy` while a reply streams: screen readers then announce the reply once, when complete.
- The scroll button is hidden from assistive tech and the tab order while you are at the end; when shown, it reads "Scroll to the latest message".

### Keyboard

With focus on the log itself (not a control inside it):

| Key                              | What it does                                                                                |
| -------------------------------- | ------------------------------------------------------------------------------------------- |
| ↑ / Page Up / Home / Shift+Space | Scrolls up and stops following the reply                                                    |
| ↓ / Page Down / End / Space      | Scrolls down; back at the end, follows the reply again                                      |
| Tab                              | Reaches the scroll button when it shows; Enter or Space on it scrolls to the latest message |

Keys pressed on a button, field, menu or other widget inside a message stay that widget's.

---

- Import: `import { Conversation, ConversationContent, ConversationScrollButton } from "@zonsh/ui"`
- Source: `packages/ui/src/components/conversation.tsx`
