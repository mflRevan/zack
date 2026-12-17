# Quote

```tsx
import { Quote } from "@zonsh/ui";

export function Placeholder() {
  return (
    <Quote author="Person's name" byline="Role, Organisation" className="max-w-2xl">
      Quote from a real customer goes here.
    </Quote>
  );
}
```

A quote card, shown with the placeholder it carries until a real quote is approved. A quote is an object, so it is a 20px card: Licht at 24–28px under a quiet opening mark, a mono attribution and an optional logo below a hairline.

> **Never invent quotes.** No testimonial, name, role or logo that does not exist or is not approved. Until you have one, use clearly placeholder text — "Quote from a real customer goes here." — so nothing fictional ships. A quote the owner gives you, or the page being redesigned already shows, is theirs to publish: keep its words.

## Usage

```tsx
import { Quote } from "@zonsh/ui";

<Quote author="Person's name" byline="Role, Organisation">
  Quote from a real customer goes here.
</Quote>;
```

The props you'll reach for: `author`, `byline` and `logo`.

## When to use

- A real, approved statement from a customer, reader or partner, attributed by name.
- Not for your own claims dressed as quotes, nor pull quotes from your own copy — use typography.

## Examples

### With logo

The organisation's own mark, in one colour so it takes the ink — with their permission.

```tsx
import { Quote } from "@zonsh/ui";

export function WithLogo() {
  return (
    <Quote
      author="Person's name"
      byline="Role, Organisation"
      logo={
        <span className="inline-flex h-6 items-center rounded-item border border-dashed border-field-edge px-2 font-mono text-[10px] tracking-[0.14em] uppercase">
          Their logo
        </span>
      }
      className="max-w-2xl"
    >
      Quote from a real customer goes here. Use their words, with their approval, and nothing else.
    </Quote>
  );
}
```

### Small

`size="sm"`: 18–20px text and 24px padding, for two or three quotes side by side or one per `Carousel` slide.

```tsx
import { Quote } from "@zonsh/ui";

export function Small() {
  return (
    <ul className="m-0 grid w-full max-w-4xl list-none gap-4 p-0 md:grid-cols-2">
      {["First", "Second"].map((n) => (
        <li key={n} className="flex">
          <Quote size="sm" author="Person's name" byline="Role, Organisation">
            {n} quote from a real customer goes here, in their words and with their approval.
          </Quote>
        </li>
      ))}
    </ul>
  );
}
```

## Props

| Prop       | Type                                             | Default |
| ---------- | ------------------------------------------------ | ------- |
| `children` | `ReactNode` — the quote; `<p>`s are spaced       | —       |
| `author`   | `ReactNode` — who said it                        | —       |
| `byline`   | `ReactNode` — role and organisation              | —       |
| `logo`     | `ReactNode` — a small single-colour logo, 24px tall | —       |
| `cite`     | `string` — source URL, set on `<blockquote>`     | —       |
| `size`     | `"default" \| "sm"` — 24–28px for one quote on its own; 18–20px with 24px padding for quotes side by side or in a carousel | `"default"` |

Renders `<figure>`, `<blockquote>`, `<figcaption>`; figure props are forwarded. For a size in between, set it on the text part: `className="[&_[data-slot=quote-text]]:text-[22px]"`.

## Brand rules

- **Do** use real words from a real person, approved for publication, with their name.
- **Do** keep it to one or two sentences.
- **Don't** invent quotes, names, roles, logos or results, not even as "realistic" demo content.
- **Don't** add star ratings, colour avatars or extra quotation marks.
- **Don't** remove the card material or change the 20px radius. It is an object.

## Accessibility

- `<blockquote>` in `<figure>` with the attribution in `<figcaption>`.
- The opening mark is decorative and `aria-hidden`.
- A logo image needs an `alt` with the organisation's name, or hide it if the byline already names it.

---

- Import: `import { Quote } from "@zonsh/ui"`
- Source: `packages/ui/src/components/quote.tsx`
