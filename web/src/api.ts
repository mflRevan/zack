// Typed client for zack's local API. Shapes mirror zack-core's model.

export type Flag = "seen" | "answered" | "flagged" | "deleted" | "draft";
export type Role = "inbox" | "sent" | "drafts" | "trash" | "junk" | "archive" | "all" | "flagged" | "other";

export interface Address {
  name?: string;
  email: string;
}

export interface MessageSummary {
  id: number;
  account: string;
  folder: string;
  subject: string;
  from?: Address;
  to?: Address[];
  date?: string;
  flags: Flag[];
  has_attachments: boolean;
  size: number;
  preview?: string;
  /** Messages in the conversation (threaded listings, details). */
  thread_size?: number;
  /** Local tags on the conversation. */
  tags?: string[];
  /** The conversation has a note. */
  note?: boolean;
  snoozed_until?: string;
  /** personal (written by a person), list (newsletters) or automated (notifications, receipts). */
  kind?: "personal" | "list" | "automated";
  /** You have written to the sender before. */
  known?: boolean;
  /** The latest agent or rule action on the conversation. */
  touched?: { by: "agent" | "rule"; at: string; changeset?: number };
}

export interface ThreadState {
  note?: string;
  note_by?: "human" | "agent";
  note_at?: string;
  snoozed_until?: string;
  remind_at?: string;
  tags?: string[];
}

export interface TagCount {
  tag: string;
  conversations: number;
}

export interface Activity {
  id: number;
  at: string;
  actor: string;
  action: string;
  account?: string;
  summary: string;
  can_undo: boolean;
  undone_at?: string;
  changeset?: number;
  /** What it touched: conversations, plus per-action specifics. */
  detail?: ActivityItem[];
}

/** One thing an activity entry touched. */
export interface ActivityItem {
  account?: string;
  thread?: string;
  subject?: string;
  from?: string;
  /** A current message of the conversation, to open it. */
  id?: number;
  added?: string[];
  removed?: string[];
  note?: string | null;
  previous?: string | null;
  until?: string | null;
  draft?: number;
  to?: string[];
  view?: string;
  name?: string;
  query?: string | null;
  about?: string | null;
  sender?: string;
  reason?: string | null;
}

/** Agent (or rule) work grouped into a unit the user reviews and undoes together. */
export interface Changeset {
  id: number;
  at: string;
  actor: "agent" | "rule" | string;
  title: string;
  name?: string;
  entries: number;
  undoable: number;
  undone: number;
  accounts: string[];
  actions: [string, number][];
  updated: string;
}

/** A custom inbox: mail matching its query, or tagged with its id. */
export interface ViewDef {
  id: string;
  name: string;
  about?: string;
  query?: string;
  accounts?: string[];
  tone?: string;
  on_new?: { tag?: boolean; skip_inbox?: boolean; mark_read?: boolean };
}

export interface ViewInfo extends ViewDef {
  conversations: number;
  unread: number;
}

export interface Sender {
  account: string;
  address: string;
  name?: string;
  messages: number;
  unread: number;
  last?: string;
  bulk: boolean;
  can_unsubscribe: boolean;
  one_click: boolean;
  proposed?: string;
  proposal_reason?: string;
  unsubscribed?: string;
}

export interface Unsubscribed {
  method: "one-click" | "email" | "link";
  done: boolean;
  url?: string;
}

export interface Attachment {
  index: number;
  name?: string;
  mime: string;
  size: number;
}

export interface MessageDetail extends MessageSummary {
  cc?: Address[];
  reply_to?: Address[];
  message_id?: string;
  in_reply_to?: string;
  references?: string[];
  text: string;
  has_html: boolean;
  attachments?: Attachment[];
}

export interface Folder {
  account: string;
  path: string;
  role: Role;
  total: number;
  unread: number;
  synced_at?: number;
}

export interface AgentPolicy {
  read: boolean;
  modify: boolean;
  send: boolean;
}

export interface Account {
  id: string;
  email: string;
  name?: string;
  /** The user's nickname for the account (local only). */
  label?: string;
  /** Accent: blue, violet, aqua, orange, magenta or lime. */
  tone?: string;
  agent: AgentPolicy;
  imap?: string;
  smtp?: string;
  /** "password" or "oauth:<provider>" (browser sign-in). */
  auth?: string;
  /** Markdown signature for new messages. */
  signature?: string;
  /** Folders (paths or roles) left out of sync. */
  exclude?: string[];
}

export interface RemoteFolder {
  path: string;
  role: string;
  synced: boolean;
}

export interface OAuthApp {
  provider: "google" | "microsoft";
  name: string;
  configured: boolean;
  client_id?: string;
  needs_secret: boolean;
  steps: string[];
  console_url: string;
}

export type OAuthFlow =
  | { status: "pending" }
  | { status: "done"; account: string }
  | { status: "error"; kind: string; message: string };

export interface Provider {
  id: string;
  name: string;
  domains: string[];
  support: "supported" | "planned";
  auth: "password" | "app_password" | "oauth";
  setup_url?: string;
  steps: string[];
  notes?: string;
  /** Browser sign-in provider (google, microsoft) when the servers accept it. */
  oauth?: string;
}

export interface NewAccount {
  email: string;
  name?: string;
  id?: string;
  provider?: string;
  imap?: string;
  smtp?: string;
  username?: string;
  password: string;
}

export interface Session {
  channel: "local" | "tailscale" | "remote";
  /** The tailnet login, over Tailscale. */
  user?: string | null;
}

export interface HostingStatus {
  port: number;
  running: boolean;
  local_url: string;
  tailscale: {
    enabled: boolean;
    installed: boolean;
    running: boolean;
    device?: string | null;
    owner?: string | null;
    https_port: number;
    url?: string | null;
    serving: boolean;
    users: string[];
  };
  lan: { enabled: boolean; urls: string[] };
  proxy: { url?: string | null; upstream: string };
  listeners: { channel: string; addr: string }[];
  problems: string[];
}

export interface HostingChange {
  tailscale?: boolean;
  tailscale_https_port?: number;
  tailscale_users?: string[];
  lan?: boolean;
  /** "" removes it. */
  proxy_url?: string;
}

export interface ServiceStatus {
  installed: boolean;
  kind: string;
  command?: string | null;
}

export interface CacheStats {
  bodies: number;
  bytes: number;
  messages: number;
  budget: number;
}

/** What one account's sync did. It can fail for a folder or the whole account without the call failing. */
export interface SyncReport {
  account: string;
  fetched: number;
  removed: number;
  errors?: string[];
}

export interface Upload {
  id: string;
  name: string;
  mime: string;
  size: number;
}

export interface Compose {
  account: string;
  to: string[];
  cc: string[];
  bcc: string[];
  subject: string;
  body: string;
  reply_to_id?: number;
  /** Include this message's attachments (forwarding). */
  forward_id?: number;
  /** HTML version of the body (rendered from its markdown). */
  html?: string;
  attachments?: Upload[];
}

export interface Draft extends Compose {
  id: number;
  status: "pending" | "sent" | "failed";
  origin: "human" | "agent";
  created_at: string;
  error?: string;
}

export type ZackEvent =
  | { type: "sync_started"; account: string }
  | { type: "sync_finished"; account: string; fetched: number; removed: number }
  | { type: "messages_changed" }
  | { type: "drafts_changed" }
  | { type: "activity" };

export interface ListParams {
  account?: string;
  folder?: string;
  unread?: boolean;
  flagged?: boolean;
  q?: string;
  /** With q: also search the server (mail that was never downloaded). */
  remote?: boolean;
  /** One row per conversation. */
  threads?: boolean;
  tag?: string;
  /** Only snoozed conversations. */
  snoozed?: boolean;
  /** A follow-up list instead of a folder. */
  followups?: "needs_reply" | "waiting";
  /** A custom inbox's mail. */
  /** Only these accounts (comma-separated). */
  accounts?: string;
  view?: string;
  limit?: number;
  offset?: number;
}

export class ApiError extends Error {
  constructor(
    readonly kind: string,
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

/** The access token, for remote browsers (`#token=…` in a link, or typed on the sign-in screen).
 *  This computer needs none: any value passes there. */
const token = (() => {
  const m = location.hash.match(/token=([\w-]+)/);
  if (m?.[1]) {
    localStorage.setItem("zack-token", m[1]);
    history.replaceState(null, "", location.pathname + location.search);
  }
  return localStorage.getItem("zack-token") ?? "1";
})();

const headers = { "x-zack": token, "content-type": "application/json" };

/** Remember a token typed on the sign-in screen. */
export function setToken(t: string) {
  localStorage.setItem("zack-token", t);
  headers["x-zack"] = t;
}

/** Fired when the server wants a (different) token: the app shows the sign-in screen. */
export const AUTH_EVENT = "zack:auth";

async function req<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`/api${path}`, { ...init, headers: { ...headers, ...init?.headers } });
  if (!res.ok) {
    const body = await res.json().catch(() => null);
    // 401 is only ever zack's own token; a mail server refusing a login answers 424 (kind "auth").
    if (res.status === 401) window.dispatchEvent(new CustomEvent(AUTH_EVENT, { detail: body?.error?.message }));
    throw new ApiError(body?.error?.kind ?? "other", body?.error?.message ?? res.statusText, res.status);
  }
  return res.status === 204 ? (undefined as T) : res.json();
}

const post = <T>(path: string, body: unknown) => req<T>(path, { method: "POST", body: JSON.stringify(body) });

function qs(p: object) {
  const s = new URLSearchParams();
  for (const [k, v] of Object.entries(p)) if (v !== undefined && v !== false && v !== "") s.set(k, String(v));
  const str = s.toString();
  return str ? `?${str}` : "";
}

/** The desktop app's `zack` command for terminals and agents. */
export interface CommandInfo {
  supported: boolean;
  installed: boolean;
  path?: string | null;
  /** Another zack that terminals find first. */
  other?: string | null;
  hint?: string | null;
}

/** The desktop app's version and updates (`supported` is false when zack came another way). */
export interface UpdateInfo {
  supported: boolean;
  version: string;
  channel: "stable" | "dev";
  auto: boolean;
  status:
    | { state: "idle" | "checking" | "current" }
    | { state: "available"; version: string; notes?: string }
    | { state: "downloading"; version: string; received: number; total?: number | null }
    | { state: "installing"; version: string }
    | { state: "error"; message: string };
}

export const api = {
  accounts: () => req<{ accounts: Account[] }>("/accounts").then((r) => r.accounts),
  folders: () => req<{ folders: Folder[] }>("/folders").then((r) => r.folders),
  messages: (p: ListParams) =>
    p.followups
      ? // One list, no paging.
        p.offset
        ? Promise.resolve([] as MessageSummary[])
        : req<{ messages: MessageSummary[] }>(`/followups${qs({ kind: p.followups, account: p.account })}`).then((r) => r.messages)
      : req<{ messages: MessageSummary[] }>(`/messages${qs(p)}`).then((r) => r.messages),
  threadState: (id: number) => req<ThreadState>(`/messages/${id}/state`),
  tag: (ids: number[], add: string[], remove: string[] = []) => post("/messages/tags", { ids, add, remove }),
  setNote: (id: number, note: string | null) =>
    req<ThreadState>(`/messages/${id}/note`, { method: "PUT", body: JSON.stringify({ note }) }),
  snooze: (ids: number[], until: string | null) => post("/messages/snooze", { ids, until }),
  remind: (id: number, until: string | null) => req(`/messages/${id}/remind`, { method: "PUT", body: JSON.stringify({ until }) }),
  followupDone: (ids: number[], done = true) => post("/messages/done", { ids, done }),
  tags: () => req<{ tags: TagCount[] }>("/tags").then((r) => r.tags),
  activity: () => req<{ activity: Activity[] }>("/activity").then((r) => r.activity),
  undo: (id: number) => post(`/activity/${id}/undo`, {}),
  changesets: (before?: number, limit = 40) =>
    req<{ changesets: Changeset[] }>(`/changesets${qs({ before, limit })}`).then((r) => r.changesets),
  changeset: (id: number) => req<{ entries: Activity[] }>(`/changesets/${id}`).then((r) => r.entries),
  undoChangeset: (id: number) => post<{ undone: number; errors: string[] }>(`/changesets/${id}/undo`, {}),
  threadActivity: (id: number) => req<{ activity: Activity[] }>(`/messages/${id}/activity`).then((r) => r.activity),
  views: () => req<{ views: ViewInfo[] }>("/views").then((r) => r.views),
  saveView: (id: string, v: ViewDef) =>
    req<{ view: ViewDef }>(`/views/${encodeURIComponent(id)}`, { method: "PUT", body: JSON.stringify(v) }).then((r) => r.view),
  removeView: (id: string) => req(`/views/${encodeURIComponent(id)}`, { method: "DELETE" }),
  applyView: (id: string, dry_run: boolean) =>
    post<{ count: number }>(`/views/${encodeURIComponent(id)}/apply${qs({ dry_run })}`, {}).then((r) => r.count),
  instructions: () => req<{ instructions: string }>("/instructions").then((r) => r.instructions),
  setInstructions: (instructions: string) =>
    req<{ instructions: string }>("/instructions", { method: "PUT", body: JSON.stringify({ instructions }) }),
  senders: (days = 90) => req<{ senders: Sender[] }>(`/senders${qs({ days })}`).then((r) => r.senders),
  unsubscribe: (account: string, address: string) => post<Unsubscribed>("/senders/unsubscribe", { account, address }),
  dismissProposal: (account: string, address: string) =>
    req("/senders/proposal", { method: "DELETE", body: JSON.stringify({ account, address }) }),
  message: (id: number) => req<MessageDetail>(`/messages/${id}`),
  thread: (id: number) => req<{ messages: MessageSummary[] }>(`/messages/${id}/thread`).then((r) => r.messages),
  cache: () => req<CacheStats>("/cache"),
  clearCache: () => req<CacheStats & { cleared: number }>("/cache", { method: "DELETE" }),
  remoteFolders: (id: string) =>
    req<{ folders: RemoteFolder[] }>(`/accounts/${encodeURIComponent(id)}/remote-folders`).then((r) => r.folders),
  setExclude: (id: string, exclude: string[]) =>
    req<{ exclude: string[] }>(`/accounts/${encodeURIComponent(id)}/exclude`, {
      method: "PUT",
      body: JSON.stringify({ exclude }),
    }),
  setCache: (max_body_mb: number) => req<CacheStats>("/cache", { method: "PUT", body: JSON.stringify({ max_body_mb }) }),
  status: () => req<{ version: string; accounts: number }>("/status"),
  command: () => req<CommandInfo>("/command"),
  installCommand: () => post<CommandInfo>("/command", {}),
  removeCommand: () => req<CommandInfo>("/command", { method: "DELETE" }),
  update: () => req<UpdateInfo>("/update"),
  setUpdate: (u: { channel: UpdateInfo["channel"]; auto: boolean }) =>
    req<UpdateInfo>("/update", { method: "PUT", body: JSON.stringify(u) }),
  checkUpdate: () => post<UpdateInfo>("/update/check", {}),
  installUpdate: () => post<UpdateInfo>("/update/install", {}),
  session: () => req<Session>("/session"),
  hosting: () => req<HostingStatus>("/hosting"),
  setHosting: (c: HostingChange) => req<HostingStatus>("/hosting", { method: "PUT", body: JSON.stringify(c) }),
  hostingToken: () => req<{ token: string }>("/hosting/token").then((r) => r.token),
  rotateToken: () => post<{ token: string }>("/hosting/token", {}).then((r) => r.token),
  service: () => req<ServiceStatus>("/service"),
  setService: (on: boolean) => req<ServiceStatus>("/service", { method: on ? "POST" : "DELETE" }),
  providers: (email?: string) =>
    req<{ detected: Provider | null; providers: Provider[] }>(`/providers${qs({ email })}`),
  addAccount: (a: NewAccount) => post<Account>("/accounts", a),
  reorderAccounts: (ids: string[]) =>
    req<{ order: string[] }>("/accounts/order", { method: "PUT", body: JSON.stringify({ ids }) }),
  removeAccount: (id: string) => req(`/accounts/${encodeURIComponent(id)}`, { method: "DELETE" }),
  setPassword: (id: string, password: string) => post(`/accounts/${encodeURIComponent(id)}/password`, { password }),
  setPolicy: (id: string, p: AgentPolicy) =>
    req<{ agent: AgentPolicy }>(`/accounts/${encodeURIComponent(id)}/policy`, { method: "PUT", body: JSON.stringify(p) }),
  setAppearance: (id: string, label: string | null, tone: string | null) =>
    req<{ label?: string; tone?: string }>(`/accounts/${encodeURIComponent(id)}/appearance`, {
      method: "PUT",
      body: JSON.stringify({ label, tone }),
    }),
  oauthApps: () => req<{ providers: OAuthApp[] }>("/oauth/clients").then((r) => r.providers),
  setOauthApp: (provider: string, client_id: string, client_secret?: string) =>
    req(`/oauth/clients/${provider}`, { method: "PUT", body: JSON.stringify({ client_id, client_secret }) }),
  removeOauthApp: (provider: string) => req(`/oauth/clients/${provider}`, { method: "DELETE" }),
  oauthStart: (body: { account?: Omit<NewAccount, "password">; relogin?: string }) =>
    post<{ flow: string; url: string }>("/oauth/start", body),
  oauthFlow: (flow: string) => req<OAuthFlow>(`/oauth/flows/${flow}`),
  syncAccount: (id: string) => post<{ reports: SyncReport[] }>(`/accounts/${encodeURIComponent(id)}/sync`, {}).then((r) => r.reports),
  async html(id: number, images: boolean): Promise<{ html: string; remote: boolean } | null> {
    const res = await fetch(`/api/messages/${id}/html${qs({ images })}`, { headers });
    if (res.status === 204) return null;
    if (!res.ok) {
      const body = await res.json().catch(() => null);
      throw new ApiError(body?.error?.kind ?? "other", body?.error?.message ?? res.statusText, res.status);
    }
    return { html: await res.text(), remote: res.headers.get("x-remote-content") === "1" };
  },
  async download(id: number, a: Attachment) {
    const res = await fetch(`/api/messages/${id}/attachments/${a.index}`, { headers });
    if (!res.ok) throw new ApiError("other", res.statusText, res.status);
    const url = URL.createObjectURL(await res.blob());
    const link = Object.assign(document.createElement("a"), { href: url, download: a.name ?? "attachment" });
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
  },
  flag: (ids: number[], flag: Flag, on: boolean) => post("/messages/flag", { ids, flag, on }),
  /** `keepalive`: the request outlives the page (closing the tab). */
  move: (ids: number[], folder: string, keepalive = false) =>
    req("/messages/move", { method: "POST", body: JSON.stringify({ ids, folder }), keepalive }),
  sync: (account?: string) => post<{ reports: SyncReport[] }>("/sync", { account }).then((r) => r.reports),
  drafts: () => req<{ drafts: Draft[] }>("/drafts").then((r) => r.drafts),
  createDraft: (c: Compose) => post<Draft>("/drafts", c),
  sendDraft: (id: number) => post<Draft>(`/drafts/${id}/send`, {}),
  updateDraft: (id: number, c: Compose) => req<Draft>(`/drafts/${id}`, { method: "PUT", body: JSON.stringify(c) }),
  upload: async (f: File): Promise<Upload> => {
    const res = await fetch(`/api/uploads${qs({ name: f.name, mime: f.type })}`, {
      method: "POST",
      headers: { "x-zack": headers["x-zack"], "content-type": "application/octet-stream" },
      body: f,
    });
    if (!res.ok) {
      const body = await res.json().catch(() => null);
      throw new ApiError(body?.error?.kind ?? "other", body?.error?.message ?? res.statusText, res.status);
    }
    return res.json();
  },
  setSignature: (id: string, signature: string | null) =>
    req<{ signature?: string }>(`/accounts/${encodeURIComponent(id)}/signature`, { method: "PUT", body: JSON.stringify({ signature }) }),
  deleteDraft: (id: number) => req(`/drafts/${id}`, { method: "DELETE" }),
  send: (c: Compose) => post<Draft>("/send", c),
};

/** Live events over SSE (via fetch, so the auth header goes along). Reconnects with backoff. */
export function subscribe(onEvent: (e: ZackEvent) => void, onStatus?: (live: boolean) => void): () => void {
  const ctl = new AbortController();
  let delay = 1000;
  (async () => {
    while (!ctl.signal.aborted) {
      try {
        const res = await fetch("/api/events", { headers, signal: ctl.signal });
        if (!res.ok || !res.body) throw new Error(res.statusText);
        onStatus?.(true);
        delay = 1000;
        const reader = res.body.pipeThrough(new TextDecoderStream()).getReader();
        let buf = "";
        for (;;) {
          const { value, done } = await reader.read();
          if (done) break;
          buf += value;
          let i: number;
          while ((i = buf.indexOf("\n\n")) >= 0) {
            const chunk = buf.slice(0, i);
            buf = buf.slice(i + 2);
            const data = chunk
              .split("\n")
              .filter((l) => l.startsWith("data:"))
              .map((l) => l.slice(5).trim())
              .join("");
            if (data) onEvent(JSON.parse(data));
          }
        }
      } catch {
        if (ctl.signal.aborted) return;
      }
      onStatus?.(false);
      await new Promise((r) => setTimeout(r, delay));
      delay = Math.min(delay * 2, 30_000);
    }
  })();
  return () => ctl.abort();
}
