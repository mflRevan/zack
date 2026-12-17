# Sidebar

```tsx
import { Sidebar, SidebarGroup, SidebarGroupLabel, SidebarItem } from "@zonsh/ui";
import * as React from "react";

/**
 * The current page for a demo: each row's link props, and a click that moves `current` to it
 * (a real app sets `current` from its router instead).
 */
function useCurrentPage(initial: string) {
  const [page, setPage] = React.useState(initial);
  const link = (id: string) => ({
    href: `#${id}`,
    current: id === page,
    onClick: (event: React.MouseEvent) => {
      event.preventDefault();
      setPage(id);
    },
  });
  return { page, link };
}

export function Docs() {
  const { link } = useCurrentPage("intro");
  return (
    <Sidebar aria-label="Documentation" className="max-w-60">
      <SidebarGroup>
        <SidebarGroupLabel>Getting started</SidebarGroupLabel>
        <SidebarItem {...link("intro")}>Introduction</SidebarItem>
        <SidebarItem {...link("install")}>Installation</SidebarItem>
        <SidebarItem {...link("theming")}>Theming</SidebarItem>
      </SidebarGroup>
      <SidebarGroup>
        <SidebarGroupLabel>Components</SidebarGroupLabel>
        <SidebarItem {...link("button")}>Button</SidebarItem>
        <SidebarItem {...link("select")}>Select</SidebarItem>
        <SidebarItem {...link("tabs")}>Tabs</SidebarItem>
      </SidebarGroup>
    </Sidebar>
  );
}
```

Eyebrow group labels and 38px `material-row` rows, raised for the current page; the raised row glides when the page changes (at once under reduced motion). Hover only brightens the label; `hover="glide"` adds a soft fill that follows the pointer. On its own `Sidebar` is a `<nav>`; inside a `SidebarProvider` it is an app shell that collapses off-canvas or to an icon rail, remembers its state, toggles with ⌘B / Ctrl+B and becomes a sheet below 768px.

## Usage

```tsx
import { ScrollArea, Sidebar, SidebarGroup, SidebarGroupLabel, SidebarItem } from "@zonsh/ui";

<Sidebar aria-label="Documentation">
  <SidebarGroup>
    <SidebarGroupLabel>Getting started</SidebarGroupLabel>
    <SidebarItem href="/docs" current>
      Introduction
    </SidebarItem>
    <SidebarItem href="/docs/install">Installation</SidebarItem>
  </SidebarGroup>
</Sidebar>;

// A long sidebar: scrolls, no scrollbar, faded edges.
<aside className="sticky top-0 h-svh w-64">
  <ScrollArea scrollbar={false} className="h-full" contentClassName="px-3 py-6">
    <Sidebar aria-label="Documentation">…</Sidebar>
  </ScrollArea>
</aside>;
```

- `SidebarItem.current` — the current page.
- `SidebarItem.render` — your router's link ([Router links](#router-links)).
- `SidebarProvider.collapsible` — `"offcanvas"`, `"icon"` or `"none"`.

## When to use

- Sections beside docs or settings: `Sidebar` alone. The frame of a tool: `SidebarProvider` + `Sidebar` + `SidebarInset` (`collapsible="icon"` when sections have clear icons).
- Not for a marketing header (`SiteHeader`) or panels in place (`Tabs`).

A sidebar scrolls with an edge fade and no scrollbar: `SidebarContent` in the shell, a `ScrollArea scrollbar={false}` on its own.

The app shell:

```tsx
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarItem,
  SidebarProvider,
  SidebarRail,
  SidebarTrigger,
} from "@zonsh/ui";

<SidebarProvider collapsible="icon">
  <Sidebar aria-label="Workspace">
    <SidebarHeader>…logo…</SidebarHeader>
    <SidebarContent>
      <SidebarGroup>
        <SidebarGroupLabel>Workspace</SidebarGroupLabel>
        <SidebarItem href="/projects" current>
          <FolderIcon />
          Projects
        </SidebarItem>
      </SidebarGroup>
    </SidebarContent>
    <SidebarFooter>…</SidebarFooter>
    <SidebarRail />
  </Sidebar>
  <SidebarInset>
    <header className="flex items-center gap-3 border-b border-border/60 py-2 pr-4 pl-2">
      <SidebarTrigger />…
    </header>
    …page…
  </SidebarInset>
</SidebarProvider>;
```

Pad the toolbar row `py-2 ps-2` so the 36px trigger sits evenly; a `Separator` after it gets equal space.

## Examples

### With icons

16px icons; a trailing `Kbd` or `Tag` takes `ml-auto`.

```tsx
import { KbdShortcut, Sidebar, SidebarGroup, SidebarGroupLabel, SidebarItem } from "@zonsh/ui";
import { FileTextIcon, LayoutGridIcon, SearchIcon, SettingsIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// useCurrentPage: as in the first example on this page that uses them.

export function WithIcons() {
  const { link } = useCurrentPage("overview");
  return (
    <Sidebar aria-label="Workspace" className="max-w-60">
      <SidebarGroup>
        <SidebarGroupLabel>Workspace</SidebarGroupLabel>
        <SidebarItem {...link("search")}>
          <SearchIcon />
          Search
          <KbdShortcut keys={["/"]} className="ml-auto" />
        </SidebarItem>
        <SidebarItem {...link("overview")}>
          <LayoutGridIcon />
          Overview
        </SidebarItem>
        <SidebarItem {...link("documents")}>
          <FileTextIcon />
          Documents
        </SidebarItem>
        <SidebarItem {...link("team")}>
          <UsersIcon />
          Team
        </SidebarItem>
        <SidebarItem {...link("settings")}>
          <SettingsIcon />
          Settings
        </SidebarItem>
      </SidebarGroup>
    </Sidebar>
  );
}
```

### Nested rows

`SidebarSubmenu` opens nested rows on a hairline. `active` (a nested row is current) brightens the parent and opens it. In the icon rail, pressing it expands the sidebar. One level only; the parent is a toggle, not a page.

```tsx
import { Sidebar, SidebarGroup, SidebarGroupLabel, SidebarItem, SidebarSubmenu } from "@zonsh/ui";
import { ActivityIcon, FolderIcon, LayoutGridIcon, SettingsIcon } from "lucide-react";
import * as React from "react";

// useCurrentPage: as in the first example on this page that uses them.

export function Nested() {
  const { page, link } = useCurrentPage("members");
  const settings = ["general", "members", "billing"];
  return (
    <Sidebar aria-label="Workspace" className="max-w-60">
      <SidebarGroup>
        <SidebarGroupLabel>Workspace</SidebarGroupLabel>
        <SidebarItem {...link("overview")}>
          <LayoutGridIcon />
          Overview
        </SidebarItem>
        <SidebarItem {...link("projects")}>
          <FolderIcon />
          Projects
        </SidebarItem>
        <SidebarSubmenu label="Settings" icon={<SettingsIcon />} active={settings.includes(page)}>
          <SidebarItem {...link("general")}>General</SidebarItem>
          <SidebarItem {...link("members")}>Members</SidebarItem>
          <SidebarItem {...link("billing")}>Billing</SidebarItem>
        </SidebarSubmenu>
        <SidebarSubmenu label="Reports" icon={<ActivityIcon />}>
          <SidebarItem {...link("weekly")}>Weekly</SidebarItem>
          <SidebarItem {...link("exports")}>Exports</SidebarItem>
        </SidebarSubmenu>
      </SidebarGroup>
    </Sidebar>
  );
}
```

### App shell

`collapsible="icon"`: trigger and rail animate the width, the shortcut is instant. Collapsed rows are 38px squares with tooltips; labels and `SidebarMenuBadge` counts hide. The toolbar row is sticky on `surface-page`, not `bg-background` (a darker strip in dark mode).

```tsx
import { PageHeader, Breadcrumb, Button, KbdShortcut, useShortcutKeys, Separator, Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarMenuBadge, SidebarProvider, SidebarRail, SidebarSeparator, SidebarTrigger, Toolbar, ToolbarButton } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { FileTextIcon, FolderIcon, InboxIcon, LayoutGridIcon, LifeBuoyIcon, PlugIcon, RocketIcon, SearchIcon, SettingsIcon, SlidersHorizontalIcon, UsersIcon } from "lucide-react";
import * as React from "react";

/** Your product's mark — a placeholder for "Acme". Replace it and the name with your own; never zon's Logo. */
function AcmeMark() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M3.5 20.5 12 3.5l8.5 17z" />
      <path d="M8 14.5h8" />
    </svg>
  );
}

/** How to collapse the sidebar, with the keys written for the device; touch-only, no keys. */
function CollapseHint() {
  const { hasKeyboard } = useShortcutKeys();
  return hasKeyboard ? (
    <>
      Press <KbdShortcut keys={["mod", "B"]} className="align-middle" /> to collapse the sidebar to its icon
      rail; hover a square for its name. Below 768px it becomes a sheet.
    </>
  ) : (
    <>Below 768px the sidebar is a sheet: open it with the menu button.</>
  );
}

const workspace = [
  { id: "overview", label: "Overview", icon: LayoutGridIcon },
  { id: "inbox", label: "Inbox", icon: InboxIcon, count: 4 },
  { id: "projects", label: "Projects", icon: FolderIcon, count: 12 },
  { id: "deploys", label: "Deploys", icon: RocketIcon },
];

const connections = [
  { id: "integrations", label: "Integrations", icon: PlugIcon },
  { id: "documents", label: "Documents", icon: FileTextIcon },
  { id: "team", label: "Team", icon: UsersIcon },
];

/** The footer rows of the app shells: pages too, so the current row can move there. */
const footerPages: Record<string, string> = { help: "Help", settings: "Settings" };

export function AppShell() {
  const [page, setPage] = React.useState("projects");
  const all = [...workspace, ...connections];
  const currentLabel = all.find((item) => item.id === page)?.label ?? footerPages[page] ?? "Overview";

  const row = (item: (typeof all)[number] & { count?: number }) => (
    <SidebarItem
      key={item.id}
      href={`#${item.id}`}
      current={item.id === page}
      onClick={(event) => {
        event.preventDefault();
        setPage(item.id);
      }}
    >
      <item.icon />
      {item.label}
      {item.count ? <SidebarMenuBadge>{item.count}</SidebarMenuBadge> : null}
    </SidebarItem>
  );

  return (
    <SidebarProvider
      collapsible="icon"
      storageKey={null}
      className="h-[560px] min-h-0 w-full overflow-hidden surface-container"
    >
      <Sidebar aria-label="Workspace">
        <SidebarHeader>
          <div className="flex min-h-(--control-h) items-center gap-2.5 overflow-hidden px-[7px] whitespace-nowrap">
            <Wordmark mark={<AcmeMark />} size={24}>
              Acme
            </Wordmark>
          </div>
        </SidebarHeader>
        <SidebarSeparator />
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Workspace</SidebarGroupLabel>
            {workspace.map(row)}
          </SidebarGroup>
          <SidebarGroup>
            <SidebarGroupLabel>Connections</SidebarGroupLabel>
            {connections.map(row)}
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <SidebarItem
            href="#help"
            current={page === "help"}
            onClick={(event) => {
              event.preventDefault();
              setPage("help");
            }}
          >
            <LifeBuoyIcon />
            Help
          </SidebarItem>
          <SidebarItem
            href="#settings"
            current={page === "settings"}
            onClick={(event) => {
              event.preventDefault();
              setPage("settings");
            }}
          >
            <SettingsIcon />
            Settings
          </SidebarItem>
        </SidebarFooter>
        <SidebarRail />
      </Sidebar>
      <SidebarInset className="@container overflow-y-auto">
        <header className="surface-page sticky top-0 z-10 flex shrink-0 items-center gap-3 border-b border-border/60 py-2 pr-4 pl-2 @xl:py-1.5">
          <SidebarTrigger />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <Breadcrumb items={[{ label: "Workspace", href: "#workspace" }, { label: currentLabel }]} />
          <Toolbar aria-label="View" className="ml-auto @max-xl:hidden">
            <ToolbarButton aria-label="Search">
              <SearchIcon />
            </ToolbarButton>
            <ToolbarButton aria-label="Filters">
              <SlidersHorizontalIcon />
            </ToolbarButton>
          </Toolbar>
          <Button size="sm" className="@max-xl:ml-auto">
            Create project
          </Button>
        </header>
        <div className="flex flex-col gap-8 px-6 py-8 @xl:px-10">
          <PageHeader as="h2" eyebrow="Workspace" title={currentLabel} description={<CollapseHint />} />
          <ul className="m-0 list-none p-0">
            {["Docs site", "Mobile app", "Design tokens", "Release notes"].map((name, i) => (
              <li
                key={name}
                className="grid grid-cols-[3rem_minmax(0,1fr)_auto] items-center gap-4 border-t border-border/60 py-4 last:border-b"
              >
                <span className="font-mono text-xs text-muted-foreground tabular-nums">
                  {String(i + 1).padStart(2, "0")}
                </span>
                <span className="text-15">{name}</span>
                <span className="font-mono text-xs text-muted-foreground">Ready</span>
              </li>
            ))}
          </ul>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

### Off-canvas

The default: the panel slides away.

```tsx
import { Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarInset, SidebarItem, SidebarProvider, SidebarTrigger } from "@zonsh/ui";
import * as React from "react";

// useCurrentPage: as in the first example on this page that uses them.

const settingsPages = [
  { id: "profile", label: "Profile" },
  { id: "notifications", label: "Notifications" },
  { id: "billing", label: "Billing" },
  { id: "security", label: "Security" },
];

export function Offcanvas() {
  const { page, link } = useCurrentPage("profile");
  const label = settingsPages.find((item) => item.id === page)?.label;
  return (
    <SidebarProvider
      storageKey={null}
      keyboardShortcut={false}
      className="h-[420px] min-h-0 w-full overflow-hidden surface-container"
    >
      <Sidebar aria-label="Settings">
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Settings</SidebarGroupLabel>
            {settingsPages.map((item) => (
              <SidebarItem key={item.id} {...link(item.id)}>
                {item.label}
              </SidebarItem>
            ))}
          </SidebarGroup>
        </SidebarContent>
      </Sidebar>
      <SidebarInset className="@container">
        <header className="flex items-center gap-3 border-b border-border/60 py-2 pr-4 pl-2">
          <SidebarTrigger />
          <span className="font-mono text-xs text-muted-foreground">Settings / {label}</span>
        </header>
        <div className="flex flex-col gap-3 px-6 py-8 @xl:px-10">
          <h2 className="m-0 font-heading text-30 leading-[1.1] font-light tracking-[-0.02em]">{label}</h2>
          <p className="m-0 max-w-[52ch] text-15 leading-relaxed text-foreground-soft">
            The trigger slides the whole panel away and gives the page its full width.
          </p>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

### Inset

The page becomes a raised 20px panel with an 8px margin; for workspaces, not documentation.

```tsx
import { Separator, Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarProvider, SidebarTrigger } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { ActivityIcon, FileTextIcon, FolderIcon, InboxIcon, SettingsIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, footerPages: as in the first example on this page that uses them.

export function Inset() {
  const [page, setPage] = React.useState("inbox");
  const rows = [
    { id: "inbox", label: "Inbox", icon: InboxIcon },
    { id: "projects", label: "Projects", icon: FolderIcon },
    { id: "documents", label: "Documents", icon: FileTextIcon },
    { id: "activity", label: "Activity", icon: ActivityIcon },
  ];
  const current = rows.find((row) => row.id === page)?.label ?? footerPages[page] ?? "Inbox";
  return (
    <SidebarProvider
      storageKey={null}
      keyboardShortcut={false}
      className="h-[480px] min-h-0 w-full overflow-hidden border border-field-edge"
    >
      <Sidebar aria-label="Workspace" variant="inset">
        <SidebarHeader>
          <div className="flex min-h-(--control-h) items-center gap-2.5 px-[7px]">
            <Wordmark mark={<AcmeMark />} size={24}>
              Acme
            </Wordmark>
          </div>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Workspace</SidebarGroupLabel>
            {rows.map((row) => (
              <SidebarItem
                key={row.id}
                href={`#${row.id}`}
                current={row.id === page}
                onClick={(event) => {
                  event.preventDefault();
                  setPage(row.id);
                }}
              >
                <row.icon />
                {row.label}
              </SidebarItem>
            ))}
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <SidebarItem
            href="#settings"
            current={page === "settings"}
            onClick={(event) => {
              event.preventDefault();
              setPage("settings");
            }}
          >
            <SettingsIcon />
            Settings
          </SidebarItem>
        </SidebarFooter>
      </Sidebar>
      <SidebarInset className="@container overflow-y-auto">
        <header className="flex shrink-0 items-center gap-3 border-b border-border/60 py-2 pr-4 pl-2">
          <SidebarTrigger />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <span className="font-mono text-xs text-muted-foreground">Workspace / {current}</span>
        </header>
        <div className="flex flex-col gap-3 px-6 py-8 @xl:px-10">
          <h2 className="m-0 font-heading text-30 leading-[1.1] font-light tracking-[-0.02em]">{current}</h2>
          <p className="m-0 max-w-[52ch] text-15 leading-relaxed text-foreground-soft">
            The sidebar is the ground; the page is a raised panel set into it. Collapse the sidebar and the
            panel keeps its margin on every side.
          </p>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

### Floating

The sidebar becomes the raised panel, 8px from the edges; the page stays flat.

```tsx
import { Separator, Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarProvider, SidebarTrigger } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { ActivityIcon, FileTextIcon, FolderIcon, InboxIcon, SettingsIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, footerPages: as in the first example on this page that uses them.

export function Floating() {
  const [page, setPage] = React.useState("projects");
  const rows = [
    { id: "inbox", label: "Inbox", icon: InboxIcon },
    { id: "projects", label: "Projects", icon: FolderIcon },
    { id: "documents", label: "Documents", icon: FileTextIcon },
    { id: "activity", label: "Activity", icon: ActivityIcon },
  ];
  const current = rows.find((row) => row.id === page)?.label ?? footerPages[page] ?? "Projects";
  return (
    <SidebarProvider
      collapsible="icon"
      storageKey={null}
      keyboardShortcut={false}
      className="h-[480px] min-h-0 w-full overflow-hidden border border-field-edge"
    >
      <Sidebar aria-label="Workspace" variant="floating">
        <SidebarHeader>
          <div className="flex min-h-(--control-h) items-center gap-2.5 overflow-hidden px-[7px] whitespace-nowrap">
            <Wordmark mark={<AcmeMark />} size={24}>
              Acme
            </Wordmark>
          </div>
        </SidebarHeader>
        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel>Workspace</SidebarGroupLabel>
            {rows.map((row) => (
              <SidebarItem
                key={row.id}
                href={`#${row.id}`}
                current={row.id === page}
                onClick={(event) => {
                  event.preventDefault();
                  setPage(row.id);
                }}
              >
                <row.icon />
                {row.label}
              </SidebarItem>
            ))}
          </SidebarGroup>
        </SidebarContent>
        <SidebarFooter>
          <SidebarItem
            href="#settings"
            current={page === "settings"}
            onClick={(event) => {
              event.preventDefault();
              setPage("settings");
            }}
          >
            <SettingsIcon />
            Settings
          </SidebarItem>
        </SidebarFooter>
      </Sidebar>
      <SidebarInset className="@container overflow-y-auto">
        <header className="flex shrink-0 items-center gap-3 border-b border-border/60 py-2 pr-4 pl-2">
          <SidebarTrigger />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <span className="font-mono text-xs text-muted-foreground">Workspace / {current}</span>
        </header>
        <div className="flex flex-col gap-3 px-6 py-8 @xl:px-10">
          <h2 className="m-0 font-heading text-30 leading-[1.1] font-light tracking-[-0.02em]">{current}</h2>
          <p className="m-0 max-w-[52ch] text-15 leading-relaxed text-foreground-soft">
            The sidebar is a panel resting on the page. Collapse it to the icon rail and it keeps its margin.
          </p>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

### Dense

`size="sm"`: 30px rows and controls, for tools with many sections.

```tsx
import { Separator, Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarItem, SidebarMenuBadge, SidebarProvider, SidebarRail, SidebarTrigger } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { ActivityIcon, FileTextIcon, FolderIcon, InboxIcon, LayoutGridIcon, PlugIcon, SettingsIcon, UsersIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, footerPages: as in the first example on this page that uses them.

export function Dense() {
  const [page, setPage] = React.useState("projects");
  const groups = [
    {
      label: "Workspace",
      rows: [
        { id: "inbox", label: "Inbox", icon: InboxIcon, count: 4 },
        { id: "projects", label: "Projects", icon: FolderIcon },
        { id: "documents", label: "Documents", icon: FileTextIcon },
        { id: "activity", label: "Activity", icon: ActivityIcon },
        { id: "overview", label: "Overview", icon: LayoutGridIcon },
      ],
    },
    {
      label: "Connections",
      rows: [
        { id: "integrations", label: "Integrations", icon: PlugIcon },
        { id: "team", label: "Team", icon: UsersIcon },
      ],
    },
  ];
  const current =
    groups.flatMap((g) => g.rows).find((row) => row.id === page)?.label ?? footerPages[page] ?? "Projects";
  return (
    <SidebarProvider
      collapsible="icon"
      storageKey={null}
      keyboardShortcut={false}
      className="h-[460px] min-h-0 w-full overflow-hidden surface-container"
    >
      <Sidebar aria-label="Workspace" size="sm">
        <SidebarHeader>
          <div className="flex min-h-(--control-h) items-center gap-2 overflow-hidden px-[6px] whitespace-nowrap">
            <Wordmark mark={<AcmeMark />} size={20}>
              Acme
            </Wordmark>
          </div>
        </SidebarHeader>
        <SidebarContent>
          {groups.map((group) => (
            <SidebarGroup key={group.label}>
              <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
              {group.rows.map((row) => (
                <SidebarItem
                  key={row.id}
                  href={`#${row.id}`}
                  current={row.id === page}
                  onClick={(event) => {
                    event.preventDefault();
                    setPage(row.id);
                  }}
                >
                  <row.icon />
                  {row.label}
                  {"count" in row && row.count ? <SidebarMenuBadge>{row.count}</SidebarMenuBadge> : null}
                </SidebarItem>
              ))}
            </SidebarGroup>
          ))}
        </SidebarContent>
        <SidebarFooter>
          <SidebarItem
            href="#settings"
            current={page === "settings"}
            onClick={(event) => {
              event.preventDefault();
              setPage("settings");
            }}
          >
            <SettingsIcon />
            Settings
          </SidebarItem>
        </SidebarFooter>
        <SidebarRail />
      </Sidebar>
      <SidebarInset className="@container overflow-y-auto">
        <header className="flex shrink-0 items-center gap-3 border-b border-border/60 py-1.5 pr-4 pl-1.5">
          <SidebarTrigger size="icon-sm" />
          <Separator orientation="vertical" className="my-auto h-4 min-h-0 self-center" />
          <span className="font-mono text-xs text-muted-foreground">Workspace / {current}</span>
        </header>
        <div className="flex flex-col gap-3 px-6 py-8 @xl:px-10">
          <h2 className="m-0 font-heading text-30 leading-[1.1] font-light tracking-[-0.02em]">{current}</h2>
          <p className="m-0 max-w-[52ch] text-15 leading-relaxed text-foreground-soft">
            Thirty-pixel rows and tighter groups fit more sections on screen. Collapsed, the icon rail is
            narrower too.
          </p>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
```

### Router links

A router link's own `aria-current` wins over `current`; TanStack Router marks every parent path, raising "Settings" on `/settings/profile`. Make the router exact, or pass `current`:

```tsx
// TanStack Router: only the exact path is current.
<SidebarItem render={<Link to="/settings" activeOptions={{ exact: true }} />}>Settings</SidebarItem>;

// Next.js: compare the path yourself; next/link sets no aria-current of its own.
const pathname = usePathname();
<SidebarItem render={<Link href="/settings" />} current={pathname === "/settings"}>
  Settings
</SidebarItem>;

// React Router: NavLink sets aria-current too; use end, or a plain Link with current.
<SidebarItem render={<NavLink to="/settings" end />}>Settings</SidebarItem>;
```

Only one row is current at a time.

### A sidebar inside the app shell

A second list inside the shell (a settings page's own navigation) takes `standalone`: a plain `<nav>` that never collapses or becomes a sheet.

```tsx
<SidebarInset>
  <div className="grid gap-10 md:grid-cols-[12rem_minmax(0,1fr)]">
    <Sidebar standalone aria-label="Settings">
      <SidebarGroup>
        <SidebarItem href="/settings/profile" current>
          Profile
        </SidebarItem>
        <SidebarItem href="/settings/account">Account</SidebarItem>
        <SidebarItem href="/settings/notifications">Notifications</SidebarItem>
      </SidebarGroup>
    </Sidebar>
    <div>…the section's form…</div>
  </div>
</SidebarInset>
```

On a phone, prefer a `Select` or `Tabs` above the content.

## Props

| Prop                                    | Type                                                                                               | Default         |
| --------------------------------------- | -------------------------------------------------------------------------------------------------- | --------------- |
| `SidebarItem.current`                   | `boolean` — sets `aria-current="page"`                                                             | `false`         |
| `SidebarItem.render`                    | `ReactElement` — e.g. a router `Link`                                                              | `<a>`           |
| `SidebarItem.tooltip`                   | `ReactNode \| false` — icon-rail tooltip                                                           | the row's text  |
| `Sidebar`                               | `<nav>` props — give it an `aria-label`                                                            | —               |
| `Sidebar.side`                          | `"left" \| "right"` — in an app shell                                                              | `"left"`        |
| `Sidebar.variant`                       | `"sidebar" \| "inset" \| "floating"` — hairline, the page as a raised panel, or the sidebar as one | `"sidebar"`     |
| `Sidebar.size`                          | `"default" \| "sm"` — 38px rows, or the dense 30px sidebar                                         | `"default"`     |
| `Sidebar.standalone`                    | `boolean` — inside a `SidebarProvider`, a plain `<nav>`, not the shell's panel                     | `false`         |
| `SidebarSubmenu.label`                  | `ReactNode` — the parent row's label                                                               | —               |
| `SidebarSubmenu.icon`                   | `ReactNode` — the parent row's 16px icon                                                           | —               |
| `SidebarSubmenu.active`                 | `boolean` — a nested row is current: foreground label, open at first                               | `false`         |
| `SidebarSubmenu.open` / `defaultOpen`   | `boolean` — controlled, or open at first                                                           | `active`        |
| `SidebarSubmenu.onOpenChange`           | `(open: boolean) => void`                                                                          | —               |
| `SidebarSubmenu.tooltip`                | `ReactNode` — icon-rail tooltip                                                                    | the label       |
| `Sidebar.hover`                         | `"text" \| "glide"` — hover only brightens the label, or adds a gliding fill                       | `"text"`        |
| `SidebarProvider.collapsible`           | `"offcanvas" \| "icon" \| "none"`                                                                  | `"offcanvas"`   |
| `SidebarProvider.defaultOpen`           | `boolean`                                                                                          | `true`          |
| `SidebarProvider.open` / `onOpenChange` | controlled desktop state                                                                           | —               |
| `SidebarProvider.storageKey`            | `string \| null` — localStorage key and cookie name                                                | `"zon-sidebar"` |
| `SidebarProvider.keyboardShortcut`      | `string \| false` — with ⌘ on Apple devices, Ctrl elsewhere                                        | `"b"`           |
| `SidebarContent`                        | `ScrollArea` props (`contentClassName` …)                                                          | —               |
| `SidebarTrigger`                        | `Button` props                                                                                     | ghost, icon     |

`SidebarTrigger` takes any `Button` variant (`"bare"` lights only the icon). `SidebarItem` forwards anchor props. `SidebarSubmenu` is a Base UI `Collapsible` (`data-slot="sidebar-submenu"`, `data-active`, rows in `sidebar-submenu-panel`). Group, label, header and footer are `<div>`s; `SidebarInset` is a `<main>`. `useSidebar()` returns `{ state, open, setOpen, openMobile, setOpenMobile, isMobile, toggleSidebar, collapsible }`.

The shell is `min-h-svh`; embedded, give it a height (`h-[560px] min-h-0`). Widths: `--sidebar-width` (16rem at the default density, following the type: about 14.3rem dense, 17.7rem spacious), `--sidebar-width-icon`. The state is in localStorage and a cookie, so a server can pass `defaultOpen` and render the right width first; storage failures are ignored. The panel has `data-state`, `data-collapsible` and `data-side`.

On a phone, pair it with a `BottomNav` (`SidebarInset` reserves its height; "More" can call `setOpenMobile(true)`); see [BottomNav: With a sidebar](./bottom-nav.md#with-a-sidebar).

Names come from `messages.sidebar` (`toggle`, `navigation`).

## Brand rules

- **Do** mark the current page with `current`, keep rows 38px (no `h-*`), and give every row an icon for the icon rail.
- **Don't** use a flat fill, bold or a coloured bar for the current row, or `--control-surface` for hover.
- **Don't** show a scrollbar or box the panel.

## Accessibility

- An `aria-label` names the `<nav>` and the mobile sheet. Rows are real links; collapsed, they keep their text and show it as a tooltip.
- `SidebarTrigger` ("Toggle sidebar") reports `aria-expanded`; show its shortcut with `<KbdShortcut keys={["mod", "B"]} />`. The rail is skipped by Tab.
- Off-canvas, the hidden panel is `inert`. The mobile sheet traps focus and closes on a swipe, an outside click, or a chosen link row (even one routing on the client); a button row keeps it open by preventing the default. A submenu parent (`aria-expanded`) doesn't close it.
- A disabled row: `aria-disabled="true"`, no `href`.

### Keyboard

| Key             | What it does                                                                |
| --------------- | --------------------------------------------------------------------------- |
| Tab / Shift+Tab | Moves through the rows, `SidebarTrigger` and the rows of an open submenu    |
| Enter           | Follows the focused row's link                                              |
| Enter / Space   | Opens or closes a submenu from its parent row, or presses `SidebarTrigger`  |
| ⌘B / Ctrl+B     | Opens or closes the sidebar, or the mobile sheet, from anywhere on the page |
| Escape          | Closes the mobile sheet                                                     |

⌘B on Apple devices, Ctrl+B elsewhere, never both (a Mac's Ctrl+B still moves the caret back); left to a contenteditable and to earlier handlers. Change it with `keyboardShortcut`, or `false`; `collapsible="none"` has none.

---

- Import: `import { Sidebar, SidebarGroup, SidebarGroupLabel, SidebarItem, SidebarSubmenu, SidebarProvider, useSidebar, SidebarTrigger } from "@zonsh/ui"`
- Source: `packages/ui/src/components/sidebar.tsx`
