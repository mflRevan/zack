import { Dialog, DialogContent, DialogTitle, Sidebar, SidebarGroup, SidebarItem } from "@zonsh/ui";
import { BanIcon, BotIcon, DatabaseIcon, GlobeIcon, InfoIcon, KeyIcon, KeyboardIcon, MailIcon, PaletteIcon } from "../icons";
import { useSession } from "../state";
import { About } from "./about";
import { Accounts } from "./accounts";
import { Agents } from "./agents";
import { Appearance } from "./appearance";
import { Keyboard } from "./keyboard";
import { SettingsNav } from "./nav";
import { Signin } from "./signin";
import { Remote } from "./remote";
import { Senders } from "./senders";
import { Storage } from "./storage";

export const sections = [
  { id: "appearance", label: "Appearance", icon: PaletteIcon, Body: Appearance },
  { id: "accounts", label: "Accounts", icon: MailIcon, Body: Accounts },
  { id: "signin", label: "Sign-in", icon: KeyIcon, Body: Signin },
  { id: "agents", label: "Agents", icon: BotIcon, Body: Agents },
  { id: "senders", label: "Senders", icon: BanIcon, Body: Senders },
  { id: "storage", label: "Storage", icon: DatabaseIcon, Body: Storage },
  { id: "remote", label: "Remote access", icon: GlobeIcon, Body: Remote },
  { id: "keyboard", label: "Keyboard", icon: KeyboardIcon, Body: Keyboard },
  { id: "about", label: "About", icon: InfoIcon, Body: About },
] as const;

export type SectionId = (typeof sections)[number]["id"];

/** The settings window: sections on the left, the chosen one on the right. New sections are one
 *  entry in `sections` and one component. */
export default function Settings({
  section,
  onSection,
  onClose,
}: {
  section: SectionId;
  onSection: (s: SectionId) => void;
  onClose: () => void;
}) {
  // Remote access is changed only on the computer running zack.
  const local = useSession().data?.channel === "local";
  const visible = sections.filter((s) => s.id !== "remote" || local);
  const current = visible.find((s) => s.id === section) ?? sections[0];
  const { Body } = current;
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent size="xl" className="overflow-hidden p-0">
        <DialogTitle className="sr-only">Settings</DialogTitle>
        <div className="grid h-[min(86vh,820px)] grid-cols-[minmax(0,1fr)] grid-rows-[auto_1fr] md:grid-cols-[13rem_minmax(0,1fr)] md:grid-rows-1">
          <aside className="flex flex-col gap-4 border-border/60 p-4 max-md:border-b md:border-e">
            <span className="px-1.5 font-heading text-xl font-light">Settings</span>
            <Sidebar standalone aria-label="Settings sections" className="max-md:hidden">
              <SidebarGroup>
                {visible.map((s) => (
                  <SidebarItem
                    key={s.id}
                    href={`#settings-${s.id}`}
                    current={s.id === current.id}
                    onClick={(e) => {
                      e.preventDefault();
                      onSection(s.id);
                    }}
                  >
                    <s.icon />
                    {s.label}
                  </SidebarItem>
                ))}
              </SidebarGroup>
            </Sidebar>
            {/* Phones: the sections as a row of chips. */}
            <div className="flex gap-1.5 overflow-x-auto md:hidden" role="tablist" aria-label="Settings sections">
              {visible.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  role="tab"
                  aria-selected={s.id === current.id}
                  onClick={() => onSection(s.id)}
                  className={`shrink-0 rounded-full px-3 py-1 text-sm ${s.id === current.id ? "material-row bg-foreground/[0.07]" : "text-muted-foreground"}`}
                >
                  {s.label}
                </button>
              ))}
            </div>
          </aside>
          <section className="min-h-0 overflow-y-auto px-6 py-6 md:px-10 md:py-8" aria-label={current.label}>
            <SettingsNav.Provider value={(s) => onSection(s as SectionId)}>
              <Body />
            </SettingsNav.Provider>
          </section>
        </div>
      </DialogContent>
    </Dialog>
  );
}
