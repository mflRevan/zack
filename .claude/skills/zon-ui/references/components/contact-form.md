# Contact form

```tsx
import { Button, Checkbox, Eyebrow, FeatureCallout, FeatureCalloutList, Field, FieldError, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Heading, Input, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Text, Textarea, TwoTone } from "@zonsh/ui";
import { CircleCheckIcon, InboxIcon, MailIcon, MessagesSquareIcon } from "lucide-react";
import * as React from "react";

const TAKEN = "taken@example.com";

const topics = [
  { value: "general", label: "General question" },
  { value: "billing", label: "Billing" },
  { value: "problem", label: "Report a problem" },
  { value: "feedback", label: "Feedback" },
  { value: "other", label: "Something else" },
];

interface Sent {
  name: string;
  email: string;
}

/** A pretend round trip that never resolves after unmount, so no state is set on a dead tree. */
function useFakeRequest() {
  const timer = React.useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  return React.useCallback(
    (ms: number) =>
      new Promise<void>((resolve) => {
        clearTimeout(timer.current);
        timer.current = setTimeout(resolve, ms);
      }),
    [],
  );
}

function firstName(value: unknown) {
  return (
    String(value ?? "")
      .trim()
      .split(/\s+/)[0] ?? ""
  );
}

/** The submit button: keeps its width while pending, with the spinner laid over the label. */
function SubmitButton({ pending, children }: { pending: boolean; children: React.ReactNode }) {
  return (
    <Button type="submit" size="lg" loading={pending} loadingLabel="Sending your message">
      {children}
    </Button>
  );
}

/** Replaces the form once it is sent. Focus moves here so keyboard and screen reader users follow.
 *  The form leaves at once; the confirmation fades in and rises 8px. Focus does not scroll the
 *  page to it: it is only brought into view as far as it has to be. It sits on the page like the
 *  form did, under the same hairline. */
function Confirmation({ sent, onReset }: { sent: Sent; onReset: () => void }) {
  const ref = React.useRef<HTMLElement>(null);
  const id = React.useId();
  React.useEffect(() => {
    const node = ref.current;
    if (!node) return;
    node.focus({ preventScroll: true });
    node.scrollIntoView({ block: "nearest" });
  }, []);

  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-labelledby={id}
      className="flex w-full flex-col items-start gap-5 border-t border-border/60 pt-6 transition-[opacity,translate] duration-[calc(var(--duration-fade)*4/3),calc(var(--duration)*4/3)] ease-(--ease) starting:translate-y-2 starting:opacity-0"
    >
      <p className="m-0 flex items-center gap-2 font-mono text-xs tracking-[0.08em] text-success uppercase">
        <CircleCheckIcon aria-hidden className="size-4" />
        Message sent
      </p>
      {/* What people typed can be one long word: it wraps instead of widening the page. */}
      <Heading level={3} id={id} className="wrap-anywhere">
        Thank you{sent.name ? `, ${sent.name}` : ""}.
      </Heading>
      <Text tone="soft">
        We read every message ourselves and reply to <Mono className="wrap-anywhere">{sent.email}</Mono>.
        There is nothing else to do for now.
      </Text>
      <Button variant="secondary" onClick={onReset}>
        Send another message
      </Button>
    </section>
  );
}

function ConsentField() {
  return (
    <Field name="consent">
      <FieldLabel>
        <Checkbox required />
        <span>
          I agree that you store these details to answer my message, as described in the{" "}
          <a href="#" className="link">
            privacy policy
          </a>
          .
        </span>
      </FieldLabel>
      <FieldError match="valueMissing" className="ps-7">
        Tick this box so we are allowed to reply.
      </FieldError>
    </Field>
  );
}

/** Its own inline box, so it keeps its side of the label when the label's words run the other way. */
function OptionalMark() {
  return (
    <span className="ms-2 inline-block font-mono text-11 font-normal tracking-[0.08em] text-muted-foreground uppercase">
      Optional
    </span>
  );
}

/** The form on the page, under hairlines; `card` sets it in a 20px card instead. */
export function ContactForm({ card = false }: { card?: boolean }) {
  const request = useFakeRequest();
  const emailRef = React.useRef<HTMLInputElement>(null);
  const [pending, setPending] = React.useState(false);
  const [errors, setErrors] = React.useState<Record<string, string>>({});
  const [sent, setSent] = React.useState<Sent | null>(null);
  const [again, setAgain] = React.useState(false);

  // A server error lands on its field: move focus there so it is read out with the message.
  React.useEffect(() => {
    if (errors.email) emailRef.current?.focus();
  }, [errors]);

  async function submit(values: Record<string, unknown>) {
    if (pending) return;
    setPending(true);
    setErrors({});
    await request(900);
    setPending(false);
    const email = String(values.email ?? "").trim();
    if (email.toLowerCase() === TAKEN) {
      setErrors({
        email:
          "We already have an open conversation with this address. Reply to our last email, or use another address.",
      });
      return;
    }
    setSent({ name: firstName(values.name), email });
  }

  return (
    <div className="@container w-full max-w-5xl">
      <div className="grid gap-10 @3xl:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] @3xl:gap-14">
        <div className="flex flex-col gap-8">
          <div className="flex flex-col gap-5">
            <Eyebrow>Contact</Eyebrow>
            <TwoTone>
              {"Send us a message."}
              {"A person will read it."}
            </TwoTone>
            <Text tone="soft">
              Questions, problems and ideas are all welcome. A few lines are enough; we will ask if we need
              more.
            </Text>
          </div>
          <div className="flex flex-col gap-4 border-t border-border/60 pt-6">
            <h3 className="m-0 eyebrow">What happens next</h3>
            <FeatureCalloutList>
              <FeatureCallout icon={<InboxIcon />} label="We read it">
                A person reads your message before anyone replies.
              </FeatureCallout>
              <FeatureCallout icon={<MailIcon />} label="We reply by email">
                With an answer, or with questions if we need more to go on.
              </FeatureCallout>
              <FeatureCallout icon={<MessagesSquareIcon />} label="We follow up">
                If you reported a problem, we write again once it is fixed.
              </FeatureCallout>
            </FeatureCalloutList>
          </div>
        </div>

        <div className="flex min-w-0 flex-col gap-3">
          {sent ? (
            <Confirmation
              sent={sent}
              onReset={() => {
                setSent(null);
                setAgain(true);
              }}
            />
          ) : (
            // On the page, not in a card: two fieldsets, each under a hairline with an eyebrow legend.
            // The legend floats, so it sits below the fieldset's top rule instead of on it.
            <Form
              className={card ? "@container gap-8 surface-card" : "@container gap-8"}
              errors={errors}
              onFormSubmit={submit}
            >
              <Fieldset className="gap-5 border-t border-border/60 pt-6">
                <FieldsetLegend className="float-left mb-0 w-full">About you</FieldsetLegend>
                <div className="grid gap-5 @md:grid-cols-2">
                  <Field name="name">
                    <FieldLabel>Your name</FieldLabel>
                    <Input required autoComplete="name" placeholder="Alex Weber" autoFocus={again} />
                    <FieldError match="valueMissing">Tell us what to call you.</FieldError>
                  </Field>
                  <Field name="email">
                    <FieldLabel>Email</FieldLabel>
                    <Input
                      ref={emailRef}
                      required
                      type="email"
                      autoComplete="email"
                      placeholder="alex@example.com"
                      onChange={() => {
                        if (errors.email) setErrors({});
                      }}
                    />
                    <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
                    <FieldError match="typeMismatch">
                      That does not look like an email address. Check the part after the @.
                    </FieldError>
                    {errors.email ? <FieldError match>{errors.email}</FieldError> : null}
                  </Field>
                </div>

                <Field name="reference">
                  <FieldLabel>
                    Order or account number
                    <OptionalMark />
                  </FieldLabel>
                  <Input autoComplete="off" placeholder="A-10482" />
                </Field>
              </Fieldset>

              <Fieldset className="gap-5 border-t border-border/60 pt-6">
                <FieldsetLegend className="float-left mb-0 w-full">Your message</FieldsetLegend>
                <Field name="topic">
                  <FieldLabel>What is it about?</FieldLabel>
                  <Select items={topics} required>
                    <SelectTrigger>
                      <SelectValue placeholder="Choose the closest fit" />
                    </SelectTrigger>
                    <SelectContent>
                      {topics.map((topic) => (
                        <SelectItem key={topic.value} value={topic.value}>
                          {topic.label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  <FieldError match="valueMissing">Pick one. "Something else" is a fine answer.</FieldError>
                </Field>

                <Field name="message">
                  <FieldLabel>Your message</FieldLabel>
                  <Textarea
                    required
                    minLength={20}
                    placeholder="How can we help? If something went wrong, what did you expect to happen?"
                  />
                  <FieldError match="valueMissing">
                    A sentence or two helps us answer the first time.
                  </FieldError>
                  <FieldError match="tooShort">
                    A little more detail, please: at least 20 characters.
                  </FieldError>
                </Field>
              </Fieldset>

              <div className="flex flex-col gap-6 border-t border-border/60 pt-6">
                <ConsentField />

                <FormActions>
                  <SubmitButton pending={pending}>Send message</SubmitButton>
                </FormActions>
              </div>
            </Form>
          )}
          <p className="m-0 font-mono text-xs text-muted-foreground">
            Demo: nothing is sent. Use {TAKEN} to see an error from the server.
          </p>
        </div>
      </div>
    </div>
  );
}
```

A contact section: a two-tone Licht headline and what happens after sending on the left; on the right the form, on the page, in two hairline fieldsets, then consent and submit. Submit empty for the client checks, send from `taken@example.com` for a server error on the email field, or send properly to see the confirmation. Nothing is sent.

## Usage

- **`Form` with `errors` and `onFormSubmit`** — checks, values by field name, server errors under their fields.
- **`Fieldset` + `Field`** — hairline groups; a visible label and one `FieldError` per problem.
- **`FormActions` + `Button loading`** — the one primary, keeping its width while it sends.

Adapt the fields, topics and "what happens next" lines — promise only what you keep.

```tsx
import { Button, Field, FieldError, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, TwoTone } from "@zonsh/ui";

// A sketch: `Confirmation`, `submit` and the state are written out in full in the example above.
<div className="@container">
  <div className="grid gap-10 @3xl:grid-cols-[minmax(0,5fr)_minmax(0,7fr)]">
    <TwoTone>
      {"Send us a message."}
      {"A person will read it."}
    </TwoTone>
    {sent ? (
      <Confirmation sent={sent} onReset={() => setSent(null)} />
    ) : (
      <Form className="gap-8" errors={errors} onFormSubmit={submit}>
        <Fieldset className="gap-5 border-t border-border/60 pt-6">
          <FieldsetLegend>About you</FieldsetLegend>
          <Field name="email">
            <FieldLabel>Email</FieldLabel>
            <Input required type="email" autoComplete="email" />
            <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
            <FieldError match="typeMismatch">That does not look like an email address.</FieldError>
            {errors.email ? <FieldError match>{errors.email}</FieldError> : null}
          </Field>
        </Fieldset>
        {/* Your message: topic Select, message Textarea; consent Checkbox under a hairline */}
        <FormActions>
          <Button type="submit" size="lg" loading={pending} loadingLabel="Sending your message">
            Send message
          </Button>
        </FormActions>
      </Form>
    )}
  </div>
</div>;
```

Return server errors as `{ email: "…" }` and pass them to `errors`; render them with `<FieldError match>` so they don't double the client messages, and clear one when its field changes. Two columns from `@3xl` of its container, so it stacks in a narrow pane too.

## When to use

- The contact or support section closing a page, or a `/contact` page; it stacks in a narrow column or dialog.
- A call to action with no fields is one button linking to the form; don't repeat the form.

## Examples

### Card

In a 20px card, where the form is the one thing on the page to fill in.

```tsx
import { Button, Checkbox, Eyebrow, FeatureCallout, FeatureCalloutList, Field, FieldError, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Heading, Input, Mono, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Text, Textarea, TwoTone } from "@zonsh/ui";
import { CircleCheckIcon, InboxIcon, MailIcon, MessagesSquareIcon } from "lucide-react";
import * as React from "react";

// TAKEN, topics, Sent, useFakeRequest, firstName, SubmitButton, Confirmation, ConsentField, OptionalMark: as in the first example on this page that uses them.

/** The form on the page, under hairlines; `card` sets it in a 20px card instead. */
function ContactForm({ card = false }: { card?: boolean }) {
  const request = useFakeRequest();
  const emailRef = React.useRef<HTMLInputElement>(null);
  const [pending, setPending] = React.useState(false);
  const [errors, setErrors] = React.useState<Record<string, string>>({});
  const [sent, setSent] = React.useState<Sent | null>(null);
  const [again, setAgain] = React.useState(false);

  // A server error lands on its field: move focus there so it is read out with the message.
  React.useEffect(() => {
    if (errors.email) emailRef.current?.focus();
  }, [errors]);

  async function submit(values: Record<string, unknown>) {
    if (pending) return;
    setPending(true);
    setErrors({});
    await request(900);
    setPending(false);
    const email = String(values.email ?? "").trim();
    if (email.toLowerCase() === TAKEN) {
      setErrors({
        email:
          "We already have an open conversation with this address. Reply to our last email, or use another address.",
      });
      return;
    }
    setSent({ name: firstName(values.name), email });
  }

  return (
    <div className="@container w-full max-w-5xl">
      <div className="grid gap-10 @3xl:grid-cols-[minmax(0,5fr)_minmax(0,7fr)] @3xl:gap-14">
        <div className="flex flex-col gap-8">
          <div className="flex flex-col gap-5">
            <Eyebrow>Contact</Eyebrow>
            <TwoTone>
              {"Send us a message."}
              {"A person will read it."}
            </TwoTone>
            <Text tone="soft">
              Questions, problems and ideas are all welcome. A few lines are enough; we will ask if we need
              more.
            </Text>
          </div>
          <div className="flex flex-col gap-4 border-t border-border/60 pt-6">
            <h3 className="m-0 eyebrow">What happens next</h3>
            <FeatureCalloutList>
              <FeatureCallout icon={<InboxIcon />} label="We read it">
                A person reads your message before anyone replies.
              </FeatureCallout>
              <FeatureCallout icon={<MailIcon />} label="We reply by email">
                With an answer, or with questions if we need more to go on.
              </FeatureCallout>
              <FeatureCallout icon={<MessagesSquareIcon />} label="We follow up">
                If you reported a problem, we write again once it is fixed.
              </FeatureCallout>
            </FeatureCalloutList>
          </div>
        </div>

        <div className="flex min-w-0 flex-col gap-3">
          {sent ? (
            <Confirmation
              sent={sent}
              onReset={() => {
                setSent(null);
                setAgain(true);
              }}
            />
          ) : (
            // On the page, not in a card: two fieldsets, each under a hairline with an eyebrow legend.
            // The legend floats, so it sits below the fieldset's top rule instead of on it.
            <Form
              className={card ? "@container gap-8 surface-card" : "@container gap-8"}
              errors={errors}
              onFormSubmit={submit}
            >
              <Fieldset className="gap-5 border-t border-border/60 pt-6">
                <FieldsetLegend className="float-left mb-0 w-full">About you</FieldsetLegend>
                <div className="grid gap-5 @md:grid-cols-2">
                  <Field name="name">
                    <FieldLabel>Your name</FieldLabel>
                    <Input required autoComplete="name" placeholder="Alex Weber" autoFocus={again} />
                    <FieldError match="valueMissing">Tell us what to call you.</FieldError>
                  </Field>
                  <Field name="email">
                    <FieldLabel>Email</FieldLabel>
                    <Input
                      ref={emailRef}
                      required
                      type="email"
                      autoComplete="email"
                      placeholder="alex@example.com"
                      onChange={() => {
                        if (errors.email) setErrors({});
                      }}
                    />
                    <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
                    <FieldError match="typeMismatch">
                      That does not look like an email address. Check the part after the @.
                    </FieldError>
                    {errors.email ? <FieldError match>{errors.email}</FieldError> : null}
                  </Field>
                </div>

                <Field name="reference">
                  <FieldLabel>
                    Order or account number
                    <OptionalMark />
                  </FieldLabel>
                  <Input autoComplete="off" placeholder="A-10482" />
                </Field>
              </Fieldset>

              <Fieldset className="gap-5 border-t border-border/60 pt-6">
                <FieldsetLegend className="float-left mb-0 w-full">Your message</FieldsetLegend>
                <Field name="topic">
                  <FieldLabel>What is it about?</FieldLabel>
                  <Select items={topics} required>
                    <SelectTrigger>
                      <SelectValue placeholder="Choose the closest fit" />
                    </SelectTrigger>
                    <SelectContent>
                      {topics.map((topic) => (
                        <SelectItem key={topic.value} value={topic.value}>
                          {topic.label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  <FieldError match="valueMissing">Pick one. "Something else" is a fine answer.</FieldError>
                </Field>

                <Field name="message">
                  <FieldLabel>Your message</FieldLabel>
                  <Textarea
                    required
                    minLength={20}
                    placeholder="How can we help? If something went wrong, what did you expect to happen?"
                  />
                  <FieldError match="valueMissing">
                    A sentence or two helps us answer the first time.
                  </FieldError>
                  <FieldError match="tooShort">
                    A little more detail, please: at least 20 characters.
                  </FieldError>
                </Field>
              </Fieldset>

              <div className="flex flex-col gap-6 border-t border-border/60 pt-6">
                <ConsentField />

                <FormActions>
                  <SubmitButton pending={pending}>Send message</SubmitButton>
                </FormActions>
              </div>
            </Form>
          )}
          <p className="m-0 font-mono text-xs text-muted-foreground">
            Demo: nothing is sent. Use {TAKEN} to see an error from the server.
          </p>
        </div>
      </div>
    </div>
  );
}

export function Card() {
  return <ContactForm card />;
}
```

## The parts

| Part                                   | Page         | Job                                                                          |
| -------------------------------------- | ------------ | ---------------------------------------------------------------------------- |
| `Form`, `FormActions`                  | Form         | Runs the checks on submit, maps server errors by name, holds the submit      |
| `Field`, `FieldLabel`, `FieldError`    | Field        | A visible label for every control and a specific message for each problem    |
| `Fieldset`, `FieldsetLegend`           | Field        | The two groups of the form, each named by an eyebrow legend under a hairline |
| `Input`                                | Input        | Name, email and the optional order or account number                         |
| `Select`                               | Select       | The topic, with "Something else" as a real answer                            |
| `Textarea`                             | Textarea     | The message, at least 140px and resizable                                    |
| `Checkbox`                             | Checkbox     | Consent, with the privacy policy linked in its label                         |
| `Button`                               | Button       | The one primary, which keeps its width while it is `loading`                 |
| `TwoTone`, `Eyebrow`, `Text`, `Mono`   | Typography   | The headline pair, the section label and the reading copy                    |
| `FeatureCalloutList`, `FeatureCallout` | Feature List | What happens after sending, as mono-keyed lines under a hairline             |

## Brand rules

- **Do** keep one primary: "Send message". "Send another message" and a "Contact us" button elsewhere are `secondary`.
- **Do** say what happens after sending, and nothing you cannot keep: no reply times, no "trusted by", no numbers.
- **Do** mark the optional field, not the required ones, and accept "Something else" as a topic.
- **Do** use the success green only with its icon and the words "Message sent"; the rest of the confirmation stays neutral.
- **Don't** box the form or its column; headline, whitespace and hairlines carry the structure.
- **Don't** disable the submit to signal errors. Let people submit and show what is missing, field by field.

## Accessibility

- Every control has a visible `FieldLabel`; placeholders are examples. Each error is linked to its control through `aria-describedby` and uses colour and text.
- On an invalid submit, focus moves to the first invalid field; a server error moves focus to its field, so its message is read with it.
- While sending, the submit is `aria-busy` and its spinner says "Sending your message"; repeat clicks are ignored.
- The confirmation is a labelled region that takes focus when it replaces the form; it fades in and rises 8px, the form leaves at once, and it scrolls only as far as needed. "Send another message" returns focus to the first field.
