# File Drop

```tsx
import { FileDrop, FileDropItem } from "@zonsh/ui";
import * as React from "react";

/** Files kept with a key, so the same name can be added twice. */
type Added = { id: number; file: File };

function useFiles() {
  const [files, setFiles] = React.useState<Added[]>([]);
  const next = React.useRef(1);
  return {
    files,
    add: (list: File[]) =>
      setFiles((current) => [...current, ...list.map((file) => ({ id: next.current++, file }))]),
    remove: (id: number) => setFiles((current) => current.filter((f) => f.id !== id)),
    replace: (list: File[]) => setFiles(list.slice(0, 1).map((file) => ({ id: next.current++, file }))),
  };
}

export function Basic() {
  const { files, add, remove } = useFiles();
  return (
    <div className="flex w-full max-w-xl flex-col gap-3">
      <FileDrop onFiles={add} aria-label="Add files to the project" />
      {files.length > 0 && (
        <ul aria-label="Added files" className="m-0 flex list-none flex-col gap-2 p-0">
          {files.map((f) => (
            <li key={f.id}>
              <FileDropItem file={f.file} onRemove={() => remove(f.id)} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
```

A place to add files three ways: **drop** them, **click** (or Enter / Space) to open the file picker, or **paste** with ⌘V / Ctrl+V while it is focused or under the pointer — a clipboard screenshot arrives as an image. It leaves the paste alone while a text field elsewhere has focus or something else has taken it. The hint shows the paste keys for the device as `Kbd`, and "or tap to choose" on touch-only devices. A recessed field with a dashed edge and a raised upload well; while files are over it, the edge takes the focus colour and the well lifts.

`accept`, `maxSize` and `multiple` apply to all three. What passes goes to `onFiles`, the rest to `onReject` with a reason. The zone keeps no list: hold the files in state and show each with `FileDropItem` (thumbnail or icon, name, mono size, remove button).

## Usage

```tsx
import { FileDrop, FileDropItem } from "@zonsh/ui";

const [files, setFiles] = React.useState<File[]>([]);

<FileDrop aria-label="Add files" onFiles={(added) => setFiles((f) => [...f, ...added])} />;
{
  files.map((file, i) => (
    <FileDropItem key={i} file={file} onRemove={() => setFiles((f) => f.filter((_, j) => j !== i))} />
  ));
}
```

The props you'll reach for: `onFiles`, `accept` and `maxSize` (with `onReject`).

## When to use

- Attachments to a message, photos to a product, documents to a project.
- One file, like a CV: `multiple={false}`.
- Not inside a chat prompt — `PromptInput` takes pasted and dropped files itself, with `PromptInputAttachButton` for the picker.

## Examples

### Type and size limits

`accept` takes what a file input takes (`.pdf`, `image/png`, `image/*`), `maxSize` bytes. Say what is accepted in `hint`; turn `onReject`'s reasons into a sentence.

```tsx
import { FileDrop, FileDropItem, type FileDropRejection } from "@zonsh/ui";
import * as React from "react";

// Added, useFiles: as in the first example on this page that uses them.

const reasons: Record<FileDropRejection["reason"], string> = {
  type: "is not a PNG, JPG or WebP image",
  size: "is larger than 5 MB",
  count: "is one too many",
};

export function Images() {
  const { files, add, remove } = useFiles();
  const [rejected, setRejected] = React.useState<FileDropRejection[]>([]);
  return (
    <div className="flex w-full max-w-xl flex-col gap-3">
      <FileDrop
        aria-label="Add product photos"
        accept="image/png,image/jpeg,image/webp"
        maxSize={5 * 1024 * 1024}
        title="Drop product photos here"
        hint="PNG, JPG or WebP · up to 5 MB each"
        onFiles={(list) => {
          setRejected([]);
          add(list);
        }}
        onReject={setRejected}
      />
      {rejected.length > 0 && (
        <p role="alert" className="m-0 text-[13px] text-destructive">
          {rejected.map((r) => `${r.file.name} ${reasons[r.reason]}`).join(". ")}.
        </p>
      )}
      {files.length > 0 && (
        <ul aria-label="Product photos" className="m-0 grid list-none grid-cols-1 gap-2 p-0 @md:grid-cols-2">
          {files.map((f) => (
            <li key={f.id}>
              <FileDropItem file={f.file} onRemove={() => remove(f.id)} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
```

### One file

Once chosen, show the file where the zone was, with a way to remove it and choose again.

```tsx
import { FileDrop, FileDropItem } from "@zonsh/ui";
import * as React from "react";

// Added, useFiles: as in the first example on this page that uses them.

export function Single() {
  const { files, replace, remove } = useFiles();
  const current = files[0];
  return (
    <div className="flex w-full max-w-md flex-col gap-3">
      {current ? (
        <FileDropItem file={current.file} onRemove={() => remove(current.id)} />
      ) : (
        <FileDrop
          aria-label="Add the course syllabus"
          accept=".pdf"
          multiple={false}
          title="Drop the syllabus here"
          hint="One PDF"
          onFiles={replace}
          className="min-h-32"
        />
      )}
    </div>
  );
}
```

### States

In a `Field`, `invalid` gives the red edge and `FieldError` says what to add; `disabled` dims it, leaves the tab order and ignores drops, clicks and pastes.

```tsx
import { Field, FieldDescription, FieldError, FieldLabel, FileDrop } from "@zonsh/ui";

export function States() {
  return (
    <div className="flex w-full max-w-xl flex-col gap-6">
      <Field invalid>
        <FieldLabel>Proof of address</FieldLabel>
        <FileDrop
          onFiles={() => {}}
          accept=".pdf,image/*"
          title="Drop the document here"
          hint="PDF or photo"
        />
        <FieldError match>Add a utility bill or bank statement from the last three months.</FieldError>
      </Field>
      <Field disabled>
        <FieldLabel>Attachments</FieldLabel>
        <FileDrop onFiles={() => {}} />
        <FieldDescription>This ticket is closed. Reopen it to add files.</FieldDescription>
      </Field>
    </div>
  );
}
```

## Props

| Prop          | Type                                                                  | Default                                                                                                |
| ------------- | --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `onFiles`     | `(files: File[]) => void` — the files taken                           | required                                                                                               |
| `onReject`    | `(rejected: { file, reason: "type" \| "size" \| "count" }[]) => void` | —                                                                                                      |
| `accept`      | `string` — as on a file input                                         | any file                                                                                               |
| `multiple`    | `boolean`                                                             | `true`                                                                                                 |
| `maxSize`     | `number` — bytes                                                      | —                                                                                                      |
| `disabled`    | `boolean`                                                             | `false`                                                                                                |
| `title`       | `ReactNode`                                                           | "Drop files here"                                                                                      |
| `description` | `ReactNode`                                                           | "or click to choose — paste with Ctrl V" (⌘ V on Apple devices; "or tap to choose" on touch-only ones) |
| `hint`        | `ReactNode` — a mono line: what is accepted                           | —                                                                                                      |
| `children`    | `ReactNode` — replaces the content                                    | —                                                                                                      |

In a `Field` the zone is the control: labelled, described and `aria-invalid` from the field. It adds nothing to form data: append the files from state when you send (see [Server actions](./form.md#server-actions)).

`FileDropItem` takes `file`, `onRemove` and `labels` (`{ remove?: (name) => string }`, default `Remove <name>`), and forwards the rest to its `Item`. `formatFileSize(bytes, locale?)` writes a size as the item does: 840 B, 12 KB, 3.4 MB (3,4 MB in German).

Data attributes: `data-slot="file-drop"` with `data-dragging` while files are over it, `data-disabled` and `data-invalid`; `file-drop-input`, `file-drop-icon`, `file-drop-title`, `file-drop-description`, `file-drop-hint`, `file-drop-item`.

`labels` (`Partial<FileDropMessages>`: `title`, `clickOrPaste`, `tap`, `hint`, `remove`) renames the default text and FileDropItem's remove button; a `LocaleProvider` sets them for every FileDrop (`messages.fileDrop`), and FileDropItem formats sizes in the provider's locale.

## Brand rules

- **Do** keep all three ways; most people click or paste.
- **Do** say what is accepted in the `hint`, in plain words.
- **Don't** colour the zone. The dashed edge and the lift invite; red is for a rejected file, in text.
- **Don't** fill the zone with an illustration.

## Accessibility

- The zone is a button, named by `aria-label` ("Add product photos") or a `FieldLabel`, with its visible text after, so voice control reaches it by any word on it. The hint describes it.
- Say in text why a file was not taken, with `role="alert"` so it is announced.
- Every `FileDropItem`'s remove button is named after its file.

### Keyboard

| Key           | What it does                                              |
| ------------- | --------------------------------------------------------- |
| Tab           | Moves to the zone                                         |
| Enter / Space | Opens the file picker                                     |
| ⌘V / Ctrl+V   | Adds the files on the clipboard, while the zone has focus |

Each `FileDropItem`'s remove button is its own Tab stop, pressed with Enter or Space.

---

- Import: `import { FileDrop, FileDropItem, formatFileSize } from "@zonsh/ui"`
- Source: `packages/ui/src/components/file-drop.tsx`
