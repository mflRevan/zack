// Working samples of the app, built from the same parts and styles. People and mail are made up.

import { Button, Kbd, Switch, Tag, Textarea } from "@zonsh/ui";
import { type ReactNode, useState } from "react";
import {
  ArchiveIcon,
  BotIcon,
  CheckIcon,
  ClockIcon,
  FlagIcon,
  HourglassIcon,
  InboxIcon,
  MessageIcon,
  SearchIcon,
  SendIcon,
  SquarePenIcon,
  TagIcon,
  UndoIcon,
} from "../../src/icons";

interface Mail {
  from: string;
  address: string;
  time: string;
  subject: string;
  preview: string;
  tone: string;
  unread?: boolean;
  tags?: string[];
  body: string[];
  note?: string;
  draft?: string;
}

const mails: Mail[] = [
  {
    from: "Jonas Weber",
    address: "jonas.weber@northwind.example",
    time: "13:02",
    subject: "Atlas contract: two open points",
    preview: "Legal is fine with the rest. Can you confirm the notice period and the start date by Friday?",
    tone: "blue",
    unread: true,
    tags: ["needs-reply"],
    body: [
      "Hi Alex,",
      "legal is fine with the rest of the contract. Two points are left: the notice period (they ask for 60 days instead of 30) and the start date. Can you confirm both by Friday?",
      "Jonas",
    ],
    note: "Jonas needs two answers by Friday. In the May thread you agreed to 60 days; the start date there was 1 March.",
    draft: "Hi Jonas, 60 days is fine, and we start on 1 March as discussed in May. Please send the final version over for signing. Alex",
  },
  {
    from: "Lena Doe",
    address: "lena.doe@post.example",
    time: "10:00",
    subject: "Sunday dinner?",
    preview: "We're thinking of cooking at ours around seven. Bring the good bread?",
    tone: "orange",
    unread: true,
    body: ["We're thinking of cooking at ours around seven. Are you two in?", "Bring the good bread?"],
  },
  {
    from: "Northline Air",
    address: "service@northline-air.example",
    time: "08:41",
    subject: "Check-in is now open for your flight",
    preview: "Booking NW4821. Check in online until 60 minutes before departure.",
    tone: "orange",
    tags: ["travel"],
    body: ["Booking NW4821.", "Check in online until 60 minutes before departure. Your boarding pass comes by mail."],
    note: "Same booking as the hotel in the Travel inbox. Nothing to do before Thursday.",
  },
  {
    from: "Student Office",
    address: "studoffice@uni.example",
    time: "Thu",
    subject: "Exam registration deadline",
    preview: "Registration for the winter exams closes on 15 January.",
    tone: "aqua",
    tags: ["deadline"],
    body: ["Registration for the winter exams closes on 15 January. Late registrations can't be accepted."],
  },
];

const boxes: { icon: ReactNode; label: string; count?: number }[] = [
  { icon: <InboxIcon />, label: "Inbox", count: 2 },
  { icon: <MessageIcon />, label: "Needs reply", count: 1 },
  { icon: <HourglassIcon />, label: "Waiting" },
  { icon: <ClockIcon />, label: "Snoozed" },
  { icon: <SquarePenIcon />, label: "Outbox", count: 1 },
  { icon: <ArchiveIcon />, label: "Archive" },
  { icon: <BotIcon />, label: "Agent activity" },
];

/** The app's main window: pick a mail, read the agent's note, approve its draft. */
export function MailWindow() {
  const [open, setOpen] = useState(0);
  const [sent, setSent] = useState(false);
  const m = mails[open]!;
  return (
    <section aria-label="Sample mailbox" className="window @container overflow-hidden rounded-[20px] text-start">
      <div className="flex h-13 items-center gap-3 border-b border-border/60 px-4">
        <span className="text-sm font-medium">Inbox</span>
        <Tag variant="outline">Sample mailbox</Tag>
        <span className="ms-auto flex h-8 w-64 items-center gap-2 rounded-[10px] material-field px-3 text-[13px] text-muted-foreground @max-2xl:hidden" aria-hidden>
          <SearchIcon className="size-3.5" />
          Search all mail
          <Kbd className="ms-auto">/</Kbd>
        </span>
      </div>
      <div className="grid @2xl:h-[33.5rem] @2xl:grid-cols-[minmax(0,19rem)_minmax(0,1fr)] @5xl:grid-cols-[13rem_minmax(0,21rem)_minmax(0,1fr)]">
        <ul aria-label="Mailboxes" className="m-0 flex list-none flex-col gap-0.5 border-e border-border/60 p-3 @max-5xl:hidden">
          {boxes.map((b, i) => (
            <li
              key={b.label}
              className={`flex h-9 items-center gap-2.5 rounded-[7px] px-2.5 text-[13px] [&_svg]:size-4 ${i ? "text-foreground-soft" : "bg-foreground/[0.06] font-medium"}`}
            >
              {b.icon}
              <span className="flex-1">{b.label}</span>
              {b.count && !(sent && b.label === "Outbox") ? <span className="font-mono text-[11px] text-muted-foreground">{b.count}</span> : null}
            </li>
          ))}
        </ul>

        <ul aria-label="Conversations" className="m-0 list-none overflow-hidden border-border/60 p-0 @2xl:border-e">
          {mails.map((x, i) => (
            <li key={x.subject}>
              {/* .z-row is the app's own row; it reads aria-selected, which a button can't carry. */}
              <button
                type="button"
                aria-pressed={i === open}
                onClick={() => setOpen(i)}
                className={`flex w-full cursor-pointer flex-col gap-0.5 border-b border-border/50 px-4 py-3 text-start outline-offset-[-2px] transition-colors duration-(--duration-fade) ${i === open ? "row-lit" : "hover:bg-foreground/[0.03]"}`}
              >
                <span className="flex w-full items-center gap-2 text-sm">
                  <span className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--tone-${x.tone})` }} aria-hidden />
                  <span className={`min-w-0 flex-1 truncate ${x.unread ? "font-semibold" : "text-foreground-soft"}`}>{x.from}</span>
                  <span className="font-mono text-[11px] text-muted-foreground">{x.time}</span>
                </span>
                <span className="flex w-full items-center gap-2 text-sm">
                  <span className={`min-w-0 flex-1 truncate ${x.unread ? "font-medium" : "text-foreground-soft"}`}>{x.subject}</span>
                  {x.tags?.map((t) => (
                    <span key={t} className="shrink-0 rounded-full border border-border/80 px-1.5 font-mono text-[10px] leading-4 text-muted-foreground">
                      {t}
                    </span>
                  ))}
                </span>
                <span className="w-full truncate text-[13px] text-muted-foreground">{x.preview}</span>
              </button>
            </li>
          ))}
        </ul>

        <article aria-live="polite" className="flex min-w-0 flex-col gap-4 overflow-y-auto p-5 @2xl:px-7 @2xl:py-6">
          <div className="flex flex-col gap-1">
            <p className="m-0 font-heading text-2xl leading-tight font-light">{m.subject}</p>
            <p className="m-0 truncate text-[13px] text-muted-foreground">
              {m.from} · {m.address}
            </p>
          </div>
          {m.note && (
            <div className="flex flex-col gap-1.5 rounded-[10px] material-field px-4 py-3">
              <span className="flex items-center gap-2 text-xs text-muted-foreground">
                <BotIcon className="size-3.5" />
                Note from your agent
              </span>
              <p className="m-0 text-sm leading-relaxed">{m.note}</p>
            </div>
          )}
          <div className="flex flex-col gap-2.5 text-sm leading-relaxed text-foreground-soft">
            {m.body.map((p) => (
              <p key={p} className="m-0">
                {p}
              </p>
            ))}
          </div>
          {m.draft && (
            <div className="mt-auto flex flex-col gap-3 pt-4 hairline">
              <span className="flex items-center gap-2 text-xs text-muted-foreground">
                <SquarePenIcon className="size-3.5" />
                {sent ? "Sent" : "Draft from your agent, waiting for you"}
              </span>
              <p className={`m-0 text-sm leading-relaxed ${sent ? "text-muted-foreground" : ""}`}>{m.draft}</p>
              <div>
                {sent ? (
                  <Button size="sm" variant="ghost" onClick={() => setSent(false)}>
                    <UndoIcon />
                    Undo
                  </Button>
                ) : (
                  <Button size="sm" variant="secondary" onClick={() => setSent(true)}>
                    <SendIcon />
                    Approve and send
                  </Button>
                )}
              </div>
            </div>
          )}
        </article>
      </div>
    </section>
  );
}

const changes = [
  { icon: <ArchiveIcon />, what: "The Weekly Byte and 11 more newsletters", how: "Inbox → Archive" },
  { icon: <TagIcon />, what: "Atlas contract: two open points", how: "+ needs-reply" },
  { icon: <FlagIcon />, what: "Exam registration deadline", how: "flagged" },
  { icon: <ClockIcon />, what: "Flat: heating maintenance next week", how: "snoozed to Mon 08:00" },
];

/** One agent run as the app shows it: what changed, and a way back for each change. */
export function Changeset() {
  const [undone, setUndone] = useState<number[]>([]);
  const all = undone.length === changes.length;
  return (
    <div className="mx-auto flex w-full max-w-lg flex-col surface-card p-4 sm:p-5">
      <div className="flex items-center gap-3 pb-3">
        <Tag tone="violet">
          <BotIcon />
          Agent
        </Tag>
        <span className="min-w-0 flex-1 truncate text-sm font-medium">Morning triage</span>
        <Button size="sm" variant="secondary" onClick={() => setUndone(all ? [] : changes.map((_, i) => i))}>
          {!all && <UndoIcon />}
          {all ? "Start over" : "Undo all"}
        </Button>
      </div>
      <ul className="m-0 flex list-none flex-col p-0">
        {changes.map((c, i) => {
          const gone = undone.includes(i);
          return (
            <li key={c.what} className="flex min-h-14 items-center gap-3 py-2 hairline">
              <span className="text-muted-foreground [&_svg]:size-4" aria-hidden>
                {c.icon}
              </span>
              <span className={`flex min-w-0 flex-1 flex-col ${gone ? "text-muted-foreground line-through" : ""}`}>
                <span className="truncate text-sm">{c.what}</span>
                <span className="font-mono text-[11px] text-muted-foreground">{c.how}</span>
              </span>
              {gone ? (
                <span className="font-mono text-[11px] text-muted-foreground">undone</span>
              ) : (
                <Button size="icon-sm" variant="ghost" aria-label={`Undo: ${c.what}`} onClick={() => setUndone([...undone, i])}>
                  <UndoIcon />
                </Button>
              )}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

const rules = [
  { label: "Read", hint: "List, search and open mail" },
  { label: "Organise", hint: "Flag, mark read, move and archive" },
  { label: "Send without asking", hint: "Off: drafts wait for you in the Outbox" },
];

/** The per-account switches, as they come: sending is off. */
export function Policy() {
  const [on, setOn] = useState([true, true, false]);
  return (
    <div className="flex w-full flex-col surface-card px-4 py-1">
      {rules.map((r, i) => (
        <label key={r.label} className={`flex items-center justify-between gap-4 py-3 text-sm ${i ? "hairline" : ""}`}>
          <span className="flex flex-col">
            {r.label}
            <span className="text-xs text-muted-foreground">{i === 2 && on[2] ? "On: this agent may send mail itself" : r.hint}</span>
          </span>
          <Switch checked={on[i]} onCheckedChange={(v) => setOn(on.map((x, j) => (j === i ? v : x)))} />
        </label>
      ))}
    </div>
  );
}

/** Standing instructions, in the person's own words. */
export function Instructions() {
  return (
    <div className="w-full max-w-md surface-card p-4">
      <Textarea
        aria-label="Sample instructions for agents"
        defaultValue={"Archive newsletters after two weeks.\nTag invoices \"receipt\".\nKeep replies short."}
      />
    </div>
  );
}

// Typed into zack 0.1.1 on a simulated mailbox (`zack dev seed`); the output is what it printed.
const session: [string, string[]][] = [
  ["export ZACK_ACTOR=agent", []],
  ["zack count 'in:inbox is:unread' --by kind", ["list       263", "personal    81", "automated    8"]],
  ["zack move --query 'in:inbox kind:list older:14d' --to archive", ['{"ok":true,"count":366}']],
  [
    "zack send -a work -t ada@example.org -s 'Hi' -b 'Hello'",
    ['denied: agents may not send on account "work";', "draft 1 awaits a human: `zack draft send 1`"],
  ],
];

export function Terminal() {
  return (
    <div className="window overflow-hidden rounded-[20px]">
      <div className="flex h-11 items-center gap-2 border-b border-border/60 px-5 font-mono text-[11px] text-muted-foreground">
        <CheckIcon className="size-3.5" />
        Simulated mailbox, 1,803 messages
      </div>
      {/* Focusable: on a phone the long lines scroll sideways. */}
      <pre tabIndex={0} aria-label="A terminal session" className="m-0 overflow-x-auto p-5 font-mono text-[12.5px] leading-[1.75] outline-offset-[-2px]">
        {session.map(([cmd, out]) => (
          <span key={cmd} className="block pb-2 last:pb-0">
            <span className="block">
              <span className="text-muted-foreground select-none">$ </span>
              {cmd}
            </span>
            {out.map((l) => (
              <span key={l} className="block text-muted-foreground">
                {l}
              </span>
            ))}
          </span>
        ))}
      </pre>
    </div>
  );
}
