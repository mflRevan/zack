import { type InfiniteData, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "@zonsh/ui";
import { createContext, useContext } from "react";
import { type Account, type Compose, type Flag, type ListParams, type MessageSummary, type ViewInfo, api } from "./api";
import { type Tone, toneFor } from "./format";
import { moveLater } from "./outgoing";

export type View =
  | { kind: "mail"; id: string; title: string; params: ListParams }
  | { kind: "drafts"; id: "drafts"; title: string }
  | { kind: "activity"; id: "activity"; title: string };

export const mailboxes = {
  inbox: { kind: "mail", id: "inbox", title: "Inbox", params: { folder: "inbox" } },
  unread: { kind: "mail", id: "unread", title: "Unread", params: { folder: "inbox", unread: true } },
  flagged: { kind: "mail", id: "flagged", title: "Flagged", params: { flagged: true } },
  drafts: { kind: "drafts", id: "drafts", title: "Outbox" },
  sent: { kind: "mail", id: "sent", title: "Sent", params: { folder: "sent" } },
  archive: { kind: "mail", id: "archive", title: "Archive", params: { folder: "archive" } },
  junk: { kind: "mail", id: "junk", title: "Junk", params: { folder: "junk" } },
  trash: { kind: "mail", id: "trash", title: "Trash", params: { folder: "trash" } },
  needs: { kind: "mail", id: "needs", title: "Needs reply", params: { followups: "needs_reply" } },
  waiting: { kind: "mail", id: "waiting", title: "Waiting", params: { followups: "waiting" } },
  snoozed: { kind: "mail", id: "snoozed", title: "Snoozed", params: { snoozed: true, threads: true } },
  activity: { kind: "activity", id: "activity", title: "Agent activity" },
} satisfies Record<string, View>;

/** A custom inbox as a mailbox view. */
export const customView = (v: { id: string; name: string }): View => ({
  kind: "mail",
  id: `view:${v.id}`,
  title: v.name || v.id,
  params: { view: v.id, threads: true },
});

/** The custom inbox a view shows, if it is one. */
export const viewIdOf = (v: View) => (v.kind === "mail" && v.params.view ? v.params.view : null);

export const useViews = () => useQuery<ViewInfo[]>({ queryKey: ["views"], queryFn: api.views });

export const tagView = (tag: string): View => ({ kind: "mail", id: `tag:${tag}`, title: `#${tag}`, params: { tag } });

export const useTags = () => useQuery({ queryKey: ["tags"], queryFn: api.tags });
export const useFollowups = (kind: "needs_reply" | "waiting") =>
  // Its own key: everything under "messages" is a paged list that mail actions patch in place.
  useQuery({ queryKey: ["followups", kind], queryFn: () => api.messages({ followups: kind }) });

export const folderView = (account: string, path: string): View => ({
  kind: "mail",
  id: `${account}:${path}`,
  title: path.replace(/^\[Gmail\]\//, ""),
  params: { account, folder: path },
});

export interface ComposeInit extends Partial<Compose> {
  /** Replace this draft when sending/saving. */
  draftId?: number;
  /** `body` is composer markdown already (Undo of a send), not a draft's plain text. */
  markdown?: boolean;
}

export interface AppCtx {
  view: View;
  setView: (v: View) => void;
  selected: number | null;
  select: (id: number | null) => void;
  query: string;
  setQuery: (q: string) => void;
  compose: (init?: ComposeInit) => void;
  /** Open Settings (optionally at a section). */
  /** Open settings, optionally at a section (appearance, accounts, agents, storage, keyboard, about). */
  openSettings: (section?: string) => void;
  accounts: string[];
  /** The ids currently listed, in order (for next/previous and selection after archive). */
  visible: React.RefObject<MessageSummary[]>;
  /** Open a conversation by a message id (from Agent activity), wherever it lives. */
  openMessage: (id: number) => void;
  /** Show a changeset in Agent activity. */
  openChangeset: (id: number) => void;
  /** Create (no id) or edit a custom inbox. */
  editView: (id?: string) => void;
  closeSettings: () => void;
}

export const Ctx = createContext<AppCtx | null>(null);
export const useApp = () => useContext(Ctx)!;

/** Who is looking: this computer, a tailnet user, or a remote browser with the token. */
export const useSession = () => useQuery({ queryKey: ["session"], queryFn: api.session, staleTime: Infinity });

export const useAccounts = () => useQuery({ queryKey: ["accounts"], queryFn: api.accounts, staleTime: Infinity });
/** Accounts in the user's order, and how to change it (drag and drop in the sidebar or Settings):
 *  `move` reorders on screen at once, `save` stores the order when the item is put down. */
export function useAccountOrder() {
  const qc = useQueryClient();
  const accounts = useAccounts().data ?? [];
  const ids = accounts.map((a) => a.id);
  const move = (next: string[]) =>
    qc.setQueryData<Account[]>(["accounts"], (list) =>
      list ? next.map((id) => list.find((a) => a.id === id)!).filter(Boolean) : list,
    );
  const save = () => {
    const order = (qc.getQueryData<Account[]>(["accounts"]) ?? []).map((a) => a.id);
    api.reorderAccounts(order).catch((e: Error) => {
      toast.error("Couldn't save the order.", { description: e.message });
      qc.invalidateQueries({ queryKey: ["accounts"] });
    });
  };
  return { ids, move, save };
}

/** How each account is shown: its nickname (else its address) and its accent (chosen, else by position). */
export function useAccountLooks() {
  const accounts = useAccounts().data ?? [];
  const ids = accounts.map((a) => a.id);
  return (id: string) => {
    const a = accounts.find((x) => x.id === id);
    return { label: a?.label || a?.email || id, tone: (a?.tone as Tone | undefined) ?? toneFor(ids, id) };
  };
}

export const useFolders = () => useQuery({ queryKey: ["folders"], queryFn: api.folders });
export const useDrafts = () => useQuery({ queryKey: ["drafts"], queryFn: api.drafts });

type Pages = InfiniteData<MessageSummary[]>;

/** Views listing conversations; search results are single messages. */
export const listsThreads = (view: View, query: string) => view.kind === "mail" && !query;

/** The follow-up lists, where "Handled" makes sense. */
export const isFollowup = (view: View) => view.id === "needs" || view.id === "waiting";

/** Check for new mail and say how it went: a server that refuses doesn't fail the request, it is
 *  in the reports. */
export function useSyncNow() {
  const { refresh } = useMailActions();
  const looks = useAccountLooks();
  return async (account?: string) => {
    const id = toast.loading("Checking for new mail…");
    try {
      const reports = await (account ? api.syncAccount(account) : api.sync());
      const failed = reports.filter((r) => r.errors?.length);
      if (failed.length)
        toast.update(id, {
          type: failed.length === reports.length ? "error" : "warning",
          title: `Couldn't fully check ${failed.map((r) => looks(r.account).label).join(", ")}.`,
          description: failed.flatMap((r) => r.errors!.slice(0, 2)).join("\n"),
          timeout: 8000,
        });
      else toast.update(id, { type: "success", title: account ? `${looks(account).label} is up to date.` : "Up to date." });
    } catch (e) {
      toast.update(id, { type: "error", title: "Sync failed.", description: (e as Error).message });
    }
    await refresh();
  };
}

/** Mail actions with optimistic updates; moves wait a few seconds so they can be undone. */
export function useMailActions() {
  const qc = useQueryClient();

  const patch = (ids: number[], fn: (m: MessageSummary) => MessageSummary) => {
    qc.setQueriesData<Pages>({ queryKey: ["messages"] }, (data) =>
      data?.pages
        ? {
            ...data,
            pages: data.pages.map((p) => p.map((m) => (ids.includes(m.id) ? fn(m) : m))),
          }
        : data,
    );
    for (const id of ids) {
      qc.setQueryData<MessageSummary>(["message", id], (m) => (m ? fn(m) : m));
    }
  };

  const refresh = () =>
    Promise.all(["folders", "messages", "followups"].map((k) => qc.invalidateQueries({ queryKey: [k] })));

  const flag = (ids: number[], f: Flag, on: boolean) => {
    if (!ids.length) return;
    patch(ids, (m) => ({ ...m, flags: on ? [...new Set([...m.flags, f])] : m.flags.filter((x) => x !== f) }));
    api
      .flag(ids, f, on)
      .then(() => qc.invalidateQueries({ queryKey: ["folders"] }))
      .catch((e: Error) => {
        toast.error("That change didn't reach the server.", { description: e.message });
        refresh();
      });
  };

  /** Move a message, or with `whole` its conversation: a conversation row stands for all of its
   *  messages in that folder, and would come back if only the newest moved. */
  const move = (m: MessageSummary, folder: string, done: string, whole: boolean) =>
    moveLater(
      [m.id],
      folder,
      done,
      refresh,
      whole && m.thread_size !== 1
        ? api.thread(m.id).then((list) => list.filter((x) => x.account === m.account && x.folder === m.folder).map((x) => x.id))
        : undefined,
    );

  /** Take a conversation off the follow-up lists. */
  const handled = (id: number) =>
    void api.followupDone([id]).then(
      () => {
        qc.invalidateQueries({ queryKey: ["messages"] });
        qc.invalidateQueries({ queryKey: ["followups"] });
      },
      (e: Error) => toast.error("Couldn't change that.", { description: e.message }),
    );

  return { flag, move, handled, refresh };
}

export const has = (m: { flags: Flag[] }, f: Flag) => m.flags.includes(f);
