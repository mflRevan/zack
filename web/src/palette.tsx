import { CommandDialog, type CommandEntry, useTheme } from "@zonsh/ui";
import { FolderIcon, MoonIcon, PaletteIcon, PenLineIcon, RefreshCwIcon, SearchIcon, SettingsIcon } from "./icons";
import { useLook } from "./look";
import { looks } from "./looks";
import { folderView, mailboxes, useAccountLooks, useApp, useFolders, useSyncNow } from "./state";

/** ⌘K: jump anywhere, run anything. */
export default function Palette({
  open,
  onOpenChange,
  onSearch,
}: {
  open: boolean;
  onOpenChange: (o: boolean) => void;
  onSearch: () => void;
}) {
  const { setView, compose, openSettings } = useApp();
  const { look, setLook } = useLook();
  const folders = useFolders().data ?? [];
  const accountLooks = useAccountLooks();
  const syncNow = useSyncNow();
  const { resolvedTheme, setTheme } = useTheme();
  const items: CommandEntry[] = [
    { value: "compose", label: "New message", group: "Actions", icon: <PenLineIcon />, hint: "C", onSelect: () => compose() },
    { value: "search", label: "Search mail", group: "Actions", icon: <SearchIcon />, hint: "/", onSelect: onSearch },
    {
      value: "sync",
      label: "Check for new mail",
      group: "Actions",
      icon: <RefreshCwIcon />,
      onSelect: () => void syncNow(),
    },
    {
      value: "theme",
      label: resolvedTheme === "dark" ? "Switch to light" : "Switch to dark",
      group: "Actions",
      icon: <MoonIcon />,
      keywords: ["theme", "dark", "light", "appearance"],
      onSelect: () => setTheme(resolvedTheme === "dark" ? "light" : "dark"),
    },
    { value: "settings", label: "Settings", group: "Actions", icon: <SettingsIcon />, hint: ",", onSelect: () => openSettings() },
    { value: "add-account", label: "Add an account", group: "Actions", keywords: ["connect", "setup", "login", "mail"], onSelect: () => openSettings("accounts") },
    { value: "agents", label: "Agent permissions", group: "Actions", keywords: ["mcp", "policy", "claude"], onSelect: () => openSettings("agents") },
    {
      value: "styles",
      label: "Switch style…",
      group: "Actions",
      icon: <PaletteIcon />,
      keywords: ["look", "theme", "appearance", "design"],
      onSelect: () => openSettings("appearance"),
    },
    ...looks.map((l) => ({
      value: `look-${l.id}`,
      label: `Style: ${l.name}`,
      hint: l.id === look.id ? "current" : undefined,
      group: "Styles",
      keywords: ["look", "style", "theme"],
      description: l.description,
      onSelect: () => setLook(l.id),
    })),
    ...Object.values(mailboxes).map((v) => ({
      value: `go-${v.id}`,
      label: v.title,
      group: "Go to",
      keywords: ["mailbox", "folder"],
      onSelect: () => setView(v),
    })),
    ...folders.map((f) => {
      const v = folderView(f.account, f.path);
      return { value: `folder-${v.id}`, label: v.title, hint: accountLooks(f.account).label, group: "Folders", icon: <FolderIcon />, onSelect: () => setView(v) };
    }),
  ];
  return <CommandDialog open={open} onOpenChange={onOpenChange} items={items} placeholder="Go to a mailbox or run an action…" />;
}
