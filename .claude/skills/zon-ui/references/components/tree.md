# Tree

```tsx
import { Tree, type TreeNode } from "@zonsh/ui";
import { FileCodeIcon, FileJsonIcon, FileTextIcon, FolderIcon, FolderOpenIcon, ImageIcon } from "lucide-react";

/** A folder that opens with its branch. */
const folder = ({ expanded }: { expanded: boolean }) => (expanded ? <FolderOpenIcon /> : <FolderIcon />);

const project: TreeNode[] = [
  {
    id: "src",
    label: "src",
    icon: folder,
    children: [
      {
        id: "src/components",
        label: "components",
        icon: folder,
        children: [
          { id: "src/components/cart.tsx", label: "cart.tsx", icon: <FileCodeIcon /> },
          { id: "src/components/checkout.tsx", label: "checkout.tsx", icon: <FileCodeIcon /> },
          { id: "src/components/product-card.tsx", label: "product-card.tsx", icon: <FileCodeIcon /> },
        ],
      },
      {
        id: "src/lib",
        label: "lib",
        icon: folder,
        children: [
          { id: "src/lib/prices.ts", label: "prices.ts", icon: <FileCodeIcon /> },
          { id: "src/lib/stock.ts", label: "stock.ts", icon: <FileCodeIcon /> },
        ],
      },
      { id: "src/main.tsx", label: "main.tsx", icon: <FileCodeIcon /> },
    ],
  },
  {
    id: "public",
    label: "public",
    icon: folder,
    children: [{ id: "public/logo.svg", label: "logo.svg", icon: <ImageIcon /> }],
  },
  { id: "package.json", label: "package.json", icon: <FileJsonIcon /> },
  { id: "README.md", label: "README.md", icon: <FileTextIcon /> },
];

export function Basic() {
  return (
    <Tree
      aria-label="Shop storefront files"
      items={project}
      defaultExpanded={["src", "src/components"]}
      defaultSelected={["src/components/checkout.tsx"]}
      className="max-w-72"
    />
  );
}

/* A file explorer: dense rows, and the working copy's changes as mono letters at the end. */
```

Things inside things: 38px rows (30px `sm`) at 7px corners like `Menu` items, a raised selection like a current `SidebarItem`, turning chevrons and hairline guides. Leaves keep the chevron's room, so labels at a level align.

## Usage

```tsx
import { Tree, type TreeNode } from "@zonsh/ui";
import { FileCodeIcon, FolderIcon } from "lucide-react";

const items: TreeNode[] = [
  {
    id: "src",
    label: "src",
    icon: <FolderIcon />,
    children: [{ id: "src/main.tsx", label: "main.tsx", icon: <FileCodeIcon /> }],
  },
];

<Tree aria-label="Project files" items={items} defaultExpanded={["src"]} />;
```

- `items` — the nodes (`TreeNode[]`).
- `defaultExpanded` / `expanded` — open branch ids.
- `selectionMode` — single, multiple or none.

### Why data, not parts

The keyboard needs the whole visible order at once (Down past a branch's end, Left to the parent, Home, End, type-ahead, Shift ranges), so `Tree` takes `items`, not nested children: it computes the order, ARIA levels and set sizes, and keeps one tab stop. `label`, `icon` (or a function of row state) and `meta` still take React nodes.

## When to use

- Files and folders, outlines, settings nested more than a level, a nested docs contents (rows can be links).
- `size="sm"` in dense panels; `selectionMode="multiple"` to act on several nodes.
- Two shallow levels: a `Sidebar` or `Accordion`. Choosing values: `Select` or `Checkbox`.

## Examples

### Dense

`size="sm"`: 30px rows and 13px labels, for a file explorer. `meta` adds a mono detail at the row's end — here a change letter in a status colour, with a title saying what it means and a visually hidden word read after the name ("rainfall.ipynb, modified").

```tsx
import { Tree, type TreeNode } from "@zonsh/ui";
import { FileIcon, FileTextIcon, FolderIcon, FolderOpenIcon, ImageIcon, NotebookTextIcon } from "lucide-react";

// folder: as in the first example on this page that uses them.

/* The letter is what you see; the word is what a screen reader reads with the file's name. */
const modified = (
  <span className="text-warning" title="Modified">
    <span aria-hidden>M</span>
    <span className="sr-only">, modified</span>
  </span>
);

const added = (
  <span className="text-success" title="Added">
    <span aria-hidden>A</span>
    <span className="sr-only">, added</span>
  </span>
);

const notebook: TreeNode[] = [
  {
    id: "analysis",
    label: "analysis",
    icon: folder,
    children: [
      { id: "analysis/rainfall.ipynb", label: "rainfall.ipynb", icon: <NotebookTextIcon />, meta: modified },
      { id: "analysis/rivers.ipynb", label: "rivers.ipynb", icon: <NotebookTextIcon /> },
      {
        id: "analysis/figures",
        label: "figures",
        icon: folder,
        children: [
          { id: "analysis/figures/monthly.png", label: "monthly.png", icon: <ImageIcon />, meta: added },
          { id: "analysis/figures/stations.png", label: "stations.png", icon: <ImageIcon /> },
        ],
      },
    ],
  },
  {
    id: "data",
    label: "data",
    icon: folder,
    children: [
      { id: "data/stations.csv", label: "stations.csv", icon: <FileIcon /> },
      { id: "data/readings-2026.csv", label: "readings-2026.csv", icon: <FileIcon />, meta: added },
    ],
  },
  { id: "environment.yml", label: "environment.yml", icon: <FileTextIcon /> },
];

export function Dense() {
  return (
    <Tree
      aria-label="Notebook project files"
      size="sm"
      items={notebook}
      defaultExpanded={["analysis", "analysis/figures", "data"]}
      defaultSelected={["analysis/rainfall.ipynb"]}
      className="max-w-64"
    />
  );
}

/* Several at once: Shift extends, ⌘/Ctrl or Space toggles one. */
```

### Multiple selection

With `selectionMode="multiple"`, a click selects one; ⌘-click (Ctrl-click elsewhere; on a Mac Ctrl-click is a right-click) or Space toggles; Shift with a click, Space, arrows or Home/End extends a range from the anchor, keeping selections outside it. On link rows these select rather than open a tab. A `disabled` node is reachable but inert.

```tsx
import { Tree, type TreeNode } from "@zonsh/ui";
import * as React from "react";

const lessons: TreeNode[] = [
  {
    id: "m1",
    label: "1 · Getting comfortable with clay",
    children: [
      { id: "m1-1", label: "Wedging and centring" },
      { id: "m1-2", label: "Pulling your first walls" },
      { id: "m1-3", label: "Trimming a foot ring" },
    ],
  },
  {
    id: "m2",
    label: "2 · Forms",
    children: [
      { id: "m2-1", label: "Cylinders and mugs" },
      { id: "m2-2", label: "Bowls" },
      { id: "m2-3", label: "Attaching handles" },
    ],
  },
  {
    id: "m3",
    label: "3 · Glazing",
    children: [
      { id: "m3-1", label: "Dipping and pouring" },
      { id: "m3-2", label: "Kiln loading", disabled: true },
    ],
  },
];

/** Lessons only: a module selected with its lessons is not one more lesson to download. */
const isLesson = (id: string) => id.includes("-");

export function Multiple() {
  const [selected, setSelected] = React.useState<string[]>(["m1-2", "m2-1"]);
  const count = selected.filter(isLesson).length;
  return (
    <div className="flex w-full max-w-80 flex-col gap-3">
      <Tree
        aria-label="Course lessons to download"
        selectionMode="multiple"
        items={lessons}
        defaultExpanded={["m1", "m2", "m3"]}
        selected={selected}
        onSelectedChange={setSelected}
      />
      <p className="m-0 font-mono text-xs text-muted-foreground" aria-live="polite">
        {count === 1 ? "1 lesson" : `${count} lessons`} selected for offline viewing
      </p>
    </div>
  );
}

/* Docs navigation: rows are links, the selection is the page you are on. */
```

### Navigation

Nodes with `href` are links. Keep the selection on the current page; route in `onAction` (`event.preventDefault()` stops navigation).

```tsx
import { Tree, type TreeNode } from "@zonsh/ui";
import { BookOpenIcon, FileCodeIcon, PlayCircleIcon } from "lucide-react";
import * as React from "react";

const guide: TreeNode[] = [
  { id: "start", label: "Getting started", icon: <PlayCircleIcon />, href: "#start" },
  {
    id: "guides",
    label: "Guides",
    icon: <BookOpenIcon />,
    children: [
      { id: "orders", label: "Taking orders", href: "#orders" },
      {
        id: "shipping",
        label: "Shipping",
        children: [
          { id: "zones", label: "Delivery zones", href: "#zones" },
          { id: "labels", label: "Printing labels", href: "#labels" },
        ],
      },
      { id: "returns", label: "Returns and refunds", href: "#returns" },
    ],
  },
  { id: "api", label: "API reference", icon: <FileCodeIcon />, href: "#api" },
];

/** The ids that are pages; a section without a page of its own only opens and closes. */
function pages(nodes: TreeNode[]): string[] {
  return nodes.flatMap((n) => [...(n.href ? [n.id] : []), ...pages(n.children ?? [])]);
}

const guidePages = new Set(pages(guide));

export function Navigation() {
  const [page, setPage] = React.useState("labels");
  return (
    <nav aria-label="Help centre" className="w-full max-w-64">
      <Tree
        aria-label="Help centre pages"
        items={guide}
        defaultExpanded={["guides", "shipping"]}
        selected={[page]}
        onSelectedChange={(ids) => ids[0] && guidePages.has(ids[0]) && setPage(ids[0])}
        onAction={(_node, event) => {
          // A router would navigate here; the demo stays on the page.
          event.preventDefault();
        }}
      />
    </nav>
  );
}

/* Controlled expansion: buttons that open and close every branch. */
```

### Controlled

`expanded`, `selected` and their handlers, for "Expand all" or revealing a file. `guides={false}` drops the hairlines.

```tsx
import { Button, Tree, type TreeNode } from "@zonsh/ui";
import { FileCodeIcon, FileJsonIcon, FileTextIcon, FolderIcon, FolderOpenIcon, ImageIcon } from "lucide-react";
import * as React from "react";

// folder, project: as in the first example on this page that uses them.

function branches(nodes: TreeNode[]): string[] {
  return nodes.flatMap((n) => (n.children ? [n.id, ...branches(n.children)] : []));
}

export function Controlled() {
  const [expanded, setExpanded] = React.useState<string[]>(["src"]);
  const all = branches(project);
  return (
    <div className="flex w-full max-w-72 flex-col gap-3">
      <div className="flex gap-2">
        <Button variant="secondary" size="sm" onClick={() => setExpanded(all)}>
          Expand all
        </Button>
        <Button variant="ghost" size="sm" onClick={() => setExpanded([])}>
          Collapse all
        </Button>
      </div>
      <Tree
        aria-label="Shop storefront files"
        items={project}
        expanded={expanded}
        onExpandedChange={setExpanded}
        guides={false}
      />
    </div>
  );
}

/* A large tree: eleven years of a camera's photos by month, every folder open. */
```

### Large trees

Past 500 nodes only the rows in view and a few either side render — here eleven years of photos, every folder open — and `virtualized` forces it either way. Rows look the same, and the keyboard still reaches every one: the row it moves to is rendered and scrolled into view before taking focus, and the focused row stays rendered when scrolled away.

```tsx
import { ScrollArea, Tree, type TreeNode } from "@zonsh/ui";
import { FolderIcon, FolderOpenIcon, ImageIcon } from "lucide-react";

// folder: as in the first example on this page that uses them.

const months = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

const PER_MONTH = 36;

/** Year by year, month by month, as on the card: the camera's counter runs on down the list. */
const library: TreeNode[] = Array.from({ length: 11 }, (_, y) => ({
  id: `${2016 + y}`,
  label: `${2016 + y}`,
  icon: folder,
  children: months.map((month, m) => ({
    id: `${2016 + y}/${month}`,
    label: month,
    icon: folder,
    children: Array.from({ length: PER_MONTH }, (_, i) => {
      const name = `IMG_${String((y * 12 + m) * PER_MONTH + i + 1).padStart(4, "0")}.jpg`;
      return { id: `${2016 + y}/${month}/${name}`, label: name, icon: <ImageIcon /> };
    }),
  })),
}));

const libraryFolders = library.flatMap((year) => [year.id, ...year.children!.map((month) => month.id)]);

const libraryRows = libraryFolders.length + library.length * months.length * PER_MONTH;

export function Large() {
  return (
    <div className="flex w-full max-w-72 flex-col gap-3">
      {/* Room for the focus ring, and rows that stop beside the scrollbar. */}
      <ScrollArea className="h-80" contentClassName="p-0.5 pe-3">
        <Tree
          aria-label="Photo library"
          items={library}
          defaultExpanded={libraryFolders}
          defaultSelected={["2016/January/IMG_0003.jpg"]}
        />
      </ScrollArea>
      <p className="m-0 font-mono text-xs text-muted-foreground">
        {libraryRows.toLocaleString("en")} rows, every folder open
      </p>
    </div>
  );
}
```

It scrolls with whatever box scrolls, or the page — no ref or height needed; the server renders the first screenful. Trade-offs:

- Branches open and close at once, without easing.
- Find in page, printing and browse mode see only rendered rows.
- Row heights are measured as rows come into view, so custom labels that wrap make the scroll length settle; plain labels truncate.

## Props

| Prop                                                | Type                                | Default        |
| --------------------------------------------------- | ----------------------------------- | -------------- |
| `items`                                             | `TreeNode[]`                        | —              |
| `size`                                              | `"default" \| "sm"`                 | `"default"`    |
| `selectionMode`                                     | `"single" \| "multiple" \| "none"`  | `"single"`     |
| `selected` / `defaultSelected` / `onSelectedChange` | `string[]`                          | `[]`           |
| `expanded` / `defaultExpanded` / `onExpandedChange` | `string[]` (branch ids)             | `[]`           |
| `onAction`                                          | `(node, event) => void`             | —              |
| `guides`                                            | `boolean`                           | `true`         |
| `virtualized`                                       | `boolean` — render the rows in view | past 500 nodes |
| `aria-label` / `aria-labelledby`                    | `string` — required, names the tree | —              |

Other `<ul>` attributes and `ref` go to the `tree` element.

`TreeNode`:

| Field       | Type                                                        | Notes                                                      |
| ----------- | ----------------------------------------------------------- | ---------------------------------------------------------- |
| `id`        | `string`                                                    | Unique across the whole tree; development warns otherwise. |
| `label`     | `ReactNode`                                                 | Truncates to one line.                                     |
| `icon`      | `ReactNode \| ({ expanded, selected, level }) => ReactNode` | A 16px lucide icon; the function form opens a folder.      |
| `meta`      | `ReactNode`                                                 | Mono, muted, at the row's end.                             |
| `children`  | `TreeNode[]`                                                | Makes the node a branch, even when empty.                  |
| `disabled`  | `boolean`                                                   | Focusable; cannot be selected, opened or followed.         |
| `href`      | `string`                                                    | The row renders as a link.                                 |
| `textValue` | `string`                                                    | What type-ahead matches when `label` is not plain text.    |

Selection is always an id list, even in `single` mode. Clicking a branch selects and toggles it; its chevron only toggles. Children mount on first open and stay. Clicks fold with easing; keys fold at once.

Slots: `tree`, `tree-item` (the `treeitem`), `tree-row`, `tree-chevron` (`tree-chevron-space` on a leaf), `tree-icon`, `tree-label`, `tree-meta`, `tree-group` and the `tree-group-frame` around it that opens and closes. A virtual tree has `tree-guide` and `tree-spacer` (the height of unrendered rows) instead of groups, and `data-virtualized` on the tree. A selected row has `data-selected`, a disabled one `data-disabled`.

## Brand rules

- **Do** keep labels short and let them truncate.
- **Do** use one icon per kind of node; an opening folder is the only moving icon.
- **Do** colour a `meta` mark only for a status, paired with text (a letter, a count), a title and a screen-reader word.
- **Don't** put buttons or inputs in rows: a treeitem is one focusable thing. Use a `ContextMenu` or a toolbar above.
- **Don't** nest past four or five levels.
- **Don't** box the tree in a card in a sidebar.

## Accessibility

- The WAI-ARIA tree pattern: `role="tree"`, `treeitem` and `group`, with `aria-level`, `aria-posinset`, `aria-setsize`, `aria-expanded` on branches, `aria-selected` (unless `selectionMode="none"`) and `aria-multiselectable` in `multiple` mode. A virtual tree reads the same.
- One tab stop, with a roving tabindex.
- In a navigation tree the selected link has `aria-current="page"`.
- Name the tree with `aria-label` or `aria-labelledby`. Icons and chevrons are `aria-hidden`; the focus ring is on the focused row only.
- When the focused node leaves `items` (deleted or replaced), focus moves to the row taking its place — the next, else the previous — not to the page.

### Keyboard

| Key                      | What it does                                                               |
| ------------------------ | -------------------------------------------------------------------------- |
| Tab                      | Moves into the tree on the selected row, or the first, and out again       |
| ↓ / ↑                    | Moves to the next or previous visible row                                  |
| →                        | Opens a closed branch, or moves to its first child (swapped right to left) |
| ←                        | Closes an open branch, or moves to its parent (swapped right to left)      |
| Home / End               | Moves to the first or last visible row                                     |
| \*                       | Opens every branch beside the focused row                                  |
| Letters                  | Moves to the next row whose label starts with what was typed               |
| Enter                    | Selects the row and activates it: follows its link, or calls `onAction`    |
| Space                    | Selects the row, or toggles it in `multiple` mode                          |
| Shift+Space              | Selects the range from the anchor to the row (`multiple`)                  |
| Shift+↓ / ↑ / Home / End | Moves and grows or shrinks the range from the anchor (`multiple`)          |
| ⌘A / Ctrl+A              | Selects every row (`multiple`)                                             |

Letters typed within half a second make one prefix; a single letter pressed again cycles through the rows that start with it. ⌘A is for a Mac, Ctrl+A for everything else.

---

- Import: `import { Tree } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tree.tsx`
