import { useInfiniteQuery } from "@tanstack/react-query";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Button, Empty, EmptyDescription, EmptyMedia, EmptyTitle, Skeleton, Tooltip, TooltipContent, TooltipTrigger } from "@zonsh/ui";
import { ArchiveIcon, BotIcon, ClockIcon, CloudIcon, FlagIcon, InboxIcon, MailOpenIcon, MailIcon, NoteIcon, PaperclipIcon, SearchIcon } from "./icons";
import { memo, useEffect, useMemo, useRef, useState } from "react";
import { type MessageSummary, api } from "./api";
import { ago, shortDate, who } from "./format";
import { LoadError } from "./load-error";
import { useLook } from "./look";
import { useLeaving } from "./outgoing";
import { has, listsThreads, useAccountLooks, useApp, useMailActions } from "./state";
import { WhenMenu } from "./when";

const PAGE = 100;

const EMPTY: Record<string, [string, string]> = {
  needs: [
    "Nobody is waiting on you",
    "Unanswered mail from people you write with shows up here, and anything your agent tags needs-reply.",
  ],
  waiting: ["Nothing pending", "Mail you sent that got no answer after 3 days shows up here, and reminders you set."],
  snoozed: ["Nothing snoozed", "Snooze a conversation to hide it until later; it comes back on top of your inbox."],
};

export function MessageList() {
  const { view, query, selected, select, visible, accounts } = useApp();
  const ROW = useLook().look.layout.row;
  const looks = useAccountLooks();
  const params = view.kind === "mail" ? view.params : {};
  // Search spans every folder (of the current account, if one is open); `remote` asks the
  // servers too, for mail that was never downloaded. Folder views group conversations.
  const [remote, setRemote] = useState(false);
  useEffect(() => setRemote(false), [query]);
  // In a custom inbox, search stays inside it.
  const effective = query ? { account: params.account, view: params.view, q: query, remote } : { ...params, threads: true };
  const unified = !effective.account && accounts.length > 1;

  const q = useInfiniteQuery({
    queryKey: ["messages", effective],
    queryFn: ({ pageParam }) => api.messages({ ...effective, limit: PAGE, offset: pageParam }),
    initialPageParam: 0,
    getNextPageParam: (last, all) => (last.length === PAGE ? all.length * PAGE : undefined),
    placeholderData: (prev) => prev,
  });
  // Mail being moved stays out until it is gone, also when the list is fetched again meanwhile.
  const leaving = useLeaving();
  const rows = useMemo(() => q.data?.pages.flat().filter((m) => !leaving.has(m.id)) ?? [], [q.data, leaving]);
  visible.current = rows;

  const scroller = useRef<HTMLDivElement>(null);
  const v = useVirtualizer({
    count: rows.length,
    getScrollElement: () => scroller.current,
    estimateSize: () => ROW,
    overscan: 12,
  });
  // A new look can change the row height: re-measure.
  useEffect(() => v.measure(), [ROW, v]);

  const items = v.getVirtualItems();
  const last = items.at(-1);
  useEffect(() => {
    if (last && last.index >= rows.length - 20 && q.hasNextPage && !q.isFetchingNextPage && !q.isError) q.fetchNextPage();
  }, [last, rows.length, q]);

  // Keep the selection in view when moving with j/k.
  useEffect(() => {
    const i = rows.findIndex((m) => m.id === selected);
    if (i >= 0) v.scrollToIndex(i, { align: "auto" });
  }, [selected]); // eslint-disable-line react-hooks/exhaustive-deps

  if (q.isPending) return <ListSkeleton row={ROW} />;
  const searchServer = query && !remote && (
    <Button variant="secondary" size="sm" onClick={() => setRemote(true)}>
      <CloudIcon />
      Search all mail on the server
    </Button>
  );
  if (q.isError && !rows.length)
    return <LoadError title={query ? "The search failed" : "Couldn't load this list"} error={q.error} onRetry={() => void q.refetch()} />;
  if (!rows.length)
    return (
      <Empty className="h-full">
        <EmptyMedia>{query ? <SearchIcon /> : <InboxIcon />}</EmptyMedia>
        <EmptyTitle>{query ? "Nothing found" : (EMPTY[view.id]?.[0] ?? "Nothing here")}</EmptyTitle>
        <EmptyDescription>
          {query
            ? remote
              ? "The server found nothing either. Try fewer or different words."
              : "Only recent mail is indexed here. The server has everything."
            : (EMPTY[view.id]?.[1] ??
              (params.view
                ? `Mail matching this view's query shows up here, and anything tagged ${params.view}.`
                : "New mail shows up here as it arrives."))}
        </EmptyDescription>
        {searchServer && <div className="mt-4 flex justify-center">{searchServer}</div>}
      </Empty>
    );

  return (
    <div ref={scroller} className="h-full overflow-y-auto overscroll-contain" role="listbox" aria-label={view.title}>
      {searchServer && (
        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5 border-b border-border/50 px-4 py-2 text-xs text-muted-foreground">
          <span>{q.isFetching ? "Searching…" : `${rows.length}${q.hasNextPage ? "+" : ""} in recent mail`}</span>
          {searchServer}
        </div>
      )}
      {q.isError && (
        <div role="alert" className="flex items-center justify-between gap-3 border-b border-border/50 px-4 py-2 text-xs text-muted-foreground">
          <span className="min-w-0 truncate">Couldn't refresh: {q.error.message}</span>
          <Button variant="secondary" size="sm" onClick={() => void (q.isFetchNextPageError ? q.fetchNextPage() : q.refetch())}>
            Try again
          </Button>
        </div>
      )}
      <div style={{ height: v.getTotalSize(), position: "relative" }}>
        {items.map((it) => {
          const m = rows[it.index]!;
          return (
            <Row
              key={m.id}
              m={m}
              top={it.start}
              selected={m.id === selected}
              tone={unified ? looks(m.account).tone : undefined}
              whole={listsThreads(view, query)}
              onOpen={select}
            />
          );
        })}
      </div>
    </div>
  );
}

const Row = memo(function Row({
  m,
  top,
  selected,
  tone,
  whole,
  onOpen,
}: {
  m: MessageSummary;
  top: number;
  selected: boolean;
  tone?: string;
  /** The row stands for a conversation, not one message. */
  whole: boolean;
  onOpen: (id: number) => void;
}) {
  const { flag, move } = useMailActions();
  const unread = !has(m, "seen");
  const flagged = has(m, "flagged");
  return (
    <div
      role="option"
      aria-selected={selected}
      tabIndex={-1}
      onClick={() => onOpen(m.id)}
      style={{ transform: `translateY(${top}px)` }}
      className="z-row group absolute inset-x-0 top-0 flex cursor-default items-center gap-3 border-b border-border/50 select-none"
    >
      <div className="flex min-w-0 flex-1 items-start gap-3">
      <div className="flex w-2 shrink-0 flex-col items-center pt-1.5">
        {unread && <span className="size-2 rounded-full bg-foreground" aria-label="Unread" />}
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <div className="flex items-center gap-2">
          {tone && <span className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--tone-${tone})` }} aria-hidden />}
          <span className={`min-w-0 flex-1 truncate text-sm ${unread ? "font-semibold text-foreground" : "text-foreground-soft"}`}>
            {who(m.from)}
            {(m.thread_size ?? 1) > 1 && <span className="ms-1.5 font-mono text-[11px] font-normal text-muted-foreground">{m.thread_size}</span>}
          </span>
          <span className="flex shrink-0 items-center gap-1.5 font-mono text-[11px] text-muted-foreground group-hover:hidden group-has-data-popup-open:hidden">
            {recentlyTouched(m) && <Touched m={m} />}
            {m.snoozed_until && <ClockIcon className="size-3" aria-label={`Snoozed until ${m.snoozed_until}`} />}
            {m.note && <NoteIcon className="size-3" aria-label="Has a note" />}
            {m.has_attachments && <PaperclipIcon className="size-3" aria-label="Has attachments" />}
            {flagged && <FlagIcon className="size-3 text-warning" aria-label="Flagged" />}
            {shortDate(m.date)}
          </span>
          <span className="-my-1 hidden shrink-0 items-center group-hover:flex group-has-data-popup-open:flex">
            <RowAction label="Archive" onClick={() => move(m, "archive", "Archived.", whole)}>
              <ArchiveIcon />
            </RowAction>
            <WhenMenu id={m.id} kind="snooze" until={m.snoozed_until} />
            <RowAction label={flagged ? "Unflag" : "Flag"} onClick={() => flag([m.id], "flagged", !flagged)}>
              <FlagIcon />
            </RowAction>
            <RowAction label={unread ? "Mark as read" : "Mark as unread"} onClick={() => flag([m.id], "seen", unread)}>
              {unread ? <MailOpenIcon /> : <MailIcon />}
            </RowAction>
          </span>
        </div>
        <div className="flex min-w-0 items-center gap-2">
          <span className={`min-w-0 flex-1 truncate text-sm ${unread ? "font-medium text-foreground" : "text-foreground-soft"}`}>
            {m.subject || "(no subject)"}
          </span>
          {m.tags?.length ? (
            <span className="flex shrink-0 gap-1">
              {m.tags.slice(0, 3).map((t) => (
                <span key={t} className="rounded-full border border-border/80 px-1.5 font-mono text-[10px] leading-4 text-muted-foreground">
                  {t}
                </span>
              ))}
            </span>
          ) : null}
        </div>
        <div className="truncate text-[13px] text-muted-foreground">{m.preview}</div>
      </div>
      </div>
    </div>
  );
});

const WEEK = 7 * 86_400_000;
const recentlyTouched = (m: MessageSummary) => !!m.touched && Date.now() - new Date(m.touched.at).getTime() < WEEK;

/** A quiet mark on conversations an agent or rule changed this week. */
function Touched({ m }: { m: MessageSummary }) {
  const by = m.touched!.by === "rule" ? "A rule" : "Your agent";
  return (
    <Tooltip>
      <TooltipTrigger render={<span className="inline-flex" />}>
        <BotIcon className="size-3" aria-label={`${by} changed this ${ago(m.touched!.at)}`} />
      </TooltipTrigger>
      <TooltipContent>
        {by} changed this {ago(m.touched!.at)}
      </TooltipContent>
    </Tooltip>
  );
}

function RowAction({ label, onClick, children }: { label: string; onClick: () => void; children: React.ReactNode }) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={label}
            onClick={(e) => {
              e.stopPropagation();
              onClick();
            }}
          />
        }
      >
        {children}
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}

function ListSkeleton({ row }: { row: number }) {
  return (
    <div aria-busy="true" className="flex flex-col">
      <span className="sr-only">Loading messages…</span>
      {Array.from({ length: 9 }, (_, i) => (
        <div key={i} className="z-row flex flex-col justify-center gap-1 border-b border-border/50 ps-10" style={{ height: row }}>
          <Skeleton className="w-2/5 text-sm" />
          <Skeleton className="w-4/5 text-sm" />
          <Skeleton className="w-3/5 text-[13px]" />
        </div>
      ))}
    </div>
  );
}
