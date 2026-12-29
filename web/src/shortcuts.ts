import { useEffect, useRef } from "react";
import type { AppCtx } from "./state";
import { has, isFollowup, listsThreads, mailboxes, useMailActions } from "./state";

const typing = (t: EventTarget | null) =>
  t instanceof HTMLElement && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName));

/**
 * Keyboard-first, with the bindings people know from Gmail and Superhuman:
 * j/k move, e archive, # delete, s flag, u unread, r/a/f reply/all/forward,
 * d handled (follow-up lists), c compose, / search, ⌘K palette, g then i/s/o/d for mailboxes.
 */
export function useShortcuts(ctx: AppCtx, extra: { search: () => void; palette: () => void; blocked: boolean }) {
  const actions = useMailActions();
  const state = useRef({ ctx, extra, actions, g: 0 });
  state.current = { ...state.current, ctx, extra, actions };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const { ctx, extra } = state.current;
      const { flag, move, handled } = state.current.actions;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        extra.palette();
        return;
      }
      if (extra.blocked || typing(e.target) || e.metaKey || e.ctrlKey || e.altKey) return;
      // Modal dialogs and open menus take the keys. Compose windows aren't modal, nor are toasts
      // (dialogs by role): "Archived. Undo" must not stop the next J or E.
      if (document.querySelector("[role=menu], [role=alertdialog]:not([data-slot^=toast]), [role=dialog]:not([data-compose], [data-slot^=toast])")) return;

      const inMail = ctx.view.kind === "mail";
      // The Outbox and Agent activity have ids of their own; the last mail list means nothing there.
      const list = inMail ? ctx.visible.current : [];
      const whole = listsThreads(ctx.view, ctx.query);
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

      const press = (label: string) =>
        ctx.selected !== null && document.querySelector<HTMLButtonElement>(`article [aria-label="${label}"]`)?.click();
      const run: Record<string, () => void> = {
        Escape: () => ctx.select(null),
        "/": extra.search,
        c: () => ctx.compose(),
        ",": () => ctx.openSettings(),
        g: () => (state.current.g = Date.now()),
      };
      const toTrash = () => cur && (advance(), move(cur, "trash", "Moved to Trash.", whole));
      const mail: Record<string, () => void> = {
        j: () => step(1),
        ArrowDown: () => step(1),
        k: () => step(-1),
        ArrowUp: () => step(-1),
        e: () => cur && (advance(), move(cur, "archive", "Archived.", whole)),
        "#": toTrash,
        Delete: toTrash,
        s: () => cur && flag([cur.id], "flagged", !has(cur, "flagged")),
        u: () => cur && flag([cur.id], "seen", !has(cur, "seen")),
        d: () => cur && isFollowup(ctx.view) && (advance(), handled(cur.id)),
        r: () => press("Reply"),
        a: () => press("Reply all"),
        f: () => press("Forward"),
      };
      const fn = run[e.key] ?? (inMail ? mail[e.key] : undefined);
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
