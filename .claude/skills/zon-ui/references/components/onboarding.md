# Onboarding

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Field, FieldDescription, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText, Radio, RadioGroup, Separator, Stepper, Switch } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon, PlusIcon, XIcon } from "lucide-react";
import * as React from "react";

/** Your product's mark — a placeholder for "Acme". Replace it and the name with your own; never zon's Logo. */
function AcmeMark() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinejoin="round">
      <path d="M3.5 20.5 12 3.5l8.5 17z" />
      <path d="M8 14.5h8" />
    </svg>
  );
}

/* A workspace setup for a fictional notes app. Nothing is sent: creating the workspace waits on a
 * timer, and the address "taken" is refused to show an error from the server. */
const LATENCY = 700;

const TAKEN_SLUG = "taken";

const MAX_INVITES = 5;

const DOMAIN = "notes.example/";

type Errors = Record<string, string>;

interface Setup {
  name: string;
  slug: string;
  /** Set once the address has been typed in by hand, so the name stops filling it. */
  slugEdited: boolean;
  invites: string[];
  use: string;
  weeklySummary: boolean;
}

const emptySetup: Setup = {
  name: "",
  slug: "",
  slugEdited: false,
  invites: [""],
  use: "",
  weeklySummary: true,
};

const steps = [
  { id: "workspace", title: "Workspace" },
  { id: "team", title: "Team" },
  { id: "preferences", title: "Preferences" },
  { id: "review", title: "Review" },
];

const uses = [
  {
    value: "wiki",
    label: "A team wiki",
    description: "Pages people come back to: how-tos, policies, who does what.",
  },
  {
    value: "projects",
    label: "Project notes",
    description: "One notebook per project, with decisions and next steps.",
  },
  { value: "meetings", label: "Meeting notes", description: "Agendas before, notes and actions after." },
];

/** "Harbour Line Ferries" → "harbour-line-ferries". */
function slugify(name: string) {
  return name
    .toLowerCase()
    .normalize("NFKD")
    .replace(/[̀-ͯ]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40);
}

/** Fake latency that is cancelled when the component unmounts. */
function useWait() {
  const timers = React.useRef(new Set<ReturnType<typeof setTimeout>>());
  React.useEffect(() => {
    const pending = timers.current;
    return () => pending.forEach(clearTimeout);
  }, []);
  return React.useCallback(
    (ms: number) =>
      new Promise<void>((resolve) => {
        const id = setTimeout(() => {
          timers.current.delete(id);
          resolve();
        }, ms);
        timers.current.add(id);
      }),
    [],
  );
}

/** The submit button keeps its width while pending: the label hides, a spinner sits on top. */
function SubmitButton({
  pending = false,
  pendingLabel = "",
  children,
}: {
  pending?: boolean;
  pendingLabel?: string;
  children: React.ReactNode;
}) {
  return (
    <Button type="submit" loading={pending} loadingLabel={pendingLabel}>
      {children}
    </Button>
  );
}

function BackButton({ onClick }: { onClick: () => void }) {
  return (
    <Button type="button" variant="ghost" onClick={onClick}>
      <ArrowLeftIcon aria-hidden className="rtl:-scale-x-100" />
      Back
    </Button>
  );
}

/* ── The steps ─────────────────────────────────────────────────────────────── */

interface StepProps {
  setup: Setup;
  /** Errors from the server, by field name. */
  errors: Errors;
  clearError: (name: string) => void;
  update: (patch: Partial<Setup>) => void;
  onBack: () => void;
  onNext: () => void;
}

function WorkspaceStep({ setup, update, errors, clearError, onNext }: StepProps) {
  const slugRef = React.useRef<HTMLInputElement>(null);
  // Coming back with the server's error on the address: select it, ready to retype.
  React.useEffect(() => {
    if (errors.slug) slugRef.current?.select();
  }, [errors.slug]);
  return (
    <Form errors={errors} onFormSubmit={onNext}>
      <Field name="name">
        <FieldLabel>Workspace name</FieldLabel>
        <Input
          required
          minLength={2}
          autoComplete="organization"
          placeholder="Harbour Line Ferries"
          value={setup.name}
          onValueChange={(name) => update(setup.slugEdited ? { name } : { name, slug: slugify(name) })}
        />
        <FieldDescription>Usually the name of your team or company.</FieldDescription>
        <FieldError match="valueMissing">Give the workspace a name.</FieldError>
        <FieldError match="tooShort">Use at least two characters.</FieldError>
      </Field>
      <Field name="slug">
        <FieldLabel>Address</FieldLabel>
        {/* A web address reads left to right, in a right-to-left page too. */}
        <InputGroup dir="ltr">
          <InputGroupInput
            ref={slugRef}
            required
            pattern="[a-z0-9]+(-[a-z0-9]+)*"
            spellCheck={false}
            autoCapitalize="none"
            value={setup.slug}
            onValueChange={(slug) => {
              update({ slug, slugEdited: true });
              clearError("slug");
            }}
          />
          <InputGroupAddon>
            <InputGroupText>{DOMAIN}</InputGroupText>
          </InputGroupAddon>
        </InputGroup>
        <FieldDescription>Lowercase letters, numbers and dashes. You can change it later.</FieldDescription>
        <FieldError match="valueMissing">Pick an address for the workspace.</FieldError>
        <FieldError match="patternMismatch">
          Use lowercase letters and numbers, with single dashes between words.
        </FieldError>
        {errors.slug && <FieldError match>{errors.slug}</FieldError>}
      </Field>
      <FormActions>
        <SubmitButton>Continue</SubmitButton>
      </FormActions>
    </Form>
  );
}

function TeamStep({ setup, update, onBack, onNext }: StepProps) {
  const [errors, setErrors] = React.useState<Errors>({});
  const listRef = React.useRef<HTMLDivElement>(null);
  const invites = setup.invites;

  const setInvite = (index: number, value: string) => {
    update({ invites: invites.map((v, i) => (i === index ? value : v)) });
    setErrors({});
  };
  const add = () => {
    update({ invites: [...invites, ""] });
    // Focus the new field once it is there.
    requestAnimationFrame(() => {
      const fields = listRef.current?.querySelectorAll("input");
      fields?.[fields.length - 1]?.focus();
    });
  };
  const remove = (index: number) => {
    update({ invites: invites.filter((_, i) => i !== index) });
    setErrors({});
    // The button can go with its row (the last one, or every one when one row is left): focus the
    // field now in its place, or the one above it.
    requestAnimationFrame(() => {
      const fields = listRef.current?.querySelectorAll("input");
      if (fields?.length) fields[Math.min(index, fields.length - 1)]?.focus();
    });
  };

  return (
    <Form
      errors={errors}
      onFormSubmit={() => {
        // The same address twice is the one thing native validation cannot see.
        const seen = new Map<string, number>();
        for (const [i, raw] of invites.entries()) {
          const email = raw.trim().toLowerCase();
          if (!email) continue;
          if (seen.has(email)) {
            setErrors({ [`invite-${i}`]: "This address is already on the list." });
            return;
          }
          seen.set(email, i);
        }
        update({ invites: invites.filter((v) => v.trim()).length ? invites.filter((v) => v.trim()) : [""] });
        onNext();
      }}
    >
      <Fieldset className="flex flex-col gap-3">
        <FieldsetLegend>Email addresses</FieldsetLegend>
        <div ref={listRef} className="flex flex-col gap-3">
          {invites.map((value, i) => (
            <Field key={i} name={`invite-${i}`}>
              <div className="flex items-center gap-2">
                <Input
                  type="email"
                  autoComplete="off"
                  aria-label={`Teammate ${i + 1}, email`}
                  placeholder={i === 0 ? "kenji@harbourline.example" : "name@company.example"}
                  value={value}
                  onValueChange={(next) => setInvite(i, next)}
                />
                {invites.length > 1 && (
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={`Remove teammate ${i + 1}`}
                    onClick={() => remove(i)}
                  >
                    <XIcon />
                  </Button>
                )}
              </div>
              <FieldError match="typeMismatch">That does not look like an email address.</FieldError>
              {errors[`invite-${i}`] && <FieldError match>{errors[`invite-${i}`]}</FieldError>}
            </Field>
          ))}
        </div>
        {invites.length < MAX_INVITES && (
          <Button type="button" variant="ghost" size="sm" className="self-start" onClick={add}>
            <PlusIcon aria-hidden />
            Add another
          </Button>
        )}
      </Fieldset>
      <p className="m-0 text-13 leading-relaxed text-muted-foreground">
        Invitations go out when you create the workspace. Everyone joins as a member; you can change roles in
        Settings. Leave this empty to invite people later.
      </p>
      <FormActions align="between">
        <BackButton onClick={onBack} />
        <SubmitButton>Continue</SubmitButton>
      </FormActions>
    </Form>
  );
}

function PreferencesStep({ setup, update, onBack, onNext }: StepProps) {
  // Set as the form's errors, so focus moves to the choice like it does for a native check.
  const [errors, setErrors] = React.useState<Errors>({});
  return (
    <Form
      errors={errors}
      onFormSubmit={() => {
        if (!setup.use) {
          setErrors({ use: "Pick the closest one. It only decides which templates you see first." });
          return;
        }
        onNext();
      }}
    >
      <Field name="use">
        <Fieldset
          render={
            <RadioGroup
              value={setup.use}
              onValueChange={(use) => {
                update({ use: use as string });
                setErrors({});
              }}
            />
          }
        >
          <FieldsetLegend>What will you use it for first?</FieldsetLegend>
          {uses.map((option) => (
            <FieldItem key={option.value} className="gap-1">
              <FieldLabel>
                <Radio value={option.value} />
                {option.label}
              </FieldLabel>
              <FieldDescription className="ps-7">{option.description}</FieldDescription>
            </FieldItem>
          ))}
        </Fieldset>
        {errors.use && <FieldError match>{errors.use}</FieldError>}
      </Field>
      <Separator />
      <Field className="flex-row items-center justify-between gap-6">
        <div className="flex flex-col gap-1">
          <FieldLabel>Weekly summary</FieldLabel>
          <FieldDescription>An email on Monday morning with what changed in the workspace.</FieldDescription>
        </div>
        <Switch
          checked={setup.weeklySummary}
          onCheckedChange={(weeklySummary) => update({ weeklySummary })}
          nativeButton
          render={<button type="button" />}
        />
      </Field>
      <FormActions align="between">
        <BackButton onClick={onBack} />
        <SubmitButton>Continue</SubmitButton>
      </FormActions>
    </Form>
  );
}

function ReviewStep({
  setup,
  onBack,
  onEdit,
  onCreated,
  onTaken,
  onPendingChange,
}: StepProps & {
  onEdit: (step: number) => void;
  onCreated: () => void;
  onTaken: (error: string) => void;
  onPendingChange?: (pending: boolean) => void;
}) {
  const wait = useWait();
  const [pending, setPendingState] = React.useState(false);
  const setPending = (next: boolean) => {
    setPendingState(next);
    onPendingChange?.(next);
  };
  const invites = setup.invites.filter((v) => v.trim());
  const use = uses.find((u) => u.value === setup.use)?.label ?? "—";

  const rows: { label: string; value: React.ReactNode; step: number }[] = [
    { label: "Workspace", value: <span className="wrap-anywhere">{setup.name}</span>, step: 0 },
    {
      label: "Address",
      value: (
        <span className="font-mono text-13 wrap-anywhere">
          {DOMAIN}
          {setup.slug}
        </span>
      ),
      step: 0,
    },
    {
      label: "Invitations",
      value: invites.length ? (
        <ul className="m-0 flex list-none flex-col gap-0.5 p-0">
          {invites.map((email) => (
            <li key={email} className="wrap-anywhere">
              {email}
            </li>
          ))}
        </ul>
      ) : (
        <span className="text-muted-foreground">None yet</span>
      ),
      step: 1,
    },
    { label: "First use", value: use, step: 2 },
    { label: "Weekly summary", value: setup.weeklySummary ? "On" : "Off", step: 2 },
  ];

  return (
    <Form
      onFormSubmit={async () => {
        if (pending) return;
        setPending(true);
        await wait(LATENCY);
        setPending(false);
        // The server's answer goes on the field it is about, back on the first step.
        if (setup.slug === TAKEN_SLUG) {
          onTaken(`${DOMAIN}${TAKEN_SLUG} belongs to another workspace. Pick another address.`);
          return;
        }
        onCreated();
      }}
    >
      {/* Label beside the answer; on a phone the label sits above it, so the answer keeps its width. */}
      <dl className="@container m-0 flex flex-col">
        {rows.map((row) => (
          <div
            key={row.label}
            className="grid items-baseline gap-x-4 gap-y-1 border-t border-border/60 py-3 last:border-b @sm:grid-cols-[minmax(0,9rem)_minmax(0,1fr)]"
          >
            <dt className="eyebrow">{row.label}</dt>
            {/* The link sits in the dd: a dl's groups hold only dt and dd. */}
            <dd className="m-0 flex min-w-0 items-baseline gap-4 text-sm text-foreground">
              <div className="min-w-0 flex-1">{row.value}</div>
              <Button
                type="button"
                variant="link"
                className="text-13"
                aria-label={`Change ${row.label.toLowerCase()}`}
                onClick={() => onEdit(row.step)}
              >
                Change
              </Button>
            </dd>
          </div>
        ))}
      </dl>
      <FormActions align="between">
        <BackButton onClick={onBack} />
        <SubmitButton pending={pending} pendingLabel="Creating your workspace">
          Create workspace
        </SubmitButton>
      </FormActions>
    </Form>
  );
}

function Created({
  setup,
  onRestart,
  className,
}: {
  setup: Setup;
  onRestart: () => void;
  className?: string;
}) {
  const invites = setup.invites.filter((v) => v.trim()).length;
  return (
    <div className={`flex flex-col gap-6 ${className ?? ""}`}>
      <CardHeader>
        <p role="status" className="m-0 flex items-center gap-1.5 font-mono text-xs text-success">
          <CheckIcon aria-hidden className="size-3.5" />
          Workspace created
        </p>
        {/* The name is whatever was typed, perhaps one long word: it wraps, not the page. */}
        <CardTitle render={<h2 />} tabIndex={-1} data-step-heading className="wrap-anywhere outline-none">
          {setup.name} is ready
        </CardTitle>
        <CardDescription>
          {invites === 0
            ? "Invite people whenever you are ready, from Settings."
            : `We sent ${invites === 1 ? "an invitation" : `${invites} invitations`}. People appear in the workspace as they accept.`}
        </CardDescription>
      </CardHeader>
      <div className="flex flex-wrap justify-end gap-3">
        <Button variant="ghost" onClick={onRestart}>
          Start over
        </Button>
        <Button nativeButton={false} render={<a href={`#${setup.slug}`} />}>
          Open the workspace
        </Button>
      </div>
    </div>
  );
}

/* ── The flow ──────────────────────────────────────────────────────────────── */

/**
 * A new step's body comes in from the way people are going: from the end when they go on, from
 * the start when they go back (so in a right-to-left page, from the left on Next). The header and
 * the Stepper stay put; nothing leaves, and nothing inside it is staggered. Under reduced motion
 * only the fade is left.
 */
const stepEntrance = {
  forward:
    "transition-[opacity,translate] duration-[calc(var(--duration-fade)*4/3),calc(var(--duration)*4/3)] ease-(--ease) starting:opacity-0 starting:translate-x-3 rtl:starting:-translate-x-3",
  back: "transition-[opacity,translate] duration-[calc(var(--duration-fade)*4/3),calc(var(--duration)*4/3)] ease-(--ease) starting:opacity-0 starting:-translate-x-3 rtl:starting:translate-x-3",
};

const copy = [
  {
    title: "Name your workspace",
    description: "Where your team's notes will live. You can rename it later.",
  },
  {
    title: "Invite your team",
    description: "Add the people you write with. Up to five now, as many as you like later.",
  },
  { title: "Set it up for your team", description: "So the first page you see is a useful one." },
  { title: "Check and create", description: "Change anything before the workspace is created." },
];

/**
 * What Tippy does at each point of the setup. It stands in one place and only reacts: a wave to
 * start, a nod for the team, a look round the choices, a think over the review and while the
 * workspace is created, a shrug when the address is taken, and a hop with a check when it is done.
 */
function tippyMove({
  step,
  done,
  pending,
  refused,
}: {
  step: number;
  done: boolean;
  pending: boolean;
  refused: boolean;
}): TippyMove {
  if (done) return "success";
  if (pending) return "think";
  if (refused) return "shrug";
  return (["wave", "nod", "look", "think"] as const)[step] ?? "idle";
}

/**
 * The page around the card: the logo above it, a way out below it, on a blueprint grid that
 * fades out towards the edges — the same stage as the Card layout of the Sign in and sign up block.
 * With a `move`, Tippy keeps the card company: standing on its top edge on a phone, beside it at
 * its foot when there is room.
 */
function Stage({ children, move }: { children: React.ReactNode; move?: TippyMove }) {
  return (
    <div className="@container relative isolate flex w-full flex-col items-center gap-8 py-2">
      <div
        aria-hidden
        className="blueprint pointer-events-none absolute inset-x-0 -inset-y-12 -z-1 [mask-image:radial-gradient(ellipse_50%_55%_at_50%_50%,#000_25%,transparent_80%)]"
      />
      <Wordmark href="#home" mark={<AcmeMark />} size={24}>
        Acme
      </Wordmark>
      <div className={`relative w-full max-w-xl ${move ? "mt-14 @3xl:mt-0" : ""}`}>
        {move && (
          <>
            {/* On a phone: on the card's top edge, at its end, turned towards the step. */}
            <Tippy
              move={move}
              facing="left"
              scale={1}
              className="pointer-events-none absolute end-2 bottom-[calc(100%-1px)] @3xl:hidden"
            />
            {/* With room: beside the card, standing where it stands, turned towards it. */}
            <Tippy
              move={move}
              scale={1.5}
              className="pointer-events-none absolute right-[calc(100%-52px)] bottom-0 hidden @3xl:block"
            />
          </>
        )}
        <Card className="w-full">{children}</Card>
      </div>
      <p className="m-0 max-w-xs text-center text-13 leading-normal text-muted-foreground">
        Joining a team that already uses it? Ask them for an invitation instead.
      </p>
    </div>
  );
}

/**
 * The setup on the page, with no card: the logo and a hairline over two columns, the steps
 * stacked on the left and the current step beside them; on a phone, the step in mono over a
 * track, then the step.
 */
function PageStage({
  stepper,
  children,
}: {
  stepper: (props: { orientation: "horizontal" | "vertical" }) => React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <div className="@container mx-auto w-full max-w-[51rem]">
      <div className="flex flex-col gap-8">
        <div className="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-2 border-b border-border/60 pb-5">
          <Wordmark href="#home" mark={<AcmeMark />} size={24}>
            Acme
          </Wordmark>
          <p className="m-0 font-mono text-12 text-muted-foreground">Workspace setup</p>
        </div>
        <div className="grid gap-8 @3xl:grid-cols-[12rem_minmax(0,1fr)] @3xl:gap-12">
          <div className="@3xl:hidden">{stepper({ orientation: "horizontal" })}</div>
          <div className="hidden @3xl:block @3xl:border-e @3xl:border-border/60 @3xl:pe-8">
            {stepper({ orientation: "vertical" })}
          </div>
          <div className="flex max-w-xl min-w-0 flex-col gap-8">{children}</div>
        </div>
        <p className="m-0 border-t border-border/60 pt-5 text-13 leading-normal text-muted-foreground">
          Joining a team that already uses it? Ask them for an invitation instead.
        </p>
      </div>
    </div>
  );
}

function OnboardingFlow({
  initialStep = 0,
  initialSetup = emptySetup,
  layout = "card",
  guide = false,
}: {
  initialStep?: number;
  initialSetup?: Setup;
  /** `card`: the setup in a 20px card under the logo. `page`: on the page, under hairlines. */
  layout?: "card" | "page";
  /** Tippy beside the card, reacting to each step. */
  guide?: boolean;
}) {
  const [step, setStep] = React.useState(initialStep);
  const [setup, setSetup] = React.useState(initialSetup);
  const [errors, setErrors] = React.useState<Errors>({});
  const [pending, setPending] = React.useState(false);
  // Which way the last move went; null until the first one, so the first step does not animate in.
  const [direction, setDirection] = React.useState<keyof typeof stepEntrance | null>(null);
  const rootRef = React.useRef<HTMLDivElement>(null);
  const done = step >= steps.length;

  const update = (patch: Partial<Setup>) => setSetup((s) => ({ ...s, ...patch }));
  const go = (next: number) => {
    setDirection(next >= step ? "forward" : "back");
    setStep(next);
  };

  // A new step moves focus to its heading, so screen readers start reading from there.
  React.useEffect(() => {
    if (!direction) return;
    rootRef.current?.querySelector<HTMLElement>("[data-step-heading]")?.focus();
  }, [step]);

  const props: StepProps = {
    setup,
    update,
    errors,
    clearError: (name) =>
      setErrors((e) => {
        if (!(name in e)) return e;
        const next = { ...e };
        delete next[name];
        return next;
      }),
    onBack: () => go(step - 1),
    onNext: () => go(step + 1),
  };

  // Where people are: the step in mono over a track that fills as they go, or the steps stacked.
  // A server error on the address marks the first step.
  const stepper = ({ orientation = "horizontal" }: { orientation?: "horizontal" | "vertical" } = {}) => (
    <Stepper
      compact={orientation === "horizontal"}
      orientation={orientation}
      steps={steps.map((s, i) => (i === 0 && errors.slug ? { ...s, error: errors.slug } : s))}
      value={step}
      aria-label="Workspace setup"
    />
  );

  const page = layout === "page";
  const body = done ? (
    <Created
      key="created"
      className={direction ? stepEntrance[direction] : undefined}
      setup={setup}
      onRestart={() => {
        setSetup(emptySetup);
        setErrors({});
        go(0);
      }}
    />
  ) : (
    <>
      <CardHeader>
        <CardTitle
          render={<h2 />}
          tabIndex={-1}
          data-step-heading
          className={`outline-none ${page ? "text-28 sm:text-32" : ""}`}
        >
          {copy[step]!.title}
        </CardTitle>
        <CardDescription>{copy[step]!.description}</CardDescription>
      </CardHeader>
      {/* Keyed by step, so each step's body mounts afresh and plays its entrance once. */}
      <div key={step} className={direction ? stepEntrance[direction] : undefined}>
        {step === 0 && <WorkspaceStep {...props} />}
        {step === 1 && <TeamStep {...props} />}
        {step === 2 && <PreferencesStep {...props} />}
        {step === 3 && (
          <ReviewStep
            {...props}
            onEdit={go}
            onCreated={() => go(steps.length)}
            onPendingChange={setPending}
            onTaken={(error) => {
              setErrors({ slug: error });
              go(0);
            }}
          />
        )}
      </div>
    </>
  );

  if (page)
    return (
      <div ref={rootRef} className="w-full">
        <PageStage stepper={stepper}>{body}</PageStage>
      </div>
    );

  return (
    <Stage
      move={guide ? tippyMove({ step, done, pending, refused: step === 0 && !!errors.slug }) : undefined}
    >
      <div ref={rootRef} className="flex flex-col gap-8">
        {stepper()}
        {body}
      </div>
    </Stage>
  );
}

export function Onboarding() {
  return <OnboardingFlow />;
}
```

A notes app's first run: four steps in one 20px card under the logo, on a fading `blueprint` grid.

1. **Workspace** — a name and an address that follows it.
2. **Team** — up to five optional invites.
3. **Preferences** — first use, weekly summary.
4. **Review** — each answer with a change link.

## Usage

```tsx
import {
  Button,
  Card,
  CardHeader,
  CardTitle,
  Field,
  FieldLabel,
  Form,
  FormActions,
  Input,
  Stepper,
} from "@zonsh/ui";

const steps = [
  { id: "workspace", title: "Workspace" },
  { id: "team", title: "Team" },
  { id: "preferences", title: "Preferences" },
  { id: "review", title: "Review" },
];

const [step, setStep] = React.useState(0);

<Card className="w-full max-w-xl">
  <Stepper compact steps={steps} value={step} aria-label="Workspace setup" />
  <CardHeader>
    <CardTitle render={<h2 />} tabIndex={-1}>
      Name your workspace
    </CardTitle>
  </CardHeader>
  <Form onFormSubmit={() => setStep(1)}>
    <Field name="name">
      <FieldLabel>Workspace name</FieldLabel>
      <Input required minLength={2} value={name} onValueChange={setName} />
    </Field>
    <FormActions align="between">
      <Button type="button" variant="ghost" onClick={() => setStep(step - 1)}>
        Back
      </Button>
      <Button type="submit">Continue</Button>
    </FormActions>
  </Form>
</Card>;
```

- `Stepper compact` — "02 / 04 · Team" over a track.
- `Form onFormSubmit` — runs only when the step is valid.
- `FormActions align="between"` — Back left, primary right.

Keep all answers in one object above the steps so nothing is lost going back or via the review's "Change" links. Steps validate with native constraints plus checks for a repeated address and the missing choice. Nothing is sent; give the address `taken` to see a server error sent back to step one, on the address field, selected.

The header and Stepper stay put; only the body changes, fading in from the end of the line on Continue and from the start on Back (mirrored right to left). Key the body by step so it mounts afresh with that one entrance — nothing leaves, nothing inside is staggered — and focus moves to the new step's heading.

## When to use

- Setup after sign-up, when a few answers make the product useful.
- Ask only what changes the first screen; the rest is Settings.
- One or two questions: one form, no stepper.
- A long one-off form: sections on one page.

## Examples

### With Tippy

Tippy reacts to each step beside the card, silent and hidden from screen readers. See [Tippy](tippy.md).

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Field, FieldDescription, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText, Radio, RadioGroup, Separator, Stepper, Switch } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon, PlusIcon, XIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, LATENCY, TAKEN_SLUG, MAX_INVITES, DOMAIN, Errors, Setup, emptySetup, steps, uses, slugify, useWait, SubmitButton, BackButton, StepProps, WorkspaceStep, TeamStep, PreferencesStep, ReviewStep, Created, stepEntrance, copy, tippyMove, Stage, PageStage, OnboardingFlow: as in the first example on this page that uses them.

/**
 * The same setup with Tippy beside the card. It stays where it stands and reacts to the step:
 * it waves at the start, thinks over the review and hops with a check when the workspace is made.
 */
export function WithTippy() {
  return <OnboardingFlow guide />;
}
```

### On the page

No card, steps down the left, for a setup that is the whole screen.

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Field, FieldDescription, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText, Radio, RadioGroup, Separator, Stepper, Switch } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon, PlusIcon, XIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, LATENCY, TAKEN_SLUG, MAX_INVITES, DOMAIN, Errors, Setup, emptySetup, steps, uses, slugify, useWait, SubmitButton, BackButton, StepProps, WorkspaceStep, TeamStep, PreferencesStep, ReviewStep, Created, stepEntrance, copy, tippyMove, Stage, PageStage, OnboardingFlow: as in the first example on this page that uses them.

/** The same setup on the page, with no card: the steps stacked beside the current one, under hairlines. */
export function OnThePage() {
  return <OnboardingFlow layout="page" />;
}
```

## The parts

| Part                   | Page                | Job                                                                     |
| ---------------------- | ------------------- | ----------------------------------------------------------------------- |
| `Stepper`              | Stepper             | Where people are: the step in mono over a track that fills as they go   |
| `Card`                 | Cards               | The 20px object the setup sits in, with its own padding                 |
| `Form`, `Field`        | Form, Field         | Each step's validation, errors by field name, and the actions row       |
| `InputGroup`           | Input Group         | The address with the domain as a mono prefix                            |
| `RadioGroup`, `Switch` | Radio Group, Switch | The first use, one of three; the weekly summary, on or off              |
| `Button`               | Button              | Back (ghost) and the one primary per step; "Change" links on the review |
| `Spinner`              | Spinner             | The pending "Create workspace", laid over the label to keep the width   |
| `Wordmark`             | Logo                | Your product's mark and name above the card — replace "Acme" with yours |
| `Tippy`                | Tippy               | With Tippy: the mascot beside the card, a move per step                 |

## Brand rules

- **Do** keep one primary per step, on the right; Back is ghost, left.
- **Do** name the last primary "Create workspace", not "Finish".
- **Do** let people skip optional steps, and say so.
- **Do** put a server error on the field it is about, even on an earlier step.
- **Don't** let people move past a step before it is valid.
- **Don't** disable Continue; show what is missing on press.
- **Don't** add promises or numbers; say what each step is for.

## Accessibility

- The stepper's track is a progress bar labelled "02 / 04 · Team", read as "Step 2 of 4". When the server refuses the address, the first step is marked "Needs attention" too.
- Moving to a step moves focus to its heading, so screen readers start from the top.
- Every control has a visible label or legend; invite fields are named "Teammate 2, email", remove buttons "Remove teammate 2". Removing one moves focus to the field taking its place.
- Errors are linked to their field and shown in words as well as red; focus moves to the first field with one, the missing choice included, shown on the radio group's legend.
- The pending submit is `aria-busy`, with a spinner labelled "Creating your workspace"; "Workspace created" is a `role="status"` line.
