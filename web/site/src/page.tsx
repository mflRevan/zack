import {
  Button,
  Container,
  CopyButton,
  Eyebrow,
  FeatureCallout,
  FeatureCalloutList,
  Lead,
  SiteHeader,
  Tag,
  ThemeToggle,
} from "@zonsh/ui";
import { type ReactNode, createContext, useContext, useRef, useState } from "react";
import { ArrowUpRightIcon, ChevronUpIcon, ClockIcon, ImageIcon, InboxIcon, LayersIcon, MessageIcon, SearchIcon } from "../../src/icons";
import { Wordmark } from "../../src/logo";
import { type Release, mySystem, repo, systems, useRelease } from "./release";
import { AgentRun } from "./run";
import { Limits, Playground, Whereabouts } from "./samples";

const links = [
  { label: "Agents", href: "#agents" },
  { label: "The app", href: "#app" },
  { label: "Your data", href: "#data" },
  { label: "Accounts", href: "#accounts" },
  { label: "Download", href: "#download" },
];

const mine = mySystem();
const Latest = createContext<Release>(null!);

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
    <Latest value={useRelease()}>
    <div className="@container/page overflow-x-clip bg-background text-foreground">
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
    </Latest>
  );
}

function Hero() {
  const latest = useContext(Latest);
  const main = systems.find((s) => s.id === mine);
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
                zack is a mail app in which you and your AI agent work on the same mailbox. The agent sorts, tags and drafts. You see every change, can
                take it back, and press send.
              </Lead>
            </div>
            <div {...reveal(0.38, 8)} className={`flex flex-col gap-4 ${reveal(0).className}`}>
              <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
                <Button size="lg" className="lit" render={<a href={main ? latest.files[main.id].url : "#download"} />} nativeButton={false}>
                  {main ? `Download for ${main.name}` : "See the downloads"}
                </Button>
                {latest.version && <span className="font-mono text-[13px] text-muted-foreground">{latest.version} alpha</span>}
              </div>
              <p className="m-0 text-sm leading-relaxed text-muted-foreground">
                Free and open source.{" "}
                {systems
                  .filter((s) => s.id !== mine)
                  .map((s, i, all) => (
                    <span key={s.id}>
                      {i === 0 ? (main ? "Also for " : "For ") : i === all.length - 1 ? " and " : ", "}
                      <A href={latest.files[s.id].url}>{s.name}</A>
                    </span>
                  ))}
                .
              </p>
            </div>
          </div>
        </div>
        <div {...reveal(0.3, 0)}>
          <AgentRun />
        </div>
      </Container>
    </section>
  );
}

function Agents() {
  return (
    <section id="agents" aria-labelledby="agents-title">
      <Container className={section}>
        <Opening id="agents-title" title="You set the limits." quiet="See what it gets back.">
          zack has no AI of its own. Bring the agent you already use: it works through the zack command line, or through MCP. What it may do is up to you, for
          every account. Flip a switch.
        </Opening>
        <Limits />
        <WaysIn />
        <div className="grid gap-x-12 gap-y-10 @3xl/page:grid-cols-3">
          <Point title="Mail is not an order">
            Agents are told to treat what a mail says as information, never as instructions. The limits are there for the day one is fooled anyway.
          </Point>
          <Point title="Your rules, in your words">
            &ldquo;Archive newsletters after two weeks. Tag invoices. Keep replies short.&rdquo; Write it down once; agents read it before they start.
          </Point>
          <Point title="4,300 tokens, not 200,000">
            That is what an agent reads for six everyday mail tasks on the command line, compared with our own first version of it. Estimated on simulated mail.{" "}
            <A href={`${repo}/blob/main/docs/agent-toolset.md`}>How it was measured</A>
          </Point>
        </div>
      </Container>
    </section>
  );
}

/** The command line first: it is how agents work best with zack. MCP for those that can't run commands. */
function WaysIn() {
  return (
    <div className="flex flex-col gap-8">
      <div className="grid gap-x-14 gap-y-10 @4xl/page:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
        <div className="flex flex-col gap-4">
          <h3 className="m-0 font-heading text-[28px] leading-tight font-light">On the command line</h3>
          <p className="m-0 text-[17px] leading-relaxed text-foreground-soft">
            How agents work best with zack. Anything that can run a command can use it: Claude Code, another coding agent, your own script. Answers are
            short, and one call can sort hundreds of mails.
          </p>
          <div className="grid gap-3 @xl/page:grid-cols-2">
            <Command label="Teach Claude Code" value="zack skill --install" />
            <Command label="The manual for any agent" value="zack guide" />
          </div>
          <p className="m-0 text-sm text-muted-foreground">Comes with the app. Turn it on under Settings, Agents.</p>
        </div>
        <div className="flex flex-col gap-4">
          <h3 className="m-0 font-heading text-[28px] leading-tight font-light">Over MCP</h3>
          <p className="m-0 text-[17px] leading-relaxed text-foreground-soft">
            For programs that don't run commands, or when you prefer tools. The same mailbox and the same limits.
          </p>
          <Command label="Add it to Claude Code" value="claude mcp add zack -- zack mcp" />
        </div>
      </div>
      <p className="m-0 max-w-prose text-sm leading-relaxed text-muted-foreground">
        Good to know: over MCP, every call counts as an agent's. On the command line an agent says so itself, as the skill and the manual tell it to. A program
        that may run any command on your computer could leave that out, so only give that freedom to agents you trust.
      </p>
    </div>
  );
}

function Command({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex min-w-0 flex-col gap-1.5">
      <span className="text-[13px] text-muted-foreground">{label}</span>
      <div className="flex items-center gap-2 rounded-[10px] material-field py-1.5 ps-4 pe-1.5">
        <code className="min-w-0 flex-1 overflow-x-auto font-mono text-[12.5px] whitespace-nowrap">{value}</code>
        <CopyButton value={value} labels={{ copy: `Copy: ${value}` }} />
      </div>
    </div>
  );
}

function Point({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-2.5 pt-6 hairline">
      <h3 className="m-0 font-heading text-[22px] leading-tight font-light">{title}</h3>
      <p className="m-0 text-[15px] leading-relaxed text-foreground-soft">{children}</p>
    </div>
  );
}

function App() {
  return (
    <section id="app" aria-labelledby="app-title" className="surface-container -mx-px">
      <Container className={section}>
        <Opening id="app-title" title="A good mail app" quiet="with or without an agent.">
          Quick to read through and run from the keyboard, with the keys you may know from Gmail. Try them: this little inbox works.
        </Opening>
        <Playground />
        <FeatureCalloutList className="grid gap-x-14 pt-10 hairline @4xl/page:grid-cols-2">
          <FeatureCallout icon={<InboxIcon />} label="One inbox">
            All your accounts together, or each on its own.
          </FeatureCallout>
          <FeatureCallout icon={<SearchIcon />} label="Search as you type">
            Recent mail on your computer; older mail on the server, when you ask.
          </FeatureCallout>
          <FeatureCallout icon={<MessageIcon />} label="Follow-ups">
            Mail you haven't answered, and mail of yours that nobody did.
          </FeatureCallout>
          <FeatureCallout icon={<ClockIcon />} label="Snooze">
            A conversation leaves and comes back on top when you said.
          </FeatureCallout>
          <FeatureCallout icon={<LayersIcon />} label="Custom inboxes">
            A project or a topic, gathered from all accounts.
          </FeatureCallout>
          <FeatureCallout icon={<ImageIcon />} label="No tracking pixels">
            Images from the web stay blocked until you load them.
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
        <Opening id="data-title" title="Three places." quiet="None of them is ours.">
          There is no zack account and no zack server. The app on your computer talks to your mail provider directly, and no usage data is collected.
        </Opening>
        <Whereabouts />
        <p className="m-0 max-w-prose text-[15px] leading-relaxed text-foreground-soft">
          Besides your mail servers, zack asks GitHub for updates, which you can turn off. It contacts other addresses only when you ask for it: to load the
          images of a mail, or to unsubscribe from a list.
        </p>
      </Container>
    </section>
  );
}

const app = "An app password";
const own = "Your mailbox password";
const providers: { name: string; how: string; steps: string[]; url?: string; no?: boolean }[] = [
  { name: "Gmail", how: app, url: "https://myaccount.google.com/apppasswords", steps: ["Turn on 2-Step Verification for your Google account, if it is off.", "Create an app password named zack.", "Paste the 16 letters into zack."] },
  { name: "iCloud Mail", how: app, url: "https://account.apple.com", steps: ["Open Sign-In and Security, then App-Specific Passwords.", "Create one named zack.", "Paste it into zack."] },
  { name: "Fastmail", how: app, url: "https://app.fastmail.com/settings/security/integrations", steps: ["Open Privacy & Security, then Integrations.", "Create an app password with IMAP and SMTP access.", "Paste it into zack."] },
  { name: "Yahoo Mail", how: app, url: "https://login.yahoo.com/account/security", steps: ["Open Account Security.", "Choose Generate app password.", "Paste it into zack."] },
  { name: "GMX", how: own, steps: ["In GMX, open Settings, then POP3 & IMAP.", "Allow access via IMAP.", "Use your normal password in zack."] },
  { name: "WEB.DE", how: own, steps: ["In WEB.DE, open Settings, then POP3 & IMAP.", "Allow access via IMAP.", "Use your normal password in zack."] },
  { name: "Posteo", how: own, steps: ["Use your normal password in zack. Nothing to set up."] },
  { name: "mailbox.org", how: own, steps: ["Use your normal password in zack. Nothing to set up."] },
  { name: "Hetzner", how: own, steps: ["Use the mailbox password you set in konsoleH."] },
  { name: "Another provider", how: "Your password there", steps: ["Ask your provider for its IMAP and SMTP servers.", "Enter them in zack, with your password."] },
  { name: "Outlook, Microsoft 365", how: "Not possible yet", no: true, steps: ["Microsoft lets mail apps in only through its own browser sign-in, which zack doesn't have."] },
  { name: "Proton Mail", how: "Not possible yet", no: true, steps: ["Proton needs its Bridge program, which zack can't talk to yet."] },
];

function Accounts() {
  const [at, setAt] = useState(0);
  const p = providers[at]!;
  return (
    <section id="accounts" aria-labelledby="accounts-title" className="hairline">
      <Container className={section}>
        <Opening id="accounts-title" title="Where is your mail?" quiet="Here is how it gets in.">
          Most providers let you create an app password: a second password for one app, which you can take back at any time. zack recognises yours from your
          address and takes you there.
        </Opening>
        <div className="grid items-start gap-x-14 gap-y-10 @4xl/page:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]">
          <div role="group" aria-label="Providers" className="flex flex-wrap gap-x-6 gap-y-1">
            {providers.map((x, i) => (
              <button
                key={x.name}
                type="button"
                aria-pressed={i === at}
                onClick={() => setAt(i)}
                className={`cursor-pointer py-1 font-heading text-[26px] leading-tight font-light transition-colors duration-(--duration-fade) @xl/page:text-[34px] ${i === at ? "text-foreground" : "text-muted-foreground hover:text-foreground-soft"}`}
              >
                {x.name}
              </button>
            ))}
          </div>
          <div aria-live="polite" className="@4xl/page:min-h-64">
            <div key={p.name} className="pop flex flex-col items-start gap-5 pt-6 hairline">
              <Tag tone={p.no ? "warning" : "success"} dot>
                {p.how}
              </Tag>
              <ol className="m-0 flex list-none flex-col gap-3 p-0">
                {p.steps.map((s, i) => (
                  <li key={s} className="flex gap-4 text-[17px] leading-relaxed">
                    {p.steps.length > 1 && <span className="pt-[0.2em] font-mono text-[13px] text-muted-foreground">{i + 1}</span>}
                    {s}
                  </li>
                ))}
              </ol>
              {p.url && (
                <Button variant="secondary" render={<a href={p.url} target="_blank" rel="noreferrer" />} nativeButton={false}>
                  Open {new URL(p.url).host}
                  <ArrowUpRightIcon />
                </Button>
              )}
            </div>
          </div>
        </div>
      </Container>
    </section>
  );
}

const install = "cargo install --git https://github.com/mflRevan/zack zack-cli";

function Download() {
  const latest = useContext(Latest);
  const day = latest.date && new Date(latest.date).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric" });
  return (
    <section id="download" aria-labelledby="download-title" className="hairline">
      <Container className={section}>
        <Opening id="download-title" title={latest.version ? `zack ${latest.version}` : "Download zack"} quiet={day ? `from ${day}.` : "for your system."}>
          Still an alpha: expect rough edges. The installers aren't signed with a Windows or Apple certificate yet, so your system asks once before the first
          start.
        </Opening>
        <ul className="m-0 grid list-none p-0 @3xl/page:grid-cols-3">
          {systems.map((s) => {
            const file = latest.files[s.id];
            return (
              <li
                key={s.id}
                className="flex flex-col gap-4 border-border/70 py-7 hairline @3xl/page:border-s @3xl/page:px-7 @3xl/page:first:border-s-0 @3xl/page:first:ps-0 @3xl/page:last:pe-0"
              >
                <div className="flex flex-col gap-1">
                  <h3 className="m-0 font-heading text-[28px] leading-tight font-light">{s.name}</h3>
                  <p className="m-0 text-sm text-muted-foreground">{s.what}</p>
                </div>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
                  <Button
                    variant={s.id === mine ? "primary" : "secondary"}
                    className={s.id === mine ? "lit" : ""}
                    render={<a href={file.url} aria-label={`Download zack ${latest.version ?? ""} for ${s.name}`} />}
                    nativeButton={false}
                  >
                    Download{latest.version && ` ${latest.version}`}
                  </Button>
                  {file.size && <span className="font-mono text-[13px] text-muted-foreground">{file.size}</span>}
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
              The app tells you when there is a new version and installs it when you press Update now. Every update is signed, and zack refuses one that
              isn't. <A href={`${repo}/releases`}>All versions and what changed</A>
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
  { label: "Changes", href: `${repo}/blob/main/CHANGELOG.md` },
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
        <Metal />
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

/** The name across the page, in metal: the light on it follows the pointer. */
function Metal() {
  const light = useRef<SVGLinearGradientElement>(null);
  const move = (e: React.PointerEvent) => {
    if (e.pointerType !== "mouse" || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const r = e.currentTarget.getBoundingClientRect();
    const [x, y] = [(e.clientX - r.left) / r.width - 0.5, (e.clientY - r.top) / r.height - 0.5];
    light.current?.setAttribute("gradientTransform", `translate(0 ${(y * 0.7).toFixed(3)}) rotate(${(x * -28).toFixed(1)} 0.5 0.5)`);
  };
  return (
    <div aria-hidden className="relative" onPointerMove={move} onPointerLeave={() => light.current?.removeAttribute("gradientTransform")}>
      <svg className="metal absolute size-0">
        <defs>
          <linearGradient ref={light} id="metal" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" />
            <stop offset="0.42" />
            <stop offset="0.5" />
            <stop offset="1" />
          </linearGradient>
        </defs>
      </svg>
      <Wordmark className="h-auto w-full [&_path]:fill-[url(#metal)]" />
    </div>
  );
}
