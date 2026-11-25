import { useEffect, useRef, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { X } from "lucide-react";
import { ActivityPanel } from "@/components/ActivityPanel";
import { FileBrowser } from "@/components/FileBrowser";
import { RootGuardBanner } from "@/components/RootGuardBanner";
import { SetupScreen } from "@/components/SetupScreen";
import { Sidebar } from "@/components/Sidebar";
import { useMoveFlow } from "@/hooks/useMoveFlow";
import { useTauriEvents } from "@/hooks/useTauriEvents";
import { api, type RootKind } from "@/lib/api";
import { dropAttrsAt, finderDropTarget, type DropTarget } from "@/lib/drop";
import { errorMessage } from "@/lib/format";
import { rootLabel } from "@/lib/paths";

export default function App() {
  useTauriEvents();
  const setup = useQuery({ queryKey: ["setup"], queryFn: api.getSetup });
  if (setup.isPending) return null;
  if (!setup.data?.workspace) return <SetupScreen />;
  return <Main />;
}

/** Files dragged in from Finder: track the folder under the pointer and import on drop. */
function useFinderDrop(onError: (m: string) => void) {
  const qc = useQueryClient();
  const [target, setTarget] = useState<DropTarget | null>(null);
  const draggingFiles = useRef(false);

  useEffect(() => {
    const at = (pos: { x: number; y: number }) =>
      finderDropTarget(dropAttrsAt(pos.x / window.devicePixelRatio, pos.y / window.devicePixelRatio));
    const unlisten = getCurrentWebview().onDragDropEvent(async (event) => {
      const p = event.payload;
      if (p.type === "enter") {
        draggingFiles.current = p.paths.length > 0;
        if (draggingFiles.current) setTarget(at(p.position));
      } else if (p.type === "over") {
        if (draggingFiles.current) setTarget(at(p.position));
      } else if (p.type === "drop") {
        setTarget(null);
        draggingFiles.current = false;
        if (p.paths.length === 0) return;
        const t = at(p.position);
        try {
          await api.importPaths(p.paths, t.root, t.dir);
        } catch (e) {
          onError(errorMessage(e));
        }
        qc.invalidateQueries({ queryKey: ["dir"] });
      } else {
        setTarget(null);
        draggingFiles.current = false;
      }
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, [qc, onError]);

  return target;
}

function Main() {
  const [root, setRoot] = useState<RootKind>("synced");
  const [dir, setDir] = useState("");
  const [error, setError] = useState<string | null>(null);
  const syncState = useQuery({ queryKey: ["sync-state"], queryFn: api.getSyncState });
  const { requestMove, dialog } = useMoveFlow(setError);
  const finderTarget = useFinderDrop(setError);

  return (
    <div className="flex h-screen bg-background text-foreground">
      <Sidebar
        root={root}
        onSelectRoot={(r) => {
          setRoot(r);
          setDir("");
        }}
        syncState={syncState.data}
        onDropEntries={requestMove}
      />
      <main className="relative flex min-w-0 flex-1 flex-col">
        {syncState.data?.rootGuard && <RootGuardBanner guard={syncState.data.rootGuard} />}
        {error && (
          <div className="flex items-center gap-2 border-b border-red-200 bg-red-50 px-4 py-2 text-sm text-red-800 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-200">
            <span className="flex-1">{error}</span>
            <button onClick={() => setError(null)} aria-label="Dismiss">
              <X className="size-4" />
            </button>
          </div>
        )}
        <FileBrowser
          root={root}
          dir={dir}
          onNavigate={setDir}
          providers={syncState.data?.providers ?? []}
          onDropEntries={requestMove}
          finderTarget={finderTarget}
          onError={setError}
        />
        <ActivityPanel syncState={syncState.data} />
        {finderTarget && (
          <div className="pointer-events-none absolute inset-x-0 bottom-60 mx-auto w-fit rounded-full bg-neutral-900/85 px-4 py-1.5 text-sm text-white shadow dark:bg-neutral-100/90 dark:text-neutral-900">
            Import into {rootLabel(finderTarget.root)}
            {finderTarget.dir ? ` › ${finderTarget.dir}` : ""}
          </div>
        )}
      </main>
      {dialog}
    </div>
  );
}
