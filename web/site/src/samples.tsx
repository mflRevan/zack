// Parts of the app to try out. People and mail are made up; what the terminal says is real.

import { Button, Switch, ThemeScope } from "@zonsh/ui";
import { type ReactNode, useRef, useState } from "react";
import { ArchiveIcon, FlagIcon, MailOpenIcon } from "../../src/icons";
import { type Look, lookById, lookVars, looks } from "../../src/looks";

const rules = [
  { label: "Read", on: "List, search and open mail", off: "It doesn't see this account" },
  { label: "Organise", on: "Flag, tag, move and archive", off: "It can look, but not touch" },
  { label: "Send without asking", on: "It sends mail on its own", off: "Drafts wait for you in the Outbox" },
];

/** What zack 0.1.1 answered an agent on a simulated mailbox, for every position of the switches. */
function answers([read, organise, send]: boolean[]): [string, string, boolean][] {
  const blind = 'error: agents may not read on account "work"';
  return [
    ["zack count 'account:work is:unread kind:personal'", read ? "50 messages (50 unread)" : blind, !!read],
    [
      "zack move --query 'account:work in:inbox kind:automated' --to archive",
      !read ? blind : organise ? "ok (90)" : 'error: agents may not modify on account "work"',
      !!read && !!organise,
    ],
    [
      "zack send -a work -t ada@example.org -s 'Hi' -b 'Hello'",
      !read
        ? blind
        : send
          ? 'draft 5 [Sent] work -> ada@example.org  "Hi"'
          : 'error: agents may not send on account "work"; draft 4 awaits a human: `zack draft send 4`',
      !!read && !!send,
    ],
  ];
}

/** The switches every account has, and what an agent gets back. */
export function Limits() {
  const [on, setOn] = useState([true, true, false]);
  return (
    <div className="window grid overflow-hidden rounded-[20px] @4xl/page:grid-cols-[minmax(0,22rem)_minmax(0,1fr)]">
      <div className="flex flex-col justify-center border-border/60 px-5 py-3 @max-4xl/page:border-b @4xl/page:border-e @4xl/page:px-7 @4xl/page:py-7">
        {rules.map((r, i) => (
          <label key={r.label} className={`flex cursor-pointer items-center justify-between gap-5 py-4 ${i ? "hairline" : ""}`}>
            <span className="flex flex-col gap-0.5">
              <span className="text-[15px]">{r.label}</span>
              <span className="text-[13px] text-muted-foreground">{on[i] ? r.on : r.off}</span>
            </span>
            <Switch checked={on[i]} onCheckedChange={(v) => setOn(on.map((x, j) => (j === i ? v : x)))} />
          </label>
        ))}
      </div>
      <div role="log" aria-label="What the agent gets back" className="flex flex-col gap-5 p-5 font-mono text-[12.5px] leading-[1.7] @4xl/page:p-7">
        <div>
          <span className="text-muted-foreground select-none">agent $ </span>
          export ZACK_ACTOR=agent
        </div>
        {answers(on).map(([cmd, out, ok]) => (
          <div key={cmd} className="min-w-0 [overflow-wrap:anywhere]">
            <span className="text-muted-foreground select-none">agent $ </span>
            {cmd}
            <div className="flex gap-2.5 text-muted-foreground">
              <span className={`mt-[0.62em] size-1.5 shrink-0 rounded-full ${ok ? "bg-success" : "bg-warning"}`} aria-hidden />
              {/* A new key, so a changed answer comes in anew. */}
              <span key={out} className="pop">
                {out}
              </span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

const inbox = [
  { id: 1, from: "Jonas Weber", subject: "Atlas contract: two open points", time: "13:02" },
  { id: 2, from: "Aylin Demir", subject: "TA schedule for the lab sessions", time: "12:10" },
  { id: 3, from: "Lena Doe", subject: "Birthday gift for Dad", time: "10:21" },
  { id: 4, from: "Northwind Air", subject: "Your boarding pass", time: "08:41" },
  { id: 5, from: "Student Office", subject: "Exam registration deadline", time: "Thu" },
];

const keys = [
  { key: "j", does: "Next" },
  { key: "k", does: "Previous" },
  { key: "e", does: "Archive" },
  { key: "s", does: "Flag" },
  { key: "u", does: "Unread" },
] as const;
type Key = (typeof keys)[number]["key"];

/** A small inbox that answers to the app's own keys, in any of its looks. */
export function Playground() {
  const [look, setLook] = useState<Look>(() => lookById("titanium"));
  const [rows, setRows] = useState(inbox);
  const [at, setAt] = useState(1);
  const [read, setRead] = useState<number[]>([4]);
  const [flagged, setFlagged] = useState<number[]>([1]);
  const [pressed, setPressed] = useState<Key | null>(null);
  const timer = useRef(0);

  const flip = (list: number[]) => (list.includes(at) ? list.filter((x) => x !== at) : [...list, at]);
  const press = (k: Key) => {
    setPressed(k);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setPressed(null), 160);
    const i = rows.findIndex((r) => r.id === at);
    if (k === "j" || k === "k") setAt(rows[Math.min(rows.length - 1, Math.max(0, i + (k === "j" ? 1 : -1)))]?.id ?? at);
    if (k === "e" && rows.length) {
      setAt((rows[i + 1] ?? rows[i - 1])?.id ?? 0);
      setRows(rows.filter((r) => r.id !== at));
    }
    if (k === "s") setFlagged(flip);
    if (k === "u") setRead(flip);
  };

  return (
    <div
      // Only while something in here has the focus: a key pressed elsewhere on the page is the browser's.
      onKeyDown={(e) => {
        const k = e.key.toLowerCase();
        if (e.metaKey || e.ctrlKey || e.altKey || !keys.some((x) => x.key === k)) return;
        e.preventDefault();
        press(k as Key);
      }}
      className="grid items-center gap-x-14 gap-y-10 @4xl/page:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]"
    >
      <ThemeScope
        preset={look.preset}
        design={look.design}
        data-look={look.id}
        style={lookVars(look) as React.CSSProperties}
        className="window overflow-hidden rounded-card"
      >
        <div className="z-header flex items-center gap-3 border-b border-border/60">
          <span className="font-heading text-lg font-light">Inbox</span>
          <span className="font-mono text-[11px] text-muted-foreground">{rows.length}</span>
          {rows.length < inbox.length && (
            <Button
              size="sm"
              variant="secondary"
              className="pop ms-auto"
              onClick={() => {
                setRows(inbox);
                setAt(inbox[0]!.id);
              }}
            >
              <ArchiveIcon />
              Bring back
            </Button>
          )}
        </div>
        <div role="listbox" tabIndex={0} aria-label="Sample inbox" aria-activedescendant={`row-${at}`} className="h-[22.5rem] overflow-hidden outline-offset-[-2px]">
          {rows.map((r) => (
            <div
              key={r.id}
              id={`row-${r.id}`}
              role="option"
              aria-selected={r.id === at}
              onClick={() => setAt(r.id)}
              className="z-row flex cursor-default flex-col justify-center gap-0.5 border-b border-border/50"
              style={{ height: 72 }}
            >
              <span className="flex items-center gap-2 text-sm">
                <span className={`size-2 shrink-0 rounded-full ${read.includes(r.id) ? "" : "bg-foreground"}`} />
                <span className={`min-w-0 flex-1 truncate ${read.includes(r.id) ? "text-foreground-soft" : "font-semibold"}`}>{r.from}</span>
                {flagged.includes(r.id) && <FlagIcon className="size-3 text-warning" aria-label="Flagged" />}
                <span className="font-mono text-[11px] text-muted-foreground">{r.time}</span>
              </span>
              <span className="truncate ps-4 text-[13px] text-muted-foreground">{r.subject}</span>
            </div>
          ))}
          {!rows.length && (
            <div className="grid h-full place-items-center text-sm text-muted-foreground">
              <span className="flex flex-col items-center gap-3">
                <MailOpenIcon className="size-5" />
                All done.
              </span>
            </div>
          )}
        </div>
      </ThemeScope>

      <div className="flex flex-col gap-9">
        <div className="flex flex-col gap-4">
          <div className="grid max-w-[27rem] grid-cols-5 gap-2">
            {keys.map(({ key, does }) => (
              <button
                key={key}
                type="button"
                aria-label={`${does} (${key.toUpperCase()})`}
                aria-keyshortcuts={key.toUpperCase()}
                onClick={() => press(key)}
                className={`keycap ${pressed === key ? "down" : ""}`}
              >
                <span className="font-mono text-[17px]">{key.toUpperCase()}</span>
                <span className="text-[11px] text-muted-foreground">{does}</span>
              </button>
            ))}
          </div>
          <p className="m-0 text-sm text-muted-foreground">Press one here, or click into the list and use your keyboard.</p>
        </div>
        <div className="flex flex-col gap-4 pt-7 hairline">
          <p className="m-0 min-h-[4.5rem]">
            <span className="block font-heading text-2xl font-light">{look.name}</span>
            <span className="text-sm text-muted-foreground">{look.description}</span>
          </p>
          <div role="radiogroup" aria-label="Look" className="flex flex-wrap gap-2">
            {looks.map((l) => (
              <LookDot key={l.id} l={l} current={l.id === look.id} onPick={() => setLook(l)} />
            ))}
          </div>
          <p className="m-0 text-sm text-muted-foreground">Fifteen looks, each in light and dark. This page wears Titanium.</p>
        </div>
      </div>
    </div>
  );
}

function LookDot({ l, current, onPick }: { l: Look; current: boolean; onPick: () => void }) {
  return (
    <label className="look-dot" title={l.name}>
      <input type="radio" name="look" className="sr-only" checked={current} onChange={onPick} aria-label={l.name} />
      <span data-look={l.id} style={lookVars(l) as React.CSSProperties} aria-hidden />
    </label>
  );
}

/** Where things are: the provider, the computer, the agent, and what goes between them. */
export function Whereabouts() {
  return (
    <div className="grid items-stretch @4xl/page:grid-cols-[minmax(0,1fr)_7rem_minmax(0,1.5fr)_7rem_minmax(0,1fr)]">
      <Place title="Your provider" text="Keeps your mail, as before. Delete zack, and your mail is still there." />
      <Wire label="IMAP, SMTP" />
      <div className="window flex flex-col gap-5 rounded-[20px] p-6 @xl/page:p-7">
        <h3 className="m-0 font-heading text-2xl font-light">Your computer</h3>
        <dl className="m-0 flex flex-col text-[15px]">
          {[
            ["Your recent mail", "an index, and a copy of what you opened, up to a size you choose"],
            ["Tags, notes and drafts", "only here"],
            ["Your passwords", "in the system's keychain; agents never get to see them"],
            ["The limits for agents", "what each account allows"],
          ].map(([what, how]) => (
            <div key={what} className="flex flex-col py-3 hairline">
              <dt>{what}</dt>
              <dd className="m-0 text-sm text-muted-foreground">{how}</dd>
            </div>
          ))}
        </dl>
      </div>
      <Wire label="what you allow" />
      <Place title="Your agent" text="A program of your choice. What it reads goes to whoever runs its model, so check their terms." />
    </div>
  );
}

function Place({ title, text }: { title: string; text: string }) {
  return (
    <div className="flex flex-col justify-center gap-2 py-4">
      <h3 className="m-0 font-heading text-2xl font-light">{title}</h3>
      <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">{text}</p>
    </div>
  );
}

function Wire({ label }: { label: string }): ReactNode {
  return (
    <div className="relative grid min-h-20 place-items-center">
      <span aria-hidden className="wire absolute @max-4xl/page:inset-y-0 @max-4xl/page:left-1/2 @max-4xl/page:w-px @4xl/page:inset-x-0 @4xl/page:top-1/2 @4xl/page:h-px" />
      <span className="relative bg-background px-2 py-1 text-center font-mono text-[11px] text-muted-foreground">{label}</span>
    </div>
  );
}
