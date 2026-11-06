import { describe, expect, it } from "vitest";
import { finderDropTarget } from "./drop";

describe("finderDropTarget", () => {
  it("uses the folder under the pointer", () => {
    expect(finderDropTarget({ root: "synced", dir: "taxes" })).toEqual({ root: "synced", dir: "taxes" });
  });

  it("sends drops anywhere else to the top of the Local Root", () => {
    expect(finderDropTarget(null)).toEqual({ root: "local", dir: "" });
  });

  it("treats an unknown root as no target", () => {
    expect(finderDropTarget({ root: "elsewhere", dir: "x" })).toEqual({ root: "local", dir: "" });
  });
});
