import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Button, CopyButton, Input, Spinner, Switch, TagsInput, toast } from "@zonsh/ui";
import { useState } from "react";
import { type HostingChange, type HostingStatus, api } from "../api";
import { ArrowUpRightIcon, GlobeIcon, KeyIcon, LaptopIcon, NetworkIcon, WarningIcon } from "../icons";
import { SectionHeader } from "./parts";

/** Reach zack from other devices, and keep it running. Only shown on the computer running zack. */
export function Remote() {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["hosting"], queryFn: api.hosting });
  const token = useQuery({ queryKey: ["hosting-token"], queryFn: api.hostingToken });
  const [busy, setBusy] = useState<string | null>(null);

  const change = async (key: string, c: HostingChange) => {
    setBusy(key);
    try {
      const s = await api.setHosting(c);
      qc.setQueryData(["hosting"], s);
      for (const p of s.problems) toast.error(p);
    } catch (e) {
      toast.error("Couldn't change that.", { description: (e as Error).message });
    } finally {
      setBusy(null);
    }
  };

  const s = q.data;
  return (
    <div className="flex max-w-[680px] flex-col gap-8">
      <SectionHeader
        title="Remote access"
        description="Open zack from your phone or another computer. Your mail and accounts stay on this computer; other devices see it through zack. Changes apply at once."
      />
      {!s && <Spinner />}
      {s && (
        <>
          {!s.running && (
            <Note>
              zack serve isn't running as a server here, so these settings apply when it starts. Turn on “Start at
              login” below to keep it running.
            </Note>
          )}
          <Tailscale s={s} busy={busy} change={change} />
          <Card
            icon={<NetworkIcon />}
            title="Local network"
            hint="Plain HTTP on your Wi-Fi or LAN. Anyone on the network who has the access token can use zack, so prefer Tailscale on networks you don't control."
            control={
              <Switch
                checked={s.lan.enabled}
                disabled={busy === "lan"}
                onCheckedChange={(on: boolean) => change("lan", { lan: on })}
                aria-label="Local network"
              />
            }
          >
            {s.lan.enabled &&
              s.lan.urls.map((u) => <Link key={u} url={u} token={token.data} />)}
          </Card>
          <Proxy s={s} busy={busy} change={change} />
          <Token token={token.data} onRotated={(t) => qc.setQueryData(["hosting-token"], t)} />
          <Service />
          {s.problems.length > 0 && (
            <ul className="m-0 flex list-none flex-col gap-1 p-0">
              {s.problems.map((p) => (
                <li key={p} className="flex items-start gap-2 text-sm text-destructive">
                  <WarningIcon className="mt-0.5 size-4 shrink-0" />
                  {p}
                </li>
              ))}
            </ul>
          )}
        </>
      )}
    </div>
  );
}

type Change = (key: string, c: HostingChange) => Promise<void>;

function Tailscale({ s, busy, change }: { s: HostingStatus; busy: string | null; change: Change }) {
  const t = s.tailscale;
  const hint = !t.installed
    ? "Install Tailscale on this computer and your other devices, sign in with the same account, then turn this on."
    : !t.running
      ? "Tailscale is installed but not connected. Open it and sign in, then turn this on."
      : `HTTPS on your private tailnet, nothing public. ${t.device ?? "This device"} forwards to zack; tailnet members you allow open it without a token.`;
  return (
    <Card
      icon={<GlobeIcon />}
      title="Tailscale"
      badge="Recommended"
      hint={hint}
      control={
        <Switch
          checked={t.enabled}
          disabled={busy === "tailscale" || (!t.enabled && (!t.installed || !t.running))}
          onCheckedChange={(on: boolean) => change("tailscale", { tailscale: on })}
          aria-label="Tailscale"
        />
      }
    >
      {busy === "tailscale" && (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <Spinner /> Setting up tailscale serve…
        </div>
      )}
      {t.enabled && t.url && (
        <>
          <Link url={t.url} status={t.serving ? undefined : "not forwarding yet"} />
          <div className="flex flex-col gap-1.5">
            <span className="text-xs text-muted-foreground">
              Who can open it without the token {t.users.length === 0 && t.owner ? `(now: you, ${t.owner})` : ""}
            </span>
            <TagsInput
              value={t.users}
              onValueChange={(v: string[]) => change("users", { tailscale_users: v })}
              placeholder={t.owner ? `${t.owner} (default); add tailnet logins` : "Tailnet logins"}
              aria-label="Tailnet logins allowed without the token"
            />
          </div>
        </>
      )}
    </Card>
  );
}

function Proxy({ s, busy, change }: { s: HostingStatus; busy: string | null; change: Change }) {
  const [url, setUrl] = useState(s.proxy.url ?? "");
  const dirty = url.trim().replace(/\/$/, "") !== (s.proxy.url ?? "");
  return (
    <Card
      icon={<ArrowUpRightIcon />}
      title="Your own reverse proxy"
      hint="Caddy, nginx, Cloudflare Tunnel… Point it at the address below; every request then needs the access token."
    >
      <div className="flex items-center gap-2">
        <Input
          value={url}
          onChange={(e) => setUrl(e.target.value)}
          placeholder="https://mail.example.com"
          aria-label="Public address of your proxy"
          className="min-w-0 flex-1"
        />
        {dirty && (
          <Button size="sm" variant="secondary" disabled={busy === "proxy"} onClick={() => change("proxy", { proxy_url: url })}>
            Save
          </Button>
        )}
        {s.proxy.url && !dirty && (
          <Button
            size="sm"
            variant="ghost"
            disabled={busy === "proxy"}
            onClick={() => {
              setUrl("");
              void change("proxy", { proxy_url: "" });
            }}
          >
            Remove
          </Button>
        )}
      </div>
      <div className="flex items-center gap-3 text-xs text-muted-foreground">
        <span className="shrink-0">Forward to</span>
        <code className="material-field min-w-0 flex-1 truncate rounded-[7px] px-3 py-1.5 font-mono">{s.proxy.upstream}</code>
        <CopyButton value={s.proxy.upstream} labels={{ copy: "Copy the upstream address" }} />
      </div>
    </Card>
  );
}

function Token({ token, onRotated }: { token?: string; onRotated: (t: string) => void }) {
  const [shown, setShown] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const rotate = async () => {
    try {
      onRotated(await api.rotateToken());
      setConfirm(false);
      toast.success("New access token. Other devices sign in again with it.");
    } catch (e) {
      toast.error("Couldn't make a new token.", { description: (e as Error).message });
    }
  };
  return (
    <Card
      icon={<KeyIcon />}
      title="Access token"
      hint="Devices that aren't on your tailnet list sign in with this once. Keep it like a password."
    >
      <div className="flex items-center gap-2">
        <code className="material-field min-w-0 flex-1 truncate rounded-[7px] px-3 py-1.5 font-mono text-xs">
          {token ? (shown ? token : "•".repeat(24)) : "…"}
        </code>
        <Button size="sm" variant="ghost" onClick={() => setShown((v) => !v)}>
          {shown ? "Hide" : "Show"}
        </Button>
        {token && <CopyButton value={token} labels={{ copy: "Copy the access token" }} />}
      </div>
      <div className="flex items-center gap-2">
        {confirm ? (
          <>
            <span className="text-xs text-muted-foreground">Signed-in devices will need the new one.</span>
            <Button size="sm" variant="secondary" onClick={rotate}>
              Make a new token
            </Button>
            <Button size="sm" variant="ghost" onClick={() => setConfirm(false)}>
              Cancel
            </Button>
          </>
        ) : (
          <Button size="sm" variant="ghost" onClick={() => setConfirm(true)}>
            New token…
          </Button>
        )}
      </div>
    </Card>
  );
}

function Service() {
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["service"], queryFn: api.service });
  const [busy, setBusy] = useState(false);
  const set = async (on: boolean) => {
    setBusy(true);
    try {
      qc.setQueryData(["service"], await api.setService(on));
    } catch (e) {
      toast.error("Couldn't change that.", { description: (e as Error).message });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card
      icon={<LaptopIcon />}
      title="Start at login"
      hint="Run zack in the background whenever you log in to this computer, so other devices (and your agents) can always reach it."
      control={
        <Switch checked={!!q.data?.installed} disabled={busy || !q.data} onCheckedChange={set} aria-label="Start at login" />
      }
    />
  );
}

function Card({
  icon,
  title,
  badge,
  hint,
  control,
  children,
}: {
  icon: React.ReactNode;
  title: string;
  badge?: string;
  hint: string;
  control?: React.ReactNode;
  children?: React.ReactNode;
}) {
  return (
    <section className="flex flex-col gap-3 border-t border-border/60 pt-5">
      <div className="flex items-start gap-3">
        <span className="mt-0.5 text-muted-foreground [&_svg]:size-4.5">{icon}</span>
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex items-center gap-2 text-sm font-medium">
            {title}
            {badge && (
              <span className="rounded-full border border-border/70 px-2 py-px text-[11px] font-normal text-muted-foreground">
                {badge}
              </span>
            )}
          </div>
          <p className="m-0 max-w-[60ch] text-xs text-muted-foreground">{hint}</p>
        </div>
        {control}
      </div>
      {children && <div className="flex flex-col gap-3 ps-7.5">{children}</div>}
    </section>
  );
}

function Link({ url, token, status }: { url: string; token?: string; status?: string }) {
  const withToken = token ? `${url}#token=${token}` : url;
  return (
    <div className="flex items-center gap-2">
      <a
        href={url}
        target="_blank"
        rel="noreferrer"
        className="material-field min-w-0 flex-1 truncate rounded-[7px] px-3 py-1.5 font-mono text-xs no-underline"
      >
        {url}
      </a>
      {status && <span className="shrink-0 text-xs text-muted-foreground">{status}</span>}
      <CopyButton
        value={withToken}
        labels={{ copy: token ? "Copy a sign-in link (includes the token)" : "Copy the address" }}
      />
    </div>
  );
}

function Note({ children }: { children: React.ReactNode }) {
  return <p className="m-0 rounded-[8px] border border-border/70 px-3 py-2 text-sm text-muted-foreground">{children}</p>;
}
