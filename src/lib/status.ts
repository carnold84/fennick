import type { Entry, EntryStatus, ProviderId, ProviderView } from "./api";

export type Tone = "ok" | "busy" | "warn" | "error" | "off" | "unavailable";

export interface ProviderSummary {
  tone: Tone;
  label: string;
  detail?: string;
}

/** One-line description of a Provider's State for the sidebar. */
export function providerSummary(p: ProviderView): ProviderSummary {
  const rt = p.runtime;
  if (p.enabled && rt?.state.kind === "error") return { tone: "error", label: "Error", detail: rt.state.message };
  if (p.enabled && !p.folder) return { tone: "error", label: "Error", detail: `${p.name} folder not found` };
  if (!p.folder) return { tone: "unavailable", label: "Not installed" };
  if (!p.enabled) return { tone: "off", label: "Off" };
  if (!rt) return { tone: "busy", label: "Starting…" };
  const { state } = rt;
  if (state.kind === "paused") {
    if (state.reason.kind === "deletionGuard") {
      const { removals, mirrorFiles } = state.reason;
      return { tone: "warn", label: "Needs approval", detail: `Would remove ${removals.length} of ${mirrorFiles} files` };
    }
    return { tone: "warn", label: "Paused" };
  }
  if (rt.syncing) return { tone: "busy", label: "Syncing…" };
  if (rt.retrying) {
    const n = rt.failures.length;
    return { tone: "warn", label: "Retrying", detail: `${n} ${n === 1 ? "file" : "files"} failed, retrying` };
  }
  return { tone: "ok", label: "Up to date" };
}

export interface Badge {
  id: ProviderId;
  name: string;
  status: EntryStatus;
}

/** The status badges for an entry: one per Enabled Provider that reported on it. */
export function entryBadges(entry: Entry, providers: ProviderView[]): Badge[] {
  return providers.flatMap((p) => {
    const status = entry.status[p.id];
    return p.enabled && status ? [{ id: p.id, name: p.name, status }] : [];
  });
}
