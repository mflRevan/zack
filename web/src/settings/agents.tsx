import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Button, CopyButton, Field, FieldLabel, Switch, Textarea, toast } from "@zonsh/ui";
import { useEffect, useState } from "react";
import { type Account, type AgentPolicy, api } from "../api";
import { mailboxes, useAccounts, useApp, useSession } from "../state";
import { SectionHeader } from "./parts";

const rules: { key: keyof AgentPolicy; label: string; hint: string }[] = [
  { key: "read", label: "Read", hint: "List, search and open mail" },
  { key: "modify", label: "Organise", hint: "Flag, mark read, move and archive" },
  { key: "send", label: "Send without asking", hint: "Off: agents prepare drafts and you approve them in the Outbox" },
];

/** What agents (MCP clients, the CLI skill) may do, per account. */
export function Agents() {
  const accounts = useAccounts().data ?? [];
  return (
    <div className="flex flex-col gap-8">
      <SectionHeader
        title="Agents"
        description="Agents work through zack's MCP server and CLI, with the same view of your mail as you. These rules apply to them, never to you."
      />
      <div className="flex flex-col gap-2">
        <Command />
        <div className="text-sm font-medium">Connect an agent</div>
        <Snippet label="Claude Code" value="claude mcp add zack -- zack mcp" />
        <Snippet label="Teach it zack" value="zack skill --install" />
      </div>
      <Instructions />
      {accounts.map((a) => (
        <Policy key={a.id} a={a} />
      ))}
      <ActivityLog />
    </div>
  );
}

/** The desktop app brings the `zack` command along; terminals and agents find it once it's on the PATH. */
function Command() {
  const qc = useQueryClient();
  const local = useSession().data?.channel === "local";
  const c = useQuery({ queryKey: ["command"], queryFn: api.command, enabled: local }).data;
  const change = useMutation({
    mutationFn: (on: boolean) => (on ? api.installCommand() : api.removeCommand()),
    onSuccess: (r) => qc.setQueryData(["command"], r),
    onError: (e: Error) => toast.error("That didn't work.", { description: e.message }),
  });
  if (!c?.supported) return null;
  return (
    <div className="mb-3 flex flex-col gap-2">
      <label className="flex items-center justify-between gap-4 text-sm">
        <span className="flex min-w-0 flex-col">
          <span className="font-medium">The zack command</span>
          <span className="text-muted-foreground">
            Agents and terminals call zack by name. {c.installed ? "Open a new terminal to use it." : "Turn this on to make it available."}
          </span>
        </span>
        <Switch checked={c.installed} disabled={change.isPending} onCheckedChange={(on) => change.mutate(on)} />
      </label>
      {c.installed && c.other && (
        <p className="m-0 text-xs break-words text-muted-foreground">
          Another zack comes first in your terminal: <span className="font-mono">{c.other}</span>. Remove it to use this one.
        </p>
      )}
      {c.hint && <p className="m-0 text-xs break-words text-muted-foreground">{c.hint}</p>}
    </div>
  );
}

const EXAMPLE = `- Tag receipts and invoices \`receipt\`, travel bookings \`travel\`.
- If someone asks me something directly, tag it \`needs-reply\` and write a 2-line note.
- Newsletters I never open: suggest unsubscribing.
- Never archive mail from my university.`;

/** Standing instructions agents read first (get_instructions / zack instructions). */
function Instructions() {
  const q = useQuery({ queryKey: ["instructions"], queryFn: api.instructions });
  const [text, setText] = useState<string | null>(null);
  useEffect(() => {
    if (q.data !== undefined && text === null) setText(q.data);
  }, [q.data, text]);
  const dirty = text !== null && text.trim() !== (q.data ?? "").trim();
  const save = async () => {
    try {
      await api.setInstructions(text ?? "");
      await q.refetch();
      toast.success("Saved. Agents read these before they start.");
    } catch (e) {
      toast.error("Couldn't save.", { description: (e as Error).message });
    }
  };
  return (
    <section className="flex flex-col gap-2">
      <div className="text-sm font-medium">Instructions for your agents</div>
      <p className="m-0 text-xs text-muted-foreground">
        How you want your mail handled, in your own words. Agents read this first (it's never sent anywhere else).
      </p>
      <Textarea
        value={text ?? ""}
        onChange={(e) => setText(e.target.value)}
        placeholder={EXAMPLE}
        aria-label="Instructions for agents"
        className="min-h-32 font-mono text-xs"
      />
      {dirty && (
        <div>
          <Button size="sm" variant="secondary" onClick={save}>
            Save instructions
          </Button>
        </div>
      )}
    </section>
  );
}

/** What agents did, newest first, with undo. */
function ActivityLog() {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["activity"], queryFn: api.activity });
  const undo = async (id: number) => {
    try {
      await api.undo(id);
      for (const k of ["activity", "messages", "tags", "thread-state", "folders"]) qc.invalidateQueries({ queryKey: [k] });
      toast.success("Undone.");
    } catch (e) {
      toast.error("Couldn't undo.", { description: (e as Error).message });
    }
  };
  const items = q.data ?? [];
  const { setView, closeSettings } = useApp();
  return (
    <section className="flex flex-col gap-3 border-t border-border/60 pt-5">
      <div className="flex items-center justify-between gap-3">
        <div className="text-sm font-medium">What agents did</div>
        <Button
          size="sm"
          variant="ghost"
          onClick={() => {
            setView(mailboxes.activity);
            closeSettings();
          }}
        >
          Review by run in Agent activity
        </Button>
      </div>
      {items.length === 0 && <p className="m-0 text-xs text-muted-foreground">Nothing yet. Agent changes show up here, and you can undo them.</p>}
      <ul className="m-0 flex list-none flex-col p-0">
        {items.slice(0, 60).map((a) => (
          <li key={a.id} className="flex items-center gap-3 border-b border-border/40 py-2 text-sm last:border-b-0">
            <span className="w-24 shrink-0 font-mono text-[11px] text-muted-foreground">
              {new Date(a.at).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" })}
            </span>
            <span className={`min-w-0 flex-1 truncate ${a.undone_at ? "text-muted-foreground line-through" : ""}`}>{a.summary}</span>
            {a.can_undo && (
              <Button size="sm" variant="ghost" onClick={() => undo(a.id)}>
                Undo
              </Button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

function Snippet({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-center gap-3">
      <span className="w-28 shrink-0 text-xs text-muted-foreground">{label}</span>
      <code className="material-field min-w-0 flex-1 truncate rounded-[7px] px-3 py-1.5 font-mono text-xs">{value}</code>
      <CopyButton value={value} labels={{ copy: `Copy: ${value}` }} />
    </div>
  );
}

function Policy({ a }: { a: Account }) {
  const qc = useQueryClient();
  const set = async (key: keyof AgentPolicy, on: boolean) => {
    const next = { ...a.agent, [key]: on };
    qc.setQueryData<Account[]>(["accounts"], (list) => list?.map((x) => (x.id === a.id ? { ...x, agent: next } : x)));
    try {
      await api.setPolicy(a.id, next);
    } catch (e) {
      toast.error("Couldn't change that.", { description: (e as Error).message });
      qc.invalidateQueries({ queryKey: ["accounts"] });
    }
  };
  return (
    <section className="flex flex-col gap-3 border-t border-border/60 pt-5">
      <div className="text-sm font-medium">
        {a.label || a.name || a.email} <span className="font-normal text-muted-foreground">· {a.email}</span>
      </div>
      {rules.map((r) => (
        <Field key={r.key}>
          <FieldLabel className="flex items-start gap-3">
            <Switch checked={a.agent[r.key]} onCheckedChange={(on: boolean) => set(r.key, on)} />
            <span className="flex flex-col">
              <span>{r.label}</span>
              <span className="text-xs font-normal text-muted-foreground">{r.hint}</span>
            </span>
          </FieldLabel>
        </Field>
      ))}
    </section>
  );
}
