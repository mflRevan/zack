# Theme editor

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger, Alert, AlertDescription, AlertTitle, Avatar, AvatarGroup, BottomNav, BottomNavItem, Button, ButtonGroup, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Checkbox, CodeBlock, Collapsible, CollapsiblePanel, CollapsibleTrigger, ColorSwatch, CopyButton, cn, Dialog, DialogBody, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Field, FieldDescription, FieldError, FieldLabel, Input, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle, Kbd, KbdShortcut, Label, Menu, MenuContent, MenuItem, MenuSeparator, MenuTrigger, Meter, MoneyInput, NativeSelect, NativeSelectOption, NumberField, Pagination, Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Progress, Radio, RadioGroup, ScrollArea, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Slider, Stat, StatGroup, Switch, Table, TableBody, TableCell, TableHead, TableHeader, TableRow, Tabs, TabsList, TabsPanel, TabsTab, Tag, Textarea, themeFromPreset, Toggle, Toolbar, ToolbarButton, ToolbarSeparator, ToggleGroup, ToggleGroupItem, Tooltip, TooltipContent, TooltipTrigger, Breadcrumb, Rating, Stepper, Timeline, TimelineChange, TimelineComment, TimelineContent, TimelineItem, TimelineTime, TimelineTitle, type ThemeColor, type ThemePreset, type ThemeSettings, type ThemeShape } from "@zonsh/ui";
import { decodeThemePreset, encodeThemePreset, fixThemeContrast, formatThemeColor, normalizeThemePreset, parseThemeColor, THEME_CORNERS, THEME_HEIGHTS, THEME_SELECTORS, themeContrast, themeHeights, themePalette, themeShapeTokens, themeTokenGroups, zonThemePreset, type ThemeToken } from "@zonsh/ui/theme";
import { Calendar } from "@zonsh/ui/calendar";
import { ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@zonsh/ui/chart";
import { ArchiveIcon, CalendarPlusIcon, ChevronDownIcon, CircleAlertIcon, CircleCheckIcon, ClipboardPasteIcon, CoffeeIcon, CopyIcon, DownloadIcon, EllipsisIcon, FlameIcon, Flower2Icon, InboxIcon, InfoIcon, LayoutGridIcon, ListFilterIcon, ListIcon, LockIcon, LockOpenIcon, MailIcon, MoonIcon, OctagonXIcon, PackageIcon, CalendarDaysIcon as BottomNavClassesIcon, HouseIcon as BottomNavShopIcon, UserIcon as BottomNavAccountIcon, PencilIcon, PinIcon, PlusIcon, PrinterIcon, RotateCcwIcon, RulerDimensionLineIcon, SearchIcon, ShuffleIcon, SoupIcon, SunIcon, TriangleAlertIcon, TruckIcon, UserPlusIcon, UtensilsIcon, XIcon, GiftIcon, ImageIcon, MessageSquareIcon, SendIcon, UploadIcon } from "lucide-react";
import { Bar, BarChart, CartesianGrid, Cell, Pie, PieChart, XAxis, YAxis } from "recharts";
import * as React from "react";

type Mode = "light" | "dark";

type Format = "oklch" | "hex";

const specs = themeTokenGroups.flatMap((g) => g.tokens);

const round = (v: number, digits: number) => Number(v.toFixed(digits));

const wrap = (h: number) => ((Math.round(h) % 360) + 360) % 360;

/** A hue difference as a turn of −180° to 180°. */
const turn = (h: number) => ((((Math.round(h) + 180) % 360) + 360) % 360) - 180;

const pick = (min: number, max: number) => min + Math.random() * (max - min);

/* ── Seeds: the three colours a theme starts from ──────────────────────────── */

type Seed = "base" | "theme" | "accent";

const SEEDS: Seed[] = ["base", "theme", "accent"];

const seedInfo: Record<Seed, { label: string; lands: string }> = {
  base: { label: "Background", lands: "Tints the greys: the page, surfaces, edges and text." },
  theme: { label: "Accent", lands: "The primary button, checked controls and the focus outline." },
  accent: { label: "Categories", lands: "The six category tones, in tags and charts." },
};

/** zon's first tone (blue, 250°): an accent seed turns the tones so this one lands on its hue. */
const LEAD_TONE_HUE = 250;

/** The colours a group makes up, shown as a strip in its row: a group is many colours, not one. */
const groupSwatches: Record<Seed, readonly string[]> = {
  base: ["--background", "--control-surface", "--border", "--muted-foreground", "--foreground"],
  theme: ["--primary-fill", "--primary-text", "--control-focus"],
  accent: [
    "--tone-blue",
    "--tone-aqua",
    "--tone-lime",
    "--tone-orange",
    "--tone-magenta",
    "--tone-violet",
    "--success",
    "--warning",
    "--destructive",
  ],
};

/* ── Families: where Shuffle may take each seed ────────────────────────────── */

interface Family {
  id: string;
  label: string;
  /** The hues it covers, in degrees; the end may pass 360. Missing: any hue (a neutral). */
  hues?: readonly [number, number];
  /** The greys' tint it draws for the base seed. */
  tint?: readonly [number, number];
  /** The primary's colour it draws for the theme seed. */
  accent?: readonly [number, number];
  /** The dot beside its name, when the family's hue alone doesn't show it (brown is a dark, quiet orange). */
  dot?: string;
}

const ANY = "any";

/** Well-known colour families, by OKLCH hue. */
const HUED: Family[] = [
  { id: "red", label: "Red", hues: [18, 30] },
  { id: "coral", label: "Coral", hues: [30, 42] },
  { id: "orange", label: "Orange", hues: [44, 58] },
  // Brown is orange made dark and quiet: the primary takes a low chroma, so it reads as wood,
  // leather or coffee, and the greys a warm tint.
  {
    id: "brown",
    label: "Brown",
    hues: [48, 68],
    accent: [0.26, 0.42],
    tint: [0.012, 0.022],
    dot: "oklch(0.48 0.07 58)",
  },
  { id: "amber", label: "Amber", hues: [62, 78] },
  { id: "yellow", label: "Yellow", hues: [86, 102] },
  { id: "lime", label: "Lime", hues: [112, 128] },
  { id: "green", label: "Green", hues: [136, 156] },
  { id: "teal", label: "Teal", hues: [172, 190] },
  { id: "cyan", label: "Cyan", hues: [198, 218] },
  { id: "blue", label: "Blue", hues: [238, 258] },
  { id: "indigo", label: "Indigo", hues: [262, 278] },
  { id: "violet", label: "Violet", hues: [282, 298] },
  { id: "purple", label: "Purple", hues: [302, 318] },
  { id: "pink", label: "Pink", hues: [336, 352] },
  { id: "rose", label: "Rose", hues: [354, 376] },
];

const GREYS: Family[] = [
  { id: "neutral", label: "Neutral", tint: [0, 0.002], accent: [0, 0.06] },
  { id: "stone", label: "Stone", hues: [55, 82], tint: [0.005, 0.014], accent: [0.08, 0.2] },
  { id: "slate", label: "Slate", hues: [235, 262], tint: [0.006, 0.018], accent: [0.1, 0.24] },
];

/**
 * The families each seed offers after Any. The greys only take a light tint, so a base in a
 * colour family is a tinted grey; the accent turns the tones, which always span the circle, so
 * it has no greys.
 */
const families: Record<Seed, Family[]> = {
  base: [...GREYS, ...HUED.filter((f) => !["coral", "yellow", "lime", "cyan", "pink"].includes(f.id))],
  theme: [GREYS[0]!, ...HUED],
  accent: HUED.filter((f) => f.id !== "brown"),
};

type Families = Partial<Record<Seed, string>>;

const familyOf = (seed: Seed, id: string | undefined) => families[seed].find((f) => f.id === id);

const familyHue = (f: Family) => (f.hues ? wrap((f.hues[0] + f.hues[1]) / 2) : 0);

/** The dot beside a family's name. */
const familyDot = (seed: Seed, f: Family) =>
  f.dot ?? `oklch(0.66 ${f.hues ? (f.tint && seed !== "accent" ? 0.05 : 0.16) : 0} ${familyHue(f)})`;

/** A new colour for one seed: inside its family, or anywhere for Any. */
function draw(seed: Seed, family: Family | undefined, s: ThemeSettings): Partial<ThemeSettings> {
  const hue = family?.hues ? wrap(pick(family.hues[0], family.hues[1])) : wrap(pick(0, 360));
  if (seed === "base") {
    const [lo, hi] = family?.tint ?? (family ? [0.012, 0.03] : [0.006, 0.03]);
    return { tintHue: hue, tint: round(pick(lo, hi), 3) };
  }
  if (seed === "theme") {
    const [lo, hi] = family?.accent ?? (family ? [0.5, 1] : [0.35, 1]);
    // With Any, the primary takes the greys' own hue half the time, anywhere on the circle otherwise.
    const h = family || Math.random() >= 0.5 ? hue : s.tintHue;
    return { accentHue: h, accent: round(pick(lo, hi), 2) };
  }
  return { toneShift: turn(hue - LEAD_TONE_HUE), vivid: round(family ? pick(0.85, 1.2) : pick(0.7, 1.3), 2) };
}

/**
 * New settings. The three groups between them hold every colour setting: a kept group stays exactly
 * as it is, the others draw anew from their family, or anywhere. With all three kept nothing moves.
 */
function shuffle(settings: ThemeSettings, kept: ThemePreset["seeds"], picked: Families): ThemeSettings {
  const out = { ...zonThemePreset.settings };
  for (const seed of SEEDS) {
    const keys = seedKeys[seed];
    if (kept[seed]) for (const key of keys) out[key] = settings[key];
    else {
      Object.assign(out, draw(seed, familyOf(seed, picked[seed]), out));
      if (seed === "base") out.ground = round(pick(0, 1), 2);
      if (seed === "accent") out.statusShift = Math.round(pick(-12, 12));
    }
  }
  return out;
}

/** The generator settings each group holds: between them, all of them. */
const seedKeys: Record<Seed, (keyof ThemeSettings)[]> = {
  base: ["tintHue", "tint", "ground"],
  theme: ["accentHue", "accent"],
  accent: ["toneShift", "vivid", "statusShift"],
};

/* ── Export ───────────────────────────────────────────────────────────────── */

/** What the export carries: the code, a palette for each theme, the shape both share, and the
    stylesheet and theme.json file that apply them (themeFromPreset). */

type ThemeValues = ReturnType<typeof themeFromPreset>;

function toPrompt(values: ThemeValues) {
  return `This project uses @zonsh/ui, the zon design system. Keep its components, materials and rules as they are, and apply this theme instead of zon's own: colours for light and dark, and a shape — density and corners — for both.

The theme's preset code is \`${values.code}\`. If the installed @zonsh/ui exports \`themeFromPreset\`, \`themeFromPreset("${values.code}").css\` is the stylesheet for it; otherwise use the values below, which are the same theme.

Each key is a CSS custom property from zon's tokens.css. Put the "light" values on \`${THEME_SELECTORS.light}\`, the "dark" values on \`${THEME_SELECTORS.dark}\` and the "shape" values on \`${THEME_SELECTORS.shape}\`, in the app stylesheet after \`@import "@zonsh/ui/styles.css";\`. Any token not listed keeps zon's value. Never set a height, a padding or a radius on a component by hand: they come from these tokens (--density scales the components' heights, padding, gaps and type), so every control follows the theme.

Keep using the semantic tokens and utilities (bg-background, text-foreground, text-muted-foreground, material-primary, --success, --tone-blue …) rather than literal colours, so the theme reaches every component. Status colours keep their meaning; tones stay categories.

\`\`\`json
${values.json.trimEnd()}
\`\`\`
`;
}

/** The density's name for its default control height. */
function densityName(height: number): string {
  return (
    { 30: "Dense", 34: "Compact", 38: "Default", 42: "Comfortable", 46: "Spacious" }[height] ?? `${height}px`
  );
}

/* ── State, kept in this browser between visits ───────────────────────────── */

interface Saved {
  preset: ThemePreset;
  /** The family each seed draws from on Shuffle; missing is Any. Editor state, not part of the code. */
  families: Families;
}

const STORAGE_KEY = "zon-theme-editor";

const empty: Saved = { preset: zonThemePreset, families: {} };

/** Saved state with only the families that are well formed. */
function clean(preset: ThemePreset, picked: Families = {}): Saved {
  const f: Families = {};
  for (const seed of SEEDS) if (familyOf(seed, picked[seed])) f[seed] = picked[seed];
  return { preset, families: f };
}

function load(): Saved {
  try {
    const raw = typeof localStorage === "undefined" ? null : localStorage.getItem(STORAGE_KEY);
    if (!raw) return empty;
    const saved = JSON.parse(raw) as Partial<Saved> & Partial<ThemePreset>;
    // An earlier editor kept the settings, the pins and the shape at the top level, with the shape
    // free rather than stepped: normalizing moves it onto the nearest steps.
    return clean(normalizeThemePreset(saved.preset ?? saved), saved.families);
  } catch {
    return empty;
  }
}

/* ── The block ────────────────────────────────────────────────────────────── */

/** The width at which the menu and the preview fit side by side (56rem). */
const WIDE = 896;

/** Whether the editor itself (not the window) is wide enough for two columns. */
function useWide(el: HTMLElement | null) {
  const [wide, setWide] = React.useState(true);
  React.useLayoutEffect(() => {
    if (!el) return;
    const measure = () => setWide(el.getBoundingClientRect().width >= WIDE);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [el]);
  return wide;
}

/** How often, at most, a drag restyles the preview: often enough to watch, rarely enough to stay smooth. */
const PREVIEW_INTERVAL = 80;

interface ThemeEditorProps {
  /**
   * The create command for a new app with this theme, in the Use this theme dialog. The docs pass
   * their package-manager command here; without it, a plain `pnpm create` line shows.
   */
  createCommand?: (code: string) => React.ReactNode;
}

/** zon's own theme as a code: the editor is back at zon when it shows this. */
const ZON_CODE = encodeThemePreset(zonThemePreset);

/** Text colours that read below their ratio on the ground they sit on. */
function countFailing(palette: Record<string, ThemeColor>) {
  return specs.filter((s) => {
    const color = palette[s.name];
    const ground = s.on && palette[s.on.token];
    return s.on && color && ground && themeContrast(color, ground) < s.on.min;
  }).length;
}

/** The title, the theme being edited and the way back to zon's own. */
const MenuHeader = React.memo(function MenuHeader({
  isZon,
  mode,
  onMode,
  onReset,
}: {
  isZon: boolean;
  mode: Mode;
  onMode: (mode: Mode) => void;
  onReset: () => void;
}) {
  return (
    <header className="flex flex-col gap-3 border-b border-border px-4 pt-4 pb-3">
      <div className="flex items-center gap-2">
        <h2 className="me-auto font-heading text-xl font-light">Theme editor</h2>
        <Button size="sm" variant="ghost" onClick={onReset} disabled={isZon}>
          <RotateCcwIcon />
          Back to zon
        </Button>
      </div>
      <ToggleGroup
        aria-label="Theme to edit"
        value={[mode]}
        onValueChange={(v: string[]) => v[0] && onMode(v[0] as Mode)}
        className="w-full *:flex-1"
      >
        <ToggleGroupItem value="light" icon={<SunIcon />}>
          Light
        </ToggleGroupItem>
        <ToggleGroupItem value="dark" icon={<MoonIcon />}>
          Dark
        </ToggleGroupItem>
      </ToggleGroup>
    </header>
  );
});

/** The code, opening one, shuffling and using the theme: what you leave the editor with. */
function MenuFooter({
  code,
  pins,
  values,
  onLoad,
  onShuffle,
  onlyChanges,
  onOnlyChanges,
  format,
  onFormat,
  createCommand,
}: {
  createCommand?: (code: string) => React.ReactNode;
  code: string;
  pins: number;
  values: ThemeValues;
  onLoad: (preset: ThemePreset) => void;
  onShuffle: () => void;
  onlyChanges: boolean;
  onOnlyChanges: (value: boolean) => void;
  format: Format;
  onFormat: (format: Format) => void;
}) {
  return (
    <div className="flex flex-col gap-3 border-t border-border p-4">
      <PresetCode code={code} />
      {/* Side by side where both labels fit, else one under the other: "Open preset" is never cut. */}
      <div className="flex flex-wrap gap-2 *:flex-auto">
        <OpenPreset code={code} onLoad={onLoad} />
        <Button variant="secondary" onClick={onShuffle}>
          <ShuffleIcon />
          Shuffle
        </Button>
        <UseThemeDialog
          values={values}
          pins={pins}
          onlyChanges={onlyChanges}
          onOnlyChanges={onOnlyChanges}
          format={format}
          onFormat={onFormat}
          createCommand={createCommand}
        />
      </div>
    </div>
  );
}

/** The one line an app needs for a theme. */
const providerLine = (code: string) => `<ThemeProvider preset="${code}">`;

/** One way to use the theme: what it is and when, then the exact text to copy. */
function UseOption({
  index,
  title,
  copy,
  children,
  code,
  language,
  filename,
  wrap,
  tall,
  custom,
}: {
  index: number;
  title: string;
  /** The copy button's name. */
  copy: string;
  children: React.ReactNode;
  code: string;
  language: string;
  filename?: string;
  wrap?: boolean;
  /** A long text, shown in a box that scrolls. */
  tall?: boolean;
  /** Shown instead of the code block, when the host has its own. */
  custom?: React.ReactNode;
}) {
  return (
    <section aria-label={title} className="flex min-w-0 flex-col gap-2 border-t border-border pt-4">
      <h3 className="flex items-baseline gap-2 text-sm font-medium text-foreground">
        <span className="font-mono text-xs text-muted-foreground tabular-nums">
          {String(index).padStart(2, "0")}
        </span>
        {title}
      </h3>
      <p className="text-sm text-pretty text-muted-foreground @2xl/use:flex-1">{children}</p>
      {custom ?? (
        <CodeBlock
          language={language}
          filename={filename}
          copyable
          labels={{ copy }}
          code={code}
          wrap={wrap}
          className={tall ? "max-h-64" : undefined}
        />
      )}
    </section>
  );
}

/**
 * Three ways side by side on a wide dialog, two then one across, and one under another on a
 * phone; the dialog's own width decides, not the window's.
 */
const useRow =
  "grid gap-x-6 gap-y-5 @2xl/use:grid-cols-2 @2xl/use:[&>:last-child]:col-span-2 @5xl/use:grid-cols-3 @5xl/use:[&>:last-child]:col-span-1";

function UseThemeDialog({
  values,
  pins,
  onlyChanges,
  onOnlyChanges,
  format,
  onFormat,
  createCommand,
}: {
  createCommand?: (code: string) => React.ReactNode;
  values: ThemeValues;
  pins: number;
  onlyChanges: boolean;
  onOnlyChanges: (value: boolean) => void;
  format: Format;
  onFormat: (format: Format) => void;
}) {
  const code = values.code;
  return (
    <Dialog>
      <DialogTrigger render={<Button className="basis-full" />}>
        <DownloadIcon />
        Use this theme
      </DialogTrigger>
      <DialogContent size="xl">
        <DialogHeader>
          <DialogTitle>Use this theme</DialogTitle>
          <DialogDescription>
            The preset code changes as you edit, and each way below carries the theme as it is now. Pick the
            one that fits where it goes.
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="@container/use flex flex-col gap-6">
          <div className={useRow}>
            <UseOption index={1} title="Preset code" copy="Copy preset code" code={code} language="text">
              The whole theme in {code.length} letters and digits
              {pins > 0 && `, 8 of them for each of the ${pins} colours pinned by hand`}. Keep it to come back
              to the theme, or paste it into Open preset.
            </UseOption>
            <UseOption
              index={2}
              title="In a React app"
              copy="Copy provider code"
              code={`import { ThemeProvider } from "@zonsh/ui";\n\n${providerLine(code)}\n  <App />\n</ThemeProvider>`}
              language="tsx"
              filename="app.tsx"
            >
              For an app that already uses @zonsh/ui: wrap it in the provider and every component takes the
              theme.
            </UseOption>
            {/* The docs fill `createCommand` with their package-manager command; a plain pnpm line otherwise. */}
            <UseOption
              index={3}
              title="Start a new app"
              copy="Copy create command"
              custom={createCommand?.(code)}
              code={`pnpm create zon@latest my-app --preset ${code}`}
              language="bash"
            >
              Starts a new project with @zonsh/ui installed and this theme already set.
            </UseOption>
          </div>
          <div className="flex flex-wrap items-center gap-x-6 gap-y-3 border-t border-border pt-4">
            <span className="text-sm text-muted-foreground">For the JSON, CSS and prompt below:</span>
            <Label>
              <Switch checked={onlyChanges} onCheckedChange={onOnlyChanges} />
              Only what changed
            </Label>
            <ToggleGroup
              aria-label="Colour format"
              value={[format]}
              onValueChange={(v: string[]) => v[0] && onFormat(v[0] as Format)}
            >
              <ToggleGroupItem value="oklch">OKLCH</ToggleGroupItem>
              <ToggleGroupItem value="hex">Hex</ToggleGroupItem>
            </ToggleGroup>
          </div>
          <div className={useRow}>
            <UseOption
              index={4}
              title="JSON"
              copy="Copy JSON"
              code={values.json}
              language="json"
              filename="theme.json"
              tall
            >
              theme.json: commit it and give it to the provider (import theme from "./theme.json"). Written
              the same way every time, one token to a line, so a change to the theme reviews as the tokens
              that changed.
            </UseOption>
            <UseOption
              index={5}
              title="CSS"
              copy="Copy CSS"
              code={values.css}
              language="css"
              filename="theme.css"
              tall
            >
              For a stylesheet without the provider, or a server-rendered first paint: paste it after
              @zonsh/ui/styles.css. Tokens it leaves out keep zon's values.
            </UseOption>
            <UseOption
              index={6}
              title="Prompt for an AI"
              copy="Copy prompt"
              code={toPrompt(values)}
              language="markdown"
              filename="prompt.md"
              wrap
              tall
            >
              Hand it to a coding assistant working in your project: it says where each value goes and what to
              leave alone.
            </UseOption>
          </div>
        </DialogBody>
        <DialogFooter>
          <DialogClose render={<Button variant="secondary" />}>Done</DialogClose>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

/* ── The menu ─────────────────────────────────────────────────────────────── */

function Section({
  title,
  children,
  rule = true,
  className,
}: {
  title: string;
  children: React.ReactNode;
  /** A hairline above it, between it and the section before. */
  rule?: boolean;
  className?: string;
}) {
  return (
    <section
      aria-label={title}
      className={cn("flex flex-col gap-4 px-4 pt-5 pb-6", rule && "hairline", className)}
    >
      <h3 className="eyebrow">{title}</h3>
      {children}
    </section>
  );
}

/** A value a row can scrub through: dragged sideways, or stepped with the arrow keys. */
interface Scrub {
  steps: readonly number[];
  value: number;
  onChange: (value: number) => void;
  /** The value in words, announced as it changes. */
  say: (value: number) => string;
}

/** How far the pointer moves before a press becomes a scrub, so a plain click still opens the row. */
const SCRUB_THRESHOLD = 4;

/** How far the pointer moves for each step. */
const SCRUB_STEP = 24;

/**
 * Scrubbing on a row, as on a label in a design app: press and drag sideways and the value steps
 * with the pointer; the arrow keys step it too. A press that moves less than the threshold stays a
 * click.
 */
function useScrub(scrub: Scrub | undefined) {
  const latest = React.useRef(scrub);
  latest.current = scrub;
  const drag = React.useRef<{ id: number; x: number; index: number; moved: boolean } | null>(null);
  const swallowClick = React.useRef(false);
  const [scrubbing, setScrubbing] = React.useState(false);
  const [said, setSaid] = React.useState("");

  const stepTo = (index: number) => {
    const s = latest.current;
    if (!s) return;
    const next = s.steps[Math.min(s.steps.length - 1, Math.max(0, index))]!;
    if (next === s.value) return;
    s.onChange(next);
    setSaid(s.say(next));
  };
  const indexOf = () => {
    const s = latest.current!;
    const i = s.steps.indexOf(s.value);
    return i < 0 ? 0 : i;
  };

  if (!scrub) return { scrubbing: false, said: "", props: {} };
  const props: React.HTMLAttributes<HTMLElement> = {
    onPointerDown(event) {
      if (event.button !== 0) return;
      drag.current = { id: event.pointerId, x: event.clientX, index: indexOf(), moved: false };
    },
    onPointerMove(event) {
      const d = drag.current;
      if (!d || d.id !== event.pointerId) return;
      const rtl = getComputedStyle(event.currentTarget).direction === "rtl";
      const dx = (event.clientX - d.x) * (rtl ? -1 : 1);
      if (!d.moved) {
        if (Math.abs(dx) < SCRUB_THRESHOLD) return;
        d.moved = true;
        d.x += Math.sign(dx) * SCRUB_THRESHOLD;
        event.currentTarget.setPointerCapture(event.pointerId);
        setScrubbing(true);
      }
      stepTo(d.index + Math.trunc(((event.clientX - d.x) * (rtl ? -1 : 1)) / SCRUB_STEP));
    },
    onPointerUp(event) {
      if (drag.current?.moved) {
        swallowClick.current = true;
        setScrubbing(false);
        // A click follows a pointerup on the same element; if none does, forget it.
        window.setTimeout(() => (swallowClick.current = false), 0);
      }
      drag.current = null;
      if (event.currentTarget.hasPointerCapture(event.pointerId))
        event.currentTarget.releasePointerCapture(event.pointerId);
    },
    onPointerCancel() {
      drag.current = null;
      setScrubbing(false);
    },
    onClickCapture(event) {
      // The click that ends a scrub does not open the popover.
      if (!swallowClick.current) return;
      swallowClick.current = false;
      event.preventDefault();
      event.stopPropagation();
    },
    onKeyDown(event) {
      const rtl = getComputedStyle(event.currentTarget).direction === "rtl";
      const by =
        event.key === "ArrowUp" || event.key === (rtl ? "ArrowLeft" : "ArrowRight")
          ? 1
          : event.key === "ArrowDown" || event.key === (rtl ? "ArrowRight" : "ArrowLeft")
            ? -1
            : 0;
      if (by) stepTo(indexOf() + by);
      else if (event.key === "Home") stepTo(0);
      else if (event.key === "End") stepTo(Infinity);
      else return;
      event.preventDefault();
    },
  };
  return { scrubbing, said, props };
}

/**
 * One setting as a compact row: its name, its value under it and a picture of it at the end.
 * Pressing it opens a popover with the control; with `scrub`, dragging along it or the arrow keys
 * change the value in place.
 */
function SettingRow({
  label,
  value,
  visual,
  wide,
  scrub,
  children,
}: {
  label: string;
  value: React.ReactNode;
  visual: React.ReactNode;
  wide: boolean;
  scrub?: Scrub;
  children: React.ReactNode;
}) {
  const { scrubbing, said, props } = useScrub(scrub);
  const hint = React.useId();
  return (
    <Popover>
      <PopoverTrigger
        {...props}
        aria-describedby={scrub ? hint : undefined}
        data-scrubbing={scrubbing ? "" : undefined}
        className={cn(
          "flex min-h-12 w-full min-w-0 cursor-pointer items-center gap-3 rounded-button material-row px-3 py-1.5 text-start focus-ring data-popup-open:bg-control-hover data-popup-open:text-foreground",
          scrub && "cursor-ew-resize touch-pan-y select-none data-scrubbing:bg-control-hover",
        )}
      >
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="text-xs text-muted-foreground">{label}</span>
          <span className="truncate font-mono text-[13px] text-foreground tabular-nums">{value}</span>
        </span>
        {visual}
      </PopoverTrigger>
      {scrub && (
        <>
          <span id={hint} hidden>
            Drag sideways or press the arrow keys to change it.
          </span>
          <span aria-live="polite" className="sr-only">
            {said}
          </span>
        </>
      )}
      {/* Beside the menu, over the preview, rather than inside the menu's own width. */}
      <PopoverContent
        side={wide ? "right" : "bottom"}
        align="start"
        sideOffset={12}
        positioner={{ collisionBoundary: "clipping-ancestors" }}
        className="w-80 gap-3"
      >
        {children}
      </PopoverContent>
    </Popover>
  );
}

const Controls = React.memo(function Controls({
  preset,
  palette,
  families: picked,
  failing,
  mode,
  wide,
  onSettings,
  onShape,
  onKeep,
  onFamily,
  onUnpinAll,
  tokens,
}: {
  preset: ThemePreset;
  palette: Record<string, ThemeColor>;
  families: Families;
  failing: number;
  mode: Mode;
  wide: boolean;
  onSettings: (patch: Partial<ThemeSettings>) => void;
  onShape: (patch: Partial<ThemeShape>) => void;
  onKeep: (seed: Seed, keep: boolean) => void;
  onFamily: (seed: Seed, id: string) => void;
  onUnpinAll: () => void;
  tokens: React.ReactNode;
}) {
  const { settings, shape } = preset;
  const h = themeHeights(shape.controlHeight);
  const corners = Math.round(shape.corners * 100);
  const r = radiiOf(shape);

  return (
    <div className="flex flex-col">
      <div className="flex flex-col gap-1 p-2">
        {SEEDS.map((seed) => (
          <SeedRow
            key={seed}
            seed={seed}
            palette={palette}
            family={picked[seed] ?? ANY}
            kept={preset.seeds[seed]}
            wide={wide}
            onKeep={onKeep}
            onFamily={onFamily}
          />
        ))}
        {failing > 0 && (
          <p aria-live="polite" className="flex items-center gap-1.5 px-3 py-1 text-xs text-warning">
            <TriangleAlertIcon aria-hidden className="size-3.5 shrink-0" />
            {failing} {failing === 1 ? "colour reads" : "colours read"} below contrast in {mode}. Advanced
            shows which.
          </p>
        )}
      </div>
      <div className="grid gap-1 border-t border-border p-2 @md/menu:grid-cols-2">
        <SettingRow
          label="Corners"
          value={`${corners}% · cards ${r["--radius-card"]}px`}
          wide={wide}
          scrub={{
            steps: THEME_CORNERS,
            value: shape.corners,
            onChange: (corners) => onShape({ corners }),
            say: (v) => `Corners ${Math.round(v * 100)}%`,
          }}
          visual={
            <span
              aria-hidden
              className="size-5 shrink-0 border-e-2 border-t-2 border-foreground-soft"
              style={{ borderStartEndRadius: `${r["--radius-control"]}px` }}
            />
          }
        >
          <StepSlider
            label="Corners"
            steps={THEME_CORNERS}
            value={shape.corners}
            onChange={(corners) => onShape({ corners })}
            tick={(v) => `${Math.round(v * 100)}`}
            format={{ style: "percent" }}
          />
        </SettingRow>
        <SettingRow
          label="Density"
          value={`${densityName(shape.controlHeight)} · ${h.sm} / ${h.default} / ${h.lg}`}
          wide={wide}
          scrub={{
            steps: THEME_HEIGHTS,
            value: shape.controlHeight,
            onChange: (controlHeight) => onShape({ controlHeight }),
            say: (v) => `Density ${densityName(v)}, ${v} pixel controls`,
          }}
          visual={
            <RulerDimensionLineIcon aria-hidden className="size-4 shrink-0 rotate-90 text-foreground-soft" />
          }
        >
          <StepSlider
            label="Density"
            steps={THEME_HEIGHTS}
            value={shape.controlHeight}
            onChange={(controlHeight) => onShape({ controlHeight })}
            tick={(v) => `${v}`}
          />
        </SettingRow>
      </div>

      <Collapsible className="hairline">
        <CollapsibleTrigger className="w-full px-4 py-4">Advanced</CollapsibleTrigger>
        <CollapsiblePanel>
          <Advanced settings={settings} onChange={onSettings} />
          <Section title="Tokens">
            <p className="text-sm text-muted-foreground">
              Open a token to set it by lightness, chroma and hue, or paste a value. A colour set by hand is
              pinned: Shuffle leaves it alone, and the preset code grows by 8 characters for it.
            </p>
            <Pinned pinned={preset.pinned} onUnpinAll={onUnpinAll} />
            <div className="-mx-2">{tokens}</div>
          </Section>
        </CollapsiblePanel>
      </Collapsible>
    </div>
  );
});

/** A family's name after its dot; Any has a dashed ring, as it could be any colour. */
function FamilyLabel({ label, dot }: { label: string; dot?: string }) {
  return (
    <span className="inline-flex min-w-0 items-center gap-2">
      <span
        aria-hidden
        className={cn(
          "size-2.5 shrink-0 rounded-full",
          !dot && "border border-dashed border-foreground-soft",
        )}
        style={dot ? { background: dot } : undefined}
      />
      <span className="truncate">{label}</span>
    </span>
  );
}

/**
 * A group's row: its name and the colours it makes up, the family Shuffle draws it from, and Keep,
 * which leaves the whole group out of Shuffle. Single colours are set in Advanced.
 */
function SeedRow({
  seed,
  palette,
  family,
  kept,
  wide,
  onKeep,
  onFamily,
}: {
  seed: Seed;
  palette: Record<string, ThemeColor>;
  family: string;
  kept: boolean;
  wide: boolean;
  onKeep: (seed: Seed, keep: boolean) => void;
  onFamily: (seed: Seed, id: string) => void;
}) {
  const { label, lands } = seedInfo[seed];
  const items = React.useMemo(
    () => [
      { value: ANY, label: <FamilyLabel label="Any" /> },
      ...families[seed].map((f) => ({
        value: f.id,
        label: <FamilyLabel label={f.label} dot={familyDot(seed, f)} />,
      })),
    ],
    [seed],
  );
  return (
    <div role="group" aria-label={label} className="flex min-h-12 items-center gap-1.5 px-3 py-1.5">
      <span className="flex min-w-16 flex-1 flex-col gap-1.5" title={lands}>
        <span className="text-xs text-muted-foreground">{label}</span>
        <span aria-hidden className="flex">
          {groupSwatches[seed].map((name) => {
            const color = palette[name];
            return color ? (
              <ColorSwatch
                key={name}
                color={formatThemeColor(color)}
                className="-ms-0.5 size-3.5 rounded-full first:ms-0"
              />
            ) : null;
          })}
        </span>
      </span>
      <Select items={items} value={family} onValueChange={(v) => v && onFamily(seed, v as string)}>
        <SelectTrigger size="sm" aria-label={`${label} family`} className="w-[8.5rem] min-w-0 shrink-0">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {items.map((item) => (
            <SelectItem key={item.value} value={item.value}>
              {item.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      <Tooltip>
        <TooltipTrigger
          render={
            <Toggle
              size="icon-sm"
              pressed={kept}
              onPressedChange={(pressed) => onKeep(seed, pressed)}
              aria-label={`Keep ${label}`}
            />
          }
        >
          {kept ? <LockIcon /> : <LockOpenIcon />}
        </TooltipTrigger>
        <TooltipContent side={wide ? "right" : "top"}>
          Keep: Shuffle leaves {label.toLowerCase()} as it is
        </TooltipContent>
      </Tooltip>
    </div>
  );
}

/**
 * A slider that stops only on the given steps, with a mono label under each. The track is the
 * Slider's own; the labels sit where its thumb stops (it stays inside the track, 18px wide).
 */
function StepSlider({
  label,
  steps,
  value,
  onChange,
  tick,
  format,
}: {
  label: string;
  steps: readonly number[];
  value: number;
  onChange: (value: number) => void;
  tick: (value: number) => string;
  format?: Intl.NumberFormatOptions;
}) {
  const min = steps[0]!;
  const max = steps.at(-1)!;
  const step = steps[1]! - min;
  return (
    <div className="flex flex-col gap-1">
      <Slider
        label={label}
        showValue
        min={min}
        max={max}
        step={step}
        value={value}
        format={format}
        onValueChange={(v: number) => onChange(v)}
      />
      <div
        aria-hidden
        className="relative mx-[9px] h-4 font-mono text-[11px] text-muted-foreground tabular-nums"
      >
        {steps.map((s) => (
          <span
            key={s}
            className={cn(
              "absolute top-0 -translate-x-1/2 rtl:translate-x-1/2",
              s === value && "text-foreground",
            )}
            style={{ insetInlineStart: `${((s - min) / (max - min)) * 100}%` }}
          >
            {tick(s)}
          </span>
        ))}
      </div>
    </div>
  );
}

function PresetCode({ code }: { code: string }) {
  return (
    <Field>
      <FieldLabel>Your theme as a code</FieldLabel>
      <InputGroup>
        <InputGroupInput
          value={code}
          readOnly
          spellCheck={false}
          className="font-mono tracking-wider uppercase"
          onFocus={(event) => event.currentTarget.select()}
        />
        <InputGroupAddon align="inline-end">
          <CopyButton
            value={code}
            labels={{ copy: "Copy preset code" }}
            render={<InputGroupButton size="icon" variant="ghost" />}
          />
        </InputGroupAddon>
      </InputGroup>
    </Field>
  );
}

/** A code to open, pasted into a popover; one that can't be read says why. */
function OpenPreset({ code, onLoad }: { code: string; onLoad: (preset: ThemePreset) => void }) {
  const [open, setOpen] = React.useState(false);
  const [text, setText] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);

  const submit = () => {
    if (!text.trim()) {
      setError("Paste a preset code, or edit the theme to get one.");
      return;
    }
    try {
      const preset = decodeThemePreset(text);
      setError(null);
      if (encodeThemePreset(preset) !== code) onLoad(preset);
      setText("");
      setOpen(false);
    } catch (e) {
      setError((e as Error).message);
    }
  };

  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        setOpen(next);
        if (!next) setError(null);
      }}
    >
      <PopoverTrigger render={<Button variant="secondary" />}>
        <ClipboardPasteIcon />
        Open preset
      </PopoverTrigger>
      <PopoverContent side="top" align="start" className="w-80">
        <form
          className="flex flex-col gap-3"
          onSubmit={(event) => {
            event.preventDefault();
            submit();
          }}
        >
          <Field error={error ?? undefined}>
            <FieldLabel>Preset code</FieldLabel>
            <Input
              value={text}
              placeholder="Z1…"
              spellCheck={false}
              autoComplete="off"
              autoCapitalize="characters"
              className="font-mono tracking-wider uppercase"
              onChange={(event) => {
                setText(event.target.value);
                setError(null);
              }}
            />
            <FieldDescription>
              Letters and digits, as the editor or an AI wrote it. Case, spaces and hyphens don't matter.
            </FieldDescription>
            <FieldError />
          </Field>
          <Button type="submit" variant="secondary" className="self-end">
            Open
          </Button>
        </form>
      </PopoverContent>
    </Popover>
  );
}

/** The colours pinned by hand, in either theme, and the way to let them all go. */
function Pinned({ pinned, onUnpinAll }: { pinned: ThemePreset["pinned"]; onUnpinAll: () => void }) {
  const list = (["light", "dark"] as const).flatMap((mode) =>
    Object.entries(pinned[mode]).map(([name, color]) => ({ name, mode, color })),
  );
  if (list.length === 0) return null;
  return (
    <div className="flex flex-col gap-2">
      <p className="flex items-center gap-1.5 text-sm text-foreground-soft">
        <PinIcon aria-hidden className="size-3.5" />
        {list.length === 1 ? "Pinned, so it stays as you set it:" : "Pinned, so they stay as you set them:"}
      </p>
      <ul className="m-0 flex list-none flex-wrap gap-1.5 p-0">
        {list.map(({ name, mode, color }) => (
          <li key={mode + name}>
            <Tag variant="outline">
              <ColorSwatch color={formatThemeColor(color)} className="size-3" />
              {name} · {mode}
            </Tag>
          </li>
        ))}
      </ul>
      <Button size="sm" variant="secondary" onClick={onUnpinAll} className="self-start">
        Unpin all
      </Button>
    </div>
  );
}

const Advanced = React.memo(function Advanced({
  settings,
  onChange,
}: {
  settings: ThemeSettings;
  onChange: (patch: Partial<ThemeSettings>) => void;
}) {
  const hueLabel = (text: string, hue: number, chroma = 0.14) => (
    <span className="flex items-center gap-2">
      <ColorSwatch color={formatThemeColor({ l: 0.65, c: chroma, h: hue, a: 1 })} className="rounded-full" />
      {text}
    </span>
  );

  return (
    <div className="flex flex-col">
      <Section title="Background" rule={false} className="pt-1">
        <Slider
          label="Ground"
          showValue
          min={0}
          max={1}
          step={0.01}
          value={settings.ground}
          onValueChange={(ground: number) => onChange({ ground })}
          format={{ style: "percent" }}
        />
        <Slider
          label="Tint"
          showValue
          min={0}
          max={0.04}
          step={0.001}
          value={settings.tint}
          onValueChange={(tint: number) => onChange({ tint })}
        />
        <Slider
          label={hueLabel("Tint hue", settings.tintHue, Math.max(settings.tint * 4, 0.04))}
          showValue
          min={0}
          max={359}
          step={1}
          value={settings.tintHue}
          onValueChange={(tintHue: number) => onChange({ tintHue })}
        />
      </Section>

      <Section title="Accent">
        <Slider
          label="Colour"
          showValue
          min={0}
          max={1}
          step={0.01}
          value={settings.accent}
          onValueChange={(accent: number) => onChange({ accent })}
          format={{ style: "percent" }}
        />
        <Slider
          label={hueLabel("Hue", settings.accentHue, Math.max(settings.accent * 0.19, 0.04))}
          showValue
          min={0}
          max={359}
          step={1}
          value={settings.accentHue}
          onValueChange={(accentHue: number) => onChange({ accentHue })}
        />
      </Section>

      <Section title="Status and tones">
        <Slider
          label="Vividness"
          showValue
          min={0.3}
          max={1.5}
          step={0.01}
          value={settings.vivid}
          onValueChange={(vivid: number) => onChange({ vivid })}
          format={{ style: "percent" }}
        />
        <Slider
          label="Turn the tones"
          showValue
          min={-180}
          max={180}
          step={1}
          value={settings.toneShift}
          onValueChange={(toneShift: number) => onChange({ toneShift })}
          format={{ style: "unit", unit: "degree", unitDisplay: "narrow" }}
        />
        <Slider
          label="Status hue"
          showValue
          min={-12}
          max={12}
          step={1}
          value={settings.statusShift}
          onValueChange={(statusShift: number) => onChange({ statusShift })}
          format={{ style: "unit", unit: "degree", unitDisplay: "narrow" }}
        />
      </Section>
    </div>
  );
});

/* ── Tokens ───────────────────────────────────────────────────────────────── */

const TokenList = React.memo(function TokenList({
  palette,
  pinned,
  mode,
  selected,
  onSelect,
  onPin,
  onUnpin,
}: {
  palette: Record<string, ThemeColor>;
  /** Read now, not deferred: a token's own sliders follow the pointer. */
  pinned: Record<string, ThemeColor>;
  mode: Mode;
  selected: string | null;
  onSelect: React.Dispatch<React.SetStateAction<string | null>>;
  onPin: (name: string, color: ThemeColor) => void;
  onUnpin: (name: string) => void;
}) {
  const zon = React.useMemo(() => themePalette(zonThemePreset, mode), [mode]);
  return (
    <div className="flex flex-col gap-5">
      {themeTokenGroups.map((group) => (
        <section key={group.title} aria-label={group.title} className="flex flex-col">
          <h4 className="px-2 pb-1.5 font-mono text-xs text-muted-foreground">{group.title}</h4>
          {group.tokens.map((spec) => {
            const now = pinned[spec.name];
            return (
              <TokenRow
                key={spec.name}
                spec={spec}
                palette={now ? { ...palette, [spec.name]: now } : palette}
                zonValue={zon[spec.name]}
                pinned={spec.name in pinned}
                open={selected === spec.name}
                onToggle={() => onSelect((s) => (s === spec.name ? null : spec.name))}
                onChange={(color) => onPin(spec.name, color)}
                onUnpin={() => onUnpin(spec.name)}
              />
            );
          })}
        </section>
      ))}
    </div>
  );
});

function TokenRow({
  spec,
  palette,
  zonValue,
  pinned,
  open,
  onToggle,
  onChange,
  onUnpin,
}: {
  spec: ThemeToken;
  palette: Record<string, ThemeColor>;
  zonValue: ThemeColor | undefined;
  pinned: boolean;
  open: boolean;
  onToggle: () => void;
  onChange: (color: ThemeColor) => void;
  onUnpin: () => void;
}) {
  const color = palette[spec.name];
  const ground = spec.on ? palette[spec.on.token] : undefined;
  const id = React.useId();
  if (!color) return null;
  const ratio = ground ? themeContrast(color, ground) : null;
  const low = ratio !== null && spec.on && ratio < spec.on.min;

  return (
    <div className={cn("flex flex-col rounded-button", open && "bg-(--ink-ghost)")}>
      <button
        type="button"
        aria-expanded={open}
        aria-controls={id}
        onClick={onToggle}
        className="flex min-h-(--control-h) w-full cursor-pointer items-center gap-3 rounded-button px-2 text-start focus-ring hover:bg-(--ink-ghost)"
      >
        <ColorSwatch color={formatThemeColor(color)} className="size-5" />
        <span className="flex min-w-0 flex-1 flex-col py-1.5">
          <span className="flex items-center gap-1.5 font-mono text-xs text-foreground">
            {spec.name}
            {pinned && <PinIcon aria-label="Pinned" className="size-3 text-muted-foreground" />}
          </span>
          <span className="truncate text-xs text-muted-foreground">{spec.label}</span>
        </span>
        {ratio !== null && (
          <span
            className={cn(
              "flex items-center gap-1 font-mono text-[11px] tabular-nums",
              low ? "text-warning" : "text-muted-foreground",
            )}
          >
            {low && <TriangleAlertIcon aria-hidden className="size-3" />}
            {ratio.toFixed(1)}:1
            <span className="sr-only">{low ? `, below ${spec.on!.min}:1` : ", passes"}</span>
          </span>
        )}
      </button>
      {open && (
        <TokenEditor
          id={id}
          spec={spec}
          color={color}
          ground={ground}
          zonValue={zonValue}
          pinned={pinned}
          onChange={onChange}
          onUnpin={onUnpin}
        />
      )}
    </div>
  );
}

function TokenEditor({
  id,
  spec,
  color,
  ground,
  zonValue,
  pinned,
  onChange,
  onUnpin,
}: {
  id: string;
  spec: ThemeToken;
  color: ThemeColor;
  ground: ThemeColor | undefined;
  zonValue: ThemeColor | undefined;
  pinned: boolean;
  onChange: (color: ThemeColor) => void;
  onUnpin: () => void;
}) {
  const [text, setText] = React.useState(formatThemeColor(color));
  const [invalid, setInvalid] = React.useState(false);
  const shown = formatThemeColor(color);
  React.useEffect(() => {
    setText(shown);
    setInvalid(false);
  }, [shown]);

  const commit = () => {
    const parsed = parseThemeColor(text);
    if (parsed) onChange(parsed);
    else setInvalid(true);
  };
  const fixed =
    ground && spec.on && themeContrast(color, ground) < spec.on.min
      ? fixThemeContrast(color, ground, spec.on.min)
      : null;
  const hasAlpha = color.a < 1 || (zonValue?.a ?? 1) < 1;

  return (
    <div id={id} className="flex flex-col gap-3 px-3 pt-1 pb-4">
      <Input
        size="sm"
        aria-label={`Value of ${spec.name}`}
        aria-invalid={invalid || undefined}
        value={text}
        onChange={(event) => {
          setText(event.target.value);
          setInvalid(false);
        }}
        onBlur={commit}
        onKeyDown={(event) => event.key === "Enter" && commit()}
        className="font-mono text-xs"
      />
      <Slider
        label="Lightness"
        showValue
        min={0}
        max={1}
        step={0.005}
        value={color.l}
        onValueChange={(l: number) => onChange({ ...color, l })}
      />
      <Slider
        label="Chroma"
        showValue
        min={0}
        max={0.37}
        step={0.001}
        value={color.c}
        onValueChange={(c: number) => onChange({ ...color, c })}
      />
      <Slider
        label="Hue"
        showValue
        min={0}
        max={359}
        step={1}
        value={Math.round(color.h)}
        onValueChange={(h: number) => onChange({ ...color, h })}
      />
      {hasAlpha && (
        <Slider
          label="Opacity"
          showValue
          min={0}
          max={1}
          step={0.01}
          value={color.a}
          onValueChange={(a: number) => onChange({ ...color, a })}
          format={{ style: "percent" }}
        />
      )}
      <div className="flex flex-wrap items-center gap-2">
        {fixed && (
          <Button size="sm" variant="secondary" onClick={() => onChange(fixed)}>
            Fix contrast
          </Button>
        )}
        {pinned && (
          <Button size="sm" variant="ghost" onClick={onUnpin}>
            <RotateCcwIcon />
            Unpin
          </Button>
        )}
        {zonValue && (
          <span className="ms-auto font-mono text-[11px] text-muted-foreground">
            zon {formatThemeColor(zonValue)}
          </span>
        )}
      </div>
    </div>
  );
}

/* ── Preview: the theme at work, then the theme itself ──────────────────────── */

function applyPalette(el: HTMLElement, palette: Record<string, ThemeColor>, shape: ThemeShape) {
  for (const [name, color] of Object.entries(palette)) el.style.setProperty(name, formatThemeColor(color));
  for (const [name, value] of Object.entries(themeShapeTokens(shape))) el.style.setProperty(name, value);
}

interface Anchor {
  node: Element;
  top: number;
  /** The preview when it scrolls itself, or null when the page does. */
  scroller: HTMLElement | null;
}

/** The card nearest the top of what you see, and where it is now. */
function findAnchor(el: HTMLElement): Anchor | null {
  const scroller =
    el.scrollHeight > el.clientHeight + 1 && getComputedStyle(el).overflowY !== "visible" ? el : null;
  const viewTop = scroller ? scroller.getBoundingClientRect().top : 0;
  let best: Anchor | null = null;
  for (const node of el.querySelectorAll("[data-preview-card]")) {
    const box = node.getBoundingClientRect();
    if (box.bottom <= viewTop) continue;
    if (!best || Math.abs(box.top - viewTop) < Math.abs(best.top - viewTop))
      best = { node, top: box.top, scroller };
  }
  return best;
}

/** Scrolls by as much as the anchor moved, so it is back where it was. */
function keepAnchor({ node, top, scroller }: Anchor) {
  const moved = node.getBoundingClientRect().top - top;
  if (Math.abs(moved) < 0.5) return;
  if (scroller) scroller.scrollTop += moved;
  else window.scrollBy(0, moved);
}

type PreviewPage = "use" | "system";

/** Popups render inside the preview, so they take its tokens too. */
const PortalContext = React.createContext<{ container: HTMLElement | null }>({ container: null });

const usePortal = () => React.useContext(PortalContext);

/**
 * One tile of the preview, in one of the three kinds a page uses: an object you could pick up (a
 * 20px card), a part of the page (a square region) or only a hairline and space (plain). Tiles sit
 * many to a view, so they keep a small padding and a small title.
 */
function PreviewCard({
  title,
  description,
  action,
  footer,
  children,
  variant = "card",
  className,
}: {
  title: string;
  description?: React.ReactNode;
  action?: React.ReactNode;
  footer?: React.ReactNode;
  children?: React.ReactNode;
  variant?: "card" | "region" | "plain";
  className?: string;
}) {
  const plain = variant === "plain";
  return (
    <Card
      data-preview-card
      variant={variant}
      render={<section aria-label={title} />}
      className={cn(plain ? "gap-3 pt-3 pb-1" : "gap-4 [--card-padding:20px]", className)}
    >
      <div className={cn("flex gap-3", plain ? "min-h-(--control-h-sm) items-center" : "items-start")}>
        <CardHeader className="min-w-0 flex-1 gap-1">
          {plain ? (
            <h3 className="m-0 eyebrow">{title}</h3>
          ) : (
            <CardTitle className="text-lg sm:text-lg">{title}</CardTitle>
          )}
          {description && <CardDescription className="text-[13px]">{description}</CardDescription>}
        </CardHeader>
        {action}
      </div>
      {children !== undefined && <CardContent className="flex flex-col gap-3">{children}</CardContent>}
      {footer && <CardFooter>{footer}</CardFooter>}
    </Card>
  );
}

interface Tile {
  key: string;
  /** About how tall it is, in px at zon's shape: only to share the cards out evenly. */
  weight: number;
  node: React.ReactNode;
}

/**
 * Columns of cards. Each card is given to the column with the least in it so far, by its weight
 * rather than its measured height, so a card never changes column when the theme makes it taller:
 * only the cards under it move down.
 */
function Masonry({ tiles, columns }: { tiles: Tile[]; columns: number }) {
  const shared = React.useMemo(() => {
    const out = Array.from({ length: columns }, () => ({ weight: 0, tiles: [] as Tile[] }));
    for (const tile of tiles) {
      const column = out.reduce((a, b) => (b.weight < a.weight ? b : a));
      column.tiles.push(tile);
      column.weight += tile.weight;
    }
    return out;
  }, [tiles, columns]);
  return (
    <div
      className="grid items-start gap-4"
      style={{ gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` }}
    >
      {shared.map((column, i) => (
        <div key={i} className="flex min-w-0 flex-col gap-4">
          {column.tiles.map((tile) => (
            <React.Fragment key={tile.key}>{tile.node}</React.Fragment>
          ))}
        </div>
      ))}
    </div>
  );
}

/** The narrowest a column of tiles gets, and the gap between columns, in px. */
const COLUMN_MIN = 240;

const COLUMN_GAP = 16;

const MAX_COLUMNS = 5;

/**
 * How many columns of tiles fit the preview's own width (not the window's): one on a phone, then
 * two, three, four and five as it widens, each at least COLUMN_MIN wide.
 */
function useColumns(el: HTMLElement | null) {
  const [columns, setColumns] = React.useState(3);
  React.useLayoutEffect(() => {
    if (!el) return;
    const measure = () => {
      const style = getComputedStyle(el);
      const width =
        el.clientWidth - parseFloat(style.paddingInlineStart) - parseFloat(style.paddingInlineEnd);
      const fit = Math.floor((width + COLUMN_GAP) / (COLUMN_MIN + COLUMN_GAP));
      setColumns(Math.min(MAX_COLUMNS, Math.max(1, fit)));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [el]);
  return columns;
}

/**
 * The preview: two pages under the edited tokens. The colours arrive through `attach`, which
 * hands the element to the editor to set them on directly; the cards render again only for a new
 * page, a new theme to show or a new column count.
 */
function Preview({
  mode,
  page,
  onPage,
  palette,
  shape,
  attach,
  className,
}: {
  mode: Mode;
  page: PreviewPage;
  onPage: (page: PreviewPage) => void;
  palette: Record<string, ThemeColor>;
  shape: ThemeShape;
  attach: (el: HTMLDivElement | null) => void;
  className?: string;
}) {
  const [host, setHost] = React.useState<HTMLDivElement | null>(null);
  const portal = React.useMemo(() => ({ container: host }), [host]);
  const columns = useColumns(host);
  const ref = React.useCallback(
    (el: HTMLDivElement | null) => {
      setHost(el);
      attach(el);
    },
    [attach],
  );
  const system = React.useMemo(() => systemTiles(palette, shape), [palette, shape]);

  const turn = (next: PreviewPage) => {
    onPage(next);
    if (host && host.scrollTop > 0) host.scrollTop = 0;
    else if (host && host.getBoundingClientRect().top < 0) host.scrollIntoView({ block: "start" });
  };

  return (
    <div
      ref={ref}
      data-slot="theme-editor-preview"
      aria-label={`Preview, ${mode}: ${page === "use" ? "Kiln, a ceramics studio" : "the system"}`}
      role="region"
      className={cn(
        mode === "dark" ? "theme-dark" : "theme-light",
        "@container/preview relative bg-background p-4 text-foreground [overflow-anchor:none]",
        className,
      )}
    >
      <PortalContext.Provider value={portal}>
        <Masonry tiles={page === "use" ? inUseTiles : system} columns={columns} />
      </PortalContext.Provider>
      <div className="pointer-events-none sticky bottom-4 z-10 mt-6 flex justify-center">
        <ToggleGroup
          aria-label="Preview page"
          value={[page]}
          onValueChange={(v: string[]) => v[0] && turn(v[0] as PreviewPage)}
          className="pointer-events-auto shadow-lg"
        >
          <ToggleGroupItem value="use">
            <span className="font-mono tabular-nums">01</span> In use
          </ToggleGroupItem>
          <ToggleGroupItem value="system">
            <span className="font-mono tabular-nums">02</span> System
          </ToggleGroupItem>
        </ToggleGroup>
      </div>
    </div>
  );
}

/* ── Page 01: Kiln, a ceramics studio's shop and classes ────────────────────── */

const collections = [
  { key: "mugs", label: "Mugs", tone: "blue" },
  { key: "bowls", label: "Bowls", tone: "aqua" },
  { key: "vases", label: "Vases", tone: "violet" },
  { key: "plates", label: "Plates", tone: "orange" },
] as const;

type CollectionKey = (typeof collections)[number]["key"];

const weekly = [
  { week: "W34", mugs: 14, bowls: 9, vases: 5, plates: 8 },
  { week: "W35", mugs: 16, bowls: 10, vases: 4, plates: 9 },
  { week: "W36", mugs: 13, bowls: 12, vases: 6, plates: 7 },
  { week: "W37", mugs: 18, bowls: 9, vases: 5, plates: 10 },
  { week: "W38", mugs: 17, bowls: 11, vases: 7, plates: 9 },
  { week: "W39", mugs: 20, bowls: 13, vases: 6, plates: 12 },
];

const weekTotal = (w: (typeof weekly)[number]) => w.mugs + w.bowls + w.vases + w.plates;

const thisWeek = weekTotal(weekly.at(-1)!);

const lastWeek = weekTotal(weekly.at(-2)!);

// Each collection keeps its own tone, here and in the tags, whatever order the chart would give.
const weeklyConfig = Object.fromEntries(
  collections.map((c) => [c.key, { label: c.label, color: `var(--tone-${c.tone})` }]),
) satisfies ChartConfig;

function OrdersChartCard() {
  return (
    <PreviewCard title="Orders by collection" description="The last six weeks.">
      <ChartContainer
        config={weeklyConfig}
        className="aspect-auto h-40"
        aria-label="Orders by collection per week"
      >
        <BarChart data={weekly} margin={{ top: 4, right: 4, left: 0, bottom: 0 }}>
          <CartesianGrid vertical={false} />
          <XAxis dataKey="week" tickMargin={8} />
          <YAxis width={28} tickMargin={4} />
          <ChartTooltip content={<ChartTooltipContent />} />
          {collections.map((c, i) => (
            <Bar
              key={c.key}
              isAnimationActive={false}
              dataKey={c.key}
              stackId="orders"
              fill={`var(--color-${c.key})`}
              radius={i === collections.length - 1 ? [3, 3, 0, 0] : 0}
              maxBarSize={28}
            />
          ))}
          <ChartLegend content={<ChartLegendContent />} />
        </BarChart>
      </ChartContainer>
      <StatGroup className="grid-cols-2">
        <Stat label="This week" value={thisWeek} change={thisWeek / lastWeek - 1} size="sm" />
        <Stat label="Busiest" value="Mugs" description="20 orders in W39" size="sm" />
      </StatGroup>
    </PreviewCard>
  );
}

const takings = [3880, 4010, 3950, 4220, 4105, 4380, 4290, 4510, 4460, 4700, 4680, 4920];

function TakingsCard() {
  return (
    <PreviewCard variant="plain" title="September">
      <StatGroup className="grid-cols-1">
        <Stat
          label="Takings"
          value={4920}
          format={{ style: "currency", currency: "EUR", maximumFractionDigits: 0 }}
          change={0.051}
          changeLabel="vs. August"
          series={takings}
        />
      </StatGroup>
      <StatGroup className="grid-cols-2">
        <Stat
          label="Average order"
          value={48.7}
          format={{ style: "currency", currency: "EUR" }}
          change={0.02}
          size="sm"
        />
        <Stat label="Returns" value={3} change={-0.25} better="down" size="sm" />
      </StatGroup>
    </PreviewCard>
  );
}

function FiringCard() {
  return (
    <PreviewCard
      title="Schedule a firing"
      description="Runs overnight, cools for a day."
      footer={
        <Button className="w-full">
          <FlameIcon />
          Schedule firing
        </Button>
      }
    >
      <Field>
        <FieldLabel>Kiln</FieldLabel>
        <NativeSelect defaultValue="big">
          <NativeSelectOption value="big">Big kiln · 220 litres</NativeSelectOption>
          <NativeSelectOption value="test">Test kiln · 40 litres</NativeSelectOption>
          <NativeSelectOption value="raku">Raku kiln · outdoors</NativeSelectOption>
        </NativeSelect>
      </Field>
      <Field>
        <FieldLabel>Firing</FieldLabel>
        <ToggleGroup defaultValue={["glaze"]} aria-label="Firing" className="w-full *:flex-1">
          <ToggleGroupItem value="bisque">Bisque</ToggleGroupItem>
          <ToggleGroupItem value="glaze">Glaze</ToggleGroupItem>
        </ToggleGroup>
      </Field>
      <Slider
        label="Peak temperature"
        showValue
        min={900}
        max={1300}
        step={10}
        defaultValue={1240}
        format={{ style: "unit", unit: "celsius" }}
      />
      <Field>
        <FieldLabel>Pieces</FieldLabel>
        <NumberField defaultValue={24} min={1} max={80} />
      </Field>
      <Field>
        <FieldLabel>Notes</FieldLabel>
        <Textarea placeholder="Shelves, cones, anything the next person should know" className="min-h-20" />
      </Field>
    </PreviewCard>
  );
}

const stock = [
  { name: "Stoneware clay", value: 72, left: "130 kg" },
  { name: "Porcelain", value: 41, left: "48 kg" },
  { name: "Celadon glaze", value: 12, left: "1.5 l" },
  { name: "Tenmoku glaze", value: 64, left: "7 l" },
];

const stockTone = (value: number) => (value < 20 ? "warning" : "default");

function StockCard() {
  return (
    <PreviewCard
      variant="plain"
      title="Clay and glaze"
      action={
        <Tag tone="warning" dot>
          1 low
        </Tag>
      }
      footer={
        <Button variant="secondary" size="sm">
          <PackageIcon />
          Order supplies
        </Button>
      }
    >
      {stock.map((s) => (
        <Meter key={s.name} value={s.value} label={`${s.name} · ${s.left}`} showValue tone={stockTone} />
      ))}
    </PreviewCard>
  );
}

const recent: {
  who: string;
  what: string;
  id: string;
  collection: CollectionKey;
  status: "success" | "warning" | "info" | "destructive";
  label: string;
  sum: string;
}[] = [
  {
    who: "Ines Duarte",
    what: "2 speckled mugs",
    id: "#1052",
    collection: "mugs",
    status: "info",
    label: "New",
    sum: "€64.00",
  },
  {
    who: "Tom Becker",
    what: "Tall vase, ash glaze",
    id: "#1051",
    collection: "vases",
    status: "success",
    label: "Paid",
    sum: "€128.00",
  },
  {
    who: "Aiko Mori",
    what: "3 rice bowls",
    id: "#1050",
    collection: "bowls",
    status: "warning",
    label: "Unpaid",
    sum: "€42.50",
  },
  {
    who: "Lena Vogt",
    what: "4 dinner plates",
    id: "#1049",
    collection: "plates",
    status: "destructive",
    label: "Failed",
    sum: "€96.00",
  },
  {
    who: "Omar Haddad",
    what: "Espresso cup",
    id: "#1048",
    collection: "mugs",
    status: "success",
    label: "Paid",
    sum: "€32.00",
  },
];

const collectionIcon: Record<CollectionKey, React.ComponentType<{ className?: string }>> = {
  mugs: CoffeeIcon,
  bowls: SoupIcon,
  vases: Flower2Icon,
  plates: UtensilsIcon,
};

function RecentOrdersCard() {
  const { container } = usePortal();
  return (
    <PreviewCard
      variant="region"
      title="Recent orders"
      description="Paid orders ship within ten working days."
      action={
        <Menu>
          <MenuTrigger render={<Button variant="ghost" size="icon" aria-label="Order actions" />}>
            <EllipsisIcon />
          </MenuTrigger>
          <MenuContent portal={{ container }} align="end">
            <MenuItem>
              <PrinterIcon />
              Print packing slips
            </MenuItem>
            <MenuItem>
              <TruckIcon />
              Mark as shipped
            </MenuItem>
            <MenuSeparator />
            <MenuItem variant="destructive">
              <XIcon />
              Cancel order
            </MenuItem>
          </MenuContent>
        </Menu>
      }
    >
      <ItemGroup className="-mx-2">
        {recent.map((o) => {
          const Icon = collectionIcon[o.collection];
          return (
            <Item key={o.id} size="sm">
              <ItemContent>
                <ItemTitle>{o.who}</ItemTitle>
                <ItemDescription className="flex items-center gap-1.5">
                  <Icon className="size-3.5 shrink-0" />
                  <span className="truncate">{o.what}</span>
                </ItemDescription>
              </ItemContent>
              <ItemActions className="flex-col items-end gap-1">
                <span className="font-mono text-sm text-foreground tabular-nums">{o.sum}</span>
                <Tag tone={o.status} dot>
                  {o.label}
                </Tag>
              </ItemActions>
            </Item>
          );
        })}
      </ItemGroup>
    </PreviewCard>
  );
}

function PaymentAlert() {
  return (
    <Alert tone="warning" data-preview-card aria-label="A payment failed">
      <TriangleAlertIcon />
      <AlertTitle>A payment failed</AlertTitle>
      <AlertDescription>Lena Vogt's card was declined for #1049. We'll remind her tomorrow.</AlertDescription>
    </Alert>
  );
}

function ClassesEmptyCard() {
  return (
    <Card
      data-preview-card
      variant="region"
      render={<section aria-label="December classes" />}
      className="[--card-padding:20px]"
    >
      <Empty className="gap-3 py-2">
        <EmptyMedia>
          <CalendarPlusIcon />
        </EmptyMedia>
        <EmptyTitle className="text-xl sm:text-xl">No classes in December</EmptyTitle>
        <EmptyDescription>Add a date and people can book a place from the shop.</EmptyDescription>
        <EmptyActions>
          <Button variant="secondary" size="sm">
            <PlusIcon />
            Add a class
          </Button>
        </EmptyActions>
      </Empty>
    </Card>
  );
}

const classDays = [5, 12, 19, 26].map((d) => new Date(2026, 10, d));

function ClassesCard() {
  const [days, setDays] = React.useState<Date[] | undefined>(classDays);
  return (
    <PreviewCard title="Throwing for beginners" description="Thursdays, 18:00 to 20:30.">
      {/* A small month: its days at the dense height, so it fits a narrow column. */}
      <div className="-mx-2 overflow-x-auto [--control-h:var(--control-h-sm)]">
        <Calendar
          mode="multiple"
          defaultMonth={new Date(2026, 10, 1)}
          selected={days}
          onSelect={setDays}
          className="mx-auto w-fit"
        />
      </div>
      <div className="flex items-center gap-3 border-t border-border pt-3">
        <AvatarGroup max={4} size="sm">
          {["Mara Kühn", "Jonas Weber", "Sofia Rossi", "Ali Demir", "Pia Lang", "Noah Berg"].map((name) => (
            <Avatar key={name} name={name} />
          ))}
        </AvatarGroup>
        <span className="text-sm text-muted-foreground">6 of 8 booked for the 12th</span>
      </div>
    </PreviewCard>
  );
}

const notifications = [
  { id: "orders", title: "New orders", text: "An email for every order, as it comes in.", on: true },
  { id: "stock", title: "Low stock", text: "When clay or a glaze drops under a fifth.", on: true },
  { id: "bookings", title: "Class bookings", text: "When someone books or cancels a place.", on: false },
  { id: "summary", title: "Weekly summary", text: "Takings and orders, every Monday at 8:00.", on: true },
];

function NotificationsCard() {
  return (
    <PreviewCard variant="plain" title="Notifications" description="Sent to studio@kiln.example.">
      <div className="flex flex-col">
        {notifications.map((n, i) => (
          <Label
            key={n.id}
            className={cn("items-start justify-between gap-4 py-2.5", i > 0 && "border-t border-border")}
          >
            <span className="flex flex-col gap-0.5">
              <span>{n.title}</span>
              <span className="text-[13px] font-normal text-muted-foreground">{n.text}</span>
            </span>
            <Switch defaultChecked={n.on} />
          </Label>
        ))}
      </div>
    </PreviewCard>
  );
}

const faq = {
  orders: [
    {
      q: "Can I change an order?",
      a: "Until it goes in the kiln. Write to us within two days and we change the glaze or the size.",
    },
    {
      q: "Is every piece the same?",
      a: "No. Each one is thrown by hand, so sizes vary by a few millimetres and glazes pool differently.",
    },
  ],
  shipping: [
    {
      q: "When does my order ship?",
      a: "Within ten working days. Pieces made to order take about three weeks.",
    },
    {
      q: "What if it arrives broken?",
      a: "Send us a photo within a week and we make you a new one.",
    },
  ],
  classes: [
    { q: "Do I need any experience?", a: "No. The first evening starts with centring the clay." },
    { q: "What should I wear?", a: "Clothes that can get muddy, and short nails." },
  ],
};

function HelpCard() {
  return (
    <PreviewCard variant="plain" title="Questions">
      <Tabs defaultValue="orders">
        <TabsList variant="underline">
          <TabsTab value="orders">Orders</TabsTab>
          <TabsTab value="shipping">Shipping</TabsTab>
          <TabsTab value="classes">Classes</TabsTab>
        </TabsList>
        {(Object.keys(faq) as (keyof typeof faq)[]).map((key) => (
          <TabsPanel key={key} value={key}>
            <Accordion defaultValue={[faq[key][0]!.q]}>
              {faq[key].map((item) => (
                <AccordionItem key={item.q} value={item.q}>
                  <AccordionTrigger>{item.q}</AccordionTrigger>
                  <AccordionPanel>{item.a}</AccordionPanel>
                </AccordionItem>
              ))}
            </Accordion>
          </TabsPanel>
        ))}
      </Tabs>
    </PreviewCard>
  );
}

const products: {
  name: string;
  collection: CollectionKey;
  stock: number;
  price: string;
}[] = [
  { name: "Mug", collection: "mugs", stock: 18, price: "€32" },
  { name: "Rice bowl", collection: "bowls", stock: 4, price: "€14" },
  { name: "Tall vase", collection: "vases", stock: 0, price: "€128" },
  { name: "Plate", collection: "plates", stock: 22, price: "€24" },
];

function ProductsCard() {
  const [inStock, setInStock] = React.useState(false);
  const shown = inStock ? products.filter((p) => p.stock > 0) : products;
  return (
    <PreviewCard variant="plain" title="Products">
      <Toolbar aria-label="Product actions" className="self-start">
        <ToolbarButton aria-label="Filter">
          <ListFilterIcon />
        </ToolbarButton>
        <ToolbarSeparator />
        <ToolbarButton aria-pressed={inStock} onClick={() => setInStock((on) => !on)}>
          In stock
        </ToolbarButton>
        <ToolbarButton>Archive</ToolbarButton>
      </Toolbar>
      {/* Tighter cells than a full-width table's, for a column a quarter of the preview wide. */}
      <Table
        size="sm"
        className="[&_:is(th,td)]:px-2.5 [&_:is(th,td):first-child]:ps-4 [&_:is(th,td):last-child]:pe-4"
      >
        <TableHeader>
          <TableRow>
            <TableHead>Product</TableHead>
            <TableHead>Stock</TableHead>
            <TableHead numeric>Price</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {shown.map((p) => (
            <TableRow key={p.name}>
              <TableCell className="text-foreground">{p.name}</TableCell>
              <TableCell>
                {p.stock === 0 ? (
                  <Tag variant="muted">Sold out</Tag>
                ) : p.stock < 5 ? (
                  <Tag tone="warning" dot>
                    {p.stock} left
                  </Tag>
                ) : (
                  <span className="font-mono tabular-nums">{p.stock}</span>
                )}
              </TableCell>
              <TableCell numeric>{p.price}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </PreviewCard>
  );
}

const channels = [
  { channel: "online", orders: 212 },
  { channel: "studio", orders: 96 },
  { channel: "markets", orders: 54 },
];

const channelsConfig = {
  online: { label: "Online" },
  studio: { label: "In the studio" },
  markets: { label: "Markets" },
} satisfies ChartConfig;

const channelTotal = channels.reduce((sum, c) => sum + c.orders, 0);

function ChannelsCard() {
  return (
    <PreviewCard title="Where orders come from" description="July to September.">
      <ChartContainer
        config={channelsConfig}
        palette="tones"
        className="mx-auto aspect-square w-full max-w-40"
        aria-label="Orders by channel"
      >
        <PieChart>
          <ChartTooltip content={<ChartTooltipContent nameKey="channel" hideLabel />} />
          <Pie
            data={channels}
            dataKey="orders"
            nameKey="channel"
            innerRadius="64%"
            outerRadius="92%"
            paddingAngle={2}
            startAngle={90}
            endAngle={-270}
            isAnimationActive={false}
          >
            {channels.map((c) => (
              <Cell key={c.channel} fill={`var(--color-${c.channel})`} />
            ))}
          </Pie>
          <text
            x="50%"
            y="50%"
            textAnchor="middle"
            dominantBaseline="middle"
            className="fill-foreground font-heading text-[24px] font-light"
          >
            {channelTotal}
          </text>
        </PieChart>
      </ChartContainer>
      <dl className="m-0 flex flex-col">
        {channels.map((c, i) => (
          <div
            key={c.channel}
            className={cn("flex items-center gap-2 py-2 text-sm", i > 0 && "border-t border-border")}
          >
            <span
              aria-hidden
              className="size-2 rounded-full"
              style={{ background: `var(--color-${c.channel})` }}
            />
            <dt className="text-foreground-soft">
              {channelsConfig[c.channel as keyof typeof channelsConfig].label}
            </dt>
            <dd className="ms-auto font-mono text-foreground tabular-nums">
              {c.orders} · {Math.round((c.orders / channelTotal) * 100)}%
            </dd>
          </div>
        ))}
      </dl>
    </PreviewCard>
  );
}

const kilns = [
  { name: "Big kiln", state: "Firing", tone: "info", note: "Glaze, 1,180 °C of 1,240", progress: 82 },
  { name: "Test kiln", state: "Cooling", tone: "warning", note: "240 °C, open after 16:00", progress: null },
  { name: "Raku kiln", state: "Ready", tone: "success", note: "Swept and loaded", progress: null },
] as const;

function KilnsCard() {
  return (
    <PreviewCard variant="plain" title="Kilns">
      {kilns.map((k) => (
        <div key={k.name} className="flex flex-col gap-2">
          <div className="flex items-center gap-2">
            <span className="text-sm text-foreground">{k.name}</span>
            <span className="ms-auto">
              <Tag tone={k.tone} dot>
                {k.state}
              </Tag>
            </span>
          </div>
          <span className="font-mono text-xs text-muted-foreground">{k.note}</span>
          {k.progress !== null && <Progress value={k.progress} aria-label={`${k.name} firing`} />}
        </div>
      ))}
    </PreviewCard>
  );
}

function FindCard() {
  return (
    <PreviewCard
      title="Find anything"
      action={
        <ToggleGroup defaultValue={["list"]} aria-label="View" reveal="label">
          <ToggleGroupItem value="list" icon={<ListIcon />}>
            List
          </ToggleGroupItem>
          <ToggleGroupItem value="grid" icon={<LayoutGridIcon />}>
            Grid
          </ToggleGroupItem>
        </ToggleGroup>
      }
    >
      <InputGroup>
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupInput type="search" defaultValue="mug" aria-label="Search the studio" />
        <InputGroupAddon align="inline-end">
          <KbdShortcut keys={["mod", "K"]} />
        </InputGroupAddon>
      </InputGroup>
      <ItemGroup className="-mx-2">
        <Item size="sm" variant="raised">
          <ItemMedia variant="icon">
            <CoffeeIcon />
          </ItemMedia>
          <ItemContent>
            <ItemTitle>Speckled mug</ItemTitle>
            <ItemDescription>Product · 18 in stock</ItemDescription>
          </ItemContent>
          <ItemActions>
            <Kbd>↵</Kbd>
          </ItemActions>
        </Item>
        <Item size="sm">
          <ItemMedia variant="icon">
            <InboxIcon />
          </ItemMedia>
          <ItemContent>
            <ItemTitle>#1052, 2 speckled mugs</ItemTitle>
            <ItemDescription>Order · Ines Duarte</ItemDescription>
          </ItemContent>
        </Item>
      </ItemGroup>
    </PreviewCard>
  );
}

function NewProductCard() {
  return (
    <PreviewCard
      title="New product"
      description="Shown in the shop once it has a price."
      footer={
        <div className="flex w-full justify-end gap-2">
          <Button variant="ghost">Discard</Button>
          <Button variant="secondary">Save draft</Button>
        </div>
      }
    >
      <Field>
        <FieldLabel>Name</FieldLabel>
        <Input defaultValue="Ash-glazed bowl" />
      </Field>
      <div className="grid grid-cols-2 gap-3">
        <Field>
          <FieldLabel>Price</FieldLabel>
          <MoneyInput currency="EUR" locale="en-IE" defaultValue="36.00" />
        </Field>
        <Field>
          <FieldLabel>In stock</FieldLabel>
          <NumberField defaultValue={6} min={0} />
        </Field>
      </div>
      <Label>
        <Checkbox defaultChecked />
        Made to order when sold out
      </Label>
    </PreviewCard>
  );
}

function TeamCard() {
  return (
    <PreviewCard variant="plain" title="Studio team">
      <div className="flex flex-col">
        {[
          { name: "Mara Kühn", role: "Owner" },
          { name: "Jonas Weber", role: "Teaches" },
          { name: "Sofia Rossi", role: "Shop" },
        ].map((m, i) => (
          <div
            key={m.name}
            className={cn("flex items-center gap-3 py-2.5", i > 0 && "border-t border-border")}
          >
            <Avatar name={m.name} size="sm" />
            <span className="text-sm text-foreground">{m.name}</span>
            <span className="ms-auto font-mono text-xs text-muted-foreground">{m.role}</span>
          </div>
        ))}
      </div>
      <InputGroup>
        <InputGroupAddon>
          <MailIcon />
        </InputGroupAddon>
        <InputGroupInput type="email" placeholder="name@example.com" aria-label="Email to invite" />
        <InputGroupAddon align="inline-end">
          <InputGroupButton variant="secondary">
            <UserPlusIcon />
            Invite
          </InputGroupButton>
        </InputGroupAddon>
      </InputGroup>
    </PreviewCard>
  );
}

function OrdersBar() {
  const [page, setPage] = React.useState(1);
  return (
    <PreviewCard
      variant="plain"
      title="Orders"
      action={
        <Button size="sm" variant="secondary">
          <PlusIcon />
          New order
        </Button>
      }
    >
      <Tabs defaultValue="all">
        <TabsList variant="underline">
          {[
            ["all", "All", 128],
            ["unpaid", "Unpaid", 2],
            ["ship", "To ship", 5],
          ].map(([value, label, count]) => (
            <TabsTab key={value} value={value as string}>
              {label} <span className="font-mono text-xs text-muted-foreground tabular-nums">{count}</span>
            </TabsTab>
          ))}
        </TabsList>
      </Tabs>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <span className="font-mono text-xs text-muted-foreground tabular-nums">1–20 of 128</span>
        <Pagination size="sm" page={page} pageCount={7} siblingCount={0} onPageChange={setPage} />
      </div>
    </PreviewCard>
  );
}

function ProductHeader() {
  return (
    <PreviewCard variant="plain" title="Product">
      <Breadcrumb
        items={[
          { label: "Shop", href: "#shop" },
          { label: "Bowls", href: "#bowls" },
          { label: "Ash-glazed bowl" },
        ]}
      />
      <div className="flex items-center gap-2">
        <h4 className="m-0 me-auto font-heading text-2xl font-light text-foreground">Ash-glazed bowl</h4>
        <Tag tone="success" dot>
          Live
        </Tag>
      </div>
      <Tabs defaultValue="details">
        <TabsList variant="underline">
          <TabsTab value="details">Details</TabsTab>
          <TabsTab value="photos">Photos</TabsTab>
          <TabsTab value="stock">Stock</TabsTab>
        </TabsList>
      </Tabs>
    </PreviewCard>
  );
}

const today = [
  {
    icon: CircleCheckIcon,
    tone: "text-success",
    title: "#1052 is paid",
    note: "Ines Duarte, €64.00",
    time: "09:12",
  },
  {
    icon: InfoIcon,
    tone: "text-info",
    title: "Big kiln passed 1,000 °C",
    note: "Glaze firing, on schedule",
    time: "10:40",
  },
  {
    icon: TriangleAlertIcon,
    tone: "text-warning",
    title: "Porcelain slip is low",
    note: "4 kg left, about two days",
    time: "11:05",
  },
  {
    icon: OctagonXIcon,
    tone: "text-destructive",
    title: "Label printer is offline",
    note: "3 packing slips waiting",
    time: "11:30",
  },
] as const;

function TodayCard() {
  return (
    <PreviewCard variant="region" title="Today" description="Since the studio opened.">
      <ul className="m-0 flex list-none flex-col gap-2 p-0">
        {today.map((t) => (
          <li key={t.title} className="flex items-start gap-3 rounded-item material-raised px-3 py-2.5">
            <t.icon aria-hidden className={cn("mt-0.5 size-4 shrink-0", t.tone)} />
            <span className="flex min-w-0 flex-1 flex-col gap-0.5">
              <span className="text-sm text-foreground">{t.title}</span>
              <span className="text-[13px] text-muted-foreground">
                <span className="font-mono text-xs tabular-nums">{t.time}</span> · {t.note}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </PreviewCard>
  );
}

const quickActions = [
  { icon: PackageIcon, label: "New product", keys: ["mod", "N"] },
  { icon: CalendarPlusIcon, label: "Schedule a class", keys: ["mod", "L"] },
  { icon: PrinterIcon, label: "Print packing slips", keys: ["mod", "P"] },
  { icon: FlameIcon, label: "Log a firing", keys: ["mod", "F"] },
] as const;

function QuickActionsCard() {
  return (
    <PreviewCard title="Quick actions">
      <InputGroup>
        <InputGroupAddon>
          <SearchIcon />
        </InputGroupAddon>
        <InputGroupInput placeholder="Type a command" aria-label="Type a command" />
      </InputGroup>
      <div className="-mx-2 flex flex-col">
        <span className="px-2 pt-1 pb-2 eyebrow">Actions</span>
        <ul className="m-0 flex list-none flex-col p-0">
          {quickActions.map((a, i) => (
            <li
              key={a.label}
              className={cn(
                "flex h-(--control-h) items-center gap-3 rounded-item px-2 text-sm text-foreground",
                i === 0 && "material-row bg-control-hover",
              )}
            >
              <a.icon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
              <span className="me-auto truncate">{a.label}</span>
              <KbdShortcut keys={[...a.keys]} />
            </li>
          ))}
        </ul>
      </div>
    </PreviewCard>
  );
}

const uploads = [
  { name: "ash-bowl-front.jpg", size: "2.4 MB", progress: 100 },
  { name: "ash-bowl-top.jpg", size: "1.9 MB", progress: 64 },
  { name: "ash-bowl-detail.jpg", size: "3.1 MB", progress: 12 },
] as const;

function UploadsCard() {
  return (
    <PreviewCard variant="plain" title="Photos" description="3 of 8 for Ash-glazed bowl.">
      {uploads.map((u) => (
        <div key={u.name} className="flex flex-col gap-2">
          <div className="flex items-center gap-2">
            <ImageIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
            <span className="min-w-0 flex-1 truncate font-mono text-xs text-foreground">{u.name}</span>
            <span className="font-mono text-xs text-muted-foreground tabular-nums">{u.size}</span>
            {u.progress === 100 ? (
              <span className="flex w-8 justify-end">
                <CircleCheckIcon aria-label="Uploaded" className="size-4 shrink-0 text-success" />
              </span>
            ) : (
              <span className="w-8 text-end font-mono text-xs text-muted-foreground tabular-nums">
                {u.progress}%
              </span>
            )}
          </div>
          <Progress value={u.progress} aria-label={`Uploading ${u.name}`} />
        </div>
      ))}
      <Button variant="secondary" size="sm" className="self-start">
        <UploadIcon />
        Add photos
      </Button>
    </PreviewCard>
  );
}

function ShippingCard() {
  return (
    <PreviewCard
      title="Ship to"
      description="#1052 · Ines Duarte"
      footer={
        <div className="flex w-full justify-end gap-2">
          <Button variant="ghost">Cancel</Button>
          <Button variant="secondary">Save address</Button>
        </div>
      }
    >
      <Field>
        <FieldLabel>Street and number</FieldLabel>
        <Input defaultValue="Rua das Flores 28" autoComplete="street-address" />
      </Field>
      <div className="grid grid-cols-[2fr_3fr] gap-3">
        <Field>
          <FieldLabel>Postcode</FieldLabel>
          <Input defaultValue="1200-195" autoComplete="postal-code" />
        </Field>
        <Field>
          <FieldLabel>City</FieldLabel>
          <Input defaultValue="Lisbon" autoComplete="address-level2" />
        </Field>
      </div>
      <Field>
        <FieldLabel>Country</FieldLabel>
        <NativeSelect defaultValue="PT">
          <NativeSelectOption value="DE">Germany</NativeSelectOption>
          <NativeSelectOption value="PT">Portugal</NativeSelectOption>
          <NativeSelectOption value="ES">Spain</NativeSelectOption>
        </NativeSelect>
      </Field>
      <Label>
        <Checkbox defaultChecked />
        Bill to the same address
      </Label>
    </PreviewCard>
  );
}

function DeliveryCard() {
  return (
    <PreviewCard variant="plain" title="Delivery" description="What the shop offers at checkout.">
      <RadioGroup defaultValue="post" aria-label="Default delivery" className="flex flex-col">
        {[
          { value: "pickup", title: "Pick up at the studio", note: "Free, Tuesday to Saturday" },
          { value: "post", title: "Post, insured", note: "€7.50, 3–5 working days" },
          { value: "courier", title: "Courier in the city", note: "€12.00, next working day" },
        ].map((o, i) => (
          <Label key={o.value} className={cn("items-start gap-3 py-2.5", i > 0 && "border-t border-border")}>
            <Radio value={o.value} className="mt-0.5" />
            <span className="flex flex-col gap-0.5">
              <span>{o.title}</span>
              <span className="text-[13px] font-normal text-muted-foreground">{o.note}</span>
            </span>
          </Label>
        ))}
      </RadioGroup>
      <Field>
        <FieldLabel>Free delivery from</FieldLabel>
        <MoneyInput currency="EUR" locale="en-IE" defaultValue="80.00" />
      </Field>
    </PreviewCard>
  );
}

function ActivityCard() {
  return (
    <PreviewCard variant="region" title="Order #1052">
      <Timeline aria-label="Order #1052 history">
        <TimelineItem icon={<TruckIcon />}>
          <TimelineTitle>
            <strong>Sofia</strong> booked the post
          </TimelineTitle>
          <TimelineTime dateTime="2026-11-11T11:20">20 min ago</TimelineTime>
        </TimelineItem>
        <TimelineItem icon={<MessageSquareIcon />}>
          <TimelineTitle>
            <strong>Ines Duarte</strong> left a note
          </TimelineTitle>
          <TimelineTime dateTime="2026-11-11T09:30">09:30</TimelineTime>
          <TimelineContent>
            <TimelineComment>
              <p>Could the two mugs go in one box? They are a present.</p>
            </TimelineComment>
          </TimelineContent>
        </TimelineItem>
        <TimelineItem icon={<CircleCheckIcon />} status="success">
          <TimelineTitle>Paid by card</TimelineTitle>
          <TimelineTime dateTime="2026-11-11T09:12">09:12</TimelineTime>
          <TimelineContent>
            <TimelineChange field="Status" from="Unpaid" to={<Tag tone="success">Paid</Tag>} />
          </TimelineContent>
        </TimelineItem>
        <TimelineItem icon={<InboxIcon />}>
          <TimelineTitle>
            <strong>Ines Duarte</strong> placed the order
          </TimelineTitle>
          <TimelineTime dateTime="2026-11-11T09:10">09:10</TimelineTime>
        </TimelineItem>
      </Timeline>
    </PreviewCard>
  );
}

const invoiceLines = [
  { what: "Speckled mug", qty: 2, sum: "€64.00" },
  { what: "Gift wrap", qty: 1, sum: "€4.00" },
  { what: "Post, insured", qty: 1, sum: "€7.50" },
] as const;

function InvoiceCard() {
  return (
    <PreviewCard
      title="Invoice 2026-0412"
      description="Due 25 November"
      action={
        <Tag tone="warning" dot>
          Open
        </Tag>
      }
      footer={
        <div className="flex w-full justify-end gap-2">
          <Button variant="ghost">
            <DownloadIcon />
            PDF
          </Button>
          <Button variant="secondary">
            <MailIcon />
            Send
          </Button>
        </div>
      }
    >
      <ul className="m-0 flex list-none flex-col p-0">
        {invoiceLines.map((l, i) => (
          <li
            key={l.what}
            className={cn("flex items-baseline gap-2 py-2 text-sm", i > 0 && "border-t border-border")}
          >
            <span className="me-auto text-foreground">{l.what}</span>
            <span className="font-mono text-xs text-muted-foreground tabular-nums">× {l.qty}</span>
            <span className="w-16 text-end font-mono text-foreground tabular-nums">{l.sum}</span>
          </li>
        ))}
      </ul>
      <dl className="m-0 grid grid-cols-[1fr_auto] gap-x-3 gap-y-1 border-t border-border pt-3 text-sm">
        <dt className="text-muted-foreground">VAT 23%, included</dt>
        <dd className="m-0 text-end font-mono text-muted-foreground tabular-nums">€14.11</dd>
        <dt className="font-medium text-foreground">Total</dt>
        <dd className="m-0 text-end font-mono text-lg text-foreground tabular-nums">€75.50</dd>
      </dl>
    </PreviewCard>
  );
}

function RateClassCard() {
  return (
    <PreviewCard
      title="How was the class?"
      description="Wheel basics, Thursday evening."
      footer={
        <div className="flex w-full justify-end">
          <Button variant="secondary">
            <SendIcon className="rtl:-scale-x-100" />
            Send
          </Button>
        </div>
      }
    >
      <Field name="class-rating">
        <FieldLabel>Your rating</FieldLabel>
        <Rating defaultValue={4} />
      </Field>
      <Field>
        <FieldLabel>What would you change?</FieldLabel>
        <Textarea placeholder="More time at the wheel, a slower start …" className="min-h-24" />
      </Field>
    </PreviewCard>
  );
}

function OpenClassCard() {
  return (
    <PreviewCard variant="plain" title="Open a class">
      <Stepper
        orientation="vertical"
        aria-label="Open a class"
        value={2}
        steps={[
          { title: "Details", description: "Wheel basics, six evenings" },
          { title: "Dates", description: "Thursdays from 8 January" },
          { title: "Price and seats", description: "€240, eight seats" },
          { title: "Publish", description: "Shown in the shop and the newsletter" },
        ]}
      />
    </PreviewCard>
  );
}

const packing = [
  { label: "Two speckled mugs, wrapped", done: true },
  { label: "Card with the note", done: true },
  { label: "Box filled, nothing moves", done: false },
  { label: "Fragile label on top", done: false },
] as const;

function PackingCard() {
  return (
    <PreviewCard
      variant="region"
      title="Packing #1052"
      action={<span className="font-mono text-xs text-muted-foreground tabular-nums">2 / 4</span>}
    >
      <div className="flex flex-col gap-3">
        {packing.map((p) => (
          <Label key={p.label}>
            <Checkbox defaultChecked={p.done} />
            {p.label}
          </Label>
        ))}
      </div>
    </PreviewCard>
  );
}

function GiftCardCard() {
  return (
    <PreviewCard title="Gift card" description="Sold on 2 November, €50.00.">
      <div className="flex material-field items-center gap-2 rounded-control px-3 py-1.5">
        <GiftIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
        <span className="me-auto font-mono text-sm tracking-wider text-foreground">KILN-7Q4F-2MXA</span>
        <CopyButton value="KILN-7Q4F-2MXA" size="icon-sm" variant="ghost" />
      </div>
      <Meter value={32} max={50} label="Left to spend" format={{ style: "currency", currency: "EUR" }} />
    </PreviewCard>
  );
}

/**
 * In the order a person would read them; Masonry shares them out over the columns. The weights
 * are their heights at zon's shape in a four-column preview.
 */
const inUseTiles: Tile[] = [
  { key: "orders-bar", weight: 164, node: <OrdersBar /> },
  { key: "orders", weight: 412, node: <OrdersChartCard /> },
  { key: "firing", weight: 565, node: <FiringCard /> },
  { key: "stock", weight: 271, node: <StockCard /> },
  { key: "alert", weight: 122, node: <PaymentAlert /> },
  { key: "recent", weight: 468, node: <RecentOrdersCard /> },
  { key: "today", weight: 500, node: <TodayCard /> },
  { key: "takings", weight: 361, node: <TakingsCard /> },
  { key: "product", weight: 166, node: <ProductHeader /> },
  { key: "products", weight: 265, node: <ProductsCard /> },
  { key: "uploads", weight: 227, node: <UploadsCard /> },
  { key: "empty", weight: 439, node: <ClassesEmptyCard /> },
  { key: "channels", weight: 393, node: <ChannelsCard /> },
  { key: "quick", weight: 317, node: <QuickActionsCard /> },
  { key: "kilns", weight: 244, node: <KilnsCard /> },
  { key: "shipping", weight: 416, node: <ShippingCard /> },
  { key: "find", weight: 328, node: <FindCard /> },
  { key: "activity", weight: 471, node: <ActivityCard /> },
  { key: "classes", weight: 454, node: <ClassesCard /> },
  { key: "invoice", weight: 380, node: <InvoiceCard /> },
  { key: "notifications", weight: 382, node: <NotificationsCard /> },
  { key: "delivery", weight: 351, node: <DeliveryCard /> },
  { key: "packing", weight: 218, node: <PackingCard /> },
  { key: "help", weight: 413, node: <HelpCard /> },
  { key: "open-class", weight: 340, node: <OpenClassCard /> },
  { key: "new-product", weight: 379, node: <NewProductCard /> },
  { key: "rate", weight: 365, node: <RateClassCard /> },
  { key: "gift", weight: 200, node: <GiftCardCard /> },
  { key: "team", weight: 243, node: <TeamCard /> },
];

/* ── Page 02: the system, every token and part in the edited theme ──────────── */

function SwatchCard({
  title,
  tokens,
  palette,
}: {
  title: string;
  tokens: readonly ThemeToken[];
  palette: Record<string, ThemeColor>;
}) {
  const names = [...new Set(tokens.map((t) => t.name))];
  return (
    <PreviewCard title={title}>
      <ul className="m-0 grid list-none grid-cols-2 gap-x-3 gap-y-4 p-0">
        {names.map((name) => {
          const color = palette[name];
          return (
            <li key={name} className="flex min-w-0 flex-col gap-1.5">
              <span
                aria-hidden
                className="h-10 rounded-item border border-field-edge"
                style={{ background: `var(${name})` }}
              />
              <span className="truncate font-mono text-[11px] text-foreground" title={name}>
                {name}
              </span>
              <span className="truncate font-mono text-[10px] text-muted-foreground">
                {color ? formatThemeColor(color, "hex") : ""}
              </span>
            </li>
          );
        })}
      </ul>
    </PreviewCard>
  );
}

function TypeCard() {
  return (
    <PreviewCard title="Type" description="Three faces, three jobs.">
      <div className="flex flex-col gap-1.5">
        <span className="eyebrow">Licht · headlines, weight 300</span>
        <p className="m-0 font-heading text-4xl leading-tight font-light text-foreground">
          Thrown, trimmed, fired.
        </p>
      </div>
      <div className="flex flex-col gap-1.5 border-t border-border pt-4">
        <span className="eyebrow">Licht Sans · reading and controls</span>
        <p className="m-0 text-[15px] text-foreground-soft">
          Every piece is thrown by hand in the studio, dried for a week and fired twice, so no two are quite
          the same.
        </p>
      </div>
      <div className="flex flex-col gap-1.5 border-t border-border pt-4">
        <span className="eyebrow">Licht Mono · labels and figures</span>
        <p className="m-0 font-mono text-sm text-foreground tabular-nums">#1052 · €64.00 · 1,240 °C · W39</p>
      </div>
    </PreviewCard>
  );
}

function ButtonsCard() {
  return (
    <PreviewCard title="Buttons" description="One primary per view; the rest raised or flat.">
      <div className="flex flex-wrap items-center gap-2">
        <Button>Primary</Button>
        <Button variant="secondary">Secondary</Button>
        <Button variant="ghost">Ghost</Button>
        <Button variant="destructive">Destructive</Button>
        <Button variant="link">Link</Button>
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Button variant="secondary" size="sm">
          Small
        </Button>
        <Button variant="secondary">Default</Button>
        <Button variant="secondary" size="lg">
          Large
        </Button>
        <Button variant="secondary" size="icon" aria-label="Add">
          <PlusIcon />
        </Button>
        <Button variant="secondary" disabled>
          Disabled
        </Button>
      </div>
    </PreviewCard>
  );
}

function FieldsCard() {
  return (
    <PreviewCard title="Fields" description="Recessed, with a label above and help below.">
      <Field>
        <FieldLabel>Studio name</FieldLabel>
        <Input defaultValue="Kiln" />
        <FieldDescription>Shown on receipts and in the shop.</FieldDescription>
      </Field>
      <Field error="Enter an email address, such as studio@kiln.example.">
        <FieldLabel>Email</FieldLabel>
        <Input defaultValue="studio@" />
        <FieldError />
      </Field>
      <div className="grid grid-cols-2 gap-3">
        <Field>
          <FieldLabel>Currency</FieldLabel>
          <NativeSelect defaultValue="eur">
            <NativeSelectOption value="eur">EUR</NativeSelectOption>
            <NativeSelectOption value="gbp">GBP</NativeSelectOption>
          </NativeSelect>
        </Field>
        <Field disabled>
          <FieldLabel>VAT number</FieldLabel>
          <Input placeholder="Not set" />
        </Field>
      </div>
    </PreviewCard>
  );
}

const statusTags = [
  { variant: "success", label: "Paid", icon: CircleCheckIcon, token: "--success" },
  { variant: "warning", label: "Unpaid", icon: CircleAlertIcon, token: "--warning" },
  { variant: "info", label: "New", icon: InfoIcon, token: "--info" },
  { variant: "destructive", label: "Failed", icon: OctagonXIcon, token: "--destructive" },
] as const;

const tones = ["blue", "aqua", "violet", "magenta", "orange", "lime"] as const;

function TagsCard() {
  return (
    <PreviewCard title="Tags" description="Grey by default; colour only for a status or a category.">
      <div className="flex flex-wrap gap-2">
        <Tag>Default</Tag>
        <Tag variant="muted">Muted</Tag>
        <Tag variant="outline">Outline</Tag>
      </div>
      <div className="flex flex-wrap gap-2">
        {statusTags.map((s) => (
          <Tag key={s.variant} tone={s.variant} dot>
            {s.label}
          </Tag>
        ))}
      </div>
      <div className="flex flex-wrap gap-2">
        {tones.map((t) => (
          <Tag key={t} tone={t} dot>
            {t[0]!.toUpperCase() + t.slice(1)}
          </Tag>
        ))}
      </div>
    </PreviewCard>
  );
}

function StatusCard() {
  return (
    <PreviewCard title="Status at work" description="One meaning each, always with words.">
      <div className="flex flex-col">
        {statusTags.map((s, i) => (
          <div
            key={s.variant}
            className={cn("flex items-center gap-2.5 py-2", i > 0 && "border-t border-border")}
          >
            <s.icon aria-hidden className="size-4" style={{ color: `var(${s.token})` }} />
            <span className="text-sm text-foreground">{s.label}</span>
            <span className="ms-auto font-mono text-xs text-muted-foreground">{s.token}</span>
          </div>
        ))}
      </div>
      <Progress value={64} tone="success" label="Orders paid" showValue />
      <Progress value={38} tone="destructive" label="Upload failed at 38%" showValue />
    </PreviewCard>
  );
}

function ChoicesCard() {
  return (
    <PreviewCard title="Choices" description="Checked controls take the primary fill.">
      <div className="grid grid-cols-2 gap-x-4 gap-y-3">
        <Label>
          <Checkbox defaultChecked />
          Glazed
        </Label>
        <Label>
          <Checkbox />
          Signed
        </Label>
        <Label>
          <Checkbox indeterminate />
          Some sizes
        </Label>
        <Label>
          <Checkbox disabled />
          Gift wrap
        </Label>
      </div>
      <RadioGroup
        defaultValue="matte"
        aria-label="Finish"
        className="flex flex-row flex-wrap gap-4 border-t border-border pt-4"
      >
        <Label>
          <Radio value="matte" />
          Matte
        </Label>
        <Label>
          <Radio value="satin" />
          Satin
        </Label>
        <Label>
          <Radio value="gloss" />
          Gloss
        </Label>
      </RadioGroup>
      <div className="flex flex-wrap gap-x-6 gap-y-3 border-t border-border pt-4">
        <Label>
          <Switch defaultChecked />
          On
        </Label>
        <Label>
          <Switch />
          Off
        </Label>
        <Label>
          <Switch disabled />
          Disabled
        </Label>
      </div>
    </PreviewCard>
  );
}

function GroupsCard() {
  const { container } = usePortal();
  const [page, setPage] = React.useState(2);
  return (
    <PreviewCard
      title="Groups and overlays"
      description="Joined buttons, toggles, pages, and what opens over them."
    >
      <ButtonGroup aria-label="Piece actions">
        <Button variant="secondary">
          <PencilIcon />
          Edit
        </Button>
        <Button variant="secondary">
          <CopyIcon />
          Duplicate
        </Button>
        <Button variant="secondary" size="icon" aria-label="Archive">
          <ArchiveIcon />
        </Button>
      </ButtonGroup>
      <div className="flex flex-wrap items-center gap-2">
        <ToggleGroup defaultValue={["week"]} aria-label="Period">
          <ToggleGroupItem value="day">Day</ToggleGroupItem>
          <ToggleGroupItem value="week">Week</ToggleGroupItem>
          <ToggleGroupItem value="month">Month</ToggleGroupItem>
        </ToggleGroup>
        <Toggle defaultPressed aria-label="Show grid">
          <LayoutGridIcon />
          Grid
        </Toggle>
      </div>
      <Pagination size="sm" page={page} pageCount={6} onPageChange={setPage} />
      <div className="flex flex-wrap items-center gap-2 border-t border-border pt-4">
        <Menu>
          <MenuTrigger render={<Button variant="secondary" />}>
            Menu
            <ChevronDownIcon />
          </MenuTrigger>
          <MenuContent portal={{ container }}>
            <MenuItem>
              <PencilIcon />
              Rename
            </MenuItem>
            <MenuItem>
              <CopyIcon />
              Duplicate
            </MenuItem>
            <MenuSeparator />
            <MenuItem variant="destructive">
              <XIcon />
              Delete
            </MenuItem>
          </MenuContent>
        </Menu>
        <Popover>
          <PopoverTrigger render={<Button variant="secondary" />}>Popover</PopoverTrigger>
          <PopoverContent portal={{ container }}>
            <PopoverTitle>Glaze notes</PopoverTitle>
            <PopoverDescription>Celadon runs at 1,240 °C. Keep it off the bottom 5 mm.</PopoverDescription>
          </PopoverContent>
        </Popover>
        <Dialog>
          <DialogTrigger render={<Button variant="secondary" />}>Dialog</DialogTrigger>
          <DialogContent portal={{ container }} size="sm">
            <DialogHeader>
              <DialogTitle>Close the studio for a day?</DialogTitle>
              <DialogDescription>
                Classes that day are cancelled and everyone booked gets an email.
              </DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <DialogClose render={<Button variant="secondary" />}>Keep it open</DialogClose>
              <DialogClose render={<Button />}>Close for the day</DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>
        <span className="ms-auto flex items-center gap-1.5 text-xs text-muted-foreground">
          Search <KbdShortcut keys={["mod", "K"]} />
        </span>
      </div>
    </PreviewCard>
  );
}

const toneData = [
  { tone: "blue", pieces: 46 },
  { tone: "aqua", pieces: 31 },
  { tone: "violet", pieces: 18 },
  { tone: "magenta", pieces: 12 },
  { tone: "orange", pieces: 25 },
  { tone: "lime", pieces: 9 },
];

const toneConfig = Object.fromEntries(
  tones.map((t) => [t, { label: t[0]!.toUpperCase() + t.slice(1), color: `var(--tone-${t})` }]),
) satisfies ChartConfig;

/** The two looks of BottomNav on a strip of page each, live: tap, or press and drag the mark. */
function BottomNavCard() {
  const [capsule, setCapsule] = React.useState("shop");
  const [bar, setBar] = React.useState("shop");
  const items = (
    <>
      <BottomNavItem value="shop" icon={<BottomNavShopIcon />} label="Shop" />
      <BottomNavItem value="orders" icon={<PackageIcon />} label="Orders" badge={3} />
      <BottomNavItem value="classes" icon={<BottomNavClassesIcon />} label="Classes" />
      <BottomNavItem value="account" icon={<BottomNavAccountIcon />} label="Account" />
    </>
  );
  return (
    <PreviewCard
      title="Bottom nav"
      description="A phone's places, as a capsule and as a bar. Tap, or drag the mark."
    >
      <div className="flex flex-col gap-3 [--bottom-nav-bar:calc(var(--control-h-lg)+12px)]">
        {/* Each strip is as tall as its bar, which follows the control height: the capsule with its
            8px above and 16px below, the bar with its hairline, and the strips' 1px edges. */}
        <div className="relative h-[calc(var(--bottom-nav-bar)+26px)] overflow-hidden rounded-item border border-border/60 bg-background">
          <BottomNav
            variant="capsule"
            position="absolute"
            aria-label="Kiln, capsule"
            value={capsule}
            onValueChange={setCapsule}
          >
            {items}
          </BottomNav>
        </div>
        <div className="relative h-[calc(var(--bottom-nav-bar)+3px)] overflow-hidden rounded-item border border-border/60 bg-background">
          <BottomNav position="absolute" aria-label="Kiln, bar" value={bar} onValueChange={setBar}>
            {items}
          </BottomNav>
        </div>
      </div>
    </PreviewCard>
  );
}

function TonesChartCard() {
  return (
    <PreviewCard title="Tones in a chart" description="Six hues for things people must tell apart.">
      <ChartContainer config={toneConfig} className="aspect-auto h-40" aria-label="Six category tones">
        <BarChart data={toneData} margin={{ top: 4, right: 4, left: 0, bottom: 0 }}>
          <CartesianGrid vertical={false} />
          <XAxis dataKey="tone" hide />
          <YAxis width={24} tickMargin={4} />
          <ChartTooltip content={<ChartTooltipContent nameKey="tone" hideLabel />} />
          <Bar dataKey="pieces" radius={[3, 3, 0, 0]} maxBarSize={32} isAnimationActive={false}>
            {toneData.map((d) => (
              <Cell key={d.tone} fill={`var(--color-${d.tone})`} />
            ))}
          </Bar>
        </BarChart>
      </ChartContainer>
      <div className="flex flex-wrap gap-2">
        {toneData.map((d) => (
          <Tag key={d.tone} tone={d.tone as (typeof tones)[number]} dot>
            {toneConfig[d.tone]!.label} · {d.pieces}
          </Tag>
        ))}
      </div>
    </PreviewCard>
  );
}

const radii = [
  { token: "--radius-card", label: "Cards" },
  { token: "--radius-button", label: "Buttons" },
  { token: "--radius-control", label: "Fields" },
  { token: "--radius-item", label: "Items" },
  { token: "--radius-checkbox", label: "Checkboxes" },
];

/** A shape's radii in px, by token: the button's scaled, the rest at zon's offsets from it. */
function radiiOf(shape: ThemeShape): Record<string, number> {
  const tokens = themeShapeTokens(shape);
  return Object.fromEntries(radii.map((r) => [r.token, parseInt(tokens[r.token] ?? "0", 10)]));
}

function CornersCard({ shape }: { shape: ThemeShape }) {
  const px = radiiOf(shape);
  return (
    <PreviewCard
      title="Corners"
      description={`Buttons at ${Math.round(shape.corners * 100)}% of zon's 12px; the rest keep their distance from them. Regions stay square.`}
    >
      <ul className="m-0 grid list-none grid-cols-5 gap-2 p-0">
        {radii.map((r) => (
          <li key={r.token} className="flex min-w-0 flex-col items-center gap-1.5">
            <span
              aria-hidden
              className="size-12 border-s-2 border-t-2 border-foreground-soft"
              style={{ borderStartStartRadius: `var(${r.token})` }}
            />
            <span className="text-xs text-foreground">{r.label}</span>
            <span className="font-mono text-[10px] text-muted-foreground tabular-nums">{px[r.token]}px</span>
          </li>
        ))}
      </ul>
    </PreviewCard>
  );
}

function HeightsCard({ shape }: { shape: ThemeShape }) {
  const h = themeHeights(shape.controlHeight);
  const rows = [
    { size: "sm" as const, label: "Dense", px: h.sm },
    { size: "default" as const, label: "Default", px: h.default },
    { size: "lg" as const, label: "Prominent", px: h.lg },
  ];
  return (
    <PreviewCard
      title="Density"
      description="Every button, field and select takes these heights; padding, gaps and type follow."
    >
      {rows.map((r) => (
        <div key={r.size} className="flex items-center gap-3">
          <span className="w-24 shrink-0 font-mono text-xs text-muted-foreground tabular-nums">
            {r.label} {r.px}
          </span>
          {r.size !== "lg" && <Input size={r.size} placeholder="Field" aria-label={`${r.label} field`} />}
          <Button variant="secondary" size={r.size} className="shrink-0">
            Button
          </Button>
        </div>
      ))}
    </PreviewCard>
  );
}

function AlertsCard() {
  return (
    <PreviewCard
      variant="plain"
      title="Alerts"
      description="Square regions; the colour is on the icon and title."
    >
      <Alert>
        <InfoIcon />
        <AlertTitle>Default</AlertTitle>
        <AlertDescription>The studio is closed on 24 December.</AlertDescription>
      </Alert>
      <Alert tone="success">
        <CircleCheckIcon />
        <AlertTitle>Success</AlertTitle>
        <AlertDescription>Order #1052 is paid.</AlertDescription>
      </Alert>
      <Alert tone="destructive">
        <OctagonXIcon />
        <AlertTitle>Destructive</AlertTitle>
        <AlertDescription>The label printer is offline.</AlertDescription>
      </Alert>
    </PreviewCard>
  );
}

function ItemsCard() {
  return (
    <PreviewCard title="Items" description="Flat with hairlines, outlined or raised.">
      {(["default", "outline", "raised"] as const).map((variant) => (
        <Item key={variant} size="sm" variant={variant}>
          <ItemMedia variant="icon">
            <PackageIcon />
          </ItemMedia>
          <ItemContent>
            <ItemTitle className="capitalize">{variant}</ItemTitle>
            <ItemDescription>Ash-glazed bowl · 6 in stock</ItemDescription>
          </ItemContent>
          <ItemActions>
            <Kbd>↵</Kbd>
          </ItemActions>
        </Item>
      ))}
    </PreviewCard>
  );
}

function RangesCard() {
  return (
    <PreviewCard title="Ranges" description="Recessed tracks, the foreground ink on them.">
      <Progress value={72} label="Glaze firing" showValue />
      <Meter value={0.4} label="Clay left" showValue format={{ style: "percent" }} />
      <Slider defaultValue={[1180, 1240]} min={900} max={1300} step={10} aria-label="Firing range" />
      <div className="flex items-center gap-3">
        <Avatar name="Mara Kühn" size="sm" />
        <Rating readOnly size="sm" value={4.5} />
        <span className="ms-auto font-mono text-xs text-muted-foreground tabular-nums">4.5 / 5</span>
      </div>
    </PreviewCard>
  );
}

/** Page 02 follows the colours and the shape, so it is built again when they change. */
function systemTiles(palette: Record<string, ThemeColor>, shape: ThemeShape): Tile[] {
  const groups = themeTokenGroups.map((g) => ({
    key: `tokens-${g.title}`,
    weight: 80 + Math.ceil(new Set(g.tokens.map((t) => t.name)).size / 2) * 84,
    node: <SwatchCard title={g.title} tokens={g.tokens} palette={palette} />,
  }));
  return [
    groups[0]!,
    { key: "type", weight: 560, node: <TypeCard /> },
    { key: "buttons", weight: 388, node: <ButtonsCard /> },
    groups[1]!,
    { key: "fields", weight: 426, node: <FieldsCard /> },
    { key: "tags", weight: 312, node: <TagsCard /> },
    ...groups.slice(2, 4),
    { key: "status", weight: 370, node: <StatusCard /> },
    { key: "choices", weight: 370, node: <ChoicesCard /> },
    ...groups.slice(4),
    { key: "tones", weight: 416, node: <TonesChartCard /> },
    { key: "alerts", weight: 368, node: <AlertsCard /> },
    { key: "items", weight: 396, node: <ItemsCard /> },
    { key: "ranges", weight: 287, node: <RangesCard /> },
    { key: "groups", weight: 457, node: <GroupsCard /> },
    { key: "bottom-nav", weight: 300, node: <BottomNavCard /> },
    { key: "corners", weight: 245, node: <CornersCard shape={shape} /> },
    { key: "heights", weight: 270, node: <HeightsCard shape={shape} /> },
  ];
}

export function ThemeEditor({ createCommand }: ThemeEditorProps = {}) {
  const [state, setState] = React.useState<Saved>(load);
  const [mode, setMode] = React.useState<Mode>(() =>
    typeof document !== "undefined" && document.documentElement.classList.contains("dark") ? "dark" : "light",
  );
  const [selected, setSelected] = React.useState<string | null>(null);
  const [onlyChanges, setOnlyChanges] = React.useState(true);
  const [format, setFormat] = React.useState<Format>("oklch");
  const [page, setPage] = React.useState<PreviewPage>("use");
  const [root, setRoot] = React.useState<HTMLDivElement | null>(null);
  const wide = useWide(root);
  // The controls follow the pointer at once; everything the colours feed (the palette, the
  // summary, the token list, the preview) follows a step behind, and skips steps while busy.
  const shown = React.useDeferredValue(state);
  const preset = state.preset;
  const code = React.useMemo(() => encodeThemePreset(preset), [preset]);

  // Saved once the controls rest, not on every step of a drag.
  React.useEffect(() => {
    const timer = window.setTimeout(() => {
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
      } catch {
        /* private window or blocked storage: the editor still works, it just forgets */
      }
    }, 300);
    return () => window.clearTimeout(timer);
  }, [state]);

  const themes = React.useMemo(
    () => ({ light: themePalette(shown.preset, "light"), dark: themePalette(shown.preset, "dark") }),
    [shown.preset],
  );
  const values = React.useMemo<ThemeValues>(
    () => themeFromPreset(shown.preset, { format, onlyChanges }),
    [shown.preset, format, onlyChanges],
  );
  // How many text colours fall below their contrast in the theme shown.
  const failing = React.useMemo(() => countFailing(themes[mode]), [themes, mode]);

  // The preview's colours go straight onto its element as custom properties, so a drag
  // restyles it without React rendering its components again.
  const palette = themes[mode];
  const paletteRef = React.useRef(palette);
  const shape = shown.preset.shape;
  const shapeRef = React.useRef(shape);
  paletteRef.current = palette;
  shapeRef.current = shape;
  const previewEl = React.useRef<HTMLDivElement | null>(null);
  const appliedShape = React.useRef("");
  const restyle = React.useCallback(() => {
    const el = previewEl.current;
    if (!el) return;
    // A new height or new corners change how tall the cards are. The card at the top of the view
    // stays where it is, so what you were looking at stays in front of you.
    const key = JSON.stringify(shapeRef.current);
    const anchor = key !== appliedShape.current ? findAnchor(el) : null;
    appliedShape.current = key;
    applyPalette(el, paletteRef.current, shapeRef.current);
    if (anchor) keepAnchor(anchor);
  }, []);
  const attachPreview = React.useCallback(
    (el: HTMLDivElement | null) => {
      previewEl.current = el;
      restyle();
    },
    [restyle],
  );
  // Restyling the whole preview is the expensive part of a change, so it happens at most every
  // PREVIEW_INTERVAL ms, always ending on the latest colours.
  const applied = React.useRef(0);
  const pending = React.useRef(0);
  React.useEffect(() => {
    const run = () => {
      applied.current = performance.now();
      restyle();
    };
    const wait = PREVIEW_INTERVAL - (performance.now() - applied.current);
    window.clearTimeout(pending.current);
    pending.current = window.setTimeout(() => requestAnimationFrame(run), Math.max(0, wait));
    return () => window.clearTimeout(pending.current);
  }, [palette, shape, restyle]);

  const update = React.useCallback(
    (next: (s: Saved) => Saved) =>
      setState((s) => {
        const out = next(s);
        return { ...out, preset: normalizeThemePreset(out.preset) };
      }),
    [],
  );
  const setSettings = React.useCallback(
    (patch: Partial<ThemeSettings>) =>
      update((s) => ({ ...s, preset: { ...s.preset, settings: { ...s.preset.settings, ...patch } } })),
    [update],
  );
  const setShape = React.useCallback(
    (patch: Partial<ThemeShape>) =>
      update((s) => ({ ...s, preset: { ...s.preset, shape: { ...s.preset.shape, ...patch } } })),
    [update],
  );
  const keepSeed = React.useCallback(
    (seed: Seed, keep: boolean) =>
      update((s) => ({ ...s, preset: { ...s.preset, seeds: { ...s.preset.seeds, [seed]: keep } } })),
    [update],
  );
  // A family picked gives its seed a colour from it at once, kept or not: it was asked for.
  const pickFamily = React.useCallback(
    (seed: Seed, id: string) =>
      update((s) => {
        const family = familyOf(seed, id);
        const { [seed]: _, ...families } = s.families;
        return {
          ...s,
          families: family ? { ...families, [seed]: id } : families,
          preset: {
            ...s.preset,
            settings: { ...s.preset.settings, ...draw(seed, family, s.preset.settings) },
          },
        };
      }),
    [update],
  );
  const onShuffle = React.useCallback(
    () =>
      update((s) => ({
        ...s,
        preset: { ...s.preset, settings: shuffle(s.preset.settings, s.preset.seeds, s.families) },
      })),
    [update],
  );
  const loadCode = React.useCallback((next: ThemePreset) => setState((s) => ({ ...s, preset: next })), []);
  const reset = React.useCallback(() => setState(empty), []);
  const unpinAll = React.useCallback(
    () => update((s) => ({ ...s, preset: { ...s.preset, pinned: { light: {}, dark: {} } } })),
    [update],
  );
  const pin = React.useCallback(
    (name: string, color: ThemeColor) =>
      update((s) => ({
        ...s,
        preset: {
          ...s.preset,
          pinned: { ...s.preset.pinned, [mode]: { ...s.preset.pinned[mode], [name]: color } },
        },
      })),
    [mode, update],
  );
  const unpin = React.useCallback(
    (name: string) =>
      update((s) => {
        const { [name]: _, ...rest } = s.preset.pinned[mode];
        return { ...s, preset: { ...s.preset, pinned: { ...s.preset.pinned, [mode]: rest } } };
      }),
    [mode, update],
  );

  const pins = Object.keys(preset.pinned.light).length + Object.keys(preset.pinned.dark).length;

  const controls = (
    <Controls
      preset={preset}
      palette={palette}
      families={state.families}
      failing={failing}
      mode={mode}
      wide={wide}
      onSettings={setSettings}
      onShape={setShape}
      onKeep={keepSeed}
      onFamily={pickFamily}
      onUnpinAll={unpinAll}
      tokens={
        <TokenList
          palette={palette}
          pinned={preset.pinned[mode]}
          mode={mode}
          selected={selected}
          onSelect={setSelected}
          onPin={pin}
          onUnpin={unpin}
        />
      }
    />
  );

  return (
    <div ref={setRoot} data-slot="theme-editor" className="w-full">
      <div
        className={cn(
          "flex w-full surface-container",
          wide ? "h-(--theme-editor-height,780px) overflow-hidden" : "flex-col",
        )}
      >
        <aside
          aria-label="Theme settings"
          className={cn(
            "@container/menu flex flex-col",
            wide ? "w-[340px] shrink-0 border-e border-border" : "border-b border-border",
          )}
        >
          <MenuHeader isZon={code === ZON_CODE} mode={mode} onMode={setMode} onReset={reset} />
          {wide ? <ScrollArea className="min-h-0 flex-1">{controls}</ScrollArea> : controls}
          <MenuFooter
            code={code}
            pins={pins}
            values={values}
            onLoad={loadCode}
            onShuffle={onShuffle}
            onlyChanges={onlyChanges}
            onOnlyChanges={setOnlyChanges}
            format={format}
            onFormat={setFormat}
            createCommand={createCommand}
          />
        </aside>
        <Preview
          mode={mode}
          page={page}
          onPage={setPage}
          palette={palette}
          shape={shape}
          attach={attachPreview}
          className={wide ? "min-h-0 flex-1 overflow-auto" : undefined}
        />
      </div>
    </div>
  );
}
```

Makes zon's theme your own (colours, control height, corners) without touching components. Edit on the left, preview a real app on the right, take it away as a preset code, `theme.json`, CSS or an AI prompt.

## Usage

The code is the whole theme in 16 letters and digits, such as `Z100CC8PWCHOK8M4` (zon's own). Give it to the provider:

```tsx
import { ThemeProvider } from "@zonsh/ui";

<ThemeProvider preset="Z11ARFCXWTUPYKES">
  <App />
</ThemeProvider>;
```

- `preset` — a code, preset or `theme.json` (also on `ThemeScope`).
- `themeFromPreset(code).css` — the theme as CSS.
- `themePresetFromColor(colour)` — a preset from one brand colour.

The provider adds the stylesheet to `<head>` at runtime; an unreadable code keeps zon's theme and warns in development. For a server-rendered first paint, use `themeFromPreset` (server-safe):

```tsx
import { themeFromPreset } from "@zonsh/ui";

const theme = themeFromPreset("Z11ARFCXWTUPYKES");

// In <head>, after the library's stylesheet (a Next.js root layout, say):
<style dangerouslySetInnerHTML={{ __html: theme.css }} />;
```

`theme.css` goes after `@import "@zonsh/ui/styles.css";`; `theme.light`, `theme.dark` and `theme.shape` are token maps. An agent given a code pastes `themeFromPreset(code).css`.

## When to use

- A product's own colours (a warmer paper, a tinted slate, a coloured primary), handed on as a code or data.
- One brand colour needs no editor: `themePresetFromColor("#c2410c")` or `pnpm create zon@latest theme --color "#c2410c"` (see Theme, "Your own colour"); open its code here to fine-tune.
- Not for one-off colours in a page: use semantic tokens.

## The editor

**The menu (left).** Three groups that between them hold every colour: **Background** (the greys' tint and the ground: page, surfaces, edges, text), **Accent** (the primary, checked controls and the focus outline) and **Categories** (the six category tones and the status colours' vividness and hue). Each row shows the group's colours, its **family** and **Keep**. **Shuffle** draws each group from its family (**Any**, or Neutral, Stone, Slate, Red … Rose); picking one sets it at once. **Keep** leaves the whole group out of Shuffle, so with all three kept Shuffle changes nothing. Single colours are set in **Advanced**.

**Corners** steps the button's radius by 25% of zon's 12px (0 to 200%), other radii keeping their distance as nested shapes do. **Density** sets the default control height in 4px steps (30 to 46, Dense to Spacious). Press a row for its slider, drag along it, or use the arrows. **Advanced** holds the generator's sliders and every token (set by L, C, H or pasted, then pinned). Top: **Back to zon**, Light or Dark, and contrast warnings. Bottom: the **preset code**, **Open preset**, **Shuffle**, **Use this theme**.

**The preview (right)**: **01 In use** is Kiln, a ceramics studio's app, in real-size fragments; **02 System** shows every token, face, button, field, tag, control, overlay and the shape. Overlays open inside it, in the new colours. Tiles sit in one to five columns (each at least 240px) and keep their column; below 896px the menu sits above. Text below 4.5:1 says so and offers a fix.

**Use this theme** gives each way to take it with a copy button: the code, `<ThemeProvider preset="…">`, the create command, `theme.json`, CSS and an AI prompt (only changes, OKLCH or hex, if you like). Work is kept in this browser; the code leaves out families, which only steer Shuffle.

## Exports

### The export

The export is a set of token overrides. Paste the CSS after the library's stylesheet:

```css
@import "tailwindcss";
@import "@zonsh/ui/styles.css";

:root,
.theme-light {
  --background: oklch(0.985 0.012 80);
  --primary-fill: oklch(0.45 0.162 265);
}

.dark,
[data-theme="dark"],
.theme-dark {
  --background: oklch(0.07 0.012 80);
  --primary-fill: oklch(0.74 0.162 265);
}
```

Always shape, light, dark, one token per line under group comments, no dates.

### theme.json: a theme to commit

Commit the JSON as `theme.json` so changes get reviewed, and give it to the provider:

```tsx
import { ThemeProvider } from "@zonsh/ui";
import theme from "./theme.json";

<ThemeProvider preset={theme}>
  <App />
</ThemeProvider>;
```

```json
{
  "name": "zon theme",
  "for": "@zonsh/ui",
  "version": 1,
  "preset": "Z11ARFCXWTUPYKES",
  "shape": {
    "--density": "1.105",
    "--control-h": "42px"
  },
  "light": {
    "--background": "oklch(0.974 0.012 255)",
    "--foreground": "oklch(0.145 0.012 255)"
  },
  "dark": {
    "--background": "oklch(0.07 0.012 255)"
  }
}
```

The code is the theme; `shape`, `light` and `dark` spell out its tokens in a fixed order, so diffs show changed tokens and rewrites without changes have none. `themeFromPreset(preset).json` writes it (a build script, a CI check).

A hand-edited value wins and counts as pinned; text on an edited ground still moves until it reads, and hover fills follow. A file of changes only reads as the whole theme. An unreadable file (another version, an unknown token, a non-colour) throws, or in the provider keeps zon's theme and warns why.

## The preset code

A code is the generator's inputs, not its output, so it stays short and expands to every token in both themes:

| Part  | Characters | Holds                                                                                                                                                                                                       |
| ----- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Z1`  | 2          | zon, format version 1                                                                                                                                                                                       |
| Body  | 13         | Which seeds were kept, the greys' tint and hue, the primary's colour and hue, the vividness and turn of the tones and status colours, the ground, and the height and corner steps, as one number in base 36 |
| Pins  | 8 each     | A token pinned by hand: its theme, which token, and its lightness, chroma, hue and alpha                                                                                                                    |
| Check | 1          | A weighted sum of the others, so a mistyped character is caught                                                                                                                                             |

Letters and digits only, case-insensitive; spaces and hyphens are ignored. Each value is held in the step its control moves in (tint to 0.001, hues to 1°, percentages to 1%, pinned lightness and chroma to 0.001), so a code loads exactly the theme it was copied from. Version 1 is frozen: a `Z1` code expands to the same tokens in every release, from zon's colours when it was made; a later format gets a new version, read beside this one. The one exception is readability: a generated text colour found below its ratio on a ground it sits on may move in a later release until it reads. Pinned colours never move.

`themeFromPreset` and `themePresetFromColor` (with the `ThemePreset` type) come from `@zonsh/ui`, for an app that applies a theme. The rest of the engine (reading and writing codes, the generator, the colour helpers, the geometry tokens) is `@zonsh/ui/theme`, plain code a server can run:

```ts
import { decodeThemePreset, encodeThemePreset, themePalette } from "@zonsh/ui/theme";
```

| Function                                                                                | Does                                                                                                                                                                                                                                                                                                                          |
| --------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `themeFromPreset(codeOrPresetOrFile, { format?, onlyChanges?, scope? })`                | `{ code, light, dark, shape, css, json }`. `format` is `"oklch"` (default) or `"hex"`; `onlyChanges` leaves out what equals zon's (default `false`, so the theme looks the same on any later zon stylesheet); `scope` writes `css` for one area, `[data-theme-scope="…"]`, instead of the page; `json` is the theme.json text |
| `themeScopeStyle(theme, "light" \| "dark")`                                             | One scheme's tokens and the shape as an inline style, for an area that is always light or always dark; see Theme, "One area of a page"                                                                                                                                                                                        |
| `isThemeFile(value)`, `THEME_FILE_VERSION`                                              | Whether a value is a theme.json file; the file format it reads and writes (1)                                                                                                                                                                                                                                                 |
| `themePresetFromColor(colour, { neutral?, corners?, density?, controlHeight? })`        | A preset from one brand colour and plain choices, for people and agents who don't need the editor; see Theme, "Your own colour"                                                                                                                                                                                               |
| `decodeThemePreset(code)`                                                               | The `ThemePreset` a code holds; throws a `ThemePresetError` saying why for anything else                                                                                                                                                                                                                                      |
| `encodeThemePreset(preset)`                                                             | The code for a preset, after `normalizeThemePreset` moves it onto the steps a code holds                                                                                                                                                                                                                                      |
| `themePalette(preset, "light" \| "dark")`                                               | Every colour token of one theme, as OKLCH objects                                                                                                                                                                                                                                                                             |
| `themeShapeTokens(shape)`, `themeHeights(controlHeight)`, `themeDensity(controlHeight)` | The geometry tokens for a shape; the dense, default and prominent heights for a default control height; the `--density` factor for it (1 at 38px)                                                                                                                                                                             |
| `themeTokenGroups`, `zonThemeTokens`, `zonThemePreset`                                  | The tokens a theme sets, with their contrast pairs; zon's values for them; zon's own preset                                                                                                                                                                                                                                   |
| `themeContrast`, `fixThemeContrast`, `parseThemeColor`, `formatThemeColor`              | The colour helpers the editor uses: WCAG ratio, the nearest lightness that reaches one, reading any CSS colour (hex, `rgb()`, `hsl()`, `oklch()`, names) and writing OKLCH and hex                                                                                                                                            |

## How it generates

| Setting         | Changes                                                                                                                                                                                                                                                                                                                                                                                                        |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Background seed | Tint hue from its hue, tint from its chroma (a grey seed keeps the greys neutral)                                                                                                                                                                                                                                                                                                                              |
| Accent seed     | Primary hue from its hue, primary colour from its chroma                                                                                                                                                                                                                                                                                                                                                       |
| Categories seed | Turns the tones so blue lands on its hue; vividness from its chroma                                                                                                                                                                                                                                                                                                                                            |
| Ground          | The page, surfaces, edges and charts: a deeper paper in light, a lifted charcoal in dark                                                                                                                                                                                                                                                                                                                       |
| Tint, Tint hue  | Every grey (ground, ink, borders, the control and field material) takes this chroma                                                                                                                                                                                                                                                                                                                            |
| Accent colour   | The primary button, checked controls and the focus outline, from grey to a full colour                                                                                                                                                                                                                                                                                                                         |
| Vividness       | The chroma of the four status colours and six tones, against zon's                                                                                                                                                                                                                                                                                                                                             |
| Turn the tones  | Moves the six tones round the whole hue circle together                                                                                                                                                                                                                                                                                                                                                        |
| Status hue      | Moves the four status colours together by up to 12°, so green, amber, blue and red keep meaning                                                                                                                                                                                                                                                                                                                |
| Density         | Dense, Compact, Default, Comfortable or Spacious: the default height of buttons, fields and selects (30, 34, 38, 42 or 46px), the dense and prominent sizes in zon's proportions (24 / 30 / 36 at Dense) and the round icon button 2px under the default; the padding, gaps and Tailwind sizes inside every component scale with it (`--density`, 0.79 to 1.21) and the type by half as much, never under 10px |
| Corners         | The button's radius, scaled from zon's 12px in steps of 25% (0 square, 100% zon's, 200% twice as round); the others keep zon's offsets from it — fields 2px less, items 5, checkboxes 7, cards 8px more — never below 0, and at 0 everything is square, cards too. Regions stay square                                                                                                                         |

**Shuffle** picks a new value for every colour setting except those of kept groups and pinned tokens: each group from its family (anywhere for Any), the ground with Background and the status hue with Categories. It leaves the shape alone. A generated colour below its ratio (4.5:1 for text, 3:1 for the focus outline and a checked control's tick) moves lightness just far enough, on its own ground and every other it sits on: body and secondary text on the page, raised surfaces, the hovered fill, menus and fields; captions on the page, menus and fields; status colours and tones on all of them. Pinned colours stay exactly as set. A coloured primary moves to the middle of the lightness range, where colour can show. Hover and pressed fills follow their token by zon's own step. The OKLCH export keeps every value; the hex export lowers the chroma of a colour outside sRGB until it fits, as a screen without wide colour would show it.

## The parts

| Part                                          | Page         | Job                                                                                              |
| --------------------------------------------- | ------------ | ------------------------------------------------------------------------------------------------ |
| `Popover`                                     | Popover      | Each setting's control, opened from its row; Open preset                                         |
| `Select`                                      | Select       | Each seed's family                                                                               |
| `ColorSwatch`, `Toggle`                       | Color Picker | A group's colours, and Keep, which leaves the group out of Shuffle                               |
| `Slider`                                      | Slider       | Corners and height in steps; the generator's settings and each token's L, C, H and alpha         |
| `InputGroup`, `CopyButton`                    | Input Group  | The preset code, shown and copied                                                                |
| `Collapsible`                                 | Collapsible  | Advanced                                                                                         |
| `ToggleGroup`                                 | Toggle Group | Light or dark to edit and preview; the preview's page; the export format                         |
| `ScrollArea`                                  | Scroll area  | The menu beside the preview                                                                      |
| `Dialog`, `CodeBlock`                         | Dialog       | Use this theme: the code, the provider, the create command, JSON, CSS and a prompt, each to copy |
| `Card`, `Table`, `Toolbar`, `Chart`, `Stat` … | Card         | The preview: a studio's app, then the system, under the edited tokens                            |

## Brand rules

- **Do** keep status colours on their meaning: green done, red failed, whatever the theme. Change how vivid they are, not what they mean.
- **Do** fix every contrast warning before you export; text below 4.5:1 is hard for many people to read. Inks are checked on the page; status colours and tones on the hovered and selected fill (`--control-hover`), since they also mark selected rows and tags. Generated ones are also kept readable on their other grounds (surfaces, menus, fields).
- **Do** tint the greys lightly. Past 0.02 chroma the page stops reading as neutral, and colour stops meaning anything.
- **Do** keep the shape in the theme. A height or radius set by hand on one component drifts; set in the theme, every control follows.
- **Don't** use the editor to colour buttons, cards or pages one by one. A theme changes the tokens; the components stay as they are.

## Accessibility

- Each setting's row is a button named by its setting and value; its popover holds a labelled control. Corners and Density also step with the arrow keys while the row has focus (Home and End go to the ends); the row's description says so, and each new value is announced.
- The preset code is a labelled, read-only field with a copy button. Open preset is a labelled field in a form; an unreadable code is answered in words under it (missing characters, a mistyped one, another version).
- Each row is a group named for it: the family a labelled select, its colour strip decorative, Keep a toggle button with `aria-pressed` named for its group.
- Each token is a button that opens its editor, with `aria-expanded`; its contrast is read out with the ratio and whether it passes.
- A contrast warning is a polite live region, announced when it appears or changes.
- The preview is a labelled region naming its page. Its controls work, so focus and hover can be checked in the new colours. The page switch is a toggle group whose items say both number and name.
- All sliders are native range inputs with visible labels and values; stepped ones show every step under the track.

---

- Import: `import { themeFromPreset, themePresetFromColor, decodeThemePreset, encodeThemePreset, normalizeThemePreset, themePalette, themeShapeTokens, themeHeights } from "@zonsh/ui"`
