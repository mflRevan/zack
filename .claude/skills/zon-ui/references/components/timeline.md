# Timeline

```tsx
import { Timeline, TimelineComment, TimelineContent, TimelineItem, TimelineTime, TimelineTitle } from "@zonsh/ui";

export function Basic() {
  return (
    <Timeline aria-label="Order #1042 history" className="max-w-md">
      <TimelineItem>
        <TimelineTitle>
          <strong>Jonas</strong> marked the order as shipped
        </TimelineTitle>
        <TimelineTime dateTime="2026-10-01T09:40">20 min ago</TimelineTime>
        <TimelineContent>
          <p className="m-0">Two parcels with DHL, tracking 00340 4341 2217.</p>
        </TimelineContent>
      </TimelineItem>
      <TimelineItem>
        <TimelineTitle>
          <strong>Ines Ferreira</strong> left a note
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-30T18:12">Yesterday</TimelineTime>
        <TimelineContent>
          <TimelineComment>
            <p>Could the teapot go in its own box? It is a present.</p>
          </TimelineComment>
        </TimelineContent>
      </TimelineItem>
      <TimelineItem>
        <TimelineTitle>
          <strong>Jonas</strong> packed 3 items
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-30T16:05">Yesterday</TimelineTime>
      </TimelineItem>
      <TimelineItem>
        <TimelineTitle>Payment received by card</TimelineTitle>
        <TimelineTime dateTime="2026-09-29T21:30">29 Sep</TimelineTime>
      </TimelineItem>
      <TimelineItem>
        <TimelineTitle>
          <strong>Ines Ferreira</strong> placed the order
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-29T21:28">29 Sep</TimelineTime>
      </TimelineItem>
    </Timeline>
  );
}

/* Icons for the kind of event, a changed field and a comment: a deal's history. */
```

What happened, in order, on a hairline: a marker per entry (an 8px dot, or a 24px key with an icon), a Licht Sans line of who did what, a mono time, and optionally a comment card, a changed field ("Stage Proposal → Won") or any body. No box.

## Usage

```tsx
import { Timeline, TimelineContent, TimelineItem, TimelineTime, TimelineTitle } from "@zonsh/ui";

<Timeline aria-label="Order history">
  <TimelineItem>
    <TimelineTitle>
      <strong>Jonas</strong> marked the order as shipped
    </TimelineTitle>
    <TimelineTime dateTime="2026-10-01T09:40">20 min ago</TimelineTime>
    <TimelineContent>Two parcels with DHL.</TimelineContent>
  </TimelineItem>
</Timeline>;
```

- `TimelineItem.icon` — a raised key with an icon for the kind of event, instead of the dot.
- `TimelineTime.dateTime` — the machine-readable time; always give it.
- `Timeline.variant` — `activity` (dense log) or `changelog` (release notes).

## When to use

- `activity`: a dense log — order history, a deal's calls, edits, deploys. `changelog`: release notes — mono eyebrow, Licht title, 40px apart. `upcoming` for plans.
- A flow people move through is a `Stepper`; events to sort and filter, a `Table`.
- Past 100 entries only those near the view are painted (`content-visibility`); all stay findable. Past a few thousand, load more on scroll.

## Examples

### With icons

`TimelineComment` holds what someone wrote; `TimelineChange` a changed field (strings become tags, or pass a `Tag`). `status` colours a status entry's icon; the title says it.

```tsx
import { Tag, Timeline, TimelineChange, TimelineComment, TimelineContent, TimelineItem, TimelineTime, TimelineTitle } from "@zonsh/ui";
import { CircleCheckIcon, FileTextIcon, MailIcon, MessageSquareIcon, PhoneIcon } from "lucide-react";

export function WithIcons() {
  return (
    <Timeline aria-label="Deal history: autumn workshop booking" className="max-w-lg">
      <TimelineItem icon={<CircleCheckIcon />} status="success">
        <TimelineTitle>
          <strong>Mira Castell</strong> won the deal
        </TimelineTitle>
        <TimelineTime dateTime="2026-10-01T10:15">2h ago</TimelineTime>
        <TimelineContent>
          <TimelineChange field="Stage" from="Proposal" to={<Tag tone="success">Won</Tag>} />
        </TimelineContent>
      </TimelineItem>
      <TimelineItem icon={<MessageSquareIcon />}>
        <TimelineTitle>
          <strong>Mira Castell</strong> commented
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-30T15:02">Yesterday</TimelineTime>
        <TimelineContent>
          <TimelineComment>
            <p>
              Amara confirmed 40 seats for the 14 November workshop. Catering stays vegetarian; she will send
              the final list a week before.
            </p>
          </TimelineComment>
        </TimelineContent>
      </TimelineItem>
      <TimelineItem icon={<FileTextIcon />}>
        <TimelineTitle>
          <strong>Mira Castell</strong> sent the proposal
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-24T11:30">24 Sep</TimelineTime>
        <TimelineContent>
          <TimelineChange field="Value" from="€3,200" to="€4,100" />
        </TimelineContent>
      </TimelineItem>
      <TimelineItem icon={<PhoneIcon />}>
        <TimelineTitle>
          Call with <strong>Amara Okafor</strong>, 25 min
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-19T14:00">19 Sep</TimelineTime>
      </TimelineItem>
      <TimelineItem icon={<MailIcon />}>
        <TimelineTitle>
          <strong>Amara Okafor</strong> asked about dates in November
        </TimelineTitle>
        <TimelineTime dateTime="2026-09-16T08:47">16 Sep</TimelineTime>
      </TimelineItem>
    </Timeline>
  );
}

/* The roomier changelog: the version and date as an eyebrow, a Licht title, reading type. */
```

### Changelog

Render titles as headings (`render={<h3 />}`) to jump between releases.

```tsx
import { Timeline, TimelineContent, TimelineItem, TimelineTime, TimelineTitle } from "@zonsh/ui";

export function Changelog() {
  return (
    <Timeline variant="changelog" aria-label="Changelog" className="max-w-xl">
      <TimelineItem>
        <TimelineTime dateTime="2026-09-28">v2.4 · 28 Sep 2026</TimelineTime>
        <TimelineTitle render={<h3 />}>Offline notebooks</TimelineTitle>
        <TimelineContent>
          <p className="m-0">
            Notebooks you opened in the last week now open without a connection. Edits are kept on the device
            and sync when you are back online; a conflict shows both versions side by side.
          </p>
        </TimelineContent>
      </TimelineItem>
      <TimelineItem>
        <TimelineTime dateTime="2026-08-12">v2.3 · 12 Aug 2026</TimelineTime>
        <TimelineTitle render={<h3 />}>Tables you can sort</TimelineTitle>
        <TimelineContent>
          <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
            <li>Click a column header to sort; click again to reverse.</li>
            <li>Number columns sort by value, not as text.</li>
            <li>Fixed: pasting from a spreadsheet kept empty trailing rows.</li>
          </ul>
        </TimelineContent>
      </TimelineItem>
      <TimelineItem>
        <TimelineTime dateTime="2026-07-03">v2.2 · 3 Jul 2026</TimelineTime>
        <TimelineTitle render={<h3 />}>Shared folders</TimelineTitle>
        <TimelineContent>
          <p className="m-0">Invite people to a folder instead of each notebook in it.</p>
        </TimelineContent>
      </TimelineItem>
    </Timeline>
  );
}

/* Milestones with status and the ones still to come: a release that failed and was redone. */
```

### Milestones

`upcoming` for what is planned; say so in the title, as the marker is hidden.

```tsx
import { Timeline, TimelineItem, TimelineTime, TimelineTitle } from "@zonsh/ui";
import { CircleCheckIcon, CircleXIcon, FileTextIcon, GitCommitHorizontalIcon, RocketIcon } from "lucide-react";

export function Milestones() {
  return (
    <Timeline aria-label="Release 3.0 milestones" className="max-w-md">
      <TimelineItem icon={<GitCommitHorizontalIcon />}>
        <TimelineTitle>Feature freeze</TimelineTitle>
        <TimelineTime dateTime="2026-09-15">15 Sep</TimelineTime>
      </TimelineItem>
      <TimelineItem icon={<CircleXIcon />} status="destructive">
        <TimelineTitle>Beta build failed: migration tests</TimelineTitle>
        <TimelineTime dateTime="2026-09-22">22 Sep</TimelineTime>
      </TimelineItem>
      <TimelineItem icon={<CircleCheckIcon />} status="success">
        <TimelineTitle>Beta published</TimelineTitle>
        <TimelineTime dateTime="2026-09-24">24 Sep</TimelineTime>
      </TimelineItem>
      <TimelineItem icon={<FileTextIcon />} upcoming>
        <TimelineTitle>Release notes review planned</TimelineTitle>
        <TimelineTime dateTime="2026-10-08">8 Oct</TimelineTime>
      </TimelineItem>
      <TimelineItem icon={<RocketIcon />} upcoming>
        <TimelineTitle>3.0 release planned</TimelineTitle>
        <TimelineTime dateTime="2026-10-15">15 Oct</TimelineTime>
      </TimelineItem>
    </Timeline>
  );
}
```

### Loading and empty

`loading` adds three placeholders after the entries and sets `aria-busy` ("Loading"). Empty, the line holds a hollow marker and `emptyMessage`: say what will appear and when.

```tsx
import { Timeline } from "@zonsh/ui";

/** A deal's history while it loads, and a new deal with none yet. */
export function States() {
  return (
    <div className="grid w-full max-w-3xl gap-10 sm:grid-cols-2">
      <Timeline loading aria-label="History of the Harbour Books deal" />
      <Timeline
        aria-label="History of the Linden Bakery deal"
        emptyMessage="No activity yet. Calls, emails and stage changes show here as they happen."
      />
    </div>
  );
}
```

## Props

| Prop                         | Type                                                             | Default      |
| ---------------------------- | ---------------------------------------------------------------- | ------------ |
| `Timeline.variant`           | `"activity" \| "changelog"`                                      | `"activity"` |
| `Timeline.loading`           | `boolean` — placeholder entries, `aria-busy`                     | `false`      |
| `Timeline.emptyMessage`      | `ReactNode` — shown when there are no entries                    | English      |
| `Timeline.labels`            | `Partial<TimelineMessages>` — `loading`, `empty`                 | English      |
| `TimelineItem.icon`          | `ReactNode` — a 14px icon in a 24px key, instead of the dot      | —            |
| `TimelineItem.status`        | `"default" \| "success" \| "warning" \| "info" \| "destructive"` | `"default"`  |
| `TimelineItem.upcoming`      | `boolean`                                                        | `false`      |
| `TimelineTime.dateTime`      | `string` — the machine-readable time                             | —            |
| `TimelineChange.field`       | `ReactNode`                                                      | —            |
| `TimelineChange.from` / `to` | `ReactNode` — a string becomes a muted / default `Tag`           | —            |

`Timeline` is an `<ol>`, `TimelineItem` an `<li>`, `TimelineTitle` a `<p>` (`render` swaps it for a heading), `TimelineTime` a `<time>`, `TimelineContent` a `<div>`; each forwards its element's props. `data-slot`s: `timeline`, `timeline-item`, `timeline-marker`, `timeline-connector`, `timeline-body`, `timeline-title`, `timeline-time`, `timeline-content`, `timeline-comment`, `timeline-change`. An item has `data-status` and `data-upcoming`, a placeholder `data-placeholder`, and the list `data-empty` with its `timeline-empty` entry.

`TimelineChange` takes `labels` (`Partial<TimelineMessages>`: `from`, `to`) for what screen readers hear around the values; `Timeline` takes `loading` and `empty`. A `LocaleProvider` sets them for every timeline (`messages.timeline`).

## Brand rules

- **Do** write titles as who then what: "Mira Castell sent the proposal".
- **Do** use relative times for a day or two, then dates; always `dateTime`.
- **Do** keep markers monochrome; colour only an entry that is a status, and say the status in its title.
- **Don't** use a category colour per event kind — the icon tells kinds apart.
- **Don't** box entries; only a comment is a card.
- **Don't** invent history in examples: no made-up customers, figures or awards.

## Accessibility

- An ordered list; name it with `aria-label` ("Order #1042 history") when no heading does.
- Markers and the line are `aria-hidden`; the title carries the meaning, so a status is never colour alone.
- `upcoming` is drawn, not announced: word the title as a plan ("3.0 release planned").
- `TimelineChange` reads "Stage from Proposal to Won": the arrow is hidden, the words are there for screen readers.
- Pick newest or oldest first per product; say which if not obvious.

---

- Import: `import { Timeline, TimelineItem, TimelineTitle, TimelineTime, TimelineContent, TimelineComment, TimelineChange } from "@zonsh/ui"`
- Source: `packages/ui/src/components/timeline.tsx`
