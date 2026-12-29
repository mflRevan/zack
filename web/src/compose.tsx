import { useQueryClient } from "@tanstack/react-query";
import { Button, KbdShortcut, NativeSelect, NativeSelectOption, TagsInput, Tooltip, TooltipContent, TooltipTrigger, toast } from "@zonsh/ui";
import { MarkdownEditor, type MarkdownEditorHandle } from "@zonsh/ui/markdown-editor";
import { Marked } from "marked";
import { useEffect, useRef, useState } from "react";
import { type Account, ApiError, type Compose, type Upload, api } from "./api";
import { Boundary } from "./boundary";
import { ChevronUpIcon, CloseIcon, MaximiseIcon, MinusIcon, RestoreIcon, SendIcon, Trash2Icon } from "./icons";
import { fromPlain, toPlain } from "./mailtext";
import { sendLater } from "./outgoing";
import { type ComposeInit, useAccounts } from "./state";

export interface ComposeWin {
  key: string;
  init: ComposeInit;
}

const EMAIL = /^[^\s@<>]+@[^\s@<>]+\.[^\s@<>]+$/;
const valid = (t: string) => EMAIL.test(t.replace(/^.*<(.+)>$/, "$1").trim());
const SIG = "\n\n-- \n";
/** The signature block for `sig` in a body; the editor may have rewritten its spaces and escapes. */
const sigBlock = (sig: string) =>
  new RegExp(
    `\\n\\n-- ?\\n${sig
      .trim()
      .split(/\s*\n/)
      .map((l) => l.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
      .join("\\s*\\n")}`,
  );

// Line breaks count, as in the editor: without `breaks` signatures and quoted headers run together.
const md = new Marked({ gfm: true, breaks: true });
/** An image the mail text would load: only the person's own signature may bring one. */
function livesOutside(body: string, signature: string) {
  let live = false;
  md.walkTokens(md.lexer(body), (t) => {
    if ((t.type === "image" && !signature.includes(t.raw)) || t.type === "html") live = true;
  });
  return live;
}
/** A saved draft as composer markdown. Agents write drafts from mail they read, so nothing in one
 *  may load from outside; if the parser still sees an image or a tag, all of them become text. */
function draftBody(text: string, signature: string) {
  const body = fromPlain(text, signature);
  return livesOutside(body, signature) ? body.replace(/!(?=\[)/g, "!\\").replace(/</g, "&lt;") : body;
}

/** Up to three compose windows, docked bottom-right like Gmail's; each can float, resize,
 *  minimise to a bar or take the full screen, and stays open while you move around. On a phone
 *  each fills the screen, or waits as a bar at the bottom. */
export default function ComposeDock({ windows, narrow, onClose }: { windows: ComposeWin[]; narrow: boolean; onClose: (key: string) => void }) {
  // The window used last is on top of the others.
  const [front, setFront] = useState<string | null>(null);
  return (
    <>
      {windows.map((w, i) => (
        <ComposeWindow
          key={w.key}
          init={w.init}
          slot={windows.length - 1 - i}
          narrow={narrow}
          front={w.key === front}
          onFront={() => setFront(w.key)}
          onClose={() => onClose(w.key)}
        />
      ))}
    </>
  );
}

type Mode = "normal" | "min" | "max";
const W0 = 560;
const H0 = 600;
const GAP = 14;
const MARGIN = 18;
const BAR = 44;

interface WindowProps {
  init: ComposeInit;
  slot: number;
  narrow: boolean;
  front: boolean;
  onFront: () => void;
  onClose: () => void;
}

/** What a message consists of, as edited. */
interface Content {
  c: Compose;
  files: File[];
  /** Attachments the draft had when it was opened. */
  kept: Upload[];
}

function ComposeWindow({ init, slot, narrow, front, onFront, onClose }: WindowProps) {
  const qc = useQueryClient();
  const accounts = useAccounts().data ?? [];
  const own = new Set(accounts.map((a) => a.email.toLowerCase()));
  const [chosenMode, setMode] = useState<Mode>("normal");
  const mode: Mode = narrow && chosenMode === "max" ? "normal" : chosenMode;
  const [size, setSize] = useState({ w: W0, h: H0 });
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null); // null = docked
  const [saved, setSaved] = useState<"idle" | "saving" | "saved" | "failed">(init.draftId ? "saved" : "idle");
  // Closing or sending: waiting for uploads or for the save.
  const [phase, setPhase] = useState<null | "uploading" | "saving">(null);
  const [uploadingNow, setUploadingNow] = useState(0);

  const firstAccount = init.account ?? accounts[0]?.id ?? "";
  const sigOf = (id: string) => accounts.find((a) => a.id === id)?.signature ?? "";
  const [content, setContent] = useState<Content>(() => {
    const sig = sigOf(firstAccount);
    const body = init.body ?? "";
    return {
      c: {
        account: firstAccount,
        to: init.to ?? [],
        cc: (init.cc ?? []).filter((e) => !own.has(e.toLowerCase())),
        bcc: init.bcc ?? [],
        subject: init.subject ?? "",
        // New messages get the signature; replies put it above the quote.
        body: init.draftId ? (init.markdown ? body : draftBody(body, sig)) : sig ? `${SIG}${sig}${body}` : body,
        reply_to_id: init.reply_to_id,
        forward_id: init.forward_id,
        attachments: [],
      },
      files: [],
      kept: init.attachments ?? [],
    };
  });
  const { c, files, kept } = content;
  // The newest content, for saves that start later than the render that asked for them.
  const latest = useRef(content);
  const update = (fn: (p: Content) => Content) => {
    latest.current = fn(latest.current);
    setContent(latest.current);
  };
  const [showCc, setShowCc] = useState(c.cc.length > 0);
  const [showBcc, setShowBcc] = useState(c.bcc.length > 0);
  const set = <K extends keyof Compose>(k: K, v: Compose[K]) => update((p) => ({ ...p, c: { ...p.c, [k]: v } }));

  // Switching sender swaps the signature block.
  const switchAccount = (id: string) =>
    update((p) => {
      const old = sigOf(p.c.account);
      const next = sigOf(id);
      let { body } = p.c;
      const block = old ? sigBlock(old) : null;
      if (block?.test(body)) body = body.replace(block, () => (next ? `${SIG}${next}` : ""));
      else if (next && !/\n-- ?\n/.test(body)) {
        // Above the quote, where a reply starts with it too.
        const quote = body.search(/\n\n(?:-{10} Forwarded message|[^\n]+\n\n?> )/);
        const at = quote < 0 ? body.length : quote;
        body = `${body.slice(0, at)}${SIG}${next}${body.slice(at)}`;
      }
      return { ...p, c: { ...p.c, account: id, body } };
    });

  // Attachments upload as they are added; the draft refers to them.
  const uploaded = useRef(new Map<File, Upload>());
  const uploading = useRef(new Map<File, Promise<boolean>>());
  const onFiles = (next: File[]) => {
    update((p) => ({ ...p, files: next }));
    for (const f of next) {
      if (uploaded.current.has(f) || uploading.current.has(f)) continue;
      const job = api.upload(f).then(
        (u) => {
          uploaded.current.set(f, u);
          return true;
        },
        (e: Error) => {
          // Removed meanwhile: nothing is missing.
          if (!latest.current.files.includes(f)) return true;
          toast.error(`Couldn't attach ${f.name}.`, { description: e.message });
          update((p) => ({ ...p, files: p.files.filter((x) => x !== f) }));
          return false;
        },
      );
      uploading.current.set(f, job);
      void job.finally(() => {
        uploading.current.delete(f);
        setUploadingNow(uploading.current.size);
      });
    }
    setUploadingNow(uploading.current.size);
  };
  /** Wait for the files still on their way; false if one of them failed. */
  const uploadsDone = async () => {
    let ok = true;
    while (uploading.current.size) ok = (await Promise.all(uploading.current.values())).every(Boolean) && ok;
    return ok;
  };

  /** The message as the server keeps it: the text as written, and its HTML. */
  const payload = (): Compose => {
    const p = latest.current;
    return {
      ...p.c,
      body: toPlain(p.c.body),
      html: p.c.body.trim() ? (md.parse(p.c.body, { async: false }) as string) : undefined,
      attachments: [...p.kept, ...p.files.map((f) => uploaded.current.get(f)).filter((u): u is Upload => !!u)],
    };
  };

  const draft = useRef(init.draftId);
  // What the server has; at first, what the window opened with.
  const stored = useRef<string | null>(null);
  stored.current ??= JSON.stringify(payload());
  const changed = () => JSON.stringify(payload()) !== stored.current;
  // The editor writes the text its own way (blank lines, spaces) as soon as it opens. That is no
  // change of the person's: until they touch the window it moves the starting point instead.
  const touched = useRef(false);
  const touch = () => void (touched.current = true);
  const onBody = (body: string) => {
    const untouched = !touched.current && !changed();
    set("body", body);
    if (untouched) stored.current = JSON.stringify(payload());
  };

  const discarded = useRef(false);

  // One save at a time, each with the content of the moment it starts: two at once would make two
  // drafts. Resolves with the draft's id, rejects if the content isn't on the server.
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const save = (): Promise<number> => {
    const run = queue.current
      .catch(() => {})
      .then(async () => {
        if (discarded.current) throw new Error("The message was discarded.");
        if (draft.current !== undefined && !changed()) return draft.current;
        const body = payload();
        setSaved("saving");
        try {
          if (draft.current === undefined) draft.current = (await api.createDraft(body)).id;
          else
            await api.updateDraft(draft.current, body).catch(async (e) => {
              // Deleted elsewhere while it was open here: what's written here still counts.
              if (!(e instanceof ApiError && e.status === 404)) throw e;
              draft.current = (await api.createDraft(body)).id;
            });
        } catch (e) {
          setSaved("failed");
          throw e;
        }
        stored.current = JSON.stringify(body);
        setSaved("saved");
        qc.invalidateQueries({ queryKey: ["drafts"] });
        return draft.current;
      });
    queue.current = run;
    return run;
  };

  // Autosave to the Outbox a moment after typing stops. A failure shows in the header.
  useEffect(() => {
    if (!changed()) return;
    const t = setTimeout(() => void save().catch(() => {}), 1200);
    return () => clearTimeout(t);
  }, [content, uploadingNow]); // eslint-disable-line react-hooks/exhaustive-deps

  // A reply is written above the quote: the caret starts there (the editor's autoFocus goes to the end).
  const editor = useRef<MarkdownEditorHandle>(null);
  useEffect(() => {
    if (!latest.current.c.to.length) return;
    const t = setTimeout(() => {
      const e = editor.current?.editor;
      if (e && !e.isDestroyed) e.commands.focus("start");
    }, 0);
    return () => clearTimeout(t);
  }, []);

  const recipients = c.to.concat(c.cc, c.bcc);
  const ready = !!c.account && recipients.length > 0 && recipients.every(valid);

  /** Everything on the server, files included, or null with the reason shown and the window open. */
  const finish = async (failure: string): Promise<number | null> => {
    try {
      setPhase("uploading");
      if (!(await uploadsDone())) return null; // Said by the upload.
      setPhase("saving");
      let id = await save();
      while (changed()) id = await save(); // Typed while it was saving.
      return id;
    } catch (e) {
      if (!discarded.current) toast.error(failure, { description: (e as Error).message });
      return null;
    } finally {
      setPhase(null);
      busy.current = false;
    }
  };
  const busy = useRef(false); // Not state: a second Ctrl+Enter comes before the next render.

  const send = async () => {
    if (!ready || busy.current) return;
    busy.current = true;
    const id = await finish("Couldn't save the message, so it wasn't sent.");
    if (id === null || discarded.current) return;
    busy.current = true;
    const reopen: ComposeInit = { ...payload(), body: latest.current.c.body, markdown: true, draftId: id };
    sendLater(id, {
      onUndo: () => window.dispatchEvent(new CustomEvent("zack:compose", { detail: reopen })),
      onDone: () => qc.invalidateQueries({ queryKey: ["drafts"] }),
    });
    onClose();
  };

  const discard = async () => {
    if (discarded.current) return;
    discarded.current = true;
    await queue.current.catch(() => {}); // A save under way would bring the draft back.
    try {
      if (draft.current !== undefined) await api.deleteDraft(draft.current);
    } catch (e) {
      if (!(e instanceof ApiError && e.status === 404)) {
        discarded.current = false;
        toast.error("Couldn't discard the draft.", { description: (e as Error).message });
        return;
      }
    }
    qc.invalidateQueries({ queryKey: ["drafts"] });
    onClose();
  };

  const close = async () => {
    if (busy.current) return;
    // Opened and left as it was: nothing to keep.
    if (draft.current === undefined && !changed() && !files.length) return onClose();
    busy.current = true;
    if ((await finish("Couldn't save the message, so it stays open.")) === null) return;
    toast("Saved to the Outbox.");
    onClose();
  };

  // A new window opens on top.
  useEffect(onFront, []); // eslint-disable-line react-hooks/exhaustive-deps

  // Dragging the header floats the window; the corner handle resizes it.
  const startMove = (e: React.PointerEvent) => {
    if (narrow || mode !== "normal" || (e.target as HTMLElement).closest("button")) return;
    const el = (e.currentTarget as HTMLElement).closest("[data-compose]") as HTMLElement;
    const r = el.getBoundingClientRect();
    const dx = e.clientX - r.left;
    const dy = e.clientY - r.top;
    const move = (ev: PointerEvent) =>
      setPos({
        x: Math.min(Math.max(0, ev.clientX - dx), window.innerWidth - 120),
        y: Math.min(Math.max(0, ev.clientY - dy), window.innerHeight - 44),
      });
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };
  const startResize = (e: React.PointerEvent) => {
    e.preventDefault();
    const sx = e.clientX;
    const sy = e.clientY;
    const { width: w, height: h } = (e.currentTarget as HTMLElement).closest("[data-compose]")!.getBoundingClientRect();
    const docked = pos === null;
    const move = (ev: PointerEvent) => {
      // Docked windows grow up and left (their corner handle is top-left); floating ones down and right.
      const ddx = docked ? sx - ev.clientX : ev.clientX - sx;
      const ddy = docked ? sy - ev.clientY : ev.clientY - sy;
      setSize({ w: Math.max(400, Math.min(w + ddx, window.innerWidth - 40)), h: Math.max(320, Math.min(h + ddy, window.innerHeight - 40)) });
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };

  const title = c.subject.trim() || (c.reply_to_id ? "Reply" : c.forward_id ? "Forward" : "New message");
  // Kept on screen when the browser is smaller than the window, or than all docked ones in a row.
  const width = `min(${size.w}px, 100vw - ${2 * MARGIN}px)`;
  const height = `min(${size.h}px, 100dvh - ${2 * MARGIN}px)`;
  const style: React.CSSProperties =
    mode === "min"
      ? narrow
        ? { insetInline: 0, bottom: slot * BAR, height: BAR }
        : { right: MARGIN + slot * (280 + GAP), bottom: 0, width: 280, height: BAR }
      : narrow
        ? { inset: 0 }
        : mode === "max"
          ? { inset: "4vh 6vw" }
          : pos
            ? { left: `min(${pos.x}px, 100vw - 120px)`, top: `min(${pos.y}px, 100dvh - ${BAR}px)`, width, height }
            : { right: `max(${MARGIN}px, min(${MARGIN + slot * (size.w + GAP)}px, 100vw - ${size.w + MARGIN}px))`, bottom: MARGIN, width, height };
  const layer = mode === "min" ? "z-40" : front || mode === "max" ? "z-50" : "z-[45]";
  const shape = mode === "min" ? "rounded-b-none" : narrow ? "rounded-none border-0" : "";
  const floating = !narrow && mode === "normal";

  return (
    <>
      {mode === "max" && <div className="fixed inset-0 z-[45] bg-black/40 backdrop-blur-[2px]" onClick={() => setMode("normal")} aria-hidden />}
      <section
        data-compose
        role="dialog"
        aria-label={title}
        style={style}
        className={`surface-card fixed flex flex-col overflow-hidden bg-popover! p-0! shadow-2xl ${layer} ${shape}`}
        onPointerDownCapture={() => (touch(), onFront())}
        onFocusCapture={onFront}
        onKeyDownCapture={touch}
        onBeforeInputCapture={touch}
        onPasteCapture={touch}
        onDropCapture={touch}
        onKeyDown={(e) => {
          if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
            e.preventDefault();
            void send();
          }
          if (e.key === "Escape" && mode === "max") setMode("normal");
        }}
      >
        {floating && (
          // Docked windows grow from the top left, floating ones from the bottom right.
          <span
            onPointerDown={startResize}
            className={`absolute z-10 size-5 cursor-nwse-resize touch-none ${
              pos
                ? "right-0 bottom-0 after:absolute after:right-2 after:bottom-2 after:size-2 after:rounded-br-[5px] after:border-r-2 after:border-b-2 after:border-foreground/25"
                : "top-0 left-0"
            }`}
            aria-hidden
            data-resize
          />
        )}
        <header
          onPointerDown={startMove}
          onDoubleClick={(e) => !narrow && !(e.target as HTMLElement).closest("button") && setMode(mode === "max" ? "normal" : "max")}
          onClick={() => narrow && mode === "min" && setMode("normal")}
          className={`flex h-11 shrink-0 items-center gap-2 border-b border-border/60 ps-4 pe-1.5 select-none ${floating ? "cursor-grab touch-none active:cursor-grabbing" : ""}`}
        >
          <span className="min-w-0 flex-1 truncate text-sm font-medium">{title}</span>
          <span className={`shrink-0 font-mono text-[11px] ${saved === "failed" ? "text-destructive" : "text-muted-foreground"}`}>
            {{ idle: "", saving: "Saving…", saved: "Saved", failed: "Not saved" }[saved]}
          </span>
          <WinButton
            label={mode === "min" ? "Restore" : "Minimise"}
            onClick={(e) => {
              e.stopPropagation(); // The bar restores on a tap, too.
              setMode(mode === "min" ? "normal" : "min");
            }}
          >
            {mode === "min" ? <ChevronUpIcon /> : <MinusIcon />}
          </WinButton>
          {!narrow && (
            <WinButton label={mode === "max" ? "Exit full screen" : "Full screen"} onClick={() => setMode(mode === "max" ? "normal" : "max")}>
              {mode === "max" ? <RestoreIcon /> : <MaximiseIcon />}
            </WinButton>
          )}
          <WinButton label="Close (keeps a draft)" onClick={(e) => (e.stopPropagation(), void close())}>
            <CloseIcon />
          </WinButton>
        </header>

        {mode !== "min" && (
          <>
            <div className="flex shrink-0 flex-col border-b border-border/60 text-sm">
              {accounts.length > 1 && (
                <Row label="From">
                  <NativeSelect size="sm" wrapperClassName="flex-1" className="border-0 bg-transparent shadow-none" value={c.account} onChange={(e) => switchAccount(e.target.value)}>
                    {accounts.map((a: Account) => (
                      <NativeSelectOption key={a.id} value={a.id}>
                        {a.name ? `${a.name} <${a.email}>` : a.email}
                        {a.label ? ` · ${a.label}` : ""}
                      </NativeSelectOption>
                    ))}
                  </NativeSelect>
                </Row>
              )}
              <Row label="To">
                <TagsInput
                  size="sm"
                  className="min-w-0 flex-1 border-0 bg-transparent shadow-none"
                  value={c.to}
                  onValueChange={(v) => set("to", v)}
                  validate={valid}
                  placeholder="Recipients"
                  autoFocus={!c.to.length}
                />
                <span className="flex shrink-0 gap-1 pe-2">
                  {!showCc && <Toggle onClick={() => setShowCc(true)}>Cc</Toggle>}
                  {!showBcc && <Toggle onClick={() => setShowBcc(true)}>Bcc</Toggle>}
                </span>
              </Row>
              {showCc && (
                <Row label="Cc">
                  <TagsInput size="sm" className="min-w-0 flex-1 border-0 bg-transparent shadow-none" value={c.cc} onValueChange={(v) => set("cc", v)} validate={valid} />
                </Row>
              )}
              {showBcc && (
                <Row label="Bcc">
                  <TagsInput size="sm" className="min-w-0 flex-1 border-0 bg-transparent shadow-none" value={c.bcc} onValueChange={(v) => set("bcc", v)} validate={valid} />
                </Row>
              )}
              <Row label="Subject">
                <input
                  value={c.subject}
                  onChange={(e) => set("subject", e.target.value)}
                  className="h-9 min-w-0 flex-1 bg-transparent pe-3 text-sm outline-none placeholder:text-muted-foreground"
                  placeholder="Subject"
                  aria-label="Subject"
                />
              </Row>
            </div>

            <div className="flex min-h-0 flex-1 flex-col px-3 pt-2 [&_.markdown-editor-scroll]:flex-1! [&_.markdown-editor-scroll]:max-h-none! [&_[data-slot=markdown-editor]]:min-h-0 [&_[data-slot=markdown-editor]]:flex-1 [&_[data-slot=markdown-editor]]:border-0 [&_[data-slot=markdown-editor]]:bg-transparent [&_[data-slot=markdown-editor]]:shadow-none">
              <Boundary
                retries={2}
                fallback={() => (
                  <textarea
                    value={c.body}
                    onChange={(e) => set("body", e.target.value)}
                    className="min-h-[50vh] w-full flex-1 resize-none bg-transparent p-2 text-sm leading-relaxed outline-none"
                    placeholder="Write your message — markdown works"
                    aria-label="Message"
                  />
                )}
              >
              <MarkdownEditor
                value={c.body}
                onValueChange={onBody}
                files={files}
                onFilesChange={onFiles}
                maxSize={25 * 1024 * 1024}
                onFileReject={() => toast.error("Attachments can be up to 25 MB each.")}
                toolbar="bottom"
                minRows={6}
                maxRows={400}
                placeholder="Write your message — markdown works"
                aria-label="Message"
                ref={editor}
              />
              </Boundary>
              {kept.length > 0 && (
                <ul className="m-0 mt-2 flex list-none flex-wrap gap-2 p-0">
                  {kept.map((u) => (
                    <li key={u.id} className="material-row flex items-center gap-2 rounded-[7px] px-2 py-1 text-xs">
                      {u.name}
                      <button type="button" aria-label={`Remove ${u.name}`} onClick={() => update((p) => ({ ...p, kept: p.kept.filter((x) => x.id !== u.id) }))}>
                        <CloseIcon className="size-3" />
                      </button>
                    </li>
                  ))}
                </ul>
              )}
              {c.forward_id !== undefined && (
                <p className="m-0 mt-2 text-xs text-muted-foreground">
                  The original attachments are included.{" "}
                  <button type="button" className="underline" onClick={() => set("forward_id", undefined)}>
                    Leave them out
                  </button>
                </p>
              )}
            </div>

            <footer className={`flex shrink-0 items-center gap-2 border-t border-border/60 py-2.5 ps-3 ${floating && pos ? "pe-7" : "pe-3"}`}>
              <Button className="lit" size="sm" disabled={!ready || phase !== null} loading={phase !== null} onClick={() => void send()}>
                <SendIcon />
                {phase === "uploading" ? "Attaching files…" : phase === "saving" ? "Saving…" : "Send"}
                {!phase && <KbdShortcut keys={["mod", "Enter"]} />}
              </Button>
              {uploadingNow > 0 && !phase && (
                <span className="text-xs text-muted-foreground" role="status">
                  Attaching {uploadingNow} {uploadingNow === 1 ? "file" : "files"}…
                </span>
              )}
              <span className="flex-1" />
              <WinButton label="Discard draft" onClick={() => void discard()}>
                <Trash2Icon />
              </WinButton>
            </footer>
          </>
        )}
      </section>
    </>
  );
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex min-h-9 items-center border-b border-border/40 ps-4 last:border-b-0">
      <span className="w-14 shrink-0 text-xs text-muted-foreground">{label}</span>
      {children}
    </div>
  );
}

function Toggle({ onClick, children }: { onClick: () => void; children: React.ReactNode }) {
  return (
    <button type="button" onClick={onClick} className="rounded-[6px] px-1.5 py-0.5 text-xs text-muted-foreground hover:bg-foreground/[0.05] hover:text-foreground">
      {children}
    </button>
  );
}

function WinButton({ label, onClick, children }: { label: string; onClick: React.MouseEventHandler; children: React.ReactNode }) {
  return (
    <Tooltip>
      <TooltipTrigger render={<Button variant="ghost" size="icon-sm" className="lit-ghost" aria-label={label} onClick={onClick} />}>{children}</TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
