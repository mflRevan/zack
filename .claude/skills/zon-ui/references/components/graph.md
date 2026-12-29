# Graph

```tsx
import { Graph, type GraphEdge, type GraphNode } from "@zonsh/ui/graph";
import { FileTextIcon, MailIcon, ShieldCheckIcon, SpellCheckIcon } from "lucide-react";

/** An article's way from draft to published, as a BPMN-style flow. */
const flowNodes: GraphNode[] = [
  { id: "start", kind: "start", label: "Draft submitted" },
  { id: "check", label: "Run the style check", meta: "automatic", icon: <SpellCheckIcon /> },
  { id: "edit", label: "Edit the draft", meta: "editor", icon: <FileTextIcon /> },
  { id: "ok", kind: "gateway", label: "Ready?" },
  { id: "approve", label: "Approve", meta: "editor-in-chief", icon: <ShieldCheckIcon /> },
  { id: "ask", label: "Ask the author", meta: "editor", icon: <MailIcon /> },
  { id: "wait", kind: "event", label: "Revision received" },
  { id: "schedule", label: "Schedule the post", meta: "editor" },
  { id: "end", kind: "end", label: "Published" },
  { id: "note", kind: "note", label: "Pieces that name a person get a second read." },
];

const flowEdges: GraphEdge[] = [
  { source: "start", target: "check" },
  { source: "check", target: "edit" },
  { source: "edit", target: "ok" },
  { source: "ok", target: "approve", label: "yes" },
  { source: "ok", target: "ask", label: "no" },
  { source: "ask", target: "wait", kind: "message" },
  { source: "wait", target: "edit" },
  { source: "approve", target: "schedule", animated: true },
  { source: "schedule", target: "end" },
  { source: "note", target: "approve", kind: "association" },
];

export function Flow() {
  return <Graph aria-label="Article review flow" nodes={flowNodes} edges={flowEdges} layout="flow" />;
}
```

Things and how they connect, on a canvas you pan by dragging and zoom by wheel or pinch. Pass plain `nodes` and `edges` and the layout places them: a **flow** in ranks with right-angle, round-cornered edges; a **tree** in tiers from its root; a **network** settled under forces. Give every node a `position` to keep your own.

## Usage

Graph has its own entry, `@zonsh/ui/graph`, and needs three optional peers:

```bash
pnpm add @xyflow/react @dagrejs/dagre d3-force
```

```tsx
import { Graph } from "@zonsh/ui/graph";

<Graph
  aria-label="Article review"
  nodes={[
    { id: "start", kind: "start", label: "Draft submitted" },
    { id: "check", label: "Edit the draft" },
    { id: "end", kind: "end", label: "Published" },
  ]}
  edges={[
    { source: "start", target: "check" },
    { source: "check", target: "end" },
  ]}
/>;
```

The props you'll reach for: `nodes` / `edges`, `layout` (`"flow"`, `"tree"`, `"network"`) and `aria-label`, which every graph needs. It fills its width and is 640px tall (at most 80% of the viewport); set a height with a class.

## When to use

- A **process** — BPMN-style tasks, events and gateways, in lanes for several roles.
- A **structure** — an org chart, dependency tree or sitemap: `layout="tree"`.
- **Relations** between people, systems or topics: `layout="network"`.
- A small diagram people **edit**: `editable`.
- Not for numbers over time or categories — use `Chart`. Not for a hierarchy people scan — a `Table` with groups (`fit` when its width varies) or a tree list reads faster.

## Examples

### Network

`entity` pills and `person` avatars; links are plain unless `directed`. `minimap` adds a draggable map in the corner.

```tsx
import { Graph, type GraphEdge, type GraphNode } from "@zonsh/ui/graph";

/** zon.sh and what it is made of. */
const zonNodes: GraphNode[] = [
  { id: "malik", kind: "person", label: "malik", meta: "builds and keeps" },
  { id: "zon", label: "zon.sh" },
  { id: "licht", label: "Licht", meta: "typeface" },
  { id: "gallery", label: "Gallery" },
  { id: "ui", label: "zon/ui" },
  { id: "docs", label: "zon.sh/ui" },
  { id: "openpanel", label: "openpanel" },
  { id: "eigenpair", label: "eigenpair" },
  { id: "sans", label: "Licht Sans" },
  { id: "base", label: "Base UI" },
];

const zonEdges: GraphEdge[] = [
  { source: "malik", target: "zon", label: "keeps" },
  { source: "malik", target: "licht", label: "draws" },
  { source: "malik", target: "openpanel" },
  { source: "malik", target: "eigenpair" },
  { source: "zon", target: "licht" },
  { source: "zon", target: "gallery" },
  { source: "zon", target: "docs" },
  { source: "docs", target: "ui" },
  { source: "ui", target: "licht", label: "headlines" },
  { source: "ui", target: "sans", label: "reading" },
  { source: "ui", target: "base", label: "built on" },
  { source: "gallery", target: "licht" },
];

export function Network() {
  return (
    <Graph
      aria-label="zon.sh and what it is made of"
      nodes={zonNodes}
      edges={zonEdges}
      layout="network"
      minimap
    />
  );
}
```

### Tree

An org chart of `person` nodes, root down.

```tsx
import { Graph, type GraphEdge, type GraphNode } from "@zonsh/ui/graph";

/** A small team. */
const team: GraphNode[] = [
  { id: "lea", kind: "person", label: "Lea Hoffmann", meta: "Lead" },
  { id: "jonas", kind: "person", label: "Jonas Weber", meta: "Engineering" },
  { id: "mira", kind: "person", label: "Mira Koch", meta: "Design" },
  { id: "tom", kind: "person", label: "Tom Becker", meta: "Accounts" },
  { id: "ana", kind: "person", label: "Ana Schulz", meta: "Engineer" },
  { id: "ben", kind: "person", label: "Ben Wolf", meta: "Engineer" },
  { id: "eva", kind: "person", label: "Eva Klein", meta: "Designer" },
];

const reports: GraphEdge[] = [
  { source: "lea", target: "jonas" },
  { source: "lea", target: "mira" },
  { source: "lea", target: "tom" },
  { source: "jonas", target: "ana" },
  { source: "jonas", target: "ben" },
  { source: "mira", target: "eva" },
];

export function Tree() {
  return <Graph aria-label="Team" nodes={team} edges={reports} layout="tree" />;
}
```

### Lanes

`group` nodes hold the nodes that name them as `parent`: BPMN lanes, or clusters. Messages between lanes are dashed.

```tsx
import { Graph, type GraphEdge, type GraphNode } from "@zonsh/ui/graph";

/** The same review, in lanes: who does what. */
const laneNodes: GraphNode[] = [
  { id: "desk", kind: "group", label: "Editors" },
  { id: "chief", kind: "group", label: "Editor-in-chief" },
  { id: "s", kind: "start", label: "Draft submitted", parent: "desk" },
  { id: "check", label: "Edit the draft", parent: "desk" },
  { id: "decide", kind: "gateway", gateway: "exclusive", label: "Approve?", parent: "chief" },
  { id: "sign", label: "Sign off", parent: "chief" },
  { id: "book", label: "Schedule the post", parent: "desk" },
  { id: "e", kind: "end", label: "Published", parent: "desk" },
];

const laneEdges: GraphEdge[] = [
  { source: "s", target: "check" },
  { source: "check", target: "decide", kind: "message", label: "for sign-off" },
  { source: "decide", target: "sign", label: "yes" },
  { source: "sign", target: "book", kind: "message" },
  { source: "book", target: "e" },
];

export function Lanes() {
  return <Graph aria-label="Article review in lanes" nodes={laneNodes} edges={laneEdges} layout="flow" />;
}
```

### Editable

`editable` makes a small diagram editor: drag from a node's handle onto another to connect them; right-click or long-press to add a step, decision, event or note, tidy or fit (canvas), rename or delete (node), or label, reverse or remove (connection). `onChange` receives the whole graph, positions included, after every change — pass it back as props and nothing is laid out again.

```tsx
import { Mono } from "@zonsh/ui";
import { Graph, type GraphValue } from "@zonsh/ui/graph";
import * as React from "react";

export function Editable() {
  const [value, setValue] = React.useState<GraphValue>({
    nodes: [
      { id: "a", kind: "start", label: "Start" },
      { id: "b", label: "First step" },
      { id: "c", label: "Second step" },
      { id: "d", kind: "end", label: "End" },
    ],
    edges: [
      { source: "a", target: "b" },
      { source: "b", target: "c" },
      { source: "c", target: "d" },
    ],
  });
  return (
    <div className="flex w-full flex-col gap-3">
      <Graph
        aria-label="A flow to edit"
        className="h-auto min-h-120 flex-1"
        nodes={value.nodes}
        edges={value.edges}
        layout="flow"
        editable
        onChange={setValue}
      />
      <Mono className="text-xs text-muted-foreground">
        {value.nodes.length} nodes · {value.edges.length} {value.edges.length === 1 ? "edge" : "edges"} —
        right-click the canvas, a node or a connection; drag from a handle to connect
      </Mono>
    </div>
  );
}
```

### Empty

With no nodes the canvas keeps its grid and controls and shows `emptyMessage` ("Nothing here yet. Add a node to start." when editable). It lets the pointer through, so right-click still opens the menu.

```tsx
import { Graph, type GraphValue } from "@zonsh/ui/graph";
import * as React from "react";

/** A new process with no steps yet: the canvas says how to start, and the controls are there to. */
export function Empty() {
  const [value, setValue] = React.useState<GraphValue>({ nodes: [], edges: [] });
  return (
    <Graph
      aria-label="Returns process"
      className="h-96"
      nodes={value.nodes}
      edges={value.edges}
      layout="flow"
      editable
      onChange={setValue}
      emptyMessage="No steps yet. Add the first one with + below, or right-click the canvas."
    />
  );
}
```

## Interaction

Hover or select a node and its connections light up while the rest steps back. In a network, a dragged node's neighbours follow (up to 300 nodes; larger networks move only the dragged node and take a few seconds to lay out). Tidy glides every node back into the layout, the camera framing the result on the same clock.

On a touch-only device it behaves like a map in a page: one finger scrolls past, two fingers pan and pinch, and a one-finger drag shows "Use two fingers to move the graph" (`labels.touchHint`). A tap lights up a node's connections. Only an `editable` graph lets one finger drag a node or draw a connection.

## Nodes and edges

| Kind      | Drawn as                                                                   | For                        |
| --------- | -------------------------------------------------------------------------- | -------------------------- |
| `task`    | a raised box, 12px corners, label, optional `icon` and mono `meta`          | a step (flow default)      |
| `start`   | a thin ring, the label under it                                            | where a flow begins        |
| `end`     | a thick ring                                                               | where it ends              |
| `event`   | a double ring                                                              | something that happens     |
| `gateway` | a diamond with ×, + or ○ (`gateway: "exclusive" \| "parallel" \| "inclusive"`) | a branch or a join      |
| `note`    | a text bracket                                                             | an annotation              |
| `person`  | an `Avatar` (`image`, or initials) with the name and `meta`                | people                     |
| `entity`  | a raised pill                                                              | a show, a topic, a system (network default) |
| `group`   | a dashed region with an eyebrow title                                      | a lane, a cluster          |

Edges are `flow` (solid, arrow), `message` (dashed, arrow), `association` (dotted) or `relation` (plain link, the network default). Each takes a `label` (mono, on a small plate), `directed` to add or drop the arrow, and `animated` for travelling dashes.

## Props

| Prop            | Type                                                   | Default                         |
| --------------- | ------------------------------------------------------ | ------------------------------- |
| `nodes`         | `GraphNode[]`                                          | —                               |
| `edges`         | `GraphEdge[]`                                          | —                               |
| `layout`        | `"flow" \| "tree" \| "network" \| "none"`              | `"flow"`                        |
| `direction`     | `"right" \| "down"`                                    | `"right"` (`"down"` under 480px wide), trees `"down"` |
| `editable`      | `boolean`                                              | `false`                         |
| `onChange`      | `(value: { nodes, edges }) => void`                    | —                               |
| `onSelect`      | `(selection: { nodes: string[]; edges: string[] }) => void` | —                          |
| `newNodeKind`   | `GraphNodeKind` — added by the Add control             | `task`, networks `entity`       |
| `minimap`       | `boolean` — a small map, bottom right; left out under 480px wide | `false`               |
| `controls`      | `boolean` — zoom, fit, add and tidy                    | `true`                          |
| `background`    | `"dots" \| "lines" \| "none"`                          | `"dots"`                        |
| `variant`       | `"region" \| "card"`                                   | `"region"`                      |
| `emptyMessage`  | `ReactNode` — shown while there are no nodes           | `labels.empty` / `emptyEditable` |

`GraphNode`: `id`, `label`, `kind`, `meta`, `icon`, `image`, `gateway`, `parent`, `position`, `size`. `GraphEdge`: `id`, `source`, `target`, `label`, `kind`, `directed`, `animated`. Other `<div>` props go to the frame. Data attributes: `data-slot="graph"` with `data-layout`, `data-editable`, `data-touch` (touch-only device) and `data-empty`; nodes `data-slot="graph-node"` with `data-kind`, and `data-lit` / `data-dim` while a node is in focus.

`labels` (`Partial<GraphMessages>`) renames the editor menu, the controls, new nodes' names, the connections read to screen readers and React Flow's own descriptions; a `LocaleProvider` sets them for every graph (`messages.graph`).

## Brand rules

- **Do** tell kinds apart by shape and line; nodes, edges and lanes stay in the page's ink. Colour, if any, is a status mark in a node's icon — never a kind or a lane.
- **Do** keep labels as short as the step: "Approve", "Ask the author" — `meta` carries who or how.
- **Do** give every graph an `aria-label` that says what it shows.
- **Don't** draw a hairball. Past a few dozen nodes, show part of the graph, group it, or let people filter it.
- **Don't** invent relations in sample data; label illustrative graphs as samples.

## Accessibility

- The canvas is named by `aria-label` and described by a visually hidden list of every connection as text ("Run the style check to Edit the draft"), so the graph reads without the picture.
- Every node and edge is focusable and named; the selected node shows the 2px focus edge.
- Control buttons are labelled and have tooltips. Under reduced motion, animated edges stand still and a network does not move while you drag.

### Keyboard

| Key                | What it does                                                                           |
| ------------------ | -------------------------------------------------------------------------------------- |
| Tab / Shift+Tab    | Moves through the nodes, the edges and the control buttons                             |
| Enter / Space      | Selects the focused node or edge                                                       |
| Escape             | Clears the focused node's or edge's selection                                          |
| ↑ / ↓ / ← / →      | Pans the view by 40px, from a focused node or edge; with Shift, by 160px               |
| ↑ / ↓ / ← / →      | Moves the selected nodes by 5px, with Shift by 20px, from a selected node (`editable`) |
| + / −              | Zooms the view in or out, from a focused node or edge                                  |
| ← / →              | Moves between the control buttons                                                      |
| Enter              | Opens the focused node's or connection's label for editing (`editable`)                |
| Enter / Escape     | Keeps or cancels the label being edited                                                |
| Shift+F10          | Opens the focused node's or connection's menu (`editable`): Rename, Connect to, Delete |
| Delete / Backspace | Removes the selected nodes and edges (`editable`)                                      |

The arrows move a node only in an `editable` graph, once the focused node is selected (Space); Escape lets go and they pan again. They and + / − are left alone in a label being edited and in the controls. To connect two nodes from the keyboard, open a node's menu (context-menu key or Shift+F10) and pick the other under Connect to.

---

- Import: `import { Graph } from "@zonsh/ui/graph"`
- Source: `packages/ui/src/components/graph.tsx`
