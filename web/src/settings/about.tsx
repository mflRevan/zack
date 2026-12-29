import { useQuery } from "@tanstack/react-query";
import { Button, NativeSelect, NativeSelectOption, Separator, Switch } from "@zonsh/ui";
import { api } from "../api";
import { ArrowUpRightIcon } from "../icons";
import { useUpdate } from "../update";
import { SectionHeader, mb } from "./parts";

const RELEASES = "https://github.com/mflRevan/zack/releases";

export function About() {
  const s = useQuery({ queryKey: ["status"], queryFn: api.status }).data;
  return (
    <div className="flex max-w-[560px] flex-col gap-6">
      <SectionHeader title="About zack" description="Agent-first, local-first email." />
      <dl className="m-0 grid grid-cols-[minmax(6rem,10rem)_1fr] gap-y-2 text-sm">
        <dt className="text-muted-foreground">Version</dt>
        <dd className="m-0 font-mono">{s?.version ?? "…"}</dd>
        <dt className="text-muted-foreground">Licence</dt>
        <dd className="m-0">MIT or Apache 2.0</dd>
      </dl>
      <Updates />
      <Separator />
      <div className="flex flex-wrap gap-2">
        <Out href="https://github.com/mflRevan/zack">Source on GitHub</Out>
        <Out href={RELEASES}>Releases</Out>
      </div>
    </div>
  );
}

function Out({ href, children }: { href: string; children: React.ReactNode }) {
  return (
    <Button variant="secondary" size="sm" render={<a href={href} target="_blank" rel="noreferrer noopener" />} nativeButton={false}>
      {children}
      <ArrowUpRightIcon />
    </Button>
  );
}

function Updates() {
  const { info, busy, check, install, set } = useUpdate();
  if (!info) return null;
  if (!info.supported)
    return (
      <p className="m-0 text-sm text-muted-foreground">
        This zack wasn't installed as an app, so it doesn't update itself. Update it the way you installed it, or get the app from
        the releases page.
      </p>
    );
  const u = info.status;
  return (
    <section aria-label="Updates" className="flex flex-col gap-4">
      <Separator />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-0.5 text-sm" role="status" aria-live="polite">
          <span className="font-medium">
            {u.state === "available" && `zack ${u.version} is available`}
            {u.state === "checking" && "Checking for updates…"}
            {u.state === "current" && "You have the newest version"}
            {u.state === "idle" && "Updates"}
            {u.state === "downloading" && `Downloading zack ${u.version}…`}
            {u.state === "installing" && `Installing zack ${u.version}. It restarts by itself.`}
            {u.state === "error" && "The update didn't work"}
          </span>
          <span className="break-words text-muted-foreground">
            {u.state === "downloading" &&
              `${mb(u.received).toFixed(0)}${u.total ? ` of ${mb(u.total).toFixed(0)}` : ""} MB`}
            {u.state === "available" && "Open messages are saved as drafts; zack restarts when it's done."}
            {u.state === "error" && u.message}
          </span>
        </div>
        {u.state === "available" ? (
          <Button className="lit" loading={install.isPending} onClick={() => install.mutate()}>
            Update now
          </Button>
        ) : (
          <Button variant="secondary" size="sm" loading={busy || check.isPending} onClick={() => check.mutate()}>
            {u.state === "error" ? "Try again" : "Check for updates"}
          </Button>
        )}
      </div>
      {u.state === "downloading" && <progress className="h-1 w-full accent-foreground" max={u.total ?? undefined} value={u.total ? u.received : undefined} aria-label="Download" />}
      {u.state === "available" && u.notes && (
        <p className="m-0 max-h-40 overflow-y-auto text-sm whitespace-pre-wrap text-muted-foreground">{u.notes}</p>
      )}
      <label className="flex flex-wrap items-center justify-between gap-3 text-sm">
        <span className="flex min-w-0 flex-col">
          Version
          <span className="text-muted-foreground">
            {info.channel === "stable" ? "Finished releases." : "The latest state of development. Newer, less tested."}
          </span>
        </span>
        <NativeSelect
          size="sm"
          value={info.channel}
          disabled={busy || set.isPending}
          onChange={(e) => set.mutate({ channel: e.target.value as "stable" | "dev", auto: info.auto })}
        >
          <NativeSelectOption value="stable">Stable</NativeSelectOption>
          <NativeSelectOption value="dev">Development</NativeSelectOption>
        </NativeSelect>
      </label>
      <label className="flex items-center justify-between gap-3 text-sm">
        <span className="flex min-w-0 flex-col">
          Look for updates automatically
          <span className="text-muted-foreground">Asks GitHub every few hours. Installing stays your click.</span>
        </span>
        <Switch
          checked={info.auto}
          disabled={busy || set.isPending}
          onCheckedChange={(auto) => set.mutate({ channel: info.channel, auto })}
        />
      </label>
    </section>
  );
}
