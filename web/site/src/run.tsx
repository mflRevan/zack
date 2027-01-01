// The opening view: an agent works through an inbox, one step at a time, and stops where it has to.
// People and mail are made up.

import { Button, Tag } from "@zonsh/ui";
import { type ReactNode, useEffect, useReducer, useRef, useState } from "react";
import { ArchiveIcon, ArrowRightIcon, BotIcon, CheckIcon, NoteIcon, SendIcon, SquarePenIcon, TagIcon, UndoIcon } from "../../src/icons";

interface Mail {
  id: string;
  from: string;
  address: string;
  time: string;
  subject: string;
  body: string[];
  tone: string;
  unread?: boolean;
  letter?: boolean;
  tag?: string;
}

const mails: Mail[] = [
  {
    id: "atlas",
    from: "Jonas Weber",
    address: "jonas.weber@northwind.example",
    time: "13:02",
    subject: "Atlas contract: two open points",
    tone: "blue",
    unread: true,
    tag: "needs-reply",
    body: [
      "Hi Alex,",
      "legal is fine with the rest of the contract. Two points are left: the notice period (they ask for 60 days instead of 30) and the start date. Can you confirm both by Friday?",
      "Jonas",
    ],
  },
  { id: "byte", from: "The Weekly Byte", address: "newsletter@weeklybyte.example", time: "12:30", subject: "Why your p99 lies to you", tone: "orange", letter: true, body: ["View this email in your browser.", "A deep dive on tail latency, and five links worth your weekend."] },
  { id: "dinner", from: "Lena Doe", address: "lena.doe@post.example", time: "10:00", subject: "Sunday dinner?", tone: "orange", unread: true, body: ["We're thinking of cooking at ours around seven. Are you two in?", "Bring the good bread?"] },
  { id: "sale", from: "Nordic Living", address: "news@nordic-living.example", time: "09:15", subject: "Last day: 20% off lamps", tone: "orange", letter: true, body: ["Today only. Your basket is waiting."] },
  { id: "exam", from: "Student Office", address: "studoffice@uni.example", time: "08:41", subject: "Exam registration deadline", tone: "aqua", tag: "deadline", body: ["Registration for the winter exams closes on 15 January. Late registrations can't be accepted."] },
  { id: "flat", from: "Landlord Office", address: "office@greenhouse-living.example", time: "Thu", subject: "Heating maintenance next week", tone: "orange", body: ["The technician comes on Tuesday between 8 and 12. Please make sure someone is at home."] },
  { id: "forge", from: "Forge Digest", address: "digest@forge.example", time: "Thu", subject: "12 repositories you might like", tone: "blue", letter: true, body: ["Based on what you starred this month."] },
];

const steps: { icon: ReactNode; what: string; how: string; rows: string[] }[] = [
  { icon: <ArchiveIcon />, what: "Archived 3 newsletters", how: "Inbox → Archive", rows: ["byte", "sale", "forge"] },
  { icon: <TagIcon />, what: "Tagged 2 conversations", how: "needs-reply, deadline", rows: ["atlas", "exam"] },
  { icon: <NoteIcon />, what: "Left you a note", how: "Atlas contract", rows: ["atlas"] },
  { icon: <SquarePenIcon />, what: "Drafted a reply", how: "waits in the Outbox", rows: ["atlas"] },
];

type Step = "todo" | "doing" | "done" | "undone";
type Action = { type: "start" } | { type: "do"; i: number } | { type: "done"; i: number } | { type: "toggle"; i: number } | { type: "all" };

function reduce(s: Step[], a: Action): Step[] {
  if (a.type === "start") return s.map(() => "todo");
  if (a.type === "all") return s.map(() => "done");
  return s.map((x, i) => {
    if (i !== a.i) return x;
    if (a.type === "toggle") return x === "done" ? "undone" : "done";
    return a.type === "do" ? "doing" : "done";
  });
}

const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
const REACH = 550; // the light is on what the agent is about to change
const REST = 450;

export function AgentRun() {
  const [state, act] = useReducer(reduce, ["todo", "todo", "todo", "todo"]);
  const [open, setOpen] = useState("atlas");
  const [sent, setSent] = useState(false);
  const root = useRef<HTMLElement>(null);
  const timers = useRef<number[]>([]);

  const clear = () => timers.current.splice(0).forEach(clearTimeout);
  const run = () => {
    clear();
    setSent(false);
    setOpen("atlas");
    if (reduced()) return act({ type: "all" });
    act({ type: "start" });
    steps.forEach((_, i) => {
      const at = 250 + i * (REACH + REST);
      timers.current.push(
        window.setTimeout(() => act({ type: "do", i }), at),
        window.setTimeout(() => act({ type: "done", i }), at + REACH),
      );
    });
  };

  // Once, when most of the window is in view.
  useEffect(() => {
    const seen = new IntersectionObserver(
      ([e]) => {
        if (!e?.isIntersecting) return;
        seen.disconnect();
        run();
      },
      { threshold: 0.35 },
    );
    seen.observe(root.current!);
    return () => {
      seen.disconnect();
      clear();
    };
  }, []);

  const [archived, tagged, noted, drafted] = state.map((s) => s === "done") as [boolean, boolean, boolean, boolean];
  const doing = state.indexOf("doing");
  const busy = doing >= 0 || (state.includes("todo") && state.some((s) => s !== "todo"));
  const m = mails.find((x) => x.id === open)!;

  return (
    <section ref={root} aria-label="Sample: an agent works through an inbox" className="window @container overflow-hidden rounded-[20px] text-start">
      <div className="flex h-13 items-center gap-3 border-b border-border/60 px-4">
        <span className="text-sm font-medium">Inbox</span>
        <span className="font-mono text-[11px] text-muted-foreground">{archived ? 4 : 7}</span>
        <Tag variant="outline" className="ms-auto">
          Sample mailbox
        </Tag>
      </div>
      <div className="grid @5xl:h-[36rem] @2xl:grid-cols-[minmax(0,18rem)_minmax(0,1fr)] @5xl:grid-cols-[17rem_minmax(0,19rem)_minmax(0,1fr)]">
        {/* What the agent did, as the app lists it. */}
        <div className="flex flex-col gap-1 border-border/60 p-4 @max-5xl:border-b @2xl:@max-5xl:col-span-2 @5xl:border-e">
          <div className="flex min-h-8 items-center gap-2 pb-1">
            <Tag tone="violet">
              <BotIcon />
              Agent
            </Tag>
            <Button size="sm" variant="ghost" className="ms-auto" onClick={run}>
              Run again
            </Button>
          </div>
          <ol className="m-0 grid list-none grid-cols-[minmax(0,1fr)] gap-x-4 p-0 @2xl:@max-5xl:grid-cols-2">
            {steps.map((s, i) => (
              <li
                key={s.what}
                className={`flex min-h-13 items-center gap-2.5 rounded-[10px] transition-opacity duration-(--duration-fade) ${state[i] === "todo" ? "opacity-35" : ""}`}
              >
                <span className={`agent-step grid size-8 shrink-0 place-items-center rounded-full text-muted-foreground [&_svg]:size-4 ${state[i] === "doing" ? "on" : ""}`}>{s.icon}</span>
                <span className={`flex min-w-0 flex-1 flex-col ${state[i] === "undone" ? "text-muted-foreground line-through" : ""}`}>
                  <span className="truncate text-[13px]">{s.what}</span>
                  <span className="truncate font-mono text-[11px] text-muted-foreground">{s.how}</span>
                </span>
                {(state[i] === "done" || state[i] === "undone") && (
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    aria-label={state[i] === "done" ? `Undo: ${s.what}` : `Do it again: ${s.what}`}
                    disabled={busy || (sent && i === 3)}
                    onClick={() => act({ type: "toggle", i })}
                  >
                    {state[i] === "done" ? <UndoIcon /> : <ArrowRightIcon />}
                  </Button>
                )}
              </li>
            ))}
          </ol>
          <p role="status" className="m-0 mt-auto min-h-11 pt-3 font-heading text-[19px] leading-snug font-light">
            {sent ? (
              "Sent. By you."
            ) : !busy && drafted ? (
              <span className="pop block">
                It stops here. <span className="text-muted-foreground">Sending is up to you.</span>
              </span>
            ) : null}
          </p>
        </div>

        <ul aria-label="Conversations" className="m-0 list-none overflow-hidden border-border/60 p-0 @2xl:border-e @max-2xl:border-b">
          {mails.map((x) => {
            const gone = archived && x.letter;
            const lit = doing >= 0 && steps[doing]!.rows.includes(x.id);
            return (
              // In a phone's column a folding row would pull the page along: there it stays, dimmed.
              <li key={x.id} className={`mail-row ${gone ? "gone" : ""}`}>
                <div className="min-h-0 overflow-hidden">
                  <button
                    type="button"
                    aria-pressed={x.id === open}
                    onClick={() => setOpen(x.id)}
                    className={`flex h-[4.5rem] w-full cursor-pointer flex-col justify-center gap-0.5 border-b border-border/50 px-4 text-start outline-offset-[-2px] transition-colors duration-(--duration-fade) ${lit ? "agent-lit" : x.id === open ? "row-lit" : "hover:bg-foreground/[0.03]"}`}
                  >
                    <span className="flex w-full items-center gap-2 text-sm">
                      <span className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--tone-${x.tone})` }} aria-hidden />
                      <span className={`min-w-0 flex-1 truncate ${x.unread ? "font-semibold" : "text-foreground-soft"}`}>{x.from}</span>
                      <span className="font-mono text-[11px] text-muted-foreground">{gone ? "Archive" : x.time}</span>
                    </span>
                    <span className="flex w-full items-center gap-2 ps-3.5 text-[13px]">
                      <span className={`min-w-0 flex-1 truncate ${x.unread ? "" : "text-muted-foreground"}`}>{x.subject}</span>
                      {x.tag && tagged && (
                        <span className="pop shrink-0 rounded-full border border-border/80 px-1.5 font-mono text-[10px] leading-4 text-muted-foreground">{x.tag}</span>
                      )}
                    </span>
                  </button>
                </div>
              </li>
            );
          })}
        </ul>

        <article className="flex min-w-0 flex-col gap-4 overflow-y-auto p-5 @2xl:min-h-[35rem] @2xl:px-7 @2xl:py-6 @5xl:min-h-0">
          <div className="flex flex-col gap-1">
            <p className="m-0 font-heading text-2xl leading-tight font-light">{m.subject}</p>
            <p className="m-0 truncate text-[13px] text-muted-foreground">
              {m.from} · {m.address}
            </p>
          </div>
          {m.id === "atlas" && noted && (
            <div className="pop flex flex-col gap-1.5 rounded-[10px] material-field px-4 py-3">
              <span className="flex items-center gap-2 text-xs text-muted-foreground">
                <BotIcon className="size-3.5" />
                Note from your agent
              </span>
              <p className="m-0 text-sm leading-relaxed">Two answers by Friday. In the May thread you agreed to 60 days; the start date there was 1 March.</p>
            </div>
          )}
          <div className="flex flex-col gap-2.5 text-sm leading-relaxed text-foreground-soft">
            {m.body.map((p) => (
              <p key={p} className="m-0">
                {p}
              </p>
            ))}
          </div>
          {m.id === "atlas" && drafted && (
            <div className="pop mt-auto flex flex-col gap-3 pt-4 hairline">
              <span className="flex items-center gap-2 text-xs text-muted-foreground">
                {sent ? <CheckIcon className="size-3.5" /> : <SquarePenIcon className="size-3.5" />}
                {sent ? "Sent by you" : "Draft from your agent. It can't send it."}
              </span>
              <p className={`m-0 text-sm leading-relaxed ${sent ? "text-muted-foreground" : ""}`}>
                Hi Jonas, 60 days is fine, and we start on 1 March as discussed in May. Please send the final version over for signing. Alex
              </p>
              <div>
                <Button size="sm" variant={sent ? "ghost" : "secondary"} className={sent ? "" : "lit"} onClick={() => setSent(!sent)}>
                  {sent ? <UndoIcon /> : <SendIcon />}
                  {sent ? "Undo" : "Approve and send"}
                </Button>
              </div>
            </div>
          )}
        </article>
      </div>
    </section>
  );
}
