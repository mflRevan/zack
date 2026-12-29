---
name: zon-ui
description: Build interfaces with the zon design system (@zonsh/ui) — Base UI components in the zon material, monochrome tokens with status and category colours, Licht/Licht Sans/Licht Mono type, and brand rules. Use whenever a task creates or changes zon/ui, pages, landing pages, marketing sites, waitlists, shops, product pages, marketing sections, forms, dashboards, or anything that should look like zon.sh, or mentions @zonsh/ui, zon brand, Licht, or the brand room.
---

# zon/ui

The zon component library: React 19 + Base UI 1.x + Tailwind v4, styled in the
zon material (layered primary, raised secondary, recessed fields, hairline structure).
Version 0.9.0. 125 components.

> **Building a landing page, marketing site, waitlist, shop front or product page?** Read
> `references/marketing.md` first. It has the hero variants, a library of section patterns
> chosen by content, four footer patterns and the code for each — and it explains why a page
> should not copy zon.sh's outline (numbered sections, three icon columns, an FAQ accordion,
> the night footer) unless the content calls for it.

## Workflow

0. **Before the first screen:** ask about the look once for a new product: zon's default, a brand
   colour, or a preset code (see "The look" under Setup). For a marketing page (landing page,
   waitlist, shop, product or campaign page), start with `references/marketing.md`: write the
   outline from the reader's questions, then pick a pattern per section.
1. **Find the component** in the index below. Prefer composing existing components.
2. **Read its reference** (`references/components/<name>.md`) before using it — it has the API,
   working examples and the brand rules people break.
3. **Compose** with the material utilities and tokens (`references/tokens.md`). Never invent
   colours, radii or heights.
4. For new brand compositions, read `references/brand.md` (the full brand guide); for anything
   that moves, `references/motion.md`; for a marketing page, `references/marketing.md`. For a
   common task (a form with server errors, a filtered table, a confirm dialog, a chat), start
   from its recipe in `references/recipes.md`.
5. To add or change a library component, follow `references/authoring.md`.
6. Check: both themes, mobile + desktop, keyboard focus, reduced motion, honest copy.

## Core rules

1. **Monochrome surfaces, colour for meaning.** Use semantic tokens (`bg-background`, `text-foreground`, `text-muted-foreground`, `border-field-edge` …); surfaces, controls and type stay neutral, and the primary takes the theme's colour (grey in zon's own; see "The look"). Colour carries meaning in small marks — text, a dot, an icon, a segment, a 1px edge, a 10–20% tint: status (`--success`, `--warning`, `--info`, `--destructive`) or a category people must tell apart (`--tone-blue`, `-aqua`, `-violet`, `-magenta`, `-orange`, `-lime`). Never decoration, never a button, card or page coloured by hand; always with text or an icon; one meaning per colour.
2. **Three faces, three jobs.** Licht (`font-heading` / `display`, one weight, Light; never bold it) for headlines; Licht Sans (`font-body`) for reading, controls and navigation; Licht Mono (`font-mono` / `eyebrow`) for labels, numbers and indices. Mixed-case headlines; all caps only for short mono labels.
3. **Fixed geometry.** Heights 30 (dense) / 38 (default) / 46 (prominent) via the `size` prop. Radii: buttons 12, inputs 10, items 7, checkboxes 5, cards 20, regions 0. Never add a radius, a height, or `h-12` on a control.
4. **The material, never flat fills.** Interactive surfaces use `material-primary`, `material-raised`, `material-row`, `material-field`, `material-menu`. Enclosing surfaces use `surface-container` (square region) or `surface-card` (20px object). The app's design draws them (zon's layered keys and recessed fields by default, soft fills in `design="soft"`): use the utilities and the look follows the design.
5. **Hairlines before boxes; few cards.** Group with a hairline rule, whitespace and type hierarchy: `Section`, `Separator`, `hairline`, `FeatureList`, a divided list of `Item`s, a two-column label / content row; a part of the page that needs a ground is a square `surface-container` region. A card is for a thing that can be picked up, moved or opened on its own — a quote, a product, a draggable deal, a dialog. Page sections, forms, pricing, settings and sign-in on a page are not cards (a form takes a card only when it is the whole screen on its own: sign-in or setup centred under the logo); never nest cards.
6. **One primary per view.** At most one primary in sight at a time: per screen, dialog or step, and per screenful of a long page. Every other action is `secondary`/`ghost`. On a marketing page the main action is primary where the reader acts on it; the same action asked again elsewhere is `secondary`, and a section that is its own task (the plans, a contact form) keeps its one primary a screenful away from the others. Primary labels name the outcome: "Save changes", "Create project", "Get started".
7. **Focus and motion.** 2px `--control-focus` outline, offset 0, never hidden; a focused text field (or an open select) takes a softer edge instead, halfway to `--control-focus`, with no ring. Motion follows `docs/motion.md`: the motion tokens (`--ease`, `--ease-glide`, `--ease-move`, `--duration` 150ms), nothing the keyboard does animates (bar the digit roll and the OTP ring), leaving is quicker than arriving, within 300ms. Reduced motion keeps fades and drops movement; keep mobile backdrops static.
8. **Honest copy.** Precise, warm, practical, written for the product at hand. Never invent metrics, savings, customers, testimonials, ratings, logos, awards or certifications. The rule is about inventing: content the person gives you, or that the project already has (its quotes, logos, figures, team), is kept as it is. Facts you can't know — how data is handled, privacy and security, prices, dates and delivery times, platforms and integrations, any number, and features beyond the brief (what follows plainly from the brief may be written as it is) — are written as marked placeholders to confirm, `<Mono className="text-warning">[To confirm: monthly price]</Mono>` in the sentence where the fact goes, and listed in your summary; never stated as fact.
9. **Use the library.** Import from `@zonsh/ui`, or from the subpath a component's doc names (`@zonsh/ui/chart`, `@zonsh/ui/data-table` …). Compose existing components before writing new markup; never recreate a control that exists.
10. **Custom popups on the desktop, the platform's picker on phones.** `Select`, `DatePicker` and `DateTimePicker` do this by default (`native="touch"`): on a phone a `NativeSelect` or a native date field, the custom popup elsewhere; never build your own switch. `native={false}` keeps the popup on phones, only for multiple choice, options with icons or descriptions. `NativeSelect` outright in plain forms.
11. **A placeholder is the size of its content.** A text `Skeleton` is one line tall: size it by the text's type (`text-sm`, `leading-snug`), never `h-*`. Media take the content's `aspect-*` and an explicit `shape` (`item`, `card`). Build loading states from the same wrappers (`Item`, `ItemTitle`, `CardTitle` …) and row count as the content, so nothing moves when it arrives.
12. **Size a dialog by its content.** `DialogContent size`: `sm` for one field or a short message, `default` for most tasks, `lg` for a table or a longer form, `xl` for side by side, `full` for a workspace; they grow on large screens. More than about four fields go in two columns once there is room (`DialogBody className="@container"`, fields in `grid gap-5 @md:grid-cols-2`). Confirmations are an `AlertDialog`, which stays small.

## Setup

```bash
pnpm add @zonsh/ui lucide-react
```

```css
/* app.css — Tailwind first, then the library */
@import "tailwindcss";
@import "@zonsh/ui/styles.css";
```

That is the whole setup. It is the design system, on a plain `--background` page. To give the page zon.sh's own look as well (still grain and a faint light from above on the page ground), add one line after it:

```css
@import "@zonsh/ui/brand.css";
```

The Licht fonts come with the stylesheet (from `licht`, a dependency): the bundler copies them into the build and serves them from your own origin. The build lists every cut (52 WOFF2 files; `LichtSerif-*` is Licht, the headline face), but a browser downloads only the cuts a page sets. No plugin, proxy or rewrite.

Next.js (App Router): the two imports above are all of `app/globals.css` (drop the template's styles and Geist fonts), and server components render the components directly: each is a client module already.

To load less CSS, import the core, the parts your components need, and in place of scanning the whole package the sources of the components you import. A component's sources name the files it is built from:

```css
@import "tailwindcss";
@import "@zonsh/ui/styles/core.css";
@import "@zonsh/ui/styles/prose.css";       /* only if you use them: prose, ai, graph, pdf, editor, illustration */
@import "@zonsh/ui/sources/button.css";     /* one per component you import, named after its file */
@import "@zonsh/ui/sources/table.css";
```

The core holds the tokens, fonts, materials and every component's styles but those parts: `prose.css` (Prose, Code Block), `ai.css` (Prompt Input, Reasoning, Response, with `prose.css`), `graph.css` (Graph), `pdf.css` (PDF Viewer), `editor.css` (Markdown Editor) and `illustration.css` (Illustrations). `@zonsh/ui/brand.css` (zon.sh's page ground) goes after them, if you want it.

Dark mode: wrap the app in `ThemeProvider` and run the theme script first in `<head>`, so the first paint has the right scheme. Next.js: `<script dangerouslySetInnerHTML={{ __html: themeScript }} />` in the root layout's `<head>`, with `suppressHydrationWarning` on `<html>`. Vite: `zonThemeScript()` from `@zonsh/ui/vite` in the plugins injects it into `index.html` (the Theme page also prints the script to paste). Force a scheme locally with `.theme-dark`, `.theme-light` or `.theme-night`.

Older apps move up first, on a branch: Tailwind CSS 3 with `npx @tailwindcss/upgrade` (then `@tailwindcss/vite` or `@tailwindcss/postcss`, and drop `tailwindcss-animate`); React 18 and Next.js 14 together with `npx @next/codemod@canary upgrade latest` (on Vite, `react@19 react-dom@19 @types/react@19 @types/react-dom@19` in one install); packages that pin React 18 upgraded in the same install or removed. `lucide-react` 1.x has no brand icons (`Github` …): use the brand's own SVG. Replacing shadcn/ui, delete its `components/ui` files and `@radix-ui/*`, `cmdk`, `vaul`, `sonner`, `next-themes` once unused, and remove its colour variables (`--background`, `--primary`, `--radius` …) from the stylesheet: zon/ui's tokens share the names. Details: https://zon.sh/ui/get-started.

### The look

Every app on zon's default theme looks alike. Before building the first screen of a new product (unless the project already sets `preset` on its `ThemeProvider`), ask the person once, in plain words:

> How should it look? 1. zon's default: grey and quiet. 2. Your brand colour (a hex code or a colour name) and, if you like, warm or cool greys and round or square corners. 3. A preset code from https://zon.sh/ui/theme (it starts with Z1).

Then set it once, at the root:

- **Default:** `<ThemeProvider>` as it is.
- **A colour:** `<ThemeProvider preset={themePresetFromColor("#c2410c", { neutral: "warm", corners: "round" })}>`, from `@zonsh/ui`. `neutral` is `pure` (default), `warm`, `cool` or `tinted`; `corners` is `square`, `subtle`, `default` or `round`; `density` is `compact`, `default` or `comfortable`. The primary takes the colour, and text is kept readable in light and dark. For a code instead, run `npx create-zon@latest theme --color "#c2410c" --corners round`.
- **A code:** `<ThemeProvider preset="Z1…">`.

So the first paint is already in the theme, not zon's grey until the app runs: in Vite, define the preset once in a module of its own (`export const preset = themePresetFromColor(…)`, imported from `@zonsh/ui/theme`, which the Vite config can load) and give it to both `<ThemeProvider preset={preset}>` and `zonThemeScript({ preset })`, which writes its stylesheet into `index.html`. Server-rendered, render `themeFromPreset(preset).css` (from `@zonsh/ui`; it takes a code or a preset) in a `<style>` in `<head>` after the library's stylesheet, or paste that CSS after `@import "@zonsh/ui/styles.css";`.

If no one can answer (you run unattended), don't fall back to the default silently: choose a colour, greys and corners that suit the product from the brief, and say in your summary what you chose and how to change it. Pick a primary away from the hues that already mean something — the status colours (green, amber, blue, red) and the category tones the app will use — so a selected control never reads as a status or a kind. Never restyle components one by one for a theme.

The theme sets the colours, type and spacing; a **design** sets the shape and material on top: `zon` (layered keys, recessed fields, the default) or `soft` (fills in place of edges, rounder nested corners), `<ThemeProvider design="soft">` with `createThemeScript({ design: "soft" })` for the first paint. A brief that asks for a softer, flatter or rounder feel, or a look of its own, gets a design, never classes on components: one of the library's, or one made with `defineDesign` from the design tokens (see Designs, https://zon.sh/ui/components/design.md). Designs mix: `components={{ button: "soft" }}`, `<ThemeScope design="soft">` for a part of the page, `data-design` on one element.

## Component index

### Foundations

| Component | Exports | Use it for |
| --- | --- | --- |
| [Aspect Ratio](references/components/aspect-ratio.md) | `AspectRatio` | A box that keeps its width-to-height ratio, for images, video and embeds. Also known as: ratio, media frame, embed. |
| [Code Highlight](references/components/code-highlight.md) | `zonCodeTheme`, `registerCodeLanguage`, `codeLanguages` | The zon syntax theme that colours code blocks, loaded only when one appears. Also known as: syntax highlighting, shiki, code colours, highlighted code, code theme. |
| [Designs](references/components/design.md) | `defineDesign`, `designCss`, `designMapCss`, `designs`, `zonDesign`, `softDesign`, … | The shape and material every component is drawn in — zon's layered keys and recessed fields, soft fills, or a design of your own — switched at runtime and mixed per component. Also known as: design, designs, look, style, styles, soft, soft design, switch design, mix designs, design per component, custom design, design tokens, define design, shadcn styles, new-york, skin, skins, appearance. |
| [Direction](references/components/direction.md) | `DirectionProvider`, `useDirection` | Right-to-left support for every component inside it. Also known as: rtl, right to left, dir, bidi. |
| [Layout](references/components/layout.md) | `Container`, `Section`, `Grid`, `GridItem`, `Rails`, `PlusMark`, … | The page column, hairline sections, the 12-column grid and the drawing-board backdrops. Also known as: container, section, grid, stack. |
| [Locale](references/components/locale.md) | `LocaleProvider`, `useLocale`, `useMessages` | Sets the language and number and date formats for every component inside it. Also known as: i18n, internationalization, localization, translation, translations, language, messages, l10n, german, deutsch, message pack. |
| [Logo](references/components/logo.md) | `Logo`, `LogoMark`, `LogoLeft`, `LogoRight`, `Wordmark` | The zon crescent mark and the wordmark lockup — and Wordmark, your own product's mark and name for the same slots. Also known as: brand mark, wordmark, zon mark, crescent, moon, your logo, own brand, product logo, app logo. |
| [Theme](references/components/theme.md) | `ThemeProvider`, `useTheme`, `ThemeToggle`, `ThemeScope`, `usePortalContainer`, `themeScript`, … | Light, dark and system themes, with a toggle and no flash on load, and your own theme from a brand colour or a preset code. Also known as: dark mode, color scheme, theme toggle, brand colour, brand color, custom theme, primary colour, scoped theme, theme scope, nested theme, theme one section, theme.json. |
| [Typography](references/components/typography.md) | `Display`, `Heading`, `TwoTone`, `PageHeader`, `Eyebrow`, `Lead`, … | Licht headlines, Licht Sans reading copy and Licht Mono labels, as ready text components. Also known as: text, heading, prose. |

### Components

| Component | Exports | Use it for |
| --- | --- | --- |
| [Accordion](references/components/accordion.md) | `Accordion`, `AccordionItem`, `AccordionTrigger`, `AccordionPanel` | Stacked sections that open and close, separated by hairlines, for FAQs and long details. Also known as: faq, disclosure, expandable list. |
| [Alert](references/components/alert.md) | `Alert`, `AlertTitle`, `AlertDescription`, `AlertAction` | An inline message about the page or a task, with an icon, title and optional action. Also known as: callout, banner, notice, inline message. |
| [Alert Dialog](references/components/alert-dialog.md) | `AlertDialog`, `AlertDialogTrigger`, `AlertDialogContent`, `AlertDialogHeader`, `AlertDialogTitle`, `AlertDialogDescription`, … | A confirmation that interrupts on purpose, with two clearly named choices. Also known as: confirm dialog, confirmation. |
| [Audio Player](references/components/audio-player.md) | `AudioPlayer`, `audioPeaks` | Plays a recording or a track, with the waveform as the scrubber. Also known as: audio, audio player, sound player, music player, podcast player, voice note, voice message, recording, track, waveform, scrubber, voice message player, history, peaks, html5 audio, media player. |
| [Avatar](references/components/avatar.md) | `Avatar`, `AvatarGroup` | A round picture of a person, with initials when there is no image. Also known as: profile picture, user image. |
| [Badge](references/components/badge.md) | `Badge`, `BadgeAnchor` | A small count or status mark pinned to the corner of an icon button or avatar. Also known as: notification count, counter, status dot, presence indicator, new marker. |
| [Breadcrumb](references/components/breadcrumb.md) | `Breadcrumb` | A trail of links showing where the page sits in the site. Also known as: breadcrumbs, path. |
| [Button](references/components/button.md) | `Button`, `usePressFeedback` | The layered primary and raised secondary actions, in three sizes and as round icon buttons. |
| [Button Group](references/components/button-group.md) | `ButtonGroup`, `ButtonGroupSeparator` | Joins related buttons, selects and inputs edge to edge, in a row or a column. Also known as: segmented buttons, split button. |
| [Calendar](references/components/calendar.md) | `Calendar` | A month grid for picking a date, several dates or a range. Also known as: date grid, month view, day picker. |
| [Cards](references/components/card.md) | `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardContent`, `CardFooter` | Groups content as a card, a square region of the page, or a plain hairline section. Also known as: panel, tile, box, surface, region, feature card. |
| [Carousel](references/components/carousel.md) | `Carousel`, `CarouselContent`, `CarouselItem`, `CarouselPrevious`, `CarouselNext`, `CarouselDots`, … | Slides shown one at a time, with previous and next buttons and an index. Also known as: slider gallery, slideshow. |
| [Chart](references/components/chart.md) | `ChartContainer`, `ChartTooltip`, `ChartTooltipContent`, `ChartLegend`, `ChartLegendContent`, `ChartGradient`, … | Line, bar, area and pie charts on Recharts, with tooltips and legends. Also known as: graph, plot, recharts, dashboard chart. |
| [Checkbox](references/components/checkbox.md) | `Checkbox`, `CheckboxGroup` | A box to tick for yes/no choices, with an indeterminate state and groups. Also known as: tick box, check. |
| [Code block](references/components/code-block.md) | `CodeBlock` | Shows source code with syntax colours, a filename, line numbers and a copy button. Also known as: code snippet, pre, syntax, syntax highlighting, shiki, highlighted code. |
| [Collapsible](references/components/collapsible.md) | `Collapsible`, `CollapsibleTrigger`, `CollapsiblePanel` | One region shown and hidden by a trigger, like a "show more". Also known as: disclosure, expander, show more. |
| [Color Picker](references/components/color-picker.md) | `ColorPicker`, `ColorPickerPanel`, `ColorSwatch` | Pick a colour from a swatch field, hue slider and presets, as hex, rgb, hsl or oklch. Also known as: colour picker, color input, colour input, swatch, hex picker, hsv picker, oklch picker, palette picker. |
| [Combobox](references/components/combobox.md) | `Combobox`, `ComboboxInput`, `ComboboxContent`, `ComboboxList`, `ComboboxItem`, `ComboboxEmpty`, … | A select you can type into to filter its options, with single or multiple choice. Also known as: autocomplete, typeahead, searchable select, multi select. |
| [Command](references/components/command.md) | `CommandDialog`, `CommandInput`, `CommandList`, `CommandGroup`, `CommandGroupLabel`, `CommandItem`, … | The ⌘K command palette for searching and running actions from the keyboard. Also known as: command palette, cmdk, spotlight, quick search. |
| [Context Menu](references/components/context-menu.md) | `ContextMenu`, `ContextMenuTrigger`, `ContextMenuContent`, `ContextMenuItem`, `ContextMenuLinkItem`, `ContextMenuCheckboxItem`, … | A menu of actions for a thing, opened by right click or long press. Also known as: right click menu. |
| [Copy Button](references/components/copy-button.md) | `CopyButton` | Copies a value to the clipboard and confirms it with a check or "Copied". Also known as: copy to clipboard, clipboard, copy link, copy code, copy id. |
| [Data Table](references/components/data-table.md) | `DataTable`, `createDataTableColumnHelper`, `dataTableFeatures` | A full data grid with sorting, search, selection, grouping, paging and virtual rows. Also known as: datagrid, data grid, tanstack table, sortable table, grouped table, responsive data table, virtualized table, large data table. |
| [Date Picker](references/components/date-picker.md) | `DatePicker`, `DateRangePicker`, `DateTimePicker` | A field that opens a calendar to pick a date, a range, or a date and time. Also known as: datepicker, date range picker, date time picker, datetime picker, datetime-local, date and time. |
| [Dialog](references/components/dialog.md) | `Dialog`, `DialogTrigger`, `DialogContent`, `DialogHeader`, `DialogTitle`, `DialogDescription`, … | A modal window for a focused task on top of the page. Also known as: modal, lightbox. |
| [Drawer](references/components/drawer.md) | `Drawer`, `DrawerTrigger`, `DrawerContent`, `DrawerHeader`, `DrawerTitle`, `DrawerDescription`, … | A swipeable panel from the edge of the screen, as a bottom sheet or a side panel. Also known as: sheet, bottom sheet, side panel, off-canvas. |
| [Empty](references/components/empty.md) | `Empty`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyActions` | What to show when a list, search or dashboard has nothing in it yet. Also known as: empty state, zero state, blank slate, no results. |
| [Field](references/components/field.md) | `Field`, `FieldLabel`, `FieldDescription`, `FieldError`, `Fieldset`, `FieldsetLegend`, … | Labels, descriptions and validation messages for any form control. Also known as: form field, label, form control. |
| [File Drop](references/components/file-drop.md) | `FileDrop`, `FileDropItem`, `formatFileSize` | A place to add files by dropping, choosing or pasting them, with checks on type and size. Also known as: dropzone, file upload, file input, upload, drag and drop, paste files, attachments, file picker. |
| [Filter Bar](references/components/filter-bar.md) | `FilterBar`, `matchesFilters` | Filter chips above a list or table, such as "Status is Active", to narrow the rows. Also known as: filters, faceted search, facets, filter chips, query builder, table filters. |
| [Form](references/components/form.md) | `Form`, `FormActions` | A native form that lays out fields, collects validation and shows server errors. |
| [Graph](references/components/graph.md) | `Graph` | Diagrams of things and how they connect, like flowcharts, org charts and networks, on React Flow. Also known as: diagram, flowchart, bpmn, process map, node graph, network graph, relations, org chart, tree, mind map, react flow, xyflow, diagram editor. |
| [Input](references/components/input.md) | `Input` | A single-line text field for names, emails, search and the like. Also known as: text field, text input. |
| [Input Group](references/components/input-group.md) | `InputGroup`, `InputGroupInput`, `InputGroupTextarea`, `InputGroupAddon`, `InputGroupText`, `InputGroupButton`, … | A text field with icons, prefixes, buttons or a toolbar inside it. Also known as: input addon, input adornment. |
| [Item](references/components/item.md) | `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, … | A flexible row with media, a title, a description and actions. Also known as: list item, row, list row, media object. |
| [Kbd](references/components/kbd.md) | `Kbd`, `KbdGroup`, `KbdShortcut`, `useShortcutKeys`, `useKeyNames` | Shows a keyboard key or shortcut, written for the reader's device. Also known as: keyboard shortcut, hotkey, key. |
| [Label](references/components/label.md) | `Label` | A standalone label for a control that is not inside a Field. Also known as: form label, caption. |
| [Lightbox](references/components/lightbox.md) | `Lightbox`, `LightboxGrid`, `LightboxTrigger` | Opens images full screen, with previous and next, zoom and captions. Also known as: lightbox, image viewer, gallery, photo gallery, image gallery, zoom image, fullscreen image, image preview, photo viewer. |
| [Markdown Editor](references/components/markdown-editor.md) | `MarkdownEditor`, `useMarkdownEditor` | A rich text field that stores markdown and writes like Notion or Slack. Also known as: markdown, markdown editor, md editor, rich text, rich text editor, wysiwyg, text editor, tiptap, prosemirror, comment box, comment composer, message composer, chat composer, slack composer, notion editor, formatting toolbar, write preview, editor, description field, mentions, slash commands, slash menu, bubble menu, floating toolbar, block menu, turn into, document editor, table editor, markdown table, notes editor, alt text. |
| [Mentions](references/components/mentions.md) | `Mentions`, `MentionToken` | Suggests people, issues or commands at the caret of a text field as you type. Also known as: mention, mention chip, mention highlight, highlight within textarea, at mention, autocomplete, inline autocomplete, typeahead, caret menu, slash command, slash menu, hashtag, issue reference, textarea suggestions, tribute. |
| [Menu](references/components/menu.md) | `Menu`, `MenuTrigger`, `MenuContent`, `MenuItem`, `MenuLinkItem`, `MenuCheckboxItem`, … | A list of actions opened from a button, with checkbox, radio and submenu items. Also known as: dropdown menu, dropdown, action menu. |
| [Menubar](references/components/menubar.md) | `Menubar`, `MenubarMenu`, `MenubarTrigger`, `MenubarContent`, `MenubarItem`, `MenubarLinkItem`, … | The application menu bar of File, Edit, View and the like. Also known as: app menu, menu bar. |
| [Meter](references/components/meter.md) | `Meter` | Shows a static amount within a range, like storage used. Also known as: gauge, level. |
| [Money Input](references/components/money-input.md) | `MoneyInput`, `toMinorUnits`, `fromMinorUnits` | A field for an amount of money in one currency, formatted for the locale. Also known as: money field, amount input, currency input, price input, monetary amount, payment amount, transfer amount, minor units, cents. |
| [Native Select](references/components/native-select.md) | `NativeSelect`, `NativeSelectOption`, `NativeSelectOptGroup` | The browser's own select, styled to match, that works without JavaScript. Also known as: html select. |
| [Navigation menu](references/components/navigation-menu.md) | `NavigationMenu`, `NavigationMenuList`, `NavigationMenuItem`, `NavigationMenuTrigger`, `NavigationMenuContent`, `NavigationMenuLink` | Site header links with optional dropdown panels. Also known as: nav, mega menu, site navigation. |
| [Number Field](references/components/number-field.md) | `NumberField` | A field for exact numbers, with − and + steppers. Also known as: number input, stepper, spin button. |
| [Number Roll](references/components/number-roll.md) | `NumberRoll` | A number whose changed digits roll to their new value like an odometer — up as it grows, down as it falls — formatted for the locale with Intl.NumberFormat, for a total, a price or a count that changes as someone works. Also known as: odometer, rolling number, animated number, number ticker, counter, number flow, slot number, animated price, animated total. |
| [OTP Field](references/components/otp-field.md) | `OtpField`, `OtpFieldSlot`, `OtpFieldSeparator` | Enter a one-time code, one box per character. Also known as: input otp, pin input, verification code. |
| [Pagination](references/components/pagination.md) | `Pagination` | Page number buttons for moving through a long list. Also known as: pager, page numbers. |
| [PDF Viewer](references/components/pdf-viewer.md) | `PdfViewer`, `PdfPreview` | Reads a PDF in the page, with search, zoom and thumbnails, or opens it from a preview card. Also known as: pdf, pdf reader, document viewer, pdf preview, file preview, attachment preview, pdfjs. |
| [Phone Input](references/components/phone-input.md) | `PhoneInput` | An international phone number field with a country picker and formatting as you type. Also known as: phone number, telephone, tel input, mobile number, international phone, country code, dialling code, dial code, e164, e.164. |
| [Popover](references/components/popover.md) | `Popover`, `PopoverTrigger`, `PopoverContent`, `PopoverTitle`, `PopoverDescription`, `PopoverClose` | A small panel anchored to a control. Also known as: flyout, dropdown panel. |
| [Preview Card](references/components/preview-card.md) | `PreviewCard`, `PreviewCardTrigger`, `PreviewCardContent` | A card that previews what a link points to, on hover or focus. Also known as: hover card, link preview. |
| [Progress](references/components/progress.md) | `Progress` | A bar showing how far along a task is, or that it is still working. Also known as: progress bar, loading bar. |
| [Radio Group](references/components/radio-group.md) | `RadioGroup`, `Radio` | Pick exactly one option from a short, visible list. Also known as: radio buttons, option group, segmented control, capsule, answer row, segmented picker. |
| [Rating](references/components/rating.md) | `Rating` | A row of stars to give or show a score out of five. Also known as: stars, star rating, review score, score, rate. |
| [Resizable](references/components/resizable.md) | `ResizablePanelGroup`, `ResizablePanel`, `ResizableHandle` | Split panes the user can resize by dragging the divider. Also known as: split pane, splitter, panels. |
| [Scheduler](references/components/scheduler.md) | `Scheduler` | Tasks, bookings and events in time — a Gantt chart with dependencies and milestones, a resource timeline of people and rooms whose bookings stack in lanes, or a calendar with days across and hours down (Day, Work week, Week) or a Month of weeks, where overlapping events sit side by side — with drag to move, resize and draw, snapping, and full keyboard control. Also known as: gantt, gantt chart, gantt editor, dependencies, event editor, booking editor, resource timeline, timeline view, schedule, booking calendar, room booking, project plan, roadmap, planner, capacity planning, shift plan, calendar, week view, day view, month view, work week, time grid, agenda, event calendar, team calendar, google calendar, outlook calendar. |
| [Scroll area](references/components/scroll-area.md) | `ScrollArea` | A scrolling region with a slim scrollbar and edges that fade. Also known as: scroll container, scrollbar. |
| [Select](references/components/select.md) | `Select`, `SelectTrigger`, `SelectValue`, `SelectContent`, `SelectItem`, `SelectGroup`, … | Pick one or several options from a dropdown list. Also known as: dropdown select, picker, multi select, multiple select. |
| [Separator](references/components/separator.md) | `Separator` | The hairline rule, the default way to group content. Also known as: divider, hr, rule. |
| [Sidebar](references/components/sidebar.md) | `Sidebar`, `SidebarGroup`, `SidebarGroupLabel`, `SidebarItem`, `SidebarSubmenu`, `SidebarProvider`, … | Side navigation, or a full app shell that collapses to icons and becomes a sheet on mobile. Also known as: app shell, side nav. |
| [Skeleton](references/components/skeleton.md) | `Skeleton` | Loading placeholders shaped like the content they stand in for. Also known as: placeholder, shimmer, loading placeholder. |
| [Slider](references/components/slider.md) | `Slider` | Drag to pick a value or a range along a track. Also known as: range, range slider. |
| [Sortable](references/components/sortable.md) | `Sortable`, `SortableList`, `SortableItem`, `SortableHandle`, `useSortable`, `useSortableItem`, … | Lists, rows and grids people reorder by dragging or with the keyboard. Also known as: sortable list, reorder, reorderable list, drag and drop, dnd, drag to reorder, sortable, drag handle, move between lists, sortable grid, reorder grid. |
| [Spinner](references/components/spinner.md) | `Spinner` | An accessible loading indicator, in eleven styles. Also known as: loader, loading, activity indicator, busy. |
| [Stat](references/components/stat.md) | `Stat`, `StatGroup`, `Sparkline` | One key figure with its label, change and an optional sparkline. Also known as: kpi, metric, figure, statistic, number, kpi row, sparkline, trend, delta, scorecard. |
| [Stepper](references/components/stepper.md) | `Stepper` | Shows where someone is in a flow of a few steps. Also known as: steps, step indicator, wizard steps, progress steps, multi-step, checkout steps, stepper form. |
| [Switch](references/components/switch.md) | `Switch` | An on/off setting that takes effect at once. Also known as: toggle switch, on off. |
| [Table](references/components/table.md) | `Table`, `TableHeader`, `TableBody`, `TableFooter`, `TableRow`, `TableHead`, … | Rows and columns of data, with dense, grouped, responsive and virtual modes. Also known as: grid, data list, row groups, responsive table, issue list, task list, container query table, virtual table, virtualized rows, large table. |
| [Tabs](references/components/tabs.md) | `Tabs`, `TabsList`, `TabsTab`, `TabsPanel` | Switch between related panels in the same place. Also known as: tab bar, segmented tabs. |
| [Tag](references/components/tag.md) | `Tag` | A small label for a status or a category. Also known as: chip, pill, label, status tag, category tag. |
| [Tags Input](references/components/tags-input.md) | `TagsInput` | A field where typed values become chips, like keywords or email addresses. Also known as: tag input, chips input, token field, keywords, labels input, email list, multi value input. |
| [Textarea](references/components/textarea.md) | `Textarea` | A multi-line text field for messages, notes and longer answers. Also known as: multiline input, text area, message field. |
| [Time Field](references/components/time-field.md) | `TimeField` | A field for a time of day, typed as hours and minutes. Also known as: time input, time picker, clock input, hour minute field, time of day. |
| [Timeline](references/components/timeline.md) | `Timeline`, `TimelineItem`, `TimelineTitle`, `TimelineTime`, `TimelineContent`, `TimelineComment`, … | Events in order, as an activity feed, a history or a changelog. Also known as: activity feed, activity log, history, audit log, changelog, release notes, milestones, events. |
| [Toast](references/components/toast.md) | `Toaster`, `toast`, `useToast` | Short status messages that pop up in the corner and go away. Also known as: sonner, notification, snackbar. |
| [Toggle](references/components/toggle.md) | `Toggle` | A button that stays pressed when on, like bold in a text editor. Also known as: toggle button, pressed button. |
| [Toggle Group](references/components/toggle-group.md) | `ToggleGroup`, `ToggleGroupItem` | A segmented control for picking one of a few options. Also known as: segmented control, button toggle group. |
| [Toolbar](references/components/toolbar.md) | `Toolbar`, `ToolbarButton`, `ToolbarGroup`, `ToolbarSeparator` | A dense row of command buttons, grouped by hairlines. Also known as: action bar, button bar. |
| [Tooltip](references/components/tooltip.md) | `TooltipProvider`, `Tooltip`, `TooltipTrigger`, `TooltipContent` | A short label shown on hover and focus. Also known as: hint, title. |
| [Tour](references/components/tour.md) | `Tour` | A guided product tour of steps pointing at parts of the page. Also known as: tour, product tour, onboarding tour, walkthrough, guided tour, coach marks, feature tour, spotlight, intro, hints, mascot, tippy, guide, speech bubble. |
| [Tree](references/components/tree.md) | `Tree` | A nested list that expands and collapses, like files and folders. Also known as: tree view, treeview, file tree, file explorer, nested list, outline, folder tree. |
| [Video Player](references/components/video-player.md) | `VideoPlayer` | Plays a video or a movie, with subtitles, audio tracks, quality and episodes. Also known as: video, video player, media player, player, html5 video, movie, movie player, clip, captions, subtitles, dub, audio track, audio language, quality, resolution, episodes, episode list, seasons. |

### Phone

| Component | Exports | Use it for |
| --- | --- | --- |
| [Action Sheet](references/components/action-sheet.md) | `ActionSheet`, `ActionSheetTrigger`, `ActionSheetContent`, `ActionSheetAction` | A few choices about one thing sliding up from the bottom of a phone screen — a title and message, the actions with at most one destructive, and a separate Cancel; swiped down to dismiss, and a small dialog on a desktop. Also known as: action sheet, bottom sheet menu, options sheet, share sheet, context actions, ios action sheet, more actions. |
| [App Bar](references/components/app-bar.md) | `AppBar`, `AppBarBack`, `AppBarAction`, `AppBarSearch` | The top bar of a phone screen — a back button, the title and trailing actions, sticky over what scrolls, with a large title that folds into the bar as the content scrolls and an optional search field under it. Also known as: top app bar, navigation bar, nav bar, large title, header bar, toolbar, mobile header, ios navigation bar. |
| [Bottom Nav](references/components/bottom-nav.md) | `BottomNav`, `BottomNavItem`, `BottomNavAction` | The tab bar of three to five destinations at the bottom of a phone screen. Also known as: bottom navigation, tab bar, bottom tabs, mobile nav, navigation bar, app bar. |
| [Pull to Refresh](references/components/pull-to-refresh.md) | `PullToRefresh` | A scrolling list that refreshes when pulled down past its top — the list follows the finger with growing resistance, an arc fills to the threshold, and the zon Spinner turns until onRefresh settles; with a Refresh button for the keyboard and screen readers. Also known as: pull to refresh, pull down to refresh, refresh control, swipe to refresh, reload list, ptr. |
| [Swipe Actions](references/components/swipe-actions.md) | `SwipeActions` | A list row that slides aside under the finger to show its actions — Archive and Delete at the end, Unread at the start — opened by a swipe, a side's single action run by a full one, springing back otherwise; every action also in a menu button for the keyboard, screen readers and a mouse. Also known as: swipe to delete, swipe actions, row swipe, swipeable row, swipe to archive, leading actions, trailing actions, slide actions, list item actions. |

### Patterns

| Component | Exports | Use it for |
| --- | --- | --- |
| [Feature List](references/components/feature-list.md) | `FeatureList`, `FeatureItem`, `FeatureFigure`, `FeatureCalloutList`, `FeatureCallout` | Features, steps and specifications drawn like a sheet on the drawing board, in five layouts — a ruled grid, a framed bento with dotted stages, rows with large figures on the blueprint grid, a numbered list and a label · description list. Also known as: features, feature grid, bento, bento grid, steps, how it works, alternating rows, zigzag, specifications, what's included. |
| [Quote](references/components/quote.md) | `Quote` | A quote card with an attribution and an optional logo, for real quotes only. Also known as: testimonial, blockquote. |
| [Site header](references/components/site-header.md) | `SiteHeader` | The sticky top bar of a site — your logo, links, dropdowns and actions, with actions that stay in the bar on phones. Also known as: navbar, top bar, header. |

### AI

| Component | Exports | Use it for |
| --- | --- | --- |
| [Conversation](references/components/conversation.md) | `Conversation`, `ConversationContent`, `ConversationScrollButton` | The scrolling log of an AI chat that follows the reply as it streams in. Also known as: chat log, message list, chat thread, stick to bottom. |
| [Message](references/components/message.md) | `Message`, `MessageAvatar`, `MessageContent`, `MessageText`, `MessageActions`, `MessageAction`, … | One turn in an AI conversation, with actions to copy, retry or rate it. Also known as: chat message, chat bubble, turn. |
| [Prompt Input](references/components/prompt-input.md) | `PromptInput`, `PromptInputHeader`, `PromptInputAttachment`, `PromptInputAttachButton`, `PromptInputTextarea`, `PromptInputToolbar`, … | The prompt bar of an AI chat, with attachments, tools and a send button. Also known as: prompt bar, chat input, composer, ai input, message box, file upload, paste screenshot. |
| [Reasoning](references/components/reasoning.md) | `Reasoning`, `ReasoningTrigger`, `ReasoningContent` | The model's thinking, shown while it runs and folded away when it is done. Also known as: thinking, chain of thought, reasoning trace, thought. |
| [Response](references/components/response.md) | `Response` | An AI reply rendered from markdown, written out smoothly as it streams. Also known as: markdown, streaming text, ai response, assistant message, rich text. |
| [Sources](references/components/sources.md) | `Sources`, `SourcesTrigger`, `SourcesContent`, `Source` | The pages an AI answer drew on, as a folded list of links. Also known as: citations, references, links, grounding. |
| [Suggestions](references/components/suggestions.md) | `Suggestions`, `Suggestion` | Prompts to start from or follow up with in an AI chat. Also known as: prompt suggestions, quick replies, starters, follow-ups. |
| [Tool Call](references/components/tool-call.md) | `ToolCall`, `ToolCallInput`, `ToolCallOutput` | A tool the AI model used, with its status, parameters and result. Also known as: function call, tool use, tool invocation, agent step, action. |

### Illustrations

| Component | Exports | Use it for |
| --- | --- | --- |
| [AsciiField](references/components/ascii-field.md) | `AsciiField` | A hero backdrop of flickering mono characters that brighten near the pointer. |
| [Drawing](references/components/drawing.md) | `DrawingHorizon`, `DrawingEclipse`, `DrawingCrescent`, `DrawingNibStudy`, `DrawingElevationGuides`, `DrawingBracketConstruction` | The light-table drawings one component each, from @zonsh/ui/drawing — the horizon under a footer without the whole illustration library in the build. Also known as: horizon, footer horizon, eclipse, crescent, single illustration, light illustration, tree-shaking. |
| [Illustrations](references/components/illustration.md) | `Illustration`, `illustrations`, `illustrationKinds`, `SpecSheet`, `SpecSheetGrid` | The library of isometric figures, drawings and editorial images, by name. Also known as: illustration library, isometric, iso objects, spot illustration, drawings, spec sheet, light table, editorial illustration, line art, eclipse, horizon, moon, svg assets. |
| [Tippy](references/components/tippy.md) | `Tippy`, `TippyGuide`, `tippyMoves` | Tippy, zon.sh's pixel mascot, with moves and a speech bubble to guide a tour. Also known as: mascot, character, sprite, pixel art, tippy, guide, companion, onboarding mascot, speech bubble. |

### Blocks

| Component | Exports | Use it for |
| --- | --- | --- |
| [Chat](references/components/chat.md) |  | A complete AI chat screen with history, streaming replies, tool calls and a prompt bar. Also known as: ai chat, assistant, chatbot, copilot, chat interface, chat history, conversation list. |
| [Contact form](references/components/contact-form.md) |  | A "Send us a message" section with a validated form and a confirmation. Also known as: contact, contact us, get in touch, support form, feedback form. |
| [CRM](references/components/crm.md) |  | A small CRM workspace with deals by stage and the selected deal's details. Also known as: customer relationship, crm, pipeline, deals, contacts, sales, leads. |
| [Dashboard](references/components/dashboard.md) |  | An overview dashboard with key figures, a chart, top products and recent orders. Also known as: admin dashboard, analytics, overview page, operations dashboard, kpi row, sparkline, top products, account menu, app overview. |
| [Inbox](references/components/inbox.md) |  | A mail inbox on a phone built from the Phone parts — a large title and search that fold into the AppBar, rows that swipe to archive, delete or mark as read, a pull that fetches new mail, an action sheet from each row's "…" and the bottom nav. Also known as: inbox, mail, email, mobile app, phone screen, message list, swipe to delete, pull to refresh, action sheet, ios app. |
| [Kanban](references/components/kanban.md) |  | Deals as a board of stage columns, with cards you drag between them. Also known as: kanban, board, kanban board, pipeline board, drag and drop, sortable, columns, trello, task board. |
| [Onboarding](references/components/onboarding.md) |  | A four-step workspace setup flow with validation, a review and a confirmation. Also known as: onboarding, setup, workspace setup, wizard, multi-step form, stepper form, get started, first run, invite team. |
| [Pricing](references/components/pricing.md) |  | A pricing section — a monthly or yearly toggle with the saving computed from the prices, three plans as cards or hairline columns whose parts line up across them, large mono prices that roll when the period changes, the recommended plan set apart by its ground and the one primary, and a comparison table. Also known as: pricing, pricing page, pricing table, plans, plan comparison, billing period, monthly yearly, subscription, tiers. |
| [Settings](references/components/settings.md) |  | An account and workspace settings page with profile, members, notifications and security. Also known as: account settings, preferences, profile page, user settings, workspace settings, settings page, members, roles, security settings, sessions, two-factor. |
| [Shop](references/components/shop.md) |  | A small editorial shop — a product grid of photos in 20px frames with names in Licht and prices in mono, a product page with a gallery that opens in the Lightbox, glaze swatches, sizes, quantity and a details accordion, a cart drawer with photo lines, a free-delivery track and a pinned total, and a one-page checkout with the order beside the form, delivery or pickup, a sticky total on a phone, a pending submit and a confirmation, all on sample products and prices computed in minor units. Also known as: shop, store, online shop, e-commerce, ecommerce, product card, product grid, product page, product detail, product gallery, product photos, variant picker, colour swatches, cart, shopping cart, basket, cart drawer, line items, free delivery, checkout, order summary, order form, delivery or pickup, order confirmation. |
| [Sign in and sign up](references/components/sign-in.md) |  | Sign in and sign up forms with Google, GitHub and Apple, or an email that continues to a one-time code. Also known as: login, log in, sign in form, authentication, auth, otp login, two-step sign in, verification code, magic code, signup, sign up, sign up form, register, registration, create account, new account, join, email verification, verify email, cardless form, social sign in, sign in with google, oauth, mascot sign in. |

### Tools

| Component | Exports | Use it for |
| --- | --- | --- |
| [Theme editor](references/components/theme-editor.md) | `themeFromPreset`, `themePresetFromColor`, `decodeThemePreset`, `encodeThemePreset`, `normalizeThemePreset`, `themePalette`, … | Build a zon theme from three colours, preview it on an app and share it as a short preset code. Also known as: theme generator, theme builder, colour editor, color picker, palette generator, custom colours, custom theme, control height, border radius, corners, density, theming, design tokens, brand colours, export theme, theme json, theme.json, theme file, preset code, theme code, theme preset, seed colour, shuffle. |

## References

- `references/brand.md` — the full zon brand guide (identity, colour, type, components, voice).
- `references/tokens.md` — every token and material utility, with values for both themes.
- `references/authoring.md` — how library components are built and documented.
- `references/motion.md` — when something should move, and how: the curves, durations and reduced motion.
- `references/marketing.md` — landing pages, marketing sites, waitlists, shops and product pages: hero variants, section patterns, footer patterns, with code.
- `references/recipes.md` — task-shaped recipes with complete code: a form with server validation, a filtered table with the URL as state, settings with save state, a KPI row, confirm before delete, async combobox search, a command palette, a brand theme, a dense app shell, toasts for async work, file uploads with progress, a streaming AI chat, a Kanban board, a room booking scheduler.
- `references/components/*.md` — one file per component.
