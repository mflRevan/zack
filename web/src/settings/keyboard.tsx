import { Kbd, KbdShortcut } from "@zonsh/ui";
import { SectionHeader } from "./parts";

const groups: { title: string; keys: [string[], string][] }[] = [
  {
    title: "Moving",
    keys: [
      [["J"], "Next message"],
      [["K"], "Previous message"],
      [["Esc"], "Close the message"],
      [["/"], "Search"],
      [["mod", "K"], "Command palette"],
      [[","], "Settings"],
    ],
  },
  {
    title: "Acting",
    keys: [
      [["E"], "Archive"],
      [["#"], "Move to Trash"],
      [["S"], "Flag or unflag"],
      [["U"], "Mark read or unread"],
      [["D"], "Handled (Needs reply, Waiting)"],
      [["R"], "Reply"],
      [["A"], "Reply all"],
      [["F"], "Forward"],
      [["C"], "New message"],
      [["mod", "Enter"], "Send (in a message)"],
    ],
  },
  {
    title: "Going",
    keys: [
      [["G", "I"], "Inbox"],
      [["G", "S"], "Sent"],
      [["G", "O"], "Outbox"],
      [["G", "F"], "Flagged"],
      [["G", "A"], "Archive"],
    ],
  },
];

export function Keyboard() {
  return (
    <div className="flex flex-col gap-6">
      <SectionHeader title="Keyboard" description="zack is built to be used without the mouse. The keys follow Gmail where they overlap." />
      <div className="grid gap-8 md:grid-cols-2">
        {groups.map((g) => (
          <section key={g.title} className="flex flex-col gap-2">
            <div className="font-mono text-[11px] tracking-wide text-muted-foreground uppercase">{g.title}</div>
            <dl className="m-0 flex flex-col">
              {g.keys.map(([k, label]) => (
                <div key={label} className="flex items-center justify-between border-b border-border/50 py-2 text-sm">
                  <dt>{label}</dt>
                  <dd className="m-0">
                    {k.includes("mod") ? <KbdShortcut keys={k} /> : k.map((x, i) => <Kbd key={i} className="ms-1">{x}</Kbd>)}
                  </dd>
                </div>
              ))}
            </dl>
          </section>
        ))}
      </div>
    </div>
  );
}
