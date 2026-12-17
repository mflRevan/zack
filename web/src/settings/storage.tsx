import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Button, Field, FieldLabel, Meter, NativeSelect, NativeSelectOption, Spinner, Switch, toast } from "@zonsh/ui";
import { useState } from "react";
import { type Account, type RemoteFolder, api } from "../api";
import { useAccounts } from "../state";
import { mb, SectionHeader } from "./parts";

const budgets = [64, 128, 256, 512, 1024, 2048];

/** The local index and body cache, and which folders each account syncs. */
export function Storage() {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["cache"], queryFn: api.cache });
  const accounts = useAccounts().data ?? [];
  const [clearing, setClearing] = useState(false);
  const c = q.data;
  const set = async (v: number) => {
    try {
      qc.setQueryData(["cache"], await api.setCache(v));
    } catch (e) {
      toast.error("Couldn't change the budget.", { description: (e as Error).message });
    }
  };
  const clear = async () => {
    setClearing(true);
    try {
      const r = await api.clearCache();
      qc.setQueryData(["cache"], r);
      toast.success(r.cleared === 1 ? "1 cached message dropped." : `${r.cleared.toLocaleString()} cached messages dropped.`);
    } catch (e) {
      toast.error("Couldn't clear the cache.", { description: (e as Error).message });
    } finally {
      setClearing(false);
    }
  };
  return (
    <div className="flex max-w-[640px] flex-col gap-6">
      <SectionHeader
        title="Storage"
        description="Your mail stays on the server. zack keeps an index of recent mail (for instant lists and search) and caches the messages you open, up to a budget; the least recently read are dropped first and fetched again when needed."
      />
      {c && (
        <>
          <Meter value={Math.min(100, (c.bytes / c.budget) * 100)} label="Message cache" showValue />
          <dl className="m-0 grid grid-cols-[12rem_1fr] gap-y-2 text-sm">
            <dt className="text-muted-foreground">Messages indexed</dt>
            <dd className="m-0 font-mono">{c.messages.toLocaleString()}</dd>
            <dt className="text-muted-foreground">Messages cached</dt>
            <dd className="m-0 font-mono">
              {c.bodies.toLocaleString()} · {mb(c.bytes).toFixed(1)} MB
            </dd>
          </dl>
          <div className="flex items-center justify-between gap-4">
            <div>
              <div className="text-sm font-medium">Cache budget</div>
              <div className="text-xs text-muted-foreground">Applies at once; shrinking it frees space now.</div>
            </div>
            <div className="w-36 shrink-0">
            <NativeSelect value={String(Math.round(mb(c.budget)))} onChange={(e) => set(Number(e.target.value))}>
              {budgets.map((b) => (
                <NativeSelectOption key={b} value={b}>
                  {b >= 1024 ? `${b / 1024} GB` : `${b} MB`}
                </NativeSelectOption>
              ))}
            </NativeSelect>
            </div>
          </div>
          <div className="flex items-center justify-between gap-4">
            <div>
              <div className="text-sm font-medium">Clear cached messages</div>
              <div className="text-xs text-muted-foreground">
                Frees the space now. Lists and search keep working; a message is downloaded again when you open it.
              </div>
            </div>
            <Button variant="secondary" size="sm" onClick={clear} disabled={clearing || c.bodies === 0}>
              {clearing && <Spinner />}
              Clear cache
            </Button>
          </div>
        </>
      )}

      <SectionHeader
        title="Folders"
        description="Every folder is synced except the ones you turn off here. Turning one off removes its messages from this computer at the next sync; nothing changes on the server."
      />
      {accounts.map((a) => (
        <AccountFolders key={a.id} a={a} />
      ))}
    </div>
  );
}

function AccountFolders({ a }: { a: Account }) {
  const qc = useQueryClient();
  const [open, setOpen] = useState(false);
  const q = useQuery({ queryKey: ["remote-folders", a.id], queryFn: () => api.remoteFolders(a.id), enabled: open });
  const exclude = a.exclude ?? [];

  const toggle = async (f: RemoteFolder, on: boolean) => {
    const next = on
      ? exclude.filter((e) => e !== f.path && e.toLowerCase() !== f.role)
      : [...exclude.filter((e) => e !== f.path), f.path];
    qc.setQueryData<RemoteFolder[]>(["remote-folders", a.id], (list) =>
      list?.map((x) => (x.path === f.path ? { ...x, synced: on } : x)),
    );
    try {
      const r = await api.setExclude(a.id, next);
      qc.setQueryData<Account[]>(["accounts"], (list) => list?.map((x) => (x.id === a.id ? { ...x, exclude: r.exclude } : x)));
      // Apply now: the sync adds or drops the folder and its index.
      void api.syncAccount(a.id).then(() => {
        qc.invalidateQueries({ queryKey: ["folders"] });
        qc.invalidateQueries({ queryKey: ["messages"] });
        qc.invalidateQueries({ queryKey: ["cache"] });
      });
    } catch (e) {
      toast.error("Couldn't change that.", { description: (e as Error).message });
      qc.invalidateQueries({ queryKey: ["remote-folders", a.id] });
    }
  };

  const skipped = q.data?.filter((f) => !f.synced).length;
  return (
    <section className="flex flex-col gap-3 border-t border-border/60 pt-5">
      <div className="flex items-center justify-between gap-4">
        <div className="text-sm font-medium">
          {a.label || a.name || a.email} <span className="font-normal text-muted-foreground">· {a.email}</span>
          {skipped !== undefined && skipped > 0 && (
            <span className="font-normal text-muted-foreground"> · {skipped} not synced</span>
          )}
        </div>
        <Button variant="ghost" size="sm" onClick={() => setOpen((o) => !o)}>
          {open ? "Hide folders" : "Choose folders"}
        </Button>
      </div>
      {open && q.isPending && (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <Spinner /> Asking the server for its folders…
        </div>
      )}
      {open && q.isError && (
        <div className="text-sm text-destructive">Couldn't reach the server: {(q.error as Error).message}</div>
      )}
      {open &&
        q.data?.map((f) => (
          <Field key={f.path}>
            <FieldLabel className="flex items-center gap-3">
              <Switch checked={f.synced} onCheckedChange={(on: boolean) => toggle(f, on)} />
              <span className="min-w-0 flex-1 truncate font-normal">{f.path}</span>
              {f.role !== "other" && <span className="font-mono text-xs text-muted-foreground">{f.role}</span>}
            </FieldLabel>
          </Field>
        ))}
    </section>
  );
}
