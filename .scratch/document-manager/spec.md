# Wedgetail v1 (formerly Document Manager)

Status: ready-for-agent

## Problem Statement

I keep important files on my Mac and want them backed up to more than one cloud Provider, so that losing a single Provider (an outage, a locked account, accidental data loss) doesn't lose my files. Today that means copying files into the Dropbox, Google Drive and iCloud Drive folders by hand and keeping them consistent. I also want somewhere to keep files I manage but don't want in the cloud. No existing tool gives me one local folder as the source of truth with an automatic exact copy in several Providers.

## Solution

A personal macOS desktop app (Tauri v2, with a React UI) that manages a single **Workspace** made of two folders:

- the **Synced Root**: everything in it is mirrored, one way, to every **Enabled Provider**;
- the **Local Root**: never mirrored, and the default destination for **Imports**.

The app copies files into each Provider's own **Provider Folder**, in a `Wedgetail` **Mirror** folder, and lets the Provider's desktop client upload them. It watches the Workspace and runs a **Sync Pass** a few seconds after changes. It includes a file manager UI for browsing and organizing the Workspace, shows each file's status per Provider, and protects against mass deletion with the **Root Guard** and the **Deletion Guard**.

## User Stories

### Setup

1. As the user, I want to pick a parent location on first launch and have the app create the Workspace with its Synced Root and Local Root, so that I don't have to set up folders by hand.
2. As the user, I want the app to remember my Workspace between launches, so that I only set it up once.
3. As the user, I want to see which Providers are installed on this Mac, so that I know which ones I can enable.
4. As the user, I want Providers that aren't installed to show as unavailable, with a short note on how to install them, so that I know how to add them later.
5. As the user, I want no Provider enabled automatically, even if it's installed, so that nothing is uploaded without my say-so.
6. As the user, I want to enable a Provider with a toggle, so that its Mirror starts filling with a full first copy.
7. As the user, I want to be warned and shown the existing contents when a Provider's Mirror already has files, so that a Takeover never silently removes them.
8. As the user, I want to cancel a Takeover, so that I can deal with the existing files myself first.
9. As the user, I want to disable a Provider and have its Mirror left exactly as it is, so that turning one off never deletes my cloud copy.
10. As the user, I want "Open at login" to be on by default and to start the app with no window, so that mirroring runs whenever my Mac is on. (Only release builds switch it on automatically, so a dev build never registers a throwaway login item.)
11. As the user, I want to turn "Open at login" off, so that I control what starts with my Mac.

### Mirroring

12. As the user, I want new files in the Synced Root copied to every Enabled Provider within a few seconds, so that my backups stay current without any action from me.
13. As the user, I want changed files copied again when their size or modified time changes, so that Mirrors always hold the latest version.
14. As the user, I want files I delete from the Synced Root removed from every Mirror, so that each Mirror stays an exact copy.
15. As the user, I want moves and renames in the Synced Root reflected in every Mirror, so that the folder structure matches everywhere.
16. As the user, I want files that appear only in a Mirror (for example, added through the Dropbox website) removed on the next Sync Pass, so that the Synced Root is always the only truth.
17. As the user, I want a burst of changes (such as saving many files) grouped into one Sync Pass, so that the app doesn't thrash.
18. As the user, I want a "Sync now" button, so that I can force a Sync Pass right away.
19. As the user, I want a full scan when the app launches, so that changes made while it was closed are picked up.
20. As the user, I want edits made in Finder or other apps to be mirrored just like edits made in the app, so that I can work however I like.
21. As the user, I want `.DS_Store`, `._*`, `~$*`, `*.tmp`, `*.crdownload` and `*.part` files never mirrored, so that Mirrors hold only real documents.
22. As the user, I want symlinks skipped with a visible warning, so that I know they weren't mirrored.
23. As the user, I want bundles such as `.app` and `.photoslibrary` mirrored as ordinary folders, so that they're backed up too.
24. As the user, I want each file written to a Mirror under a temporary name and then renamed into place, so that a Provider never uploads a half-written file.
25. As the user, I want copied files to keep their original modified time, so that change detection stays accurate.
26. As the user, I want nothing in the Local Root ever mirrored, so that private or bulky files stay on this Mac.
27. As the user, I want mirroring to keep running while the window is closed, until I quit the app, so that closing the window doesn't stop backups.

### Guards and errors

28. As the user, I want all mirroring to pause if the Synced Root goes missing, so that a moved or unmounted folder doesn't wipe my Mirrors.
29. As the user, I want all mirroring to pause if the Synced Root is suddenly empty while a Mirror still has files, so that an accidental wipe doesn't spread to every Provider.
30. As the user, I want to be told why mirroring paused and what I can do, so that I can recover deliberately.
30a. As the user, if I emptied the Synced Root on purpose, I want to explicitly approve mirroring the empty folder, so that I'm not stuck with the Root Guard forever.
31. As the user, I want a Provider paused when one Sync Pass would remove more than 50 files, or at least 10 files that are also more than 20% of its Mirror, so that big deletions need my confirmation without small everyday deletes tripping it.
32. As the user, I want to see the list of files that a paused Sync Pass would remove, and confirm or cancel, so that I decide with full information.
33. As the user, I want a Provider whose Provider Folder has disappeared (because its client was quit, signed out or uninstalled) to go into an error state while other Providers carry on, so that one failure doesn't stop all my backups.
34. As the user, I want temporary failures (a locked file, a busy disk) retried automatically with an increasing delay, so that I don't have to step in for brief problems.
35. As the user, I want lasting failures (disk full, permission denied) shown clearly in the UI, so that I can fix them.
36. As the user, I want an activity log of recent events (copies, removals, pauses, errors), so that I can see what the app has done.

### File manager

37. As the user, I want to browse the Synced Root and Local Root as two top-level sections, so that it's always clear what is mirrored.
38. As the user, I want to see folders and files in a list or tree that stays fast with thousands of files, so that big folders are usable.
39. As the user, I want to drag files from Finder onto the app window and have them land in the Local Root, so that importing never uploads anything by accident.
40. As the user, I want to drop files onto a specific folder (or use "Import here…" in the current folder), so that I can Import directly to where they belong.
41. As the user, I want to create folders, so that I can organize the Workspace.
42. As the user, I want to rename files and folders, so that I can keep names tidy.
43. As the user, I want to move files and folders by drag and drop, including between the Local Root and the Synced Root, so that choosing to back something up is a single move.
44. As the user, I want a clear warning when I move files out of the Synced Root, so that I know they'll be removed from every Mirror.
45. As the user, I want deleting to send items to the macOS Trash, so that a deletion in the app can be undone.
46. As the user, I want to open a file in its default app, so that the file manager is a natural starting point.
47. As the user, I want status badges for each file and Provider (pending, Copied, error), so that I can see at a glance what's backed up where.
48. As the user, I want the file manager to update live when files change on disk, so that it always matches Finder.
49. As the user, I want to see each Enabled Provider's state (active, paused, error), so that I know whether backups are healthy.

## Implementation Decisions

- **Architecture** (ADR-0003): Tauri v2. Rust owns all file-system work. React + TypeScript is only the UI, and talks to Rust through Tauri commands (requests) and events (pushed updates).
- **Mirroring mechanism** (ADR-0001): copy into each Provider's Provider Folder, in a `Wedgetail` Mirror folder at its top level. Providers are found by looking for their folders under `~/Library/CloudStorage` (Dropbox, Google Drive) and for the iCloud Drive folder. No provider APIs and no OAuth.
- **Sync semantics** (ADR-0002): one-way, exact mirroring. Change detection compares size and modified time (to the whole second, since some Providers drop sub-second times), with no content hashing. Writes go to a temporary file in the Mirror first, then get renamed into place, keeping the modified time to the second. Synced Root files whose names start with the reserved temporary prefix (`.dm-tmp-`) are skipped with a warning.
- **Workspace layout** (ADR-0004): a Workspace parent folder containing a Synced Root and a Local Root as siblings. The Local Root isn't known to the sync engine at all.
- **Source of truth** (ADR-0005): the file system. The app has no document catalog.

### Modules

- **Sync engine** (a deep Rust module with no Tauri code). It takes the Synced Root, the set of Mirrors and the sync records. It plans and runs Sync Passes for each Mirror, applies the Ignored File rules, and enforces the Root Guard and Deletion Guard. It reports outcomes as structured events. Its interface should be small: roughly "run a Sync Pass for this Mirror" and "a change happened at these paths," with planning (working out what to copy and remove) kept separate from execution so the guards can check a plan before anything runs.
- **Watcher**: watches both roots recursively. UI refreshes follow changes after about 300 ms. Sync Passes wait until the Synced Root has been quiet for 5 seconds, but never more than 30 seconds after the first change, so a steady stream of changes can't hold them off.
- **Provider detection**: finds which Providers are installed and where their Provider Folders are, and notices when a Provider Folder disappears.
- **State store**: SQLite in the app's Application Support folder (bundle id `com.chris.wedgetail`). It holds settings (Workspace location, which Providers are enabled) and the activity log. Open at login is held by macOS itself (a login item), not the store. No Takeover flag is stored: enabling a Provider always inspects its Mirror first. There are no per-file sync records: Sync Passes and status badges compare the Synced Root with each Mirror directly (size and modified time), so the Mirror on disk is its own record.
- **Activity log**: the last 1,000 events, stored in the state store.
- **Tauri shell**: a normal Dock app. Closing the window keeps it running and quitting stops mirroring. It has the Open at login setting and exposes commands and events to the UI.
- **File operations**: create folder, rename, move, delete to the macOS Trash, open with the default app, and Import, all through Rust.
- **UI**: Vite, React, TypeScript, pnpm, Tailwind with shadcn/ui, virtualized lists, and TanStack Query for data from Rust, invalidated by watcher events.

### Provider States

- _active_: Sync Passes run normally.
- _paused_: held by the Deletion Guard (waiting for confirmation) or by the Root Guard (all Providers). A Provider waiting for Takeover confirmation simply isn't enabled yet. The first pass after a confirmed Takeover may remove exactly the files the Mirror held when the user was shown it.
- _error_: the Provider Folder is unavailable, or a lasting write failure happened. Temporary failures are retried with an increasing delay before a Provider moves into this state.

### Guard thresholds (fixed in code for v1)

- Root Guard: the Synced Root is missing, or it has no files while a Mirror still has files.
- Deletion Guard: a planned Sync Pass would remove more than 50 files, or at least 10 files that are also more than 20% of the Mirror's files.

## Testing Decisions

- A good test drives the sync engine through its public interface and checks the resulting file system and reported outcomes, never its internal data structures.
- **Primary seam: the sync engine.** Tests create temporary folders: one as the Synced Root and one or more as fake Provider Folders. They change files, run Sync Passes and check the Mirrors. Since a Provider is just a folder to the engine, no real Provider is involved.
- The work is done test-first (red-green-refactor) on the engine.
- Cases to cover: first full copy; changed file copied again; delete, move and rename carried over; files only in a Mirror removed; Ignored Files never copied; symlinks skipped with a warning; preserved modified time; partial-write safety; Root Guard (missing root, emptied root); Deletion Guard (count threshold, percentage threshold, confirm and cancel); Takeover detection; one Provider failing while another carries on; per-file status compared between the Synced Root and a Mirror.
- Frontend: Vitest for logic only (for example, deriving status badges and how the two roots are presented). No end-to-end UI tests in v1.
- Prior art: none, since this is a new repo.

## Out of Scope

- Two-way sync, or pulling down edits made in the cloud.
- Provider web APIs, OAuth or rclone (the upgrade path is recorded in ADR-0001).
- **Uploaded** status (confirming that a Provider has actually sent a file to the cloud).
- Sending different subfolders to different Providers. Every Enabled Provider gets the whole Synced Root.
- Search, tags, Quick Look previews and editing inside the app.
- A user-editable ignore list, and configurable guard thresholds.
- Archiving removed files inside Mirrors beyond each Provider's own trash.
- Notarization, Mac App Store distribution and the app sandbox.
- Any platform other than macOS.

## Further Notes

- **Build order (vertical slices):**
  1. The sync engine with a single Provider (Dropbox, which is installed), including the Root Guard, driven by tests and a dev command.
  2. The Tauri app with Workspace setup, Provider toggles and the activity log.
  3. The file manager UI: browsing both roots, Import, create/rename/move/delete and status badges.
  4. Multiple Providers (iCloud Drive, and Google Drive once installed), Takeover, and the Deletion Guard.
- **Things the user does outside the code:** install Google Drive for Desktop before slice 4, consider setting each Provider to keep files online-only to save disk space, and create a self-signed code-signing certificate in Keychain.
- **Environment when this was written (2026-11-06):** macOS 27.0, Dropbox installed, iCloud Drive on, Google Drive not installed, Node 24 with pnpm, Rust (cargo 1.98), no full Xcode.
