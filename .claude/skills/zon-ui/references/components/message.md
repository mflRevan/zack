# Message

```tsx
import { Message, MessageAction, MessageActions, MessageContent, MessageText, Response } from "@zonsh/ui";
import { PencilIcon, RotateCcwIcon, ThumbsDownIcon, ThumbsUpIcon } from "lucide-react";

/* An illustrative conversation, not real data. */
const answer = `Four things are on your list this week:

- **Finish the chapter draft** — due Thursday; two sections left.
- **Book the dentist** — the practice opens at 8:00.
- **Return the library books** — due Friday.
- **Plan Saturday's hike** — waiting on the weather.

Want me to block time for the draft tomorrow morning?`;

export function Basic() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-6">
      <Message from="user">
        <MessageContent>
          <MessageText>What is on my list for this week?</MessageText>
          <MessageActions>
            <MessageAction label="Edit">
              <PencilIcon />
            </MessageAction>
            <MessageAction label="Copy" copy="What is on my list for this week?" />
          </MessageActions>
        </MessageContent>
      </Message>
      <Message from="assistant">
        <MessageContent>
          <Response>{answer}</Response>
          <MessageActions>
            <MessageAction label="Copy" copy={answer} />
            <MessageAction label="Try again">
              <RotateCcwIcon />
            </MessageAction>
            <MessageAction label="Good response">
              <ThumbsUpIcon />
            </MessageAction>
            <MessageAction label="Bad response">
              <ThumbsDownIcon />
            </MessageAction>
          </MessageActions>
        </MessageContent>
      </Message>
    </div>
  );
}
```

One turn of a conversation. A **user** message is a 20px card at the end (the left, right to left), sized to its text, at most 80% wide. An **assistant** message is plain text across the full width — no bubble, avatar or mark — so a long answer reads like a document. `MessageActions` holds 30px ghost icon buttons with tooltips.

## Usage

```tsx
import { Message, MessageContent, MessageText, Response } from "@zonsh/ui";

<Message from="user">
  <MessageContent>
    <MessageText>What is on my list for this week?</MessageText>
  </MessageContent>
</Message>;

<Message from="assistant">
  <MessageContent>
    <Response>{reply}</Response>
  </MessageContent>
</Message>;
```

- `from` — `"user"`, `"assistant"`, or `"other"` for another person.
- `label` on `MessageAction` — tooltip and accessible name.
- `copy` on `MessageAction` — makes it a `CopyButton`: `<MessageAction label="Copy" copy={text} />`. Its icon turns to a check (a cross if the clipboard refuses) and "Copied" is announced; an `onClick` with a clipboard call gives no answer.

## When to use

- Every turn in a `Conversation`: a `Response` for markdown, `MessageText` for plain text. `Reasoning`, `ToolCall` and `Sources` go in the assistant's `MessageContent`, around the `Response`.
- A chat between people: `from="user"` for the signed-in person, `"other"` for the rest.

## Examples

### Plain text

`MessageText` keeps line breaks and wraps long words.

```tsx
import { Message, MessageContent, MessageText } from "@zonsh/ui";

export function PlainText() {
  return (
    <div className="flex w-full max-w-2xl flex-col gap-6">
      <Message from="user">
        <MessageContent>
          <MessageText>
            {"Draft a message to Mira.\nAsk if we can move Thursday's review to Friday."}
          </MessageText>
        </MessageContent>
      </Message>
      <Message from="assistant">
        <MessageContent>
          <MessageText>
            {
              "Hi Mira,\n\ncould we move Thursday's review to Friday morning? One more day would let me finish the last two sections first.\n\nThanks!"
            }
          </MessageText>
        </MessageContent>
      </Message>
    </div>
  );
}
```

### Between people

`from="other"` sits at the start in a flat bubble on the hover fill, at most 80% wide. Add a `MessageAvatar` when more than two people talk or the face helps.

```tsx
import { Message, MessageAction, MessageActions, MessageAvatar, MessageContent, MessageText } from "@zonsh/ui";

/* A sample chat between two people: you, and Lena from the bakery around the corner. */
export function BetweenPeople() {
  return (
    <div role="log" aria-label="Chat with Lena Hoffmann" className="flex w-full max-w-xl flex-col gap-4">
      <Message from="other">
        <MessageAvatar name="Lena Hoffmann" />
        <MessageContent>
          <MessageText>Morning! The rye loaves are out of the oven. Still want two for Saturday?</MessageText>
        </MessageContent>
      </Message>
      <Message from="user">
        <MessageContent>
          <MessageText>Yes please, two. Could you slice one of them?</MessageText>
        </MessageContent>
      </Message>
      <Message from="other">
        <MessageAvatar name="Lena Hoffmann" />
        <MessageContent>
          <MessageText>Of course. They'll be at the counter from 8:00 under your name.</MessageText>
          <MessageActions>
            <MessageAction
              label="Copy"
              copy="Of course. They'll be at the counter from 8:00 under your name."
            />
          </MessageActions>
        </MessageContent>
      </Message>
    </div>
  );
}
```

### Failed

When a reply breaks off, keep what arrived and put a `MessageError` under it: a destructive line with an icon and words, and "Try again" with `onRetry`. `retrying` shows a spinner and ignores clicks. An unsent user message takes the same line ("Not sent.").

```tsx
import { Message, MessageAction, MessageActions, MessageContent, MessageError, MessageText, Response } from "@zonsh/ui";
import * as React from "react";

const fullNotes = `Three decisions came out of Tuesday's meeting:

- **The launch moves to 3 November**, so the help pages can be translated first.
- **Mira owns the pricing page**; a draft is due next Wednesday.
- **The beta stays open** until the launch, with no new sign-ups after 20 October.`;

const brokenNotes = `Three decisions came out of Tuesday's meeting:

- **The launch moves to 3 November**, so the help pages`;

const RETRY_LATENCY = 900;

/**
 * A reply that broke off: what arrived stays, the error says what happened under it, and "Try
 * again" asks once more — here it then comes through in full.
 */
export function Failed() {
  const [status, setStatus] = React.useState<"failed" | "retrying" | "done">("failed");
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  const retry = () => {
    setStatus("retrying");
    timer.current = setTimeout(() => setStatus("done"), RETRY_LATENCY);
  };
  return (
    <div className="flex w-full max-w-2xl flex-col gap-6">
      <Message from="user">
        <MessageContent>
          <MessageText>Summarise the notes from Tuesday's meeting.</MessageText>
        </MessageContent>
      </Message>
      <Message from="assistant">
        <MessageContent>
          <Response>{status === "done" ? fullNotes : brokenNotes}</Response>
          {status === "done" ? (
            <MessageActions>
              <MessageAction label="Copy" copy={fullNotes} />
            </MessageActions>
          ) : (
            <MessageError onRetry={retry} retrying={status === "retrying"}>
              The connection dropped, and the reply stopped partway.
            </MessageError>
          )}
        </MessageContent>
      </Message>
    </div>
  );
}
```

## Props

| Component       | Prop                     | Type                                                                   | Default |
| --------------- | ------------------------ | ---------------------------------------------------------------------- | ------- |
| `Message`       | `from`                   | `"user" \| "assistant" \| "other"` — `other`: another person           | —       |
| `MessageAvatar` | `name` / `src` / `size`  | `Avatar` props, or a mark as children, always 32px — rarely needed     | —       |
| `MessageAction` | `label`                  | `string` — tooltip and accessible name                                 | —       |
| `MessageAction` | `copy`                   | `string \| () => string \| Promise<string>` — makes it the copy action | —       |
| `MessageAction` | `onCopy` / `onCopyError` | with `copy`: called once copied, or when it failed                     | —       |
| `MessageError`  | `onRetry`                | `() => void` — shows "Try again"                                       | —       |
| `MessageError`  | `retrying`               | `boolean` — the retry is on its way                                    | `false` |
| `MessageError`  | `labels`                 | `Partial<MessageMessages>` — `failed`, `retry`                         | English |

`MessageAction` forwards `Button` props (`onClick`, `disabled`). `MessageError` forwards `<div>` props; its words come from a `LocaleProvider` (`messages.message`) or `labels`. Data attributes: `data-from` on the message.

## Brand rules

- **Do** keep the assistant flat and the user in a card; that tells turns apart without colour.
- **Do** keep actions to what people use: copy, try again, rate. Four at most.
- **Don't** give the assistant a face — no avatar, mark or icon. The reply needs the full width.
- **Don't** give every message a person's avatar. `MessageAvatar` is for group chats; show the user's own only if the product shows it elsewhere.

## Accessibility

- Actions are named buttons ("Copy", "Try again") with tooltips. Under the assistant they always show; under others, on hover and whenever focus is in the message (Tab reaches them while hidden), and always on touch (`pointer: coarse`), where a hidden button would still take the tap.
- `MessageError` is `role="alert"`, read out as it appears, in words — never colour alone.
- Turns are identified by their place in the log, not by a picture. A mark passed as `MessageAvatar` children is decorative (`aria-hidden`).

---

- Import: `import { Message, MessageAvatar, MessageContent, MessageText, MessageActions, MessageAction, MessageError } from "@zonsh/ui"`
- Source: `packages/ui/src/components/message.tsx`
