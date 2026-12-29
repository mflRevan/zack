import { useQuery, useQueryClient } from "@tanstack/react-query";
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  Checkbox,
  Dialog,
  DialogBody,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Field,
  FieldDescription,
  FieldLabel,
  Input,
  Switch,
  Textarea,
  toast,
} from "@zonsh/ui";
import { useEffect, useState } from "react";
import { type ViewDef, api } from "./api";
import { tones, who } from "./format";
import { customView, mailboxes, useAccountLooks, useAccounts, useApp, useViews } from "./state";

const slug = (s: string) =>
  s
    .toLowerCase()
    .normalize("NFKD")
    .replace(/[^\w\s-]/g, "")
    .trim()
    .replace(/[\s_]+/g, "-")
    .replace(/-+/g, "-")
    .slice(0, 32);

/** `base`, or `base-2`, `base-3`… when views have it already: saving under a taken id replaces that view. */
function freeId(base: string, views: { id: string }[]) {
  const taken = (x: string) => views.some((v) => v.id === x);
  let id = base;
  for (let n = 2; base && taken(id); n++) id = `${base.slice(0, 31 - String(n).length)}-${n}`;
  return id;
}

function useDebounced<T>(value: T, ms: number) {
  const [v, setV] = useState(value);
  useEffect(() => {
    const t = setTimeout(() => setV(value), ms);
    return () => clearTimeout(t);
  }, [value, ms]);
  return v;
}

/** Create or edit a custom inbox: what belongs in it, in a query and in plain words. */
export function ViewEditor({ id, onClose }: { id?: string; onClose: () => void }) {
  const qc = useQueryClient();
  const { view, setView } = useApp();
  const accounts = useAccounts().data ?? [];
  const looks = useAccountLooks();
  const views = useViews().data ?? [];
  const existing = views.find((v) => v.id === id);
  const editing = id !== undefined;
  const [name, setName] = useState(existing?.name ?? "");
  const [query, setQuery] = useState(existing?.query ?? "");
  const [about, setAbout] = useState(existing?.about ?? "");
  const [only, setOnly] = useState<string[]>(existing?.accounts ?? []);
  const [tone, setTone] = useState<string | undefined>(existing?.tone);
  const [rule, setRule] = useState(existing?.on_new ?? {});
  const [busy, setBusy] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const key = editing ? id : freeId(slug(name), views);

  const q = useDebounced(query.trim(), 350);
  const preview = useQuery({
    queryKey: ["view-preview", q, only.join(",")],
    queryFn: () => api.messages({ q, threads: true, limit: 50, accounts: only.join(",") || undefined }),
    enabled: q.length > 0,
    retry: false,
  });
  const rows = preview.data ?? [];

  const save = async () => {
    if (!key) return toast.error("Give it a name.");
    setBusy(true);
    const def = (id: string): ViewDef => ({
      id,
      name: name.trim() || id,
      query: query.trim() || undefined,
      about: about.trim() || undefined,
      accounts: only,
      tone,
      on_new: query.trim() ? rule : {},
    });
    try {
      // Asked again: an agent may have made a view with this id since the dialog opened.
      const target = editing ? id : freeId(slug(name), await api.views());
      const saved = await api.saveView(target, def(target));
      for (const k of ["views", "messages"]) qc.invalidateQueries({ queryKey: [k] });
      setView(customView(saved));
      onClose();
    } catch (e) {
      toast.error("Couldn't save the view.", { description: (e as Error).message });
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    try {
      await api.removeView(id!);
      qc.invalidateQueries({ queryKey: ["views"] });
      if (view.id === `view:${id}`) setView(mailboxes.inbox);
      onClose();
      toast(`Removed “${existing?.name ?? id}”. Its tag stays on the conversations.`);
    } catch (e) {
      toast.error("Couldn't remove it.", { description: (e as Error).message });
    }
  };

  const ruleOption = (k: "tag" | "skip_inbox" | "mark_read", label: string, hint: string) => (
    <Field>
      <FieldLabel className="flex items-start gap-3">
        <Switch checked={!!rule[k]} onCheckedChange={(on: boolean) => setRule((r) => ({ ...r, [k]: on }))} />
        <span className="flex flex-col">
          <span>{label}</span>
          <span className="text-xs font-normal text-muted-foreground">{hint}</span>
        </span>
      </FieldLabel>
    </Field>
  );

  return (
    <>
      <Dialog open onOpenChange={(o) => !o && onClose()}>
        <DialogContent size="lg">
          <DialogHeader>
            <DialogTitle>{editing ? `Edit “${existing?.name ?? id}”` : "New view"}</DialogTitle>
            <DialogDescription>
              A view collects mail about one project, company or topic across your accounts. Mail is in it when it matches the
              query, or when it's tagged <span className="font-mono">{key || "with its name"}</span>, which is how you or your agent
              file the rest.
            </DialogDescription>
          </DialogHeader>
          <DialogBody className="@container">
            <form
              id="view-editor"
              className="grid gap-5 @md:grid-cols-2"
              onSubmit={(e) => {
                e.preventDefault();
                void save();
              }}
            >
              <Field>
                <FieldLabel>Name</FieldLabel>
                <Input value={name} onValueChange={setName} placeholder="Atlas project" autoFocus />
                <FieldDescription>
                  Tag: <span className="font-mono">{key || "…"}</span>
                </FieldDescription>
              </Field>
              <Field>
                <FieldLabel>Colour</FieldLabel>
                <div className="flex h-[38px] items-center gap-2" role="radiogroup" aria-label="Colour">
                  {tones.map((t) => (
                    <button
                      key={t}
                      type="button"
                      role="radio"
                      aria-checked={tone === t}
                      aria-label={t}
                      onClick={() => setTone(tone === t ? undefined : t)}
                      className={`size-5 rounded-full outline-offset-2 ${tone === t ? "ring-2 ring-foreground ring-offset-2 ring-offset-background" : ""}`}
                      style={{ background: `var(--tone-${t})` }}
                    />
                  ))}
                </div>
              </Field>
              <Field className="@md:col-span-2">
                <FieldLabel>Mail that belongs here automatically</FieldLabel>
                <Input
                  value={query}
                  onValueChange={setQuery}
                  placeholder="atlas OR from:atlas-systems.example"
                  className="font-mono text-xs"
                />
                <FieldDescription>
                  Words, <span className="font-mono">from:</span> <span className="font-mono">to:</span>{" "}
                  <span className="font-mono">subject:</span> and <span className="font-mono">OR</span>, plus{" "}
                  <span className="font-mono">kind:list</span>, <span className="font-mono">has:attachment</span>,{" "}
                  <span className="font-mono">older:30d</span>, <span className="font-mono">tag:</span>, <span className="font-mono">in:</span>.
                  Leave empty to collect only tagged mail.
                </FieldDescription>
              </Field>
              <Field className="@md:col-span-2">
                <FieldLabel>What belongs here, in your words</FieldLabel>
                <Textarea
                  value={about}
                  onChange={(e) => setAbout(e.target.value)}
                  placeholder="Everything about the Atlas integration: the contract, the sandbox, the research collaboration."
                  className="min-h-20"
                />
                <FieldDescription>Your agent reads this and tags matching mail it finds, even when the query misses it.</FieldDescription>
              </Field>
              {accounts.length > 1 && (
                <Field className="@md:col-span-2">
                  <FieldLabel>Accounts</FieldLabel>
                  <div className="flex flex-wrap gap-x-5 gap-y-2">
                    {accounts.map((a) => (
                      <FieldLabel key={a.id} className="flex items-center gap-2 font-normal">
                        <Checkbox
                          checked={!only.length || only.includes(a.id)}
                          onCheckedChange={(on: boolean) => {
                            const all = accounts.map((x) => x.id);
                            const cur = only.length ? only : all;
                            const next = on ? [...new Set([...cur, a.id])] : cur.filter((x) => x !== a.id);
                            setOnly(next.length === all.length ? [] : next);
                          }}
                        />
                        <span className="size-1.5 rounded-full" style={{ background: `var(--tone-${looks(a.id).tone})` }} aria-hidden />
                        {looks(a.id).label}
                      </FieldLabel>
                    ))}
                  </div>
                </Field>
              )}
              {query.trim() && (
                <fieldset className="m-0 flex flex-col gap-3 border-0 p-0 @md:col-span-2">
                  <legend className="mb-2 text-sm font-medium">When new mail matches</legend>
                  {ruleOption("tag", "Tag it", `Adds the ${key || "view's"} tag, so it stays here even if it later stops matching`)}
                  {ruleOption("skip_inbox", "Skip the inbox", "Archives it right away: it lives in this view only")}
                  {ruleOption("mark_read", "Mark it read", "For mail you want to keep but not be told about")}
                </fieldset>
              )}
            </form>
            {q && (
              <section aria-label="Preview" className="mt-5 flex flex-col gap-2 border-t border-border/60 pt-4">
                <div className="font-mono text-[11px] tracking-wide text-muted-foreground uppercase">
                  {preview.isError
                    ? "The query has a problem"
                    : preview.isFetching && !preview.data
                      ? "Looking…"
                      : `${rows.length}${(preview.data?.length ?? 0) === 50 ? "+" : ""} matching conversations`}
                </div>
                {preview.isError && <p className="m-0 text-xs text-destructive">{preview.error.message}</p>}
                <ul className="m-0 flex list-none flex-col p-0">
                  {rows.slice(0, 5).map((m) => (
                    <li key={m.id} className="flex min-w-0 items-baseline gap-2 border-b border-border/40 py-1.5 text-[13px] last:border-b-0">
                      <span className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--tone-${looks(m.account).tone})` }} aria-hidden />
                      <span className="w-36 shrink-0 truncate text-muted-foreground">{who(m.from)}</span>
                      <span className="min-w-0 truncate">{m.subject || "(no subject)"}</span>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </DialogBody>
          <DialogFooter>
            {editing && (
              <Button variant="ghost" className="me-auto" onClick={() => setConfirm(true)}>
                Remove view
              </Button>
            )}
            <DialogClose render={<Button variant="secondary" />}>Cancel</DialogClose>
            <Button type="submit" form="view-editor" loading={busy} disabled={!key}>
              {editing ? "Save view" : "Create view"}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <AlertDialog open={confirm} onOpenChange={setConfirm}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Remove “{existing?.name ?? id}”?</AlertDialogTitle>
            <AlertDialogDescription>
              The view leaves the sidebar and its rule stops. No mail is moved or deleted, and conversations keep the{" "}
              <span className="font-mono">{id}</span> tag.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogClose render={<Button variant="secondary" />}>Keep it</AlertDialogClose>
            <AlertDialogClose render={<Button variant="destructive" />} onClick={remove}>
              Remove view
            </AlertDialogClose>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}
