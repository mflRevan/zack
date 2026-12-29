# Theme

```tsx
import { ThemeProvider, ThemeToggle } from "@zonsh/ui";

export function Toggle() {
  return (
    <ThemeProvider>
      <ThemeToggle />
    </ThemeProvider>
  );
}
```

Every token is redefined under `.dark`, so a theme is one class on `<html>`. `ThemeProvider` sets it, remembers the choice and follows the OS on `system`; `themeScript` applies it before the first paint. `ThemeToggle` is a round secondary icon button.

## Usage

```tsx
import { ThemeProvider, ThemeToggle, themeScript } from "@zonsh/ui";

// In <head>, before the stylesheets:
<script dangerouslySetInnerHTML={{ __html: themeScript }} />

// At the root:
<ThemeProvider>
  <header>
    <ThemeToggle />
  </header>
</ThemeProvider>
```

- `ThemeProvider.preset` — your theme: `themePresetFromColor(…)`, a preset code or a theme.json.
- `ThemeProvider.defaultTheme` — before anyone picks.
- `ThemeToggle.size` — `"sm"` for a dense header.

Changed `storageKey`, `defaultTheme` or `themeColor`? Build the script with the same: `createThemeScript({ storageKey, defaultTheme, themeColor })`.

## When to use

- `ThemeProvider` once at the root; `themeScript` in every page's `<head>`; one `ThemeToggle`, usually in the header; `useTheme()` for a menu with "System".
- `ThemeScope` for one area in its own theme or scheme, popups included. A plain region with no popups can use `.theme-dark` / `.theme-light`.

## Setting up

### In a Vite app's index.html

`zonThemeScript()` from `@zonsh/ui/vite` puts the script atop `<head>`, right after `<meta charset>`, in every page (options as `createThemeScript`). In a build it also preloads the Licht faces nearly every page sets (Licht Light, Licht Sans Regular and Medium, Licht Mono Regular) by their built names, so the first paint is in Licht rather than a fallback; `preloadFonts` takes other cuts by file name (`["LichtSans-SemiBold"]`) or `false`.

```ts
// vite.config.ts
import { zonThemeScript } from "@zonsh/ui/vite";

export default defineConfig({ plugins: [react(), tailwindcss(), zonThemeScript()] });
```

With a theme of your own, give the plugin the same `preset` as `ThemeProvider`: it writes the theme's stylesheet into `index.html` after the library's, so the first paint already has your colours, corners and density instead of zon's grey until the app runs. Keep the preset in one module both import, from `@zonsh/ui/theme` (plain code, which the Vite config can load):

```ts
// src/theme.ts
import { themePresetFromColor } from "@zonsh/ui/theme";

export const preset = themePresetFromColor("#c2410c", { neutral: "warm", corners: "round" });

// vite.config.ts
import { zonThemeScript } from "@zonsh/ui/vite";
import { preset } from "./src/theme";

export default defineConfig({ plugins: [react(), tailwindcss(), zonThemeScript({ preset })] });

// src/main.tsx: <ThemeProvider preset={preset}>
```

Or paste `themeScript` (the defaults) first in `<head>`:

```html
<script>(function(){var t=null;try{t=localStorage.getItem("zon-theme")}catch(e){}if(t!=="light"&&t!=="dark"&&t!=="system")t="system";var d=t==="dark";if(t==="system"){try{d=matchMedia("(prefers-color-scheme: dark)").matches}catch(e){}}document.documentElement.classList.toggle("dark",d);var m=document.querySelector('meta[name="theme-color"]:not([media])');if(!m){m=document.createElement("meta");m.name="theme-color";document.head.appendChild(m)}m.content=d?"#141414":"#f9f9f9";})();</script>
```

Both keep `<meta name="theme-color">` (no `media`; made if missing) at the page tone (`PAGE_TONE`, `--page-tone`), or a preset's `--background`; `themeColor: false` leaves it to you. See also Layout, "The page's edges on a phone".

Server-rendered (a Next.js root layout): `suppressHydrationWarning` on `<html>`.

### Your own colour

Unthemed, an app looks like zon: grey, a near-black primary. `themePresetFromColor` makes a theme from one colour: the primary, checked controls and focus outline take its hue, and every text colour is moved until it reads. `neutral`, `corners` and `density` set the rest. For every colour and the exact shape, use a preset code from the [theme editor](./theme-editor.md).

```tsx
import { ThemeProvider, themePresetFromColor } from "@zonsh/ui";

<ThemeProvider preset={themePresetFromColor("#c2410c", { neutral: "warm", corners: "round" })}>
  {children}
</ThemeProvider>;
```

Any CSS colour works; a very light one is deepened so its label reads, and a grey keeps zon's primary. Bad input throws a `ThemePresetError` that says why.

Pick a colour away from the hues that already mean something: the status colours (green success, amber warning, blue info, red destructive) and the category tones the app uses (blue, aqua, violet, magenta, orange, lime). A teal primary beside the aqua tone, or a red one beside `destructive`, makes a selected row read as a status. When the brand colour is close to one, keep that meaning off the screen where they meet, or move the category to another tone.

For a first paint in your colours with no flash of zon's grey: in Vite, the same `preset` to `zonThemeScript({ preset })` (above); server-rendered, `themeFromPreset(preset).css` in a `<style>` in `<head>` after the library's stylesheet, or that CSS pasted after `@import "@zonsh/ui/styles.css";`.

As a code: `pnpm create zon@latest theme --color "#c2410c" --corners round` (`--css` for the stylesheet), or `encodeThemePreset(themePresetFromColor(…))` from `@zonsh/ui/theme`. `pnpm create zon@latest my-app` asks for the look or takes `--color`, `--neutral`, `--corners`, `--density`.

| Option    | Values                                                                                                   | Default   |
| --------- | -------------------------------------------------------------------------------------------------------- | --------- |
| `neutral` | `pure` (zon's grey), `warm` (paper), `cool` (slate), `tinted` (a hint of the colour)                     | `pure`    |
| `corners` | `square` (0), `subtle` (half zon's), `default` (zon's 12px buttons, 20px cards), `round` (one and a half times), or a step of `THEME_CORNERS` | `default` |
| `density` | `dense` (30px controls), `compact` (34px), `default` (38px), `comfortable` (42px), `spacious` (46px) | `default` |
| `controlHeight` | the default control height in px, one of `THEME_HEIGHTS` (30, 34, 38, 42, 46), in place of `density` | — |

What a density changes, inside the components: the control heights, row heights and inset parts follow the default control height; padding, gaps, icons and the sidebar's width scale by `--space` (0.79 dense, 0.89 compact, 1 default, 1.05 comfortable, 1.1 spacious — in a roomy theme they grow only as fast as the type, so it is taller rather than padded out); type scales by `--type`, half the density's change, never under 10px; a card's padding follows `--space` too. The small parts keep their sizes (a checkbox, a switch, a badge, a key cap, a tag), and so does your own layout.

### A theme of your own

A [theme editor](./theme-editor.md) theme is a preset code:

```tsx
<ThemeProvider preset="Z11ARFCXWTUPYKES">{children}</ThemeProvider>
```

The provider adds its stylesheet to the end of `<head>`; an unreadable code leaves zon's theme and warns once in development. For a server-rendered first paint, render `themeFromPreset(code).css` in `<head>`:

```tsx
import { themeFromPreset, themeScript } from "@zonsh/ui";

<head>
  <script dangerouslySetInnerHTML={{ __html: themeScript }} />
  <style dangerouslySetInnerHTML={{ __html: themeFromPreset("Z11ARFCXWTUPYKES").css }} />
</head>;
```

Light tokens go on `:root, .theme-light`, dark on `.dark, [data-theme="dark"], .theme-dark`, shape on `:root`.

### One area of a page

`ThemeScope` gives one area its own theme, or holds it light or dark.

```tsx
import { Button, Label, Menu, MenuContent, MenuItem, MenuTrigger, Mono, Switch, ThemeScope, themePresetFromColor } from "@zonsh/ui";
import { ChevronDownIcon } from "lucide-react";

const clay = themePresetFromColor("#c2410c", { neutral: "warm", corners: "round", density: "comfortable" });

/** One panel's controls: a menu (which opens in the panel's theme), a switch and the primary. */
function PanelControls({ action }: { action: string }) {
  return (
    <div className="flex flex-wrap items-center gap-3">
      <Menu>
        <MenuTrigger render={<Button variant="secondary" />}>
          Kiln
          <ChevronDownIcon />
        </MenuTrigger>
        <MenuContent>
          <MenuItem>Kiln 1</MenuItem>
          <MenuItem>Kiln 2</MenuItem>
          <MenuItem>Test kiln</MenuItem>
        </MenuContent>
      </Menu>
      <Label>
        <Switch defaultChecked />
        Slow cool
      </Label>
      <Button>{action}</Button>
    </div>
  );
}

export function Scope() {
  return (
    <div className="grid gap-4 md:grid-cols-2">
      <ThemeScope preset={clay} className="flex flex-col gap-4 rounded-card border border-border p-6">
        <Mono className="text-xs text-muted-foreground">A theme from #c2410c, round and comfortable</Mono>
        <PanelControls action="Start firing" />
      </ThemeScope>
      <ThemeScope scheme="dark" className="flex flex-col gap-4 rounded-card border border-border p-6">
        <Mono className="text-xs text-muted-foreground">zon's own, always dark</Mono>
        <PanelControls action="Start firing" />
      </ThemeScope>
    </div>
  );
}
```

```tsx
import { ThemeScope, themePresetFromColor } from "@zonsh/ui";

<ThemeScope preset={themePresetFromColor("#c2410c", { corners: "round" })} className="p-6">
  {/* a customer's branded preview, an embedded widget, a night section */}
</ThemeScope>;

<ThemeScope scheme="dark">{/* always dark, in zon's colours */}</ThemeScope>;
```

A `div` with `bg-background text-foreground`. Without `scheme` it follows the page; `scheme` holds it (adding `.theme-light` / `.theme-dark`). Density and corners reach every component inside; your own spacing keeps Tailwind's step.

Popups opened inside (menus, dialogs, tooltips, toasts …) portal into a themed element at the end of `<body>`, matching and unclipped; a `Toaster` takes its scope's theme. Your own portals use `usePortalContainer()`: `<Popover.Portal container={usePortalContainer()}>`. Scopes nest. Inside a `.theme-dark` / `.theme-light` region, give the scope the same `scheme`.

Its stylesheet is server-rendered into `<head>` once per theme. Outside React: `themeScopeStyle(theme, "dark")` (an inline style) or `themeFromPreset(theme, { scope: "promo" }).css` (for `data-theme-scope="promo"`).

### A theme in the repository

Commit the [theme editor](./theme-editor.md)'s `theme.json` (every token on its own line, so changes review well) and pass it as is:

```tsx
import theme from "./theme.json";

<ThemeProvider preset={theme}>{children}</ThemeProvider>;
```

Hand edits win over the code. `themeFromPreset(preset).json` / `.css` write the file and stylesheet deterministically.

### Part sizes

Small parts have their own size tokens outside `--density`; override them on `:root` after the library's stylesheet:

```css
:root {
  --check-size: 20px;
  --focus-width: 3px;
}
```

| Token | Default | What it sizes |
| --- | --- | --- |
| `--focus-width` | `2px` | Every focus outline, the global `:focus-visible` one and the components' own |
| `--check-size` | `18px` | Checkbox and Radio, and the task-list boxes in Response and Markdown Editor |
| `--touch-target` | `44px` | The least a finger hits on a coarse pointer: `touch-target`'s invisible area around a small control |
| `--switch-w` | `38px` | The Switch track's width |
| `--switch-h` | `22px` | The Switch track's height |
| `--switch-thumb` | `18px` | The Switch thumb; pressed, it stretches 7px wider |
| `--slider-thumb` | `18px` | The Slider thumb, the Video and Audio Player scrubber's thumb and the Color Picker's handles |
| `--track-h` | `6px` | The Slider, Progress and Meter tracks; scales with `--density` |
| `--badge-h-sm` | `16px` | A `size="sm"` Badge (height and least width) |
| `--badge-h` | `20px` | A default Badge (height and least width) |
| `--kbd-h` | `20px` | A Kbd key cap (least height and width) |
| `--tag-h` | `22px` | A Tag's least height |
| `--scroll-thumb` | `4px` | The ScrollArea thumb; scales with `--density` |
| `--hairline-opacity` | `60%` | The components' hairline rules: `--border` at this strength (Separator, Table, Accordion, Card, Sidebar …) |
| `--card-space` | `24px` | `surface-card`'s padding on a phone |
| `--card-space-sm` | `32px` | … from 40rem |
| `--card-space-md` | `40px` | … from 48rem; one card overrides all three with `--card-padding` |
| `--drag-lift` | `1.02` | The scale of an item lifted in Sortable and Kanban |

`--track-h` and `--scroll-thumb` scale with `--density` (`calc(var(--zon-spacing) * 1.5)`).

### Printing

A page prints as it is on screen, in the scheme it is in, and the browser leaves out backgrounds unless asked: no grain, no material fills, so text and hairlines carry what is printed. Paper wants the light theme, whatever the reader has chosen:

- **The part to print** (an invoice, a receipt) takes `.theme-light` and `text-foreground`. The class sets the light tokens there; the text colour has to be set again, because text inherits the colour already worked out on the dark `<body>`.
- **Or the whole page, for the print only:** take `.dark` off `<html>` on `beforeprint` and put it back on `afterprint`.

  ```ts
  const { resolvedTheme } = useTheme();
  useEffect(() => {
    const light = () => document.documentElement.classList.remove("dark");
    const back = () => document.documentElement.classList.toggle("dark", resolvedTheme === "dark");
    window.addEventListener("beforeprint", light);
    window.addEventListener("afterprint", back);
    return () => {
      window.removeEventListener("beforeprint", light);
      window.removeEventListener("afterprint", back);
    };
  }, [resolvedTheme]);
  ```

- **Leave the app out:** `print:hidden` on the sidebar, the header, the toolbar and the buttons; `print:static` on anything `sticky` or `fixed`, which would repeat on every page or cover the content.

## Examples

### Chooser

```tsx
import { Button, Mono, ThemeProvider, useTheme, type ThemeMode } from "@zonsh/ui";

function ThemeChoices() {
  const { theme, resolvedTheme, setTheme } = useTheme();
  const modes: { value: ThemeMode; label: string }[] = [
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
    { value: "system", label: "System" },
  ];
  return (
    <div className="flex flex-col items-start gap-4">
      <div className="flex flex-wrap gap-2" role="group" aria-label="Theme">
        {modes.map((mode) => (
          <Button
            key={mode.value}
            variant="secondary"
            className="aria-pressed:bg-control-hover aria-pressed:text-foreground"
            aria-pressed={theme === mode.value}
            onClick={() => setTheme(mode.value)}
          >
            {mode.label}
          </Button>
        ))}
      </div>
      <Mono className="text-[13px] text-muted-foreground">
        theme: {theme} · applied: {resolvedTheme}
      </Mono>
    </div>
  );
}

export function Chooser() {
  return (
    <ThemeProvider>
      <ThemeChoices />
    </ThemeProvider>
  );
}

/* Made once, outside render: a preset object made on every render would still apply once, but
   there is no need to build it again. */
```

## Props

**ThemeProvider**

| Prop           | Type                            | Default             |
| -------------- | ------------------------------- | ------------------- |
| `defaultTheme` | `"light" \| "dark" \| "system"` | `"system"`          |
| `storageKey`   | `string` — localStorage key     | `"zon-theme"` |
| `themeColor`   | `boolean` — keep `<meta name="theme-color">` at the page tone | `true` |
| `preset`       | `string \| ThemePreset \| ThemeFile` — a theme editor preset code, a preset such as `themePresetFromColor("#c2410c")`, or a theme.json file; its stylesheet goes into `<head>` | — |

**ThemeScope** takes every `div` prop, and:

| Prop     | Type                                          | Default          |
| -------- | --------------------------------------------- | ---------------- |
| `preset` | `string \| ThemePreset \| ThemeFile` — the area's theme | — (the page's) |
| `scheme` | `"light" \| "dark"` — hold the area in one scheme | — (the page's) |

**usePortalContainer()** — the portal element inside a ThemeScope, else `undefined`.

**themeScopeStyle(theme, scheme, { format? })** — one scheme's tokens, shape and `colorScheme` as a style.

**useTheme()** — `{ theme, resolvedTheme, setTheme }`; `resolvedTheme` is `"light" | "dark"`.

**ThemeToggle** forwards `Button` props but `variant` and `children`; `size` `"default"` (36px) or `"sm"` (30px); `onClick` runs first.

**zonThemeScript(options)** (from `@zonsh/ui/vite`) — the Vite plugin: `storageKey`, `defaultTheme` and `themeColor` as `createThemeScript`, `preset`, whose stylesheet it writes into `index.html` for the first paint, and `preloadFonts` (default `true`: the four common Licht cuts; a list of cut names, or `false`), preload links to the built font files.

**themeScript** — the minified script for the defaults; **createThemeScript(options)** for others (options escaped, so `</script>` cannot break out). **THEME_STORAGE_KEY** is `"zon-theme"`; **PAGE_TONE** `{ light: "#f9f9f9", dark: "#141414" }`. The toggle's name is `messages.theme.toggle`.

## Brand rules

- **Do** preview everything in both themes, with semantic tokens rather than `dark:` overrides, and one toggle per page.
- **Do** ask once how the product should look (zon's own, a brand colour, a preset code) and set it in the theme, not on components.
- **Don't** invert the logo with a filter; it uses `currentColor`.
- **Don't** tint a theme by hand or pick separate dark-mode hues.

## Accessibility

- `ThemeToggle` is labelled "Toggle light and dark theme"; its icons are `aria-hidden`.
- The icon is picked by CSS, right on the first paint. Blocked storage keeps the choice for the session. `system` follows `prefers-color-scheme` live, and other tabs through the `storage` event.

---

- Import: `import { ThemeProvider, useTheme, ThemeToggle, ThemeScope, usePortalContainer, themeScript, createThemeScript, THEME_STORAGE_KEY } from "@zonsh/ui"`
- Source: `packages/ui/src/components/theme.tsx`
