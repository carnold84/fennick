// Typed wrappers around the Rust commands (src-tauri/src/commands.rs).
import { invoke } from "@tauri-apps/api/core";

export type RootKind = "synced" | "local";
export type ProviderId = "dropbox" | "google-drive" | "icloud-drive";
export type EntryStatus = "copied" | "pending" | "error";

export interface Setup {
  workspace: string | null;
  syncedRoot: string | null;
  localRoot: string | null;
}

export interface Failure {
  path: string;
  message: string;
  transient: boolean;
}

export type PauseReason =
  | { kind: "deletionGuard"; removals: string[]; mirrorFiles: number }
  | { kind: "user" };

export type ProviderState =
  | { kind: "active" }
  | { kind: "paused"; reason: PauseReason }
  | { kind: "error"; message: string };

export interface ProviderRuntime {
  state: ProviderState;
  syncing: boolean;
  failures: Failure[];
  lastSyncedAt: number | null;
  retrying: boolean;
}

export interface ProviderView {
  id: ProviderId;
  name: string;
  folder: string | null;
  enabled: boolean;
  runtime: ProviderRuntime | null;
}

export type RootGuard = { kind: "missing" } | { kind: "emptied"; mirrorFiles: number };

export interface SyncState {
  rootGuard: RootGuard | null;
  providers: ProviderView[];
}

export interface MirrorContents {
  files: number;
  sample: string[];
}

export type EnableOutcome =
  | { kind: "enabled" }
  | { kind: "disabled" }
  | { kind: "needsTakeover"; contents: MirrorContents };

export interface Entry {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  modifiedMs: number;
  status: Partial<Record<ProviderId, EntryStatus>>;
}

export interface ActivityEvent {
  id: number;
  at: number;
  level: "info" | "warn" | "error";
  provider: ProviderId | null;
  message: string;
}

export const api = {
  getSetup: () => invoke<Setup>("get_setup"),
  createWorkspace: (parent: string) => invoke<Setup>("create_workspace", { parent }),
  getSyncState: () => invoke<SyncState>("get_sync_state"),
  setProviderEnabled: (id: ProviderId, enabled: boolean) =>
    invoke<EnableOutcome>("set_provider_enabled", { id, enabled }),
  confirmTakeover: (id: ProviderId) => invoke<void>("confirm_takeover", { id }),
  approveRemovals: (id: ProviderId) => invoke<void>("approve_removals", { id }),
  keepPaused: (id: ProviderId) => invoke<void>("keep_paused", { id }),
  resumeProvider: (id: ProviderId) => invoke<void>("resume_provider", { id }),
  approveEmptyRoot: () => invoke<void>("approve_empty_root"),
  syncNow: () => invoke<void>("sync_now"),
  getActivity: (limit: number) => invoke<ActivityEvent[]>("get_activity", { limit }),
  getOpenAtLogin: () => invoke<boolean>("get_open_at_login"),
  setOpenAtLogin: (enabled: boolean) => invoke<void>("set_open_at_login", { enabled }),
  listDir: (root: RootKind, dir: string) => invoke<Entry[]>("list_dir", { root, dir }),
  createFolder: (root: RootKind, dir: string, name: string) =>
    invoke<string>("create_folder", { root, dir, name }),
  renameEntry: (root: RootKind, path: string, newName: string) =>
    invoke<string>("rename_entry", { root, path, newName }),
  moveEntries: (fromRoot: RootKind, paths: string[], toRoot: RootKind, toDir: string) =>
    invoke<void>("move_entries", { fromRoot, paths, toRoot, toDir }),
  trashEntries: (root: RootKind, paths: string[]) => invoke<void>("trash_entries", { root, paths }),
  openEntry: (root: RootKind, path: string) => invoke<void>("open_entry", { root, path }),
  importPaths: (sources: string[], root: RootKind, dir: string) =>
    invoke<number>("import_paths", { sources, root, dir }),
};
