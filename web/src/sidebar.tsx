import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarItem,
  SidebarMenuBadge,
  SidebarRail,
  SidebarSubmenu,
  Sortable,
  SortableItem,
  SortableList,
} from "@zonsh/ui";
import { Button, Tooltip, TooltipContent, TooltipTrigger } from "@zonsh/ui";
import {
  ArchiveIcon,
  ClockIcon,
  HourglassIcon,
  MessageIcon,
  TagIcon,
  SettingsIcon,
  CircleDotIcon,
  FlagIcon,
  FolderIcon,
  InboxIcon,
  MailIcon,
  SendIcon,
  ShieldAlertIcon,
  SquarePenIcon,
  Trash2Icon,
} from "./icons";
import type { Folder, Role } from "./api";
import { Mark, Wordmark } from "./logo";
import { useLook } from "./look";
import {
  type View,
  folderView,
  mailboxes,
  tagView,
  useAccountLooks,
  useAccountOrder,
  useAccounts,
  useApp,
  useDrafts,
  useFollowups,
  useFolders,
  useTags,
} from "./state";

const icons = {
  inbox: InboxIcon,
  unread: CircleDotIcon,
  flagged: FlagIcon,
  drafts: SquarePenIcon,
  sent: SendIcon,
  archive: ArchiveIcon,
  junk: ShieldAlertIcon,
  trash: Trash2Icon,
  needs: MessageIcon,
  waiting: HourglassIcon,
  snoozed: ClockIcon,
} as const;

const roleIcon: Partial<Record<Role, typeof InboxIcon>> = {
  inbox: InboxIcon,
  sent: SendIcon,
  drafts: SquarePenIcon,
  trash: Trash2Icon,
  junk: ShieldAlertIcon,
  archive: ArchiveIcon,
};

const unreadFor = (folders: Folder[], role: Role) =>
  folders.filter((f) => f.role === role).reduce((n, f) => n + f.unread, 0);

const count = (n: number) => (n > 999 ? `${Math.floor(n / 1000)}k` : String(n));

export function AppSidebar() {
  const { view, setView, openSettings } = useApp();
  const { look } = useLook();
  const folders = useFolders().data ?? [];
  const accounts = useAccounts().data ?? [];
  const pending = (useDrafts().data ?? []).filter((d) => d.status === "pending").length;
  const looks = useAccountLooks();
  const tags = useTags().data ?? [];
  const order = useAccountOrder();
  const needs = useFollowups("needs_reply").data?.length ?? 0;

  const item = (v: View, badge?: number) => {
    const Icon = icons[v.id as keyof typeof icons] ?? (v.id.startsWith("tag:") ? TagIcon : FolderIcon);
    return (
      <SidebarItem
        key={v.id}
        href={`#${v.id}`}
        current={view.id === v.id}
        onClick={(e) => {
          e.preventDefault();
          setView(v);
        }}
      >
        <Icon />
        {v.title}
        {badge ? <SidebarMenuBadge>{count(badge)}</SidebarMenuBadge> : null}
      </SidebarItem>
    );
  };

  const inboxUnread = unreadFor(folders, "inbox");

  return (
    <Sidebar aria-label="Mailboxes" size={look.layout.sidebarSize} variant={look.layout.sidebarVariant}>
      <SidebarHeader>
        {/* The wordmark; on the collapsed icon rail, just the Z, centred like the row icons. */}
        <div
          data-slot="zack-logo"
          className="flex min-h-(--z-header-h) items-center px-[10px] group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:px-0"
        >
          <Wordmark height={17} className="group-data-[collapsible=icon]/sidebar:hidden" />
          <Mark size={17} className="hidden group-data-[collapsible=icon]/sidebar:block" />
        </div>
      </SidebarHeader>
      <SidebarContent>
        <SidebarGroup>
          {item(mailboxes.inbox, inboxUnread)}
          {item(mailboxes.unread)}
          {item(mailboxes.flagged)}
          {item(mailboxes.drafts, pending)}
          {item(mailboxes.sent)}
          {item(mailboxes.archive)}
          {item(mailboxes.junk, unreadFor(folders, "junk"))}
          {item(mailboxes.trash)}
        </SidebarGroup>
        <SidebarGroup>
          <SidebarGroupLabel>Follow up</SidebarGroupLabel>
          {item(mailboxes.needs, needs)}
          {item(mailboxes.waiting)}
          {item(mailboxes.snoozed)}
        </SidebarGroup>
        {tags.length > 0 && (
          <SidebarGroup>
            <SidebarGroupLabel>Tags</SidebarGroupLabel>
            {tags.slice(0, 12).map((t) => item({ ...tagView(t.tag), title: t.tag }, t.conversations))}
          </SidebarGroup>
        )}
        {accounts.length > 0 && (
          <SidebarGroup>
            <SidebarGroupLabel>Accounts</SidebarGroupLabel>
            {/* Drag an account (touch: hold, then drag) to change the order everywhere. */}
            <Sortable value={order.ids} onValueChange={order.move} onMoveEnd={order.save}>
            <SortableList label="Accounts" className="m-0 flex list-none flex-col gap-0.5 p-0">
            {accounts.map((a) => {
              const own = folders.filter((f) => f.account === a.id);
              const active = own.some((f) => view.id === `${a.id}:${f.path}`);
              return (
                <SortableItem key={a.id} value={a.id} label={looks(a.id).label} className="rounded-[8px] data-sortable-overlay:bg-sidebar data-sortable-overlay:shadow-overlay">
                <SidebarSubmenu
                  label={looks(a.id).label}
                  active={active}
                  icon={
                    <MailIcon style={{ color: `var(--tone-${looks(a.id).tone})` }} aria-hidden />
                  }
                  tooltip={a.email}
                >
                  {own.map((f) => {
                    const v = folderView(a.id, f.path);
                    const Icon = roleIcon[f.role] ?? FolderIcon;
                    return (
                      <SidebarItem
                        key={v.id}
                        href={`#${v.id}`}
                        current={view.id === v.id}
                        onClick={(e) => {
                          e.preventDefault();
                          setView(v);
                        }}
                      >
                        <Icon />
                        {v.title}
                        {f.unread ? <SidebarMenuBadge>{count(f.unread)}</SidebarMenuBadge> : null}
                      </SidebarItem>
                    );
                  })}
                </SidebarSubmenu>
                </SortableItem>
              );
            })}
            </SortableList>
            </Sortable>
          </SidebarGroup>
        )}
      </SidebarContent>
      <SidebarFooter>
        <div className="flex items-center gap-2 px-[6px] pb-1 group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:px-0">
          <p className="m-0 min-w-0 flex-1 truncate font-mono text-[11px] text-muted-foreground group-data-[collapsible=icon]/sidebar:hidden">
            {accounts.length} {accounts.length === 1 ? "account" : "accounts"} · {look.name}
          </p>
          <Tooltip>
            <TooltipTrigger render={<Button variant="ghost" size="icon-sm" aria-label="Settings" onClick={() => openSettings()} />}>
              <SettingsIcon />
            </TooltipTrigger>
            <TooltipContent>Settings</TooltipContent>
          </Tooltip>
        </div>
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  );
}
