import { useQueryClient } from "@tanstack/react-query";
import {
  Button,
  InputGroup,
  InputGroupAddon,
  InputGroupClearButton,
  InputGroupInput,
  Kbd,
  Separator,
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
  Spinner,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
  toast,
} from "@zonsh/ui";
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from "@zonsh/ui/resizable";
import { ArrowLeftIcon, LayersIcon, PenLineIcon, RefreshCwIcon, SearchIcon } from "./icons";
import { ActivityList, ActivityReader } from "./activity";
import { ViewEditor } from "./view-editor";
import { Suspense, lazy, useEffect, useMemo, useRef, useState } from "react";
import { type MessageSummary, subscribe } from "./api";
import { MessageList } from "./message-list";
import { Outbox, OutboxReader } from "./outbox";
import { Reader } from "./reader";
import { Boundary } from "./boundary";
import { useShortcuts } from "./shortcuts";
import { AppSidebar, markActivitySeen } from "./sidebar";
import { UpdateNotice } from "./update";
import { useLook } from "./look";
import { cancelSend } from "./outgoing";
import { type AppCtx, type ComposeInit, Ctx, type View, mailboxes, useAccountLooks, useAccounts, useSyncNow, viewIdOf } from "./state";
import type { Changeset } from "./api";

const loadCompose = () => import("./compose");
const loadPalette = () => import("./palette");
const loadSettings = () => import("./settings");
// Not React.lazy: a lazy boundary re-renders in a time-sliced retry, and tiptap's useEditor
// destroys an editor whose effects haven't run within 1 ms, so the first composer opened after a
// page load lost its editor. The module is loaded first and rendered with a normal update instead.
let composeModule: typeof import("./compose") | null = null;
const loadComposeModule = () => loadCompose().then((m) => (composeModule = m));
const Palette = lazy(loadPalette);

// The dialogs are split out to keep the first load small; fetch them while the browser is idle so
// the first open is instant.
const idle = window.requestIdleCallback ?? ((cb: () => void) => setTimeout(cb, 1500));
idle(() => {
  void loadComposeModule();
  void loadPalette();
  void loadSettings();
});
const Settings = lazy(loadSettings);
type SectionId = import("./settings").SectionId;

export function App() {
  const qc = useQueryClient();
  const accountsQ = useAccounts();
  const accounts = accountsQ.data ?? [];
  const firstRun = accountsQ.isSuccess && accounts.length === 0;
  useEffect(() => {
    if (firstRun) setSettings("accounts");
  }, [firstRun]);
  const [view, setViewState] = useState<View>(mailboxes.inbox);
  const [selected, select] = useState<number | null>(null);
  const [query, setQuery] = useState("");
  const [windows, setWindows] = useState<{ key: string; init: ComposeInit }[]>([]);
  const [Dock, setDock] = useState(() => composeModule?.default ?? null);
  useEffect(() => {
    if (windows.length === 0 || Dock) return;
    void loadComposeModule().then((m) => setDock(() => m.default));
  }, [windows.length, Dock]);
  const openCompose = (init: ComposeInit = {}) => {
    // Back in the composer: it doesn't go out under the person's hands.
    if (init.draftId !== undefined) cancelSend(init.draftId);
    setWindows((ws) => {
      if (init.draftId !== undefined && ws.some((w) => w.init.draftId === init.draftId)) return ws;
      if (ws.length >= 3) {
        toast("Three messages are open. Send or close one first.");
        return ws;
      }
      return [...ws, { key: `${Date.now()}-${Math.random()}`, init }];
    });
  };
  const [palette, setPalette] = useState(false);
  const [settings, setSettings] = useState<string | null>(null);
  // The custom-inbox editor: undefined = closed, "" = a new view, else the view's id.
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const { look } = useLook();
  const [syncing, setSyncing] = useState<Set<string>>(new Set());
  const visible = useRef<MessageSummary[]>([]);
  const search = useRef<HTMLInputElement>(null);
  const narrow = useNarrow();
  // On a phone the search field takes the header's place while it is used.
  const [searching, setSearching] = useState(false);
  const openSearch = () => {
    if (narrow) setSearching(true); // Its autoFocus does the rest.
    else search.current?.focus();
  };
  const looks = useAccountLooks();
  const syncNow = useSyncNow();

  // Live updates: the server syncs while this tab is open and tells us what changed.
  useEffect(
    () =>
      subscribe((e) => {
        if (e.type === "sync_started") setSyncing((s) => new Set(s).add(e.account));
        if (e.type === "sync_finished") {
          setSyncing((s) => {
            const n = new Set(s);
            n.delete(e.account);
            return n;
          });
          if (e.fetched || e.removed) {
            qc.invalidateQueries({ queryKey: ["messages"] });
            qc.invalidateQueries({ queryKey: ["followups"] });
            qc.invalidateQueries({ queryKey: ["folders"] });
          }
        }
        if (e.type === "messages_changed") qc.invalidateQueries({ queryKey: ["folders"] });
        if (e.type === "drafts_changed") qc.invalidateQueries({ queryKey: ["drafts"] });
        // An agent (maybe in another zack process) changed something.
        if (e.type === "activity" || e.type === "messages_changed") {
          for (const k of ["messages", "followups", "tags", "thread-state", "activity", "senders", "changesets", "views", "thread-activity"])
            qc.invalidateQueries({ queryKey: [k] });
        }
      }),
    [qc],
  );

  const ctx: AppCtx = useMemo(
    () => ({
      view,
      setView: (v) => {
        setViewState(v);
        select(null);
        setQuery("");
        setSearching(false);
      },
      selected,
      select,
      query,
      setQuery,
      compose: (init) => openCompose(init ?? {}),
      openSettings: (section) => setSettings(section ?? "appearance"),
      accounts: accounts.map((a) => a.id),
      visible,
      openMessage: (id) => {
        // The reader opens any message by id; show it next to the inbox when coming from elsewhere.
        setViewState((v) => (v.kind === "mail" ? v : mailboxes.inbox));
        setQuery("");
        select(id);
      },
      openChangeset: (id) => {
        setViewState(mailboxes.activity);
        setQuery("");
        select(id);
      },
      editView: (id) => setEditing(id ?? ""),
      closeSettings: () => setSettings(null),
    }),
    [view, selected, query, accounts],
  );

  // Opening Agent activity marks what's there as seen (the sidebar counts newer runs).
  useEffect(() => {
    if (view.kind !== "activity") return;
    const list = qc.getQueryData<{ pages: Changeset[][] }>(["changesets"])?.pages.flat() ?? [];
    const recent = qc.getQueryData<Changeset[]>(["changesets", "recent"]) ?? [];
    const top = Math.max(0, ...list.map((c) => c.id), ...recent.map((c) => c.id));
    if (top) markActivitySeen(top);
  });

  useShortcuts(ctx, {
    search: openSearch,
    palette: () => setPalette((p) => !p),
    blocked: palette || settings !== null,
  });

  const title = query ? `Results for “${query}”` : view.title;
  const list = view.kind === "drafts" ? <Outbox /> : view.kind === "activity" ? <ActivityList /> : <MessageList />;
  const reader = view.kind === "drafts" ? <OutboxReader /> : view.kind === "activity" ? <ActivityReader /> : <Reader />;
  const customId = viewIdOf(view);

  const searchField = (
    <span className={`look-halo ${narrow ? "min-w-0 flex-1" : ""}`}>
      <InputGroup className={narrow ? "w-full" : "w-64 transition-[width] duration-150 focus-within:w-80"}>
        <InputGroupInput
          ref={search}
          autoFocus={narrow}
          value={query}
          onValueChange={(v) => {
            setQuery(v);
            select(null);
          }}
          onKeyDown={(e) => e.key === "Escape" && (setQuery(""), setSearching(false), e.currentTarget.blur())}
          placeholder={customId ? `Search ${view.title}` : "Search mail"}
          title="Words, from:, to:, subject:, plus in:inbox, is:unread, kind:list, tag:, older:30d"
          aria-label="Search mail"
        />
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupAddon align="inline-end">
          {query ? <InputGroupClearButton onClear={() => setQuery("")} /> : narrow ? null : <Kbd>/</Kbd>}
        </InputGroupAddon>
      </InputGroup>
    </span>
  );

  return (
    <Ctx.Provider value={ctx}>
      <SidebarProvider
        collapsible="icon"
        className="h-dvh"
        style={{ "--sidebar-width": "var(--z-side-w)" } as React.CSSProperties}
      >
        <AppSidebar />
        <SidebarInset className="flex min-h-0 flex-col overflow-hidden">
          <header className="z-header flex shrink-0 items-center gap-1.5 border-b md:gap-3 border-border/60">
            {narrow && (searching || query) ? (
              <>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label="Close search"
                  onClick={() => {
                    setSearching(false);
                    setQuery("");
                  }}
                >
                  <ArrowLeftIcon />
                </Button>
                {searchField}
              </>
            ) : (
              <>
                <SidebarTrigger size="icon" />
                <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
                <h1 className="m-0 min-w-0 truncate font-heading text-[22px] leading-tight font-light tracking-[-0.015em] max-md:text-xl">{title}</h1>
                {customId && (
                  <Button variant="ghost" size={narrow ? "icon" : "sm"} aria-label="Edit view" onClick={() => setEditing(customId)}>
                    <LayersIcon />
                    {!narrow && "Edit view"}
                  </Button>
                )}
                <div className="ms-auto flex items-center gap-1.5 md:gap-2.5">
                  {narrow ? (
                    <Button variant="ghost" size="icon" className="lit-ghost" aria-label="Search mail" onClick={openSearch}>
                      <SearchIcon />
                    </Button>
                  ) : (
                    searchField
                  )}
                  <Tooltip>
                    <TooltipTrigger
                      render={<Button variant="ghost" size="icon" className="lit-ghost" aria-label="Check for new mail" onClick={() => void syncNow()} />}
                    >
                      {syncing.size ? <Spinner size="sm" label="Syncing" /> : <RefreshCwIcon />}
                    </TooltipTrigger>
                    <TooltipContent>{syncing.size ? `Syncing ${[...syncing].map((id) => looks(id).label).join(", ")}` : "Check for new mail"}</TooltipContent>
                  </Tooltip>
                  <span className="look-glow">
                    <Button className="lit" size={narrow ? "icon" : undefined} aria-label={narrow ? "Compose" : undefined} onClick={() => openCompose()}>
                      <PenLineIcon />
                      {!narrow && "Compose"}
                    </Button>
                    <span className="look-sheen" aria-hidden />
                  </span>
                </div>
              </>
            )}
          </header>
          <div className="min-h-0 flex-1">
            {narrow ? (
              selected === null ? (
                list
              ) : (
                reader
              )
            ) : (
              <ResizablePanelGroup id="zack-panes">
                <ResizablePanel id="list" defaultSize={`${look.layout.list}%`} minSize="24%" maxSize="60%">
                  {list}
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel id="reader" minSize="30%">
                  {reader}
                </ResizablePanel>
              </ResizablePanelGroup>
            )}
          </div>
        </SidebarInset>
      </SidebarProvider>
      {/* One boundary per lazy surface: a sibling that suspends must not hide (and so re-mount the
          layout effects of) an open composer, which tears down its editor view. */}
      {windows.length > 0 && Dock && (
        <Boundary fallback={(e, retry) => <ComposeCrashed error={e} retry={retry} />}>
          <Dock narrow={narrow} windows={windows} onClose={(k) => setWindows((ws) => ws.filter((w) => w.key !== k))} />
        </Boundary>
      )}
      <UpdateNotice onOpen={() => setSettings("about")} />
      {palette && (
        <Suspense>
          <Palette open onOpenChange={setPalette} onSearch={openSearch} />
        </Suspense>
      )}
      {editing !== undefined && <ViewEditor key={editing} id={editing || undefined} onClose={() => setEditing(undefined)} />}
      {settings && (
        <Suspense>
          <Settings section={settings as SectionId} onSection={setSettings} onClose={() => setSettings(null)} />
        </Suspense>
      )}
    </Ctx.Provider>
  );
}

function ComposeCrashed({ error, retry }: { error: Error; retry: () => void }) {
  return (
    <div role="alert" className="surface-card fixed right-5 bottom-5 z-50 flex max-w-sm flex-col gap-3 p-4 text-sm">
      <span>The composer hit an error: {error.message}. Your draft is saved in the Outbox.</span>
      <Button size="sm" variant="secondary" onClick={retry}>
        Reopen
      </Button>
    </div>
  );
}

function useNarrow() {
  const [narrow, setNarrow] = useState(() => matchMedia("(max-width: 767px)").matches);
  useEffect(() => {
    const mq = matchMedia("(max-width: 767px)");
    const on = () => setNarrow(mq.matches);
    mq.addEventListener("change", on);
    return () => mq.removeEventListener("change", on);
  }, []);
  return narrow;
}
