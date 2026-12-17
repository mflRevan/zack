export function SectionHeader({ title, description, action }: { title: string; description?: string; action?: React.ReactNode }) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4">
      <div className="flex flex-col gap-1">
        <h3 className="m-0 font-heading text-2xl leading-tight font-light tracking-[-0.01em]">{title}</h3>
        {description && <p className="m-0 max-w-[60ch] text-sm text-muted-foreground">{description}</p>}
      </div>
      {action}
    </div>
  );
}

export const mb = (bytes: number) => bytes / 1_048_576;
