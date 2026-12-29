import { Button, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle } from "@zonsh/ui";
import { RefreshCwIcon, WarningIcon } from "./icons";

/** Something that couldn't be loaded: what, why, and a way to try again. */
export function LoadError({ title, error, onRetry }: { title: string; error: Error | null; onRetry: () => void }) {
  return (
    <Empty className="h-full" role="alert">
      <EmptyMedia>
        <WarningIcon />
      </EmptyMedia>
      <EmptyTitle>{title}</EmptyTitle>
      <EmptyDescription>{error?.message}</EmptyDescription>
      <EmptyActions>
        <Button variant="secondary" size="sm" onClick={onRetry}>
          <RefreshCwIcon />
          Try again
        </Button>
      </EmptyActions>
    </Empty>
  );
}
