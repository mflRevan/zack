# Sign in and sign up

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Checkbox, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupPasswordToggle, OtpField, Separator, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger, TwoTone } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon } from "lucide-react";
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

/* The fake backend for a fictional notes app. Nothing leaves the page: any email works, the
 * password "wrong" is refused, taken@example.com already has an account, and the one-time code is
 * always 246810. */
const DEMO_CODE = "246810";

const WRONG_PASSWORD = "wrong";

const TAKEN_EMAIL = "taken@example.com";

const LATENCY = 700;

const RESEND_COOLDOWN = 30;

const MIN_PASSWORD = 10;

const WRONG_PASSWORD_ERROR = "That password does not match this email. Check it, or reset it.";

type Errors = Record<string, string>;

type Mode = "sign-in" | "sign-up";

type Layout = "card" | "page" | "tippy";

/** Each step's title: the page's h1 when the form is the page, an h2 in a card. */
const StepHeading = React.createContext<"h1" | "h2">("h2");

function useStepHeading() {
  return React.useContext(StepHeading) === "h1" ? <h1 /> : <h2 />;
}

/** Fake latency that is cancelled when the component unmounts. */
function useWait() {
  const timers = React.useRef(new Set<ReturnType<typeof setTimeout>>());
  React.useEffect(() => {
    const pending = timers.current;
    return () => {
      pending.forEach(clearTimeout);
      pending.clear();
    };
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

/** Drops one field's error, returning the same object when there was none. */
function without(errors: Errors, name: string) {
  if (!(name in errors)) return errors;
  const next = { ...errors };
  delete next[name];
  return next;
}

/** The submit button keeps its width while pending: Button's `loading` lays a spinner over the label. */
function SubmitButton({
  pending,
  pendingLabel,
  children,
}: {
  pending: boolean;
  pendingLabel: string;
  children: React.ReactNode;
}) {
  return (
    <Button type="submit" loading={pending} loadingLabel={pendingLabel}>
      {children}
    </Button>
  );
}

/* ── Social sign-in ─────────────────────────────────────────────────────────────────────────── */

type Provider = "Google" | "GitHub" | "Apple";

/* The providers' own marks, drawn in the current ink: they name the provider, so they stay theirs. */
const providerMarks: Record<Provider, string> = {
  Google:
    "M12.48 10.92v3.28h7.84c-.24 1.84-.853 3.187-1.787 4.133-1.147 1.147-2.933 2.4-6.053 2.4-4.827 0-8.6-3.893-8.6-8.72s3.773-8.72 8.6-8.72c2.6 0 4.507 1.027 5.907 2.347l2.307-2.307C18.747 1.44 16.133 0 12.48 0 5.867 0 .307 5.387.307 12s5.56 12 12.173 12c3.573 0 6.267-1.173 8.373-3.36 2.16-2.16 2.84-5.213 2.84-7.667 0-.76-.053-1.467-.173-2.053H12.48z",
  GitHub:
    "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12",
  Apple:
    "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701",
};

const providers = Object.keys(providerMarks) as Provider[];

/**
 * Google, GitHub and Apple as a row of three equal buttons, each the provider's mark alone, named
 * "Continue with …" for assistive technology and in a tooltip; then an "or" rule. In an app each
 * goes to the provider and comes back signed in; here each waits a moment and finishes the flow,
 * with no code step: the provider has already checked the email.
 */
function SocialSignIn({ onProvider }: { onProvider: (provider: Provider) => void }) {
  const wait = useWait();
  const [pending, setPending] = React.useState<Provider | null>(null);
  return (
    <>
      <TooltipProvider>
        <div className="grid grid-cols-3 gap-2">
          {providers.map((provider) => (
            <Tooltip key={provider}>
              <TooltipTrigger
                render={
                  <Button
                    type="button"
                    variant="secondary"
                    className="w-full"
                    // While it opens, the button says so: its label is the spinner's.
                    aria-label={pending === provider ? `Opening ${provider}` : `Continue with ${provider}`}
                    loading={pending === provider}
                    loadingLabel={`Opening ${provider}`}
                    onClick={async () => {
                      if (pending) return;
                      setPending(provider);
                      await wait(LATENCY);
                      setPending(null);
                      onProvider(provider);
                    }}
                  />
                }
              >
                <svg aria-hidden viewBox="0 0 24 24" className="size-[18px] fill-current">
                  <path d={providerMarks[provider]} />
                </svg>
              </TooltipTrigger>
              <TooltipContent>Continue with {provider}</TooltipContent>
            </Tooltip>
          ))}
        </div>
      </TooltipProvider>
      <Separator label="or" />
    </>
  );
}

/** A link to the other flow. In an app it goes to its page; here it switches the block over. */
function ModeLink({
  to,
  onSwitch,
  children,
}: {
  to: Mode;
  onSwitch: (to: Mode) => void;
  children: React.ReactNode;
}) {
  return (
    <a
      href={`#${to}`}
      className="link text-foreground"
      onClick={(event) => {
        event.preventDefault();
        onSwitch(to);
      }}
    >
      {children}
    </a>
  );
}

/* ── Sign in ────────────────────────────────────────────────────────────────────────────────── */

interface CredentialsStepProps {
  defaultEmail?: string;
  defaultPassword?: string;
  defaultErrors?: Errors;
  /** Focus the email field on mount, when someone comes back from the code step. */
  autoFocusEmail?: boolean;
  onContinue: (email: string) => void;
  onProvider: (provider: Provider) => void;
}

function CredentialsStep({
  defaultEmail,
  defaultPassword,
  defaultErrors = {},
  autoFocusEmail,
  onContinue,
  onProvider,
}: CredentialsStepProps) {
  const heading = useStepHeading();
  const wait = useWait();
  const [visible, setVisible] = React.useState(false);
  const [pending, setPending] = React.useState(false);
  const [errors, setErrors] = React.useState<Errors>(defaultErrors);
  const passwordRef = React.useRef<HTMLInputElement>(null);

  return (
    <>
      <CardHeader>
        <p className="m-0 eyebrow">Step 1 of 2</p>
        <CardTitle render={heading}>Sign in</CardTitle>
        <CardDescription>With your Google, GitHub or Apple account, or with your email.</CardDescription>
      </CardHeader>

      <SocialSignIn onProvider={onProvider} />

      <Form
        errors={errors}
        onFormSubmit={async (values) => {
          if (pending) return;
          setPending(true);
          setErrors({});
          await wait(LATENCY);
          setPending(false);
          if (values.password === WRONG_PASSWORD) {
            setErrors({ password: WRONG_PASSWORD_ERROR });
            passwordRef.current?.select();
            return;
          }
          onContinue(String(values.email));
        }}
      >
        <Field name="email">
          <FieldLabel>Work email</FieldLabel>
          <Input
            required
            type="email"
            autoComplete="username"
            placeholder="alex@company.de"
            defaultValue={defaultEmail}
            autoFocus={autoFocusEmail}
          />
          <FieldError match="valueMissing">Enter the email address you signed up with.</FieldError>
          <FieldError match="typeMismatch">
            That does not look like an email address. Check the @ part.
          </FieldError>
        </Field>

        <Field name="password">
          <FieldLabel>Password</FieldLabel>
          <InputGroup>
            <InputGroupInput
              ref={passwordRef}
              required
              type={visible ? "text" : "password"}
              autoComplete="current-password"
              spellCheck={false}
              defaultValue={defaultPassword}
              onValueChange={() => setErrors((e) => without(e, "password"))}
            />
            <InputGroupAddon align="inline-end">
              <InputGroupPasswordToggle visible={visible} onVisibleChange={setVisible} />
            </InputGroupAddon>
          </InputGroup>
          <FieldError match="valueMissing">Enter your password.</FieldError>
          {errors.password && <FieldError match>{errors.password}</FieldError>}
        </Field>

        <FormActions align="between">
          <Button variant="link" nativeButton={false} render={<a href="#forgot-password" />}>
            Forgot your password?
          </Button>
          <SubmitButton pending={pending} pendingLabel="Checking your password">
            Continue
          </SubmitButton>
        </FormActions>
      </Form>
    </>
  );
}

function SignedIn({
  email,
  provider,
  onSignOut,
}: {
  email: string;
  provider?: Provider;
  onSignOut: () => void;
}) {
  // The step and its focused field are gone: focus starts again at the heading.
  const heading = useStepHeading();
  const headingRef = React.useRef<HTMLHeadingElement>(null);
  React.useEffect(() => headingRef.current?.focus(), []);
  return (
    <>
      <CardHeader>
        <p role="status" className="m-0 flex items-center gap-1.5 font-mono text-xs text-success">
          <CheckIcon aria-hidden className="size-3.5" />
          Signed in
        </p>
        <CardTitle render={heading} ref={headingRef} tabIndex={-1} className="outline-none">
          Welcome back
        </CardTitle>
        <CardDescription>
          You are signed in as <span className="wrap-anywhere text-foreground">{email}</span>
          {provider ? `, with ${provider}.` : "."}
        </CardDescription>
      </CardHeader>
      <Button variant="secondary" className="self-start" onClick={onSignOut}>
        Sign out
      </Button>
    </>
  );
}

/* ── Sign up ────────────────────────────────────────────────────────────────────────────────── */

interface Account {
  name: string;
  email: string;
}

interface DetailsStepProps {
  defaults?: Partial<Account>;
  defaultErrors?: Errors;
  /** Focus the email field on mount, when someone comes back from the code step to change it. */
  autoFocusEmail?: boolean;
  onCreated: (account: Account) => void;
  onProvider: (provider: Provider) => void;
  /** "Sign in instead", from the error on an email that already has an account. */
  onSignIn: (email: string) => void;
}

function DetailsStep({
  defaults = {},
  defaultErrors = {},
  autoFocusEmail,
  onCreated,
  onProvider,
  onSignIn,
}: DetailsStepProps) {
  const heading = useStepHeading();
  const wait = useWait();
  const [visible, setVisible] = React.useState(false);
  const [pending, setPending] = React.useState(false);
  const [errors, setErrors] = React.useState<Errors>(defaultErrors);
  const emailRef = React.useRef<HTMLInputElement>(null);

  return (
    <>
      <CardHeader>
        <p className="m-0 eyebrow">Step 1 of 2</p>
        <CardTitle render={heading}>Create your account</CardTitle>
        <CardDescription>Free for one person, on the Personal plan.</CardDescription>
      </CardHeader>

      <SocialSignIn onProvider={onProvider} />

      <Form
        errors={errors}
        onFormSubmit={async (values) => {
          if (pending) return;
          setPending(true);
          setErrors({});
          await wait(LATENCY);
          setPending(false);
          const email = String(values.email).trim();
          if (email.toLowerCase() === TAKEN_EMAIL) {
            setErrors({ email: "taken" });
            emailRef.current?.select();
            return;
          }
          onCreated({ name: String(values.name).trim(), email });
        }}
      >
        <Field name="name">
          <FieldLabel>Your name</FieldLabel>
          <Input required autoComplete="name" placeholder="Alex Weber" defaultValue={defaults.name} />
          <FieldError match="valueMissing">Tell us what to call you.</FieldError>
        </Field>

        <Field name="email">
          <FieldLabel>Work email</FieldLabel>
          <Input
            ref={emailRef}
            required
            type="email"
            autoComplete="email"
            placeholder="alex@company.de"
            defaultValue={defaults.email}
            autoFocus={autoFocusEmail}
            onChange={() => setErrors((e) => without(e, "email"))}
          />
          <FieldError match="valueMissing">Enter the email address you want to sign in with.</FieldError>
          <FieldError match="typeMismatch">
            That does not look like an email address. Check the @ part.
          </FieldError>
          {errors.email && (
            <FieldError match>
              This email already has an account.{" "}
              <a
                href="#sign-in"
                className="link"
                onClick={(event) => {
                  event.preventDefault();
                  onSignIn(emailRef.current?.value.trim() ?? "");
                }}
              >
                Sign in instead
              </a>
              , or use a different email.
            </FieldError>
          )}
        </Field>

        <Field name="password">
          <FieldLabel>Password</FieldLabel>
          <InputGroup>
            <InputGroupInput
              required
              minLength={MIN_PASSWORD}
              type={visible ? "text" : "password"}
              autoComplete="new-password"
              spellCheck={false}
            />
            <InputGroupAddon align="inline-end">
              <InputGroupPasswordToggle visible={visible} onVisibleChange={setVisible} />
            </InputGroupAddon>
          </InputGroup>
          <FieldDescription>
            At least {MIN_PASSWORD} characters. A few words you will remember work well.
          </FieldDescription>
          <FieldError match="valueMissing">Choose a password.</FieldError>
          <FieldError match="tooShort">
            That is shorter than {MIN_PASSWORD} characters. Add a word or two.
          </FieldError>
        </Field>

        <Field name="terms">
          <FieldLabel>
            <Checkbox required />
            <span>
              I agree to the{" "}
              <a href="#terms" className="link">
                terms
              </a>{" "}
              and have read the{" "}
              <a href="#privacy" className="link">
                privacy policy
              </a>
              .
            </span>
          </FieldLabel>
          <FieldError match="valueMissing" className="ps-7">
            Tick this box to create the account.
          </FieldError>
        </Field>

        <FormActions>
          <SubmitButton pending={pending} pendingLabel="Creating your account">
            Create account
          </SubmitButton>
        </FormActions>
      </Form>
    </>
  );
}

function Created({ account, provider }: { account: Account; provider?: Provider }) {
  // The step and its focused field are gone: focus starts again at the heading.
  const heading = useStepHeading();
  const headingRef = React.useRef<HTMLHeadingElement>(null);
  React.useEffect(() => headingRef.current?.focus(), []);
  const name = account.name.split(/\s+/)[0] ?? "";
  return (
    <>
      <CardHeader>
        <p role="status" className="m-0 flex items-center gap-1.5 font-mono text-xs text-success">
          <CheckIcon aria-hidden className="size-3.5" />
          Account created
        </p>
        <CardTitle render={heading} ref={headingRef} tabIndex={-1} className="outline-none">
          {name ? `Welcome, ${name}` : "Welcome"}
        </CardTitle>
        <CardDescription>
          You are signed in as <span className="wrap-anywhere text-foreground">{account.email}</span>
          {provider ? `, with ${provider}` : ""}. Next, set up a workspace for your notes.
        </CardDescription>
      </CardHeader>
      <Button className="self-start" nativeButton={false} render={<a href="#onboarding" />}>
        Set up your workspace
      </Button>
    </>
  );
}

/* ── The code, for both ─────────────────────────────────────────────────────────────────────── */

interface CodeCopy {
  title: string;
  /** What follows the email in "We sent a 6-digit code to …". */
  why: string;
  label: string;
  submit: string;
  pending: string;
  back: string;
  nothingArrived: string;
}

const signInCode: CodeCopy = {
  title: "Check your email",
  why: ".",
  label: "Sign-in code",
  submit: "Verify and sign in",
  pending: "Checking your code",
  back: "Use a different email",
  nothingArrived: "Nothing arrived?",
};

const signUpCode: CodeCopy = {
  title: "Check your inbox",
  why: " to make sure it is yours.",
  label: "Verification code",
  submit: "Verify email",
  pending: "Checking your code",
  back: "Change email",
  nothingArrived: "Nothing arrived? Check your spam folder, or",
};

interface CodeStepProps {
  email: string;
  copy: CodeCopy;
  /** Move focus into the code on mount, when the step follows the first one. */
  autoFocusCode?: boolean;
  /** Go back to the first step. Without it, the back link is not shown. */
  onBack?: () => void;
  onVerified: () => void;
}

function CodeStep({ email, copy, autoFocusCode, onBack, onVerified }: CodeStepProps) {
  const wait = useWait();
  const heading = useStepHeading();
  const codeRef = React.useRef<HTMLDivElement>(null);
  const [code, setCode] = React.useState("");
  const [pending, setPending] = React.useState(false);
  const [errors, setErrors] = React.useState<Errors>({});
  const [resending, setResending] = React.useState(false);
  const [resent, setResent] = React.useState(false);
  const [cooldown, setCooldown] = React.useState(0);
  /**
   * Counts the times the code starts over: a new code, or a wrong one. Each starts the form over,
   * nothing typed; clearing the digits in the same form would flag them as missing, since after a
   * submit a form checks its fields on every change. The server's error survives in `errors`.
   */
  const [round, setRound] = React.useState(0);
  /** Set when the next round comes from a new code, so its status line is read out once it is there. */
  const announce = React.useRef(false);

  React.useEffect(() => {
    if (autoFocusCode) codeRef.current?.querySelector("input")?.focus();
  }, [autoFocusCode]);

  // Once the fresh form is there: into the first slot, then, after a new code, the status line
  // changes, so it is read out.
  React.useEffect(() => {
    if (round === 0) return;
    codeRef.current?.querySelector("input")?.focus();
    if (announce.current) {
      announce.current = false;
      setResent(true);
    }
  }, [round]);

  // Count the resend cooldown down one second at a time.
  React.useEffect(() => {
    if (cooldown <= 0) return;
    const id = setTimeout(() => setCooldown((s) => s - 1), 1000);
    return () => clearTimeout(id);
  }, [cooldown]);

  async function resend() {
    if (resending || cooldown > 0) return;
    setResending(true);
    setResent(false);
    await wait(LATENCY);
    setResending(false);
    setCode("");
    setErrors({});
    setCooldown(RESEND_COOLDOWN);
    announce.current = true;
    setRound((r) => r + 1);
  }

  return (
    <>
      <CardHeader>
        <p className="m-0 eyebrow">Step 2 of 2</p>
        <CardTitle render={heading}>{copy.title}</CardTitle>
        <CardDescription>
          We sent a 6-digit code to <span className="wrap-anywhere text-foreground">{email}</span>
          {copy.why}
        </CardDescription>
      </CardHeader>

      <Form
        key={round}
        errors={errors}
        onFormSubmit={async (values) => {
          if (pending) return;
          setPending(true);
          setErrors({});
          await wait(LATENCY);
          setPending(false);
          if (values.code !== DEMO_CODE) {
            // Empty again, so the next digit typed starts a new code rather than sending this one.
            setCode("");
            setErrors({ code: "That code is not right. Check the latest email, or send a new code." });
            setRound((r) => r + 1);
            return;
          }
          onVerified();
        }}
      >
        <Field name="code">
          <FieldLabel>{copy.label}</FieldLabel>
          <OtpField
            ref={codeRef}
            length={6}
            required
            autoSubmit
            readOnly={pending}
            value={code}
            onValueChange={(value) => {
              setCode(value);
              setErrors((e) => without(e, "code"));
            }}
          />
          <FieldDescription>Paste the whole code if that is easier.</FieldDescription>
          <FieldError match="valueMissing">Enter the code from the email.</FieldError>
          <FieldError match="patternMismatch">The code has 6 digits. Check for a missing one.</FieldError>
          {errors.code && <FieldError match>{errors.code}</FieldError>}
        </Field>

        <div className="flex flex-col gap-1 text-13 leading-normal text-muted-foreground">
          <p className="m-0 flex flex-wrap items-center gap-x-1.5">
            {copy.nothingArrived}
            <Button
              type="button"
              variant="link"
              className="text-13 tabular-nums"
              aria-busy={resending}
              disabled={cooldown > 0}
              focusableWhenDisabled
              onClick={resend}
            >
              {resending ? "Sending…" : cooldown > 0 ? `Send a new code in ${cooldown}s` : "Send a new code"}
            </Button>
          </p>
          <p role="status" className="m-0">
            {resent ? `We sent a new code to ${email}. The old one no longer works.` : ""}
          </p>
        </div>

        <FormActions align={onBack ? "between" : "end"}>
          {onBack && (
            <Button type="button" variant="link" onClick={onBack}>
              <ArrowLeftIcon aria-hidden className="rtl:-scale-x-100" />
              {copy.back}
            </Button>
          )}
          <SubmitButton pending={pending} pendingLabel={copy.pending}>
            {copy.submit}
          </SubmitButton>
        </FormActions>
      </Form>
    </>
  );
}

/* ── The frame: in a card, on the page, or with Tippy ───────────────────────────────────────── */

type StepName = "first" | "code" | "done";

function DemoHint({ mode, step }: { mode: Mode; step: StepName }) {
  const strong = "text-foreground";
  let text: React.ReactNode = null;
  if (step === "code")
    text = (
      <>
        Demo: the code is <span className={`${strong} tabular-nums`}>{DEMO_CODE}</span>. Paste it or type it;
        the form sends itself when the last digit is in.
      </>
    );
  else if (step === "first" && mode === "sign-in")
    text = (
      <>
        Demo: any email works. Type the password <span className={strong}>{WRONG_PASSWORD}</span> to see the
        error.
      </>
    );
  else if (step === "first")
    text = (
      <>
        Demo: any email works but <span className={strong}>{TAKEN_EMAIL}</span>, which already has an account.
      </>
    );
  if (!text) return null;
  return <p className="m-0 font-mono text-xs leading-relaxed text-muted-foreground">{text}</p>;
}

/** The way to the other flow, under the first step. */
function ModeLine({ mode, onSwitch }: { mode: Mode; onSwitch: (to: Mode) => void }) {
  return (
    <p className="m-0 text-13 leading-normal text-muted-foreground">
      {mode === "sign-in" ? (
        <>
          No account yet?{" "}
          <ModeLink to="sign-up" onSwitch={onSwitch}>
            Create an account
          </ModeLink>
        </>
      ) : (
        <>
          Already have an account?{" "}
          <ModeLink to="sign-in" onSwitch={onSwitch}>
            Sign in
          </ModeLink>
        </>
      )}
    </p>
  );
}

function LegalLinks() {
  // 11px type, but a 24px target: the padding is taken back by the margin, so the row keeps its height.
  const link =
    "-my-1 inline-flex min-h-6 items-center py-1 transition-colors duration-(--duration-fade) ease-(--ease) hover:text-foreground";
  return (
    <nav aria-label="Legal">
      <ul className="m-0 flex list-none gap-5 p-0 font-mono text-11 tracking-[0.14em] text-muted-foreground uppercase">
        <li>
          <a href="#terms" className={link}>
            Terms
          </a>
        </li>
        <li>
          <a href="#privacy" className={link}>
            Privacy
          </a>
        </li>
      </ul>
    </nav>
  );
}

/* ── The page's other half: a picture for each flow ─────────────────────────────────────────── */

/** Where the docs site serves the pictures: two pieces from the zon gallery's duotone set. */
const FILES = `${import.meta.env.BASE_URL}files/`;

/**
 * One of the two flows' halves, in a shared grid cell: the current one is shown, the other fades
 * out under it, and the taller of the two sets the height, so switching flows moves nothing.
 */
function Layer({
  shown,
  className = "",
  children,
}: {
  shown: boolean;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <div
      aria-hidden={shown ? undefined : true}
      inert={!shown}
      className={`transition-opacity duration-[calc(var(--duration-fade)*2)] ease-(--ease) [grid-area:1/1] ${
        shown ? "opacity-100" : "opacity-0"
      } ${className}`}
    >
      {children}
    </div>
  );
}

const picture = "block w-full rounded-[20px] bg-muted object-cover";

/**
 * Sign in: a street at dusk, the way home, tall, with one line under it. Sign up: the line first,
 * a path into a field of flowers, and what a new account starts with, on hairlines. Only from
 * 48rem: narrower, the form is the whole page, and nothing comes before it.
 */
function ArtAside({ mode }: { mode: Mode }) {
  return (
    <div className="hidden min-w-0 items-start ps-16 @3xl/auth:grid @3xl/auth:py-2">
      <Layer shown={mode === "sign-in"} className="flex flex-col gap-8">
        <img
          src={`${FILES}sign-in-town.webp`}
          alt="A quiet street at dusk under the crescent moon: lit windows, a vending machine and a bicycle by the wall, in cobalt and cream."
          width={1200}
          height={800}
          decoding="async"
          className={`${picture} aspect-[4/5] max-h-[34rem] object-[72%_50%]`}
        />
        <TwoTone as="p" className="m-0 text-28">
          {"Welcome back."}
          {"Your notes are where you left them."}
        </TwoTone>
      </Layer>
      <Layer shown={mode === "sign-up"} className="flex flex-col gap-8">
        <TwoTone as="p" className="m-0 text-28">
          {"Start with a notebook of your own."}
          {"Bring the team in when you are ready."}
        </TwoTone>
        <img
          src={`${FILES}sign-up-flowers.webp`}
          alt="A path through a field of white flowers to a lone tree on a hill, the crescent moon in a cobalt sky, in cobalt and cream."
          width={1200}
          height={800}
          decoding="async"
          className={`${picture} aspect-[4/3] object-[60%_50%]`}
        />
        <ul className="m-0 list-none p-0 text-sm text-muted-foreground">
          {[
            "Free for one person, on the Personal plan.",
            "Your notes on every device, in sync.",
            "Invite people by email when you want to share.",
          ].map((line, i) => (
            <li key={line} className="flex gap-4 border-t border-border/60 py-3">
              <span className="font-mono text-xs leading-5 text-foreground tabular-nums">0{i + 1}</span>
              {line}
            </li>
          ))}
        </ul>
      </Layer>
    </div>
  );
}

/* ── Tippy, beside the form ─────────────────────────────────────────────────────────────────── */

let measurer: CanvasRenderingContext2D | null = null;

/** Where the caret is in a text field, on the page: after the text before it, as the field draws it. */
function caretOf(el: Element) {
  const r = el.getBoundingClientRect();
  const middle = { x: r.left + r.width / 2, y: r.top + r.height / 2 };
  if (!(el instanceof HTMLInputElement) || !/^(text|email|password|search|tel|url)$/.test(el.type))
    return middle;
  measurer ??= document.createElement("canvas").getContext("2d");
  if (!measurer) return middle;
  const cs = getComputedStyle(el);
  measurer.font = `${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  const before = el.value.slice(0, el.selectionEnd ?? el.value.length);
  // A hidden password is drawn in dots.
  const text = el.type === "password" ? "•".repeat(before.length) : before;
  const x = r.left + parseFloat(cs.paddingInlineStart) + measurer.measureText(text).width - el.scrollLeft;
  return { x: Math.max(r.left, Math.min(r.right, x)), y: middle.y };
}

const PASSWORD = "input[autocomplete$=password]";

/**
 * What Tippy does beside a form, read from the form itself (focus, typing, the password's type,
 * `aria-busy` and `aria-invalid`), so the steps know nothing of it: it watches the field being
 * typed in, its eyes on the caret; won't look while the password is shown, covering its eyes or
 * turning away by turns; thinks while the form is pending; shakes its head at an error and hops
 * with a check when the flow is done. With nothing in focus it follows the pointer. Off without
 * `enabled`, when there is no Tippy to tell.
 */
function useTippyCues(root: React.RefObject<HTMLElement | null>, done: boolean, enabled = true) {
  const [focus, setFocus] = React.useState<Element | null>(null);
  const [look, setLook] = React.useState<{ x: number; y: number } | null>(null);
  const [shown, setShown] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const [verdict, setVerdict] = React.useState<"shake" | "success" | null>(null);
  const [keys, setKeys] = React.useState(0);
  // Showing the password: which way it won't look this time (it takes turns, covering first).
  const [shy, setShy] = React.useState<"cover" | "away">("away");

  React.useEffect(() => {
    const el = root.current;
    if (!el || !enabled) return;
    let focused: Element | null = null;
    const track = () => {
      const pw = el.querySelector<HTMLInputElement>(PASSWORD);
      // The password field, shown, is where it won't look; else the caret in the field in focus.
      const at = focused ?? (pw?.type === "text" ? pw : null);
      setLook(at?.isConnected ? caretOf(at) : null);
    };
    const read = () => {
      const pw = el.querySelector<HTMLInputElement>(PASSWORD);
      const now = pw?.type === "text";
      setShown((was) => {
        if (now && !was) setShy((s) => (s === "cover" ? "away" : "cover"));
        return now;
      });
      setBusy(Boolean(el.querySelector("[aria-busy=true]")));
      track();
    };
    const onFocusIn = (e: FocusEvent) => {
      focused = e.target instanceof Element && e.target.matches("input,textarea") ? e.target : null;
      setFocus(focused);
      track();
    };
    const onFocusOut = () => {
      focused = null;
      setFocus(null);
      track();
    };
    const onInput = () => {
      track();
      setKeys((k) => k + 1);
    };
    const observer = new MutationObserver((records) => {
      for (const r of records)
        if (
          r.type === "attributes" &&
          r.attributeName === "aria-invalid" &&
          (r.target as Element).getAttribute("aria-invalid") === "true" &&
          r.oldValue !== "true"
        )
          setVerdict("shake");
      read();
    });
    observer.observe(el, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeOldValue: true,
      attributeFilter: ["type", "aria-busy", "aria-invalid"],
    });
    el.addEventListener("focusin", onFocusIn);
    el.addEventListener("focusout", onFocusOut);
    el.addEventListener("input", onInput);
    el.addEventListener("keyup", track);
    el.addEventListener("select", track);
    el.addEventListener("pointerup", track);
    // The caret moves when the page does, too.
    window.addEventListener("scroll", track, { capture: true, passive: true });
    window.addEventListener("resize", track);
    read();
    return () => {
      observer.disconnect();
      el.removeEventListener("focusin", onFocusIn);
      el.removeEventListener("focusout", onFocusOut);
      el.removeEventListener("input", onInput);
      el.removeEventListener("keyup", track);
      el.removeEventListener("select", track);
      el.removeEventListener("pointerup", track);
      window.removeEventListener("scroll", track, { capture: true });
      window.removeEventListener("resize", track);
    };
  }, [root, enabled]);

  // Done: a hop with a check.
  React.useEffect(() => {
    if (done) setVerdict("success");
  }, [done]);

  // A verdict is shown for a moment, then it goes back to what the form is doing.
  React.useEffect(() => {
    if (!verdict) return;
    const id = setTimeout(() => setVerdict(null), verdict === "success" ? 2600 : 1700);
    return () => clearTimeout(id);
  }, [verdict]);

  const move: TippyMove = verdict ?? (busy ? "think" : shown ? shy : focus ? "watch" : "idle");
  return { move, look, keys };
}

/** Poked: a giggle or a shy blush, by turns, each one round long. Neither moves it off its spot. */
const POKES: { move: TippyMove; ms: number }[] = [
  { move: "giggle", ms: 2000 },
  { move: "shy", ms: 2800 },
];

/**
 * Tippy where it stands, following the form. Poke it and it giggles or blushes, then settles: the
 * press is taken by Tippy alone, so focus stays in the field and nothing under it is dragged or
 * selected, and its canvas never moves — the moves play inside it.
 */
function PokableTippy({
  cues,
  facing,
  scale,
}: {
  cues: ReturnType<typeof useTippyCues>;
  facing: "left" | "right";
  scale: number;
}) {
  const wait = useWait();
  const [poke, setPoke] = React.useState<TippyMove | null>(null);
  const pokes = React.useRef(0);
  const poking = React.useRef(false);
  return (
    <Tippy
      move={poke ?? cues.move}
      facing={facing}
      scale={scale}
      lookAt={cues.look}
      followPointer={!cues.look}
      keystrokes={cues.keys}
      draggable={false}
      // A press would move focus out of the field, and a drag would start a selection.
      onMouseDown={(event) => event.preventDefault()}
      onPointerDown={async (event) => {
        event.preventDefault();
        if (poking.current) return;
        poking.current = true;
        const { move, ms } = POKES[pokes.current++ % POKES.length]!;
        setPoke(move);
        await wait(ms);
        poking.current = false;
        setPoke(null);
      }}
      className="shrink-0 cursor-pointer touch-manipulation"
    />
  );
}

/** Whether the page runs right to left, read once before the first paint. */
function useRtl(ref: React.RefObject<HTMLElement | null>) {
  const [rtl, setRtl] = React.useState(false);
  React.useLayoutEffect(() => {
    if (ref.current) setRtl(getComputedStyle(ref.current).direction === "rtl");
  }, [ref]);
  return rtl;
}

/* ── The frames: in a card, on the page, or with Tippy ──────────────────────────────────────── */

interface FrameProps {
  layout: Layout;
  mode: Mode;
  step: StepName;
  onSwitch: (to: Mode) => void;
  children: React.ReactNode;
}

/**
 * The frame stays while the flows change inside it: switching between sign in and sign up remounts
 * the flow, never the logo, the picture or Tippy, and nothing here is measured, so nothing jumps.
 */
function Frame(props: FrameProps) {
  return props.layout === "card" ? <CardFrame {...props} /> : <PageFrame {...props} />;
}

/** Card: the logo, a 20px card and the way to the other flow under it, on a blueprint grid that fades out. */
function CardFrame({ mode, step, onSwitch, children }: FrameProps) {
  return (
    <div className="relative isolate flex w-full justify-center py-6">
      <div
        aria-hidden
        className="blueprint pointer-events-none absolute inset-x-0 -inset-y-12 -z-1 [mask-image:radial-gradient(ellipse_50%_55%_at_50%_50%,#000_25%,transparent_80%)]"
      />
      <div data-layout="card" className="flex w-full flex-col items-center gap-8 py-2">
        <Wordmark href="#home" mark={<AcmeMark />} size={24}>
          Acme
        </Wordmark>
        <Card variant="card" className="w-full max-w-[27rem]">
          {children}
          {step !== "done" && (
            <div className="flex flex-col gap-4">
              <Separator />
              <DemoHint mode={mode} step={step} />
            </div>
          )}
        </Card>
        <div className="flex flex-col items-center gap-4 text-center">
          {step === "first" && <ModeLine mode={mode} onSwitch={onSwitch} />}
          <LegalLinks />
        </div>
      </div>
    </div>
  );
}

/**
 * Page and Tippy: no card. The form on the start side under the logo, a vertical hairline, and on
 * the other half the flow's picture, or Tippy, large and standing still. Below 48rem one column:
 * the form first; the picture is left out, and Tippy stands under the form, smaller.
 */
function PageFrame({ layout, mode, step, onSwitch, children }: FrameProps) {
  const tippy = layout === "tippy";
  const rootRef = React.useRef<HTMLDivElement>(null);
  const formRef = React.useRef<HTMLDivElement>(null);
  const rtl = useRtl(rootRef);
  const cues = useTippyCues(formRef, step === "done", tippy);
  return (
    <StepHeading.Provider value="h1">
      <div ref={rootRef} className="@container/auth flex w-full justify-center py-6">
        <div
          data-layout={layout}
          className="grid w-full max-w-5xl @3xl/auth:grid-cols-[minmax(0,26rem)_minmax(0,1fr)]"
        >
          {/* The form column; from 48rem the hairline runs down its end side, between it and the other half. */}
          <div
            ref={formRef}
            className="flex min-w-0 flex-col gap-8 @3xl/auth:border-e @3xl/auth:border-border/60 @3xl/auth:py-2 @3xl/auth:pe-16"
          >
            <Wordmark href="#home" mark={<AcmeMark />} size={24}>
              Acme
            </Wordmark>
            <Card variant="plain" className="pt-8 pb-0">
              {children}
              {step !== "done" && (
                <div className="flex flex-col gap-4 border-t border-border/60 pt-5">
                  {step === "first" && <ModeLine mode={mode} onSwitch={onSwitch} />}
                  <DemoHint mode={mode} step={step} />
                </div>
              )}
            </Card>
          </div>
          {tippy ? (
            <>
              {/* Narrow: under the form, facing along the line. */}
              <div className="flex justify-center pt-8 @3xl/auth:hidden">
                <PokableTippy cues={cues} facing={rtl ? "left" : "right"} scale={2} />
              </div>
              {/* Wide: in the other half, facing the form, centred in a box of its own height, so it stays
                  put while the form grows and shrinks; larger again from 64rem. Each size is its own
                  Tippy, so none is ever measured or resized, and the hidden one does not draw. */}
              <div className="hidden min-w-0 items-start ps-16 @3xl/auth:flex">
                <div className="flex h-[40rem] w-full items-center justify-center">
                  <div className="contents @5xl/auth:hidden">
                    <PokableTippy cues={cues} facing={rtl ? "right" : "left"} scale={3} />
                  </div>
                  <div className="hidden @5xl/auth:contents">
                    <PokableTippy cues={cues} facing={rtl ? "right" : "left"} scale={4} />
                  </div>
                </div>
              </div>
            </>
          ) : (
            <ArtAside mode={mode} />
          )}
        </div>
      </div>
    </StepHeading.Provider>
  );
}

const stepOrder: StepName[] = ["first", "code", "done"];

/**
 * A new step comes in from the way people are going: from the end when they go on, from the start
 * when they go back (so in a right-to-left page, from the left when they go on). No exit, no
 * stagger; under reduced motion only the fade is left. A flow switched to fades in.
 */
const stepEntrance = {
  forward:
    "transition-[opacity,translate] duration-[calc(var(--duration-fade)*4/3),calc(var(--duration)*4/3)] ease-(--ease) starting:opacity-0 starting:translate-x-3 rtl:starting:-translate-x-3",
  back: "transition-[opacity,translate] duration-[calc(var(--duration-fade)*4/3),calc(var(--duration)*4/3)] ease-(--ease) starting:opacity-0 starting:-translate-x-3 rtl:starting:translate-x-3",
  fade: "transition-opacity duration-[calc(var(--duration-fade)*4/3)] ease-(--ease) starting:opacity-0",
};

/** Which way the last step change went, worked out while rendering: null until the first one. */
function useDirectionOfTravel(step: StepName) {
  const [shown, setShown] = React.useState(step);
  const [direction, setDirection] = React.useState<"forward" | "back" | null>(null);
  if (shown !== step) {
    setShown(step);
    setDirection(stepOrder.indexOf(step) > stepOrder.indexOf(shown) ? "forward" : "back");
  }
  return direction;
}

/** The steps of a flow. Keyed by step, so each step mounts afresh and plays its entrance once. */
function Steps({ step, enter, children }: { step: StepName; enter?: boolean; children: React.ReactNode }) {
  const direction = useDirectionOfTravel(step);
  const entrance = direction ? stepEntrance[direction] : enter ? stepEntrance.fade : "";
  return (
    <div key={step} className={`flex flex-col gap-6 ${entrance}`}>
      {children}
    </div>
  );
}

/* ── The flows ──────────────────────────────────────────────────────────────────────────────── */

interface FlowProps {
  onSwitch: (to: Mode, email?: string) => void;
  /** Tells the frame which step is shown, for the hint, the way to the other flow and Tippy. */
  onStep: (step: StepName) => void;
  /** Fade the first step in: the flow was switched to. */
  enter?: boolean;
  defaultEmail?: string;
  defaultName?: string;
  defaultPassword?: string;
  defaultErrors?: Errors;
}

/** Who a provider signs in, in the demo. */
const PROVIDER_ACCOUNT: Account = { name: "Alex Weber", email: "alex@company.de" };

type SignInStep =
  | { name: "credentials"; returning: boolean }
  | { name: "code"; email: string }
  | { name: "done"; email: string; provider?: Provider };

/** Password, then code, then signed in. The defaults only fill the first visit to step one. */
function SignInFlow({ onStep, enter, defaultEmail = "", defaultPassword, defaultErrors }: FlowProps) {
  const [step, setStep] = React.useState<SignInStep>({ name: "credentials", returning: false });
  const [email, setEmail] = React.useState(defaultEmail);
  const go = (next: SignInStep) => {
    setStep(next);
    onStep(next.name === "credentials" ? "first" : next.name);
  };

  return (
    <Steps step={step.name === "credentials" ? "first" : step.name} enter={enter}>
      {step.name === "credentials" && (
        <CredentialsStep
          key={step.returning ? "returning" : "first"}
          defaultEmail={email}
          defaultPassword={step.returning ? undefined : defaultPassword}
          defaultErrors={step.returning ? undefined : defaultErrors}
          autoFocusEmail={step.returning}
          onContinue={(value) => {
            setEmail(value);
            go({ name: "code", email: value });
          }}
          onProvider={(provider) => go({ name: "done", email: PROVIDER_ACCOUNT.email, provider })}
        />
      )}
      {step.name === "code" && (
        <CodeStep
          email={step.email}
          copy={signInCode}
          autoFocusCode
          onBack={() => go({ name: "credentials", returning: true })}
          onVerified={() => go({ name: "done", email: step.email })}
        />
      )}
      {step.name === "done" && (
        <SignedIn
          email={step.email}
          provider={step.provider}
          onSignOut={() => {
            setEmail("");
            go({ name: "credentials", returning: true });
          }}
        />
      )}
    </Steps>
  );
}

type SignUpStep =
  | { name: "details"; returning: boolean }
  | { name: "code"; account: Account }
  | { name: "done"; account: Account; provider?: Provider };

/** Details, then the code, then the account. The defaults only fill the first visit to step one. */
function SignUpFlow({ onSwitch, onStep, enter, defaultEmail, defaultName, defaultErrors }: FlowProps) {
  const [step, setStep] = React.useState<SignUpStep>({ name: "details", returning: false });
  const [account, setAccount] = React.useState<Partial<Account>>({
    name: defaultName,
    email: defaultEmail,
  });
  const go = (next: SignUpStep) => {
    setStep(next);
    onStep(next.name === "details" ? "first" : next.name);
  };

  return (
    <Steps step={step.name === "details" ? "first" : step.name} enter={enter}>
      {step.name === "details" && (
        <DetailsStep
          key={step.returning ? "returning" : "first"}
          defaults={account}
          defaultErrors={step.returning ? undefined : defaultErrors}
          autoFocusEmail={step.returning}
          onSignIn={(email) => onSwitch("sign-in", email)}
          onCreated={(value) => {
            setAccount(value);
            go({ name: "code", account: value });
          }}
          onProvider={(provider) => go({ name: "done", account: PROVIDER_ACCOUNT, provider })}
        />
      )}
      {step.name === "code" && (
        <CodeStep
          email={step.account.email}
          copy={signUpCode}
          autoFocusCode
          onBack={() => go({ name: "details", returning: true })}
          onVerified={() => go({ name: "done", account: step.account })}
        />
      )}
      {step.name === "done" && <Created account={step.account} provider={step.provider} />}
    </Steps>
  );
}

/** The demo's Flow control, shown by the docs frame in its toolbar: `flow="in"` or `"up"`. */
type Flow = "in" | "up";

const flowControls = [
  {
    name: "flow",
    label: "Flow",
    options: [
      { value: "in", label: "Sign in" },
      { value: "up", label: "Sign up" },
    ],
  },
];

const modeOf = (flow: Flow): Mode => (flow === "up" ? "sign-up" : "sign-in");

interface AuthProps extends Omit<FlowProps, "onSwitch" | "onStep" | "enter"> {
  /** The flow to show; changing it starts that flow afresh. Defaults to sign in. */
  flow?: Flow;
  layout?: Layout;
}

/**
 * Sign in and sign up in one block. The links between the flows switch the mode, and so does the
 * frame's Flow control; a new mode starts its flow from the first step, carrying the email over when
 * a taken email's "Sign in instead" sent it. The frame stays; only the flow inside it starts over.
 */
function Auth({ flow = "in", layout = "card", ...defaults }: AuthProps) {
  const [mode, setMode] = React.useState(modeOf(flow));
  const [step, setStep] = React.useState<StepName>("first");
  // Each switch of mode is a fresh flow; the first one gets the demo's defaults.
  const [visit, setVisit] = React.useState<{ n: number; email?: string }>({ n: 0 });
  const flowDefaults = visit.n === 0 ? defaults : { defaultEmail: visit.email };

  function switchMode(to: Mode, email?: string) {
    if (to === mode) return;
    setMode(to);
    setStep("first");
    setVisit((v) => ({ n: v.n + 1, email }));
  }

  // The frame's control changed: that flow, from its first step.
  const [asked, setAsked] = React.useState(flow);
  if (asked !== flow) {
    setAsked(flow);
    switchMode(modeOf(flow));
  }

  const Flow = mode === "sign-in" ? SignInFlow : SignUpFlow;
  return (
    <Frame layout={layout} mode={mode} step={step} onSwitch={switchMode}>
      <Flow
        key={`${mode}-${visit.n}`}
        onSwitch={switchMode}
        onStep={setStep}
        enter={visit.n > 0}
        {...flowDefaults}
      />
    </Frame>
  );
}

/* ── Demos ──────────────────────────────────────────────────────────────────────────────────── */

export function SignInCard({ flow }: { flow?: Flow }) {
  return <Auth flow={flow} />;
}
SignInCard.controls = flowControls;
```

Two ways into a fictional notes app, in three versions: in a card, on the page beside a picture, and beside Tippy. The demo's **Flow** control, and the links between the flows, switch sign in and sign up; only the form fades in anew.

- **Sign in**: Google, GitHub and Apple icon buttons, "or", email and password, then a 6-digit emailed code that signs in on the last digit.
- **Sign up**: the same providers, then name, work email, password and the terms, then a code that verifies the email.

A provider skips the code and shows a spinner while it opens. Nothing is sent: the password `wrong` is refused, `taken@example.com` is taken, the code is `246810`, and providers finish as Alex Weber.

## Usage

```tsx
import { Button, Field, FieldError, FieldLabel, Form, FormActions, Input } from "@zonsh/ui";

// Server errors go into `errors`, keyed by field name, and show on their field.
<Form errors={errors} onFormSubmit={signIn}>
  <Field name="email">
    <FieldLabel>Work email</FieldLabel>
    <Input required type="email" autoComplete="username" />
    <FieldError match="valueMissing">Enter the email address you signed up with.</FieldError>
  </Field>
  <Field name="password">
    <FieldLabel>Password</FieldLabel>
    <Input required type="password" autoComplete="current-password" />
    {errors.password && <FieldError match>{errors.password}</FieldError>}
  </Field>
  <FormActions>
    <Button type="submit" loading={pending} loadingLabel="Checking your password">
      Continue
    </Button>
  </FormActions>
</Form>;
```

- `Form.errors` — server errors by field name, shown on that field.
- `Button.loading` / `loadingLabel` — the pending submit, named, its width kept.
- `OtpField.autoSubmit` — submits on the last digit.

## When to use

- **Card** when the form shares the screen or sits in a dialog; **On the page** when the page is the form; **With Tippy** for a lighter voice.
- Offer only the providers you support; with none, drop the buttons and the "or".
- Password only: drop the code step (Form → Sign in). A magic code: start at the code step. Invitation only: leave sign-up out and say how to get invited.
- After sign-up, continue with the Onboarding block.

## Card

A 27rem card (full width on a phone) under the logo on a fading `blueprint` grid, the other flow and legal links below. A new step fades in from the end going on, from the start going back. "Send a new code in 30s" counts in tabular figures.

The other steps:

```tsx
import {
  Button,
  Card,
  CardHeader,
  CardTitle,
  Checkbox,
  Field,
  FieldDescription,
  FieldError,
  FieldLabel,
  Form,
  FormActions,
  Input,
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupPasswordToggle,
  OtpField,
  Separator,
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@zonsh/ui";

// Sign in, step one: email and password. Server errors go into `errors`, keyed by field name.
// `GoogleMark`, `continueWith` and the state are written out in full in the example above.
<Card className="w-full max-w-[27rem]">
  <CardHeader>
    <p className="eyebrow">Step 1 of 2</p>
    <CardTitle render={<h2 />}>Sign in</CardTitle>
  </CardHeader>
  <TooltipProvider>
    <div className="grid grid-cols-3 gap-2">
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              variant="secondary"
              className="w-full"
              aria-label="Continue with Google"
              onClick={() => continueWith("google")}
            />
          }
        >
          <GoogleMark aria-hidden className="size-[18px]" />
        </TooltipTrigger>
        <TooltipContent>Continue with Google</TooltipContent>
      </Tooltip>
      {/* GitHub and Apple the same */}
    </div>
  </TooltipProvider>
  <Separator label="or" />
  {/* the email and password form from Usage */}
</Card>;

// Sign up, step one, without a card: a `plain` Card is a top hairline and whitespace.
<Card variant="plain">
  <Form errors={errors} onFormSubmit={createAccount}>
    <Field name="email">
      <FieldLabel>Work email</FieldLabel>
      <Input required type="email" autoComplete="email" />
      {errors.email && (
        <FieldError match>
          This email already has an account.{" "}
          <a href="/sign-in" className="link">
            Sign in instead
          </a>
          , or use a different email.
        </FieldError>
      )}
    </Field>
    <Field name="password">
      <FieldLabel>Password</FieldLabel>
      <InputGroup>
        <InputGroupInput
          required
          minLength={10}
          type={visible ? "text" : "password"}
          autoComplete="new-password"
        />
        <InputGroupAddon align="inline-end">
          <InputGroupPasswordToggle visible={visible} onVisibleChange={setVisible} />
        </InputGroupAddon>
      </InputGroup>
      <FieldDescription>At least 10 characters. A few words you will remember work well.</FieldDescription>
      <FieldError match="tooShort">That is shorter than 10 characters. Add a word or two.</FieldError>
    </Field>
    <Field name="terms">
      <FieldLabel>
        <Checkbox required />
        <span>
          I agree to the{" "}
          <a href="/terms" className="link">
            terms
          </a>
          .
        </span>
      </FieldLabel>
      <FieldError match="valueMissing" className="ps-7">
        Tick this box to create the account.
      </FieldError>
    </Field>
    <FormActions>
      <Button type="submit">Create account</Button>
    </FormActions>
  </Form>
</Card>;

// Step two, in both flows: the code. `autoSubmit` sends the form when the last digit is in.
<Form errors={errors} onFormSubmit={verify}>
  <Field name="code">
    <FieldLabel>Sign-in code</FieldLabel>
    <OtpField length={6} required autoSubmit />
    {errors.code && <FieldError match>{errors.code}</FieldError>}
  </Field>
  <FormActions align="between">
    <Button type="button" variant="link" onClick={back}>
      Use a different email
    </Button>
    <Button type="submit">Verify and sign in</Button>
  </FormActions>
</Form>;
```

Native constraints catch empty, malformed and short fields, each with its `FieldError match`; what only the server knows goes into `errors` on its field, cleared on edit. Provider marks are 18px inline SVGs in the current ink.

## Examples

### On the page

The form in a 26rem column under the logo, a hairline, then a duotone picture in a 20px frame per flow:

- **Sign in**: a street at dusk under the crescent, then "Welcome back. Your notes are where you left them."
- **Sign up**: "Start with a notebook of your own. Bring the team in when you are ready.", a field of flowers, then three indexed lines on what a new account starts with.

The halves cross-fade in one grid cell. Pictures: `files/sign-in-town.webp`, `files/sign-up-flowers.webp` (1200px, about 230 KB). The form comes first in source order; below 48rem of the block's width the picture is left out. The steps sit in a `plain` Card.

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Checkbox, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupPasswordToggle, OtpField, Separator, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger, TwoTone } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, DEMO_CODE, WRONG_PASSWORD, TAKEN_EMAIL, LATENCY, RESEND_COOLDOWN, MIN_PASSWORD, WRONG_PASSWORD_ERROR, Errors, Mode, Layout, StepHeading, useStepHeading, useWait, without, SubmitButton, Provider, providerMarks, providers, SocialSignIn, ModeLink, CredentialsStepProps, CredentialsStep, SignedIn, Account, DetailsStepProps, DetailsStep, Created, CodeCopy, signInCode, signUpCode, CodeStepProps, CodeStep, StepName, DemoHint, ModeLine, LegalLinks, FILES, Layer, picture, ArtAside, measurer, caretOf, PASSWORD, useTippyCues, POKES, PokableTippy, useRtl, FrameProps, Frame, CardFrame, PageFrame, stepOrder, stepEntrance, useDirectionOfTravel, Steps, FlowProps, PROVIDER_ACCOUNT, SignInStep, SignInFlow, SignUpStep, SignUpFlow, Flow, flowControls, modeOf, AuthProps, Auth: as in the first example on this page that uses them.

export function OnThePage({ flow }: { flow?: Flow }) {
  return <Auth flow={flow} layout="page" />;
}
OnThePage.controls = flowControls;
```

### With Tippy

Tippy in place of the picture (4 CSS px per sprite pixel from 64rem, 3 below; under the form on a phone), never leaving its place. It reads the form (focus, typing, the password field's type, `aria-busy`, `aria-invalid`): watches the caret, looks away while the password shows, thinks while pending, shakes its head at an error, hops when done; poked, it giggles. Decoration only. See [Tippy](tippy.md).

```tsx
import { Button, Card, CardDescription, CardHeader, CardTitle, Checkbox, Field, FieldDescription, FieldError, FieldLabel, Form, FormActions, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupPasswordToggle, OtpField, Separator, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger, TwoTone } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { Tippy, type TippyMove } from "@zonsh/ui/tippy";
import { ArrowLeftIcon, CheckIcon } from "lucide-react";
import * as React from "react";

// AcmeMark, DEMO_CODE, WRONG_PASSWORD, TAKEN_EMAIL, LATENCY, RESEND_COOLDOWN, MIN_PASSWORD, WRONG_PASSWORD_ERROR, Errors, Mode, Layout, StepHeading, useStepHeading, useWait, without, SubmitButton, Provider, providerMarks, providers, SocialSignIn, ModeLink, CredentialsStepProps, CredentialsStep, SignedIn, Account, DetailsStepProps, DetailsStep, Created, CodeCopy, signInCode, signUpCode, CodeStepProps, CodeStep, StepName, DemoHint, ModeLine, LegalLinks, FILES, Layer, picture, ArtAside, measurer, caretOf, PASSWORD, useTippyCues, POKES, PokableTippy, useRtl, FrameProps, Frame, CardFrame, PageFrame, stepOrder, stepEntrance, useDirectionOfTravel, Steps, FlowProps, PROVIDER_ACCOUNT, SignInStep, SignInFlow, SignUpStep, SignUpFlow, Flow, flowControls, modeOf, AuthProps, Auth: as in the first example on this page that uses them.

export function WithTippy({ flow }: { flow?: Flow }) {
  return <Auth flow={flow} layout="tippy" />;
}
WithTippy.controls = flowControls;
```

## The parts

| Part         | Page        | Job                                                                                       |
| ------------ | ----------- | ----------------------------------------------------------------------------------------- |
| `Wordmark`   | Logo        | Your product's mark and name above the card or the form column, linking home — not zon's  |
| `Card`       | Cards       | `default`: the 20px object the steps sit in. `plain`: the same steps with no box          |
| `Button`     | Button      | The providers (secondary, icon only), the one primary per step, links for back and resend |
| `Tooltip`    | Tooltip     | "Continue with Google" on each provider's icon button                                     |
| `Separator`  | Separator   | The "or" between the providers and the email                                              |
| `Form`       | Form        | Native validation, server errors by field name, the actions row                           |
| `Field`      | Field       | Label, control, description and each error, linked for screen readers                     |
| `Input`      | Input       | The name and the email                                                                    |
| `InputGroup` | Input Group | The password with a ghost show / hide button inside the field                             |
| `Checkbox`   | Checkbox    | Agreement to the terms, required to create an account                                     |
| `OtpField`   | OTP Field   | The 6-digit code: one recessed square per digit, paste welcome                            |
| `TwoTone`    | Typography  | The line beside the picture on the page, in Licht, its second half muted                  |
| `Tippy`      | Tippy       | On the other half in the Tippy version, looking where the form tells it                   |

## Brand rules

- **Do** keep one primary per step, named for the outcome ("Continue", "Verify and sign in"); providers secondary; back, resend and "Forgot your password?" are links.
- **Do** name each provider in label and tooltip; never its colours.
- **Do** put the server's answer on its field with the way forward: "Sign in instead".
- **Do** state password rules in a `FieldDescription` and the error in the same words; say where the code went, and allow paste.
- **Do** let the form stand on the ground when it is the page.
- **Don't** disable the submit to signal missing fields.
- **Don't** reveal who has an account if accounts are private: "Does not match this email"; for sign up, accept and email the existing account.
- **Don't** add user numbers, ratings or quotes beside the form.
- **Don't** give Tippy words or let it move about.
- **Don't** colour the card: red for errors, green for "Signed in", each with text.

## Accessibility

- On the page each step's title is the page's `h1`; in a card it is an `h2`.
- Every control has a visible `FieldLabel`; errors and password rules are linked through `aria-describedby`.
- Provider marks are `aria-hidden`; a pending provider button is `aria-busy`, named "Opening Google".
- A wrong password, or a taken email, is selected for retyping; a wrong code empties the digits and focuses the first.
- The code step focuses the first digit; going back keeps and focuses the email and clears the password. At the end focus moves to the "Welcome" heading.
- The pending submit is `aria-busy` with a labelled spinner; repeats are ignored. Legal links reach 24px tall.
- "We sent a new code" is `role="status"`; the resend link stays focusable in its cooldown.
- `autoComplete`: `"username"`, `"current-password"`; `"name"`, `"email"`, `"new-password"`; `"one-time-code"`.
- Pictures have alt text; the faded one is hidden. Tippy is hidden and takes no focus; under reduced motion only its eyes move.
