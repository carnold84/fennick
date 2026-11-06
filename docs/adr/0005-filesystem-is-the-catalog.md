# The file system is the catalog

The app keeps no catalog of documents of its own. The files on disk in the Workspace are the truth: the file manager UI reads the file system and updates live from a folder watcher, and edits made in Finder or other apps are just as valid as edits made in the app. There are no per-file sync records either: because copies keep the original modified time, a Sync Pass and the status badges compare the Synced Root with each Mirror directly (size and modified time), so the Mirror on disk is its own record. The SQLite store holds only settings, Provider configuration and the activity log. A separate catalog could drift from the disk and would make Finder a second-class way to change files.

## Consequences

Search, tags and other metadata, all deferred, will have to be derived from the file system or stored as rebuildable indexes, never as the authoritative record.
