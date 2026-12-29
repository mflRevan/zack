# Tabs

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

export function Segmented() {
  return (
    <Tabs defaultValue="details" className="max-w-xl">
      <TabsList>
        <TabsTab value="details">Details</TabsTab>
        <TabsTab value="sizing">Sizing</TabsTab>
        <TabsTab value="care">Care</TabsTab>
      </TabsList>
      <TabsPanel value="details" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">Waxed cotton jacket</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          A light, water-resistant jacket with two deep pockets and a collar that turns up against the wind.
        </p>
      </TabsPanel>
      <TabsPanel value="sizing" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">A relaxed fit</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          Cut with room for a jumper underneath. If you are between sizes, take the smaller one; the model is
          182cm and wears a medium.
        </p>
      </TabsPanel>
      <TabsPanel value="care" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">Wipe, don't wash</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          Sponge off dirt with cold water and let it dry at room temperature. Re-wax once a year.
        </p>
      </TabsPanel>
    </Tabs>
  );
}
```

Related panels, one visible at a time. **Segmented** (default): a recessed 38px track whose raised segment slides to the active tab (`--active-tab-left`, `--active-tab-width`), like `ToggleGroup`. **Underline**: mono labels on a hairline with a 1px indicator. A list too long for its row scrolls sideways without a scrollbar, keeping the active and focused tabs in view.

## Usage

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

<Tabs defaultValue="details">
  <TabsList>
    <TabsTab value="details">Details</TabsTab>
    <TabsTab value="sizing">Sizing</TabsTab>
  </TabsList>
  <TabsPanel value="details">…</TabsPanel>
  <TabsPanel value="sizing">…</TabsPanel>
</Tabs>;
```

- `Tabs.defaultValue` — the tab shown first (or `value` + `onValueChange`).
- `TabsTab.value` — matches its `TabsPanel`.
- `TabsList.variant` — `"segmented"` or `"underline"`.

## When to use

- Two to six views of one subject: "Details / Sizing / Care".
- `segmented` in product UI; `underline` on marketing and content pages.
- Not for site navigation (`NavigationMenu`, `Sidebar`) or form values (`ToggleGroup`, `Select`).

## Examples

### Underline

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

export function Underline() {
  return (
    <Tabs defaultValue="overview" className="max-w-xl">
      <TabsList variant="underline">
        <TabsTab value="overview">Overview</TabsTab>
        <TabsTab value="install">Install</TabsTab>
        <TabsTab value="usage">Usage</TabsTab>
      </TabsList>
      <TabsPanel value="overview" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">What the CLI does</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          It creates a project, runs it locally and deploys a preview of every branch you push.
        </p>
      </TabsPanel>
      <TabsPanel value="install" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">One command</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          Install it with your package manager, then sign in once from the terminal.
        </p>
      </TabsPanel>
      <TabsPanel value="usage" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-[24px] leading-[1.1] text-foreground">Day to day</h3>
        <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
          Run it in a project folder to start the dev server; add a flag to deploy instead.
        </p>
      </TabsPanel>
    </Tabs>
  );
}
```

### Vertical

The arrow keys follow the orientation.

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

export function Vertical() {
  return (
    <div className="@container w-full">
      <div className="grid gap-12 @lg:grid-cols-2">
        <Tabs defaultValue="account" orientation="vertical">
          <TabsList>
            <TabsTab value="account">Account</TabsTab>
            <TabsTab value="team">Team</TabsTab>
            <TabsTab value="billing">Billing</TabsTab>
          </TabsList>
          <TabsPanel value="account" className="text-[15px] text-foreground-soft">
            Profile and sign-in.
          </TabsPanel>
          <TabsPanel value="team" className="text-[15px] text-foreground-soft">
            Who can see this workspace.
          </TabsPanel>
          <TabsPanel value="billing" className="text-[15px] text-foreground-soft">
            Plan, receipts and payment method.
          </TabsPanel>
        </Tabs>
        <Tabs defaultValue="basics" orientation="vertical">
          <TabsList variant="underline">
            <TabsTab value="basics">01 Basics</TabsTab>
            <TabsTab value="layout">02 Layout</TabsTab>
            <TabsTab value="colour">03 Colour</TabsTab>
          </TabsList>
          <TabsPanel value="basics" className="text-[15px] text-foreground-soft">
            Line length, leading and a type scale.
          </TabsPanel>
          <TabsPanel value="layout" className="text-[15px] text-foreground-soft">
            Grids, margins and white space.
          </TabsPanel>
          <TabsPanel value="colour" className="text-[15px] text-foreground-soft">
            Contrast, palettes and when to hold back.
          </TabsPanel>
        </Tabs>
      </div>
    </div>
  );
}
```

### Disabled

A disabled tab stays in the arrow-key order, so it is read out; say why on the page.

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

export function Disabled() {
  return (
    <Tabs defaultValue="summary" className="max-w-xl">
      <TabsList>
        <TabsTab value="summary">Summary</TabsTab>
        <TabsTab value="files">Files</TabsTab>
        <TabsTab value="results" disabled>
          Results
        </TabsTab>
      </TabsList>
      <TabsPanel value="summary" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-24 leading-[1.1] text-foreground">Soil survey, plot 7</h3>
        <p className="m-0 text-15 leading-relaxed text-foreground-soft">
          Samples were taken on 12 September. Results open once the lab has checked them, in about two weeks.
        </p>
      </TabsPanel>
      <TabsPanel value="files" className="flex min-h-24 flex-col gap-2">
        <h3 className="m-0 display text-24 leading-[1.1] text-foreground">Field notes and photos</h3>
        <p className="m-0 text-15 leading-relaxed text-foreground-soft">
          Six photos and the sampling sheet, as uploaded from the field.
        </p>
      </TabsPanel>
      <TabsPanel value="results" />
    </Tabs>
  );
}
```

### More tabs than fit

A list wider than its room scrolls sideways, and its ends fade where there is more to scroll, as a `ScrollArea`'s do; the active tab is kept in view, clear of the fade.

```tsx
import { Tabs, TabsList, TabsPanel, TabsTab } from "@zonsh/ui";

export function Overflow() {
  const sections = ["Overview", "Lessons", "Assignments", "Discussion", "Grades", "Resources", "People"];
  return (
    <Tabs defaultValue="overview" className="max-w-72">
      <TabsList variant="underline">
        {sections.map((name) => (
          <TabsTab key={name} value={name.toLowerCase()}>
            {name}
          </TabsTab>
        ))}
      </TabsList>
      {sections.map((name) => (
        <TabsPanel key={name} value={name.toLowerCase()} className="text-[15px] text-foreground-soft">
          {name} of the course, Introduction to statistics.
        </TabsPanel>
      ))}
    </Tabs>
  );
}
```

## Props

| Prop                       | Type                         | Default        |
| -------------------------- | ---------------------------- | -------------- |
| `TabsList.variant`         | `"segmented" \| "underline"` | `"segmented"`  |
| `Tabs.defaultValue`        | `any`                        | `0`            |
| `Tabs.value`               | `any` — controlled           | —              |
| `Tabs.onValueChange`       | `(value, details) => void`   | —              |
| `Tabs.orientation`         | `"horizontal" \| "vertical"` | `"horizontal"` |
| `TabsList.activateOnFocus` | `boolean`                    | `false`        |
| `TabsTab.value`            | `any` — required             | —              |
| `TabsTab.disabled`         | `boolean`                    | `false`        |
| `TabsPanel.keepMounted`    | `boolean`                    | `false`        |

The root is full width, so tabs never move on switching. Other Base UI props are forwarded. Data attributes: `data-variant` (list), `data-active` (tab), `data-orientation`.

## Brand rules

- **Do** keep labels short and parallel nouns.
- **Do** give panels a shared minimum height (`min-h-24`) so content below does not jump.
- **Don't** mark the active tab with a flat fill or bold; the indicator is the state.
- **Don't** add an icon or badge to every tab.
- **Don't** hide content people must compare: put it side by side.

## Accessibility

- `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls`; a flush 2px `--control-focus` outline on the tab and a focused panel.

### Keyboard

| Key           | What it does                                                                                              |
| ------------- | --------------------------------------------------------------------------------------------------------- |
| ← / →         | Moves focus to the previous or next tab, looping at the ends (swapped right to left; ↑ / ↓ when vertical) |
| Home / End    | Moves focus to the first or last tab                                                                      |
| Enter / Space | Shows the focused tab's panel                                                                             |
| Tab           | Leaves the list for the panel: the list is one Tab stop, on the current tab                               |

With `activateOnFocus`, moving focus shows the panel at once.

---

- Import: `import { Tabs, TabsList, TabsTab, TabsPanel } from "@zonsh/ui"`
- Source: `packages/ui/src/components/tabs.tsx`
- Primitive: `@base-ui/react/tabs` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/tabs.md`)
