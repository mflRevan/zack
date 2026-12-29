import { useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Button,
  Dialog,
  DialogBody,
  DialogClose,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  Field,
  FieldLabel,
  Input,
  Menu,
  MenuContent,
  MenuItem,
  MenuTrigger,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
  toast,
} from "@zonsh/ui";
import { useState } from "react";
import { type MessageDetail, api } from "./api";
import { fullDate } from "./format";
import { BellIcon, CalendarIcon, ClockIcon } from "./icons";
import { useAccounts } from "./state";

const short = (d: Date) =>
  d.toLocaleString(undefined, {
    weekday: "short",
    // A weekday alone is only clear within the week.
    ...(d.getTime() - Date.now() > 6 * 86_400_000 && { day: "numeric", month: "short" }),
    hour: "2-digit",
    minute: "2-digit",
  });

/** Local times worth offering: later today, tomorrow morning, the weekend, next week. */
function times(kind: Kind, now = new Date()) {
  const at = (days: number, hour: number) => {
    const d = new Date(now);
    d.setDate(d.getDate() + days);
    d.setHours(hour, 0, 0, 0);
    return d;
  };
  const later = new Date(now.getTime() + 3 * 3600_000);
  const toSaturday = (6 - now.getDay() + 7) % 7 || 7;
  const toMonday = (1 - now.getDay() + 7) % 7 || 7;
  const list =
    kind === "snooze"
      ? [
          { label: "Later today", at: later.getHours() < 20 && later.getDate() === now.getDate() ? later : at(0, 20) },
          { label: "Tomorrow", at: at(1, 8) },
          { label: "This weekend", at: at(toSaturday, 9) },
          { label: "Next week", at: at(toMonday, 8) },
        ]
      : [
          { label: "Tomorrow", at: at(1, 8) },
          { label: "In 3 days", at: at(3, 8) },
          { label: "Next week", at: at(toMonday, 8) },
          { label: "In 2 weeks", at: at(14, 8) },
        ];
  return list.filter((o) => o.at.getTime() > now.getTime() + 60_000);
}

type Kind = "snooze" | "remind";

/** Snooze a conversation (hidden until then), or set a reminder (listed under Waiting then). */
export function WhenMenu({ id, kind, until, onDone }: { id: number; kind: Kind; until?: string; onDone?: () => void }) {
  const qc = useQueryClient();
  const [picking, setPicking] = useState(false);
  const snooze = kind === "snooze";
  const Icon = snooze ? ClockIcon : BellIcon;
  const label = snooze ? (until ? "Snoozed" : "Snooze") : until ? "Reminder set" : "Remind me if nobody answers";
  const run = (at: Date | null) => {
    if (at) onDone?.();
    const iso = at ? at.toISOString() : null;
    (snooze ? api.snooze([id], iso) : api.remind(id, iso)).then(
      () => {
        for (const k of ["messages", "followups", "thread-state"]) qc.invalidateQueries({ queryKey: [k] });
        if (snooze) toast.success(at ? `Snoozed until ${short(at)}.` : "Back in the inbox.");
        else toast.success(at ? `If nobody answers by ${short(at)}, it shows up under Waiting.` : "Reminder removed.");
      },
      (e: Error) => toast.error(snooze ? "Couldn't snooze." : "Couldn't set the reminder.", { description: e.message }),
    );
  };
  return (
    // Portalled menus and dialogs still bubble their clicks here: they must not open the list row.
    <span className="contents" onClick={(e) => e.stopPropagation()}>
      <Menu>
        <Tooltip>
          <TooltipTrigger render={<MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={label} />} />}>
            <Icon className={until ? "text-foreground" : undefined} />
          </TooltipTrigger>
          <TooltipContent>{until ? `${snooze ? "Snoozed until" : "Reminder for"} ${fullDate(until)}` : label}</TooltipContent>
        </Tooltip>
        <MenuContent align="start">
          {times(kind).map((o) => (
            <MenuItem key={o.label} onClick={() => run(o.at)}>
              <span className="flex-1">{o.label}</span>
              <span className="font-mono text-[11px] text-muted-foreground">{short(o.at)}</span>
            </MenuItem>
          ))}
          <MenuItem onClick={() => setPicking(true)}>
            <CalendarIcon />
            Pick a time…
          </MenuItem>
          {until && <MenuItem onClick={() => run(null)}>{snooze ? "Unsnooze" : "Remove the reminder"}</MenuItem>}
        </MenuContent>
      </Menu>
      {picking && (
        <PickTime
          title={snooze ? "Snooze until" : "Remind me if nobody answers"}
          description={snooze ? "The conversation comes back on top of your inbox then." : "Without an answer by then, the conversation shows up under Waiting."}
          action={snooze ? "Snooze" : "Set reminder"}
          onPick={run}
          onClose={() => setPicking(false)}
        />
      )}
    </span>
  );
}

/** Snooze and reminder of the open conversation. A reminder means "if nobody answers by then", so
 *  it is offered only while the last word is yours; for other mail, snooze is the tool. */
export function ThreadTimes({ m, onSnoozed }: { m: MessageDetail; onSnoozed: () => void }) {
  const state = useQuery({ queryKey: ["thread-state", m.id], queryFn: () => api.threadState(m.id) }).data;
  const thread = useQuery({ queryKey: ["thread", m.id], queryFn: () => api.thread(m.id), enabled: (m.thread_size ?? 1) > 1 }).data;
  const me = useAccounts().data?.find((a) => a.id === m.account)?.email.toLowerCase();
  const last = [m, ...(thread ?? [])].reduce((a, b) => ((b.date ?? "") > (a.date ?? "") ? b : a));
  return (
    <>
      <WhenMenu id={m.id} kind="snooze" until={state?.snoozed_until} onDone={onSnoozed} />
      {(state?.remind_at || last.from?.email.toLowerCase() === me) && <WhenMenu id={m.id} kind="remind" until={state?.remind_at} />}
    </>
  );
}

/** A date as `datetime-local` wants it: local time, to the minute. */
const localValue = (d: Date) => new Date(d.getTime() - d.getTimezoneOffset() * 60_000).toISOString().slice(0, 16);

function PickTime({
  title,
  description,
  action,
  onPick,
  onClose,
}: {
  title: string;
  description: string;
  action: string;
  onPick: (d: Date) => void;
  onClose: () => void;
}) {
  const [value, setValue] = useState(() => {
    const d = new Date();
    d.setDate(d.getDate() + 1);
    d.setHours(8, 0, 0, 0);
    return localValue(d);
  });
  const at = new Date(value);
  const ok = at.getTime() > Date.now();
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          <DialogDescription>{description}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <form
            id="pick-time"
            onSubmit={(e) => {
              e.preventDefault();
              if (!ok) return;
              onClose();
              onPick(at);
            }}
          >
            <Field>
              <FieldLabel>Date and time</FieldLabel>
              <Input type="datetime-local" value={value} min={localValue(new Date())} onValueChange={setValue} required autoFocus />
            </Field>
          </form>
        </DialogBody>
        <DialogFooter>
          <DialogClose render={<Button variant="secondary" />}>Cancel</DialogClose>
          <Button type="submit" form="pick-time" disabled={!ok}>
            {action}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
