# Recipes

Short, task-shaped answers: the goal in one line, the whole code to copy, and why it is built that
way. Each one uses only `@zonsh/ui` exports (and `lucide-react` icons). The server calls are
`fetch` to a placeholder endpoint: put your own in their place.

Every recipe that calls `toast` needs one `<Toaster />` mounted at the root of the app.

## Form with server validation

Submit a form, show the server's refusals on the fields they are about, and keep the button busy
while it waits.

```tsx
import {
  Button,
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
  Form,
  FormActions,
  Input,
  toast,
} from "@zonsh/ui";
import * as React from "react";

type FieldErrors = Record<string, string>;

/** Your endpoint. It answers 422 with `{ errors: { slug: "…" } }` when it refuses a value. */
async function createProject(values: Record<string, unknown>): Promise<FieldErrors | null> {
  const response = await fetch("/api/projects", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(values),
  });
  if (response.status === 422) return ((await response.json()) as { errors: FieldErrors }).errors;
  if (!response.ok) throw new Error(`Request failed with ${response.status}`);
  return null;
}

export function NewProjectForm() {
  const [errors, setErrors] = React.useState<FieldErrors>({});
  const [pending, setPending] = React.useState(false);

  return (
    <Form
      className="max-w-md"
      errors={errors}
      onFormSubmit={async (values) => {
        setPending(true);
        try {
          const refused = await createProject(values);
          setErrors(refused ?? {});
          if (!refused) toast.success("Project created.");
        } catch {
          toast.error("We couldn't reach the server.", { description: "Nothing was saved. Try again." });
        } finally {
          setPending(false);
        }
      }}
    >
      <Field name="name">
        <FieldLabel>Project name</FieldLabel>
        <Input required maxLength={60} />
        <FieldError />
      </Field>
      <Field name="slug">
        <FieldLabel>Address</FieldLabel>
        <Input required pattern="[a-z0-9-]+" placeholder="spring-catalogue" />
        <FieldDescription>
          Lower-case letters, digits and hyphens. It can't be changed later.
        </FieldDescription>
        <FieldError />
      </Field>
      <FormActions>
        <Button type="submit" loading={pending} loadingLabel="Creating project">
          Create project
        </Button>
      </FormActions>
    </Form>
  );
}
```

- `Form errors` takes the server's answer keyed by field `name`; each bare `<FieldError />` shows
  its own, focus moves to the first, and it clears once that field is changed.
- Native constraints (`required`, `pattern`) are checked before anything is sent, so the server
  only sees well-formed values.
- `loading` on the submit keeps its width, sets `aria-busy` and ignores a second click;
  `loadingLabel` says what is happening. Don't disable it to signal errors.
- A failure that belongs to no field (the network) is a toast, and says nothing was lost.

## Filtered table with the URL as state

Faceted filters above a data table, kept in the address so a filtered view can be shared,
bookmarked and reloaded.

```tsx
import { Tag } from "@zonsh/ui";
import { DataTable, createDataTableColumnHelper } from "@zonsh/ui/data-table";
import { FilterBar, matchesFilters, type Filter, type FilterField } from "@zonsh/ui/filter-bar";
import * as React from "react";

interface Order {
  id: string;
  customer: string;
  status: "Paid" | "Shipped" | "Refunded";
  total: number;
  placed: Date;
}

const fields: FilterField<Order>[] = [
  {
    id: "status",
    label: "Status",
    kind: "select",
    options: [
      { value: "Paid", label: "Paid" },
      { value: "Shipped", label: "Shipped" },
      { value: "Refunded", label: "Refunded" },
    ],
  },
  { id: "customer", label: "Customer", kind: "text" },
  { id: "total", label: "Total", kind: "number", format: { style: "currency", currency: "EUR" } },
  { id: "placed", label: "Placed", kind: "date" },
];

// Module scope: built once, not on every render.
const column = createDataTableColumnHelper<Order>();
const columns = column.columns([
  column.accessor("id", { header: "Order" }),
  column.accessor("customer", { header: "Customer" }),
  column.accessor("status", { header: "Status", cell: (info) => <Tag dot>{info.getValue()}</Tag> }),
  column.accessor("total", {
    header: "Total",
    meta: { numeric: true },
    cell: (info) => info.getValue().toLocaleString(undefined, { style: "currency", currency: "EUR" }),
  }),
]);

/** The filters live in `?filters=…`, so a filtered view can be bookmarked, shared and reloaded. */
function readFilters(): Filter[] {
  try {
    return JSON.parse(new URLSearchParams(window.location.search).get("filters") ?? "[]") as Filter[];
  } catch {
    return [];
  }
}
function writeFilters(filters: Filter[]) {
  const params = new URLSearchParams(window.location.search);
  if (filters.length) params.set("filters", JSON.stringify(filters));
  else params.delete("filters");
  const query = params.toString();
  window.history.replaceState(null, "", query ? `?${query}` : window.location.pathname);
}

export function Orders({ orders }: { orders: Order[] }) {
  const [filters, setFilters] = React.useState<Filter[]>(readFilters);

  // Back and forward bring the filters of that address back.
  React.useEffect(() => {
    const restore = () => setFilters(readFilters());
    window.addEventListener("popstate", restore);
    return () => window.removeEventListener("popstate", restore);
  }, []);

  const rows = React.useMemo(
    () => orders.filter((order) => matchesFilters(order, filters, fields)),
    [orders, filters],
  );

  return (
    <div className="flex flex-col gap-3">
      <FilterBar
        fields={fields}
        value={filters}
        onValueChange={(next) => {
          setFilters(next);
          writeFilters(next);
        }}
      />
      <DataTable
        columns={columns}
        data={rows}
        getRowId={(order) => order.id}
        label="Orders"
        searchPlaceholder="Search orders"
        emptyMessage="No orders match these filters."
      />
    </div>
  );
}
```

- `FilterBar` and `DataTable` have their own entries (`@zonsh/ui/filter-bar`,
  `@zonsh/ui/data-table`); the table needs `@tanstack/react-table` installed.
- `matchesFilters(row, filters, fields)` filters on the client with the same field definitions
  the bar uses. For a server-side table, send `filters` to your API instead.
- The filters are plain JSON (`{ field, operator, value }`), so they go into `?filters=` as they
  are. `replaceState` keeps each change out of the back button; `popstate` restores a view.
- Columns are built once at module scope: a new array each render makes TanStack recompute.

## Settings page with save state

A profile form that saves on "Save changes", and a switch that saves at once.

```tsx
import {
  Button,
  Field,
  FieldDescription,
  FieldLabel,
  Form,
  FormActions,
  Input,
  Switch,
  Textarea,
  toast,
} from "@zonsh/ui";
import * as React from "react";

interface Profile {
  name: string;
  bio: string;
}

/** Your endpoints. */
async function saveProfile(profile: Profile) {
  const response = await fetch("/api/profile", { method: "PUT", body: JSON.stringify(profile) });
  if (!response.ok) throw new Error(`Saving failed with ${response.status}`);
}
async function saveDigest(on: boolean) {
  const response = await fetch("/api/notifications/digest", { method: "PUT", body: JSON.stringify({ on }) });
  if (!response.ok) throw new Error(`Saving failed with ${response.status}`);
}

export function ProfileSettings({ initial, digest }: { initial: Profile; digest: boolean }) {
  const [saved, setSaved] = React.useState(initial);
  const [draft, setDraft] = React.useState(initial);
  const [saving, setSaving] = React.useState(false);
  const [weekly, setWeekly] = React.useState(digest);
  const dirty = draft.name !== saved.name || draft.bio !== saved.bio;

  // Leaving with unsaved changes asks first.
  React.useEffect(() => {
    if (!dirty) return;
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [dirty]);

  return (
    <div className="flex max-w-xl flex-col gap-8">
      <Form
        onFormSubmit={async () => {
          setSaving(true);
          try {
            await saveProfile(draft);
            setSaved(draft);
            toast.success("Your profile is saved.");
          } catch {
            toast.error("Your profile wasn't saved.", {
              description: "Your changes are still here. Try again.",
            });
          } finally {
            setSaving(false);
          }
        }}
      >
        <Field name="name">
          <FieldLabel>Name</FieldLabel>
          <Input required value={draft.name} onChange={(e) => setDraft({ ...draft, name: e.target.value })} />
        </Field>
        <Field name="bio">
          <FieldLabel>Bio</FieldLabel>
          <Textarea value={draft.bio} onChange={(e) => setDraft({ ...draft, bio: e.target.value })} />
          <FieldDescription>Shown on your public profile.</FieldDescription>
        </Field>
        <FormActions align="between" className="pt-6 hairline">
          <p role="status" className="font-mono text-xs text-muted-foreground">
            {dirty && !saving ? "You have unsaved changes." : ""}
          </p>
          <div className="flex items-center gap-3">
            <Button
              type="button"
              variant="ghost"
              disabled={!dirty || saving}
              focusableWhenDisabled
              onClick={() => setDraft(saved)}
            >
              Discard
            </Button>
            <Button
              type="submit"
              disabled={!dirty}
              focusableWhenDisabled
              loading={saving}
              loadingLabel="Saving changes"
            >
              Save changes
            </Button>
          </div>
        </FormActions>
      </Form>

      {/* A switch takes effect at once: no Save button, and it flips back if the save fails. */}
      <Field className="pt-6 hairline">
        <FieldLabel>
          <Switch
            checked={weekly}
            onCheckedChange={(on) => {
              setWeekly(on);
              saveDigest(on).catch(() => {
                setWeekly(!on);
                toast.error("The weekly summary setting wasn't saved. Try again.");
              });
            }}
          />
          Email me a weekly summary
        </FieldLabel>
      </Field>
    </div>
  );
}
```

- "Save changes" waits for a change (`disabled={!dirty}` with `focusableWhenDisabled`, so it
  stays in the tab order); Discard goes back to what was saved. One primary per view.
- The status line says "You have unsaved changes." in a `role="status"`, and leaving the page asks
  first.
- A `Switch` takes effect when it is flipped: it is not part of the form, saves on its own and
  flips back if the save fails.
- A failed save keeps the draft, so nothing typed is lost.

## Dashboard KPI row with sparklines

A row of key figures with their change and a sparkline, in a description list.

```tsx
import { Stat, StatGroup } from "@zonsh/ui";

interface Metrics {
  revenue: number[];
  orders: number[];
  refundRate: number;
  refundRateBefore: number;
  /** Text keeps its unit: "18 of 24". */
  fulfilment: string;
}

/** The share a value moved, from the first point of a series to the last. */
const changeOf = (series: number[]) => (series.at(-1)! - series[0]!) / series[0]!;
const sum = (series: number[]) => series.reduce((total, value) => total + value, 0);

export function KpiRow({ metrics, loading = false }: { metrics: Metrics; loading?: boolean }) {
  return (
    <StatGroup className="grid gap-x-8 gap-y-6 sm:grid-cols-2 lg:grid-cols-4">
      <Stat
        label="Revenue"
        value={sum(metrics.revenue)}
        format={{ style: "currency", currency: "EUR", maximumFractionDigits: 0 }}
        change={changeOf(metrics.revenue)}
        changeLabel="over 14 days"
        series={metrics.revenue}
        loading={loading}
      />
      <Stat
        label="Orders"
        value={sum(metrics.orders)}
        change={changeOf(metrics.orders)}
        changeLabel="over 14 days"
        series={metrics.orders}
        loading={loading}
      />
      <Stat
        label="Refund rate"
        value={metrics.refundRate}
        format={{ style: "percent", maximumFractionDigits: 1 }}
        change={(metrics.refundRate - metrics.refundRateBefore) / metrics.refundRateBefore}
        better="down"
        changeLabel="vs. last month"
        loading={loading}
      />
      <Stat
        label="Shipped in two days"
        value={metrics.fulfilment}
        description="Of this month's orders"
        loading={loading}
      />
    </StatGroup>
  );
}
```

- `StatGroup` is a `<dl>`; each `Stat` sets its figure in Licht Mono on a top hairline, with no box
  around it.
- A number `value` is formatted for the locale with `format`; text keeps its unit ("18 of 24").
- `change` is a signed fraction (`0.12` is 12%). Set `better` on every change: `"down"` turns a
  fall green for a refund rate or a build time.
- `loading` keeps the label and puts placeholders where the value goes, so the row doesn't move
  when the numbers arrive. A figure not measured is `value={null}`, never 0.

## Confirm before delete

Ask before something that can't be undone, and keep the dialog open until the delete has
answered.

```tsx
import {
  AlertDialog,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
  Button,
  toast,
} from "@zonsh/ui";
import { CircleAlertIcon } from "lucide-react";
import * as React from "react";

export function DeletePage({ title, onDelete }: { title: string; onDelete: () => Promise<void> }) {
  const [open, setOpen] = React.useState(false);
  const [pending, setPending] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  const remove = async () => {
    setPending(true);
    setError(null);
    try {
      await onDelete();
      setOpen(false);
      toast.success(`“${title}” is deleted.`);
    } catch {
      setError("The page couldn't be deleted: the connection dropped. Try again.");
    } finally {
      setPending(false);
    }
  };

  return (
    <AlertDialog
      open={open}
      onOpenChange={(next) => {
        // While the delete runs, Escape doesn't close the dialog: its answer is still to come.
        if (pending) return;
        setOpen(next);
        if (next) setError(null);
      }}
    >
      <AlertDialogTrigger render={<Button variant="secondary" />}>Delete page</AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete “{title}”?</AlertDialogTitle>
          <AlertDialogDescription>
            The page is deleted for everyone who can see it. This can't be undone.
          </AlertDialogDescription>
        </AlertDialogHeader>
        {error && (
          <p role="alert" className="m-0 flex items-start gap-2 text-sm text-destructive">
            <CircleAlertIcon aria-hidden className="mt-0.5 size-4 shrink-0" />
            {error}
          </p>
        )}
        <AlertDialogFooter>
          <AlertDialogClose render={<Button variant="secondary" />} disabled={pending}>
            Keep page
          </AlertDialogClose>
          <Button variant="destructive" loading={pending} loadingLabel="Deleting page" onClick={remove}>
            Delete page
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
```

- `AlertDialog` doesn't close on an outside click; while the delete runs, `onOpenChange` ignores
  Escape too.
- Both choices are named for what they do ("Keep page", "Delete page"), never "OK" and "Cancel".
- The destructive button shows `loading`; an error appears in the dialog as a `role="alert"`, so
  people can try again where they are.
- The success is a toast, because the thing it would sit beside is gone.

## Async search in a combobox

Pick a person from a directory that is searched on the server as you type.

```tsx
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
  ComboboxStatus,
  Field,
  FieldLabel,
} from "@zonsh/ui";
import * as React from "react";

interface Person {
  id: string;
  name: string;
  team: string;
}

/** Your search endpoint. */
async function searchPeople(query: string, signal: AbortSignal): Promise<Person[]> {
  const response = await fetch(`/api/people?q=${encodeURIComponent(query)}`, { signal });
  return (await response.json()) as Person[];
}

export function ReviewerField() {
  const [query, setQuery] = React.useState("");
  const [results, setResults] = React.useState<Person[]>([]);
  const [loading, setLoading] = React.useState(false);
  const [value, setValue] = React.useState<Person | null>(null);

  // Search 250ms after the last key; a newer query cancels the request before it.
  React.useEffect(() => {
    const words = query.trim();
    if (!words) {
      setResults([]);
      setLoading(false);
      return;
    }
    const controller = new AbortController();
    setLoading(true);
    const timer = setTimeout(() => {
      searchPeople(words, controller.signal)
        .then((people) => {
          setResults(people);
          setLoading(false);
        })
        .catch(() => {
          if (!controller.signal.aborted) setLoading(false);
        });
    }, 250);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [query]);

  // The chosen person stays among the items, so the field can show them.
  const items = value && !results.some((person) => person.id === value.id) ? [...results, value] : results;
  const searched = query.trim();

  return (
    <Field className="max-w-sm">
      <FieldLabel>Assign a reviewer</FieldLabel>
      <Combobox
        items={items}
        value={value}
        filter={null}
        itemToStringLabel={(person: Person) => person.name}
        isItemEqualToValue={(item: Person, current: Person) => item.id === current.id}
        onValueChange={(person: Person | null) => setValue(person)}
        onInputValueChange={(next, { reason }) => {
          if (reason !== "item-press") setQuery(next);
        }}
      >
        <ComboboxInput placeholder="Search by name" showClear />
        <ComboboxContent aria-busy={loading || undefined}>
          <ComboboxStatus loading={loading}>
            {loading ? "Searching…" : !searched ? "Type a name to search." : null}
          </ComboboxStatus>
          <ComboboxEmpty>{!loading && searched ? `No one called “${searched}”.` : null}</ComboboxEmpty>
          <ComboboxList>
            {(person: Person) => (
              <ComboboxItem key={person.id} value={person}>
                {person.name} <span className="text-muted-foreground">· {person.team}</span>
              </ComboboxItem>
            )}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </Field>
  );
}
```

- `filter={null}` hands filtering to the server: the list shows what came back.
- Each new query waits 250ms and aborts the request before it, so a slow early answer never
  replaces a newer one.
- `ComboboxStatus` announces "Searching…" and the prompt; `ComboboxEmpty` says what was not found
  in words.
- The chosen person is kept among the items, so the field can still show them after the next
  search.

## Command palette wired to routes

⌘K opens a palette that jumps to any page and runs a few actions, with your router doing the
navigation.

```tsx
import { Button, CommandDialog, KbdShortcut, useCommandShortcut, type CommandEntry } from "@zonsh/ui";
import { FilePlusIcon, FolderIcon, InboxIcon, SearchIcon, SettingsIcon } from "lucide-react";
import * as React from "react";

interface Route {
  path: string;
  label: string;
  icon: React.ReactNode;
  keywords?: string[];
}

/** The pages to jump to: the same list your router or sidebar is built from. */
const routes: Route[] = [
  { path: "/inbox", label: "Inbox", icon: <InboxIcon /> },
  { path: "/projects", label: "Projects", icon: <FolderIcon />, keywords: ["work"] },
  { path: "/settings", label: "Settings", icon: <SettingsIcon />, keywords: ["preferences", "account"] },
];

/** `navigate` is your router's: React Router's useNavigate(), Next's useRouter().push … */
export function CommandPalette({ navigate }: { navigate: (path: string) => void }) {
  const [open, setOpen] = React.useState(false);
  // ⌘K on a Mac, Ctrl+K elsewhere.
  useCommandShortcut(() => setOpen((value) => !value));

  const items = React.useMemo<CommandEntry[]>(
    () => [
      ...routes.map((route) => ({
        value: route.path,
        label: route.label,
        group: "Go to",
        icon: route.icon,
        keywords: route.keywords,
        onSelect: () => navigate(route.path),
      })),
      {
        value: "new-project",
        label: "New project",
        group: "Actions",
        icon: <FilePlusIcon />,
        onSelect: () => navigate("/projects/new"),
      },
    ],
    [navigate],
  );

  return (
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      items={items}
      label="Search and commands"
      placeholder="Go to a page or run a command…"
      trigger={
        <Button variant="secondary" className="w-64 justify-between">
          <span className="inline-flex items-center gap-2 text-muted-foreground">
            <SearchIcon />
            Search
          </span>
          <KbdShortcut keys={["mod", "K"]} />
        </Button>
      }
    />
  );
}
```

- `useCommandShortcut` binds ⌘K on a Mac and Ctrl+K elsewhere; `KbdShortcut keys={["mod", "K"]}`
  writes the keys the same way.
- Entries come from the list your routes or sidebar are built from, so the palette can't drift
  from the app.
- `group` sorts entries under headings; `keywords` find a page by other words ("preferences" finds
  Settings). The palette closes after `onSelect`.

## A theme from a brand colour

The whole app in the brand's colour, and one marketing section in a theme of its own.

```tsx
import {
  Button,
  Display,
  Lead,
  ThemeProvider,
  ThemeScope,
  ThemeToggle,
  themePresetFromColor,
} from "@zonsh/ui";
import type * as React from "react";

// Made once, at module scope: a new preset on every render would rebuild the theme each time.
const brand = themePresetFromColor("#0f766e", { neutral: "cool", corners: "subtle" });
const campaign = themePresetFromColor("#c2410c", {
  neutral: "warm",
  corners: "round",
  density: "comfortable",
});

/** The whole app in the brand colour, light and dark. */
export function App({ children }: { children: React.ReactNode }) {
  return (
    <ThemeProvider preset={brand}>
      <header className="flex justify-end p-4">
        <ThemeToggle />
      </header>
      {children}
      <SpringLaunch />
    </ThemeProvider>
  );
}

/** One marketing section in a theme of its own; the rest of the page keeps the app's. */
function SpringLaunch() {
  return (
    <ThemeScope preset={campaign} scheme="dark" className="px-6 py-16">
      <Display>Spring collection</Display>
      <Lead className="mt-4 max-w-xl">Linen and clay, new for the season.</Lead>
      <Button size="lg" className="mt-8">
        See the collection
      </Button>
    </ThemeScope>
  );
}
```

- `themePresetFromColor` makes a full theme from one colour: the primary, checked controls and the
  focus edge take its hue, and every text colour is checked for contrast in light and dark.
- `ThemeScope` gives one area its own preset, density and corners; menus and dialogs opened inside
  it take its theme too. `scheme="dark"` holds it dark.
- Make presets once, at module scope. For a server-rendered first paint, also render
  `themeFromPreset(preset).css` in a `<style>` in `<head>`.
- Never restyle components one by one for a theme.

## Dense app shell

A collapsible sidebar shell with 30px controls throughout, for a tool people work in all day.

```tsx
import {
  Separator,
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarInset,
  SidebarItem,
  SidebarMenuBadge,
  SidebarProvider,
  SidebarRail,
  SidebarTrigger,
  ThemeProvider,
  themePresetFromColor,
} from "@zonsh/ui";
import { FolderIcon, InboxIcon, SettingsIcon, UsersIcon } from "lucide-react";
import type * as React from "react";

// A grey keeps zon's grey primary; `density: "dense"` makes every control 30px high, app-wide.
const dense = themePresetFromColor("#71717a", { density: "dense" });

const pages = [
  { href: "/inbox", label: "Inbox", icon: InboxIcon, count: 4 },
  { href: "/projects", label: "Projects", icon: FolderIcon },
  { href: "/team", label: "Team", icon: UsersIcon },
];

export function AppShell({
  path,
  title,
  children,
}: {
  path: string;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <ThemeProvider preset={dense}>
      <SidebarProvider collapsible="icon" className="h-dvh">
        <Sidebar aria-label="Workspace" size="sm">
          <SidebarContent>
            <SidebarGroup>
              <SidebarGroupLabel>Workspace</SidebarGroupLabel>
              {pages.map((page) => (
                <SidebarItem key={page.href} href={page.href} current={path.startsWith(page.href)}>
                  <page.icon />
                  {page.label}
                  {page.count ? <SidebarMenuBadge>{page.count}</SidebarMenuBadge> : null}
                </SidebarItem>
              ))}
            </SidebarGroup>
          </SidebarContent>
          <SidebarFooter>
            <SidebarItem href="/settings" current={path.startsWith("/settings")}>
              <SettingsIcon />
              Settings
            </SidebarItem>
          </SidebarFooter>
          <SidebarRail />
        </Sidebar>
        <SidebarInset className="@container overflow-y-auto">
          <header className="flex items-center gap-3 border-b border-border/60 py-1.5 ps-1.5 pe-4">
            <SidebarTrigger size="icon-sm" />
            <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
            <span className="font-mono text-xs text-muted-foreground">Workspace / {title}</span>
          </header>
          <main className="px-6 py-6">{children}</main>
        </SidebarInset>
      </SidebarProvider>
    </ThemeProvider>
  );
}
```

- `density: "dense"` sets every control to 30px, and padding, gaps and type with it. A grey colour
  keeps zon's grey primary.
- `Sidebar size="sm"` gives it the matching 30px rows. `collapsible="icon"` folds it to an icon
  rail (⌘B / Ctrl+B); below 768px it becomes a sheet.
- `current` marks the page you are on (`aria-current="page"`): derive it from the route, not from
  clicks.

## Toasts for async work

One toast that says the work has started, then how it ended.

```tsx
import { Button, Toaster, toast } from "@zonsh/ui";

/** Your request: resolves with what the success toast names. */
async function publishRelease(version: string): Promise<string> {
  const response = await fetch(`/api/releases/${version}/publish`, { method: "POST" });
  if (!response.ok) throw new Error(`Publishing failed with ${response.status}`);
  return version;
}

export function PublishButton({ version }: { version: string }) {
  return (
    <Button
      variant="secondary"
      onClick={() =>
        toast
          .promise(publishRelease(version), {
            loading: { title: `Publishing ${version}…` },
            success: (published) => ({
              title: `${published} is published.`,
              description: "It reaches every mirror within a few minutes.",
            }),
            error: {
              title: `${version} wasn't published.`,
              description: "Nothing changed. Try again in a moment.",
            },
          })
          // toast.promise hands the promise back: the toast has already told people it failed.
          .catch(() => {})
      }
    >
      Publish {version}
    </Button>
  );
}

/** Mount one Toaster at the root of the app, once. */
export function App() {
  return (
    <>
      <PublishButton version="v2.4.0" />
      <Toaster />
    </>
  );
}
```

- `toast.promise` shows a spinner toast while the promise runs and turns it into the success or
  error toast; the success can use the resolved value.
- It hands the promise back: catch it, since the toast has already told people it failed.
- An error toast says what happened and what to do ("Nothing changed. Try again in a moment.").

## File upload with a progress list

Drop, pick or paste files, and watch each one upload.

```tsx
import { Button, FileDrop, FileDropItem, Progress } from "@zonsh/ui";
import * as React from "react";

interface Upload {
  id: number;
  file: File;
  progress: number;
  status: "uploading" | "done" | "failed";
  request?: XMLHttpRequest;
}

/** XMLHttpRequest, not fetch: only it reports how much of the body has been sent. */
function send(
  file: File,
  onProgress: (share: number) => void,
): { request: XMLHttpRequest; done: Promise<void> } {
  const request = new XMLHttpRequest();
  const done = new Promise<void>((resolve, reject) => {
    request.upload.onprogress = (event) => event.lengthComputable && onProgress(event.loaded / event.total);
    request.onload = () => (request.status < 300 ? resolve() : reject(new Error(String(request.status))));
    request.onerror = () => reject(new Error("network"));
    request.onabort = () => reject(new Error("aborted"));
  });
  const body = new FormData();
  body.append("file", file);
  request.open("POST", "/api/uploads");
  request.send(body);
  return { request, done };
}

let nextId = 0;

export function Attachments() {
  const [uploads, setUploads] = React.useState<Upload[]>([]);
  const update = (id: number, change: Partial<Upload>) =>
    setUploads((all) => all.map((upload) => (upload.id === id ? { ...upload, ...change } : upload)));

  const start = (file: File) => {
    const id = nextId++;
    const { request, done } = send(file, (share) => update(id, { progress: share * 100 }));
    setUploads((all) => [...all, { id, file, progress: 0, status: "uploading", request }]);
    done.then(
      () => update(id, { status: "done", progress: 100 }),
      () => update(id, { status: "failed" }),
    );
  };
  const remove = (upload: Upload) => {
    upload.request?.abort();
    setUploads((all) => all.filter((other) => other.id !== upload.id));
  };

  return (
    <div className="flex max-w-lg flex-col gap-3">
      <FileDrop
        aria-label="Add attachments"
        accept="image/*,application/pdf"
        maxSize={20 * 1024 * 1024}
        onFiles={(files) => files.forEach(start)}
      />
      <ul aria-label="Attachments" className="m-0 flex list-none flex-col gap-3 p-0">
        {uploads.map((upload) => (
          <li key={upload.id}>
            {upload.status === "done" ? (
              <FileDropItem file={upload.file} onRemove={() => remove(upload)} />
            ) : upload.status === "failed" ? (
              <div className="flex items-center justify-between gap-3 text-sm">
                <span role="alert" className="text-destructive">
                  {upload.file.name} wasn't uploaded.
                </span>
                <Button size="sm" variant="secondary" onClick={() => (remove(upload), start(upload.file))}>
                  Try again
                </Button>
              </div>
            ) : (
              <Progress label={upload.file.name} value={upload.progress} showValue />
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
```

- `FileDrop` checks `accept` and `maxSize` before `onFiles`; refused files go to `onReject`.
- `XMLHttpRequest` reports upload progress, which `fetch` doesn't. Each row is a `Progress` with
  the file's name as its label while it uploads, then a `FileDropItem` with a remove button.
- A failed upload says so in words, in a `role="alert"`, with a way to try again. Removing a file
  while it uploads aborts it.

## AI chat with a streaming reply

A conversation that follows the reply as it streams in, with a prompt bar that can stop it.

```tsx
import {
  Conversation,
  ConversationContent,
  ConversationScrollButton,
  Message,
  MessageAction,
  MessageActions,
  MessageContent,
  MessageText,
  PromptInput,
  PromptInputSubmit,
  PromptInputTextarea,
  PromptInputToolbar,
  Response,
  type PromptInputStatus,
} from "@zonsh/ui";
import * as React from "react";

interface Turn {
  id: number;
  from: "user" | "assistant";
  text: string;
}

/** Your endpoint: streams the reply as plain text, chunk by chunk. */
async function streamReply(turns: Turn[], signal: AbortSignal, onText: (text: string) => void) {
  const response = await fetch("/api/chat", { method: "POST", body: JSON.stringify(turns), signal });
  if (!response.ok || !response.body) throw new Error(`Chat failed with ${response.status}`);
  const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
  for (;;) {
    const { value, done } = await reader.read();
    if (done) return;
    onText(value);
  }
}

export function Chat() {
  const [turns, setTurns] = React.useState<Turn[]>([]);
  const [status, setStatus] = React.useState<PromptInputStatus>("ready");
  const controller = React.useRef<AbortController | null>(null);

  const send = async (prompt: string) => {
    const question: Turn = { id: Date.now(), from: "user", text: prompt };
    const reply: Turn = { id: question.id + 1, from: "assistant", text: "" };
    const history = [...turns, question];
    setTurns([...history, reply]);
    setStatus("submitted");
    controller.current = new AbortController();
    try {
      await streamReply(history, controller.current.signal, (chunk) => {
        setStatus("streaming");
        setTurns((all) =>
          all.map((turn) => (turn.id === reply.id ? { ...turn, text: turn.text + chunk } : turn)),
        );
      });
    } catch {
      // Stopped, or the connection dropped: what arrived stays on screen.
    } finally {
      setStatus("ready");
    }
  };

  const last = turns.at(-1);
  return (
    <div className="flex h-[40rem] flex-col gap-4">
      <Conversation aria-label="Conversation with the assistant">
        <ConversationContent>
          {turns.map((turn) => (
            <Message key={turn.id} from={turn.from}>
              <MessageContent>
                {turn.from === "user" ? (
                  <MessageText>{turn.text}</MessageText>
                ) : (
                  <Response streaming={status !== "ready" && turn === last}>{turn.text}</Response>
                )}
              </MessageContent>
              {turn.from === "assistant" && turn.text && !(status !== "ready" && turn === last) && (
                <MessageActions>
                  <MessageAction label="Copy" copy={turn.text} />
                </MessageActions>
              )}
            </Message>
          ))}
        </ConversationContent>
        <ConversationScrollButton />
      </Conversation>
      <PromptInput
        status={status}
        onSubmit={(prompt) => void send(prompt)}
        onStop={() => controller.current?.abort()}
        aria-label="Ask the assistant"
      >
        <PromptInputTextarea placeholder="Ask anything about your notes" />
        <PromptInputToolbar>
          <PromptInputSubmit />
        </PromptInputToolbar>
      </PromptInput>
    </div>
  );
}
```

- `Conversation` sticks to the bottom while the reply streams and stays put when people scroll up;
  `ConversationScrollButton` brings them back.
- `Response streaming` writes the markdown out evenly as chunks arrive, and is safe with untrusted
  model output.
- `PromptInput status` turns the send button into a spinner (`submitted`) and a stop button
  (`streaming`); `onStop` aborts the request, and what arrived stays.
- The copy action appears once a reply has finished.

## Kanban board

Cards in columns, dragged between them with the pointer, a long press or the keyboard.

```tsx
import {
  Item,
  ItemContent,
  ItemDescription,
  ItemTitle,
  Sortable,
  SortableHandle,
  SortableItem,
  SortableList,
} from "@zonsh/ui";
import * as React from "react";

interface Card {
  title: string;
  owner: string;
}

const stages = [
  { id: "todo", label: "To do" },
  { id: "doing", label: "In progress" },
  { id: "done", label: "Done" },
] as const;

type Board = Record<(typeof stages)[number]["id"], string[]>;

/** Your save: the card's new place, sent once the drop has settled. */
async function moveCard(card: string, stage: string, index: number) {
  await fetch(`/api/cards/${card}`, { method: "PATCH", body: JSON.stringify({ stage, index }) });
}

export function TaskBoard({ cards, initial }: { cards: Record<string, Card>; initial: Board }) {
  const [board, setBoard] = React.useState(initial);

  return (
    <Sortable
      value={board}
      onValueChange={setBoard}
      onMoveEnd={({ item, to, cancelled }) => {
        if (!cancelled) void moveCard(item, to.list, to.index);
      }}
      className="grid gap-6 md:grid-cols-3"
    >
      {stages.map((stage) => (
        <section key={stage.id} aria-labelledby={`stage-${stage.id}`} className="flex flex-col gap-3">
          <h3
            id={`stage-${stage.id}`}
            className="m-0 flex items-baseline justify-between border-b border-border/60 pb-2 text-[13px] font-medium"
          >
            {stage.label}
            <span className="font-mono text-xs font-normal text-muted-foreground tabular-nums">
              {board[stage.id].length}
            </span>
          </h3>
          <SortableList
            id={stage.id}
            label={stage.label}
            aria-labelledby={`stage-${stage.id}`}
            className="m-0 flex min-h-24 list-none flex-col gap-2 p-0"
          >
            {board[stage.id].map((id) => (
              <SortableItem key={id} value={id} label={cards[id]!.title} className="group/card">
                <Item variant="raised" size="sm" className="ps-1.5 group-data-lifted/card:shadow-overlay">
                  <SortableHandle />
                  <ItemContent>
                    <ItemTitle>{cards[id]!.title}</ItemTitle>
                    <ItemDescription>{cards[id]!.owner}</ItemDescription>
                  </ItemContent>
                </Item>
              </SortableItem>
            ))}
          </SortableList>
        </section>
      ))}
    </Sortable>
  );
}
```

- `Sortable` holds every column as one value, `{ list: [ids] }`; `onValueChange` gives the new
  one after each move.
- `onMoveEnd` fires once the drop settles, which is when to save. Every move is read out in a
  live region.
- `SortableHandle` is the keyboard way in: Space picks a card up, the arrows move it (left and
  right between columns), Space drops it, Escape puts it back.
- Cards are raised `Item`s: things that can be picked up are the one place for a card look.

## Room booking scheduler

Bookings per room through the day, moved and resized with the pointer or the keyboard.

```tsx
import { Scheduler, type SchedulerItem, type SchedulerRow } from "@zonsh/ui/scheduler";
import { DoorOpenIcon } from "lucide-react";
import * as React from "react";

const rooms: SchedulerRow[] = [
  { id: "atrium", title: "Atrium", description: "12 seats · screen", icon: <DoorOpenIcon /> },
  { id: "library", title: "Library", description: "6 seats", icon: <DoorOpenIcon /> },
  { id: "booth", title: "Phone booth", description: "1 seat", icon: <DoorOpenIcon /> },
];

/** Your save: the booking as it is after a move, a resize or a change of room. */
async function saveBooking(booking: SchedulerItem) {
  const response = await fetch(`/api/bookings/${booking.id}`, {
    method: "PUT",
    body: JSON.stringify(booking),
  });
  if (!response.ok) throw new Error(`Saving failed with ${response.status}`);
}

export function RoomBookings({ initial, day }: { initial: SchedulerItem[]; day: Date }) {
  const [bookings, setBookings] = React.useState(initial);

  return (
    <Scheduler
      aria-label="Meeting rooms"
      layout="resource"
      rows={rooms}
      items={bookings}
      onItemsChange={(next, { item, previous }) => {
        setBookings(next);
        // Saved after the change is on screen; put it back if the server refuses it.
        saveBooking(item).catch(() =>
          setBookings((all) => all.map((booking) => (booking.id === item.id ? previous : booking))),
        );
      }}
      defaultZoom="day"
      zooms={["day", "week"]}
      defaultDate={day}
      defaultListWidth={180}
    />
  );
}
```

- `layout="resource"` gives each room a row; overlapping bookings stack, and a booking can move to
  another room.
- `onItemsChange` passes the changed `item` and the `previous` one: show the change at once, save
  it, and put the previous one back if the server refuses.
- `Scheduler` has its own entry, `@zonsh/ui/scheduler`. `zooms` limits the zoom levels offered.
