# Empty

```tsx
import { Button, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle } from "@zonsh/ui";
import { FolderIcon, PlusIcon } from "lucide-react";

export function Basic() {
  return (
    <Empty>
      <EmptyMedia>
        <FolderIcon />
      </EmptyMedia>
      <EmptyTitle>No projects yet</EmptyTitle>
      <EmptyDescription>
        A project keeps the pages, files and notes for one piece of work together. Start from scratch or from
        a template.
      </EmptyDescription>
      <EmptyActions>
        <Button>
          <PlusIcon />
          Create project
        </Button>
        <Button variant="secondary">Browse templates</Button>
      </EmptyActions>
    </Empty>
  );
}
```

What a list, search or dashboard shows before there is anything in it: a raised icon well (or an illustration), a Licht title, a sentence on what belongs here and the action that puts it there. It has no box of its own — it fills whatever would hold the content.

## Usage

```tsx
import { Button, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle } from "@zonsh/ui";
import { FolderIcon } from "lucide-react";

<Empty>
  <EmptyMedia>
    <FolderIcon />
  </EmptyMedia>
  <EmptyTitle>No projects yet</EmptyTitle>
  <EmptyDescription>Start from scratch or from a template.</EmptyDescription>
  <EmptyActions>
    <Button>Create project</Button>
  </EmptyActions>
</Empty>;
```

The props you'll reach for: `EmptyMedia.variant`, `EmptyTitle.render` (the heading level), and the parts themselves.

## When to use

- A list with no rows yet — say what will appear and offer the action that creates the first.
- A search with no results — repeat the query and offer to clear it.
- A dashboard before its first sync — an illustration and the setup step.
- Not for a failed load inside a page: use a destructive `Alert` with a retry. A whole page that can't be shown is an empty state (see Error page).
- Not for loading: use `Skeleton`.

## Examples

### No results

Repeat the query and offer a `ghost` action to clear it.

```tsx
import { Button, Card, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Input } from "@zonsh/ui";
import { SearchIcon, SearchXIcon } from "lucide-react";
import * as React from "react";

export function NoResults() {
  const [query, setQuery] = React.useState("Lisboa 2019");
  return (
    <Card className="max-w-2xl gap-0 [--card-padding:0]">
      <div className="border-b border-field-edge p-4">
        <div className="relative">
          <SearchIcon className="pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            aria-label="Search photos"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            className="ps-9"
          />
        </div>
      </div>
      <Empty>
        <EmptyMedia>
          <SearchXIcon />
        </EmptyMedia>
        <EmptyTitle>No photos match “{query || "…"}”</EmptyTitle>
        <EmptyDescription>Check the spelling, or search by place, person or date instead.</EmptyDescription>
        <EmptyActions>
          <Button variant="ghost" onClick={() => setQuery("")}>
            Clear search
          </Button>
        </EmptyActions>
      </Empty>
    </Card>
  );
}
```

### With illustration

`EmptyMedia variant="illustration"` is a bare slot up to 220px wide for an `<Illustration>` from the library. Here it sits in a region (`Card variant="region"`).

```tsx
import { Button, Card, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle } from "@zonsh/ui";
import { Illustration } from "@zonsh/ui/illustration";

export function WithIllustration() {
  return (
    <Card variant="region" className="max-w-2xl [--card-padding:0]">
      <Empty>
        <EmptyMedia variant="illustration">
          <Illustration name="drawing/bracket-construction" variant="filled" />
        </EmptyMedia>
        <EmptyTitle>Connect your first calendar</EmptyTitle>
        <EmptyDescription>
          Link the calendars you already use — work, home, the school's — and your week fills in from the next
          sync.
        </EmptyDescription>
        <EmptyActions>
          <Button>Add a calendar</Button>
          <Button variant="link" nativeButton={false} render={<a href="#calendars" />}>
            See supported calendars
          </Button>
        </EmptyActions>
      </Empty>
    </Card>
  );
}
```

### Quiet

Nothing to do — a clear inbox: no media, no actions, a smaller title.

```tsx
import { Empty, EmptyDescription, EmptyTitle } from "@zonsh/ui";

export function Quiet() {
  return (
    <Empty className="py-8 @3xl:py-10">
      <EmptyTitle className="text-[20px] @2xl:text-[22px]">No comments yet</EmptyTitle>
      <EmptyDescription>Comments on your drafts appear here.</EmptyDescription>
    </Empty>
  );
}
```

### Error page

A 404, 403 or 500 is an empty state for the page: the code in a mono `Eyebrow`, the title as `h1` (`render={<h1 />}`), what happened and what to do, then "Go back" (`secondary`) and "Back to home" (primary). Keep it inside the app shell. No jokes, no broken robots.

```tsx
import { Button, Empty, EmptyActions, EmptyDescription, EmptyTitle, Eyebrow } from "@zonsh/ui";

const errorPages = {
  "404": {
    title: "This page doesn't exist",
    body: "The link may be old, or the page was moved or deleted. Check the address, or start again from home.",
  },
  "403": {
    title: "You don't have access to this page",
    body: "It belongs to a workspace you're not a member of. Ask its owner to invite you, or switch workspace.",
  },
  "500": {
    title: "Something went wrong on our side",
    body: "The page couldn't load. Nothing you did caused it, and trying again in a minute usually works.",
  },
} as const;

export function ErrorPage({ code = "404" }: { code?: keyof typeof errorPages }) {
  const page = errorPages[code];
  return (
    <div className="flex min-h-[28rem] w-full items-center justify-center">
      <Empty>
        <Eyebrow className="mb-3">Error {code}</Eyebrow>
        <EmptyTitle render={<h1 />}>{page.title}</EmptyTitle>
        <EmptyDescription>{page.body}</EmptyDescription>
        <EmptyActions>
          <Button variant="secondary" onClick={() => history.back()}>
            Go back
          </Button>
          <Button render={<a href="/" />} nativeButton={false}>
            Back to home
          </Button>
        </EmptyActions>
      </Empty>
    </div>
  );
}
```

## Props

| Part               | Renders | Notes                                                                               |
| ------------------ | ------- | ----------------------------------------------------------------------------------- |
| `Empty`            | `div`   | Centred column, 48px (64px from `md`) vertical padding.                             |
| `EmptyMedia`       | `div`   | `variant`: `"icon"` (default, 46px raised well) or `"illustration"`. `aria-hidden`. |
| `EmptyTitle`       | `h3`    | Licht 24/28px. `render` changes the element (`render={<h2 />}`).                    |
| `EmptyDescription` | `div`   | Muted 15px, 46ch wide; links take the brand underline.                              |
| `EmptyActions`     | `div`   | A centred, wrapping row of buttons.                                                 |

All parts forward their element's props. Data attributes: `data-slot`, and `data-variant` on `EmptyMedia`.

## Brand rules

- **Do** say what is missing and how to add it: "No projects yet" + "Create project".
- **Do** keep at most one primary in `EmptyActions`; the rest are `secondary`, `ghost` or `link`.
- **Don't** box it: `Empty` goes inside the container that would hold the content, not a card of its own.
- **Don't** be cute or alarmed. No exclamation marks, no mascots, no invented numbers ("Teams save 10 hours a week").
- **Don't** colour the icon well; it is the raised key surface in foreground ink.

## Accessibility

- `EmptyTitle` is a real heading; pick the level that fits the outline with `render`.
- `EmptyMedia` is `aria-hidden`; the title and description carry the meaning.
- After a search, announce the result count in a `role="status"` element.

---

- Import: `import { Empty, EmptyMedia, EmptyTitle, EmptyDescription, EmptyActions } from "@zonsh/ui"`
- Source: `packages/ui/src/components/empty.tsx`
