# Settings

```tsx
import { AlertDialog, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger, Avatar, Button, Field, FieldDescription, FieldError, FieldLabel, Fieldset, FieldsetLegend, Form, FormActions, Heading, Input, InputGroup, InputGroupAddon, InputGroupInput, InputGroupText, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemSeparator, ItemTitle, Section, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Switch, Tabs, TabsList, TabsPanel, TabsTab, Tag, Text, Textarea, Toaster, toast } from "@zonsh/ui";
import { ImageUpIcon, LaptopIcon, MonitorIcon, SmartphoneIcon, Trash2Icon, UserPlusIcon } from "lucide-react";
import * as React from "react";

type Profile = { name: string; email: string; bio: string; language: string; photo: string | null };

type Workspace = { name: string; slug: string; timeZone: string };

type Notifications = Record<(typeof notificationRows)[number]["id"], boolean>;

const initialProfile: Profile = {
  name: "Alex Weber",
  email: "alex@example.com",
  bio: "I edit the newsletter and look after our photo archive.",
  language: "en-GB",
  photo: null,
};

const initialWorkspace: Workspace = { name: "Field Notes", slug: "field-notes", timeZone: "Europe/Berlin" };

const languages = [
  { value: "en-GB", label: "English (UK)" },
  { value: "en-US", label: "English (US)" },
  { value: "de-DE", label: "Deutsch" },
  { value: "fr-FR", label: "Français" },
  { value: "nl-NL", label: "Nederlands" },
];

const timeZones = [
  { value: "Europe/London", label: "Europe/London" },
  { value: "Europe/Berlin", label: "Europe/Berlin" },
  { value: "America/New_York", label: "America/New_York" },
  { value: "Asia/Tokyo", label: "Asia/Tokyo" },
  { value: "UTC", label: "UTC" },
];

const notificationRows = [
  {
    id: "mentions",
    group: "email",
    label: "Mentions",
    description: "When someone mentions you in a comment or a note.",
  },
  {
    id: "summary",
    group: "email",
    label: "Weekly summary",
    description: "What changed in your projects, every Monday morning.",
  },
  {
    id: "product",
    group: "email",
    label: "Product updates",
    description: "Occasional notes about new features and changes.",
  },
  {
    id: "signIn",
    group: "security",
    label: "Sign-in alerts",
    description: "An email when your account is used on a new device.",
  },
] as const;

const notificationGroups = [
  { id: "email", legend: "Email" },
  { id: "security", legend: "Security" },
] as const;

/** The people in the workspace. The owner's role is fixed; the others change at once. */
const members = [
  { id: "alex", name: "Alex Weber", email: "alex@example.com", role: "owner" },
  { id: "sam", name: "Sam Okoro", email: "sam@example.com", role: "admin" },
  { id: "lena", name: "Lena Fischer", email: "lena@example.com", role: "member" },
  { id: "tomas", name: "Tomás Rivera", email: "tomas@example.com", role: "viewer" },
];

const roles = [
  { value: "admin", label: "Admin" },
  { value: "member", label: "Member" },
  { value: "viewer", label: "Viewer" },
];

/** The devices this account is signed in on, the one in use first. */
const initialSessions = [
  {
    id: "mac",
    device: "Chrome on macOS",
    place: "Berlin",
    seen: "Active now",
    current: true,
    icon: LaptopIcon,
  },
  {
    id: "iphone",
    device: "Safari on iPhone",
    place: "Berlin",
    seen: "2 hours ago",
    current: false,
    icon: SmartphoneIcon,
  },
  {
    id: "pc",
    device: "Firefox on Windows",
    place: "Hamburg",
    seen: "3 days ago",
    current: false,
    icon: MonitorIcon,
  },
];

const SAVE_DELAY = 900;

/** A saved value and an editable draft of it, with a fake, timed save. */
function useDraft<T extends object>(initial: T) {
  const [saved, setSaved] = React.useState(initial);
  const [draft, setDraft] = React.useState(initial);
  const [saving, setSaving] = React.useState(false);
  const timer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);

  const dirty = (Object.keys(draft) as (keyof T)[]).some((key) => draft[key] !== saved[key]);
  const set = <K extends keyof T>(key: K, value: T[K]) =>
    setDraft((current) => ({ ...current, [key]: value }));
  const discard = () => setDraft(saved);
  const save = (onSaved: () => void) => {
    setSaving(true);
    const snapshot = draft;
    timer.current = setTimeout(() => {
      setSaved(snapshot);
      setSaving(false);
      onSaved();
    }, SAVE_DELAY);
  };
  return { saved, draft, dirty, saving, set, discard, save };
}

function SettingsSection({
  title,
  description,
  children,
  className,
  headingId,
}: {
  title: string;
  description: string;
  children: React.ReactNode;
  className?: string;
  /** Lets the heading take focus (tabIndex -1) by this id, for when what had focus is gone. */
  headingId?: string;
}) {
  return (
    <Section
      className={[
        "grid gap-5 py-8 first:border-t-0 first:pt-3 @2xl:grid-cols-[13rem_minmax(0,1fr)] @2xl:gap-10",
        className,
      ]
        .filter(Boolean)
        .join(" ")}
    >
      <div className="flex flex-col gap-1.5">
        <Heading
          level={4}
          as="h3"
          id={headingId}
          tabIndex={headingId ? -1 : undefined}
          className={headingId ? "outline-none" : undefined}
        >
          {title}
        </Heading>
        <Text size="sm" tone="muted">
          {description}
        </Text>
      </div>
      <div className="flex min-w-0 flex-col gap-5">{children}</div>
    </Section>
  );
}

/** The save row: a note on the left, Discard and the one primary on the right. */
function SaveRow({
  dirty,
  saving,
  onDiscard,
  label,
}: {
  dirty: boolean;
  saving: boolean;
  onDiscard: () => void;
  label: string;
}) {
  return (
    <FormActions align="between" className="pt-6 hairline">
      <p role="status" className="font-mono text-xs text-muted-foreground">
        {dirty && !saving ? "You have unsaved changes." : ""}
      </p>
      <div className="flex items-center gap-3">
        <Button
          type="button"
          variant="ghost"
          disabled={!dirty || saving}
          focusableWhenDisabled
          onClick={onDiscard}
        >
          Discard
        </Button>
        <Button type="submit" disabled={!dirty} focusableWhenDisabled loading={saving} loadingLabel={label}>
          Save changes
        </Button>
      </div>
    </FormActions>
  );
}

export function Settings() {
  const profile = useDraft(initialProfile);
  const workspace = useDraft(initialWorkspace);
  const [notifications, setNotifications] = React.useState<Notifications>({
    mentions: true,
    summary: true,
    product: false,
    signIn: true,
  });

  // Photo previews stay in the browser as object URLs; release them when the page goes away.
  const photoInput = React.useRef<HTMLInputElement>(null);
  const objectUrls = React.useRef<string[]>([]);
  React.useEffect(() => () => objectUrls.current.forEach((url) => URL.revokeObjectURL(url)), []);

  const [memberRoles, setMemberRoles] = React.useState(() =>
    Object.fromEntries(members.map((member) => [member.id, member.role])),
  );
  const [twoStep, setTwoStep] = React.useState(true);
  const [sessions, setSessions] = React.useState(initialSessions);

  const changeRole = (member: (typeof members)[number], role: string) => {
    setMemberRoles((current) => ({ ...current, [member.id]: role }));
    const label = roles.find((r) => r.value === role)?.label.toLowerCase() ?? role;
    toast(`${member.name.split(" ")[0]} is now ${label === "admin" ? "an" : "a"} ${label}.`);
  };

  // Signing out removes the row that holds the pressed button. Focus goes to the next device's
  // button (or the one before, at the end), and to the "Devices" heading when only this device is
  // left — never to the page's body.
  const devicesId = React.useId();
  const focusAfterSignOut = React.useRef<string | null>(null);
  React.useEffect(() => {
    if (!focusAfterSignOut.current) return;
    document.getElementById(focusAfterSignOut.current)?.focus();
    focusAfterSignOut.current = null;
  }, [sessions]);

  const signOut = (ids: string[]) => {
    const names = sessions.filter((session) => ids.includes(session.id)).map((session) => session.device);
    const at = sessions.findIndex((session) => ids.includes(session.id));
    const others = (list: typeof sessions) => list.filter((s) => !s.current && !ids.includes(s.id));
    const next = others(sessions.slice(at))[0] ?? others(sessions.slice(0, at)).at(-1);
    focusAfterSignOut.current = next ? `${devicesId}-${next.id}` : `${devicesId}-heading`;
    setSessions((current) => current.filter((session) => !ids.includes(session.id)));
    toast(names.length === 1 ? `Signed out of ${names[0]}.` : `Signed out of ${names.length} devices.`);
  };

  const [deleteOpen, setDeleteOpen] = React.useState(false);
  const [deleting, setDeleting] = React.useState(false);
  const deleteTimer = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(deleteTimer.current), []);

  const pickPhoto = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    const url = URL.createObjectURL(file);
    objectUrls.current.push(url);
    profile.set("photo", url);
  };

  const toggleNotification = (row: (typeof notificationRows)[number], checked: boolean) => {
    setNotifications((current) => ({ ...current, [row.id]: checked }));
    toast(`${row.label} turned ${checked ? "on" : "off"}.`);
  };

  const deleteWorkspace = () => {
    setDeleting(true);
    deleteTimer.current = setTimeout(() => {
      setDeleting(false);
      setDeleteOpen(false);
      toast("Workspace deleted", { description: "This is a demo, so nothing was removed." });
    }, SAVE_DELAY);
  };

  return (
    <div className="@container w-full max-w-3xl">
      <Toaster />
      <header className="mb-6 flex flex-col gap-1.5">
        <Heading level={3} as="h2">
          Settings
        </Heading>
        <Text size="sm" tone="muted">
          Your profile, the workspace you share, and what we send you.
        </Text>
      </header>

      <Tabs defaultValue="profile">
        {/* Four tabs fit most phones with a little less room between them; on the narrowest the row scrolls. */}
        <TabsList variant="underline" className="gap-3 @md:gap-6">
          <TabsTab value="profile">Profile</TabsTab>
          <TabsTab value="workspace">Workspace</TabsTab>
          <TabsTab value="notifications">Notifications</TabsTab>
          <TabsTab value="security">Security</TabsTab>
        </TabsList>

        <TabsPanel value="profile">
          <Form
            className="gap-0"
            onFormSubmit={() => profile.save(() => toast.success("Your profile is saved."))}
          >
            <SettingsSection title="Photo" description="Shown next to your comments and in the member list.">
              <div className="flex flex-wrap items-center gap-4">
                <Avatar size="lg" name={profile.draft.name} src={profile.draft.photo ?? undefined} />
                <div className="flex flex-wrap items-center gap-2">
                  <Button
                    type="button"
                    variant="secondary"
                    size="sm"
                    onClick={() => photoInput.current?.click()}
                  >
                    <ImageUpIcon aria-hidden />
                    Change photo
                  </Button>
                  {profile.draft.photo && (
                    <Button
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => profile.set("photo", null)}
                    >
                      Remove
                    </Button>
                  )}
                </div>
                <input ref={photoInput} type="file" accept="image/*" hidden onChange={pickPhoto} />
              </div>
              <p className="text-13 leading-normal text-muted-foreground">
                A square image works best. In this demo it stays in your browser.
              </p>
            </SettingsSection>

            <SettingsSection title="About you" description="How people in your workspace see you.">
              <Field name="name">
                <FieldLabel>Name</FieldLabel>
                <Input
                  required
                  autoComplete="name"
                  value={profile.draft.name}
                  onValueChange={(value) => profile.set("name", value)}
                />
                <FieldError match="valueMissing">Tell us what to call you.</FieldError>
              </Field>
              <Field name="email">
                <FieldLabel>Email</FieldLabel>
                <Input
                  required
                  type="email"
                  autoComplete="email"
                  value={profile.draft.email}
                  onValueChange={(value) => profile.set("email", value)}
                />
                <FieldDescription>Where we send sign-in links and the emails you choose.</FieldDescription>
                <FieldError match="valueMissing">We need an email address to reach you.</FieldError>
                <FieldError match="typeMismatch">
                  That does not look like an email address. Check the @ part.
                </FieldError>
              </Field>
              <Field name="bio">
                <FieldLabel>Short bio</FieldLabel>
                <Textarea value={profile.draft.bio} onValueChange={(value) => profile.set("bio", value)} />
                <FieldDescription>A sentence or two about what you work on.</FieldDescription>
              </Field>
            </SettingsSection>

            <SettingsSection title="Language" description="Used for menus, emails and dates.">
              <Field name="language">
                <FieldLabel>Interface language</FieldLabel>
                <Select
                  items={languages}
                  value={profile.draft.language}
                  onValueChange={(value) => value && profile.set("language", value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {languages.map((language) => (
                      <SelectItem key={language.value} value={language.value}>
                        {language.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </Field>
            </SettingsSection>

            <SaveRow
              dirty={profile.dirty}
              saving={profile.saving}
              onDiscard={profile.discard}
              label="Saving your profile"
            />
          </Form>
        </TabsPanel>

        <TabsPanel value="workspace">
          <Form
            className="gap-0"
            onFormSubmit={() => workspace.save(() => toast.success("Workspace settings are saved."))}
          >
            <SettingsSection title="Workspace" description="Everyone in the workspace sees these.">
              <Field name="workspaceName">
                <FieldLabel>Workspace name</FieldLabel>
                <Input
                  required
                  autoComplete="organization"
                  value={workspace.draft.name}
                  onValueChange={(value) => workspace.set("name", value)}
                />
                <FieldError match="valueMissing">Give the workspace a name.</FieldError>
              </Field>
              <Field name="slug">
                <FieldLabel>Workspace address</FieldLabel>
                {/* A web address reads left to right, in a right-to-left page too. */}
                <InputGroup dir="ltr">
                  <InputGroupInput
                    required
                    pattern="[a-z0-9\-]+"
                    value={workspace.draft.slug}
                    onValueChange={(value) => workspace.set("slug", value)}
                  />
                  <InputGroupAddon>
                    <InputGroupText>example.com/</InputGroupText>
                  </InputGroupAddon>
                </InputGroup>
                <FieldDescription>Old links stop working when you change it.</FieldDescription>
                <FieldError match="valueMissing">The workspace needs an address.</FieldError>
                <FieldError match="patternMismatch">Use lowercase letters, numbers and hyphens.</FieldError>
              </Field>
              <Field name="timeZone">
                <FieldLabel>Time zone</FieldLabel>
                <Select
                  items={timeZones}
                  value={workspace.draft.timeZone}
                  onValueChange={(value) => value && workspace.set("timeZone", value)}
                >
                  <SelectTrigger>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {timeZones.map((zone) => (
                      <SelectItem key={zone.value} value={zone.value}>
                        {zone.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <FieldDescription>Reminders and the weekly summary follow this time zone.</FieldDescription>
              </Field>
            </SettingsSection>

            <SaveRow
              dirty={workspace.dirty}
              saving={workspace.saving}
              onDiscard={workspace.discard}
              label="Saving workspace settings"
            />
          </Form>

          <SettingsSection
            className="mt-8"
            title="Members"
            description="Who can open the workspace, and what they can change. A new role applies at once."
          >
            <ItemGroup render={<ul />} aria-label="Members" className="gap-0">
              {members.map((member, i) => (
                <React.Fragment key={member.id}>
                  {i > 0 && <ItemSeparator />}
                  <Item render={<li />} size="sm" className="px-0">
                    <ItemMedia>
                      <Avatar name={member.name} aria-hidden />
                    </ItemMedia>
                    <ItemContent>
                      <ItemTitle>{member.name}</ItemTitle>
                      <ItemDescription>{member.email}</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                      {member.role === "owner" ? (
                        <span className="px-3 font-mono text-xs text-muted-foreground">Owner</span>
                      ) : (
                        <Select
                          items={roles}
                          value={memberRoles[member.id]}
                          onValueChange={(value) => value && changeRole(member, value)}
                        >
                          <SelectTrigger
                            size="sm"
                            aria-label={`Role for ${member.name}`}
                            className="w-32 min-w-0"
                          >
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            {roles.map((role) => (
                              <SelectItem key={role.value} value={role.value}>
                                {role.label}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                      )}
                    </ItemActions>
                  </Item>
                </React.Fragment>
              ))}
            </ItemGroup>
            <Button
              type="button"
              variant="secondary"
              className="self-start"
              onClick={() => toast("Invitations are not sent in this demo.")}
            >
              <UserPlusIcon aria-hidden />
              Invite people
            </Button>
          </SettingsSection>

          <SettingsSection
            className="mt-8"
            title="Danger zone"
            description="Deleting a workspace removes it for everyone in it."
          >
            <div className="flex flex-col items-start gap-4">
              <Text size="sm" tone="soft">
                Projects, files and history in {workspace.saved.name} are deleted with it. This cannot be
                undone.
              </Text>
              <AlertDialog open={deleteOpen} onOpenChange={(open) => !deleting && setDeleteOpen(open)}>
                <AlertDialogTrigger render={<Button variant="destructive" />}>
                  <Trash2Icon aria-hidden />
                  Delete workspace
                </AlertDialogTrigger>
                <AlertDialogContent>
                  <AlertDialogHeader>
                    <AlertDialogTitle>Delete {workspace.saved.name}?</AlertDialogTitle>
                    <AlertDialogDescription>
                      Everyone loses access to its projects, files and history. This cannot be undone.
                    </AlertDialogDescription>
                  </AlertDialogHeader>
                  <AlertDialogFooter>
                    <AlertDialogClose render={<Button variant="secondary" />} disabled={deleting}>
                      Keep workspace
                    </AlertDialogClose>
                    <Button
                      variant="destructive"
                      onClick={deleteWorkspace}
                      loading={deleting}
                      loadingLabel="Deleting workspace"
                    >
                      Delete workspace
                    </Button>
                  </AlertDialogFooter>
                </AlertDialogContent>
              </AlertDialog>
            </div>
          </SettingsSection>
        </TabsPanel>

        <TabsPanel value="notifications">
          <SettingsSection
            title="Email and alerts"
            description="These take effect as soon as you switch them. There is nothing to save."
          >
            {notificationGroups.map((group) => (
              <Fieldset key={group.id} className="gap-0">
                <FieldsetLegend className="mb-3">{group.legend}</FieldsetLegend>
                {notificationRows
                  .filter((row) => row.group === group.id)
                  .map((row) => (
                    <Field
                      key={row.id}
                      className="flex-row items-center justify-between gap-6 border-t border-border/60 py-4 last:border-b"
                    >
                      <div className="flex flex-col gap-1">
                        <FieldLabel>{row.label}</FieldLabel>
                        <FieldDescription>{row.description}</FieldDescription>
                      </div>
                      <Switch
                        checked={notifications[row.id]}
                        onCheckedChange={(checked) => toggleNotification(row, checked)}
                        nativeButton
                        render={<button type="button" />}
                      />
                    </Field>
                  ))}
              </Fieldset>
            ))}
          </SettingsSection>
        </TabsPanel>

        <TabsPanel value="security">
          <SettingsSection
            title="Password"
            description="Change it whenever you think someone else may know it."
          >
            <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
              <Text size="sm" tone="soft">
                Last changed on 12 June 2026.
              </Text>
              <Button
                type="button"
                variant="secondary"
                onClick={() =>
                  toast("Check your email", {
                    description: `We sent a link to set a new password to ${profile.saved.email}.`,
                  })
                }
              >
                Change password
              </Button>
            </div>
          </SettingsSection>

          <SettingsSection
            title="Two-step sign-in"
            description="A code from your phone as well as your password, on a device you have not used before."
          >
            <Field className="flex-row items-center justify-between gap-6">
              <div className="flex flex-col gap-1">
                <FieldLabel>Ask for a code</FieldLabel>
                <FieldDescription>From an authenticator app. It applies at once.</FieldDescription>
              </div>
              <Switch
                checked={twoStep}
                onCheckedChange={(checked) => {
                  setTwoStep(checked);
                  toast(`Two-step sign-in turned ${checked ? "on" : "off"}.`);
                }}
                nativeButton
                render={<button type="button" />}
              />
            </Field>
          </SettingsSection>

          <SettingsSection
            headingId={`${devicesId}-heading`}
            title="Devices"
            description="Where this account is signed in. Sign out of a device you no longer use or do not recognise."
          >
            <ItemGroup render={<ul />} aria-label="Signed-in devices" className="gap-0">
              {sessions.map((session, i) => (
                <React.Fragment key={session.id}>
                  {i > 0 && <ItemSeparator />}
                  <Item render={<li />} size="sm" className="px-0">
                    <ItemMedia variant="icon">
                      <session.icon />
                    </ItemMedia>
                    <ItemContent>
                      <ItemTitle>
                        {session.device}
                        {session.current && <Tag variant="muted">This device</Tag>}
                      </ItemTitle>
                      <ItemDescription>
                        {session.place} · {session.seen}
                      </ItemDescription>
                    </ItemContent>
                    {!session.current && (
                      <ItemActions>
                        <Button
                          type="button"
                          variant="ghost"
                          size="sm"
                          id={`${devicesId}-${session.id}`}
                          aria-label={`Sign out of ${session.device}`}
                          onClick={() => signOut([session.id])}
                        >
                          Sign out
                        </Button>
                      </ItemActions>
                    )}
                  </Item>
                </React.Fragment>
              ))}
            </ItemGroup>
            {sessions.length > 1 && (
              <Button
                type="button"
                variant="secondary"
                className="self-start"
                onClick={() =>
                  signOut(sessions.filter((session) => !session.current).map((session) => session.id))
                }
              >
                Sign out of other devices
              </Button>
            )}
          </SettingsSection>
        </TabsPanel>
      </Tabs>
    </div>
  );
}
```

Profile, Workspace, Notifications and Security under underline tabs, each pane in hairline sections (title left, fields right, stacking when narrow). Edit a field and "Save changes" wakes; save and a toast confirms; switches and member roles apply at once. Security changes the password by emailed link, toggles two-step sign-in and lists signed-in devices with Sign out. Saving is faked.

## Usage

- **`Tabs` with `TabsList variant="underline"`** — the panes of one page.
- **`Section` + `Form` / `FormActions`** — hairline groups, title beside fields, ending in one "Save changes".
- **`toast`** — confirms a save or a change, then goes away.

Keep saved values beside a draft and compare them for `dirty`; lift both above the tabs so an edit survives a pane switch (only the active `TabsPanel` is mounted).

```tsx
import { Button, Field, FieldLabel, Form, FormActions, Input, Section, Tabs, TabsList, TabsPanel, TabsTab, Toaster, toast } from "@zonsh/ui";

<>
  <Toaster />
  <Tabs defaultValue="profile">
    <TabsList variant="underline">
      <TabsTab value="profile">Profile</TabsTab>
      <TabsTab value="notifications">Notifications</TabsTab>
    </TabsList>
    <TabsPanel value="profile">
      <Form onFormSubmit={() => save(draft).then(() => toast.success("Your profile is saved."))}>
        <Section>
          <Field name="name">
            <FieldLabel>Name</FieldLabel>
            <Input required value={draft.name} onValueChange={(name) => setDraft({ ...draft, name })} />
          </Field>
        </Section>
        <FormActions>
          <Button type="submit" disabled={!dirty} focusableWhenDisabled>
            Save changes
          </Button>
        </FormActions>
      </Form>
    </TabsPanel>
    <TabsPanel value="notifications">…</TabsPanel>
  </Tabs>
</>;
```

## When to use

- Profile, workspace and notification settings. Fields that belong together save together; switches apply when flipped.
- One or two preferences: a `Switch` or `Select` beside what it changes.
- Sections with their own pages (Billing, Team): `Sidebar` navigation, not tabs.

## The parts

| Part                                       | Page          | Job                                                                  |
| ------------------------------------------ | ------------- | -------------------------------------------------------------------- |
| `Tabs` with `TabsList variant="underline"` | Tabs          | Switches between the panes of the page                               |
| `Section`                                  | Layout        | One hairline-ruled group: a title and description beside its fields  |
| `Form`, `FormActions`                      | Form          | Validates the fields and ends in the save row, primary on the right  |
| `Field`, `Input`, `Textarea`               | Field         | Name, email and bio, each with a label, a description and an error   |
| `InputGroup`                               | Input Group   | The workspace address, with its fixed prefix in mono                 |
| `Avatar`                                   | Avatar        | The photo, with initials until one is picked                         |
| `Select`                                   | Select        | Interface language and workspace time zone                           |
| `Fieldset`, `Switch`                       | Field, Switch | Notification rows under mono legends, each applied as it flips       |
| `Item`, `Tag`                              | Item, Tag     | Members with their role, and the signed-in devices, "This device" marked |
| `Spinner`                                  | Spinner       | Shows inside the button while a save or a delete runs                |
| `Toaster`, `toast`                         | Toast         | Confirms a save or a change, then goes away                          |
| `AlertDialog`                              | Alert Dialog  | Asks before the workspace is deleted, with two clearly named choices |

## Brand rules

- **Do** keep one primary per pane: "Save changes". Discard is `ghost`; the delete trigger and its confirm are `destructive`, never `primary`.
- **Do** keep "Save changes" disabled until something changed, and `focusableWhenDisabled` so focus stays while it saves. Never use it to point out errors: let people submit and show the `FieldError`.
- **Do** group with hairlines and whitespace; only the alert dialog is a card.
- **Do** write plain-noun labels and descriptions of what the setting does: "Where we send sign-in links and the emails you choose."
- **Don't** put a switch in a form that needs "Save changes"; use a `Checkbox`.
- **Don't** colour the danger zone; destructive ink on the button and the confirmation are enough.

## Accessibility

- The tabs are a real `tablist`, arrow keys move between them, and each pane is a `tabpanel` named by its tab.
- Every control has a visible label; descriptions and errors are linked through `aria-describedby`. On an invalid submit, focus moves to the first invalid field.
- The note beside the save row is `role="status"`, so "You have unsaved changes" is announced. While saving, the button is `aria-busy` and its spinner names what is being saved.
- Each notification row is a labelled `switch` with its description attached. The photo picker opens from a real button; the file input behind it is hidden.
- Each role picker is named for its member ("Role for Sam Okoro"), each Sign out for its device ("Sign out of Safari on iPhone"). Changes are confirmed in a toast.
- Signing out removes the focused row, so focus moves to the next device's Sign out, the previous one at the end, or the "Devices" heading (`tabIndex={-1}`) — never the page.
- The alert dialog cannot be dismissed by clicking outside. While the delete runs, Escape and "Keep workspace" do nothing, so nobody leaves halfway through.
