import { describe, expect, it } from "vitest";
import type { Entry, ProviderRuntime, ProviderView } from "./api";
import { entryBadges, providerSummary } from "./status";

const runtime = (over: Partial<ProviderRuntime> = {}): ProviderRuntime => ({
  state: { kind: "active" },
  syncing: false,
  failures: [],
  lastCopiedAt: 1,
  retrying: false,
  ...over,
});

const provider = (over: Partial<ProviderView> = {}): ProviderView => ({
  id: "dropbox",
  name: "Dropbox",
  folder: "/Users/me/Library/CloudStorage/Dropbox",
  enabled: true,
  runtime: runtime(),
  ...over,
});

describe("providerSummary", () => {
  it("says a Provider that isn't installed is unavailable", () => {
    expect(providerSummary(provider({ folder: null, enabled: false, runtime: null }))).toMatchObject({
      tone: "unavailable",
      label: "Not installed",
    });
  });

  it("says an installed Provider that isn't enabled is off", () => {
    expect(providerSummary(provider({ enabled: false, runtime: null }))).toMatchObject({ tone: "off", label: "Off" });
  });

  it("shows an error, not 'Not installed', when an Enabled Provider's folder disappears", () => {
    expect(providerSummary(provider({ folder: null }))).toMatchObject({
      tone: "error",
      label: "Error",
      detail: "Dropbox folder not found",
    });
  });

  it("prefers the sync worker's own error message when there is one", () => {
    const summary = providerSummary(
      provider({ folder: null, runtime: runtime({ state: { kind: "error", message: "Is Dropbox signed in?" } }) }),
    );
    expect(summary).toMatchObject({ tone: "error", detail: "Is Dropbox signed in?" });
  });

  it("says a healthy Enabled Provider is up to date", () => {
    expect(providerSummary(provider())).toMatchObject({ tone: "ok", label: "Up to date" });
  });

  it("shows a pass in progress", () => {
    expect(providerSummary(provider({ runtime: runtime({ syncing: true }) }))).toMatchObject({
      tone: "busy",
      label: "Syncing…",
    });
  });

  it("explains a Deletion Guard pause", () => {
    const summary = providerSummary(
      provider({
        runtime: runtime({
          state: { kind: "paused", reason: { kind: "deletionGuard", removals: ["a", "b"], mirrorFiles: 9 } },
        }),
      }),
    );
    expect(summary).toMatchObject({ tone: "warn", label: "Needs approval" });
    expect(summary.detail).toBe("Would remove 2 of 9 files");
  });

  it("shows an error with its message", () => {
    const summary = providerSummary(provider({ runtime: runtime({ state: { kind: "error", message: "Disk full" } }) }));
    expect(summary).toMatchObject({ tone: "error", label: "Error", detail: "Disk full" });
  });

  it("shows temporary failures being retried", () => {
    const failures = [{ path: "a.txt", message: "busy", transient: true }];
    expect(providerSummary(provider({ runtime: runtime({ retrying: true, failures }) }))).toMatchObject({
      tone: "warn",
      label: "Retrying",
      detail: "1 file failed, retrying",
    });
  });
});

describe("entryBadges", () => {
  const entry = (status: Entry["status"]): Entry => ({
    name: "a.txt",
    path: "a.txt",
    isDir: false,
    size: 1,
    modifiedMs: 0,
    status,
  });

  it("lists one badge per Enabled Provider, in Provider order", () => {
    const providers = [
      provider({ id: "dropbox", name: "Dropbox" }),
      provider({ id: "google-drive", name: "Google Drive", enabled: false }),
      provider({ id: "icloud-drive", name: "iCloud Drive" }),
    ];
    const badges = entryBadges(entry({ "icloud-drive": "pending", dropbox: "copied" }), providers);
    expect(badges).toEqual([
      { id: "dropbox", name: "Dropbox", status: "copied" },
      { id: "icloud-drive", name: "iCloud Drive", status: "pending" },
    ]);
  });

  it("leaves out Providers with no status for the entry", () => {
    expect(entryBadges(entry({}), [provider()])).toEqual([]);
  });
});
