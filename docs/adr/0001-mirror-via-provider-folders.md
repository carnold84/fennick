# Mirror through Provider Folders, not provider APIs

We get files to Dropbox, Google Drive and iCloud Drive by copying them into each Provider's local Provider Folder and letting the Provider's own desktop client upload them. We don't call any provider web APIs. iCloud Drive has no public API for general third-party access. rclone's iCloud backend is experimental and needs Apple ID 2FA re-authentication every 30 days. So iCloud has to work through its folder regardless, and using one mechanism for all three Providers keeps the app free of OAuth and token handling.

## Considered Options

- **rclone for all three Providers**: rejected because the iCloud backend is experimental and its 30-day re-authentication doesn't suit unattended backup.
- **Hybrid: provider APIs for Dropbox and Drive, folder copy for iCloud**: deferred. It's the upgrade path if confirmed uploads or lower disk use become necessary.

## Consequences

- The strongest status the app can report is **Copied**, not **Uploaded**. Upload confirmation would need per-file upload status from macOS, which is deferred.
- Each Provider's desktop client must be installed, and each Mirror uses local disk space unless that Provider is set to keep files online-only.
- Recovering from mistakes relies on each Provider's own trash and version history (about 30 days).
