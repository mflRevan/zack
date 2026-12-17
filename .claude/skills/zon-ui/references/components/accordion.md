# Accordion

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "@zonsh/ui";

const faq = [
  {
    q: "Can I learn at my own pace?",
    a: "Yes. Every lesson is recorded and stays available, so you can pause for a week and pick up exactly where you left off.",
  },
  {
    q: "What if I miss a live session?",
    a: "The recording is posted the same evening, and you can ask questions about it in the course forum.",
  },
  {
    q: "Can I get a refund?",
    a: "Within 14 days of buying the course, as long as you have watched fewer than a third of the lessons. Write to us and we will refund you in full.",
  },
];

export function Faq() {
  return (
    <Accordion className="max-w-2xl">
      {faq.map((item) => (
        <AccordionItem key={item.q} value={item.q}>
          <AccordionTrigger>{item.q}</AccordionTrigger>
          <AccordionPanel>{item.a}</AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}
```

Questions or steps that open in place, separated by hairlines, with no boxes. Titles are 18px Licht Sans with an optional mono index; a plus turns into × when open.

## Usage

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "@zonsh/ui";

<Accordion>
  <AccordionItem value="start">
    <AccordionTrigger>Can I learn at my own pace?</AccordionTrigger>
    <AccordionPanel>Yes. Every lesson is recorded and stays available.</AccordionPanel>
  </AccordionItem>
</Accordion>;
```

The props you'll reach for: `multiple`, `defaultValue`, and `index` on the trigger.

## When to use

- FAQs, numbered steps, product details people scan by title.
- `size="display"` (Licht) when the titles are the headline.
- One hidden block is a `Collapsible`.
- Not for content everyone needs; skimmers miss what's closed.

## Examples

### Steps

`index` and `size="display"`; `inset` lines the panel up with the title.

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "@zonsh/ui";

const steps = [
  {
    title: "Choose",
    body: "Pick the photos you want from your albums; duplicates and blurry shots are flagged.",
  },
  {
    title: "Arrange",
    body: "Drag them onto pages, choose a layout for each spread and add captions where they help.",
  },
  {
    title: "Proof",
    body: "Page through a full preview at print size and fix anything that is cropped too tight.",
  },
  { title: "Print", body: "Choose paper and binding, and the book is printed and posted to you." },
];

export function Steps() {
  return (
    <Accordion size="display" defaultValue={["Choose"]} className="max-w-3xl">
      {steps.map((step, i) => (
        <AccordionItem key={step.title} value={step.title}>
          <AccordionTrigger index={String(i + 1).padStart(2, "0")}>{step.title}</AccordionTrigger>
          <AccordionPanel inset>{step.body}</AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}
```

### Multiple

`multiple` lets several panels open.

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "@zonsh/ui";

// faq: as in the first example on this page that uses them.

export function Multiple() {
  return (
    <Accordion multiple defaultValue={[faq[0]?.q]} className="max-w-2xl">
      {faq.map((item) => (
        <AccordionItem key={item.q} value={item.q}>
          <AccordionTrigger>{item.q}</AccordionTrigger>
          <AccordionPanel>{item.a}</AccordionPanel>
        </AccordionItem>
      ))}
    </Accordion>
  );
}
```

### Disabled

A disabled item stays in place at half opacity, shut and unfocusable; say in the title when it opens. `disabled` on the `Accordion` shuts every item.

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "@zonsh/ui";

export function Disabled() {
  return (
    <Accordion className="max-w-2xl">
      <AccordionItem value="syllabus">
        <AccordionTrigger>What does the course cover?</AccordionTrigger>
        <AccordionPanel>
          Twelve weeks of watercolour: washes, layering, colour mixing and painting outdoors, with a finished
          piece every fortnight.
        </AccordionPanel>
      </AccordionItem>
      <AccordionItem value="certificate" disabled>
        <AccordionTrigger>Your certificate (after the last lesson)</AccordionTrigger>
        <AccordionPanel>Download your certificate as a PDF.</AccordionPanel>
      </AccordionItem>
      <AccordionItem value="materials">
        <AccordionTrigger>Which materials do I need?</AccordionTrigger>
        <AccordionPanel>
          A starter set of twelve pans, two round brushes and a block of cold-pressed paper. The list in the
          first lesson names brands at three prices.
        </AccordionPanel>
      </AccordionItem>
    </Accordion>
  );
}
```

## Props

| Prop                                              | Type                                    | Default     |
| ------------------------------------------------- | --------------------------------------- | ----------- |
| `Accordion.size`                                  | `"default" \| "display"`                | `"default"` |
| `Accordion.multiple`                              | `boolean`                               | `false`     |
| `Accordion.defaultValue`                          | `any[]`                                 | —           |
| `Accordion.value` / `onValueChange`               | controlled open items                   | —           |
| `AccordionItem.value`                             | `any`                                   | auto        |
| `AccordionItem.disabled` / `Accordion.disabled`   | `boolean`                               | `false`     |
| `AccordionTrigger.index`                          | `ReactNode` — e.g. `"01"`               | —           |
| `AccordionTrigger.headerProps`                    | props for the `<h3>` wrapper            | —           |
| `AccordionPanel.inset`                            | `boolean` — align with an indexed title | `false`     |
| `AccordionPanel.keepMounted` / `hiddenUntilFound` | `boolean`                               | `false`     |

Other Base UI `Accordion` props are forwarded. Data attributes: `data-size` on the root, `data-open` on items and panels, `data-panel-open` on the trigger, `data-disabled` on a disabled item and its trigger.

## Brand rules

- **Do** let the hairline and whitespace carry the structure.
- **Do** write titles as the question or the step, specific and short.
- **Don't** put the accordion, or each item, in a `Card`.
- **Don't** swap the plus for a chevron or add a fill on hover.
- **Don't** use Licht for long titles; `display` is for short editorial headings.

## Accessibility

- Each trigger is a `<button>` inside an `<h3>`, with `aria-expanded` and `aria-controls`.
- The index is read as part of the button text, so keep it short.
- The height opens and closes in `--duration-glide` (240ms) on `--ease-glide`, and is instant under `prefers-reduced-motion`.

### Keyboard

| Key           | What it does                                     |
| ------------- | ------------------------------------------------ |
| Tab           | Moves to the next trigger, or into an open panel |
| Shift+Tab     | Moves back                                       |
| Enter / Space | Opens or closes the focused item                 |

Each trigger is its own Tab stop; arrow keys don't move between them (following the APG).

---

- Import: `import { Accordion, AccordionItem, AccordionTrigger, AccordionPanel } from "@zonsh/ui"`
- Source: `packages/ui/src/components/accordion.tsx`
- Primitive: `@base-ui/react/accordion` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/accordion.md`)
