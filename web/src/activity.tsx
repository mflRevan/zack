import { useInfiniteQuery, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Empty,
  EmptyDescription,
  EmptyMedia,
  EmptyTitle,
  NativeSelect,
  NativeSelectOption,
  Separator,
  Skeleton,
  Tag,
  toast,
} from "@zonsh/ui";
import { useState } from "react";
import { type Activity, type ActivityItem, type Changeset, api } from "./api";
import { ago, fullDate } from "./format";
import { ArrowLeftIcon, ArrowRightIcon, BotIcon, SquarePenIcon, UndoIcon, WorkflowIcon } from "./icons";
import { LoadError } from "./load-error";
import { mailboxes, useAccountLooks, useApp } from "./state";

/** How an action reads in a summary ("3 moves") and as a group heading. */
const ACTIONS: Record<string, { one: string; many: string; heading: string }> = {
  move: { one: "move", many: "moves", heading: "Moved" },
  tag: { one: "tag change", many: "tag changes", heading: "Tagged" },
  note: { one: "note", many: "notes", heading: "Notes" },
  snooze: { one: "snooze", many: "snoozes", heading: "Snoozed" },
  remind: { one: "reminder", many: "reminders", heading: "Reminders" },
  followup: { one: "follow-up", many: "follow-ups", heading: "Follow-ups" },
  flag: { one: "flag change", many: "flag changes", heading: "Flags" },
  draft: { one: "draft", many: "drafts", heading: "Drafts for you to review" },
  view: { one: "view change", many: "view changes", heading: "Custom inboxes" },
  propose: { one: "suggestion", many: "suggestions", heading: "Suggestions" },
};
const action = (a: string) => ACTIONS[a] ?? { one: a, many: a, heading: a };

export const actionSummary = (c: Changeset) =>
  c.actions.map(([a, n]) => `${n} ${n === 1 ? action(a).one : action(a).many}`).join(" · ");

function Who({ actor }: { actor: string }) {
  return actor === "rule" ? (
    <Tag tone="aqua" className="shrink-0">
      <WorkflowIcon />
      Rule
    </Tag>
  ) : (
    <Tag tone="violet" className="shrink-0">
      <BotIcon />
      Agent
    </Tag>
  );
}

const PAGE = 40;

/** Agent and rule work, one changeset per row, newest first. */
export function ActivityList() {
  const { selected, select } = useApp();
  const looks = useAccountLooks();
  const q = useInfiniteQuery({
    queryKey: ["changesets"],
    queryFn: ({ pageParam }) => api.changesets(pageParam, PAGE),
    initialPageParam: undefined as number | undefined,
    // Ordered by the latest change, not by id: go on after the page's last one.
    getNextPageParam: (last) => (last.length === PAGE ? last.at(-1)!.id : undefined),
  });
  const [who, setWho] = useState("");
  const [what, setWhat] = useState("");
  const all = q.data?.pages.flat() ?? [];
  const rows = all.filter((c) => (!who || (c.actor === "rule") === (who === "rule")) && (!what || c.actions.some(([a]) => a === what)));
  const kinds = [...new Set([...Object.keys(ACTIONS).filter((a) => all.some((c) => c.actions.some(([x]) => x === a))), ...(what ? [what] : [])])];
  if (q.isPending)
    return (
      <div aria-busy="true" className="flex flex-col">
        {Array.from({ length: 6 }, (_, i) => (
          <div key={i} className="flex flex-col gap-1 border-b border-border/50 px-4 py-2.5">
            <Skeleton className="w-3/5 text-[13px]" />
            <Skeleton className="w-2/5 text-xs" />
          </div>
        ))}
      </div>
    );
  if (q.isError && !all.length) return <LoadError title="Couldn't load the activity" error={q.error} onRetry={() => void q.refetch()} />;
  if (!all.length)
    return (
      <Empty className="h-full">
        <EmptyMedia>
          <BotIcon />
        </EmptyMedia>
        <EmptyTitle>No agent activity yet</EmptyTitle>
        <EmptyDescription>
          What agents and your custom inboxes' rules change shows up here, grouped by run, with what changed and a way to undo it.
        </EmptyDescription>
      </Empty>
    );
  return (
    <div className="flex h-full flex-col">
    <div className="flex shrink-0 gap-2 border-b border-border/50 px-4 py-2">
      <NativeSelect size="sm" aria-label="Changed by" value={who} onChange={(e) => setWho(e.target.value)}>
        <NativeSelectOption value="">Agents and rules</NativeSelectOption>
        <NativeSelectOption value="agent">Agents</NativeSelectOption>
        <NativeSelectOption value="rule">Rules</NativeSelectOption>
      </NativeSelect>
      <NativeSelect size="sm" aria-label="Kind of change" value={what} onChange={(e) => setWhat(e.target.value)}>
        <NativeSelectOption value="">All changes</NativeSelectOption>
        {kinds.map((a) => (
          <NativeSelectOption key={a} value={a}>
            {action(a).heading}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </div>
    <ul className="m-0 min-h-0 flex-1 list-none overflow-y-auto p-0" role="listbox" aria-label="Agent activity">
      {!rows.length && <li className="px-4 py-6 text-center text-sm text-muted-foreground">Nothing like that {q.hasNextPage ? "in the runs loaded so far" : "yet"}.</li>}
      {rows.map((c) => {
        const undone = c.undone > 0 && c.undoable === 0;
        return (
          <li
            key={c.id}
            role="option"
            aria-selected={c.id === selected}
            tabIndex={0}
            onClick={() => select(c.id)}
            onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), select(c.id))}
            className={`flex cursor-default flex-col gap-1 border-b border-border/50 px-4 py-2.5 outline-offset-[-2px] select-none ${
              c.id === selected ? "material-row bg-foreground/[0.06]" : "hover:bg-foreground/[0.03]"
            }`}
          >
            <div className="flex items-center gap-2">
              <Who actor={c.actor} />
              <span className={`min-w-0 flex-1 truncate text-[13px] font-medium ${undone ? "text-muted-foreground line-through" : ""}`}>
                {c.title}
              </span>
              <time className="shrink-0 font-mono text-[11px] text-muted-foreground" dateTime={c.updated}>
                {ago(c.updated)}
              </time>
            </div>
            <div className="flex items-center gap-2 text-xs text-muted-foreground">
              <span className="min-w-0 flex-1 truncate">{actionSummary(c)}</span>
              {c.undone > 0 && <span className="shrink-0 font-mono text-[11px]">{undone ? "undone" : `${c.undone} undone`}</span>}
              <span className="flex shrink-0 gap-1" aria-label={`Accounts: ${c.accounts.map((a) => looks(a).label).join(", ")}`}>
                {c.accounts.map((a) => (
                  <span key={a} className="size-1.5 rounded-full" style={{ background: `var(--tone-${looks(a).tone})` }} />
                ))}
              </span>
            </div>
          </li>
        );
      })}
      {q.hasNextPage && (
        <li className="flex justify-center p-3">
          <Button variant="ghost" size="sm" loading={q.isFetchingNextPage} onClick={() => q.fetchNextPage()}>
            Load older
          </Button>
        </li>
      )}
    </ul>
    </div>
  );
}

/** Refresh everything an undo can change. */
function useRefresh() {
  const qc = useQueryClient();
  return () => {
    for (const k of ["changesets", "changeset", "messages", "folders", "tags", "views", "thread-state", "followups", "drafts", "activity", "thread-activity"])
      qc.invalidateQueries({ queryKey: [k] });
  };
}

/** One changeset as a readable diff: grouped by action, each with what it touched. */
export function ActivityReader() {
  const { selected, select } = useApp();
  const qc = useQueryClient();
  const refresh = useRefresh();
  const q = useQuery({ queryKey: ["changeset", selected], queryFn: () => api.changeset(selected!), enabled: selected !== null });
  const [confirm, setConfirm] = useState(false);
  const [busy, setBusy] = useState(false);
  if (selected === null)
    return (
      <Empty className="h-full">
        <EmptyMedia>
          <BotIcon />
        </EmptyMedia>
        <EmptyTitle>Nothing selected</EmptyTitle>
        <EmptyDescription>Pick a run to see exactly what changed, and undo all of it or any part.</EmptyDescription>
      </Empty>
    );
  if (q.isError)
    return (
      <Empty className="h-full">
        <EmptyTitle>Couldn't load this run</EmptyTitle>
        <EmptyDescription>{q.error.message}</EmptyDescription>
      </Empty>
    );
  const entries = q.data;
  if (!entries) return null;
  const meta = (qc.getQueryData<{ pages: Changeset[][] }>(["changesets"])?.pages.flat() ?? []).find((c) => c.id === selected);
  const undoable = entries.filter((e) => e.can_undo);
  const actor = meta?.actor ?? entries[0]?.actor ?? "agent";
  const groups: [string, Activity[]][] = [];
  for (const e of entries) {
    const g = groups.find(([a]) => a === e.action);
    if (g) g[1].push(e);
    else groups.push([e.action, [e]]);
  }

  const undoAll = async () => {
    setBusy(true);
    try {
      const r = await api.undoChangeset(selected);
      if (r.errors.length) toast.warning(`Undid ${r.undone}; ${r.errors.length} couldn't be undone.`, { description: r.errors.join("\n") });
      else toast.success(r.undone === 1 ? "Undone." : `Undid all ${r.undone} changes.`);
    } catch (e) {
      toast.error("Couldn't undo.", { description: (e as Error).message });
    } finally {
      setBusy(false);
      refresh();
    }
  };

  return (
    <article className="flex h-full min-h-0 flex-col" aria-label={meta?.title ?? "Agent run"}>
      <div className="flex shrink-0 items-center gap-2 border-b border-border/60 px-3 py-1.5">
        <Button variant="ghost" size="icon-sm" className="md:hidden" aria-label="Back to the list" onClick={() => select(null)}>
          <ArrowLeftIcon />
        </Button>
        <Who actor={actor} />
        <span className="truncate font-mono text-[11px] text-muted-foreground">{fullDate(meta?.at ?? entries[0]?.at)}</span>
        <span className="ms-auto">
          {undoable.length > 0 && (
            <Button
              variant="secondary"
              size="sm"
              loading={busy}
              onClick={() => (undoable.length > 1 ? setConfirm(true) : undoAll())}
            >
              <UndoIcon />
              {undoable.length > 1 ? "Undo all" : "Undo"}
            </Button>
          )}
        </span>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto">
        <div className="z-reader @container mx-auto flex flex-col gap-6 py-8">
          <div className="flex flex-col gap-2">
            <h2 className="m-0 font-heading text-[26px] leading-[1.15] font-light break-words">{meta?.title ?? "Agent run"}</h2>
            {meta && <p className="m-0 text-sm text-muted-foreground">{actionSummary(meta)}</p>}
          </div>
          {groups.map(([a, list]) => (
            <section key={a} className="flex flex-col gap-3">
              <Separator />
              <h3 className="m-0 font-mono text-[11px] tracking-wide text-muted-foreground uppercase">
                {action(a).heading} · {list.length}
              </h3>
              {list.length > 4 && list.every((e) => (e.detail?.length ?? 0) <= 1) ? (
                <Compact list={list} onUndone={refresh} />
              ) : (
                <ul className="m-0 flex list-none flex-col gap-4 p-0">
                  {list.map((e) => (
                    <Entry key={e.id} e={e} onUndone={refresh} />
                  ))}
                </ul>
              )}
            </section>
          ))}
        </div>
      </div>
      <AlertDialog open={confirm} onOpenChange={setConfirm}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Undo this whole run?</AlertDialogTitle>
            <AlertDialogDescription>
              All {undoable.length} changes are taken back, newest first: moved mail goes back where it was, tags and notes return
              to how they were, drafts that weren't sent are deleted.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
            <AlertDialogClose render={<Button />} onClick={undoAll}>
              Undo all {undoable.length}
            </AlertDialogClose>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </article>
  );
}

const SHOWN = 6;

/** Many one-conversation entries (a tag run over 80 conversations): one dense row each. */
function Compact({ list, onUndone }: { list: Activity[]; onUndone: () => void }) {
  const [all, setAll] = useState(false);
  const shown = all ? list : list.slice(0, 8);
  return (
    <ul className="m-0 flex list-none flex-col p-0">
      {shown.map((e) => (
        <CompactRow key={e.id} e={e} onUndone={onUndone} />
      ))}
      {list.length > 8 && (
        <li>
          <Button variant="ghost" size="sm" className="text-muted-foreground" onClick={() => setAll((x) => !x)}>
            {all ? "Show fewer" : `Show all ${list.length}`}
          </Button>
        </li>
      )}
    </ul>
  );
}

function CompactRow({ e, onUndone }: { e: Activity; onUndone: () => void }) {
  const { openMessage } = useApp();
  const [busy, setBusy] = useState(false);
  const it = e.detail?.[0];
  const title = it?.subject || e.summary;
  const undo = async () => {
    setBusy(true);
    try {
      await api.undo(e.id);
    } catch (err) {
      toast.error("Couldn't undo.", { description: (err as Error).message });
    } finally {
      setBusy(false);
      onUndone();
    }
  };
  return (
    <li className={`flex min-h-9 items-center gap-2 border-b border-border/40 text-[13px] last:border-b-0 ${e.undone_at ? "opacity-60" : ""}`}>
      {it?.id !== undefined ? (
        <button
          type="button"
          className={`min-w-0 truncate text-start underline-offset-2 hover:underline focus-visible:underline ${e.undone_at ? "line-through" : ""}`}
          onClick={() => openMessage(it.id!)}
          title={e.summary}
        >
          {title}
        </button>
      ) : (
        <span className={`min-w-0 truncate ${e.undone_at ? "line-through" : ""}`} title={e.summary}>
          {title}
        </span>
      )}
      {it?.from && <span className="hidden min-w-0 truncate text-xs text-muted-foreground @lg:inline">{it.from}</span>}
      <span className="ms-auto flex shrink-0 items-center gap-1">
        {it?.added?.map((t) => (
          <Tag key={`+${t}`} tone="success" variant="outline" className="font-mono">
            +{t}
          </Tag>
        ))}
        {it?.removed?.map((t) => (
          <Tag key={`-${t}`} tone="destructive" variant="outline" className="font-mono">
            −{t}
          </Tag>
        ))}
        {e.can_undo && !e.undone_at && (
          <Button variant="ghost" size="sm" loading={busy} onClick={undo} aria-label={`Undo: ${e.summary}`}>
            Undo
          </Button>
        )}
      </span>
    </li>
  );
}

function Entry({ e, onUndone }: { e: Activity; onUndone: () => void }) {
  const [all, setAll] = useState(false);
  const [busy, setBusy] = useState(false);
  const items = e.detail ?? [];
  const shown = all ? items : items.slice(0, SHOWN);
  const undo = async () => {
    setBusy(true);
    try {
      await api.undo(e.id);
      toast.success("Undone.");
    } catch (err) {
      toast.error("Couldn't undo.", { description: (err as Error).message });
    } finally {
      setBusy(false);
      onUndone();
    }
  };
  return (
    <li className={`flex flex-col gap-2 ${e.undone_at ? "opacity-60" : ""}`}>
      <div className="flex items-start gap-2">
        <p className={`m-0 min-w-0 flex-1 text-sm ${e.undone_at ? "line-through" : ""}`}>{e.summary}</p>
        {e.undone_at ? (
          <span className="shrink-0 font-mono text-[11px] text-muted-foreground">undone {ago(e.undone_at)}</span>
        ) : e.can_undo ? (
          <Button variant="ghost" size="sm" loading={busy} onClick={undo} aria-label={`Undo: ${e.summary}`}>
            Undo
          </Button>
        ) : null}
      </div>
      {items.length > 0 && (
        <ul className="m-0 flex list-none flex-col border-l border-border/70 p-0 ps-3">
          {shown.map((it, i) => (
            <Item key={i} action={e.action} it={it} />
          ))}
          {items.length > SHOWN && (
            <li>
              <Button variant="ghost" size="sm" className="text-muted-foreground" onClick={() => setAll((x) => !x)}>
                {all ? "Show fewer" : `Show all ${items.length}`}
              </Button>
            </li>
          )}
        </ul>
      )}
    </li>
  );
}

/** One conversation (or view, draft, sender) an entry touched, with what changed on it. */
function Item({ action, it }: { action: string; it: ActivityItem }) {
  const { openMessage, setView, select } = useApp();
  if (action === "view")
    return (
      <li className="flex flex-col gap-0.5 py-1 text-[13px]">
        <span className="font-medium">
          {it.name} <span className="font-mono text-[11px] text-muted-foreground">#{it.view}</span>
        </span>
        {it.query && <code className="font-mono text-xs text-muted-foreground">{it.query}</code>}
        {it.about && <span className="text-xs text-muted-foreground">{it.about}</span>}
      </li>
    );
  if (action === "propose")
    return (
      <li className="py-1 text-[13px]">
        Unsubscribe from <span className="font-mono text-xs">{it.sender}</span>
        {it.reason && <span className="text-muted-foreground"> · {it.reason}</span>}
      </li>
    );
  const title = it.subject || (it.draft !== undefined ? "(no subject)" : "(conversation gone)");
  return (
    <li className="flex flex-col gap-1 py-1">
      <div className="flex min-w-0 items-baseline gap-2 text-[13px]">
        {it.id !== undefined ? (
          <button
            type="button"
            className="min-w-0 truncate text-start font-medium underline-offset-2 hover:underline focus-visible:underline"
            onClick={() => openMessage(it.id!)}
          >
            {title}
          </button>
        ) : (
          <span className="min-w-0 truncate font-medium">{title}</span>
        )}
        {it.from && <span className="min-w-0 truncate text-xs text-muted-foreground">{it.from}</span>}
      </div>
      {(it.added?.length || it.removed?.length) ? (
        <div className="flex flex-wrap gap-1">
          {it.added?.map((t) => (
            <Tag key={`+${t}`} tone="success" variant="outline" className="font-mono">
              +{t}
            </Tag>
          ))}
          {it.removed?.map((t) => (
            <Tag key={`-${t}`} tone="destructive" variant="outline" className="font-mono">
              −{t}
            </Tag>
          ))}
        </div>
      ) : null}
      {action === "note" && (
        <div className="flex flex-col gap-1 text-xs">
          {it.previous && <p className="m-0 whitespace-pre-wrap text-muted-foreground line-through">{it.previous}</p>}
          {it.note ? <p className="m-0 whitespace-pre-wrap">{it.note}</p> : <p className="m-0 text-muted-foreground">Note removed</p>}
        </div>
      )}
      {action === "snooze" && it.until && (
        <span className="flex items-center gap-1 text-xs text-muted-foreground">
          <ArrowRightIcon className="size-3" /> until {fullDate(it.until)}
        </span>
      )}
      {action === "draft" && it.draft !== undefined && (
        <div>
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              setView(mailboxes.drafts);
              select(it.draft!);
            }}
          >
            <SquarePenIcon />
            Review the draft{it.to?.length ? ` to ${it.to.join(", ")}` : ""}
          </Button>
        </div>
      )}
    </li>
  );
}

/** Agent history of one conversation, as a quiet line in the reader. */
export function AgentTrail({ id, touched }: { id: number; touched?: { by: string; at: string; changeset?: number } }) {
  const { openChangeset } = useApp();
  const q = useQuery({ queryKey: ["thread-activity", id], queryFn: () => api.threadActivity(id), enabled: !!touched });
  if (!touched) return null;
  const latest = q.data?.[0];
  const more = (q.data?.length ?? 0) - 1;
  const cs = latest?.changeset ?? touched.changeset;
  return (
    <div className="flex items-center gap-2 text-xs text-muted-foreground max-md:flex-wrap">
      {touched.by === "rule" ? <WorkflowIcon className="size-3.5 shrink-0" /> : <BotIcon className="size-3.5 shrink-0" />}
      <span className={`min-w-0 truncate max-md:basis-[85%] ${latest?.undone_at ? "line-through" : ""}`}>
        {touched.by === "rule" ? "Rule" : "Agent"}: {latest?.summary ?? "changed this conversation"}
      </span>
      <time className="shrink-0 font-mono text-[11px]" dateTime={touched.at}>
        · {ago(touched.at)}
      </time>
      {more > 0 && <span className="shrink-0">· {more} earlier</span>}
      {cs !== undefined && (
        <Button variant="ghost" size="sm" className="ms-auto shrink-0 max-md:-me-3" onClick={() => openChangeset(cs)}>
          See what changed
        </Button>
      )}
    </div>
  );
}
