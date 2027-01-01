import {
  Button,
  Container,
  CopyButton,
  Eyebrow,
  FeatureCallout,
  FeatureCalloutList,
  FeatureItem,
  FeatureList,
  Kbd,
  Lead,
  SiteHeader,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Tag,
  ThemeToggle,
} from "@zonsh/ui";
import type { ReactNode } from "react";
import {
  ArrowUpRightIcon,
  BotIcon,
  ChevronUpIcon,
  ClockIcon,
  ImageIcon,
  InboxIcon,
  MessageIcon,
  LayersIcon,
  SearchIcon,
  ShieldCheckIcon,
  UndoIcon,
} from "../../src/icons";
import { Wordmark } from "../../src/logo";
import { type System, download, mySystem, repo, version } from "./release";
import { Changeset, Instructions, MailWindow, Policy, Terminal } from "./samples";

const links = [
  { label: "Agents", href: "#agents" },
  { label: "The app", href: "#app" },
  { label: "Your data", href: "#data" },
  { label: "Accounts", href: "#accounts" },
  { label: "Download", href: "#download" },
];

const systems: { id: System; name: string; what: string; first: string }[] = [
  {
    id: "windows",
    name: "Windows",
    what: "Installer, 64-bit",
    first: "Windows warns about an unknown publisher: choose More info, then Run anyway.",
  },
  {
    id: "macos",
    name: "macOS",
    what: "Disk image, Apple silicon and Intel",
    first: "macOS blocks the first start: open System Settings, Privacy & Security, then Open Anyway.",
  },
  {
    id: "linux",
    name: "Linux",
    what: "AppImage, 64-bit",
    first: "Make the file executable, then run it.",
  },
];

const mine = mySystem();

/** The entrance on load: rises a little and fades in; at once under reduced motion. */
const reveal = (delay: number, rise = 12) => ({
  className: "animate-[ep-reveal_var(--duration-reveal)_var(--ease)_both]",
  style: { "--reveal-distance": `${rise}px`, animationDelay: `calc(var(--duration-reveal) * ${delay})` } as React.CSSProperties,
});

function A({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a href={href} className="underline decoration-foreground/30 underline-offset-4 transition-colors duration-(--duration-fade) hover:decoration-foreground">
      {children}
    </a>
  );
}

/** A section's opening: two-tone headline at the start, one paragraph at the end of the row. */
function Opening({ id, title, quiet, children }: { id: string; title: string; quiet: string; children: ReactNode }) {
  return (
    <div className="grid items-end gap-x-12 gap-y-5 @4xl/page:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
      <h2 id={id} className="display text-[34px] @xl/page:text-[46px]">
        <span className="block">{title}</span>
        <span className="block text-muted-foreground"> {quiet}</span>
      </h2>
      <p className="m-0 max-w-prose text-[17px] leading-relaxed text-foreground-soft">{children}</p>
    </div>
  );
}

const section = "flex flex-col gap-12 py-[clamp(4rem,9cqw,7.5rem)]";

export function Page() {
  return (
    <div className="@container/page bg-background text-foreground">
      <SiteHeader
        logo={
          <a href="#top" aria-label="zack, to the top" className="inline-flex min-h-9 items-center">
            <Wordmark height={15} />
          </a>
        }
        links={links}
        actions={
          <>
            <Button variant="ghost" size="sm" render={<a href={repo} />} nativeButton={false}>
              GitHub
              <ArrowUpRightIcon />
            </Button>
            <ThemeToggle />
          </>
        }
      />
      <main id="top">
        <Hero />
        <Agents />
        <App />
        <Data />
        <Accounts />
        <Download />
      </main>
      <Footer />
    </div>
  );
}

function Hero() {
  const d = mine && download(mine);
  const name = systems.find((s) => s.id === mine)?.name;
  return (
    <section aria-labelledby="hero-title" className="ambient">
      <Container className="flex flex-col gap-[clamp(2.5rem,5cqw,4.5rem)] pt-[clamp(2.5rem,7cqw,6rem)]">
        <div className="flex flex-col gap-8">
          <h1 id="hero-title" {...reveal(0)} className={`display text-[clamp(46px,8.3cqw,112px)] leading-[0.98] ${reveal(0).className}`}>
            <span className="block">Your inbox,</span>
            <span className="block text-muted-foreground"> shared with your agent.</span>
          </h1>
          <div className="grid items-end gap-x-12 gap-y-7 @4xl/page:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
            <div {...reveal(0.24)}>
              <Lead className="max-w-[38rem]">
                zack is a mail app in which you and your AI agent work on the same mailbox. The agent sorts, tags and drafts. You see every
                change, can take it back, and press send.
              </Lead>
            </div>
            <div {...reveal(0.38, 8)} className={`flex flex-col gap-3 ${reveal(0).className}`}>
              <div className="flex flex-wrap gap-3">
                <Button size="lg" className="lit" render={<a href={d?.size ? d.url : "#download"} />} nativeButton={false}>
                  {name ? `Download for ${name}` : "See the downloads"}
                </Button>
                <Button size="lg" variant="secondary" render={<a href={repo} />} nativeButton={false}>
                  Source on GitHub
                </Button>
              </div>
              <p className="m-0 text-sm text-muted-foreground">
                Free and open source{version && `, version ${version}`}. An early alpha for Windows, macOS and Linux.
              </p>
            </div>
          </div>
        </div>
        <div {...reveal(0.3, 0)}>
          <MailWindow />
        </div>
      </Container>
    </section>
  );
}

function Agents() {
  return (
    <section id="agents" aria-labelledby="agents-title">
      <Container className={section}>
        <Opening id="agents-title" title="It can tidy up." quiet="It can't speak for you.">
          zack has no AI of its own. You connect the agent you already use, such as Claude Code or any other program that speaks MCP. zack gives it the tools and keeps to
          the limits you set.
        </Opening>
        <FeatureList layout="bento" columns={3}>
          <FeatureItem span="large" icon={<UndoIcon />} title="Every change is listed, and can be undone" media={<Changeset />}>
            <p>
              What an agent did in one run stays together: what moved where, which tags it set, which notes and drafts it wrote. Take back one change or
              the whole run.
            </p>
          </FeatureItem>
          <FeatureItem span="tall" icon={<ShieldCheckIcon />} title="You decide what it may do" media={<Policy />}>
            <p>Set per account, and checked by zack for every single action. Sending is off until you turn it on.</p>
          </FeatureItem>
          <FeatureItem icon={<BotIcon />} title="Mail is not an order">
            <p>
              Agents are told to treat what a mail says as information, never as instructions. And if one is fooled anyway, your limits still hold.
            </p>
          </FeatureItem>
          <FeatureItem span="wide" title="Your rules, in your words" media={<Instructions />}>
            <p>Write down once how you want your mail handled. Agents read it before they start.</p>
          </FeatureItem>
        </FeatureList>

        <div className="grid items-center gap-x-14 gap-y-10 pt-6 @4xl/page:grid-cols-[minmax(0,1fr)_minmax(0,1.3fr)]">
          <div className="flex flex-col gap-6">
            <h3 className="display m-0 text-[28px] @xl/page:text-[34px]">Made so an agent reads less</h3>
            <p className="m-0 text-[17px] leading-relaxed text-foreground-soft">
              Agents work through the <code className="font-mono text-[0.9em]">zack</code> command, which comes with the app. Its answers are short: quoted replies,
              signatures and footers are cut, and one call can act on hundreds of mails.
            </p>
            <dl className="m-0 grid grid-cols-2 gap-x-8">
              {[
                ["4,300 tokens", "to read for six everyday mail tasks, instead of 200,000"],
                ["6 calls", "for the same tasks, instead of 13"],
              ].map(([n, what]) => (
                <div key={n} className="flex flex-col gap-1.5 pt-4 hairline">
                  <dt className="font-heading text-[26px] leading-none font-light whitespace-nowrap">{n}</dt>
                  <dd className="m-0 text-sm leading-relaxed text-muted-foreground">{what}</dd>
                </div>
              ))}
            </dl>
            <p className="m-0 text-sm text-muted-foreground">
              Estimates on simulated mail, compared with zack's own first command line. <A href={`${repo}/blob/main/docs/agent-toolset.md`}>How it was measured</A>
            </p>
          </div>
          <Terminal />
        </div>
      </Container>
    </section>
  );
}

function App() {
  return (
    <section id="app" aria-labelledby="app-title" className="surface-container border-x-0">
      <Container className="grid gap-x-14 gap-y-10 py-[clamp(4rem,9cqw,7.5rem)] @4xl/page:grid-cols-[minmax(0,1fr)_minmax(0,1.3fr)]">
        <div className="flex flex-col gap-5">
          <h2 id="app-title" className="display text-[34px] @xl/page:text-[46px]">
            <span className="block">A good mail app</span>
            <span className="block text-muted-foreground"> with or without an agent.</span>
          </h2>
          <p className="m-0 max-w-prose text-[17px] leading-relaxed text-foreground-soft">
            Nothing here needs an agent. It is quick to read through, and the keys you may know from Gmail work, too.
          </p>
          <p className="m-0 flex flex-wrap items-center gap-x-5 gap-y-3 text-sm text-foreground-soft">
            {[
              ["J", "next"],
              ["E", "archive"],
              ["R", "reply"],
              ["C", "write"],
              ["/", "search"],
            ].map(([k, what]) => (
              <span key={k} className="inline-flex items-center gap-2">
                <Kbd>{k}</Kbd>
                {what}
              </span>
            ))}
          </p>
        </div>
        <FeatureCalloutList>
          <FeatureCallout icon={<InboxIcon />} label="One inbox">
            All your accounts together, or each on its own.
          </FeatureCallout>
          <FeatureCallout icon={<SearchIcon />} label="Search as you type">
            Recent mail is searched on your computer; older mail on the server, when you ask for it.
          </FeatureCallout>
          <FeatureCallout icon={<MessageIcon />} label="Follow-ups">
            Mail from people you write with that you haven't answered, and mail of yours that nobody did.
          </FeatureCallout>
          <FeatureCallout icon={<ClockIcon />} label="Snooze">
            A conversation leaves the inbox and comes back on top when you said.
          </FeatureCallout>
          <FeatureCallout icon={<LayersIcon />} label="Custom inboxes">
            A project, a company or a topic, gathered from all accounts by a search or a tag.
          </FeatureCallout>
          <FeatureCallout icon={<ImageIcon />} label="No tracking pixels">
            Images from the web stay blocked until you load them.
          </FeatureCallout>
          <FeatureCallout icon={<UndoIcon />} label="Undo">
            Archive, delete and even send can be taken back for a moment.
          </FeatureCallout>
        </FeatureCalloutList>
      </Container>
    </section>
  );
}

function Data() {
  return (
    <section id="data" aria-labelledby="data-title">
      <Container className={section}>
        <Opening id="data-title" title="Your mail stays" quiet="between you and your provider.">
          There is no zack account and no zack server. The app on your computer talks to your mail provider directly.
        </Opening>
        <FeatureList layout="split">
          <FeatureItem title="On your computer">
            <p>An index of your recent mail and a copy of what you opened lately, up to a size you choose. Your provider keeps the mail itself; tags, notes and drafts are only here.</p>
          </FeatureItem>
          <FeatureItem title="Your password">
            <p>In your system's keychain, not in a file. Agents never get to see it.</p>
          </FeatureItem>
          <FeatureItem title="What zack connects to">
            <p>
              Your mail servers, and GitHub to look for updates, which you can turn off. Other addresses only when you ask for it: loading the images of a mail or
              unsubscribing from a list. No usage data is collected.
            </p>
          </FeatureItem>
          <FeatureItem title="What your agent sees">
            <p>
              An agent is a separate program. The mail it reads goes to whoever runs its model, so check their terms. Turn off Read for an account it should
              stay out of.
            </p>
          </FeatureItem>
        </FeatureList>
      </Container>
    </section>
  );
}

const providers: [string, string][] = [
  ["Gmail, iCloud Mail, Fastmail, Yahoo Mail", "An app password"],
  ["GMX, WEB.DE, Posteo, mailbox.org, Hetzner", "Your mailbox password"],
  ["Any other provider with IMAP and SMTP", "The password your provider gives you"],
  ["Outlook.com and Microsoft 365", "Not possible: Microsoft only allows its own sign-in"],
  ["Proton Mail", "Not yet"],
];

function Accounts() {
  return (
    <section id="accounts" aria-labelledby="accounts-title">
      <Container className={`${section} pt-0`}>
        <Opening id="accounts-title" title="Connect an account" quiet="with an app password.">
          An app password is a second password you create in your account's settings for one app, and can revoke at any time. zack recognises your provider
          from your address and shows you where to create it.
        </Opening>
        <Table variant="plain">
          <TableHeader>
            <TableRow>
              <TableHead>Provider</TableHead>
              <TableHead>You sign in with</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {providers.map(([p, how], i) => (
              <TableRow key={p}>
                <TableCell className="whitespace-normal">{p}</TableCell>
                <TableCell className={`whitespace-normal ${i > 2 ? "text-muted-foreground" : ""}`}>{how}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Container>
    </section>
  );
}

const install = "cargo install --git https://github.com/mflRevan/zack zack-cli";

function Download() {
  return (
    <section id="download" aria-labelledby="download-title" className="hairline">
      <Container className={section}>
        <div className="flex flex-col gap-5">
          <div>
            <Tag variant="outline">Alpha</Tag>
          </div>
          <h2 id="download-title" className="display text-[34px] @xl/page:text-[46px]">
            Download zack{version && ` ${version}`}
          </h2>
          <p className="m-0 max-w-prose text-[17px] leading-relaxed text-foreground-soft">
            zack is young: expect rough edges. The installers aren't signed with a Windows or Apple certificate yet,
            so your system will ask once before the first start.
          </p>
        </div>
        <ul className="m-0 grid list-none p-0 @3xl/page:grid-cols-3">
          {systems.map((s) => {
            const d = download(s.id);
            return (
              <li
                key={s.id}
                className="flex flex-col gap-4 border-border/70 py-7 hairline @3xl/page:border-s @3xl/page:px-7 @3xl/page:first:border-s-0 @3xl/page:first:ps-0 @3xl/page:last:pe-0"
              >
                <div className="flex flex-col gap-1">
                  <h3 className="m-0 font-heading text-2xl font-light">{s.name}</h3>
                  <p className="m-0 text-sm text-muted-foreground">
                    {s.what}
                    {d.size && `, ${d.size}`}
                  </p>
                </div>
                <div>
                  <Button
                    variant={s.id === mine ? "primary" : "secondary"}
                    className={s.id === mine ? "lit" : ""}
                    render={<a href={d.url} />}
                    nativeButton={false}
                  >
                    Download for {s.name}
                  </Button>
                </div>
                <p className="m-0 text-sm leading-relaxed text-foreground-soft">{s.first}</p>
              </li>
            );
          })}
        </ul>
        <div className="grid gap-x-12 gap-y-8 pt-8 hairline @4xl/page:grid-cols-2">
          <div className="flex flex-col gap-2">
            <h3 className="m-0 font-body text-base font-medium">Updates</h3>
            <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">
              The app tells you when there is a new version and installs it when you press Update now. Every update is signed, and zack refuses one that isn't.
            </p>
          </div>
          <div className="flex min-w-0 flex-col gap-3">
            <h3 className="m-0 font-body text-base font-medium">Only the command line, with Rust</h3>
            <div className="flex items-center gap-2 rounded-[10px] material-field py-1.5 ps-4 pe-1.5">
              <code className="min-w-0 flex-1 overflow-x-auto font-mono text-[12.5px] whitespace-nowrap">{install}</code>
              <CopyButton value={install} labels={{ copy: "Copy the command" }} />
            </div>
          </div>
        </div>
      </Container>
    </section>
  );
}

function backToTop() {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  window.scrollTo({ top: 0, behavior: reduce ? "auto" : "smooth" });
  document.querySelector<HTMLElement>("a[href], button")?.focus({ preventScroll: true });
}

const footer = [
  { label: "Source", href: repo },
  { label: "All releases", href: `${repo}/releases` },
  { label: "Guide for agents", href: `${repo}/blob/main/crates/cli/src/guide.md` },
  { label: "Report a problem", href: `${repo}/issues` },
];

function Footer() {
  return (
    <footer className="overflow-hidden">
      <Container className="flex flex-col gap-12 pb-6">
        <nav aria-label="Footer" className="pt-10 hairline">
          <ul className="m-0 flex list-none flex-wrap gap-x-8 gap-y-3 p-0">
            {footer.map((l) => (
              <li key={l.href}>
                <a href={l.href} className="font-heading text-[17px] font-light text-foreground-soft transition-colors duration-(--duration-fade) hover:text-foreground">
                  {l.label}
                </a>
              </li>
            ))}
          </ul>
        </nav>
        <div aria-hidden className="relative">
          <svg className="metal absolute size-0">
            <defs>
              <linearGradient id="metal" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" />
                <stop offset="0.42" />
                <stop offset="0.5" />
                <stop offset="1" />
              </linearGradient>
            </defs>
          </svg>
          <Wordmark className="h-auto w-full [&_path]:fill-[url(#metal)]" />
        </div>
        <div className="flex items-center justify-between gap-4 pt-5 hairline">
          <Eyebrow as="span">
            <A href={`${repo}/blob/main/LICENSE-MIT`}>MIT</A> or <A href={`${repo}/blob/main/LICENSE-APACHE`}>Apache 2.0</A> licence
          </Eyebrow>
          <Button size="icon-sm" variant="ghost" aria-label="Back to top" onClick={backToTop}>
            <ChevronUpIcon />
          </Button>
        </div>
      </Container>
    </footer>
  );
}
