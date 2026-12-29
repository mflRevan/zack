# Collapsible

```tsx
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from "@zonsh/ui";

export function Basic() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-4">
      <h3 className="m-0 display text-[28px] leading-[1.1] text-foreground">Version history</h3>
      <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
        Every change to a note is kept, so you can see what changed and go back to any earlier draft.
      </p>
      <Collapsible>
        <CollapsibleTrigger>Technical notes</CollapsibleTrigger>
        <CollapsiblePanel>
          <p className="m-0 pt-3 text-[15px] leading-relaxed text-foreground-soft">
            Versions are stored as small differences from the one before, so a long history takes little
            space. Versions older than a year are kept as one per week.
          </p>
        </CollapsiblePanel>
      </Collapsible>
    </div>
  );
}
```

One disclosure: a quiet Licht Mono trigger whose chevron turns as the panel opens. No box — it sits in the flow of the page.

## Usage

```tsx
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from "@zonsh/ui";

<Collapsible>
  <CollapsibleTrigger>Technical notes</CollapsibleTrigger>
  <CollapsiblePanel>…</CollapsiblePanel>
</Collapsible>;
```

The props you'll reach for: `defaultOpen`, `open` / `onOpenChange`, and `hiddenUntilFound` on the panel.

## When to use

- Optional detail: "Show technical notes", "View all formats".
- A list of questions is an `Accordion`.
- Not for content people need to finish the task.

## Examples

### With button

`render` a `Button`; `showIcon={false}` when it has its own icon.

```tsx
import { Button, Collapsible, CollapsiblePanel, CollapsibleTrigger } from "@zonsh/ui";
import { ChevronsUpDownIcon } from "lucide-react";

export function WithButton() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-4">
      <h3 className="m-0 display text-[28px] leading-[1.1] text-foreground">Supported formats</h3>
      <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
        Upload photos and videos straight from your camera or phone, in the formats they already use.
      </p>
      <Collapsible>
        <CollapsibleTrigger showIcon={false} render={<Button variant="secondary" size="sm" />}>
          View all formats
          <ChevronsUpDownIcon />
        </CollapsibleTrigger>
        <CollapsiblePanel>
          <ul className="m-0 flex flex-col gap-2 pt-3 pl-5 text-[15px] text-foreground-soft">
            <li>JPEG and HEIC</li>
            <li>PNG and WebP</li>
            <li>RAW: DNG, CR3, NEF and ARW</li>
            <li>MP4 and MOV video</li>
          </ul>
        </CollapsiblePanel>
      </Collapsible>
    </div>
  );
}
```

### Disabled

Dimmed, shut and out of the tab order; say nearby why.

```tsx
import { Collapsible, CollapsiblePanel, CollapsibleTrigger } from "@zonsh/ui";

export function Disabled() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-4">
      <h3 className="m-0 display text-28 leading-[1.1] text-foreground">Shared with you</h3>
      <p className="m-0 text-15 leading-relaxed text-foreground-soft">
        Ines shared this notebook with you to read. Its edit history is visible to editors only.
      </p>
      <Collapsible disabled>
        <CollapsibleTrigger>Edit history</CollapsibleTrigger>
        <CollapsiblePanel>
          <p className="m-0 pt-3 text-15 leading-relaxed text-foreground-soft">No edits yet.</p>
        </CollapsiblePanel>
      </Collapsible>
    </div>
  );
}
```

## Props

| Prop                                                | Type           | Default |
| --------------------------------------------------- | -------------- | ------- |
| `Collapsible.defaultOpen`                           | `boolean`      | `false` |
| `Collapsible.open` / `onOpenChange`                 | controlled     | —       |
| `Collapsible.disabled`                              | `boolean`      | `false` |
| `CollapsibleTrigger.showIcon`                       | `boolean`      | `true`  |
| `CollapsibleTrigger.render`                         | `ReactElement` | —       |
| `CollapsiblePanel.keepMounted` / `hiddenUntilFound` | `boolean`      | `false` |

Data attributes: `data-panel-open` on the trigger, `data-open` / `data-closed` on the root and panel.

## Brand rules

- **Do** label the trigger with what it reveals, not "More".
- **Do** put the space between trigger and content inside the panel (`pt-3` on its content), not as a `gap` on the root, so the panel grows from zero and nothing else moves.
- **Don't** box the panel; the content continues the page.
- **Don't** nest collapsibles more than one level deep.

## Accessibility

- The trigger is a `<button>` with `aria-expanded` and `aria-controls`.
- Set `hiddenUntilFound` so the browser's find-in-page can open the panel.
- The chevron is decorative (`aria-hidden`).

### Keyboard

| Key           | What it does                                                          |
| ------------- | --------------------------------------------------------------------- |
| Enter / Space | Opens or closes the panel from the trigger                            |
| Tab           | Moves from the trigger into the open panel; a closed panel is skipped |

---

- Import: `import { Collapsible, CollapsibleTrigger, CollapsiblePanel } from "@zonsh/ui"`
- Source: `packages/ui/src/components/collapsible.tsx`
- Primitive: `@base-ui/react/collapsible` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/collapsible.md`)
