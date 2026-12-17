import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Button, Spinner, toast } from "@zonsh/ui";
import { useState } from "react";
import { type Sender, api } from "../api";
import { BotIcon } from "../icons";
import { useAccountLooks } from "../state";
import { SectionHeader } from "./parts";

/** Who sends you mail; unsubscribe from lists in one click (agents can only suggest it). */
export function Senders() {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["senders"], queryFn: () => api.senders(90) });
  const looks = useAccountLooks();
  const [busy, setBusy] = useState<string | null>(null);
  const key = (s: Sender) => `${s.account}:${s.address}`;

  const unsubscribe = async (s: Sender) => {
    setBusy(key(s));
    try {
      const r = await api.unsubscribe(s.account, s.address);
      if (r.method === "link" && r.url) {
        window.open(r.url, "_blank", "noopener,noreferrer");
        toast("This sender only offers a web page: it's open in a new tab.");
      } else {
        toast.success(r.method === "one-click" ? `Unsubscribed from ${s.address}.` : `Unsubscribe request sent to ${s.address}.`);
      }
      qc.invalidateQueries({ queryKey: ["senders"] });
    } catch (e) {
      toast.error("Couldn't unsubscribe.", { description: (e as Error).message });
    } finally {
      setBusy(null);
    }
  };
  const dismiss = async (s: Sender) => {
    await api.dismissProposal(s.account, s.address).catch(() => {});
    qc.invalidateQueries({ queryKey: ["senders"] });
  };

  const list = q.data ?? [];
  const proposed = list.filter((s) => s.proposed && !s.unsubscribed);
  const rest = list.filter((s) => !s.proposed || s.unsubscribed);
  const row = (s: Sender) => (
    <li key={key(s)} className="flex items-center gap-3 border-b border-border/40 py-2.5 last:border-b-0">
      <span className="size-1.5 shrink-0 rounded-full" style={{ background: `var(--tone-${looks(s.account).tone})` }} aria-hidden />
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="truncate text-sm">{s.name || s.address}</span>
        <span className="truncate text-xs text-muted-foreground">
          {s.name ? `${s.address} · ` : ""}
          {s.messages} in 90 days{s.unread ? `, ${s.unread} unread` : ""}
        </span>
        {s.proposal_reason && (
          <span className="mt-0.5 flex items-center gap-1 text-xs text-muted-foreground">
            <BotIcon className="size-3" /> {s.proposal_reason}
          </span>
        )}
      </div>
      {s.unsubscribed ? (
        <span className="text-xs text-muted-foreground">Unsubscribed</span>
      ) : s.can_unsubscribe || s.bulk ? (
        <Button size="sm" variant="secondary" disabled={busy === key(s)} onClick={() => unsubscribe(s)}>
          {busy === key(s) && <Spinner />}
          Unsubscribe
        </Button>
      ) : null}
      {s.proposed && !s.unsubscribed && (
        <Button size="sm" variant="ghost" onClick={() => dismiss(s)}>
          Keep
        </Button>
      )}
    </li>
  );

  return (
    <div className="flex max-w-[680px] flex-col gap-6">
      <SectionHeader
        title="Senders"
        description="Who sends you the most mail. Unsubscribe uses the sender's own one-click mechanism when it has one, otherwise its unsubscribe address. Agents can suggest senders here; only you unsubscribe."
      />
      {q.isPending && <Spinner />}
      {proposed.length > 0 && (
        <section className="flex flex-col gap-1">
          <div className="text-sm font-medium">Suggested by your agent</div>
          <ul className="m-0 list-none p-0">{proposed.map(row)}</ul>
        </section>
      )}
      <section className="flex flex-col gap-1">
        {proposed.length > 0 && <div className="text-sm font-medium">Everyone else</div>}
        <ul className="m-0 list-none p-0">{rest.map(row)}</ul>
      </section>
    </div>
  );
}
