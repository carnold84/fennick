import type { RootKind } from "./api";

export interface DropTarget {
  root: RootKind;
  dir: string;
}

/** Attributes that mark an element as a drop target. */
export const dropAttrs = (t: DropTarget) => ({ "data-drop-root": t.root, "data-drop-dir": t.dir });

/** Read the drop-target attributes from the element under a point, if any. */
export function dropAttrsAt(x: number, y: number): { root: string; dir: string } | null {
  const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-drop-root]");
  return el ? { root: el.dataset.dropRoot ?? "", dir: el.dataset.dropDir ?? "" } : null;
}

/**
 * Where files dropped from Finder land: on a folder, into that folder;
 * anywhere else, into the top of the Local Root, so nothing is mirrored by accident.
 */
export function finderDropTarget(attrs: { root: string; dir: string } | null): DropTarget {
  if (attrs && (attrs.root === "synced" || attrs.root === "local")) return { root: attrs.root, dir: attrs.dir };
  return { root: "local", dir: "" };
}

/** Internal drag of entries between folders. */
export const ENTRY_MIME = "application/x-dm-entries";

export interface DragPayload {
  root: RootKind;
  paths: string[];
}
