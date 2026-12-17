import { useQuery } from "@tanstack/react-query";
import { Button } from "@zonsh/ui";
import { api } from "../api";
import { ArrowUpRightIcon } from "../icons";
import { SectionHeader } from "./parts";

export function About() {
  const s = useQuery({ queryKey: ["status"], queryFn: api.status }).data;
  return (
    <div className="flex max-w-[560px] flex-col gap-6">
      <SectionHeader title="About zack" description="Agent-first, local-first email." />
      <dl className="m-0 grid grid-cols-[10rem_1fr] gap-y-2 text-sm">
        <dt className="text-muted-foreground">Version</dt>
        <dd className="m-0 font-mono">{s?.version ?? "…"}</dd>
        <dt className="text-muted-foreground">Licence</dt>
        <dd className="m-0">MIT or Apache 2.0</dd>
      </dl>
      <div>
        <Button variant="secondary" size="sm" render={<a href="https://github.com/mflRevan/zack" target="_blank" rel="noreferrer noopener" />} nativeButton={false}>
          Source on GitHub
          <ArrowUpRightIcon />
        </Button>
      </div>
    </div>
  );
}
