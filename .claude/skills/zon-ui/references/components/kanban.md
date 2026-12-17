# Kanban

```tsx
import { cn, Avatar, Button, Menu, MenuContent, MenuGroup, MenuGroupLabel, MenuItem, MenuLinkItem, MenuRadioGroup, MenuRadioItem, MenuSeparator, MenuSub, MenuSubContent, MenuSubTrigger, MenuTrigger, Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Sortable, SortableDropZone, SortableHandle, SortableItem, SortableList, Tag, useSortable, useSortableItem } from "@zonsh/ui";
import { ArrowRightLeftIcon, CircleCheckIcon, CircleDashedIcon, CircleDotIcon, EllipsisIcon, FileTextIcon, GripVerticalIcon, MailIcon, Undo2Icon, XCircleIcon } from "lucide-react";
import * as React from "react";

type Stage = "lead" | "qualified" | "proposal" | "won";

interface Deal {
  id: string;
  title: string;
  name: string;
  company: string;
  email: string;
  /** In euros. */
  value: number;
  /** ISO date of the next step. */
  followUp: string;
}

const deals: Record<string, Deal> = Object.fromEntries(
  (
    [
      ["D-118", "Book launch and signing", "Sofia Lindqvist", "Northwind Books", 2400, "2026-10-06"],
      ["D-121", "Developer meetup, every month", "Noah Frank", "Fernhill Software", 3600, "2026-10-08"],
      ["D-122", "Winter concert, 200 seats", "Yara Haddad", "City Choir", 5200, "2026-10-09"],
      ["D-114", "Product launch evening", "Amara Okafor", "Kestrel Robotics", 9800, "2026-10-05"],
      ["D-116", "Crew training day", "Kenji Mori", "Harbour Line Ferries", 4600, "2026-10-07"],
      ["D-117", "School summer fair", "Priya Nair", "Linden Primary School", 0, "2026-10-12"],
      [
        "D-109",
        "Exhibition of competition entries",
        "Luca Bianchi",
        "Bianchi & Rossi Architects",
        8500,
        "2026-10-02",
      ],
      ["D-111", "Olive oil tasting for buyers", "Mateo García", "Cooperativa Olivar", 5600, "2026-10-05"],
      ["D-112", "Practice team offsite", "Hanna Vogel", "Praxis Birkenweg", 4200, "2026-10-06"],
      ["D-103", "Fashion show, autumn collection", "Chloé Martin", "Atelier Lumière", 11900, "2026-10-14"],
      ["D-105", "Wedding reception, 90 guests", "Oliver Grant", "Grant Family", 7200, "2026-10-10"],
      ["D-106", "Season awards night", "Ines Duarte", "Tidewater Running Club", 3800, "2026-10-13"],
    ] as const
  ).map(([id, title, name, company, value, followUp]) => [
    id,
    {
      id,
      title,
      name,
      company,
      email: `${name.split(" ")[0]!.toLowerCase()}@${company.split(" ")[0]!.toLowerCase()}.example`,
      value,
      followUp,
    },
  ]),
);

type Columns = Record<Stage, string[]>;

const initialColumns: Columns = {
  lead: ["D-118", "D-121", "D-122"],
  qualified: ["D-114", "D-116", "D-117"],
  proposal: ["D-109", "D-111", "D-112"],
  won: ["D-103", "D-105", "D-106"],
};

/** The CRM's stages, each in the same category tone as there: its tag names it, the tone finds it. */
const stages: {
  id: Stage;
  label: string;
  icon: React.ReactNode;
  tone: "blue" | "aqua" | "violet" | "lime";
}[] = [
  { id: "lead", label: "Lead", icon: <CircleDashedIcon />, tone: "blue" },
  { id: "qualified", label: "Qualified", icon: <CircleDotIcon />, tone: "aqua" },
  { id: "proposal", label: "Proposal", icon: <FileTextIcon />, tone: "violet" },
  { id: "won", label: "Won", icon: <CircleCheckIcon />, tone: "lime" },
];

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** "2026-10-06" → "Oct 06", without the time zone getting a say. */
function formatDate(iso: string) {
  const [, month = "1", day = "1"] = iso.split("-");
  return `${MONTHS[Number(month) - 1] ?? ""} ${day}`;
}

const euros = new Intl.NumberFormat("en-GB", {
  style: "currency",
  currency: "EUR",
  maximumFractionDigits: 0,
});

/* ── The card ──────────────────────────────────────────────────────────────── */

/**
 * A deal as a card. Inside a `SortableItem` it reads whether it is lifted from `useSortableItem`;
 * as the copy under the pointer (`overlay`) it draws its controls as plain marks.
 */
function DealCard({
  deal,
  stage,
  onLose,
}: {
  deal: Deal;
  stage: Stage;
  /** Marks the deal lost: the same as dropping it on Lost, for the keyboard and for touch. */
  onLose?: (id: string) => void;
}) {
  const { lifted, overlay } = useSortableItem();
  const { move } = useSortable();
  const first = deal.name.split(" ")[0];
  return (
    <article
      aria-label={overlay ? undefined : deal.title}
      className={cn(
        // Relative: the card's screen-reader text stays inside it, and so inside its column's scroll.
        "relative flex flex-col gap-2 surface-card [--card-padding:12px]",
        "transition-[box-shadow,translate] duration-[var(--duration-fade),var(--duration)] ease-(--ease)",
        lifted && "-translate-y-0.5 shadow-overlay",
        overlay && "shadow-overlay",
      )}
    >
      <div className="-ms-1.5 -me-1 -mt-1 flex items-center gap-1">
        {overlay ? (
          <span aria-hidden className="flex size-(--control-h-sm) items-center justify-center">
            <GripVerticalIcon className="size-4 text-muted-foreground" />
          </span>
        ) : (
          <SortableHandle />
        )}
        <span className="font-mono text-11 tracking-[0.04em] text-muted-foreground tabular-nums">
          {deal.id}
        </span>
        {overlay ? (
          <span aria-hidden className="ms-auto flex size-(--control-h-sm) items-center justify-center">
            <EllipsisIcon className="size-4 text-muted-foreground" />
          </span>
        ) : (
          <Menu>
            <MenuTrigger
              render={
                <Button
                  variant="ghost"
                  size="icon-sm"
                  data-kanban-menu=""
                  aria-label={`Actions for ${deal.title}`}
                  className="ms-auto text-muted-foreground"
                />
              }
            >
              <EllipsisIcon />
            </MenuTrigger>
            <MenuContent align="end" className="min-w-52">
              <MenuSub>
                <MenuSubTrigger>
                  <ArrowRightLeftIcon />
                  Move to
                </MenuSubTrigger>
                <MenuSubContent>
                  <MenuGroup>
                    <MenuGroupLabel>Stage</MenuGroupLabel>
                    <MenuRadioGroup
                      value={stage}
                      // To the end of that column; focus comes back to this menu's button there.
                      onValueChange={(value) =>
                        move(deal.id, { list: value as Stage }, { focus: "[data-kanban-menu]" })
                      }
                    >
                      {stages.map((s) => (
                        <MenuRadioItem key={s.id} value={s.id}>
                          {s.label}
                        </MenuRadioItem>
                      ))}
                    </MenuRadioGroup>
                  </MenuGroup>
                </MenuSubContent>
              </MenuSub>
              <MenuItem onClick={() => onLose?.(deal.id)}>
                <XCircleIcon />
                Mark as lost
              </MenuItem>
              <MenuSeparator />
              <MenuLinkItem href={`mailto:${deal.email}`}>
                <MailIcon />
                Write to {first}
              </MenuLinkItem>
            </MenuContent>
          </Menu>
        )}
      </div>
      <div className="flex flex-col gap-0.5">
        <h4 className="m-0 font-body text-sm leading-snug font-medium text-foreground">{deal.title}</h4>
        <p className="m-0 truncate text-13 text-muted-foreground" title={deal.company}>
          {deal.company}
        </p>
      </div>
      <div className="flex items-center gap-2 border-t border-border/60 pt-2.5">
        <Avatar size="sm" name={deal.name} aria-hidden />
        <span className="sr-only">Contact: {deal.name}.</span>
        <span className="font-mono text-12 text-muted-foreground tabular-nums">
          <span className="sr-only">Follow-up: </span>
          {formatDate(deal.followUp)}
        </span>
        <span className="ms-auto font-mono text-12 text-foreground tabular-nums">
          <span className="sr-only">Value: </span>
          {euros.format(deal.value)}
        </span>
      </div>
    </article>
  );
}

/* ── The board ─────────────────────────────────────────────────────────────── */

const stageOf = (columns: Columns, id: string) =>
  stages.find((s) => columns[s.id].includes(id))?.id ?? "lead";

/** The keyboard instructions, about cards rather than items. */
const sortableLabels = {
  instructions:
    "Press Space to pick the card up. Use the arrow keys to move it, Space to drop it, Escape to cancel.",
  // The one drop zone is Mark as lost: its drop is read out as the menu's Mark as lost is.
  overZone: (item: string, zone: string) => `Over ${zone}. Release to mark ${item} as lost.`,
  droppedOn: (item: string) => `${item} marked as lost.`,
};

/** A deal taken off the board, with the stage it goes back to. */
interface LostDeal {
  id: string;
  from: Stage;
}

const deals_ = (n: number) => `${n} ${n === 1 ? "deal" : "deals"}`;

/**
 * Where a dragged card goes to be marked lost: a drop zone laid over the board's bottom-end
 * corner, so nothing on the board moves when it appears. Out of sight until a card is picked up
 * with the pointer, it rises into view while one is dragged — a recessed well with a dashed edge,
 * already a wide target, easy to hit. Brought over it, the card shrinks and goes in, and the well
 * opens up around it in the destructive tint (Sortable draws the card into a zone and fits it
 * inside). It stays mounted, so Sortable knows where it is from the first move. The keyboard and
 * touch have the same Mark as lost in each card's menu.
 */
function LostTarget({ onDrop }: { onDrop: (id: string) => void }) {
  const { dragging } = useSortable();
  const ref = React.useRef<HTMLDivElement>(null);
  // The dragged card's size, read as it is picked up: over it, the well opens to hold the card at
  // about two thirds of its size.
  React.useLayoutEffect(() => {
    const zone = ref.current;
    if (!dragging || !zone) return;
    const card = zone.parentElement?.querySelector<HTMLElement>("[data-sortable-item][data-dragging]");
    if (!card) return;
    zone.style.setProperty("--lost-card-w", `${card.offsetWidth}px`);
    zone.style.setProperty("--lost-card-h", `${card.offsetHeight}px`);
  }, [dragging]);
  return (
    <SortableDropZone
      ref={ref}
      id="lost"
      label="Mark as lost"
      onDrop={onDrop}
      className={cn(
        "group/lost pointer-events-none absolute end-3 bottom-3 z-10 flex h-20 w-[min(15rem,calc(100%-1.5rem))] material-field flex-col items-center justify-center gap-1 overflow-hidden rounded-card border border-dashed border-field-edge text-14 text-muted-foreground shadow-overlay [--lost-card-h:7.5rem] [--lost-card-w:16rem]",
        "invisible translate-y-2 opacity-0 transition-[width,height,opacity,translate,visibility,color,background-color,border-color] duration-[var(--duration),var(--duration),var(--duration-fade),var(--duration),var(--duration-fade),var(--duration-fade),var(--duration-fade),var(--duration-fade)] ease-(--ease)",
        // Under reduced motion it opens at once, in place; its opacity and colours still fade.
        "motion-reduce:translate-y-0",
        "data-active:visible data-active:translate-y-0 data-active:opacity-100",
        // Over it, it opens to hold the card at two thirds of its size, with room around it.
        "data-over:h-[calc(var(--lost-card-h)*2/3+2rem)] data-over:w-[min(max(16.5rem,calc(var(--lost-card-w)*2/3+2rem)),calc(100%-1.5rem))] data-over:border-destructive data-over:bg-[color-mix(in_oklab,var(--destructive)_10%,var(--background))] data-over:bg-none data-over:text-destructive",
      )}
    >
      <XCircleIcon aria-hidden className="size-5 shrink-0" />
      <span className="whitespace-nowrap">Drop here to mark as lost</span>
    </SortableDropZone>
  );
}

/**
 * The lost deals, as a small control in the board's header: their count, opening a popover with
 * each deal, its value and the stage it goes back to, and Put back for one or all.
 */
function LostControl({
  lost,
  onPutBack,
  triggerRef,
}: {
  lost: LostDeal[];
  onPutBack: (ids: string[]) => void;
  triggerRef: React.Ref<HTMLButtonElement>;
}) {
  const [open, setOpen] = React.useState(false);
  const sum = lost.reduce((total, d) => total + deals[d.id]!.value, 0);
  const label = stages.reduce<Record<string, string>>((m, s) => ({ ...m, [s.id]: s.label }), {});
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger ref={triggerRef} render={<Button variant="ghost" size="sm" />}>
        <XCircleIcon />
        Lost
        <span className="font-mono text-12 text-muted-foreground tabular-nums">{lost.length}</span>
        {/* Read as "Lost 2 deals": the visible text, then what the number counts. */}
        <span className="sr-only">{lost.length === 1 ? "deal" : "deals"}</span>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-80 gap-3">
        <div className="flex items-baseline justify-between gap-3">
          <PopoverTitle>Lost deals</PopoverTitle>
          {lost.length > 0 && (
            <span className="font-mono text-12 text-muted-foreground tabular-nums">{euros.format(sum)}</span>
          )}
        </div>
        {lost.length === 0 ? (
          <PopoverDescription>
            None yet. Drag a card onto Mark as lost, or pick Mark as lost in its menu.
          </PopoverDescription>
        ) : (
          <>
            <ul className="m-0 flex list-none flex-col divide-y divide-border/60 p-0">
              {lost.map(({ id, from }) => (
                <li key={id} className="flex items-center gap-3 py-2">
                  <div className="flex min-w-0 flex-1 flex-col">
                    <span className="truncate text-13">{deals[id]!.title}</span>
                    <span className="font-mono text-11 text-muted-foreground tabular-nums">
                      {euros.format(deals[id]!.value)} · back to {label[from]}
                    </span>
                  </div>
                  <Button
                    variant="ghost"
                    size="sm"
                    aria-label={`Put back ${deals[id]!.title}`}
                    onClick={() => {
                      if (lost.length === 1) setOpen(false);
                      onPutBack([id]);
                    }}
                  >
                    <Undo2Icon className="rtl:-scale-x-100" />
                    Put back
                  </Button>
                </li>
              ))}
            </ul>
            {lost.length > 1 && (
              <Button
                variant="secondary"
                size="sm"
                className="self-end"
                onClick={() => {
                  setOpen(false);
                  onPutBack(lost.map((d) => d.id));
                }}
              >
                Put back all
              </Button>
            )}
          </>
        )}
      </PopoverContent>
    </Popover>
  );
}

/**
 * The board is a Sortable of four lists, one per stage, and a drop zone for lost deals. Sortable
 * does the moving — pointer, long press, keyboard and the menu's `move` — and reads every move out,
 * a drop on Mark as lost included; the board lays out the columns.
 */
function Board() {
  const [columns, setColumns] = React.useState(initialColumns);
  const [lost, setLost] = React.useState<LostDeal[]>([]);
  const [message, setMessage] = React.useState("");
  const lostRef = React.useRef<HTMLButtonElement>(null);
  const focusLost = React.useRef(false);

  // Marked lost from its menu, the card is gone, and its menu with it: focus goes to Lost.
  React.useEffect(() => {
    if (!focusLost.current) return;
    focusLost.current = false;
    lostRef.current?.focus();
  }, [lost]);

  const lose = (id: string, fromMenu = false) => {
    const from = stageOf(columns, id);
    setColumns((prev) => ({ ...prev, [from]: prev[from].filter((x) => x !== id) }));
    setLost((prev) => [...prev, { id, from }]);
    // A drop on the zone is announced by Sortable; the menu says it here.
    if (fromMenu) {
      setMessage(`${deals[id]!.title} marked as lost.`);
      focusLost.current = true;
    }
  };
  const putBack = (ids: string[]) => {
    const back = lost.filter((d) => ids.includes(d.id));
    setColumns((prev) => {
      const next = { ...prev };
      for (const { id, from } of back) next[from] = [...next[from], id];
      return next;
    });
    setMessage(
      back.length === 1
        ? `Put ${deals[back[0]!.id]!.title} back in ${stages.find((s) => s.id === back[0]!.from)!.label}.`
        : `Put back ${deals_(back.length)}.`,
    );
    setLost((prev) => prev.filter((d) => !ids.includes(d.id)));
  };

  return (
    <Sortable
      value={columns}
      onValueChange={setColumns}
      labels={sortableLabels}
      // The copy under the pointer: the card without its controls, in the padding of its item.
      overlay={(id) => (
        <div className="py-1">
          <DealCard deal={deals[id]!} stage={stageOf(columns, id)} />
        </div>
      )}
      // Sortable is relative, so the screen-reader text in the columns scrolls with the board:
      // positioned against the page, it would widen the page by the columns out of view.
      className="group/board flex min-h-0 flex-1 flex-col"
    >
      <div className="flex shrink-0 flex-col gap-1.5 px-4 pt-5 pb-4 @xl:px-6">
        <div className="flex items-center justify-between gap-4">
          <h2 className="m-0 font-heading text-28 leading-[1.1] font-light tracking-[-0.02em]">Pipeline</h2>
          <LostControl lost={lost} onPutBack={putBack} triggerRef={lostRef} />
        </div>
        <p className="m-0 text-13 text-muted-foreground">
          Drag a card to another stage, or onto Mark as lost — on a phone, press and hold it first. With the
          keyboard, focus its handle and press Space; its menu marks it lost.
        </p>
      </div>
      <div className="relative flex min-h-0 flex-1 flex-col">
        {/* A swipe lands on a column's edge; snapping is off while a card is dragged, so the
          autoscroll near the edges is not pulled back to a column after every step. */}
        <div className="grid min-h-0 flex-1 snap-x snap-mandatory auto-cols-[minmax(16rem,1fr)] grid-flow-col divide-x divide-border/60 overflow-x-auto overscroll-x-contain border-y border-border/60 group-data-dragging/board:snap-none">
          {stages.map((s) => {
            const ids = columns[s.id];
            const sum = ids.reduce((total, id) => total + deals[id]!.value, 0);
            return (
              <section
                key={s.id}
                data-kanban-column={s.id}
                aria-labelledby={`kanban-${s.id}`}
                className="flex min-h-0 min-w-0 snap-start flex-col"
              >
                <header className="flex min-h-(--control-h-lg) shrink-0 items-center gap-2 border-b border-border/60 px-4">
                  <h3 id={`kanban-${s.id}`} className="m-0 flex min-w-0 font-body text-13 font-normal">
                    {/* The icon rises a pixel to the centre of Licht Mono's capitals, level with the name. */}
                    <Tag tone={s.tone}>
                      {s.icon}
                      {s.label}
                    </Tag>
                    <span className="sr-only">
                      , {deals_(ids.length)}, {euros.format(sum)} in all
                    </span>
                  </h3>
                  <span aria-hidden className="font-mono text-12 text-muted-foreground tabular-nums">
                    {ids.length}
                  </span>
                  <span
                    aria-hidden
                    className="ms-auto font-mono text-12 text-foreground-soft tabular-nums"
                    title={`Sum of the deals in ${s.label}`}
                  >
                    {euros.format(sum)}
                  </span>
                </header>
                <SortableList
                  id={s.id}
                  label={s.label}
                  aria-labelledby={`kanban-${s.id}`}
                  className="m-0 flex min-h-0 flex-1 list-none flex-col overflow-y-auto overscroll-y-contain p-0 px-3 py-2"
                >
                  {ids.map((id) => (
                    <SortableItem key={id} value={id} label={deals[id]!.title} className="py-1">
                      <DealCard deal={deals[id]!} stage={s.id} onLose={(deal) => lose(deal, true)} />
                    </SortableItem>
                  ))}
                  {ids.length === 0 && (
                    <li className="py-1">
                      <p className="m-0 rounded-card border border-dashed border-field-edge px-4 py-6 text-center text-13 text-muted-foreground">
                        No deals in {s.label.toLowerCase()}
                      </p>
                    </li>
                  )}
                </SortableList>
              </section>
            );
          })}
        </div>
        <LostTarget onDrop={(id) => lose(id)} />
      </div>
      <p aria-live="polite" className="sr-only">
        {message}
      </p>
    </Sortable>
  );
}

export function Kanban() {
  return (
    <div className="@container flex h-[720px] min-h-0 w-full flex-col overflow-hidden surface-container">
      <Board />
    </div>
  );
}
```

The CRM block's deals (event bookings at a fictional venue) as a board: one column per stage — Lead, Qualified, Proposal, Won — its header a tag in the stage's CRM tone (blue, aqua, violet, lime) with a mono count and the sum of its values. Each deal is a 20px card you pick up and move — by pointer, touch, keyboard or menu, every move read out. Nothing is saved.

## Usage

One `Sortable` holds a list of ids per stage; each column is a `section` with a header and a `SortableList`. All the moving and announcing is Sortable's, with no drag-and-drop dependency.

```tsx
import { Sortable, SortableHandle, SortableItem, SortableList, useSortable } from "@zonsh/ui";

// A sketch of the board: `DealCard`, `deals` and `stages` are written out in full in the example above.
const [columns, setColumns] = React.useState({ lead: ["D-118"], qualified: [], proposal: [], won: [] });

<Sortable
  value={columns}
  onValueChange={setColumns}
  overlay={(id) => <DealCard deal={deals[id]} />}
  className="grid auto-cols-[minmax(16rem,1fr)] grid-flow-col divide-x divide-border/60 overflow-x-auto"
>
  {stages.map((stage) => (
    <section key={stage.id} aria-labelledby={`stage-${stage.id}`}>
      <header>
        <h3 id={`stage-${stage.id}`}>{stage.label}</h3>
        <span className="font-mono tabular-nums">{columns[stage.id].length}</span>
      </header>
      <SortableList id={stage.id} label={stage.label} aria-labelledby={`stage-${stage.id}`}>
        {columns[stage.id].map((id) => (
          <SortableItem key={id} value={id} label={deals[id].title}>
            <article className="surface-card [--card-padding:12px]">
              <SortableHandle />
              {/* id, title, company, contact, date, value */}
            </article>
          </SortableItem>
        ))}
      </SortableList>
    </section>
  ))}
</Sortable>;
```

To adapt it, change **the stages** (the keys of `value` and the `stages` list), **the card** (`DealCard`, also the `overlay` under the pointer) and **what a move does** (`onValueChange`, and `onDrop` on the drop zone).

## When to use

- Work moving through a few fixed stages, rearranged often, seen whole: deals, applications, tickets, articles.
- A long list people search, sort and read: the CRM's grouped table.
- More than five or six stages: group them, or use the table — a board gets too wide for a phone.

## Moving a card

- **Pointer.** A drag starts after a few pixels, so a click stays a click. Its column closes up behind it; the column under the pointer opens a gap. The board scrolls near its edges. Escape or a release off the board cancels and the card glides back; up to 32px past the edge still lands in the nearest column.
- **Touch.** Press and hold, then drag; a swipe still scrolls and snaps to a column's edge (not during a drag). The grip handle drags at once. Lifting off the board cancels.
- **Keyboard.** Space on the grip handle picks the card up; the keys are listed under Accessibility. A click elsewhere puts it down as a release there would.
- **Menu.** Move to → a stage sends the card to the end of that column: `useSortable().move(id, { list: stage }, { focus: "[data-kanban-menu]" })` announces it and returns focus to the menu button in its new place.

## Mark as lost

A `SortableDropZone` absolutely over the board's bottom-end corner, so nothing reflows. Hidden at rest, it rises during a pointer drag: a recessed dashed well, an × and "Drop here to mark as lost". With a card over it the well opens a little (150ms; under reduced motion only colours fade) with a destructive edge and tint, and Sortable fits the card inside at about two thirds of its size. Released, the card fades in and the drop is announced.

Keep it mounted inside `Sortable` so it is measured from the first move. A drop leaves the lists alone and calls `onDrop(id)`: remove the card there and keep its stage.

```tsx
<SortableDropZone
  id="lost"
  label="Mark as lost"
  onDrop={(id) => lose(id)}
  className="invisible absolute end-3 bottom-3 h-16 w-56 rounded-card border border-dashed border-field-edge material-menu opacity-0 data-active:visible data-active:opacity-100 data-over:h-20 data-over:w-62 data-over:border-destructive data-over:bg-destructive/10"
>
  <XCircleIcon aria-hidden /> Mark as lost
</SortableDropZone>
```

Lost deals sit behind a header control (Lost and a mono count) whose popover lists each with its value and return stage, a Put back for each and Put back all. The card's menu marks lost without a drag.

## The parts

| Part               | Page     | Job                                                                                |
| ------------------ | -------- | ---------------------------------------------------------------------------------- |
| `Sortable`         | Sortable | The moving: drag, long press, keyboard, `move`, the sliding gap, the announcements |
| `SortableDropZone` | Sortable | Mark as lost: appears while a card is dragged, opens to hold it, announced          |
| `Popover`          | Popover  | The lost deals behind the header's count, with Put back for one or all             |
| `Tag`              | Tag      | Each column's stage, in its tone with its icon                                     |
| `surface-card`     | Cards    | Each deal: an object people pick up and move, at 20px                              |
| `Button`           | Button   | The card's menu trigger; `SortableHandle` is the ghost grip                        |
| `Menu`             | Menu     | Move to → a stage, as a submenu of radio items; write to the contact               |
| `Avatar`           | Avatar   | The contact's initials, with the name for screen readers beside it                 |
| Hairlines          | —        | The columns are divided by rules, not boxed; the headers sit on a rule             |

## Brand rules

- **Do** keep the cards monochrome; only the header tag carries the stage's tone.
- **Do** set values in the plain ink. Each tone means one stage only; destructive red appears only on the Mark as lost target, under a card about to drop.
- **Do** give the drop zone a way without a drag: Mark as lost in the card's menu, and Put back to undo either.
- **Do** let the gap show where a card will land; the copy under the pointer takes `shadow-overlay` and nothing heavier.
- **Don't** box the columns or tint them by stage. Hairlines and whitespace divide them; the tone stays on the tag.
- **Don't** make dragging the only way. The menu and the keyboard handle reach every stage too.
- **Don't** take over touch scrolling: the long press starts a drag, a swipe still scrolls.

## Accessibility

- Each column is a `section` named by its header (stage, deal count, sum). Each card is an `article` named by its title.
- The grip handle is a button, "Move Book launch and signing", described by the keyboard instructions, with `aria-pressed="true"` while its card is held. Focus stays on it as the card moves between columns.
- Right to left, the stages run from right to left and the copy under the pointer keeps the board's direction.
- Every pickup, move, drop and cancel is announced in a polite live region: "Moved to Qualified, position 2 of 4.", or off the board, "Move cancelled. Book launch and signing is back in Lead, position 1 of 3."
- The drop target is announced by its label, with the board's wording passed to `Sortable`'s `labels`: "Over Mark as lost. Release to mark Crew training day as lost.", then "Crew training day marked as lost." Mark as lost in the menu says the same in a polite live region and moves focus to the header's Lost control, since the card and its menu are gone; Put back says which deal went back to which stage, or how many.
- Under reduced motion nothing slides: the gap opens and closes at once, and the card's lift changes without a transition.

### Keyboard

| Key           | What it does                                                                       |
| ------------- | ---------------------------------------------------------------------------------- |
| Space / Enter | Picks up the card whose grip has the focus; pressed again, drops it                |
| ↑ / ↓         | Moves the held card up or down its column                                          |
| ← / →         | Moves the held card to the previous or next stage's column (swapped right to left) |
| Home / End    | Moves the held card to the top or bottom of its column                             |
| Escape        | Puts the held card back where it was picked up; also cancels a pointer drag        |
| Tab           | Drops the held card where it is, and moves on                                      |

The Mark as lost zone is for the pointer; from the keyboard, the card's menu moves it, marks it lost or writes to the contact, with the keys of a `Menu`.
