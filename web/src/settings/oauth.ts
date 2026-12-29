import { type NewAccount, type OAuthFlow, api } from "../api";

/**
 * Run a browser sign-in: open a tab synchronously (so pop-up blockers allow it), ask the server to
 * start the flow, point the tab at the provider, then wait for the server to finish.
 * Resolves with the account id.
 */
export async function browserSignin(body: { account?: Omit<NewAccount, "password">; relogin?: string }): Promise<string> {
  const tab = window.open("about:blank", "_blank");
  try {
    const { flow, url } = await api.oauthStart(body);
    if (tab) tab.location.href = url;
    else window.open(url, "_blank");
    for (;;) {
      await new Promise((r) => setTimeout(r, 1200));
      const f = await api.oauthFlow(flow);
      if (f.status === "done") return f.account;
      if (f.status === "error") throw new Error(f.message);
      if (tab?.closed) {
        // The person may close the tab after signing in; give the server a moment to finish.
        const last = await new Promise<OAuthFlow>((r) => setTimeout(() => api.oauthFlow(flow).then(r), 2500));
        if (last.status === "done") return last.account;
        if (last.status === "error") throw new Error(last.message);
        throw new Error("The sign-in tab was closed before signing in finished.");
      }
    }
  } catch (e) {
    tab?.close();
    throw e;
  }
}
