import { describe, expect, it } from "vitest";
import { breadcrumbs, canMoveInto, joinPath, movesOutOfSyncedRoot, parentPath } from "./paths";

describe("paths", () => {
  it("joins and splits relative paths", () => {
    expect(joinPath("", "a")).toBe("a");
    expect(joinPath("a/b", "c")).toBe("a/b/c");
    expect(parentPath("a/b/c")).toBe("a/b");
    expect(parentPath("a")).toBe("");
  });

  it("builds breadcrumbs starting at the root", () => {
    expect(breadcrumbs("synced", "taxes/2025")).toEqual([
      { label: "Synced", dir: "" },
      { label: "taxes", dir: "taxes" },
      { label: "2025", dir: "taxes/2025" },
    ]);
    expect(breadcrumbs("local", "")).toEqual([{ label: "Local", dir: "" }]);
  });

  it("flags moves that take files out of the Synced Root", () => {
    expect(movesOutOfSyncedRoot("synced", "local")).toBe(true);
    expect(movesOutOfSyncedRoot("local", "synced")).toBe(false);
    expect(movesOutOfSyncedRoot("synced", "synced")).toBe(false);
  });

  it("refuses to move a folder into itself or where it already is", () => {
    expect(canMoveInto("synced", ["a"], "synced", "a/b")).toBe(false);
    expect(canMoveInto("synced", ["a"], "synced", "a")).toBe(false);
    expect(canMoveInto("synced", ["a/x.txt"], "synced", "a")).toBe(false);
    expect(canMoveInto("synced", ["ab"], "synced", "a")).toBe(true);
    expect(canMoveInto("synced", ["a"], "local", "a")).toBe(true);
  });
});
