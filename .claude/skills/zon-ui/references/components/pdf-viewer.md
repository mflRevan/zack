# PDF Viewer

A PDF reader in the zon material. [pdf.js](https://mozilla.github.io/pdf.js/) draws pages on white paper with selectable, searchable text over them. A flat toolbar holds the page field, zoom, rotation and the file's actions; on wide containers a sidebar shows numbered thumbnails and, when the PDF has bookmarks, its outline. Contents entries jump to their page, web links open in a new tab, search floats over the pages and a mono page count shows while you scroll.

## Usage

PdfViewer has its own entry, `@zonsh/ui/pdf-viewer`, and needs the optional `pdfjs-dist`:

```bash
pnpm add pdfjs-dist
```

```tsx
import { PdfPreview, PdfViewer } from "@zonsh/ui/pdf-viewer";

<PdfViewer src="/files/contract.pdf" className="h-[40rem]" />

<PdfPreview src="/files/contract.pdf" title="Service agreement" />
```

The props you'll set: `src` (a URL, or bytes as `Uint8Array` / `ArrayBuffer`, compared by identity — keep them stable; a cross-origin URL needs CORS), `fileName` and `defaultZoom`. Give the viewer a height.

pdf.js (about 1 MB with its worker) loads only when the first viewer or preview mounts and parses in a module worker, which Vite, webpack 5 and Rollup build without setup; without module workers it runs on the main thread.

## When to use

- **`PdfViewer`** to read the document in place — a contract to sign, a paper to review, a manual beside its product.
- **`PdfPreview`** for a document among others — an attachment, a file in a list. It shows the first page and length, and opens the reader in a dialog.
- A plain link when people only download the file.
- Not for editing, filling forms or signing: the viewer only shows documents.

## Examples

### Preview

A 20px card with the first page, drawn once in view; clicking opens the reader in a dialog, with its close button at the end of the toolbar.

```tsx
import { PdfPreview } from "@zonsh/ui/pdf-viewer";

const BRIEF = `${import.meta.env.BASE_URL}files/project-brief.pdf`;

export function Preview() {
  return <PdfPreview src={BRIEF} fileName="project-brief.pdf" title="Room booking — project brief" />;
}
```

### Card, fit page

`variant="card"` gives the viewer 20px corners; `defaultZoom="fit-page"` shows whole pages and `defaultPage` opens at a given page.

```tsx
import { PdfViewer } from "@zonsh/ui/pdf-viewer";

// BRIEF: as in the first example on this page that uses them.

export function Card() {
  return (
    <PdfViewer
      src={BRIEF}
      fileName="project-brief.pdf"
      variant="card"
      defaultZoom="fit-page"
      defaultPage={4}
      className="h-[34rem]"
    />
  );
}
```

### Compact

As the container narrows, the page and zoom steppers, file name, print and thumbnail rail step out, then the file's actions wrap to a second row. Here the rail and print are off.

```tsx
import { PdfViewer } from "@zonsh/ui/pdf-viewer";

// BRIEF: as in the first example on this page that uses them.

export function Compact() {
  return (
    <div className="w-full max-w-md">
      <PdfViewer
        src={BRIEF}
        fileName="project-brief.pdf"
        thumbnails={false}
        print={false}
        className="h-[30rem]"
      />
    </div>
  );
}
```

### Load error

A missing, password-protected, empty or non-PDF file ends in an empty state that says which, with a link to download it.

```tsx
import { PdfViewer } from "@zonsh/ui/pdf-viewer";

export function Unavailable() {
  return <PdfViewer src={`${import.meta.env.BASE_URL}files/quarterly-report.pdf`} className="h-72" />;
}
```

## Props

### PdfViewer

| Prop                                           | Type                                                       | Default      |
| ---------------------------------------------- | ---------------------------------------------------------- | ------------ |
| `src`                                          | `string \| URL \| Uint8Array \| ArrayBuffer`               | —            |
| `fileName`                                     | `string` — downloads and the toolbar                       | from the URL |
| `variant`                                      | `"region" \| "card" \| "plain"`                            | `"region"`   |
| `defaultZoom`                                  | `"auto" \| "fit-width" \| "fit-page" \| number` (1 = 100%) | `"auto"`     |
| `defaultPage`                                  | `number`                                                   | `1`          |
| `onPageChange`                                 | `(page: number) => void`                                   | —            |
| `thumbnails` / `defaultThumbnailsOpen`         | `boolean`                                                  | `true`       |
| `search` / `download` / `print` / `fullscreen` | `boolean`                                                  | `true`       |
| `toolbarEnd`                                   | `ReactNode` — extra toolbar items at the end               | —            |

It forwards `div` props. Without a height from `className` it takes 80% of the screen, at most 736px.

### PdfPreview

| Prop          | Type                                         | Default         |
| ------------- | -------------------------------------------- | --------------- |
| `src`         | `string \| URL \| Uint8Array \| ArrayBuffer` | —               |
| `fileName`    | `string`                                     | from the URL    |
| `title`       | `ReactNode` — the name on the card           | the file name   |
| `description` | `ReactNode` — one line under it              | "PDF · n pages" |
| `viewer`      | `PdfViewerProps` for the reader that opens   | —               |

It forwards `button` props.

`labels` (`Partial<PdfViewerMessages>`) renames the toolbar, rail, search, error and the preview card's line, on both components; a `LocaleProvider` sets them for every viewer (`messages.pdfViewer`). Load failures are `error(reason)`, with `reason` a `PdfError`.

## Keyboard

| Keys                       | Does                                                                                                                   |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| ⌘F / Ctrl+F                | Search in the document                                                                                                 |
| Enter / Shift+Enter        | Next / previous match (in search)                                                                                      |
| Escape                     | One step back: drop a page number being typed, close search, leave full screen; then a dialog around the viewer closes |
| ⌘+ / ⌘− · Ctrl+ / Ctrl−    | Zoom in / out                                                                                                          |
| ⌘0 / Ctrl+0                | Automatic zoom (fit width, at most 125%)                                                                               |
| ⌘ / Ctrl + scroll, pinch   | Zoom around the page in view                                                                                           |
| Arrow keys, Page Up / Down | Scroll the pages (once they have focus)                                                                                |
| Tab (in the pages)         | Move through the document's links                                                                                      |

Shortcuts work while focus is inside the viewer, so the page's own ⌘F works elsewhere. They take ⌘ on a Mac and Ctrl elsewhere, like the browser's (a Mac's Ctrl+F still moves the caret in fields); wheel and pinch zoom take either.

## Brand rules

- **Do** keep pages white in both themes. They are paper; matches and the selection are ink on that paper, never a colour.
- **Do** keep one viewer per view, with a real height. A reader squeezed into 300px is a preview — use `PdfPreview`.
- **Do** name files the way people will recognise them: `fileName` is what lands in their downloads.
- **Don't** put a primary button in the toolbar. Its actions belong to the file; the view's primary ("Sign contract") sits outside the viewer.
- **Don't** describe a placeholder document as a real one.

## Accessibility

- The toolbar is a Base UI Toolbar: one Tab stop, arrow keys between controls, a tooltip and `aria-label` on every icon button. The page field reads "Page", then "of n pages".
- The zoom button names the level ("Zoom, 125%") and opens a menu of radio items; picking one by pointer, Enter or Space applies it, closes the menu and returns focus to the button.
- The page area is a focusable region named after the file and page in view, so it scrolls from the keyboard.
- Document links are real links: "Go to page 4" inside it; the address and "(opens in a new tab)" for web links.
- The outline is a list of buttons in a `nav` named "Outline"; the section being read is `aria-current`, and nested entries collapse with a labelled toggle. The sidebar's Pages / Outline switch is a tab list.
- The scrolling page count is `aria-hidden`; the page field says the same.
- Page text is real text in the accessibility tree (pdf.js's text layer). Scanned documents without text have nothing to read; describe them next to the viewer.
- The search count is a polite live region ("2 / 7", "No matches").
- When a PDF can't open, the empty state says why in words and offers the download; the toolbar shows only the file name.

---

- Import: `import { PdfViewer, PdfPreview } from "@zonsh/ui/pdf-viewer"`
- Source: `packages/ui/src/components/pdf-viewer.tsx`
