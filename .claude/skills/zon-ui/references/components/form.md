# Form

```tsx
import { Button, Checkbox, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, Input, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Textarea } from "@zonsh/ui";
import { ArrowRightIcon } from "lucide-react";
import * as React from "react";

const topics = [
  { value: "order", label: "An order I placed" },
  { value: "shipping", label: "Shipping and delivery" },
  { value: "returns", label: "Returns and refunds" },
  { value: "product", label: "A question about a product" },
  { value: "other", label: "Something else" },
];

export function ContactForm() {
  const [sentTo, setSentTo] = React.useState<string | null>(null);

  if (sentTo) {
    return (
      <div className="flex w-full max-w-xl flex-col gap-3 surface-card">
        <p className="eyebrow">Message sent</p>
        <p className="display text-3xl">Thank you, {sentTo}.</p>
        <p className="text-muted-foreground">We will reply by email. Nothing else to do for now.</p>
        <Button variant="secondary" className="self-start" onClick={() => setSentTo(null)}>
          Write another message
        </Button>
      </div>
    );
  }

  return (
    <Form
      className="@container w-full max-w-xl surface-card"
      onFormSubmit={(values) => setSentTo(String(values.name).split(" ")[0] ?? "")}
    >
      <Field name="name">
        <FieldLabel>Your name</FieldLabel>
        <Input required autoComplete="name" placeholder="Alex Weber" />
        <FieldError match="valueMissing">Tell us what to call you.</FieldError>
      </Field>

      <Field name="email">
        <FieldLabel>Email</FieldLabel>
        <Input required type="email" autoComplete="email" placeholder="alex@example.com" />
        <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
        <FieldError match="typeMismatch">
          That does not look like an email address. Check the @ part.
        </FieldError>
      </Field>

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

      <Field name="context">
        <FieldLabel>Your message</FieldLabel>
        <Textarea required minLength={20} placeholder="If it is about an order, the order number helps." />
        <FieldDescription>Two or three sentences are plenty.</FieldDescription>
        <FieldError match="valueMissing">A sentence or two helps us answer the first time.</FieldError>
        <FieldError match="tooShort">A little more detail, please: at least 20 characters.</FieldError>
      </Field>

      <Field name="consent">
        <FieldLabel>
          <Checkbox required />I agree that my details are stored to answer this message.
        </FieldLabel>
        <FieldError match="valueMissing" className="pl-7">
          Tick this box so we are allowed to reply.
        </FieldError>
      </Field>

      <FormActions>
        <Button type="submit" size="lg">
          Send message
          <ArrowRightIcon className="rtl:-scale-x-100" />
        </Button>
      </FormActions>
    </Form>
  );
}
```

Base UI's `Form`: a native `<form>` as a column with 20px between fields. It runs each `Field`'s validation on submit and maps server errors onto fields by `name`. Native constraints (`required`, `type="email"`) catch problems before sending; a `FieldError` with `match` replaces the browser's message with a human one, and after the first submit fields re-check as they change. End with `FormActions`: the submit on the **right**, where the eye ends, with Cancel or Back to its left. Where it sits: a form that is part of a page — a waitlist in a hero, a contact section, settings — sits on the page, grouped by hairlines, never in a card. Only a form that is the whole screen on its own (sign-in, a setup step centred under the logo) or an object people open (a dialog) takes a card (`className="surface-card"`).

## Usage

```tsx
import { Button, Field, FieldError, FieldLabel, Form, FormActions, Input } from "@zonsh/ui";

<Form onFormSubmit={(values) => send(values)}>
  <Field name="email">
    <FieldLabel>Email</FieldLabel>
    <Input required type="email" />
    <FieldError match="valueMissing">We need an email address to reply to.</FieldError>
  </Field>
  <FormActions>
    <Button type="submit">Send message</Button>
  </FormActions>
</Form>;
```

The props you'll reach for: `onFormSubmit`, `errors`, `FormActions.align`.

## When to use

- Any group of fields submitted together: contact, checkout, saved settings.
- One field that saves itself, such as a switch, does not need a form.

## Examples

### Server errors

`errors` is keyed by field `name`; a bare `<FieldError />` shows each. `align="between"` puts the confirmation left — `--success` with a check, `role="status"` so it is announced.

```tsx
import { Button, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, Input } from "@zonsh/ui";
import { CheckIcon } from "lucide-react";
import * as React from "react";

async function checkWebsite(url: string) {
  await new Promise((resolve) => setTimeout(resolve, 600));
  try {
    const { hostname } = new URL(url);
    if (!hostname.includes(".")) return "We could not reach that address. Check the spelling.";
  } catch {
    return "Start the address with https://";
  }
  return null;
}

export function ServerErrors() {
  const [errors, setErrors] = React.useState<Record<string, string>>({});
  const [pending, setPending] = React.useState(false);
  const [saved, setSaved] = React.useState(false);

  return (
    <Form
      className="w-full max-w-md"
      errors={errors}
      onFormSubmit={async (values) => {
        setPending(true);
        setSaved(false);
        const error = await checkWebsite(String(values.website));
        setErrors(error ? { website: error } : {});
        setSaved(!error);
        setPending(false);
      }}
    >
      <Field name="website">
        <FieldLabel>Your website</FieldLabel>
        <Input required placeholder="https://example.com" />
        <FieldDescription>Shown on your public profile, next to your name.</FieldDescription>
        <FieldError />
      </Field>
      <FormActions align="between">
        <span role="status" className="flex items-center gap-1.5 font-mono text-xs text-success">
          {saved && (
            <>
              <CheckIcon aria-hidden className="size-3.5" />
              Saved
            </>
          )}
        </span>
        <Button type="submit" variant="secondary" disabled={pending} focusableWhenDisabled>
          {pending ? "Checking…" : "Save website"}
        </Button>
      </FormActions>
    </Form>
  );
}
```

### Sign in

A password with `InputGroupPasswordToggle`; `autoComplete="username"` and `"current-password"` for password managers; "Forgot your password?" left, "Sign in" right. For sign-up, use `autoComplete="new-password"` and state the rules in a `FieldDescription` before anyone types.

```tsx
import { Button, Checkbox, Field, FieldError, FieldLabel, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupPasswordToggle } from "@zonsh/ui";
import * as React from "react";

export function SignIn() {
  const [visible, setVisible] = React.useState(false);
  const [pending, setPending] = React.useState(false);
  const [signedIn, setSignedIn] = React.useState<string | null>(null);

  if (signedIn) {
    return (
      <div className="flex w-full max-w-sm flex-col gap-3 surface-card">
        <p className="eyebrow">Signed in</p>
        <p className="display text-3xl">Welcome back.</p>
        <p className="text-muted-foreground">You are signed in as {signedIn}.</p>
        <Button variant="secondary" className="self-start" onClick={() => setSignedIn(null)}>
          Sign out
        </Button>
      </div>
    );
  }

  return (
    <Form
      className="w-full max-w-sm surface-card"
      onFormSubmit={async (values) => {
        setPending(true);
        await new Promise((resolve) => setTimeout(resolve, 600));
        setPending(false);
        setSignedIn(String(values.email));
      }}
    >
      <div className="flex flex-col gap-1.5">
        <p className="display text-3xl">Sign in</p>
        <p className="text-sm text-muted-foreground">Use the email address your invitation went to.</p>
      </div>

      <Field name="email">
        <FieldLabel>Email</FieldLabel>
        <Input required type="email" autoComplete="username" placeholder="alex@example.com" />
        <FieldError match="valueMissing">Enter the email address you signed up with.</FieldError>
        <FieldError match="typeMismatch">
          That does not look like an email address. Check the @ part.
        </FieldError>
      </Field>

      <Field name="password">
        <FieldLabel>Password</FieldLabel>
        <InputGroup>
          <InputGroupInput
            required
            type={visible ? "text" : "password"}
            autoComplete="current-password"
            spellCheck={false}
          />
          <InputGroupAddon align="inline-end">
            <InputGroupPasswordToggle visible={visible} onVisibleChange={setVisible} />
          </InputGroupAddon>
        </InputGroup>
        <FieldError match="valueMissing">Enter your password.</FieldError>
      </Field>

      <Field name="remember">
        <FieldLabel>
          <Checkbox />
          Keep me signed in on this device
        </FieldLabel>
      </Field>

      <FormActions align="between">
        <Button variant="link" nativeButton={false} render={<a href="#forgot-password" />}>
          Forgot your password?
        </Button>
        <Button type="submit" disabled={pending} focusableWhenDisabled>
          {pending ? "Signing in…" : "Sign in"}
        </Button>
      </FormActions>
    </Form>
  );
}
```

## With form libraries

`Form` and `Field` do the layout and wiring, whoever validates. Hand the library's submit handler to `onSubmit`, each field's error to `Field error`, and end the field with a bare `<FieldError />`:

```tsx
<Field error={errors.email}>
  <FieldLabel>Email</FieldLabel>
  <Input {...register("email")} type="email" />
  <FieldError />
</Field>
```

`error` takes a message, an object with `message` (React Hook Form's `fieldState.error`) or a list (TanStack Form's `field.state.meta.errors`, one per line). It marks the field invalid (`aria-invalid`, the red edge, `aria-describedby`), and while it shows, `Form` passes every submit to `onSubmit` so the library re-checks. Leave native constraints off the controls: the schema says what is valid, once.

### React Hook Form

With `zodResolver`. Text fields take `register`; others go through a `Controller`, whose `field.ref` lets it focus the first error. Errors appear on submit and clear as fields are fixed.

```tsx
import { zodResolver } from "@hookform/resolvers/zod";
import { Button, Checkbox, Field, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, NumberField, Radio, RadioGroup, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Textarea } from "@zonsh/ui";
import { DatePicker } from "@zonsh/ui/date-picker";
import { format, startOfToday } from "date-fns";
import { CheckIcon } from "lucide-react";
import { Controller, useForm } from "react-hook-form";
import { z } from "zod";
import * as React from "react";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** The submit button: keeps its width while pending, with the spinner over the label. */
function SubmitButton({ pending, label, children }: { pending: boolean; label: string; children: string }) {
  return (
    <Button type="submit" loading={pending} loadingLabel={label}>
      {children}
    </Button>
  );
}

/** Replaces a form once it is sent. Focus moves here, so keyboard and screen reader users follow. */
function Done({
  title,
  action,
  onBack,
  children,
}: {
  title: string;
  action: string;
  onBack: () => void;
  children: React.ReactNode;
}) {
  const ref = React.useRef<HTMLElement>(null);
  React.useEffect(() => ref.current?.focus(), []);
  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-label={title}
      className="flex w-full max-w-xl flex-col items-start gap-3 surface-card outline-none"
    >
      <p className="flex items-center gap-1.5 eyebrow text-success">
        <CheckIcon aria-hidden className="size-3.5" />
        {title}
      </p>
      <p className="text-muted-foreground">{children}</p>
      <Button variant="secondary" onClick={onBack}>
        {action}
      </Button>
    </section>
  );
}

/* ── React Hook Form + Zod ─────────────────────────────────────────────────── */

const workshops = [
  { value: "wheel", label: "Wheel throwing for beginners" },
  { value: "handbuilding", label: "Hand building: pinch, coil and slab" },
  { value: "glazing", label: "Glazing your own pieces" },
];

const booking = z.object({
  name: z.string().trim().min(1, "Tell us whose name to put on the list."),
  email: z.email("Enter the email address we should send the booking to."),
  workshop: z.enum(["wheel", "handbuilding", "glazing"], "Choose one of the three workshops."),
  day: z.date("Pick the day you want to come."),
  places: z
    .number("Say how many places to keep.")
    .int()
    .min(1)
    .max(4, "Four places at most: two people share a wheel."),
  experience: z.enum(["none", "some", "regular"], "Tell us how much clay you have worked with."),
  notes: z.string().max(300, "Keep it under 300 characters. We can talk about the rest on the day."),
  terms: z.boolean().refine((agreed) => agreed, "Tick this box to book."),
});

export function WithReactHookForm() {
  const [booked, setBooked] = React.useState<z.infer<typeof booking> | null>(null);
  const { control, register, handleSubmit, reset, formState } = useForm({
    resolver: zodResolver(booking),
    defaultValues: { name: "", email: "", places: 1, notes: "", terms: false },
  });
  const { errors, isSubmitting } = formState;

  if (booked) {
    return (
      <Done
        title="Booked"
        action="Book another workshop"
        onBack={() => {
          reset();
          setBooked(null);
        }}
      >
        {booked.places === 1 ? "One place" : `${booked.places} places`} on {format(booked.day, "EEEE d MMMM")}
        . The confirmation is on its way to {booked.email}.
      </Done>
    );
  }

  return (
    <Form
      className="@container w-full max-w-xl surface-card"
      onSubmit={handleSubmit(async (values) => {
        await wait(600);
        setBooked(values);
      })}
    >
      <Field error={errors.name}>
        <FieldLabel>Your name</FieldLabel>
        <Input {...register("name")} autoComplete="name" />
        <FieldError />
      </Field>

      <Field error={errors.email}>
        <FieldLabel>Email</FieldLabel>
        <Input {...register("email")} type="email" autoComplete="email" placeholder="alex@example.com" />
        <FieldError />
      </Field>

      <Controller
        control={control}
        name="workshop"
        render={({ field, fieldState }) => (
          <Field error={fieldState.error}>
            <FieldLabel>Workshop</FieldLabel>
            <Select
              items={workshops}
              value={field.value ?? null}
              onValueChange={field.onChange}
              inputRef={field.ref}
            >
              <SelectTrigger onBlur={field.onBlur}>
                <SelectValue placeholder="Choose a workshop" />
              </SelectTrigger>
              <SelectContent>
                {workshops.map((workshop) => (
                  <SelectItem key={workshop.value} value={workshop.value}>
                    {workshop.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <FieldError />
          </Field>
        )}
      />

      <div className="grid gap-5 @md:grid-cols-2">
        <Controller
          control={control}
          name="day"
          render={({ field, fieldState }) => (
            <Field error={fieldState.error}>
              <FieldLabel>Day</FieldLabel>
              <DatePicker
                value={field.value ?? null}
                onValueChange={field.onChange}
                onBlur={field.onBlur}
                ref={field.ref}
                calendar={{ disabled: { before: startOfToday() } }}
              />
              <FieldError />
            </Field>
          )}
        />
        <Controller
          control={control}
          name="places"
          render={({ field, fieldState }) => (
            <Field error={fieldState.error}>
              <FieldLabel>Places</FieldLabel>
              <NumberField
                value={field.value ?? null}
                onValueChange={field.onChange}
                onBlur={field.onBlur}
                inputRef={field.ref}
                min={1}
                max={4}
              />
              <FieldError />
            </Field>
          )}
        />
      </div>

      <Controller
        control={control}
        name="experience"
        render={({ field, fieldState }) => (
          <Field error={fieldState.error}>
            <Fieldset
              render={
                <RadioGroup value={field.value ?? null} onValueChange={field.onChange} inputRef={field.ref} />
              }
            >
              <FieldsetLegend>Experience with clay</FieldsetLegend>
              <FieldItem>
                <FieldLabel>
                  <Radio value="none" />
                  Never, this is my first time
                </FieldLabel>
              </FieldItem>
              <FieldItem>
                <FieldLabel>
                  <Radio value="some" />A few times, at school or in a class
                </FieldLabel>
              </FieldItem>
              <FieldItem>
                <FieldLabel>
                  <Radio value="regular" />
                  Often, I have pieces of my own
                </FieldLabel>
              </FieldItem>
            </Fieldset>
            <FieldError />
          </Field>
        )}
      />

      <Field error={errors.notes}>
        <FieldLabel>Anything we should know?</FieldLabel>
        <Textarea
          {...register("notes")}
          placeholder="An allergy, a wheelchair, a piece you want to finish…"
        />
        <FieldError />
      </Field>

      <Controller
        control={control}
        name="terms"
        render={({ field, fieldState }) => (
          <Field error={fieldState.error}>
            <FieldLabel>
              <Checkbox checked={field.value} onCheckedChange={field.onChange} ref={field.ref} />I have read
              the terms: cancelling is free up to two days before
            </FieldLabel>
            <FieldError className="pl-7" />
          </Field>
        )}
      />

      <FormActions>
        <SubmitButton pending={isSubmitting} label="Booking your places">
          Book places
        </SubmitButton>
      </FormActions>
    </Form>
  );
}

/* ── TanStack Form + Zod ───────────────────────────────────────────────────── */
```

### TanStack Form

Any Standard Schema with `revalidateLogic()`: checked on submit, then on change. TanStack Form does not move focus, so `onSubmitInvalid` focuses the first `aria-invalid` control.

```tsx
import { revalidateLogic, useForm as useTanStackForm } from "@tanstack/react-form";
import { Button, Checkbox, CheckboxGroup, Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList, Field, FieldDescription, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, Slider, TagsInput, TimeField } from "@zonsh/ui";
import { CheckIcon } from "lucide-react";
import { z } from "zod";
import * as React from "react";

// topics, wait, SubmitButton, Done: as in the first example on this page that uses them.

const languages = [
  "C",
  "C#",
  "C++",
  "Elixir",
  "Go",
  "Haskell",
  "Java",
  "Kotlin",
  "OCaml",
  "PHP",
  "Python",
  "Ruby",
  "Rust",
  "Swift",
  "TypeScript",
  "Zig",
];

const reports = [
  { value: "failed", label: "A build fails" },
  { value: "release", label: "A release is published" },
  { value: "advisory", label: "A dependency has a security advisory" },
];

const project = z.object({
  name: z.string().regex(/^[a-z0-9-]{3,40}$/, "Use 3 to 40 lowercase letters, digits and dashes."),
  language: z.string("Choose the main language, so the build gets the right image."),
  topics: z.array(z.string()).min(1, "Add at least one topic, so people can find the project."),
  buildAt: z
    .string("Pick a time for the nightly build.")
    .refine((time) => time < "06:00", "Nightly builds run between midnight and 6:00."),
  retention: z.number(),
  reports: z.array(z.string()).min(1, "Choose at least one, or nobody hears about a failed build."),
});

export function WithTanStackForm() {
  const [created, setCreated] = React.useState<string | null>(null);
  const formRef = React.useRef<HTMLFormElement>(null);
  const form = useTanStackForm({
    defaultValues: {
      name: "",
      language: null as string | null,
      topics: [] as string[],
      buildAt: "02:00" as string | null,
      retention: 30,
      reports: ["failed"],
    },
    // Checked on submit, then again at every change.
    validationLogic: revalidateLogic(),
    validators: { onDynamic: project },
    onSubmit: async ({ value }) => {
      await wait(600);
      setCreated(value.name);
    },
    // Once the errors are drawn, focus the first field that has one.
    onSubmitInvalid: () =>
      requestAnimationFrame(() =>
        formRef.current?.querySelector<HTMLElement>("[aria-invalid=true]")?.focus(),
      ),
  });

  if (created) {
    return (
      <Done
        title="Project created"
        action="Create another project"
        onBack={() => {
          form.reset();
          setCreated(null);
        }}
      >
        <span className="font-mono text-foreground">{created}</span> builds tonight for the first time.
      </Done>
    );
  }

  return (
    <Form
      ref={formRef}
      className="@container w-full max-w-xl surface-card"
      onSubmit={(event) => {
        event.preventDefault();
        form.handleSubmit();
      }}
    >
      <form.Field name="name">
        {(field) => (
          <Field error={field.state.meta.errors}>
            <FieldLabel>Project name</FieldLabel>
            <Input
              value={field.state.value}
              onValueChange={(value) => field.handleChange(value)}
              onBlur={field.handleBlur}
              spellCheck={false}
              placeholder="field-notes"
            />
            <FieldDescription>
              Lowercase letters, digits and dashes. It is part of the address.
            </FieldDescription>
            <FieldError />
          </Field>
        )}
      </form.Field>

      <form.Field name="language">
        {(field) => (
          <Field error={field.state.meta.errors}>
            <FieldLabel>Main language</FieldLabel>
            <Combobox
              items={languages}
              value={field.state.value}
              onValueChange={(value) => field.handleChange(value)}
            >
              <ComboboxInput placeholder="Start typing, e.g. Rust" onBlur={field.handleBlur} />
              <ComboboxContent>
                <ComboboxEmpty>No language matches.</ComboboxEmpty>
                <ComboboxList>
                  {(language: string) => (
                    <ComboboxItem key={language} value={language}>
                      {language}
                    </ComboboxItem>
                  )}
                </ComboboxList>
              </ComboboxContent>
            </Combobox>
            <FieldError />
          </Field>
        )}
      </form.Field>

      <form.Field name="topics">
        {(field) => (
          <Field error={field.state.meta.errors}>
            <FieldLabel>Topics</FieldLabel>
            <TagsInput
              value={field.state.value}
              onValueChange={(value) => field.handleChange(value)}
              onBlur={field.handleBlur}
              max={5}
              placeholder="Add a topic"
            />
            <FieldDescription>Up to five. Press Enter or type a comma after each one.</FieldDescription>
            <FieldError />
          </Field>
        )}
      </form.Field>

      <div className="grid gap-5 @md:grid-cols-2">
        <form.Field name="buildAt">
          {(field) => (
            <Field error={field.state.meta.errors}>
              <FieldLabel>Nightly build at</FieldLabel>
              <TimeField
                value={field.state.value}
                onValueChange={(value) => field.handleChange(value)}
                onBlur={field.handleBlur}
                hourCycle={24}
                step={15}
              />
              <FieldError />
            </Field>
          )}
        </form.Field>
        <form.Field name="retention">
          {(field) => (
            <Slider
              label="Keep build logs, in days"
              showValue
              min={7}
              max={90}
              value={field.state.value}
              onValueChange={(value) => field.handleChange(value)}
            />
          )}
        </form.Field>
      </div>

      <form.Field name="reports">
        {(field) => (
          <Field error={field.state.meta.errors}>
            <Fieldset
              render={
                <CheckboxGroup
                  value={field.state.value}
                  onValueChange={(value) => field.handleChange(value)}
                />
              }
            >
              <FieldsetLegend>Email me when</FieldsetLegend>
              {reports.map((report) => (
                <FieldItem key={report.value}>
                  <FieldLabel>
                    <Checkbox value={report.value} />
                    {report.label}
                  </FieldLabel>
                </FieldItem>
              ))}
            </Fieldset>
            <FieldError />
          </Field>
        )}
      </form.Field>

      <FormActions>
        <form.Subscribe selector={(state) => state.isSubmitting}>
          {(submitting) => (
            <SubmitButton pending={submitting} label="Creating the project">
              Create project
            </SubmitButton>
          )}
        </form.Subscribe>
      </FormActions>
    </Form>
  );
}

/* ── React 19 server action ────────────────────────────────────────────────── */
```

### Server actions

A React 19 action with `useActionState`. It returns errors by field name into `Form errors`: each shows in its `FieldError`, focus moves to the first, and it clears when the field changes. React resets a form after its action, so return what was sent too and feed it back as `defaultValue`. Append `FileDrop` files (held in state) to the `FormData` in the `action`; `pending` puts a spinner on the submit. Any reference but `TX-4821` shows the server's error.

```tsx
import { Button, Field, FieldDescription, FieldError, FieldLabel, FileDrop, FileDropItem, Form, FormActions, Input, OtpField, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Textarea } from "@zonsh/ui";
import { CheckIcon } from "lucide-react";
import * as React from "react";

// wait, SubmitButton, Done: as in the first example on this page that uses them.

const disputeReasons = [
  { value: "unknown", label: "I don't recognise this payment" },
  { value: "twice", label: "I was charged twice" },
  { value: "undelivered", label: "I paid, but nothing arrived" },
];

interface DisputeState {
  /** Errors by field name, for `Form errors`. */
  errors?: Record<string, string>;
  /** The number of the dispute, once it is open. */
  opened?: string;
}

/** Stands in for a server function (`"use server"`): the bank looks the payment up. */
async function disputePayment(_previous: DisputeState, data: FormData): Promise<DisputeState> {
  await wait(800);
  const payment = String(data.get("payment")).trim().toUpperCase();
  if (!["TX-4821", "TX-5530", "TX-6107"].includes(payment)) {
    return { errors: { payment: "We can't find a card payment with that reference. Check your statement." } };
  }
  return { opened: `D-${payment.slice(3)}` };
}

function DisputeForm({ onAgain }: { onAgain: () => void }) {
  const [state, action, pending] = React.useActionState(disputePayment, {});
  const [files, setFiles] = React.useState<File[]>([]);

  if (state.opened) {
    return (
      <Done title="Dispute opened" action="Dispute another payment" onBack={onAgain}>
        Dispute <span className="font-mono text-foreground">{state.opened}</span> is open. We will write to
        you within five working days.
      </Done>
    );
  }

  return (
    <Form
      className="@container w-full max-w-xl surface-card"
      errors={state.errors}
      // Called from a submit, the action leaves the fields as they are: as a form's `action`, React
      // would clear them once it ran, also when it sends back an error.
      onSubmit={(event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        for (const file of files) data.append("evidence", file);
        React.startTransition(() => action(data));
      }}
    >
      <Field name="payment">
        <FieldLabel>Payment reference</FieldLabel>
        <Input required placeholder="TX-4821" spellCheck={false} className="font-mono" />
        <FieldDescription>On your statement, next to the amount.</FieldDescription>
        <FieldError match="valueMissing">Enter the reference of the payment.</FieldError>
        <FieldError />
      </Field>

      <Field name="reason">
        <FieldLabel>What went wrong?</FieldLabel>
        <Select items={disputeReasons} required>
          <SelectTrigger>
            <SelectValue placeholder="Choose the closest" />
          </SelectTrigger>
          <SelectContent>
            {disputeReasons.map((reason) => (
              <SelectItem key={reason.value} value={reason.value}>
                {reason.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <FieldError match="valueMissing">Choose what went wrong.</FieldError>
      </Field>

      <Field name="details">
        <FieldLabel>Tell us more</FieldLabel>
        <Textarea placeholder="When you noticed it, and anything the shop said." />
      </Field>

      <Field>
        <FieldLabel>Receipts or screenshots</FieldLabel>
        <FileDrop
          accept="image/*,.pdf"
          maxSize={10 * 1024 * 1024}
          hint="PNG, JPG or PDF · up to 10 MB"
          onFiles={(added) => setFiles((current) => [...current, ...added])}
        />
        {files.map((file, index) => (
          <FileDropItem
            key={`${file.name}-${index}`}
            file={file}
            onRemove={() => setFiles((current) => current.filter((_, i) => i !== index))}
          />
        ))}
      </Field>

      <Field name="code">
        <FieldLabel>Code from your phone</FieldLabel>
        <OtpField length={6} required groupSize={3} />
        <FieldDescription>We sent it by text to the number ending in 42.</FieldDescription>
        <FieldError match="valueMissing">Enter the code we sent you.</FieldError>
        <FieldError match="patternMismatch">Enter all six digits.</FieldError>
      </Field>

      <FormActions>
        <SubmitButton pending={pending} label="Opening the dispute">
          Open dispute
        </SubmitButton>
      </FormActions>
    </Form>
  );
}

export function WithServerAction() {
  // A new key starts a new dispute: a fresh form and action state.
  const [round, setRound] = React.useState(0);
  return <DisputeForm key={round} onAgain={() => setRound((n) => n + 1)} />;
}
```

### Binding each control

From React Hook Form's `field` (`field.value`, `field.onChange`) or TanStack Form's (`field.state.value`, `field.handleChange`); the ref is what React Hook Form focuses on error.

| Control              | Value                                       | Change                      | Ref and blur                            |
| -------------------- | ------------------------------------------- | --------------------------- | --------------------------------------- |
| `Input`, `Textarea`  | `string`; `register` works                  | `onChange`, `onValueChange` | `ref`, `onBlur`                         |
| `Select`             | the item's value, `null` while empty        | `onValueChange`             | `inputRef`; `onBlur` on `SelectTrigger` |
| `Combobox`           | the item, `null` while empty                | `onValueChange`             | `inputRef`; `onBlur` on `ComboboxInput` |
| `Checkbox`, `Switch` | `checked: boolean`                          | `onCheckedChange`           | `ref`, `onBlur`                         |
| `CheckboxGroup`      | `string[]`                                  | `onValueChange`             | the first `Checkbox`'s `ref`            |
| `RadioGroup`         | the radio's value, `null` while empty       | `onValueChange`             | `inputRef`, `onBlur`                    |
| `NumberField`        | `number`, `null` while empty                | `onValueChange`             | `inputRef`, `onBlur`                    |
| `Slider`             | `number` (`number[]` for a range)           | `onValueChange`             | —                                       |
| `DatePicker`         | `Date`, `null` while empty                  | `onValueChange`             | `ref`, `onBlur`                         |
| `TimeField`          | `"HH:mm"`, `null` while empty or unfinished | `onValueChange`             | `inputRef`, `onBlur`                    |
| `TagsInput`          | `string[]`                                  | `onValueChange`             | `ref`, `onBlur`                         |
| `OtpField`           | `string`                                    | `onValueChange`             | `inputRef`                              |
| `FileDrop`           | keeps no value: hold the files in state     | `onFiles`                   | `ref`, `onBlur`                         |

Pass `null`, not `undefined`, for an empty value (`value={field.value ?? null}`): `undefined` leaves the control uncontrolled. A library's `reset()` and a native reset both put every control back.

## Props

| Prop             | Type                                             | Default      |
| ---------------- | ------------------------------------------------ | ------------ |
| `onFormSubmit`   | `(values: Record<string, any>, details) => void` | —            |
| `errors`         | `Record<string, string \| string[]>`             | —            |
| `validationMode` | `"onSubmit" \| "onBlur" \| "onChange"`           | `"onSubmit"` |
| `actionsRef`     | `RefObject<{ validate(name?: string): void }>`   | —            |

Every other `<form>` prop is forwarded, including `action` for Server Functions. `onFormSubmit` prevents the native submit. `onSubmit` runs once the form's own checks pass, or at once while a `Field` shows a library `error`.

`FormActions` renders a `<div>` and takes its props:

| Prop    | Type                            | Default |
| ------- | ------------------------------- | ------- |
| `align` | `"end" \| "between" \| "start"` | `"end"` |

`end`: right, primary last. `between`: a note or quiet link on the left. `start`: single-column step flows only. Data attributes: `data-align`.

## Brand rules

- **Do** use one primary submit per form, named for what happens: "Send message".
- **Do** end the form with `FormActions`: the primary on the right, Cancel or Back to its left as `secondary` or `ghost`.
- **Do** write errors that say how to fix the problem, in plain words.
- **Do** keep a form on the page, under hairlines, when it is part of a page; a card only for a form that is its screen on its own, with the `--field-edge` border of its inputs (`surface-card` does).
- **Don't** disable the submit button to signal errors; let people submit and show them what is missing.

## Accessibility

- Errors use colour **and** text, linked through `aria-describedby`; invalid controls have `aria-invalid`.
- On an invalid submit, focus moves to the first invalid field: by the form (native and server errors), React Hook Form (refs) or `onSubmitInvalid` (TanStack Form).
- Every control keeps a visible `FieldLabel`; placeholders are examples, not labels.

---

- Import: `import { Form, FormActions } from "@zonsh/ui"`
- Source: `packages/ui/src/components/form.tsx`
- Primitive: `@base-ui/react/form` (Base UI docs: `node_modules/@base-ui/react/docs/react/components/form.md`)
