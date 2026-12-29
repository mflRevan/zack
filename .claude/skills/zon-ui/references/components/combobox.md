# Combobox

```tsx
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldLabel } from "@zonsh/ui";

interface Language {
  value: string;
  label: string;
}

const languages: Language[] = [
  { value: "en", label: "English" },
  { value: "fr", label: "French" },
  { value: "de", label: "German" },
  { value: "es", label: "Spanish" },
  { value: "it", label: "Italian" },
  { value: "pl", label: "Polish" },
  { value: "ja", label: "Japanese" },
  { value: "ko", label: "Korean" },
  { value: "zh", label: "Mandarin Chinese" },
  { value: "hi", label: "Hindi" },
  { value: "vi", label: "Vietnamese" },
  { value: "th", label: "Thai" },
  { value: "ar", label: "Arabic" },
  { value: "he", label: "Hebrew" },
  { value: "sw", label: "Swahili" },
  { value: "am", label: "Amharic" },
  { value: "yo", label: "Yoruba" },
];

export function Basic() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>Which language should the app use?</FieldLabel>
      <Combobox items={languages}>
        <ComboboxInput placeholder="Start typing, e.g. Japanese" />
        <ComboboxContent>
          <ComboboxEmpty>No language matches. Try a shorter name.</ComboboxEmpty>
          <ComboboxList>
            {(language: Language) => (
              <ComboboxItem key={language.value} value={language}>
                {language.label}
              </ComboboxItem>
            )}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </Field>
  );
}
```

A `Select` you can type into: a recessed 38px field (30px dense) with a round chevron and optional clear button, over a menu-material popup as wide as the field with 38px items. With `multiple`, choices become raised chips in the field.

## Usage

```tsx
import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxList,
  Field,
  FieldLabel,
} from "@zonsh/ui";

<Field>
  <FieldLabel>Which language should the app use?</FieldLabel>
  <Combobox items={languages}>
    <ComboboxInput placeholder="Start typing, e.g. Japanese" />
    <ComboboxContent>
      <ComboboxEmpty>No language matches. Try a shorter name.</ComboboxEmpty>
      <ComboboxList>
        {(language: Language) => (
          <ComboboxItem key={language.value} value={language}>
            {language.label}
          </ComboboxItem>
        )}
      </ComboboxList>
    </ComboboxContent>
  </Combobox>
</Field>;
```

`{ value, label }` items show their `label`; otherwise pass `itemToStringLabel`. The props you'll reach for: `items`, `multiple` and `onValueChange` (or `value`).

## When to use

- A fixed list of roughly 15 or more: languages, countries, team members.
- For a handful of options, use `Select`; for 2–5, `ToggleGroup`.
- Only listed values are accepted, so not for free-text search.
- A flat list past 200 options renders only those in view; the keyboard still reaches all. A grouped list renders all; past a few hundred, flatten it.

## Examples

### Grouped

Pass `{ value, items }[]` and render groups with `ComboboxGroup`, `ComboboxGroupLabel` and `ComboboxCollection`. `showClear` adds a clear button.

```tsx
import { Combobox, ComboboxCollection, ComboboxContent, ComboboxEmpty, ComboboxGroup, ComboboxGroupLabel, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldLabel } from "@zonsh/ui";

// Language, languages: as in the first example on this page that uses them.

interface LanguageGroup {
  value: string;
  items: Language[];
}

const groupedLanguages: LanguageGroup[] = [
  { value: "Europe", items: languages.slice(0, 6) },
  { value: "Asia", items: languages.slice(6, 12) },
  { value: "Africa and the Middle East", items: languages.slice(12, 17) },
];

export function Grouped() {
  return (
    <Field className="max-w-sm">
      <FieldLabel>Which language do you want to learn?</FieldLabel>
      <Combobox items={groupedLanguages}>
        <ComboboxInput placeholder="Search languages" showClear />
        <ComboboxContent>
          <ComboboxEmpty>No language matches. Try a shorter name.</ComboboxEmpty>
          <ComboboxList>
            {(group: LanguageGroup) => (
              <ComboboxGroup key={group.value} items={group.items}>
                <ComboboxGroupLabel>{group.value}</ComboboxGroupLabel>
                <ComboboxCollection>
                  {(language: Language) => (
                    <ComboboxItem key={language.value} value={language}>
                      {language.label}
                    </ComboboxItem>
                  )}
                </ComboboxCollection>
              </ComboboxGroup>
            )}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </Field>
  );
}
```

### Multiple

`ComboboxChips` replaces the field: a function child over the selected values, ending in a `ComboboxInput`.

```tsx
import { Combobox, ComboboxChip, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldDescription, FieldLabel } from "@zonsh/ui";

// Language, languages: as in the first example on this page that uses them.

export function Multiple() {
  return (
    <Field className="max-w-md">
      <FieldLabel>Languages you speak</FieldLabel>
      <Combobox items={languages} multiple defaultValue={[languages[3]!, languages[8]!]}>
        <ComboboxChips>
          {(value: Language[]) => (
            <>
              {value.map((language) => (
                <ComboboxChip key={language.value}>{language.label}</ComboboxChip>
              ))}
              <ComboboxInput placeholder={value.length > 0 ? "" : "Add a language"} />
            </>
          )}
        </ComboboxChips>
        <ComboboxContent>
          <ComboboxEmpty>No language matches. Try a shorter name.</ComboboxEmpty>
          <ComboboxList>
            {(language: Language) => (
              <ComboboxItem key={language.value} value={language}>
                {language.label}
              </ComboboxItem>
            )}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
      <FieldDescription>Backspace removes the last one.</FieldDescription>
    </Field>
  );
}
```

### Sizes

```tsx
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldLabel } from "@zonsh/ui";

// Language, languages: as in the first example on this page that uses them.

export function Sizes() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      <Field>
        <FieldLabel>Dense</FieldLabel>
        <Combobox items={languages}>
          <ComboboxInput size="sm" placeholder="Filter by language" />
          <ComboboxContent>
            <ComboboxEmpty>No language matches.</ComboboxEmpty>
            <ComboboxList>
              {(language: Language) => (
                <ComboboxItem key={language.value} value={language}>
                  {language.label}
                </ComboboxItem>
              )}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </Field>
      <Field>
        <FieldLabel>Default</FieldLabel>
        <Combobox items={languages}>
          <ComboboxInput placeholder="Filter by language" />
          <ComboboxContent>
            <ComboboxEmpty>No language matches.</ComboboxEmpty>
            <ComboboxList>
              {(language: Language) => (
                <ComboboxItem key={language.value} value={language}>
                  {language.label}
                </ComboboxItem>
              )}
            </ComboboxList>
          </ComboboxContent>
        </Combobox>
      </Field>
    </div>
  );
}
```

### Async

Pass `filter={null}` and the results as `items`; fetch in `onInputValueChange`. `ComboboxStatus` is a polite line above the list: with `loading`, a spinner and "Loading…" (or your words); before typing, a hint; then how many. Keep it mounted and change its text. Mark `ComboboxContent` `aria-busy` while loading, and keep the chosen item in `items` so the field can show it.

```tsx
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, ComboboxStatus, Field, FieldLabel } from "@zonsh/ui";
import * as React from "react";

interface Person {
  id: string;
  name: string;
  team: string;
}

/** A small staff directory standing in for a server. */
const directory: Person[] = [
  { id: "u1", name: "Amara Okafor", team: "Design" },
  { id: "u2", name: "Bastian Krüger", team: "Platform" },
  { id: "u3", name: "Chen Wei", team: "Mobile" },
  { id: "u4", name: "Dana Levi", team: "Research" },
  { id: "u5", name: "Elif Yılmaz", team: "Platform" },
  { id: "u6", name: "Farid Haddad", team: "Support" },
  { id: "u7", name: "Greta Lindqvist", team: "Design" },
  { id: "u8", name: "Hiro Tanaka", team: "Mobile" },
  { id: "u9", name: "Isabel Moreno", team: "Data" },
  { id: "u10", name: "Jonah Brooks", team: "Support" },
];

const SEARCH_LATENCY = 600;

/**
 * Results come from a server as you type: the status says it is searching (and screen readers hear
 * it), then how many it found; ComboboxEmpty says when no one matches. Here a timer stands in for
 * the request, and a newer query replaces the one still on its way.
 */
export function Async() {
  const [query, setQuery] = React.useState("");
  const [results, setResults] = React.useState<Person[]>([]);
  const [loading, setLoading] = React.useState(false);
  const [value, setValue] = React.useState<Person | null>(null);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  // The chosen person stays among the items, so the field can show them.
  const items = value && !results.some((person) => person.id === value.id) ? [...results, value] : results;
  const searched = query.trim();
  const found = !loading && searched !== "" && results.length > 0;

  return (
    <Field className="max-w-sm">
      <FieldLabel>Assign a reviewer</FieldLabel>
      <Combobox
        items={items}
        value={value}
        filter={null}
        itemToStringLabel={(person: Person) => person.name}
        isItemEqualToValue={(item: Person, current: Person) => item.id === current.id}
        onValueChange={(person: Person | null) => setValue(person)}
        onInputValueChange={(next, { reason }) => {
          setQuery(next);
          clearTimeout(timer.current);
          if (reason === "item-press") return;
          const words = next.trim().toLowerCase();
          if (!words) {
            setResults([]);
            setLoading(false);
            return;
          }
          setLoading(true);
          timer.current = setTimeout(() => {
            setResults(directory.filter((person) => person.name.toLowerCase().includes(words)));
            setLoading(false);
          }, SEARCH_LATENCY);
        }}
      >
        <ComboboxInput placeholder="Search by name" showClear />
        <ComboboxContent aria-busy={loading || undefined}>
          {/* Once results are in, the count is for screen readers only: the list shows them. */}
          <ComboboxStatus loading={loading} className={found ? "sr-only" : undefined}>
            {loading
              ? "Searching the directory…"
              : !searched
                ? "Type a name to search the directory."
                : found
                  ? `${results.length} ${results.length === 1 ? "person" : "people"} found`
                  : null}
          </ComboboxStatus>
          <ComboboxEmpty>
            {!loading && searched ? `No one called “${searched}”. Try a first name.` : null}
          </ComboboxEmpty>
          <ComboboxList>
            {(person: Person) => (
              <ComboboxItem key={person.id} value={person}>
                {person.name} <span className="text-muted-foreground">· {person.team}</span>
              </ComboboxItem>
            )}
          </ComboboxList>
        </ComboboxContent>
      </Combobox>
    </Field>
  );
}
```

### States

In a `Field`, `invalid` gives the red edge and `FieldError` says what to do; `disabled` dims it and leaves the tab order. `readOnly` drops the recess, chevron and clear button, and the list stays shut.

```tsx
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldDescription, FieldError, FieldLabel } from "@zonsh/ui";

// Language, languages: as in the first example on this page that uses them.

function LanguageField({
  placeholder,
  defaultValue,
  readOnly,
  disabled,
}: {
  placeholder?: string;
  defaultValue?: Language;
  readOnly?: boolean;
  disabled?: boolean;
}) {
  return (
    <Combobox items={languages} defaultValue={defaultValue} readOnly={readOnly} disabled={disabled}>
      <ComboboxInput placeholder={placeholder} showClear />
      <ComboboxContent>
        <ComboboxEmpty>No language matches. Try a shorter name.</ComboboxEmpty>
        <ComboboxList>
          {(language: Language) => (
            <ComboboxItem key={language.value} value={language}>
              {language.label}
            </ComboboxItem>
          )}
        </ComboboxList>
      </ComboboxContent>
    </Combobox>
  );
}

export function States() {
  return (
    <div className="flex w-full max-w-sm flex-col gap-4">
      <Field invalid>
        <FieldLabel>Invalid</FieldLabel>
        <LanguageField placeholder="Start typing, e.g. Japanese" />
        <FieldError match>Choose the language your course is taught in.</FieldError>
      </Field>
      <Field disabled>
        <FieldLabel>Disabled</FieldLabel>
        <LanguageField defaultValue={languages[2]} disabled />
      </Field>
      <Field>
        <FieldLabel>Read-only</FieldLabel>
        <LanguageField defaultValue={languages[1]} readOnly />
        <FieldDescription>Set by your workspace. Ask an owner to change it.</FieldDescription>
      </Field>
    </div>
  );
}
```

## Props

| Component         | Prop          | Type                                                         | Default            |
| ----------------- | ------------- | ------------------------------------------------------------ | ------------------ |
| `ComboboxInput`   | `size`        | `"sm" \| "default"`                                          | `"default"`        |
|                   | `showTrigger` | `boolean`                                                    | `true`             |
|                   | `showClear`   | `boolean`                                                    | `false`            |
|                   | `className`   | `string`: applies to the visible field                       | —                  |
| `ComboboxContent` | `positioner`  | Base UI `Positioner` props (`side`, `align`, `sideOffset` …) | `sideOffset: 6`    |
| `ComboboxChips`   | `children`    | `ReactNode \| (value: T[]) => ReactNode`                     | —                  |
| `ComboboxChip`    | `labels`      | `{ remove?: (label?) => string }`                            | `"Remove {label}"` |
| `ComboboxStatus`  | `loading`     | `boolean`: a spinner and "Loading…" (or its children)        | `false`            |
|                   | `labels`      | `{ loading?: string }`                                       | `"Loading…"`       |

`Combobox` is Base UI's `Combobox.Root` and takes `items`, `value`, `defaultValue`, `onValueChange`, `multiple`, `inputValue`, `onInputValueChange`, `filter`, `autoHighlight`, `limit`, `name`, `required`, `disabled` and `readOnly`. The field writes `data-disabled`, `data-readonly` and `data-invalid` (from a `Field`). Item data attributes: `data-highlighted`, `data-selected`, `data-disabled`.

`ComboboxInput` takes `labels` (`Partial<ComboboxMessages>`: `clear`, `showOptions`); chips read `remove`, `ComboboxStatus` reads `loading`. A `LocaleProvider` sets them all (`messages.combobox`).

## Brand rules

- **Do** write an empty state that says what to try next, not just "No results".
- **Do** keep items at 38px with 7px corners and the check at the end of the row. A long option wraps to two lines, then ends in "…".
- **Don't** give the popup a heavier shadow or another radius; it shares the menu material.
- **Don't** colour chips; they are raised secondary surfaces.

## Accessibility

- The input has `role="combobox"` and the list `role="listbox"`; the highlight is `aria-activedescendant`, so focus stays in the input.
- Each chip's remove button has a name.
- `ComboboxEmpty` and `ComboboxStatus` announce politely: "Searching…", then how many were found. The spinner is hidden; the words carry it.
- Label the input with `FieldLabel`. The trigger and clear buttons have their own accessible names.

### Keyboard

In the input:

| Key        | What it does                                                                                  |
| ---------- | --------------------------------------------------------------------------------------------- |
| ↓ / ↑      | Opens the list, then moves the highlight; it loops through the input at the ends              |
| Enter      | Picks the highlighted item; with none highlighted it closes the list and lets the form submit |
| Escape     | Closes the list; pressed again with the list closed, it clears the value and the text         |
| Home / End | Moves the caret to the start or end of the text                                               |
| Backspace  | With the input empty, removes the last chip (`multiple`)                                      |
| ←          | At the start of the input, moves focus to the last chip (swapped right to left)               |

On a chip:

| Key                | What it does                                                                                   |
| ------------------ | ---------------------------------------------------------------------------------------------- |
| ← / →              | Moves to the previous or next chip; past either end, back to the input (swapped right to left) |
| Backspace / Delete | Removes the chip                                                                               |
| ↓ / ↑              | Opens the list                                                                                 |
| Typing             | Returns to the input                                                                           |

---

- Import: `import { Combobox, ComboboxInput, ComboboxContent, ComboboxList, ComboboxItem, ComboboxEmpty, ComboboxGroup, ComboboxGroupLabel } from "@zonsh/ui"`
- Source: `packages/ui/src/components/combobox.tsx`
- Primitive: `@base-ui/react/combobox` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/combobox.md`)
