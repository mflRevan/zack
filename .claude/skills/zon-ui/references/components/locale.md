# Locale

```tsx
import { Button, CopyButton, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Field, FieldLabel, LocaleProvider, NumberField, Pagination } from "@zonsh/ui";
import { de } from "@zonsh/ui/messages/de";
import * as React from "react";

function Pages() {
  const [page, setPage] = React.useState(3);
  return <Pagination page={page} pageCount={9} onPageChange={setPage} />;
}

/** A dialog whose close button is named "Schließen", and a copy button that answers "Kopiert". */
function Invoice() {
  return (
    <Dialog>
      <DialogTrigger render={<Button variant="secondary" />}>Rechnung ansehen</DialogTrigger>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Rechnung RE-2026-0417</DialogTitle>
          <DialogDescription>
            Fällig am 15. November. Der Link führt direkt zur Rechnung, etwa für die Buchhaltung.
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <DialogClose render={<Button variant="secondary" />}>Fertig</DialogClose>
          <CopyButton value="https://example.com/rechnungen/RE-2026-0417" size="default">
            Link kopieren
          </CopyButton>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

export function German() {
  return (
    <LocaleProvider locale="de-DE" messages={de}>
      <div lang="de" className="flex w-full flex-col items-center gap-6">
        <Pages />
        <Field className="w-full max-w-xs">
          <FieldLabel>Betrag</FieldLabel>
          <NumberField defaultValue={1284.5} step={0.5} format={{ style: "currency", currency: "EUR" }} />
        </Field>
        <Invoice />
      </div>
    </LocaleProvider>
  );
}
```

Every component's built-in text — "Previous page", "Copied", the names screen readers announce — is English by default. `LocaleProvider` replaces it for everything inside, and sets the locale for numbers, dates and times. A component's own `labels` prop still wins.

## Usage

```tsx
import { LocaleProvider, Toaster } from "@zonsh/ui";
import { de } from "@zonsh/ui/messages/de";

<LocaleProvider locale="de-DE" messages={de}>
  <App />
  <Toaster />
</LocaleProvider>;
```

Set `locale` (a BCP 47 tag) and `messages` (a pack, or a partial object), and put everything that shows text inside — the `Toaster` too. To change a few words of a pack, spread it:

```tsx
const messages = { ...de, pagination: { ...de.pagination, nav: "Ergebnisseiten" } };
```

Or give only what you translate; anything missing stays English.

```tsx
<LocaleProvider
  locale="de-DE"
  messages={{
    pagination: {
      nav: "Seiten",
      previous: "Vorherige Seite",
      next: "Nächste Seite",
      page: (n) => `Seite ${n}`,
    },
  }}
>
  <App />
</LocaleProvider>
```

## When to use

- An app in another language: wrap the root once.
- A region in another language (a translated preview): wrap just that region; nested providers merge into the outer one.
- One component needing other words ("Next result"): its `labels` prop, not a provider.

## Message packs

A pack is every component's text in one language, typed as the full `LocaleMessages`. The library ships German:

| Pack   | Import                                       | Locale    |
| ------ | -------------------------------------------- | --------- |
| German | `import { de } from "@zonsh/ui/messages/de"` | `"de-DE"` |

It is neutral interface German, as in macOS and Google: infinitives and nouns ("Kopieren", "Vorherige Seite"), never "Sie" or "du". Packs are plain data, importable on the server.

For another language, type your own object as `LocaleMessages`; the typecheck fails while a key is missing:

```ts
import type { LocaleMessages } from "@zonsh/ui";

export const nl: LocaleMessages = {
  pagination: {
    nav: "Paginering",
    previous: "Vorige pagina",
    next: "Volgende pagina",
    page: (n) => `Pagina ${n}`,
  },
  // … every other namespace
};
```

## Examples

### Nested regions

An inner provider switches one region of a German page to French.

```tsx
import { LocaleProvider, Pagination, useLocale, type PartialLocaleMessages } from "@zonsh/ui";
import { de } from "@zonsh/ui/messages/de";
import * as React from "react";

// Pages: as in the first example on this page that uses them.

const french: PartialLocaleMessages = {
  pagination: {
    nav: "Pages",
    previous: "Page précédente",
    next: "Page suivante",
    page: (page) => `Page ${page}`,
  },
};

/** Formats with the provider's locale — the same as the components inside it. */
function Total() {
  const locale = useLocale();
  return (
    <p className="font-mono text-[13px] text-muted-foreground tabular-nums">
      {new Intl.NumberFormat(locale, { style: "currency", currency: "EUR" }).format(1284.5)}
    </p>
  );
}

export function Nested() {
  return (
    <LocaleProvider locale="de-DE" messages={de}>
      <div lang="de" className="flex flex-col items-center gap-6">
        <Pages />
        <LocaleProvider locale="fr-FR" messages={french}>
          <div lang="fr" className="flex flex-col items-center gap-4">
            <Pages />
            <Total />
          </div>
        </LocaleProvider>
      </div>
    </LocaleProvider>
  );
}
```

## Namespaces

One entry per component (or family), in camelCase; each has an exported `…Messages` interface documenting the English defaults.

| Namespace        | Interface                | Used by                                                   |
| ---------------- | ------------------------ | --------------------------------------------------------- |
| `bottomNav`      | `BottomNavMessages`      | BottomNav, BottomNavItem                                  |
| `breadcrumb`     | `BreadcrumbMessages`     | Breadcrumb                                                |
| `carousel`       | `CarouselMessages`       | Carousel and its parts                                    |
| `codeBlock`      | `CodeBlockMessages`      | CodeBlock (its confirmation comes from `copyButton`)      |
| `colorPicker`    | `ColorPickerMessages`    | ColorPicker, ColorPickerPanel                             |
| `combobox`       | `ComboboxMessages`       | ComboboxInput, ComboboxChip                               |
| `command`        | `CommandMessages`        | CommandDialog, CommandInput, CommandFooter                |
| `conversation`   | `ConversationMessages`   | ConversationScrollButton                                  |
| `copyButton`     | `CopyButtonMessages`     | CopyButton                                                |
| `dataTable`      | `DataTableMessages`      | DataTable                                                 |
| `datePicker`     | `DatePickerMessages`     | DatePicker, DateRangePicker                               |
| `dateTimePicker` | `DateTimePickerMessages` | DateTimePicker                                            |
| `dialog`         | `DialogMessages`         | DialogContent                                             |
| `drawer`         | `DrawerMessages`         | DrawerContent                                             |
| `fileDrop`       | `FileDropMessages`       | FileDrop, FileDropItem                                    |
| `filterBar`      | `FilterBarMessages`      | FilterBar                                                 |
| `graph`          | `GraphMessages`          | Graph                                                     |
| `inputGroup`     | `InputGroupMessages`     | InputGroupPasswordToggle, InputGroupClearButton           |
| `kbd`            | `KbdMessages`            | KbdShortcut, MenuShortcut, FileDrop — key names off Apple |
| `lightbox`       | `LightboxMessages`       | Lightbox                                                  |
| `markdownEditor` | `MarkdownEditorMessages` | MarkdownEditor                                            |
| `mentions`       | `MentionsMessages`       | Mentions                                                  |
| `moneyInput`     | `MoneyInputMessages`     | MoneyInput                                                |
| `numberField`    | `NumberFieldMessages`    | NumberField                                               |
| `otpField`       | `OtpFieldMessages`       | OtpField                                                  |
| `pagination`     | `PaginationMessages`     | Pagination                                                |
| `pdfViewer`      | `PdfViewerMessages`      | PdfViewer, PdfPreview                                     |
| `phoneInput`     | `PhoneInputMessages`     | PhoneInput                                                |
| `promptInput`    | `PromptInputMessages`    | PromptInputTextarea, …AttachButton, …Attachment, …Submit  |
| `rating`         | `RatingMessages`         | Rating                                                    |
| `reasoning`      | `ReasoningMessages`      | ReasoningTrigger                                          |
| `resizable`      | `ResizableMessages`      | ResizableHandle                                           |
| `response`       | `ResponseMessages`       | Response (task list boxes)                                |
| `sidebar`        | `SidebarMessages`        | Sidebar, SidebarTrigger, SidebarRail                      |
| `siteHeader`     | `SiteHeaderMessages`     | SiteHeader                                                |
| `sortable`       | `SortableMessages`       | Sortable and its parts                                    |
| `sources`        | `SourcesMessages`        | SourcesTrigger, Source                                    |
| `spinner`        | `SpinnerMessages`        | Spinner                                                   |
| `stat`           | `StatMessages`           | Stat                                                      |
| `stepper`        | `StepperMessages`        | Stepper                                                   |
| `tagsInput`      | `TagsInputMessages`      | TagsInput                                                 |
| `theme`          | `ThemeMessages`          | ThemeToggle                                               |
| `timeField`      | `TimeFieldMessages`      | TimeField                                                 |
| `timeline`       | `TimelineMessages`       | TimelineChange                                            |
| `toast`          | `ToastMessages`          | Toaster                                                   |
| `toolCall`       | `ToolCallMessages`       | ToolCall, ToolCallInput, ToolCallOutput                   |
| `tour`           | `TourMessages`           | Tour                                                      |
| `videoPlayer`    | `VideoPlayerMessages`    | VideoPlayer                                               |

The optional components' namespaces (`carousel`, `dataTable`, `datePicker`, `dateTimePicker`, `filterBar`, `graph`, `pdfViewer`, `resizable`) are typed once their entry (`@zonsh/ui/graph` and the like) is imported.

## Numbers and dates

The provider's `locale` is the default for everything that formats — NumberField, Slider, Progress and Meter values, TimeField, FilterBar chips, DataTable sorting, Chart tooltips, FileDropItem sizes — unless a component's own `locale` is set.

Calendar, DatePicker and DateRangePicker use date-fns locale objects, which the provider does not set. Pass one from `react-day-picker/locale` (it also translates the calendar's labels):

```tsx
import { de as calendarDe } from "react-day-picker/locale";

<LocaleProvider locale="de-DE" messages={de}>
  <DatePicker locale={calendarDe} />
</LocaleProvider>;
```

Keep both in one wrapper or constant so the language is set once.

## Props

| Prop       | Type              | Default                |
| ---------- | ----------------- | ---------------------- |
| `locale`   | `string`          | the browser's language |
| `messages` | `PartialLocaleMessages` | `{}` (English)         |
| `children` | `ReactNode`       | —                      |

Value-dependent strings are functions (`page: (n) => …`). Each namespace merges string by string: `labels` over the provider, the provider over the English defaults, an inner provider over an outer one.

`useLocale(): string | undefined` returns the nearest provider's locale, for your own `Intl` formatting. `useMessages(key, defaults, labels?)` resolves defaults, then provider, then `labels`; use it in your own components by extending `LocaleMessages`:

```ts
declare module "@zonsh/ui" {
  interface LocaleMessages {
    invoiceList: { empty: string };
  }
}
```

## Brand rules

- **Do** translate the whole message set of a component, including what only screen readers hear — a pack does.
- **Do** set `lang` on `<html>` (and on a region in another language) — the provider changes the text, not the document's language.
- **Don't** pass a new `messages` object on every render when it never changes; define it once outside the component.
- **Don't** mix forms of address: the pack never says "Sie" or "du", so keep your own text in the same neutral voice.

## Accessibility

- Icon button names, landmarks and live announcements come from the same messages, so a translated app is translated for screen readers too.
- Pair a right-to-left language with `DirectionProvider` and `dir="rtl"` — see Direction.

---

- Import: `import { LocaleProvider, useLocale, useMessages } from "@zonsh/ui"`
- Source: `packages/ui/src/components/locale.tsx`
