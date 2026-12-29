// Sends and moves wait a few seconds so they can be undone. Their own timer decides, not the
// toast's (which pauses while the pointer is on it): when the time is up the Undo goes away.

import { toast } from "@zonsh/ui";
import { useSyncExternalStore } from "react";
import { api } from "./api";

const DELAY = 5000;

/** A toast with an Undo that works exactly as long as it shows. */
function undoable(title: string, onUndo: () => void) {
  const id = toast(title, { timeout: 0, action: { label: "Undo", onClick: onUndo } });
  return () => toast.dismiss(id);
}

// ------------------------------------------------------------------ sending

interface Send {
  /** Undone, or taken over by the composer or the Outbox. False once the server has it. */
  cancel: () => boolean;
}
const sends = new Map<number, Send>();

/** Stop a send that is still waiting: the draft was reopened, deleted or sent another way. */
export const cancelSend = (draft: number) => sends.get(draft)?.cancel() ?? false;

/** Send a saved draft after the undo delay. */
export function sendLater(draft: number, { onUndo, onDone }: { onUndo: () => void; onDone: () => void }) {
  let handed = false;
  const cancel = () => {
    if (handed) return false;
    clearTimeout(timer);
    dismiss();
    sends.delete(draft);
    return true;
  };
  const timer = setTimeout(async () => {
    handed = true;
    dismiss();
    const id = toast.loading("Sending…");
    try {
      await api.sendDraft(draft);
      toast.update(id, { type: "success", title: "Sent." });
    } catch (e) {
      toast.update(id, { type: "error", title: "Couldn't send it. It's saved in the Outbox.", description: (e as Error).message });
    } finally {
      sends.delete(draft);
      onDone();
    }
  }, DELAY);
  const dismiss = undoable("Sending in a moment…", () => {
    if (cancel()) onUndo();
    else toast("It was already sent.");
  });
  sends.set(draft, { cancel });
}

window.addEventListener("beforeunload", (e) => {
  // The draft stays in the Outbox either way; this is so nobody thinks it went out.
  if (sends.size) e.preventDefault();
});

// ------------------------------------------------------------------ moving

interface Move {
  ids: number[];
  folder: string;
  timer: ReturnType<typeof setTimeout>;
  dismiss: () => void;
}
const moves = new Set<Move>();

// Messages on their way out. Lists leave them out until the server has moved them, so a refetch
// in between doesn't bring them back.
let hidden: ReadonlySet<number> = new Set();
const listeners = new Set<() => void>();
function hide(change: (s: Set<number>) => void) {
  const next = new Set(hidden);
  change(next);
  hidden = next;
  for (const l of listeners) l();
}
export const useLeaving = () =>
  useSyncExternalStore(
    (l) => (listeners.add(l), () => listeners.delete(l)),
    () => hidden,
  );

/** Move messages after the undo delay. `rest` finds the others of the conversation. `settle`
 *  refreshes the lists, whether or not it worked. */
export function moveLater(ids: number[], folder: string, title: string, settle: () => Promise<unknown>, rest?: Promise<number[]>) {
  const job: Move = { ids: [...ids], folder, timer: setTimeout(() => void run(), DELAY), dismiss: () => {} };
  const show = () => hide((s) => job.ids.forEach((id) => s.delete(id)));
  const more = rest
    ?.then((extra) => {
      if (!moves.has(job)) return;
      job.ids = [...new Set([...job.ids, ...extra])];
      hide((s) => job.ids.forEach((id) => s.add(id)));
    })
    .catch(() => {}); // The message itself still moves.
  const run = async () => {
    job.dismiss();
    await more;
    // Undone while waiting for the rest, or already flushed.
    if (!moves.delete(job)) return;
    try {
      await api.move(job.ids, folder);
    } catch (e) {
      toast.error(`Couldn't move ${job.ids.length > 1 ? "the messages" : "the message"}.`, { description: (e as Error).message });
    }
    await settle().catch(() => {});
    show();
  };
  job.dismiss = undoable(title, () => {
    clearTimeout(job.timer);
    job.dismiss();
    if (moves.delete(job)) show();
  });
  moves.add(job);
  hide((s) => job.ids.forEach((id) => s.add(id)));
}

// Closing the tab doesn't undo a move: hand over what is waiting (keepalive outlives the page).
window.addEventListener("pagehide", () => {
  for (const job of moves) {
    clearTimeout(job.timer);
    job.dismiss();
    void api.move(job.ids, job.folder, true).catch(() => {});
  }
  moves.clear();
});
