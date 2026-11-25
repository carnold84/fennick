import { useQuery } from "@tanstack/react-query";
import { api, type SyncState } from "@/lib/api";
import { formatTime } from "@/lib/format";

const levelColor = { info: "text-muted-foreground", warn: "text-amber-600 dark:text-amber-400", error: "text-red-600 dark:text-red-400" } as const;

export function ActivityPanel({ syncState }: { syncState: SyncState | undefined }) {
  const activity = useQuery({ queryKey: ["activity"], queryFn: () => api.getActivity(200) });
  const nameOf = (id: string | null) => syncState?.providers.find((p) => p.id === id)?.name;
  return (
    <section className="flex h-56 shrink-0 flex-col border-t">
      <div className="px-4 py-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">Activity</div>
      <div className="flex-1 overflow-auto px-4 pb-2 font-mono text-xs">
        {activity.data?.length === 0 && <div className="text-muted-foreground">Nothing yet.</div>}
        {activity.data?.map((e) => (
          <div key={e.id} className="flex gap-3 py-0.5">
            <span className="shrink-0 text-muted-foreground">{formatTime(e.at)}</span>
            {e.provider && <span className="w-24 shrink-0 truncate">{nameOf(e.provider)}</span>}
            <span className={levelColor[e.level]}>{e.message}</span>
          </div>
        ))}
      </div>
    </section>
  );
}
