import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "@zonsh/ui";
import { useEffect } from "react";
import { type UpdateInfo, api } from "./api";
import { useSession } from "./state";

const KEY = ["update"];
const busy = (s?: UpdateInfo["status"]) => s?.state === "checking" || s?.state === "downloading" || s?.state === "installing";

/** The app's update state, followed closely while something happens. */
export function useUpdate() {
  const qc = useQueryClient();
  const local = useSession().data?.channel === "local";
  const q = useQuery({
    queryKey: KEY,
    queryFn: api.update,
    enabled: local,
    refetchInterval: (query) => (busy(query.state.data?.status) ? 500 : 60_000),
    // The app goes away for a moment when it installs an update.
    retry: false,
  });
  const run = (fn: () => Promise<UpdateInfo>) => ({
    mutationFn: fn,
    onSuccess: (u: UpdateInfo) => qc.setQueryData(KEY, u),
    onError: (e: Error) => toast.error("That didn't work.", { description: e.message }),
  });
  return {
    info: q.data,
    busy: busy(q.data?.status),
    check: useMutation(run(api.checkUpdate)),
    install: useMutation(run(api.installUpdate)),
    set: useMutation({
      mutationFn: api.setUpdate,
      onSuccess: (u: UpdateInfo) => qc.setQueryData(KEY, u),
      onError: (e: Error) => toast.error("Couldn't save that.", { description: e.message }),
    }),
  };
}

/** Says once per version that an update is there. Installing is always the user's click. */
export function UpdateNotice({ onOpen }: { onOpen: () => void }) {
  const { info } = useUpdate();
  const version = info?.status.state === "available" ? info.status.version : undefined;
  useEffect(() => {
    if (!version || localStorage.getItem("zack-update-seen") === version) return;
    localStorage.setItem("zack-update-seen", version);
    toast(`zack ${version} is available.`, { timeout: 12_000, action: { label: "See update", onClick: onOpen } });
  }, [version]); // eslint-disable-line react-hooks/exhaustive-deps
  return null;
}
