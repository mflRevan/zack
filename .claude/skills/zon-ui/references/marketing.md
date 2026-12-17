# Marketing pages: landing pages, waitlists, shops and product pages

How to compose a zon marketing page — a home page, a landing page, a waitlist, a shop's front, a
product or campaign page — from the library. Read it with the brand guide (`brand.md`); this is
composition, not new rules. Not for app screens: a dashboard or a CRM has its own frame
(`SidebarProvider`).

## Compose for the product, not for zon.sh

zon.sh is **one** page built in this system, not the template for every page. Pages that copy its
outline — numbered "01 / …" sections, three columns of icons, an FAQ accordion and the night footer
with the horizon — all look the same, whatever they sell. The system is the material, the type, the
hairlines and the voice; the outline belongs to the product.

1. **Write the outline from the reader's questions**, in their order: what is it, is it for me, how
   does it work, what does it cost, can I trust it, how do I start. Drop the ones the product doesn't
   need; a waitlist may be three sections, a shop's front two.
2. **Pick a pattern per section by its content** (the tables below), not by habit: steps are a
   numbered list, specifications a two-column list, one feature that matters most a bento cell with
   a live preview, a product a card with its photo.
3. **Vary the rhythm.** No two neighbouring sections share a shape. Alternate open and dense, text
   and picture, left-aligned and centred; let one section run on a square `surface-container`
   region or the night ground for contrast. Three `FeatureList`s in a row in the same layout is the
   failure this guide exists to prevent.
4. **Choose the hero and the footer last**, from the variants below, to fit what the page asks of
   the reader.

What the zon.sh outline uses — the "NN / Eyebrow" section label, the isometric figure, the
accordion FAQ, the night footer — is fine **once, where it fits**. None of it is required. A
section label can be a plain eyebrow ("How it works"), the heading alone, or nothing.

## Rules

- **One primary per view, where the reader acts.** The core rule holds on a long page too: at
  most one primary is in sight at a time, read as a screenful. The page's main action is the
  primary where the reader acts on it. On a waitlist, sign-up or shop that is the hero (the email
  field and its button, "Add to cart"), and the same action asked again further down — the
  footer's included — is `secondary` and leads back to it. On a page that ends in a conversation
  ("Get in touch", "Book a demo"), the primary is the closing call to action, and the hero's
  button is a `secondary` that names its destination ("See the components"). A section that is a
  task of its own — the plans of the `Pricing` block, a contact form — is its own view and keeps
  its one primary ("Start with Team", "Send message"); keep it a screenful away from the page's
  other primary, so two never meet. The header never holds one.
- **Honest copy.** A plain statement as the headline, its echo in muted ink if it has one; one
  sentence about what the product is as the lead. No pressure copy ("Act now", "Limited spots"),
  no promised results, no invented metrics, customers, logos, quotes, ratings or testimonials. Sample data in
  a product preview reads as sample data. The rule is about inventing: quotes, logos, ratings, team
  and figures the owner gives you, or that the page being redesigned already has, are kept as they
  are. Facts you can't know — how it treats data, privacy and security, prices, dates and delivery,
  platforms and integrations, any number, and features beyond the brief — go in as marked
  placeholders for the owner to confirm, and are listed in your summary, never stated as fact.
  What follows plainly from the brief ("tidy notes" for a notes app) is written as it is. A
  placeholder is mono, in the warning ink, in the sentence where the fact goes:
  `Free while in beta, then <Mono className="text-warning">[To confirm: monthly price]</Mono>.` It
  reads as unfinished on purpose, so nobody ships it by mistake; one search for "To confirm" finds
  them all.
- **Pictures by meaning, uncoloured.** One figure per view: an `Illustration` from
  `@zonsh/ui/illustration` chosen by meaning (browse `illustrations`), a labelled sample of the
  product built from the library's components, or — in a shop — real photos of the product in
  their frames. Never a photo behind the headline, never a coloured grid or a glow.
- **Type.** Licht Light (`display`, weight 300) for headlines, mixed case; Licht Sans for leads,
  body and controls; Licht Mono for eyebrows, indices, prices in tables and the legal row.
- **Size by the section, not the window.** Make the hero and the footer size containers
  (`@container/hero`, `@container`) and step type and spacing with container queries, so they read
  the same full screen, in a column and in a phone-sized frame. On a page that is always the full
  window, `TwoTone` and `Display` (which follow the window) do the same job.
- **Hairlines before boxes.** Sections are not cards. Objects that stand alone — a product, a plan
  card, a real quote — may be cards; never a row of cards to hold paragraphs.
- **Your own mark.** For a product that isn't zon, pass `Wordmark` (from `@zonsh/ui/brand`) to
  `SiteHeader`'s `logo`: `<Wordmark href="/" mark={<YourMark />}>Name</Wordmark>` sets your SVG
  mark beside the name in Licht Light, sized and spaced like `Logo`. Use it for the name anywhere a
  logo goes (a shop's bar, a sidebar, above a sign-in card) rather than styling a `<span>`. `Logo`
  is the zon crescent only.

## The page

1. **`SiteHeader`** — sticky; the mark, the site's links, quiet actions (`ThemeToggle`, a cart or
   account button). No primary button in the header.
2. **The opening view** — one of the hero variants.
3. **Sections** — one idea each, under a hairline, each in the pattern its content calls for.
4. **The footer** — one of the footer patterns; its legal row is always the last thing on the page.

## Hero variants

| Variant                 | Looks like                                                                                                        | Use it when                                                                                           |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| **Split with a figure** | Eyebrow, two-tone headline, lead, a button on one side; one illustration on the other, on a faint blueprint grid.  | The product is an idea or a service with nothing on screen to show yet.                               |
| **Product first**       | Headline and lead centred above, then a wide sample of the product — a `surface-card` built from real components. | The product is software with an interface; showing it beats describing it.                            |
| **Centred statement**   | A large centred headline, one lead line, the action, and nothing else; generous space above and below.            | The idea fits in one sentence: a manifesto, a launch, a waitlist.                                     |
| **Editorial**           | A very large left-aligned headline over the full column, the lead and the action in a narrow column beside it, under a hairline. | A studio, a publication, a craft product — where the type is the picture.                             |
| **With the form**       | Any of the above with the conversion in it: an email field and its button in one row (stacked on a phone).        | A waitlist, a newsletter, a free sign-up. The button is the view's primary.                             |

Shared rules:

- The headline is the page's `h1`; its two lines are spans in one heading, the second in
  `text-muted-foreground` and starting with a space so screen readers keep them apart. 44px, 60px
  once the hero is `@xl` wide (or `Display`, which follows the window).
- One entrance, on load, with the `ep-reveal` keyframes: the eyebrow and headline rise 12px as they
  fade in, the lead follows at ~100ms, the action at ~160ms rising 8px, the picture only fades.
  Write delays as fractions of `--duration-reveal` (`calc(var(--duration-reveal) * 0.24)`) so
  reduced motion, where it is 0, shows the page at once. The header doesn't animate.
- A backdrop (`blueprint`, `dots`, `AsciiField`) is decorative (`aria-hidden`,
  `pointer-events-none`) and masked with a radial gradient so it fades out at the edges. Use one at
  most, and not on every page of a site.

### Split with a figure

Two columns from `@3xl` (text, then a 20–24rem figure); stacked and centred below that, with the
figure at most 16rem.

```tsx
import { Button, Container, Eyebrow, Lead, SiteHeader, ThemeToggle } from "@zonsh/ui";
import { Logo } from "@zonsh/ui/brand";
import { Illustration } from "@zonsh/ui/illustration";

const reveal = (delay: number, rise = 12) =>
  `[--reveal-distance:${rise}px] animate-[ep-reveal_var(--duration-reveal)_var(--ease)_calc(var(--duration-reveal)*${delay})_both]`;

<div className="@container/hero bg-background text-foreground">
  <SiteHeader logo={<Logo href="/" />} links={links} actions={<ThemeToggle />} />
  <main>
    <section aria-labelledby="hero-title" className="relative isolate">
      <div
        aria-hidden
        className="blueprint pointer-events-none absolute inset-0 -z-1 [mask-image:radial-gradient(ellipse_75%_90%_at_50%_45%,#000_35%,transparent_85%)]"
      />
      <Container className="grid items-center gap-10 py-[clamp(2.5rem,5cqw,4rem)] @3xl/hero:grid-cols-[minmax(0,1fr)_minmax(0,20rem)]">
        <div className="flex flex-col items-start gap-5">
          <Eyebrow className={reveal(0)}>zon/ui</Eyebrow>
          <h1 id="hero-title" className={`display text-[44px] @xl/hero:text-[60px] ${reveal(0)}`}>
            <span className="block">Quiet interfaces.</span>
            <span className="block text-muted-foreground"> Built from one material.</span>
          </h1>
          <Lead className={reveal(0.24)}>Base UI components in one monochrome material, set in Licht.</Lead>
          <Button size="lg" variant="secondary" render={<a href="/components" />} nativeButton={false} className={reveal(0.38, 8)}>
            See the components
          </Button>
        </div>
        <Illustration name="iso/platform" className={`w-full max-w-[16rem] justify-self-center @3xl/hero:max-w-none ${reveal(0, 0)}`} />
      </Container>
    </section>
    {/* the page's sections */}
  </main>
</div>;
```

### Product first

The headline block is centred and narrow (`max-w-[44rem] mx-auto text-center`); the sample sits
below it at the full column width, as a `surface-card` labelled with an eyebrow ("Example note",
"Sample project") so nobody takes it for a real account. Build it from the library — `Item`,
`Table`, `Checkbox`, `Tag`, `AvatarGroup` — not from a screenshot, so it follows the theme and stays
sharp. One sample, not a collage of them.

### Centred statement and editorial

The centred statement is the headline (`Display`, or `display` at 56–72px), one `Lead` and the
action, centred, with `py-[clamp(5rem,12cqw,9rem)]` around them and no picture. The editorial hero
sets the headline left-aligned across the column at 64–96px, then a hairline, then a two-column row
from `@3xl`: the lead on the left, the action on the right.

### With the form

`Form` gives the row what a waitlist needs: the browser's checks with your words, a server error
under the field it is about, focus on the first problem, and a re-check as people correct it.

```tsx
import { Button, Field, FieldDescription, FieldError, FieldLabel, Form, Input } from "@zonsh/ui";
import * as React from "react";

function Waitlist() {
  const [errors, setErrors] = React.useState<Record<string, string>>({});
  const [pending, setPending] = React.useState(false);
  const [joined, setJoined] = React.useState<string | null>(null);
  const done = React.useRef<HTMLParagraphElement>(null);
  React.useEffect(() => done.current?.focus(), [joined]);

  async function join(values: { email?: string }) {
    setPending(true);
    // Your endpoint: it answers { email: "…" } for an address it can't take.
    const result = await joinWaitlist(String(values.email));
    setPending(false);
    if (result.errors) setErrors(result.errors);
    else setJoined(String(values.email));
  }

  if (joined)
    return (
      <p ref={done} tabIndex={-1} role="status" className="text-foreground-soft">
        You're on the list. We'll write to {joined} when your place opens.
      </p>
    );
  return (
    <Form errors={errors} onFormSubmit={join} className="w-full max-w-md">
      <Field name="email">
        <FieldLabel>Your work email</FieldLabel>
        <div className="flex flex-col gap-2 sm:flex-row">
          <Input
            type="email"
            required
            autoComplete="email"
            placeholder="you@company.com"
            className="sm:flex-1"
            onChange={() => setErrors({})}
          />
          <Button type="submit" loading={pending} loadingLabel="Joining the waitlist">
            Join the waitlist
          </Button>
        </div>
        <FieldDescription>One email when your place opens. No newsletter.</FieldDescription>
        <FieldError match="valueMissing">Enter your email address.</FieldError>
        <FieldError match="typeMismatch">Enter an email address, like you@company.com.</FieldError>
        {errors.email ? <FieldError match>{errors.email}</FieldError> : null}
      </Field>
    </Form>
  );
}
```

The field and the button are both 38px (an `Input` has no 46px size, so the button doesn't take
`size="lg"` here). The form sits on the page, not in a card. After sending, the line that replaces
it is focused and in a polite live region (`role="status"`).

## Section patterns

Choose by what the section holds. Each pattern names the components that build it.

| The section holds                                   | Pattern                                                                                                                                                                         |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Three to six parallel features of the same weight   | `FeatureList` `layout="grid"` — the default; use it once per page at most.                                                                                                      |
| One feature that matters most, and a few beside it  | `FeatureList` `layout="bento"` — the main one a `large` cell with a live preview built from components.                                                                        |
| Features that each need a picture                   | `FeatureList` `layout="rows"` — text beside an illustration filling a `FeatureFigure`, sides alternating.                                                                            |
| Steps in order: how it works, how to start          | `FeatureList` `layout="index"` — large Licht numerals. Or `Stepper` for a flow on the page itself.                                                                              |
| Specifications, what's included, terms, delivery    | `FeatureList` `layout="split"` — title left, body right; or a `Table` when there are columns to compare.                                                                       |
| A short list of problems or reasons                 | `FeatureCalloutList` — a mono key, an em dash, one line each — beside a heading.                                                                                               |
| One idea to land                                    | A statement: one Licht sentence at 32–48px across the column, nothing else, between hairlines. Your own words, not a quote.                                                    |
| Real figures                                        | Editorial facts (brand guide › Numbers): up to three large Licht numerals with a unit word and one plain sentence. Only numbers that are true and sourced; otherwise leave it out. |
| Products to buy                                     | A grid of photos, each the object: an `AspectRatio` (1:1 or 4:5) in a 20px frame, under it the name in Licht, the price in mono and one line, the name the one action. No box around them; see the Shop block. |
| Plans and prices                                    | The `Pricing` block — a period toggle, plans as cards or hairline columns, a comparison table.                                                                                  |
| A product shown working                             | A `surface-card` sample built from components, a `VideoPlayer` clip, or a `Carousel` of a few real screens.                                                                    |
| Questions people ask                                | See FAQ below.                                                                                                                                                                   |
| A history or a changelog                            | `Timeline`, the changelog style.                                                                                                                                                  |
| A real quote, with permission                       | `Quote`. Never invented, never a wall of them.                                                                                                                                   |

### Trust without social proof

A new product has no logos or testimonials, and must not invent any. Earn trust with what is true:

- **How it works underneath** — an `index` list or a `rows` list of what happens to the reader's
  data, money or order, step by step.
- **The terms in plain words** — a `split` list: where data is stored, how to cancel, what it costs
  after the trial, how delivery and returns work.
- **Who makes it** — a short paragraph and a name, a city, a way to reach a person.
- **Proof you can check** — the public docs, the changelog, a status page, the source, a free plan.

### FAQ, and alternatives to the accordion

- **Two to five questions:** answer them in the open — a `split` list with the question as the title
  and the answer as the body. Nobody has to click to read four sentences.
- **Six to twelve:** an `Accordion` beside a heading (heading left, accordion right from `md`).
- **More, or grouped:** headings per topic and the questions under each; link to a help page rather
  than growing the page.
- Better still, answer the question in the section it belongs to (price questions under pricing,
  data questions under privacy) and skip the FAQ.

### Call-to-action bands

A page's last section often asks for the action again. Pick one band, not all of them:

- **Inline band** — between hairlines: a Licht line on the left, the action on the right, wrapping
  below it on a phone. Quiet; for the middle of a long page.
- **Region band** — a full-width square `surface-container` region with the headline, one sentence
  and the action centred. For the end of a light page.
- **Night CTA** — the night footer below. It is the strongest and the most recognisably zon.sh; use
  it on a home page, not on every page of a site.

## Footer patterns

Every footer ends with the **legal row** under a hairline: the year and the name, imprint and
privacy in 11px uppercase mono with 24px targets (`-my-1 inline-flex min-h-6 items-center py-1`),
and a ghost `icon-sm` "Back to top" button that scrolls up (instantly under reduced motion) and
moves focus to the page's first control. Nothing comes after it. Keep the footer outside `<main>`
so it is the page's `contentinfo`, with its links in a `nav` named "Footer".

| Pattern            | Looks like                                                                                                                  | Use it for                                                                                                 |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| **Night CTA**      | The night ground whatever the theme: the page's closing call to action and one row of Licht links over the horizon drawing; the legal row under the horizon, at the very bottom. | A home page or a launch page that ends in one action. The most dramatic; once per site.                    |
| **Link columns**   | On the page ground under a hairline: the name and one line on the left, two to four mono-titled link columns on the right, then the legal row. | A site with several pages: product, company, help. The everyday choice.                                    |
| **Compact**        | One line under a hairline: the year and name on one side, a few mono links on the other.                                    | Docs, legal pages, an app's public pages, a single-page waitlist where the hero already carries the action. |
| **Big wordmark**   | A line about the product and a row of links, then the product's name in Licht set across the whole column, then the legal row. | A brand with a strong name and little to link to: a studio, a shop, a launch.                              |

The legal row, shared by the patterns:

```tsx
import { Button } from "@zonsh/ui";
import { ArrowUpIcon } from "lucide-react";

function backToTop() {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  window.scrollTo({ top: 0, behavior: reduce ? "auto" : "smooth" });
  document.querySelector<HTMLElement>("a[href], button")?.focus({ preventScroll: true });
}

function LegalRow({ name, className = "" }: { name: string; className?: string }) {
  const link = "-my-1 inline-flex min-h-6 items-center py-1 transition-colors duration-(--duration-fade) hover:text-foreground";
  return (
    <div className={`flex items-center justify-between gap-4 font-mono text-[11px] tracking-[0.14em] text-muted-foreground uppercase ${className}`}>
      <div className="flex min-w-0 flex-col gap-x-5 gap-y-2 sm:flex-row sm:items-center">
        <span>© 2026 {name}</span>
        <span className="flex flex-wrap gap-x-5">
          <a href="/imprint" className={link}>Imprint</a>
          <a href="/privacy" className={link}>Privacy</a>
        </span>
      </div>
      <Button size="icon-sm" variant="ghost" aria-label="Back to top" onClick={backToTop}>
        <ArrowUpIcon />
      </Button>
    </div>
  );
}
```

Put the hairline on the row inside `Container` (`<Container><LegalRow className="pt-5 pb-6 hairline" /></Container>`),
not on the `Container` itself, so the rule lines up with the text above it.

### Night CTA

- `theme-night` on the footer: the `#040404` ground in either theme. Set `--page-bg` _outside_ the
  night scope; a 128px gradient at the top reads it so the night fades in from the page above.
- The call to action: a `section` named by its `h2` — 32 / 40 / 48px at `@lg` / `@3xl`, two lines
  like the hero's — one sentence in `text-foreground-soft`, a 46px button (the primary only when
  this is where the reader acts) and at most one `secondary` beside it.
- Links: one centred row in Licht (`font-heading font-light`, 17px, `text-foreground-soft`, hover
  to `foreground`).
- The horizon (`DrawingHorizon` from `@zonsh/ui/drawing`, which keeps the other drawings out of the build) is a full-width 2:1 band **in the flow**, pulled up by `37.5cqw` so its rim
  crests just below the links. The legal row comes **after** it, under the horizon: it rises into
  the planet's dark body to sit `max(1.5rem, 8cqw)` below the crest — clear of the rim where it
  curves down to the edges — and is the last thing on the page. Never put the legal row above the
  rim.

```tsx
import { Button, Container } from "@zonsh/ui";
import { DrawingHorizon } from "@zonsh/ui/drawing";
import { ArrowRightIcon } from "lucide-react";

<div className="bg-background [--page-bg:var(--background)]">
  <footer className="theme-night @container relative isolate overflow-hidden bg-background text-foreground">
    <div aria-hidden className="pointer-events-none absolute inset-x-0 top-0 h-32 bg-[linear-gradient(to_bottom,var(--page-bg),transparent)]" />
    <Container className="relative pt-16 pb-[max(3rem,6cqw)] text-center">
      <section aria-labelledby="footer-cta" className="mx-auto flex max-w-[44rem] flex-col items-center gap-5">
        <h2 id="footer-cta" className="display text-[32px] @lg:text-[40px] @3xl:text-[48px]">
          <span className="block">Less noise.</span>
          <span className="block text-muted-foreground"> More signal.</span>
        </h2>
        <p className="text-foreground-soft">Tell us what you are working on. We will say plainly whether we can help.</p>
        <Button size="lg" render={<a href="/contact" />} nativeButton={false}>
          Get in touch
          <ArrowRightIcon className="rtl:-scale-x-100" />
        </Button>
      </section>
      <nav aria-label="Footer" className="mt-12">
        <ul className="m-0 flex list-none flex-wrap justify-center gap-x-8 gap-y-3 p-0">
          {links.map((l) => (
            <li key={l.href}>
              <a href={l.href} className="font-heading text-[17px] font-light text-foreground-soft transition-colors duration-(--duration-fade) hover:text-foreground">
                {l.label}
              </a>
            </li>
          ))}
        </ul>
      </nav>
    </Container>
    {/* The horizon, in the flow: its rim crests just under the links. */}
    <DrawingHorizon className="pointer-events-none relative -z-1 -mt-[37.5cqw] aspect-[2/1] w-full" />
    {/* The legal row, under the horizon, at the very bottom. */}
    <Container className="relative mt-[calc(max(1.5rem,8cqw)-12.5cqw)]">
      <LegalRow name="Northwind" className="pt-5 pb-6 hairline" />
    </Container>
  </footer>
</div>;
```

### Link columns

```tsx
import { Container } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";

<footer className="@container">
  <Container>
    <div className="grid gap-12 pt-14 pb-12 hairline @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
      <div className="flex max-w-xs flex-col gap-3">
        <Wordmark href="/" size={22} className="self-start">Northwind</Wordmark>
        <p className="text-[15px] leading-relaxed text-foreground-soft">Deploys and previews for small teams, run from Hamburg.</p>
      </div>
      <nav aria-label="Footer" className="grid grid-cols-2 gap-x-8 gap-y-10 @lg:grid-cols-3">
        {columns.map((col) => (
          <div key={col.title} className="flex flex-col gap-4">
            <h2 className="eyebrow">{col.title}</h2>
            <ul className="m-0 flex list-none flex-col gap-2.5 p-0">
              {col.links.map((l) => (
                <li key={l.href}>
                  <a href={l.href} className="text-[15px] text-foreground-soft transition-colors duration-(--duration-fade) hover:text-foreground">{l.label}</a>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </nav>
    </div>
    <LegalRow name="Northwind" className="pt-5 pb-6 hairline" />
  </Container>
</footer>;
```

### Compact

```tsx
<footer>
  <Container>
    <div className="flex flex-col gap-3 pt-5 pb-6 font-mono text-[11px] tracking-[0.14em] text-muted-foreground uppercase hairline sm:flex-row sm:items-center sm:justify-between">
      <span>© 2026 Northwind</span>
      <nav aria-label="Footer">
        <ul className="m-0 flex list-none flex-wrap items-center gap-x-5 gap-y-2 p-0">
          {/* Docs, Status, Imprint, Privacy — each a link with a 24px target */}
        </ul>
      </nav>
    </div>
  </Container>
</footer>;
```

### Big wordmark

The name is decorative (`aria-hidden`; the legal row says it), one line, in Licht Light, sized in
`cqw` of its own size container so it spans the column at every width. Tune the size to the name:
`22.5cqw` fits "Northwind"; a shorter name takes more, a longer one less. Never bold it, never
colour it, never let it scroll sideways.

```tsx
<footer>
  <Container>
    <div className="flex flex-col gap-8 pt-14 hairline md:flex-row md:items-end md:justify-between">
      <p className="m-0 max-w-sm font-heading text-[24px] leading-[1.2] font-light tracking-[-0.02em] text-foreground-soft">
        Deploys and previews for small teams.
      </p>
      <nav aria-label="Footer">{/* one row of Licht Sans links, 15px */}</nav>
    </div>
    <div aria-hidden className="@container mt-12 mb-8 select-none">
      <p className="m-0 font-heading text-[22.5cqw] leading-[0.78] font-light tracking-[-0.045em] whitespace-nowrap">Northwind</p>
    </div>
    <LegalRow name="Northwind" className="pt-5 pb-6 hairline" />
  </Container>
</footer>;
```

## Accessibility

- The hero's headline is the page's `h1`; section and footer headings are `h2`. Each two-line
  headline is one heading.
- Landmarks: the header (its links a `nav` named "Main", the current page `aria-current`), `<main>`,
  and the footer as `contentinfo` with its own `nav` named "Footer".
- Grids, figures, gradients, the horizon and a big wordmark are decorative: `aria-hidden`, no
  pointer.
- A live product sample in a hero or a bento cell holds real controls: label them, and keep them
  few.
- In a right-to-left page both mirror; arrows point the way the text runs (`rtl:-scale-x-100`).
