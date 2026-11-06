# One-way, exact mirroring with guards

The Synced Root is the only source of truth. Each Mirror is an exact one-way copy of it: new and changed files are copied, and files deleted, moved or renamed locally are removed from every Mirror. Anything that appears only in a Mirror is also removed. The purpose of the app is redundancy, and two-way sync across three Providers would need conflict detection and merging and would risk changes looping between them, a large cost for a backup tool.

## Considered Options

- **Never delete from Mirrors**: rejected because old paths would pile up after every move or rename.
- **Archive removals inside each Mirror**: rejected for v1 because each Provider's own trash already covers about 30 days.

## Consequences

Exact mirroring means a local mistake spreads to every Provider, so two guards are required, not optional:
- the **Root Guard** pauses all mirroring when the Synced Root is missing, or is empty while a Mirror still has files;
- the **Deletion Guard** pauses a Provider when one Sync Pass would remove more than 50 files, or at least 10 files that are also more than 20% of its Mirror. The 10-file floor stops small Mirrors from tripping it on everyday deletes.

Enabling a Provider whose Mirror already has files is a **Takeover**, and the user must confirm it. Confirming approves removing exactly the files the Mirror held when the user was shown it; anything added to the Mirror after that still goes through the Deletion Guard.

Two deliberate exceptions to "anything only in a Mirror is removed":
- **Ignored Files** in a Mirror (for example a `.DS_Store` Finder left there) are left alone. Removing them would only produce noise, and the Provider's client or Finder would recreate them.
- **Leftover Files** are removed quietly, not reported as removals, and don't count toward the Deletion Guard.

Modified times are compared, and preserved, at whole-second precision, because some Providers drop sub-second times. Without that, every file would look changed on every pass.
