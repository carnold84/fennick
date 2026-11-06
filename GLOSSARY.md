# Document Manager

A personal macOS app for managing files in one local Workspace and keeping part of it mirrored to several cloud storage Providers for redundancy.

## Folders

**Workspace**:
The dedicated local folder the app manages, made up of the Synced Root and the Local Root.
_Avoid_: Vault, library, home folder

**Synced Root**:
The part of the Workspace whose contents are mirrored to every Enabled Provider. It is the single source of truth for every Mirror.
_Avoid_: Sync folder, source folder, upload folder

**Local Root**:
The part of the Workspace that is never mirrored anywhere. It is the default destination for Imports.
_Avoid_: Inbox, scratch, local-only folder

**Import**:
Bringing files from outside the Workspace into it.
_Avoid_: Upload, add

## Providers

**Provider**:
A cloud storage service (Dropbox, Google Drive, iCloud Drive) whose own desktop client syncs a folder on this Mac to the cloud.
_Avoid_: Service, cloud, backend, remote

**Provider Folder**:
The local folder that a Provider's desktop client keeps in sync with the cloud.
_Avoid_: Cloud folder, sync folder

**Enabled Provider**:
A Provider the user has switched on. Being installed does not make a Provider enabled.
_Avoid_: Connected provider, active provider

**Provider State**:
The condition of an Enabled Provider: _active_ (mirroring normally), _paused_ (held by a guard or by the user), or _error_ (its Provider Folder is unavailable or writes keep failing).

## Mirroring

**Mirror**:
The `Document Manager` folder inside a Provider Folder, kept as an exact copy of the Synced Root.
_Avoid_: Backup, replica, remote copy, target

**Sync Pass**:
One reconciliation of the Synced Root against a single Mirror, which copies new or changed files and removes files that no longer exist in the Synced Root.
_Avoid_: Sync run, job, backup

**Copied**:
A file whose current version (same size and modified time) is in a Mirror. This is the strongest sync status the app tracks.
_Avoid_: Synced, backed up

**Pending**:
A file whose current version is not in a Mirror yet, either because it's new or because the Mirror holds an older version.
_Avoid_: Unsynced, queued

**Uploaded**:
A Copied file that the Provider's client has also sent to the cloud. The app does not track this yet.

**Takeover**:
Enabling a Provider whose Mirror already contains files. The user must confirm it, because the first Sync Pass will remove anything not in the Synced Root.
_Avoid_: Adoption, merge

**Leftover File**:
A temporary file left in a Mirror by an interrupted copy. The next Sync Pass removes it without reporting a removal.

**Ignored File**:
A file that is never mirrored, such as `.DS_Store` or an Office lock file. Ignored Files are never copied to a Mirror, and one already in a Mirror is left alone.

## Guards

**Root Guard**:
Pauses all mirroring when the Synced Root is missing, or is empty while a Mirror still has files.

**Deletion Guard**:
Pauses one Provider when a single Sync Pass would remove more than a set threshold of files from its Mirror, until the user confirms.
