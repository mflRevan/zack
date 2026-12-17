import { useEffect, useRef } from "react";
import type { AppCtx } from "./state";
import { has, mailboxes, useMailActions } from "./state";

const typing = (t: EventTarget | null) =>
  t instanceof HTMLElement && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName));

/**
 * Keyboard-first, with the bindings people know from Gmail and Superhuman:
 * j/k move, e archive, # delete, s flag, u unread, r/a/f reply/all/forward,
 * c compose, / search, ⌘K palette, g then i/s/o/d for mailboxes.
 */
export function useShortcuts(ctx: AppCtx, extra: { search: () => void; palette: () => void; blocked: boolean }) {
  const { flag, move } = useMailActions();
  const state = useRef({ ctx, extra, flag, move, g: 0 });
  state.current = { ...state.current, ctx, extra, flag, move };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const { ctx, extra, flag, move } = state.current;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        extra.palette();
        return;
      }
      if (extra.blocked || typing(e.target) || e.metaKey || e.ctrlKey || e.altKey) return;
      // Modal dialogs take the keys; compose windows are not modal.
      if (document.querySelector("[role=dialog]:not([data-compose])")) return;

      const list = ctx.visible.current;
      const i = list.findIndex((m) => m.id === ctx.selected);
      const cur = i >= 0 ? list[i] : undefined;
      const step = (d: number) => {
        const n = list[Math.min(list.length - 1, Math.max(0, i + d))];
        if (n) ctx.select(n.id);
      };
      const advance = () => ctx.select(list[i + 1]?.id ?? list[i - 1]?.id ?? null);

      if (state.current.g && Date.now() - state.current.g < 1200) {
        state.current.g = 0;
        const go = { i: mailboxes.inbox, s: mailboxes.sent, o: mailboxes.drafts, d: mailboxes.drafts, f: mailboxes.flagged, a: mailboxes.archive }[e.key];
        if (go) ctx.setView(go);
        return;
      }

      const run: Record<string, () => void> = {
        j: () => step(1),
        ArrowDown: () => step(1),
        k: () => step(-1),
        ArrowUp: () => step(-1),
        Escape: () => ctx.select(null),
        "/": extra.search,
        c: () => ctx.compose(),
        ",": () => ctx.openSettings(),
        g: () => (state.current.g = Date.now()),
        e: () => cur && (advance(), move([cur.id], "archive", "Archived.")),
        "#": () => cur && (advance(), move([cur.id], "trash", "Moved to Trash.")),
        Delete: () => cur && (advance(), move([cur.id], "trash", "Moved to Trash.")),
        s: () => cur && flag([cur.id], "flagged", !has(cur, "flagged")),
        u: () => cur && flag([cur.id], "seen", !has(cur, "seen")),
        r: () => cur && document.querySelector<HTMLButtonElement>('[aria-label="Reply"]')?.click(),
        a: () => cur && document.querySelector<HTMLButtonElement>('[aria-label="Reply all"]')?.click(),
        f: () => cur && document.querySelector<HTMLButtonElement>('[aria-label="Forward"]')?.click(),
      };
      const fn = run[e.key];
      if (fn) {
        e.preventDefault();
        fn();
      }
    };
    const onCompose = (e: Event) => state.current.ctx.compose((e as CustomEvent).detail);
    window.addEventListener("keydown", onKey);
    window.addEventListener("zack:compose", onCompose);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("zack:compose", onCompose);
    };
  }, []);
}
