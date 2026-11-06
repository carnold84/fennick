import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";

/** Refresh queries when the Rust side reports changes. */
export function useTauriEvents() {
  const qc = useQueryClient();
  useEffect(() => {
    const subs = [
      listen("sync-state", () => {
        qc.invalidateQueries({ queryKey: ["sync-state"] });
        qc.invalidateQueries({ queryKey: ["dir", "synced"] });
      }),
      listen("activity", () => qc.invalidateQueries({ queryKey: ["activity"] })),
      listen("fs-changed", () => qc.invalidateQueries({ queryKey: ["dir"] })),
    ];
    return () => {
      subs.forEach((p) => p.then((unlisten) => unlisten()));
    };
  }, [qc]);
}
