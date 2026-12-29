import { useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Avatar,
  Button,
  Empty,
  EmptyDescription,
  EmptyMedia,
  EmptyTitle,
  KbdShortcut,
  Menu,
  MenuContent,
  MenuItem,
  MenuTrigger,
  MenuSeparator,
  Separator,
  Skeleton,
  Tag,
  TagsInput,
  Textarea,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
  toast,
} from "@zonsh/ui";
import {
  ArchiveIcon,
  ArrowLeftIcon,
  BotIcon,
  CheckIcon,
  NoteIcon,
  FileIcon,
  FlagIcon,
  ForwardIcon,
  ImageIcon,
  MailIcon,
  MoreHorizontalIcon,
  ReplyAllIcon,
  ReplyIcon,
  Trash2Icon,
} from "./icons";
import { AgentTrail } from "./activity";
import { Suspense, lazy, useEffect, useRef, useState } from "react";
import { type Address, type MessageDetail, api } from "./api";
import { addressList, fileSize, fullDate, shortDate, who } from "./format";
import { LoadError } from "./load-error";
import { literal } from "./mailtext";
import { type ComposeInit, has, isFollowup, listsThreads, useAccountLooks, useAccounts, useApp, useMailActions } from "./state";
import { ThreadTimes } from "./when";

// Markdown rendering is only needed for the few conversations with a note.
const Note = lazy(() => import("./note"));

export function Reader() {
  const { selected, select } = useApp();
  const { flag } = useMailActions();
  const q = useQuery({ queryKey: ["message", selected], queryFn: () => api.message(selected!), enabled: selected !== null });

  // Opening a message marks it read, like every mail client people like.
  const m = q.data;
  useEffect(() => {
    if (m && !has(m, "seen")) flag([m.id], "seen", true);
  }, [m?.id]); // eslint-disable-line react-hooks/exhaustive-deps

  if (selected === null)
    return (
      <Empty className="h-full">
        <EmptyMedia>
          <MailIcon />
        </EmptyMedia>
        <EmptyTitle>No message open</EmptyTitle>
        <EmptyDescription>
          Pick one from the list, or move with <KbdShortcut keys={["J"]} /> and <KbdShortcut keys={["K"]} />.
        </EmptyDescription>
      </Empty>
    );
  if (!m && q.isError)
    return (
      <div className="flex h-full flex-col">
        <Button variant="ghost" size="icon-sm" aria-label="Back to list" className="m-1.5 md:hidden" onClick={() => select(null)}>
          <ArrowLeftIcon />
        </Button>
        <LoadError title="Couldn't open this message" error={q.error} onRetry={() => void q.refetch()} />
      </div>
    );
  if (!m) return <ReaderSkeleton />;

  return (
    <article className="@container flex h-full min-h-0 flex-col" aria-label={m.subject}>
      <Toolbar m={m} onBack={() => select(null)} />
      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="z-reader mx-auto flex flex-col gap-6 py-8">
          <h2 className="m-0 font-heading text-[30px] leading-[1.12] font-light tracking-[-0.02em]">
            {m.subject || "(no subject)"}
          </h2>
          <div className="flex items-start gap-3">
            <Avatar name={who(m.from)} />
            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-baseline gap-x-2">
                <span className="text-sm font-medium">{who(m.from)}</span>
                {m.from?.name && <span className="min-w-0 truncate text-xs text-muted-foreground">{m.from.email}</span>}
                <time className="font-mono text-[11px] text-muted-foreground @2xl:ms-auto" dateTime={m.date}>
                  {fullDate(m.date)}
                </time>
              </div>
              <div className="truncate text-xs text-muted-foreground">
                to {addressList(m.to) || "undisclosed recipients"}
                {m.cc?.length ? ` · cc ${addressList(m.cc)}` : ""}
              </div>
            </div>
          </div>
          <AgentTrail id={m.id} touched={m.touched} />
          {/* Keyed: a note being written, an opened message or loaded images belong to one mail only. */}
          <ThreadPanel key={`panel-${m.id}`} id={m.id} />
          {(m.thread_size ?? 1) > 1 && <Conversation key={`thread-${m.id}`} id={m.id} current={m.id} />}
          {m.attachments?.length ? <Attachments m={m} /> : null}
          <Separator />
          {m.has_html ? <HtmlBody key={`body-${m.id}`} id={m.id} text={m.text} /> : <TextBody text={m.text} />}
        </div>
      </div>
    </article>
  );
}

/** The other messages of this conversation, collapsed; click one to read it inline. */
function Conversation({ id, current }: { id: number; current: number }) {
  const q = useQuery({ queryKey: ["thread", id], queryFn: () => api.thread(id) });
  const [open, setOpen] = useState<number | null>(null);
  const others = (q.data ?? []).filter((x) => x.id !== current);
  if (!others.length) return null;
  return (
    <section aria-label="Earlier in this conversation" className="flex flex-col">
      <p className="m-0 mb-2 font-mono text-[11px] tracking-wide text-muted-foreground uppercase">
        {others.length + 1} messages in this conversation
      </p>
      <ul className="m-0 flex list-none flex-col p-0">
        {others.map((x) => (
          <li key={x.id} className="border-t border-border/50 first:border-t-0">
            <button
              type="button"
              onClick={() => setOpen(open === x.id ? null : x.id)}
              aria-expanded={open === x.id}
              className="flex w-full cursor-default items-baseline gap-3 rounded-[7px] px-2 py-2 text-left hover:bg-foreground/[0.03]"
            >
              <span className="w-28 shrink-0 truncate text-[13px] font-medium @lg:w-40">{who(x.from)}</span>
              <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">{x.preview || x.subject}</span>
              <span className="shrink-0 font-mono text-[11px] text-muted-foreground" title={fullDate(x.date)}>
                {x.folder.replace(/^\[Gmail\]\//, "")} · {shortDate(x.date)}
              </span>
            </button>
            {open === x.id && <InlineMessage id={x.id} />}
          </li>
        ))}
      </ul>
    </section>
  );
}

/** A part of the open mail that couldn't be loaded. */
function Failed({ what, error, onRetry }: { what: string; error: Error; onRetry: () => void }) {
  return (
    <div role="alert" className="flex items-center gap-3 py-2 text-sm">
      <span className="min-w-0 flex-1 text-muted-foreground">
        Couldn't load the {what}: {error.message}
      </span>
      <Button variant="secondary" size="sm" onClick={onRetry}>
        Try again
      </Button>
    </div>
  );
}

function InlineMessage({ id }: { id: number }) {
  const q = useQuery({ queryKey: ["message", id], queryFn: () => api.message(id) });
  if (!q.data)
    return q.isError ? (
      <Failed what="message" error={q.error} onRetry={() => void q.refetch()} />
    ) : (
      <Skeleton lines={4} className="my-2 text-sm" />
    );
  const m = q.data;
  return (
    <div className="flex flex-col gap-3 px-2 pt-1 pb-4">
      <div className="text-xs text-muted-foreground">to {addressList(m.to)}</div>
      {m.attachments?.length ? <Attachments m={m} /> : null}
      {m.has_html ? <HtmlBody id={m.id} text={m.text} /> : <TextBody text={m.text} />}
    </div>
  );
}

function Toolbar({ m, onBack }: { m: MessageDetail; onBack: () => void }) {
  const { compose, visible, select, view, query } = useApp();
  const { flag, move, handled } = useMailActions();
  const looks = useAccountLooks();
  const me = useAccounts().data?.find((a) => a.id === m.account)?.email;
  const whole = listsThreads(view, query);
  const flagged = has(m, "flagged");
  const next = () => {
    const list = visible.current;
    const i = list.findIndex((x) => x.id === m.id);
    select(list[i + 1]?.id ?? list[i - 1]?.id ?? null);
  };
  const replyAll = () => compose(replyTo(m, true, me));
  const forwardIt = () => compose(forward(m));
  const unread = () => flag([m.id], "seen", false);
  // On a phone, `wide` ones are in the menu instead: the bar has room for the common few.
  const act = (label: string, keys: string[], icon: React.ReactNode, run: () => void, wide = false) => (
    <Tooltip>
      <TooltipTrigger render={<Button variant="ghost" size="icon-sm" className={wide ? "max-md:hidden" : undefined} aria-label={label} onClick={run} />}>{icon}</TooltipTrigger>
      <TooltipContent>
        {label} <KbdShortcut keys={keys} />
      </TooltipContent>
    </Tooltip>
  );
  return (
    <div className="flex shrink-0 items-center gap-1 border-b border-border/60 px-3 py-1.5">
      <Button variant="ghost" size="icon-sm" aria-label="Back to list" className="md:hidden" onClick={onBack}>
        <ArrowLeftIcon />
      </Button>
      {act("Reply", ["R"], <ReplyIcon />, () => compose(replyTo(m, false, me)))}
      {act("Reply all", ["A"], <ReplyAllIcon />, replyAll, true)}
      {act("Forward", ["F"], <ForwardIcon />, forwardIt, true)}
      <Separator orientation="vertical" className="mx-1 my-auto h-4 min-h-0 self-center" />
      {act("Archive", ["E"], <ArchiveIcon />, () => (next(), move(m, "archive", "Archived.", whole)))}
      {act("Delete", ["#"], <Trash2Icon />, () => (next(), move(m, "trash", "Moved to Trash.", whole)))}
      {act(flagged ? "Unflag" : "Flag", ["S"], <FlagIcon className={flagged ? "text-warning" : undefined} />, () =>
        flag([m.id], "flagged", !flagged),
      )}
      {act("Mark as unread", ["U"], <MailIcon />, unread, true)}
      <ThreadTimes key={m.id} m={m} onSnoozed={next} />
      {isFollowup(view) &&
        act("Handled: off this list", ["D"], <CheckIcon />, () => {
          next();
          handled(m.id);
        })}
      <span className="ms-auto flex items-center gap-2">
        <Tag variant="muted" className="hidden font-mono @xl:inline-flex">
          {looks(m.account).label} · {m.folder.replace(/^\[Gmail\]\//, "")}
        </Tag>
        <Menu>
          <MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label="More actions" />}>
            <MoreHorizontalIcon />
          </MenuTrigger>
          <MenuContent align="end">
            <MenuItem className="md:hidden" onClick={replyAll}>
              <ReplyAllIcon />
              Reply all
            </MenuItem>
            <MenuItem className="md:hidden" onClick={forwardIt}>
              <ForwardIcon />
              Forward
            </MenuItem>
            <MenuItem className="md:hidden" onClick={unread}>
              <MailIcon />
              Mark as unread
            </MenuItem>
            <MenuSeparator className="md:hidden" />
            <MenuItem
              onClick={() =>
                navigator.clipboard
                  .writeText(`zack read ${m.id}`)
                  .then(() => toast.success("Copied. Paste it to an agent or a terminal."))
              }
            >
              <BotIcon />
              Copy for an agent
            </MenuItem>
            <MenuItem onClick={() => (next(), move(m, "junk", "Moved to Junk.", whole))}>
              <ArchiveIcon />
              Move to Junk
            </MenuItem>
          </MenuContent>
        </Menu>
      </span>
    </div>
  );
}

/** Tags and the note of the conversation (agents write summaries here). */
function ThreadPanel({ id }: { id: number }) {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["thread-state", id], queryFn: () => api.threadState(id) });
  const [editing, setEditing] = useState<string | null>(null);
  const s = q.data;
  if (!s) return null;
  const tags = s.tags ?? [];
  const refresh = () => {
    for (const k of ["thread-state", "messages", "followups", "tags"]) qc.invalidateQueries({ queryKey: [k] });
  };
  const setTags = (next: string[]) => {
    const clean = next.map((t) => t.trim().toLowerCase().replace(/\s+/g, "-")).filter(Boolean);
    const add = clean.filter((t) => !tags.includes(t));
    const remove = tags.filter((t) => !clean.includes(t));
    qc.setQueryData(["thread-state", id], { ...s, tags: clean });
    api.tag([id], add, remove).then(refresh, (e: Error) => toast.error("Couldn't tag.", { description: e.message }));
  };
  const saveNote = (text: string | null) => {
    setEditing(null);
    api.setNote(id, text).then(refresh, (e: Error) => toast.error("Couldn't save the note.", { description: e.message }));
  };
  return (
    <section aria-label="Conversation notes and tags" className="flex flex-col gap-3">
      <TagsInput
        value={tags}
        onValueChange={setTags}
        placeholder={tags.length ? "Add tag" : "Add tags (receipt, travel, needs-reply…)"}
        aria-label="Tags"
        className="[&_[data-slot=tags-input]]:border-0 [&_[data-slot=tags-input]]:bg-transparent [&_[data-slot=tags-input]]:px-0"
      />
      {editing !== null ? (
        <div className="flex flex-col gap-2">
          <Textarea
            autoFocus
            value={editing}
            onChange={(e) => setEditing(e.target.value)}
            placeholder="What this conversation is about, what's asked of you…"
            aria-label="Note"
            className="min-h-24"
          />
          <div className="flex gap-2">
            <Button size="sm" variant="secondary" onClick={() => saveNote(editing)}>
              Save note
            </Button>
            <Button size="sm" variant="ghost" onClick={() => setEditing(null)}>
              Cancel
            </Button>
          </div>
        </div>
      ) : s.note ? (
        <div className="material-field flex flex-col gap-2 rounded-[10px] px-4 py-3">
          <div className="flex items-center gap-2 text-xs text-muted-foreground">
            {s.note_by === "agent" ? <BotIcon className="size-3.5" /> : <NoteIcon className="size-3.5" />}
            <span>{s.note_by === "agent" ? "Note from your agent" : "Your note"}</span>
            {s.note_at && <span className="shrink-0 font-mono text-[11px]" title={fullDate(s.note_at)}>· {shortDate(s.note_at)}</span>}
            <span className="ms-auto flex gap-1">
              <Button size="sm" variant="ghost" onClick={() => setEditing(s.note ?? "")}>
                Edit
              </Button>
              <Button size="sm" variant="ghost" onClick={() => saveNote(null)}>
                Remove
              </Button>
            </span>
          </div>
          <Suspense fallback={<p className="m-0 text-sm leading-relaxed whitespace-pre-wrap">{s.note}</p>}>
            <Note text={s.note} />
          </Suspense>
        </div>
      ) : (
        <div>
          <Button size="sm" variant="ghost" className="text-muted-foreground" onClick={() => setEditing("")}>
            <NoteIcon />
            Add a note
          </Button>
        </div>
      )}
    </section>
  );
}

function Attachments({ m }: { m: MessageDetail }) {
  return (
    <ul className="m-0 flex list-none flex-wrap gap-2 p-0" aria-label="Attachments">
      {m.attachments!.map((a) => (
        <li key={a.index}>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => api.download(m.id, a).catch((e: Error) => toast.error("Download failed.", { description: e.message }))}
          >
            <FileIcon />
            <span className="max-w-56 truncate">{a.name ?? "attachment"}</span>
            <span className="font-mono text-[11px] text-muted-foreground">{fileSize(a.size)}</span>
          </Button>
        </li>
      ))}
    </ul>
  );
}

/** Email HTML in a sandbox: no scripts (sandbox + CSP), remote content off until asked. */
function HtmlBody({ id, text }: { id: number; text: string }) {
  const [images, setImages] = useState(false);
  const q = useQuery({ queryKey: ["html", id, images], queryFn: () => api.html(id, images), placeholderData: (p) => p });
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(200);

  useEffect(() => {
    const f = frame.current;
    if (!f) return;
    let ro: ResizeObserver | undefined;
    const onLoad = () => {
      const doc = f.contentDocument;
      if (!doc) return;
      const fit = () => setHeight(doc.documentElement.scrollHeight);
      fit();
      ro = new ResizeObserver(fit);
      ro.observe(doc.body);
    };
    f.addEventListener("load", onLoad);
    return () => {
      f.removeEventListener("load", onLoad);
      ro?.disconnect();
    };
  }, [q.data?.html]);

  if (q.isError && !q.data)
    return (
      <>
        <Failed what="formatted message" error={q.error} onRetry={() => void q.refetch()} />
        {text && <TextBody text={text} />}
      </>
    );
  if (q.data === null) return <TextBody text={text} />; // No HTML after all.
  if (!q.data) return <Skeleton lines={6} className="text-sm" />;
  return (
    <div className="flex flex-col gap-3">
      {q.data.remote && !images && (
        <div className="flex items-center gap-3 text-xs text-muted-foreground">
          <ImageIcon className="size-4" aria-hidden />
          <span className="flex-1">Remote images are blocked, so the sender can't see when you open this.</span>
          <Button variant="secondary" size="sm" onClick={() => setImages(true)}>
            Load images
          </Button>
        </div>
      )}
      <div className="overflow-hidden rounded-[7px] bg-white">
        <iframe
          ref={frame}
          title="Message body"
          srcDoc={q.data.html}
          // No allow-scripts: content can never run code. Same-origin only lets us measure its height.
          sandbox="allow-same-origin allow-popups allow-popups-to-escape-sandbox"
          style={{ height, colorScheme: "light" }}
          className="block w-full border-0"
        />
      </div>
    </div>
  );
}

const URL_RE = /(https?:\/\/[^\s<>"')\]]+)/g;

function TextBody({ text }: { text: string }) {
  const parts = text.split(URL_RE);
  return (
    <div className="text-[14px] leading-relaxed whitespace-pre-wrap [overflow-wrap:anywhere]">
      {parts.map((p, i) =>
        i % 2 ? (
          <a key={i} href={p} target="_blank" rel="noreferrer noopener" className="underline underline-offset-2">
            {p}
          </a>
        ) : (
          p
        ),
      )}
    </div>
  );
}

function ReaderSkeleton() {
  return (
    <div aria-busy="true" className="z-reader mx-auto flex w-full flex-col gap-5 py-8 pt-16">
      <span className="sr-only">Opening message…</span>
      <Skeleton className="w-3/5 text-[26px]" />
      <div className="flex items-center gap-3">
        <Skeleton shape="circle" className="size-8" />
        <Skeleton className="w-1/3 text-sm" />
      </div>
      <Skeleton lines={8} className="text-sm" />
    </div>
  );
}

const quote = (m: MessageDetail) =>
  `\n\n${literal(`On ${fullDate(m.date)}, ${who(m.from)} wrote:`)}\n${literal(m.text.trimEnd())
    .split("\n")
    .map((l) => `> ${l}`)
    .join("\n")}`;

/** `me`: the address of the account the mail is in. */
function replyTo(m: MessageDetail, all: boolean, me?: string): ComposeInit {
  const list = (a?: Address[]) => (a ?? []).map((x) => x.email);
  // Answering your own mail goes on to the people it was sent to.
  const mine = !!me && m.from?.email.toLowerCase() === me.toLowerCase() && !!m.to?.length;
  const to = mine ? list(m.to) : m.reply_to?.length ? list(m.reply_to) : m.from ? [m.from.email] : [];
  const seen = new Set(to.map((e) => e.toLowerCase()));
  return {
    account: m.account,
    to,
    cc: all ? [...(mine ? [] : list(m.to)), ...list(m.cc)].filter((e) => !seen.has(e.toLowerCase())) : [],
    subject: /^re:/i.test(m.subject) ? m.subject : `Re: ${m.subject}`,
    body: quote(m),
    reply_to_id: m.id,
  };
}

function forward(m: MessageDetail): ComposeInit {
  const head = `From: ${addressList(m.from ? [m.from] : [])}\nDate: ${fullDate(m.date)}\nSubject: ${m.subject}\nTo: ${addressList(m.to)}`;
  return {
    account: m.account,
    forward_id: m.attachments?.length ? m.id : undefined,
    subject: /^fwd?:/i.test(m.subject) ? m.subject : `Fwd: ${m.subject}`,
    body: `\n\n---------- Forwarded message ----------\n${literal(`${head}\n\n${m.text}`)}`,
  };
}
