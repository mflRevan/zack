import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Button, Field, FieldDescription, FieldLabel, Input, Tag, toast } from "@zonsh/ui";
import { useState } from "react";
import { type OAuthApp, api } from "../api";
import { ArrowUpRightIcon } from "../icons";
import { SectionHeader } from "./parts";

/** The sign-in apps (OAuth clients) that make browser sign-in possible. */
export function Signin() {
  const apps = useQuery({ queryKey: ["oauth-apps"], queryFn: api.oauthApps }).data ?? [];
  return (
    <div className="flex max-w-[680px] flex-col gap-8">
      <SectionHeader
        title="Sign-in"
        description="Browser sign-in lets you connect Gmail and Microsoft accounts without app passwords: you sign in on the provider's own page and zack gets a revocable token. Each provider needs a sign-in app, which you create once in their console. iCloud, Yahoo and Fastmail don't offer this to mail apps; they use app passwords."
      />
      {apps.map((a) => (
        <App key={a.provider} a={a} />
      ))}
    </div>
  );
}

function App({ a }: { a: OAuthApp }) {
  const qc = useQueryClient();
  const [editing, setEditing] = useState(!a.configured);
  const [id, setId] = useState("");
  const [secret, setSecret] = useState("");
  const [busy, setBusy] = useState(false);
  const save = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    try {
      await api.setOauthApp(a.provider, id, a.needs_secret ? secret : undefined);
      setSecret("");
      toast.success(`${a.name} sign-in is ready.`);
      setEditing(false);
      qc.invalidateQueries({ queryKey: ["oauth-apps"] });
    } catch (err) {
      toast.error("Couldn't save it.", { description: (err as Error).message });
    } finally {
      setBusy(false);
    }
  };
  const remove = async () => {
    await api.removeOauthApp(a.provider);
    qc.invalidateQueries({ queryKey: ["oauth-apps"] });
    setEditing(true);
  };
  return (
    <section className="flex flex-col gap-4 border-t border-border/60 pt-6">
      <div className="flex items-center gap-3">
        <span className="font-heading text-xl font-light">{a.name}</span>
        {a.configured ? <Tag tone="success" dot>Ready</Tag> : <Tag variant="muted">Not set up</Tag>}
        <span className="ms-auto flex gap-2">
          {a.configured && !editing && (
            <>
              <Button variant="ghost" size="sm" onClick={remove}>
                Remove
              </Button>
              <Button variant="secondary" size="sm" onClick={() => setEditing(true)}>
                Replace
              </Button>
            </>
          )}
        </span>
      </div>
      {a.configured && !editing && (
        <p className="m-0 truncate font-mono text-xs text-muted-foreground">client {a.client_id}</p>
      )}
      {editing && (
        <>
          <ol className="m-0 flex flex-col gap-1.5 ps-5 text-sm text-foreground-soft">
            {a.steps.map((s) => (
              <li key={s}>{s}</li>
            ))}
          </ol>
          <div>
            <Button variant="secondary" size="sm" render={<a href={a.console_url} target="_blank" rel="noreferrer noopener" />} nativeButton={false}>
              Open the {a.name} console
              <ArrowUpRightIcon />
            </Button>
          </div>
          <form onSubmit={save} className="flex flex-col gap-4">
            <Field>
              <FieldLabel>Client ID</FieldLabel>
              <Input value={id} onValueChange={setId} autoComplete="off" spellCheck={false} />
            </Field>
            {a.needs_secret && (
              <Field>
                <FieldLabel>Client secret</FieldLabel>
                <Input type="password" value={secret} onValueChange={setSecret} autoComplete="off" />
                <FieldDescription>Google gives desktop apps a secret too; it stays in zack's config on this computer.</FieldDescription>
              </Field>
            )}
            <div className="flex gap-3">
              {a.configured && (
                <Button variant="ghost" type="button" onClick={() => setEditing(false)}>
                  Cancel
                </Button>
              )}
              <Button type="submit" className="lit" loading={busy} disabled={!id.trim() || (a.needs_secret && !secret.trim())}>
                Save {a.name} sign-in
              </Button>
            </div>
          </form>
        </>
      )}
    </section>
  );
}
