# Inbox

```tsx
import { ActionSheet, ActionSheetAction, ActionSheetContent, ActionSheetTrigger, AppBar, AppBarAction, AppBarSearch, BottomNav, BottomNavItem, Button, PullToRefresh, SwipeActions } from "@zonsh/ui";
import { ArchiveIcon, EllipsisIcon, InboxIcon, MailIcon, MailOpenIcon, SearchIcon, SendIcon, SquarePenIcon, Trash2Icon, UserIcon } from "lucide-react";
import * as React from "react";

interface Mail {
  id: string;
  from: string;
  subject: string;
  preview: string;
  time: string;
  unread: boolean;
}

/* Sample mail for a fictional notebook app's team: nothing here is a real person or company. */
const first: Mail[] = [
  {
    id: "m1",
    from: "Ines Moreau",
    subject: "Kiln booking for Saturday",
    preview: "I can take the 10 o'clock firing if you glaze the tiles by Friday.",
    time: "09:41",
    unread: true,
  },
  {
    id: "m2",
    from: "Theo Lindqvist",
    subject: "Notes from the reading group",
    preview: "We got as far as chapter nine. Next time at Ana's, bring the copy with the map.",
    time: "08:15",
    unread: true,
  },
  {
    id: "m3",
    from: "Allotment society",
    subject: "Water is back on at the east gate",
    preview: "The pipe under the path is fixed. Please close the tap after use.",
    time: "Yesterday",
    unread: false,
  },
  {
    id: "m4",
    from: "Jun Park",
    subject: "Photos from the coast walk",
    preview: "Forty-two of them, sorry. The ones of the seals are near the end.",
    time: "Yesterday",
    unread: false,
  },
  {
    id: "m5",
    from: "Library",
    subject: "Two books are due on Friday",
    preview: "Renew them online or at the desk; the reading room closes at six.",
    time: "Mon",
    unread: false,
  },
  {
    id: "m6",
    from: "Ana Ribeiro",
    subject: "Porto — train times",
    preview: "The 09:39 from Lisbon gets in just after noon. Shall we meet at São Bento?",
    time: "Sun",
    unread: false,
  },
  {
    id: "m7",
    from: "Bike workshop",
    subject: "Your bike is ready",
    preview: "New brake pads and chain; the rear wheel is true again. Open until 18:00.",
    time: "Sat",
    unread: false,
  },
];

const arriving: Mail = {
  id: "m0",
  from: "Mara Okafor",
  subject: "Sourdough for Sunday?",
  preview: "I'm baking two loaves. One is yours if you bring the butter.",
  time: "09:44",
  unread: true,
};

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/**
 * A mail app's inbox on a phone: a large title and a search field that fold into the bar, rows
 * that swipe to Archive, Delete or mark as read, a pull that fetches new mail, a "…" on each row
 * opening the same choices in an action sheet, and the bottom nav. Nothing is sent or saved.
 */
export function Inbox() {
  const screen = React.useRef<HTMLDivElement>(null);
  const [mail, setMail] = React.useState(first);
  const [query, setQuery] = React.useState("");
  const [tab, setTab] = React.useState("inbox");
  const [status, setStatus] = React.useState("");

  const refresh = async () => {
    await wait(1200);
    setMail((list) => (list.some((m) => m.id === arriving.id) ? list : [arriving, ...list]));
  };
  const remove = (m: Mail, verb: string) => {
    setMail((list) => list.filter((x) => x.id !== m.id));
    setStatus(`${verb}: ${m.subject}`);
  };
  const toggleRead = (m: Mail) =>
    setMail((list) => list.map((x) => (x.id === m.id ? { ...x, unread: !x.unread } : x)));

  const q = query.trim().toLowerCase();
  const shown = q
    ? mail.filter((m) => `${m.from} ${m.subject} ${m.preview}`.toLowerCase().includes(q))
    : mail;
  const unread = mail.filter((m) => m.unread).length;

  return (
    <div
      ref={screen}
      className="relative mx-auto h-[720px] w-full max-w-[390px] overflow-hidden border border-field-edge bg-background [contain:layout_paint]"
    >
      <PullToRefresh
        role="region"
        aria-label="Inbox screen"
        onRefresh={refresh}
        className="h-full pb-[calc(var(--bottom-nav-bar)+1px)]"
        header={
          <AppBar
            title="Inbox"
            largeTitle
            actions={<AppBarAction icon={<SquarePenIcon />} label="New message" />}
            search={<AppBarSearch value={query} onChange={(event) => setQuery(event.target.value)} />}
          />
        }
      >
        <ul aria-label="Messages" className="border-t border-border/60">
          {shown.map((m) => (
            <li key={m.id} className="border-b border-border/60">
              <SwipeActions
                label={m.subject}
                // The row's own "…" opens the actions as a sheet: it stands in for the menu button.
                menu={false}
                leading={[
                  {
                    label: m.unread ? "Read" : "Unread",
                    icon: m.unread ? <MailOpenIcon /> : <MailIcon />,
                    tone: "info",
                    onSelect: () => toggleRead(m),
                  },
                ]}
                trailing={[
                  { label: "Archive", icon: <ArchiveIcon />, onSelect: () => remove(m, "Archived") },
                  {
                    label: "Delete",
                    icon: <Trash2Icon />,
                    tone: "destructive",
                    onSelect: () => remove(m, "Deleted"),
                  },
                ]}
              >
                <div className="flex items-start gap-1 py-3 ps-4 pe-2">
                  <span
                    aria-hidden
                    className={
                      m.unread ? "mt-2 size-2 shrink-0 rounded-full bg-info" : "mt-2 size-2 shrink-0"
                    }
                  />
                  <a href={`#${m.id}`} className="min-w-0 flex-1 rounded-item px-2 focus-ring">
                    <span className="flex items-baseline gap-2">
                      <span
                        className={
                          m.unread
                            ? "min-w-0 flex-1 truncate text-15 font-medium text-foreground"
                            : "min-w-0 flex-1 truncate text-15 text-foreground"
                        }
                      >
                        {m.unread && <span className="sr-only">Unread: </span>}
                        {m.from}
                      </span>
                      <span className="shrink-0 font-mono text-11 text-muted-foreground">{m.time}</span>
                    </span>
                    <span className="mt-0.5 block truncate text-14 text-foreground-soft">{m.subject}</span>
                    <span className="mt-0.5 block truncate text-13 text-muted-foreground">{m.preview}</span>
                  </a>
                  <ActionSheet presentation="sheet">
                    <ActionSheetTrigger
                      render={
                        <Button variant="ghost" size="icon-sm" aria-label={`Actions for ${m.subject}`} />
                      }
                    >
                      <EllipsisIcon />
                    </ActionSheetTrigger>
                    <ActionSheetContent portal={{ container: screen }} title={m.subject} description={`From ${m.from}`}>
                      <ActionSheetAction onClick={() => toggleRead(m)}>
                        {m.unread ? "Mark as read" : "Mark as unread"}
                      </ActionSheetAction>
                      <ActionSheetAction onClick={() => remove(m, "Archived")}>Archive</ActionSheetAction>
                      <ActionSheetAction variant="destructive" onClick={() => remove(m, "Deleted")}>
                        Delete message
                      </ActionSheetAction>
                    </ActionSheetContent>
                  </ActionSheet>
                </div>
              </SwipeActions>
            </li>
          ))}
        </ul>
        <p className="px-4 py-6 text-center text-13 text-muted-foreground" aria-live="polite">
          {shown.length === 0 ? (q ? "No messages match." : "Inbox zero.") : status}
        </p>
      </PullToRefresh>
      <BottomNav position="absolute" aria-label="Mail" value={tab} onValueChange={setTab}>
        <BottomNavItem value="inbox" icon={<InboxIcon />} label="Inbox" badge={unread || undefined} />
        <BottomNavItem value="search" icon={<SearchIcon />} label="Search" />
        <BottomNavItem value="sent" icon={<SendIcon className="rtl:-scale-x-100" />} label="Sent" />
        <BottomNavItem value="account" icon={<UserIcon />} label="Account" />
      </BottomNav>
    </div>
  );
}
```

A mail app's inbox on a 390px phone screen, put together from the Phone parts and nothing else:

- **AppBar** with a large "Inbox" title and a search field under it; both scroll under the bar, which takes the page ground and a hairline and shows the small title once they have gone. The search filters the list as you type.
- **PullToRefresh** around the list, with the AppBar as its `header`: pull down at the top and a new message arrives after a moment. Its Refresh button is first in the list for the keyboard.
- **SwipeActions** on every row: swipe left to show Archive and Delete, then tap one (two actions, so no swipe runs one by itself); swipe right through the row to mark it read or unread.
- **ActionSheet** from each row's "…": the same choices as a sheet, the way the keyboard and screen readers reach them (the row's `menu` is off, as the "…" takes its place).
- **BottomNav** pinned to the bottom of the screen, its Inbox count following the unread mail.

All of it is sample mail for a fictional team; nothing is sent, fetched or saved.

## Usage

The screen is one scroller with the bar inside it, so the bar can stick and the large title can scroll away:

```tsx
<PullToRefresh
  className="h-dvh pb-(--bottom-nav-h)"
  onRefresh={fetchMail}
  header={<AppBar title="Inbox" largeTitle search={<AppBarSearch value={query} onChange={…} />} />}
>
  <ul>
    {mail.map((m) => (
      <li key={m.id}>
        <SwipeActions label={m.subject} menu={false} trailing={[archive(m), remove(m)]}>
          <MailRow mail={m} actions={<MailActionSheet mail={m} />} />
        </SwipeActions>
      </li>
    ))}
  </ul>
</PullToRefresh>
<BottomNav>…</BottomNav>
```

In an app the bottom nav is `position="fixed"` and the scroller reserves `--bottom-nav-h`; in the preview here it is pinned to the screen with `position="absolute"`, and the action sheets render into the screen (`portal={{ container }}` and `contain: layout paint` on it).

To adapt it, change **the rows** (what a message shows), **the actions** (the same list for the swipe and the sheet) and **what a refresh does** (`onRefresh`).

## When to use

- The list screen of a phone app people triage every day: mail, notifications, orders, tasks.
- A desktop mail client: a `Sidebar` and a `Table` or `Item` list, with row actions in a `Menu`.
