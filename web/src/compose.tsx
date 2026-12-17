import { useQueryClient } from "@tanstack/react-query";
import { Button, KbdShortcut, NativeSelect, NativeSelectOption, TagsInput, Tooltip, TooltipContent, TooltipTrigger, toast } from "@zonsh/ui";
import { MarkdownEditor } from "@zonsh/ui/markdown-editor";
import { marked } from "marked";
import { useCallback, useEffect, useRef, useState } from "react";
import { type Account, type Compose, type Upload, api } from "./api";
import { CloseIcon, SendIcon, Trash2Icon } from "./icons";
import { Boundary } from "./boundary";
import { type ComposeInit, useAccounts } from "./state";

export interface ComposeWin {
  key: string;
  init: ComposeInit;
}

const EMAIL = /^[^\s@<>]+@[^\s@<>]+\.[^\s@<>]+$/;
const valid = (t: string) => EMAIL.test(t.replace(/^.*<(.+)>$/, "$1").trim());
const SIG = "\n\n-- \n";

/** Up to three compose windows, docked bottom-right like Gmail's; each can float, resize,
 *  minimise to a bar or take the full screen, and stays open while you move around. */
export default function ComposeDock({ windows, onClose }: { windows: ComposeWin[]; onClose: (key: string) => void }) {
  return (
    <>
      {windows.map((w, i) => (
        <ComposeWindow key={w.key} init={w.init} slot={windows.length - 1 - i} onClose={() => onClose(w.key)} />
      ))}
    </>
  );
}

type Mode = "normal" | "min" | "max";
const W0 = 560;
const H0 = 600;
const GAP = 14;
const MARGIN = 18;

function ComposeWindow({ init, slot, onClose }: { init: ComposeInit; slot: number; onClose: () => void }) {
  const qc = useQueryClient();
  const accounts = useAccounts().data ?? [];
  const own = new Set(accounts.map((a) => a.email.toLowerCase()));
  const [mode, setMode] = useState<Mode>("normal");
  const [size, setSize] = useState({ w: W0, h: H0 });
  const [pos, setPos] = useState<{ x: number; y: number } | null>(null); // null = docked
  const [draftId, setDraftId] = useState<number | undefined>(init.draftId);
  const [saved, setSaved] = useState<"idle" | "saving" | "saved">(init.draftId ? "saved" : "idle");
  const [files, setFiles] = useState<File[]>([]);
  const uploads = useRef(new Map<File, Upload>());
  const [kept, setKept] = useState<Upload[]>(init.attachments ?? []); // attachments from an existing draft

  const firstAccount = init.account ?? accounts[0]?.id ?? "";
  const sigOf = (id: string) => accounts.find((a) => a.id === id)?.signature;
  const [c, setC] = useState<Compose>(() => {
    const sig = sigOf(firstAccount);
    const body = init.body ?? "";
    return {
      account: firstAccount,
      to: init.to ?? [],
      cc: (init.cc ?? []).filter((e) => !own.has(e.toLowerCase())),
      bcc: init.bcc ?? [],
      subject: init.subject ?? "",
      // New messages get the signature; replies put it above the quote.
      body: init.draftId || !sig ? body : `${SIG}${sig}${body}`,
      reply_to_id: init.reply_to_id,
      forward_id: init.forward_id,
      attachments: [],
    };
  });
  const [showCc, setShowCc] = useState(c.cc.length > 0);
  const [showBcc, setShowBcc] = useState(c.bcc.length > 0);
  const set = <K extends keyof Compose>(k: K, v: Compose[K]) => setC((p) => ({ ...p, [k]: v }));

  // Switching sender swaps the signature block.
  const switchAccount = (id: string) => {
    setC((p) => {
      const old = sigOf(p.account);
      const next = sigOf(id);
      let body = p.body;
      if (old && body.includes(`${SIG}${old}`)) body = body.replace(`${SIG}${old}`, next ? `${SIG}${next}` : "");
      else if (next && !body.includes(SIG)) body = `${body}${SIG}${next}`;
      return { ...p, account: id, body };
    });
  };

  // Attachments upload as they are added; the draft refers to them.
  const onFiles = useCallback(async (next: File[]) => {
    setFiles(next);
    for (const f of next) {
      if (uploads.current.has(f)) continue;
      try {
        uploads.current.set(f, await api.upload(f));
        setC((p) => ({ ...p }));
      } catch (e) {
        toast.error(`Couldn't attach ${f.name}.`, { description: (e as Error).message });
        setFiles((cur) => cur.filter((x) => x !== f));
      }
    }
  }, []);
  const attachments = (): Upload[] => [...kept, ...files.map((f) => uploads.current.get(f)).filter((u): u is Upload => !!u)];

  const full = (): Compose => ({ ...c, html: c.body.trim() ? (marked.parse(c.body, { async: false }) as string) : undefined, attachments: attachments() });
  const hasContent = c.to.length + c.cc.length + c.bcc.length > 0 || c.subject.trim() !== "" || c.body.replace(SIG, "").trim() !== "" || files.length > 0;

  // Autosave to the Outbox a moment after typing stops.
  const draftRef = useRef(draftId);
  draftRef.current = draftId;
  const saveNow = useCallback(async () => {
    if (!c.account) return draftRef.current;
    setSaved("saving");
    try {
      const body = full();
      const d = draftRef.current ? await api.updateDraft(draftRef.current, body) : await api.createDraft(body);
      setDraftId(d.id);
      draftRef.current = d.id;
      setSaved("saved");
      qc.invalidateQueries({ queryKey: ["drafts"] });
      return d.id;
    } catch {
      setSaved("idle");
      return draftRef.current;
    }
  }, [c, files, kept]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    if (!hasContent) return;
    const t = setTimeout(saveNow, 1200);
    return () => clearTimeout(t);
  }, [c, files, kept]); // eslint-disable-line react-hooks/exhaustive-deps

  const recipients = c.to.concat(c.cc, c.bcc);
  const ready = c.account && recipients.length > 0 && recipients.every(valid);

  const send = async () => {
    if (!ready) return;
    const id = await saveNow();
    if (!id) return toast.error("Couldn't save the message before sending.");
    onClose();
    let undone = false;
    const timer = setTimeout(async () => {
      if (undone) return;
      try {
        await api.sendDraft(id);
        toast.success("Sent.");
      } catch (e) {
        toast.error("Couldn't send it. It's saved in the Outbox.", { description: (e as Error).message });
      } finally {
        qc.invalidateQueries({ queryKey: ["drafts"] });
      }
    }, 5000);
    toast("Sending…", {
      timeout: 5000,
      action: {
        label: "Undo",
        onClick: () => {
          undone = true;
          clearTimeout(timer);
          window.dispatchEvent(new CustomEvent("zack:compose", { detail: { ...full(), draftId: id } }));
        },
      },
    });
  };

  const discard = async () => {
    if (draftRef.current) await api.deleteDraft(draftRef.current).catch(() => {});
    qc.invalidateQueries({ queryKey: ["drafts"] });
    onClose();
  };

  const close = async () => {
    if (hasContent) {
      await saveNow();
      toast("Saved to the Outbox.");
    }
    onClose();
  };

  // Dragging the header floats the window; the corner handle resizes it.
  const startMove = (e: React.PointerEvent) => {
    if (mode !== "normal" || (e.target as HTMLElement).closest("button")) return;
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
    const { w, h } = size;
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
  const style: React.CSSProperties =
    mode === "max"
      ? { inset: "4vh 6vw", width: "auto", height: "auto" }
      : mode === "min"
        ? { right: MARGIN + slot * (280 + GAP), bottom: 0, width: 280, height: 44 }
        : pos
          ? { left: pos.x, top: pos.y, width: size.w, height: size.h }
          : { right: MARGIN + slot * (size.w + GAP), bottom: MARGIN, width: size.w, height: size.h };

  return (
    <>
      {mode === "max" && <div className="fixed inset-0 z-40 bg-black/40 backdrop-blur-[2px]" onClick={() => setMode("normal")} aria-hidden />}
      <section
        data-compose
        role="dialog"
        aria-label={title}
        style={style}
        className={`surface-card fixed z-50 flex flex-col overflow-hidden p-0! shadow-2xl ${mode === "min" ? "rounded-b-none" : ""}`}
        onKeyDown={(e) => {
          if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
            e.preventDefault();
            void send();
          }
          if (e.key === "Escape" && mode === "max") setMode("normal");
        }}
      >
        <header
          onPointerDown={startMove}
          onDoubleClick={() => setMode(mode === "max" ? "normal" : "max")}
          className={`flex h-11 shrink-0 items-center gap-2 border-b border-border/60 ps-4 pe-1.5 select-none ${mode === "normal" ? "cursor-grab active:cursor-grabbing" : ""}`}
        >
          {mode === "normal" && pos === null && (
            <span
              onPointerDown={(e) => {
                e.stopPropagation();
                startResize(e);
              }}
              className="absolute top-0 left-0 size-3 cursor-nwse-resize"
              aria-hidden
            />
          )}
          <span className="min-w-0 flex-1 truncate text-sm font-medium">{title}</span>
          <span className="font-mono text-[11px] text-muted-foreground">{saved === "saving" ? "Saving…" : saved === "saved" ? "Saved" : ""}</span>
          <WinButton label={mode === "min" ? "Restore" : "Minimise"} onClick={() => setMode(mode === "min" ? "normal" : "min")}>
            <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
              {mode === "min" ? <path d="M6 15l6-6 6 6" /> : <path d="M6 12h12" />}
            </svg>
          </WinButton>
          <WinButton label={mode === "max" ? "Exit full screen" : "Full screen"} onClick={() => setMode(mode === "max" ? "normal" : "max")}>
            <svg viewBox="0 0 24 24" className="size-4" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              {mode === "max" ? <path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" /> : <path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" />}
            </svg>
          </WinButton>
          <WinButton label="Close (keeps a draft)" onClick={() => void close()}>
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
                onValueChange={(v) => set("body", v)}
                files={files}
                onFilesChange={(f) => void onFiles(f)}
                maxSize={25 * 1024 * 1024}
                onFileReject={() => toast.error("Attachments can be up to 25 MB each.")}
                toolbar="bottom"
                minRows={6}
                maxRows={400}
                placeholder="Write your message — markdown works"
                aria-label="Message"
                autoFocus={c.to.length > 0}
              />
              </Boundary>
              {kept.length > 0 && (
                <ul className="m-0 mt-2 flex list-none flex-wrap gap-2 p-0">
                  {kept.map((u) => (
                    <li key={u.id} className="material-row flex items-center gap-2 rounded-[7px] px-2 py-1 text-xs">
                      {u.name}
                      <button type="button" aria-label={`Remove ${u.name}`} onClick={() => setKept((k) => k.filter((x) => x.id !== u.id))}>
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

            <footer className="flex shrink-0 items-center gap-2 border-t border-border/60 px-3 py-2.5">
              <Button className="lit" size="sm" disabled={!ready} onClick={() => void send()}>
                <SendIcon />
                Send
                <KbdShortcut keys={["mod", "Enter"]} />
              </Button>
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

function WinButton({ label, onClick, children }: { label: string; onClick: () => void; children: React.ReactNode }) {
  return (
    <Tooltip>
      <TooltipTrigger render={<Button variant="ghost" size="icon-sm" className="lit-ghost" aria-label={label} onClick={onClick} />}>{children}</TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
