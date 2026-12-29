import { Button, Input } from "@zonsh/ui";
import { type ReactNode, useEffect, useState } from "react";
import { AUTH_EVENT, api, setToken } from "./api";
import { LockIcon } from "./icons";
import { Wordmark } from "./logo";

/** Shows the app, or a sign-in screen when the server wants an access token (a browser on
 *  another device, reaching zack through a proxy, the local network or as a tailnet user who
 *  isn't on the list). */
export function Gate({ children }: { children: ReactNode }) {
  const [need, setNeed] = useState<string | null>(null);
  useEffect(() => {
    const on = (e: Event) => setNeed((e as CustomEvent<string>).detail || "Sign in to continue.");
    window.addEventListener(AUTH_EVENT, on);
    api.session().catch(() => {});
    return () => window.removeEventListener(AUTH_EVENT, on);
  }, []);
  return need ? <SignIn reason={need} /> : children;
}

function SignIn({ reason: raw }: { reason: string }) {
  const reason = raw.charAt(0).toUpperCase() + raw.slice(1);
  const [value, setValue] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const t = value.trim();
    if (!t) return;
    setBusy(true);
    setError(null);
    setToken(t);
    try {
      await api.session();
      location.reload();
    } catch {
      setError("That token didn't work. Copy it again from the computer running zack.");
      setBusy(false);
    }
  };
  return (
    <main className="grid min-h-dvh place-items-center bg-background p-6 text-foreground">
      <form onSubmit={submit} className="surface-card flex w-full max-w-[26rem] flex-col gap-5 p-8">
        <Wordmark height={22} />
        <div className="flex flex-col gap-2">
          <h1 className="m-0 font-heading text-2xl font-light">Sign in to zack</h1>
          <p className="m-0 text-sm text-muted-foreground">
            {reason.endsWith(".") ? reason : `${reason}.`} On the computer running zack, copy the access token from
            Settings → Remote access, or run <code className="font-mono text-xs">zack remote token</code>.
          </p>
        </div>
        <Input
          type="password"
          autoFocus
          autoComplete="current-password"
          placeholder="Access token"
          aria-label="Access token"
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
        {error && (
          <p role="alert" className="m-0 text-sm text-destructive">
            {error}
          </p>
        )}
        <Button type="submit" className="lit" disabled={busy || !value.trim()}>
          <LockIcon />
          Sign in
        </Button>
      </form>
    </main>
  );
}
