import type { RootKind } from "./api";

export const rootLabel = (root: RootKind) => (root === "synced" ? "Synced" : "Local");

export const joinPath = (dir: string, name: string) => (dir ? `${dir}/${name}` : name);

export function parentPath(path: string): string {
  const i = path.lastIndexOf("/");
  return i < 0 ? "" : path.slice(0, i);
}

export function breadcrumbs(root: RootKind, dir: string): { label: string; dir: string }[] {
  const crumbs = [{ label: rootLabel(root), dir: "" }];
  let acc = "";
  for (const part of dir.split("/").filter(Boolean)) {
    acc = joinPath(acc, part);
    crumbs.push({ label: part, dir: acc });
  }
  return crumbs;
}

/** Moving from the Synced Root to the Local Root removes files from every Mirror. */
export const movesOutOfSyncedRoot = (from: RootKind, to: RootKind) => from === "synced" && to === "local";

/** False for a move that does nothing or would put a folder inside itself. */
export function canMoveInto(fromRoot: RootKind, paths: string[], toRoot: RootKind, toDir: string): boolean {
  if (fromRoot !== toRoot) return true;
  return paths.every((p) => toDir !== p && !toDir.startsWith(`${p}/`) && parentPath(p) !== toDir);
}
