import { Button, Separator, Tag, ThemeScope, ToggleGroup, ToggleGroupItem, useTheme } from "@zonsh/ui";
import { MonitorIcon, MoonIcon, PenLineIcon, SunIcon } from "../icons";
import { useLook } from "../look";
import { type Look, looks } from "../looks";
import { Wordmark } from "../logo";
import { SectionHeader } from "./parts";

/** Colour scheme and the 15 looks, each previewed live in its own look. */
export function Appearance() {
  const { look, setLook } = useLook();
  const { theme, setTheme } = useTheme();
  return (
    <div className="flex flex-col gap-6">
      <SectionHeader title="Appearance" description="Every style works in light and dark. Changes apply at once and stay on this device." />
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div>
          <div className="text-sm font-medium">Colour scheme</div>
          <div className="text-xs text-muted-foreground">System follows your device.</div>
        </div>
        <ToggleGroup aria-label="Colour scheme" value={[theme]} onValueChange={(v) => v[0] && setTheme(v[0] as typeof theme)}>
          <ToggleGroupItem value="system">
            <MonitorIcon />
            System
          </ToggleGroupItem>
          <ToggleGroupItem value="light">
            <SunIcon />
            Light
          </ToggleGroupItem>
          <ToggleGroupItem value="dark">
            <MoonIcon />
            Dark
          </ToggleGroupItem>
        </ToggleGroup>
      </div>
      <Separator />
      <div>
        <div className="text-sm font-medium">Style</div>
        <div className="text-xs text-muted-foreground">Shape, material, light and spacing. All fifteen stay available.</div>
      </div>
      <div role="radiogroup" aria-label="Style" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        {looks.map((l) => (
          <LookCard key={l.id} l={l} current={l.id === look.id} onPick={() => setLook(l.id)} />
        ))}
      </div>
    </div>
  );
}

function LookCard({ l, current, onPick }: { l: Look; current: boolean; onPick: () => void }) {
  return (
    <div
      role="radio"
      aria-checked={current}
      tabIndex={0}
      onClick={onPick}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onPick();
        }
      }}
      className={`flex cursor-pointer flex-col gap-2.5 rounded-[calc(var(--radius-card)*0.8)] p-2 transition-colors duration-150 ${
        current ? "bg-foreground/[0.05] shadow-[0_0_0_2px_var(--control-focus)]" : "hover:bg-foreground/[0.03]"
      }`}
    >
      <ThemeScope
        preset={l.preset}
        design={l.design}
        data-look={l.id}
        inert
        className="overflow-hidden rounded-[calc(var(--radius-card)*0.6)] border border-border/60"
      >
        <Mini l={l} />
      </ThemeScope>
      <div className="flex flex-col gap-0.5 px-1 pb-1">
        <div className="flex items-center gap-2">
          <span className="font-heading text-lg leading-tight font-light">{l.name}</span>
          {current && <Tag variant="muted">Current</Tag>}
        </div>
        <p className="m-0 text-xs leading-snug text-muted-foreground">{l.description}</p>
      </div>
    </div>
  );
}

/** A miniature of the app in a look: sidebar, top bar, three rows (one selected), Compose. */
function Mini({ l }: { l: Look }) {
  return (
    <div className="flex h-40 text-[11px]">
      <div data-slot="sidebar" data-side="left" className="flex w-[30%] shrink-0 flex-col gap-1 border-e border-border/50 p-2">
        <Wordmark height={9} className="mb-1.5 ms-0.5 mt-0.5" />
        {["Inbox", "Flagged", "Outbox", "Sent"].map((n, i) => (
          <span key={n} className={`truncate rounded-[6px] px-1.5 py-0.5 ${i === 0 ? "material-row bg-foreground/[0.06]" : "text-muted-foreground"}`}>
            {n}
          </span>
        ))}
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="z-header flex items-center justify-between border-b border-border/50" style={{ minHeight: 34, paddingInline: 8 }}>
          <span className="font-heading text-sm font-light">Inbox</span>
          <span className="look-glow">
            <Button size="sm" tabIndex={-1} className="lit pointer-events-none">
              <PenLineIcon />
              Compose
            </Button>
            <span className="look-sheen" aria-hidden />
          </span>
        </div>
        {[
          ["Ada Lovelace", "Notes on the engine"],
          ["Grace Hopper", "Re: compiler review"],
          ["Alan Turing", "Lunch on Friday?"],
        ].map(([from, subject], i) => (
          <div
            key={from}
            aria-selected={i === 1}
            className="z-row flex flex-col justify-center border-b border-border/40"
            style={{ height: 38, paddingInline: 10 }}
          >
            <span className={`truncate ${i === 0 ? "font-semibold" : ""}`}>{from}</span>
            <span className="truncate text-muted-foreground">{subject}</span>
          </div>
        ))}
        <span className="sr-only">{l.name} preview</span>
      </div>
    </div>
  );
}
