import { useQueryClient } from "@tanstack/react-query";
import { Button, Empty, EmptyDescription, EmptyMedia, EmptyTitle, Separator, Tag, toast } from "@zonsh/ui";
import { BotIcon, SendIcon, SquarePenIcon, Trash2Icon, UserIcon } from "./icons";
import { useState } from "react";
import { type Draft, api } from "./api";
import { shortDate } from "./format";
import { useApp, useDrafts } from "./state";

/** Drafts and the approval queue: what agents prepared waits here for a human to send. */
export function Outbox() {
  const { selected, select } = useApp();
  const drafts = useDrafts().data ?? [];
  const order = { pending: 0, failed: 1, sent: 2 } as const;
  const sorted = [...drafts].sort((a, b) => order[a.status] - order[b.status] || b.id - a.id);
  if (!sorted.length)
    return (
      <Empty className="h-full">
        <EmptyMedia>
          <SquarePenIcon />
        </EmptyMedia>
        <EmptyTitle>Outbox is empty</EmptyTitle>
        <EmptyDescription>Drafts you save and messages agents prepare for you wait here until they're sent.</EmptyDescription>
      </Empty>
    );
  return (
    <ul className="m-0 h-full list-none overflow-y-auto p-0" role="listbox" aria-label="Outbox">
      {sorted.map((d) => (
        <li
          key={d.id}
          role="option"
          aria-selected={d.id === selected}
          onClick={() => select(d.id)}
          className={`flex cursor-default flex-col gap-1 border-b border-border/50 px-4 py-2.5 select-none ${
            d.id === selected ? "material-row bg-foreground/[0.06]" : "hover:bg-foreground/[0.03]"
          }`}
        >
          <div className="flex items-center gap-2">
            <Origin d={d} />
            <span className="min-w-0 flex-1 truncate text-[13px] font-medium">{d.to.join(", ") || "No recipients"}</span>
            <Status d={d} />
          </div>
          <div className="truncate text-[13px] text-foreground-soft">{d.subject || "(no subject)"}</div>
          <div className="truncate text-xs text-muted-foreground">{d.body.trim().split("\n")[0]}</div>
        </li>
      ))}
    </ul>
  );
}

function Origin({ d }: { d: Draft }) {
  return d.origin === "agent" ? (
    <Tag tone="violet" className="shrink-0">
      <BotIcon />
      Agent
    </Tag>
  ) : (
    <Tag variant="muted" className="shrink-0">
      <UserIcon />
      You
    </Tag>
  );
}

function Status({ d }: { d: Draft }) {
  if (d.status === "sent") return <Tag tone="success" dot>Sent</Tag>;
  if (d.status === "failed") return <Tag tone="destructive" dot>Failed</Tag>;
  return <span className="font-mono text-[11px] text-muted-foreground">{shortDate(d.created_at)}</span>;
}

export function OutboxReader() {
  const { selected, select, compose } = useApp();
  const qc = useQueryClient();
  const d = (useDrafts().data ?? []).find((x) => x.id === selected);
  const [busy, setBusy] = useState(false);
  if (!d)
    return (
      <Empty className="h-full">
        <EmptyTitle>Nothing selected</EmptyTitle>
        <EmptyDescription>Pick a draft to review, edit or send it.</EmptyDescription>
      </Empty>
    );
  const send = async () => {
    setBusy(true);
    try {
      await api.sendDraft(d.id);
      toast.success("Sent.");
    } catch (e) {
      toast.error("Couldn't send it.", { description: (e as Error).message });
    } finally {
      setBusy(false);
      qc.invalidateQueries({ queryKey: ["drafts"] });
    }
  };
  const remove = async () => {
    await api.deleteDraft(d.id);
    select(null);
    qc.invalidateQueries({ queryKey: ["drafts"] });
    toast("Draft deleted.");
  };
  return (
    <article className="flex h-full min-h-0 flex-col">
      <div className="flex shrink-0 items-center gap-2 border-b border-border/60 px-3 py-1.5">
        <Origin d={d} />
        <span className="font-mono text-[11px] text-muted-foreground">from {d.account}</span>
        <span className="ms-auto flex gap-2">
          <Button variant="ghost" size="sm" onClick={remove}>
            <Trash2Icon />
            Delete
          </Button>
          {d.status !== "sent" && (
            <>
              <Button variant="secondary" size="sm" onClick={() => compose({ ...d, draftId: d.id })}>
                <SquarePenIcon />
                Edit
              </Button>
              <Button size="sm" loading={busy} onClick={send}>
                <SendIcon />
                {d.origin === "agent" ? "Approve and send" : "Send"}
              </Button>
            </>
          )}
        </span>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="z-reader mx-auto flex flex-col gap-4 py-8">
          {d.error && <p className="m-0 text-sm text-destructive">Last attempt failed: {d.error}</p>}
          <h2 className="m-0 font-heading text-[26px] leading-[1.15] font-light">{d.subject || "(no subject)"}</h2>
          <dl className="m-0 grid grid-cols-[4rem_1fr] gap-y-1 text-[13px]">
            <dt className="font-mono text-[11px] text-muted-foreground uppercase">To</dt>
            <dd className="m-0">{d.to.join(", ")}</dd>
            {d.cc.length > 0 && (
              <>
                <dt className="font-mono text-[11px] text-muted-foreground uppercase">Cc</dt>
                <dd className="m-0">{d.cc.join(", ")}</dd>
              </>
            )}
            {d.bcc.length > 0 && (
              <>
                <dt className="font-mono text-[11px] text-muted-foreground uppercase">Bcc</dt>
                <dd className="m-0">{d.bcc.join(", ")}</dd>
              </>
            )}
          </dl>
          <Separator />
          <div className="text-[14px] leading-relaxed whitespace-pre-wrap">{d.body}</div>
        </div>
      </div>
    </article>
  );
}
