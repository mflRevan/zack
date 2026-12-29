# Kbd

```tsx
import { Kbd, KbdGroup } from "@zonsh/ui";

export function Keys() {
  return (
    <div className="flex flex-wrap items-center gap-4">
      <KbdGroup>
        <Kbd>
          <span aria-hidden>⌘</span>
          <span className="sr-only">Command</span>
        </Kbd>
        <Kbd>K</Kbd>
      </KbdGroup>
      <KbdGroup>
        <Kbd>Ctrl</Kbd>
        <Kbd>Shift</Kbd>
        <Kbd>P</Kbd>
      </KbdGroup>
      <Kbd>Esc</Kbd>
      <Kbd>/</Kbd>
    </div>
  );
}
```

A raised mini key: Licht Mono 11px, 20px tall, 5px radius. `KbdGroup` lays out a chord; `KbdShortcut` writes one for the reader's device.

## Usage

```tsx
import { Kbd, KbdGroup, KbdShortcut } from "@zonsh/ui";

<KbdShortcut keys={["mod", "K"]} />  // ⌘ K on a Mac, Ctrl K elsewhere

<KbdGroup>
  <Kbd>⌘</Kbd>
  <Kbd>K</Kbd>
</KbdGroup>;
```

Use `KbdShortcut` for any shortcut with a modifier.

## When to use

- Shortcuts in menus, tooltips, sidebars and docs.
- Not code (`CodeBlock`) or labels (`Tag`).

## Examples

### In text

```tsx
import { Kbd } from "@zonsh/ui";

export function InText() {
  return (
    <p className="m-0 text-[15px] text-foreground-soft">
      Press <Kbd>/</Kbd> to search the documentation, or <Kbd>Esc</Kbd> to close it.
    </p>
  );
}
```

### For the device

`mod` is ⌘ on a Mac, iPhone or iPad and Ctrl elsewhere; `shift`, `alt`, `ctrl`, `enter` become ⇧ ⌥ ⌃ ↵ on Apple keyboards. On a touch-only device `KbdShortcut` renders nothing. `useShortcutKeys()` returns `{ mod: "⌘" | "Ctrl", hasKeyboard }`. Handle the key the hint shows — `metaKey` on Apple, `ctrlKey` elsewhere — never either: on a Mac, Ctrl+B and Ctrl+K move the caret. The Sidebar's ⌘B / Ctrl+B works this way.

```tsx
import { KbdShortcut, useShortcutKeys } from "@zonsh/ui";

/** Shortcuts written for the device: ⌘ on Apple, Ctrl elsewhere; nothing on a touch-only phone. */
export function ForTheDevice() {
  const { hasKeyboard } = useShortcutKeys();
  return (
    <div className="flex flex-col gap-3 text-sm text-foreground-soft">
      {/* On a phone the shortcuts render nothing: say so, or the labels look orphaned. */}
      {!hasKeyboard && (
        <p className="m-0 font-mono text-xs text-muted-foreground">No keyboard here, so no shortcuts.</p>
      )}
      <p className="m-0 flex items-center gap-2">
        Search <KbdShortcut keys={["mod", "K"]} />
      </p>
      <p className="m-0 flex items-center gap-2">
        Redo <KbdShortcut keys={["mod", "shift", "Z"]} />
      </p>
      <p className="m-0 flex items-center gap-2">
        Send <KbdShortcut keys={["mod", "enter"]} />
      </p>
    </div>
  );
}
```

## Props

`Kbd` and `KbdGroup` forward all `<kbd>` props; no variants. `KbdShortcut` takes `keys` (one string per key) and forwards the rest to its `KbdGroup`.

Off Apple keyboards the modifier names come from `messages.kbd` (`ctrl`, `shift`, `alt`, `enter`) — German prints Strg and Umschalt. `KbdShortcut` and `MenuShortcut` use them; `useKeyNames()` returns them for your own `formatShortcut(keys, mod, names)`.

## Brand rules

- **Do** use one `Kbd` per key and the platform's symbols; never write ⌘ for everyone.
- **Don't** put words or sentences in a key.
- **Don't** make keys interactive.

## Accessibility

- Renders `<kbd>`, which screen readers announce as keyboard input.
- Symbols like ⌘ are read inconsistently; where it matters add a hidden name: `<Kbd><span aria-hidden>⌘</span><span className="sr-only">Command</span></Kbd>`.

---

- Import: `import { Kbd, KbdGroup, KbdShortcut, useShortcutKeys, useKeyNames } from "@zonsh/ui"`
- Source: `packages/ui/src/components/kbd.tsx`
