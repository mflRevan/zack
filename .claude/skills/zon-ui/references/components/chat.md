# Chat

```tsx
import { Button, Conversation, ConversationContent, ConversationScrollButton, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Message, MessageAction, MessageActions, MessageContent, MessageText, PromptInput, PromptInputAttachButton, PromptInputAttachment, PromptInputHeader, PromptInputSubmit, PromptInputTextarea, PromptInputToolbar, PromptInputTools, Reasoning, ReasoningContent, ReasoningTrigger, Response, Separator, Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarProvider, SidebarRail, SidebarTrigger, Source, Sources, SourcesContent, SourcesTrigger, Suggestion, Suggestions, ToolCall, ToolCallInput, ToolCallOutput, type PromptInputStatus } from "@zonsh/ui";
import { EllipsisIcon, PencilIcon, RotateCcwIcon, SquarePenIcon, TrainFrontIcon, Trash2Icon } from "lucide-react";
import * as React from "react";

interface AssistantTurn {
  id: number;
  from: "assistant";
  text: string;
  streaming?: boolean;
  reasoning?: { text: string; duration?: number; streaming?: boolean };
  tool?: boolean;
  sources?: { href: string; title: string }[];
}

type Turn = { id: number; from: "user"; text: string; files?: File[] } | AssistantTurn;

const opening: Turn[] = [
  { id: 1, from: "user", text: "Which trains get me from Berlin to Copenhagen on Friday afternoon?" },
  {
    id: 2,
    from: "assistant",
    reasoning: {
      duration: 3,
      text: "Friday is 9 October. Three trains leave Berlin after noon. Two are direct; the 14:37 has no second-class seats left. The last one needs a change in Hamburg and arrives late.",
    },
    tool: true,
    text: "Three trains leave after noon:\n\n| Leaves | Arrives | Route | Seats |\n| --- | --- | --- | --- |\n| 12:37 | 19:24 | Direct | Both classes |\n| 14:37 | 21:24 | Direct | First class only |\n| 16:37 | 23:41 | Change in Hamburg | Both classes |\n\nThe **12:37** is the easiest: no change, and seats left in both classes.",
    sources: [
      {
        href: "https://example.com/timetables/berlin-copenhagen",
        title: "Berlin – Copenhagen timetable",
      },
    ],
  },
];

const cannedReply =
  "This reply is canned — the docs don't call a model. It arrives in uneven bursts, the way a model API sends it, and is written out evenly anyway, a word at a time, each word coming into focus. The **stop** button in the prompt bar ends it, and the conversation glides along with the text until you scroll up.\n\nScroll up while it writes and a button appears to bring you back to the latest message.";

/* Uneven bursts — characters, and the wait before each — the way a model API delivers a reply. */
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

const followUps = ["Hold a window seat on the 12:37", "What about coming back on Sunday?"];

/** Earlier conversations in the sidebar, newest first; only the open one has turns in this demo. */
const history = [
  {
    label: "Today",
    items: [
      { id: "trip", title: "Berlin to Copenhagen by train" },
      { id: "packing", title: "Packing for four days" },
    ],
  },
  {
    label: "Previous 7 days",
    items: [
      { id: "hotels", title: "Hotels near København H" },
      { id: "bikes", title: "Renting a bike in Copenhagen" },
      { id: "kroner", title: "Euros to kroner, roughly" },
    ],
  },
  {
    label: "September",
    items: [
      { id: "night-trains", title: "Night trains to Stockholm" },
      { id: "rail-pass", title: "Is a rail pass worth it?" },
    ],
  },
];

export function Chat() {
  const [turns, setTurns] = React.useState<Turn[]>(opening);
  const [status, setStatus] = React.useState<PromptInputStatus>("ready");
  const [files, setFiles] = React.useState<File[]>([]);
  const attach = (list: File[]) => setFiles((current) => [...current, ...list]);
  const timers = React.useRef<ReturnType<typeof setTimeout>[]>([]);
  const nextId = React.useRef(3);
  React.useEffect(() => () => timers.current.forEach(clearTimeout), []);

  const updateLast = (patch: (turn: AssistantTurn) => AssistantTurn) =>
    setTurns((list) => {
      const last = list.at(-1);
      return last?.from === "assistant" ? [...list.slice(0, -1), patch(last)] : list;
    });

  const later = (ms: number, fn: () => void) => timers.current.push(setTimeout(fn, ms));

  const send = (text: string) => {
    const attached = files;
    setFiles([]);
    setTurns((list) => [...list, { id: nextId.current++, from: "user", text, files: attached }]);
    setStatus("submitted");
    later(500, () => {
      setTurns((list) => [
        ...list,
        {
          id: nextId.current++,
          from: "assistant",
          text: "",
          streaming: true,
          reasoning: { streaming: true, text: "A simple question, so a simple answer: no tools needed." },
        },
      ]);
      setStatus("streaming");
    });
    later(1700, () =>
      updateLast((t) => ({ ...t, reasoning: { ...t.reasoning!, streaming: false, duration: 1 } })),
    );
    let at = 1800;
    let length = 0;
    for (let i = 0; length < cannedReply.length; i++) {
      const [size, wait] = bursts[i % bursts.length]!;
      at += wait;
      length = Math.min(cannedReply.length, length + size);
      const upTo = length;
      later(at, () => updateLast((t) => ({ ...t, text: cannedReply.slice(0, upTo) })));
    }
    later(at + 60, () => {
      updateLast((t) => ({ ...t, streaming: false }));
      setStatus("ready");
    });
  };

  const stop = () => {
    timers.current.forEach(clearTimeout);
    timers.current = [];
    updateLast((t) => ({
      ...t,
      streaming: false,
      reasoning: t.reasoning && { ...t.reasoning, streaming: false, duration: t.reasoning.duration ?? 1 },
    }));
    setStatus("ready");
  };

  return (
    <SidebarProvider
      collapsible="offcanvas"
      storageKey={null}
      keyboardShortcut={false}
      className="h-[44rem] min-h-0 w-full overflow-hidden surface-container"
    >
      <Sidebar aria-label="Conversations">
        <SidebarHeader>
          <Button variant="secondary" className="w-full justify-start">
            <SquarePenIcon aria-hidden />
            New chat
          </Button>
        </SidebarHeader>
        <SidebarContent>
          {history.map((group) => (
            <SidebarGroup key={group.label}>
              <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
              {group.items.map((item) => (
                <SidebarItem
                  key={item.id}
                  href={`#${item.id}`}
                  current={item.id === "trip"}
                  onClick={(event) => event.preventDefault()}
                >
                  {/* Cut short in the rail: the whole title on hover. */}
                  <span className="truncate" title={item.title}>
                    {item.title}
                  </span>
                </SidebarItem>
              ))}
            </SidebarGroup>
          ))}
        </SidebarContent>
        <SidebarRail />
      </Sidebar>

      <SidebarInset className="min-h-0 overflow-hidden">
        <header className="flex shrink-0 items-center gap-3 border-b border-border/60 py-2 ps-2 pe-3">
          <SidebarTrigger variant="bare" />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <h2 className="m-0 min-w-0 flex-1 truncate font-body text-sm font-medium">
            Berlin to Copenhagen by train
          </h2>
          <Menu>
            <MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label="Conversation actions" />}>
              <EllipsisIcon />
            </MenuTrigger>
            <MenuContent align="end">
              <MenuItem>
                <PencilIcon />
                Rename
              </MenuItem>
              <MenuSeparator />
              <MenuItem>
                <Trash2Icon />
                Delete conversation
              </MenuItem>
            </MenuContent>
          </Menu>
        </header>
        <Conversation aria-label="Conversation with the assistant" aria-busy={status !== "ready"}>
          <ConversationContent>
            {turns.map((turn) =>
              turn.from === "user" ? (
                <Message key={turn.id} from="user">
                  <MessageContent>
                    {turn.files && turn.files.length > 0 && (
                      <div className="flex flex-wrap justify-end gap-2">
                        {turn.files.map((file, i) => (
                          <PromptInputAttachment key={i} file={file} />
                        ))}
                      </div>
                    )}
                    {turn.text && <MessageText>{turn.text}</MessageText>}
                  </MessageContent>
                </Message>
              ) : (
                <Message key={turn.id} from="assistant">
                  <MessageContent>
                    {turn.reasoning && (
                      <Reasoning streaming={turn.reasoning.streaming} duration={turn.reasoning.duration}>
                        <ReasoningTrigger />
                        <ReasoningContent>{turn.reasoning.text}</ReasoningContent>
                      </Reasoning>
                    )}
                    {turn.tool && (
                      <ToolCall name="search_trains" status="completed" icon={<TrainFrontIcon />}>
                        <ToolCallInput
                          input={{
                            from: "Berlin Hbf",
                            to: "København H",
                            date: "2026-10-09",
                            departAfter: "12:00",
                          }}
                        />
                        <ToolCallOutput
                          output={[
                            "12:37 → 19:24 direct",
                            "14:37 → 21:24 direct, 2nd class full",
                            "16:37 → 23:41 via Hamburg",
                          ]}
                        />
                      </ToolCall>
                    )}
                    {(turn.text || !turn.streaming) && (
                      <Response streaming={turn.streaming}>{turn.text}</Response>
                    )}
                    {turn.sources && (
                      <Sources>
                        <SourcesTrigger count={turn.sources.length} />
                        <SourcesContent>
                          {turn.sources.map((s) => (
                            <Source key={s.href} href={s.href} title={s.title} />
                          ))}
                        </SourcesContent>
                      </Sources>
                    )}
                    {!turn.streaming && (
                      <MessageActions>
                        <MessageAction label="Copy" copy={turn.text} />
                        <MessageAction
                          label="Try again"
                          disabled={status !== "ready"}
                          onClick={() => send("Try that again")}
                        >
                          <RotateCcwIcon />
                        </MessageAction>
                      </MessageActions>
                    )}
                  </MessageContent>
                </Message>
              ),
            )}
          </ConversationContent>
          <ConversationScrollButton />
        </Conversation>
        {/* Clear of the home indicator when the chat fills a phone's screen. */}
        <div className="mx-auto flex w-full max-w-3xl flex-col gap-3 px-4 pt-2 pb-[calc(1rem+env(safe-area-inset-bottom))]">
          {/* Always mounted, so the bar under the conversation keeps its height and the stuck log
              does not jump twice per reply: while a reply runs the row fades out and is inert. */}
          <Suggestions
            inert={status !== "ready"}
            className={`transition-opacity duration-(--duration-fade) ease-(--ease) ${status === "ready" ? "" : "opacity-0"}`}
          >
            {followUps.map((prompt) => (
              <Suggestion key={prompt} suggestion={prompt} onClick={send} />
            ))}
          </Suggestions>
          <PromptInput
            status={status}
            onSubmit={send}
            onStop={stop}
            onFiles={attach}
            allowEmpty={files.length > 0}
            aria-label="Ask the assistant"
          >
            {files.length > 0 && (
              <PromptInputHeader>
                {files.map((file, i) => (
                  <PromptInputAttachment
                    key={`${file.name}-${i}`}
                    file={file}
                    onRemove={() => setFiles((current) => current.filter((f) => f !== file))}
                  />
                ))}
              </PromptInputHeader>
            )}
            <PromptInputTextarea placeholder="Ask about your trip" />
            <PromptInputToolbar>
              <PromptInputTools>
                <PromptInputAttachButton onFiles={attach} accept="image/*,.pdf" />
              </PromptInputTools>
              <PromptInputSubmit />
            </PromptInputToolbar>
          </PromptInput>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

An AI chat built from the AI components in the sidebar shell: past conversations by day, the open one's name and menu in the header. Send a message (the reply is canned) to see it stream.

## Usage

```tsx
import {
  Conversation,
  ConversationContent,
  ConversationScrollButton,
  Message,
  MessageContent,
  MessageText,
  PromptInput,
  PromptInputSubmit,
  PromptInputTextarea,
  PromptInputToolbar,
  Response,
} from "@zonsh/ui";

<div className="flex h-[40rem] flex-col">
  <Conversation aria-label="Conversation with the assistant">
    <ConversationContent>
      {messages.map((m) => (
        <Message key={m.id} from={m.role}>
          <MessageContent>
            {m.role === "user" ? (
              <MessageText>{m.text}</MessageText>
            ) : (
              <Response streaming={m.streaming}>{m.text}</Response>
            )}
          </MessageContent>
        </Message>
      ))}
    </ConversationContent>
    <ConversationScrollButton />
  </Conversation>
  <PromptInput status={status} onSubmit={send} onStop={stop}>
    <PromptInputTextarea />
    <PromptInputToolbar>
      <PromptInputSubmit />
    </PromptInputToolbar>
  </PromptInput>
</div>;
```

- `Conversation` — the log that follows the latest message.
- `Message from` + `Response streaming` — one turn.
- `PromptInput status` — send becomes stop while replying.

Map your SDK's messages and status (`useChat`, a fetch stream) onto `from`, `streaming` and `status`.

For a full-page chat, give the column `h-dvh` (not `h-screen`) so it follows a phone's browser bars, and pad the bar with `pb-[calc(1rem+env(safe-area-inset-bottom))]` to clear the home indicator.

Keep follow-up `Suggestions` mounted while a reply runs (`inert` and faded): removing and re-adding them changes the height twice per reply, and the log jumps.

## When to use

- An assistant in a product: answering, drafting, acting with tools.
- One generated paragraph: `Response` alone. Search: `Command` or a list.

## The parts

| Part           | Page         | Job                                                                    |
| -------------- | ------------ | ---------------------------------------------------------------------- |
| `Sidebar`      | Sidebar      | Earlier conversations by day, and New chat; a sheet on phones          |
| `Menu`         | Menu         | Rename or delete the open conversation                                 |
| `Conversation` | Conversation | The scrolling log that sticks to the latest message                    |
| `Message`      | Message      | One turn: a user card or a full-width assistant reply, with actions    |
| `Response`     | Response     | The reply as markdown, streaming, with untrusted input made safe       |
| `Reasoning`    | Reasoning    | The model's thinking, folded under "Thought for n seconds"             |
| `ToolCall`     | Tool Call    | A tool the model used: name, status, parameters and result             |
| `Sources`      | Sources      | The pages an answer cites                                              |
| `Suggestions`  | Suggestions  | Prompts to start from or follow up with                                |
| `PromptInput`  | Prompt Input | The prompt bar: attachments, a growing textarea, tools and send / stop |

## Brand rules

- **Do** keep send the one primary; New chat, message actions, tools and suggestions are secondary, ghost or raised.
- **Do** name conversations by topic in a few words, grouped by day; the open one is the raised row.
- **Do** say when a reply is generated; never pass canned output off as real.
- **Don't** put the reply in a bubble. The user's turn is a card; the reply is the page.
- **Don't** colour turns; colour is for status, like a failed tool call.

## Accessibility

- The conversation is a named `log` region; set `aria-busy` while a reply streams so screen readers announce it once complete, not word by word.
- Every icon button (send, stop, attach, copy, try again) has a name. While a reply is on its way, send is the Stop button or, with nothing to stop, says it is waiting.
- Under reduced motion the shimmer holds still, the reply appears as it arrives, and the conversation jumps rather than glides.
