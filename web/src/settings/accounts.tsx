import { useQuery, useQueryClient } from "@tanstack/react-query";
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Avatar,
  Button,
  Field,
  FieldDescription,
  FieldLabel,
  Input,
  Menu,
  MenuContent,
  MenuItem,
  MenuTrigger,
  NativeSelect,
  NativeSelectOption,
  Tag,
  toast,
  Sortable,
  SortableHandle,
  SortableItem,
  SortableList,
} from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import { useState } from "react";
import { type Account, type Folder, type Provider, ApiError, api } from "../api";
import { tones } from "../format";
import { ArrowUpRightIcon, KeyIcon, MoreHorizontalIcon, PlusIcon, RefreshCwIcon, Trash2Icon } from "../icons";
import { useAccountLooks, useAccountOrder, useAccounts, useFolders } from "../state";
import { useSettingsNav } from "./nav";
import { browserSignin } from "./oauth";
import { SectionHeader } from "./parts";

/** Connected accounts, and connecting new ones without a terminal. */
export function Accounts() {
  const accounts = useAccounts().data ?? [];
  const folders = useFolders().data ?? [];
  const [adding, setAdding] = useState(accounts.length === 0);
  const looks = useAccountLooks();
  const order = useAccountOrder();

  if (adding) return <AddAccount onDone={() => setAdding(false)} canCancel={accounts.length > 0} />;

  return (
    <div className="flex flex-col gap-6">
      <SectionHeader
        title="Accounts"
        description="Passwords live in your system's keychain, never in zack's files. Mail stays on the server; zack keeps a local index and a cache."
        action={
          <Button className="lit" onClick={() => setAdding(true)}>
            <PlusIcon />
            Add account
          </Button>
        }
      />
      <Sortable value={order.ids} onValueChange={order.move} onMoveEnd={order.save}>
        <SortableList label="Accounts" className="m-0 flex list-none flex-col p-0">
          {accounts.map((a) => (
            <SortableItem
              key={a.id}
              value={a.id}
              label={looks(a.id).label}
              className="border-b border-border/60 first:border-t data-sortable-overlay:rounded-[10px] data-sortable-overlay:bg-popover data-sortable-overlay:shadow-overlay"
            >
              <AccountRow a={a} tone={looks(a.id).tone} folders={folders.filter((f) => f.account === a.id)} />
            </SortableItem>
          ))}
        </SortableList>
      </Sortable>
      {accounts.length > 1 && (
        <p className="m-0 -mt-3 text-xs text-muted-foreground">
          Drag the handle (or an account in the sidebar) to change the order; it's used everywhere.
        </p>
      )}
    </div>
  );
}

function AccountRow({ a, tone, folders }: { a: Account; tone: string; folders: Folder[] }) {
  const qc = useQueryClient();
  const [relogin, setRelogin] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const total = folders.reduce((n, f) => n + f.total, 0);
  const unread = folders.filter((f) => f.role === "inbox").reduce((n, f) => n + f.unread, 0);
  const last = Math.max(0, ...folders.map((f) => f.synced_at ?? 0));

  const sync = async () => {
    setSyncing(true);
    try {
      await api.syncAccount(a.id);
      toast.success(`${a.email} is up to date.`);
    } catch (e) {
      toast.error("Sync failed.", { description: (e as Error).message });
    } finally {
      setSyncing(false);
      qc.invalidateQueries({ queryKey: ["folders"] });
    }
  };

  const signInAgain = async () => {
    try {
      await browserSignin({ relogin: a.id });
      toast.success(`${a.email} is signed in again.`);
    } catch (e) {
      toast.error("Sign-in didn't complete.", { description: (e as Error).message });
    }
  };

  const remove = async () => {
    try {
      await api.removeAccount(a.id);
      toast(`${a.email} was removed from zack.`);
      qc.invalidateQueries();
    } catch (e) {
      toast.error("Couldn't remove it.", { description: (e as Error).message });
    }
  };

  return (
    <div className="flex flex-col gap-3 py-4">
      <div className="flex items-center gap-3">
        <SortableHandle className="-ms-2" aria-label={`Move ${a.label || a.email}`} />
        <span className="relative">
          <Avatar name={a.label || a.name || a.email} />
          <span className="absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 ring-background" style={{ background: `var(--tone-${tone})` }} aria-hidden />
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-baseline gap-x-2">
            <span className="text-sm font-medium">{a.label || a.email}</span>
            {a.label && <span className="truncate text-xs text-muted-foreground">{a.email}</span>}
          </div>
          <div className="truncate font-mono text-[11px] text-muted-foreground">
            {a.id} · {a.imap}{a.auth?.startsWith("oauth") ? " · browser sign-in" : ""} · {total.toLocaleString()} indexed · {unread.toLocaleString()} unread
            {last ? ` · synced ${new Date(last * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}` : " · not synced yet"}
          </div>
        </div>
        <Button variant="ghost" size="sm" className="lit-ghost" loading={syncing} onClick={sync}>
          <RefreshCwIcon />
          Sync
        </Button>
        <Menu>
          <MenuTrigger render={<Button variant="ghost" size="icon-sm" aria-label={`More for ${a.email}`} />}>
            <MoreHorizontalIcon />
          </MenuTrigger>
          <MenuContent align="end">
            {a.auth?.startsWith("oauth") ? (
              <MenuItem onClick={() => void signInAgain()}>
                <KeyIcon />
                Sign in again
              </MenuItem>
            ) : (
              <MenuItem onClick={() => setRelogin(true)}>
                <KeyIcon />
                Change password
              </MenuItem>
            )}
            <MenuItem variant="destructive" onClick={() => setConfirm(true)}>
              <Trash2Icon />
              Remove account
            </MenuItem>
          </MenuContent>
        </Menu>
      </div>
      <Appearance a={a} tone={tone} />
      <Signature a={a} />
      {relogin && <Relogin a={a} onDone={() => setRelogin(false)} />}
      <AlertDialog open={confirm} onOpenChange={setConfirm}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Remove {a.email}?</AlertDialogTitle>
            <AlertDialogDescription>
              zack deletes this account's local index, cache and stored password. Your mail on the server is not touched,
              and you can add the account again later.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
            <AlertDialogClose render={<Button variant="destructive" />} onClick={remove}>
              Remove account
            </AlertDialogClose>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

/** Nickname and accent: how this account shows up across zack (stored locally, in zack's config). */
function Appearance({ a, tone }: { a: Account; tone: string }) {
  const qc = useQueryClient();
  const [label, setLabel] = useState(a.label ?? "");
  const save = async (next: { label?: string; tone?: string }) => {
    const l = next.label ?? label;
    const t = next.tone ?? a.tone ?? null;
    qc.setQueryData<Account[]>(["accounts"], (list) =>
      list?.map((x) => (x.id === a.id ? { ...x, label: l || undefined, tone: t ?? undefined } : x)),
    );
    try {
      await api.setAppearance(a.id, l || null, t);
    } catch (e) {
      toast.error("Couldn't save that.", { description: (e as Error).message });
      qc.invalidateQueries({ queryKey: ["accounts"] });
    }
  };
  return (
    <div className="flex flex-wrap items-center gap-x-6 gap-y-2 ps-12">
      <label className="flex items-center gap-2 text-xs text-muted-foreground">
        Shown as
        <Input
          size="sm"
          className="w-44"
          value={label}
          placeholder={a.email}
          onValueChange={setLabel}
          onBlur={() => label !== (a.label ?? "") && save({ label })}
          onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          aria-label={`Nickname for ${a.email}`}
        />
      </label>
      <div className="flex items-center gap-2 text-xs text-muted-foreground" role="radiogroup" aria-label={`Accent for ${a.email}`}>
        Accent
        {tones.map((t) => (
          <button
            key={t}
            type="button"
            role="radio"
            aria-checked={t === tone}
            aria-label={t}
            onClick={() => save({ tone: t })}
            className={`size-4 rounded-full transition-transform duration-150 hover:scale-110 ${
              t === tone ? "ring-2 ring-foreground/70 ring-offset-2 ring-offset-background" : ""
            }`}
            style={{ background: `var(--tone-${t})` }}
          />
        ))}
      </div>
    </div>
  );
}

/** The signature added to new messages from this account (markdown). */
function Signature({ a }: { a: Account }) {
  const qc = useQueryClient();
  const [open, setOpen] = useState(false);
  const [value, setValue] = useState(a.signature ?? "");
  const save = async () => {
    try {
      await api.setSignature(a.id, value.trim() ? value : null);
      qc.invalidateQueries({ queryKey: ["accounts"] });
      toast.success("Signature saved.");
      setOpen(false);
    } catch (e) {
      toast.error("Couldn't save the signature.", { description: (e as Error).message });
    }
  };
  if (!open)
    return (
      <div className="flex items-center gap-2 ps-12 text-xs text-muted-foreground">
        Signature
        <span className="min-w-0 flex-1 truncate text-foreground-soft">{a.signature ? a.signature.split("\n")[0] : "none"}</span>
        <Button variant="ghost" size="sm" onClick={() => setOpen(true)}>
          {a.signature ? "Edit" : "Add"}
        </Button>
      </div>
    );
  return (
    <div className="flex flex-col gap-2 ps-12">
      <MarkdownEditor value={value} onValueChange={setValue} minRows={3} maxRows={8} toolbar="none" placeholder="Name, role, links — markdown works" aria-label={`Signature for ${a.email}`} />
      <div className="flex gap-2">
        <Button variant="ghost" size="sm" onClick={() => setOpen(false)}>
          Cancel
        </Button>
        <Button variant="secondary" size="sm" onClick={() => void save()}>
          Save signature
        </Button>
      </div>
    </div>
  );
}

function Relogin({ a, onDone }: { a: Account; onDone: () => void }) {
  const [pw, setPw] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      await api.setPassword(a.id, pw);
      setPw("");
      toast.success("Password updated and verified.");
      onDone();
    } catch (err) {
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };
  return (
    <form onSubmit={save} className="flex flex-wrap items-end gap-3 ps-12">
      <Field className="min-w-60 flex-1">
        <FieldLabel>New password for {a.email}</FieldLabel>
        <Input type="password" autoComplete="new-password" value={pw} onValueChange={setPw} autoFocus />
        {error && <FieldDescription className="text-destructive">{error}</FieldDescription>}
      </Field>
      <Button variant="ghost" type="button" onClick={onDone}>
        Cancel
      </Button>
      <Button type="submit" variant="secondary" loading={busy} disabled={!pw}>
        Verify and save
      </Button>
    </form>
  );
}

/** Turn API errors into what the person should do next. */
function explain(e: unknown): string {
  if (e instanceof ApiError) {
    if (e.kind === "auth") return `The server rejected the login: ${e.message}. Check the password (an app password, if your provider needs one).`;
    if (e.kind === "network") return `Couldn't reach the server: ${e.message}. Check the server name and your connection.`;
    return e.message;
  }
  return (e as Error).message;
}

const authLabel: Record<Provider["auth"], string> = {
  password: "Password",
  app_password: "App password",
  oauth: "Browser sign-in",
};

/** The guided flow: address → what this provider needs → password → verify → first sync. */
function AddAccount({ onDone, canCancel }: { onDone: () => void; canCancel: boolean }) {
  const qc = useQueryClient();
  const [email, setEmail] = useState("");
  const [name, setName] = useState("");
  const [step, setStep] = useState<"address" | "connect">("address");
  const [providerId, setProviderId] = useState<string>("");
  const [imap, setImap] = useState("");
  const [smtp, setSmtp] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const lookup = useQuery({ queryKey: ["providers", email], queryFn: () => api.providers(email), enabled: step === "connect" });
  const apps = useQuery({ queryKey: ["oauth-apps"], queryFn: api.oauthApps, enabled: step === "connect" }).data ?? [];
  const nav = useSettingsNav();
  const [method, setMethod] = useState<"browser" | "password" | null>(null);
  const all = lookup.data?.providers ?? [];
  const chosen: Provider | undefined = all.find((p) => p.id === providerId) ?? (providerId === "" ? (lookup.data?.detected ?? undefined) : undefined);
  const custom = providerId === "other" || (!chosen && step === "connect" && lookup.isSuccess && providerId === "");
  const app = chosen?.oauth ? apps.find((x) => x.provider === chosen.oauth) : undefined;
  // Browser sign-in when the provider supports it and its sign-in app is set up (or it's the only way).
  const browserOnly = chosen?.auth === "oauth";
  const how: "browser" | "password" = custom || !chosen?.oauth ? "password" : (method ?? (app?.configured || browserOnly ? "browser" : "password"));

  const signin = async () => {
    setBusy(true);
    setError(null);
    try {
      await browserSignin({ account: { email, name: name || undefined, provider: chosen?.id } });
      toast.success(`${email} is connected.`, { description: "Your mail is syncing; it shows up as it arrives." });
      qc.invalidateQueries();
      onDone();
    } catch (err) {
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  const connect = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    try {
      const added = await api.addAccount({
        email,
        name: name || undefined,
        provider: custom ? undefined : chosen?.id,
        imap: custom ? imap : undefined,
        smtp: custom ? smtp : undefined,
        username: username || undefined,
        password,
      });
      setPassword("");
      toast.success(`${added.email} is connected.`, { description: "Your mail is syncing; it shows up as it arrives." });
      qc.invalidateQueries();
      onDone();
    } catch (err) {
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex max-w-[640px] flex-col gap-6">
      <SectionHeader title="Add an account" description="zack connects to your mail server directly. Nothing is sent anywhere else." />
      {step === "address" ? (
        <form
          className="flex flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            if (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim())) setStep("connect");
          }}
        >
          <Field>
            <FieldLabel>Email address</FieldLabel>
            <Input type="email" autoComplete="email" value={email} onValueChange={setEmail} placeholder="you@example.com" autoFocus />
          </Field>
          <Field>
            <FieldLabel>Your name</FieldLabel>
            <Input value={name} onValueChange={setName} placeholder="As recipients see it" autoComplete="name" />
          </Field>
          <div className="flex gap-3">
            {canCancel && (
              <Button variant="ghost" type="button" onClick={onDone}>
                Cancel
              </Button>
            )}
            <Button type="submit" className="lit" disabled={!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim())}>
              Continue
            </Button>
          </div>
        </form>
      ) : (
        <form className="flex flex-col gap-5" onSubmit={connect}>
          <div className="flex flex-wrap items-center gap-2 text-sm">
            <span className="font-medium">{email.trim()}</span>
            <Button variant="link" size="sm" type="button" onClick={() => setStep("address")}>
              Change
            </Button>
          </div>

          <Field>
            <FieldLabel>Provider</FieldLabel>
            <NativeSelect value={providerId === "" ? (lookup.data?.detected?.id ?? "other") : providerId} onChange={(e) => setProviderId(e.target.value)}>
              {all.map((p) => (
                <NativeSelectOption key={p.id} value={p.id}>
                  {p.name}
                  {p.support === "planned" ? " (coming soon)" : ""}
                </NativeSelectOption>
              ))}
              <NativeSelectOption value="other">Another provider (enter servers)</NativeSelectOption>
            </NativeSelect>
            {lookup.data?.detected && providerId === "" && <FieldDescription>Detected from your address.</FieldDescription>}
          </Field>

          {chosen && !custom && how === "password" && (
            <div className="flex flex-col gap-3 border-s-2 border-border ps-4">
              <div className="flex items-center gap-2">
                <span className="text-sm font-medium">Before you connect</span>
                <Tag variant="muted">{authLabel[chosen.auth]}</Tag>
              </div>
              <ol className="m-0 flex flex-col gap-1.5 ps-5 text-sm text-foreground-soft">
                {/* The CLI step ("Run `zack setup`…") is this form itself. */}
                {chosen.steps
                  .filter((s) => !s.includes("`zack setup`"))
                  .map((s) => (
                    <li key={s}>{s}</li>
                  ))}
              </ol>
              {chosen.notes && <p className="m-0 text-xs text-muted-foreground">{chosen.notes}</p>}
              {chosen.setup_url && (
                <div>
                  <Button variant="secondary" size="sm" render={<a href={chosen.setup_url} target="_blank" rel="noreferrer noopener" />} nativeButton={false}>
                    Open {new URL(chosen.setup_url).host}
                    <ArrowUpRightIcon />
                  </Button>
                </div>
              )}
            </div>
          )}

          {chosen?.support === "planned" ? (
            <p className="m-0 text-sm text-muted-foreground">{chosen.name} can't be connected yet. It's on the way.</p>
          ) : how === "browser" && chosen ? (
            <div className="flex flex-col gap-4">
              {app?.configured ? (
                <p className="m-0 text-sm text-foreground-soft">
                  zack opens {app.name}'s sign-in page in a new tab. Sign in and allow mail access; zack never sees your
                  password and you can revoke access any time in your {app.name} account.
                </p>
              ) : (
                <div className="flex flex-col gap-3 border-s-2 border-border ps-4 text-sm text-foreground-soft">
                  <span>
                    Browser sign-in with {chosen.oauth === "google" ? "Google" : "Microsoft"} needs a sign-in app, created once in
                    their console.
                  </span>
                  <div>
                    <Button variant="secondary" size="sm" type="button" onClick={() => nav("signin")}>
                      Set up {chosen.oauth === "google" ? "Google" : "Microsoft"} sign-in
                    </Button>
                  </div>
                </div>
              )}
              {error && <p className="m-0 text-sm text-destructive">{error}</p>}
              <div className="flex flex-wrap items-center gap-3">
                <Button variant="ghost" type="button" onClick={onDone} disabled={!canCancel}>
                  Cancel
                </Button>
                <Button type="button" className="lit" loading={busy} loadingLabel="Waiting for sign-in" disabled={!app?.configured} onClick={signin}>
                  Sign in with {chosen.oauth === "google" ? "Google" : "Microsoft"}
                </Button>
                {!browserOnly && (
                  <Button variant="link" size="sm" type="button" onClick={() => setMethod("password")}>
                    Use an app password instead
                  </Button>
                )}
              </div>
            </div>
          ) : (
            <>
              {custom && (
                <div className="grid gap-4 sm:grid-cols-2">
                  <Field>
                    <FieldLabel>IMAP server</FieldLabel>
                    <Input value={imap} onValueChange={setImap} placeholder="imap.example.com:993" />
                  </Field>
                  <Field>
                    <FieldLabel>SMTP server</FieldLabel>
                    <Input value={smtp} onValueChange={setSmtp} placeholder="smtp.example.com:587" />
                  </Field>
                  <Field className="sm:col-span-2">
                    <FieldLabel>Username</FieldLabel>
                    <Input value={username} onValueChange={setUsername} placeholder="Usually your email address" />
                  </Field>
                </div>
              )}
              <Field>
                <FieldLabel>{chosen ? authLabel[chosen.auth] : "Password"}</FieldLabel>
                <Input type="password" autoComplete="new-password" value={password} onValueChange={setPassword} />
                <FieldDescription>
                  {error ? <span className="text-destructive">{error}</span> : "Checked against the server, then stored in your system keychain."}
                </FieldDescription>
              </Field>
              <div className="flex gap-3">
                <Button variant="ghost" type="button" onClick={onDone} disabled={!canCancel}>
                  Cancel
                </Button>
                <Button type="submit" className="lit" loading={busy} loadingLabel="Connecting" disabled={!password || (custom && (!imap || !smtp))}>
                  Connect account
                </Button>
                {chosen?.oauth && app?.configured && (
                  <Button variant="link" size="sm" type="button" onClick={() => setMethod("browser")}>
                    Sign in with {app.name} instead
                  </Button>
                )}
              </div>
            </>
          )}
        </form>
      )}
    </div>
  );
}
