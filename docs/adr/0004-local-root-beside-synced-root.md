# The Local Root sits beside the Synced Root, not inside it

The Workspace contains two sibling folders: the Synced Root, which is mirrored, and the Local Root, which never is. We rejected a reserved "local only" subfolder inside the Synced Root. That would put a special case into the sync engine, and renaming the subfolder in Finder would silently upload everything in it. With sibling folders, the Synced Root has no exceptions, the Root Guard only ever looks at the Synced Root, and nothing can leak to a Provider through a rename.

## Consequences

- Moving a file from the Synced Root to the Local Root removes it from every Mirror (it goes to each Provider's trash). The UI labels that move clearly, and it counts toward the Deletion Guard.
- The Local Root is the default destination for Imports, so a file is only mirrored once the user deliberately moves it into the Synced Root.
