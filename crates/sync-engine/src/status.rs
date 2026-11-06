//! Per-entry status for the file manager's badges.

use std::collections::BTreeMap;
use std::path::Path;

use crate::tree::{scan, Entry, Tree};
use crate::{io_err, PassError, MIRROR_FOLDER_NAME};

/// Whether an entry's current version is in a Mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CopyStatus {
    /// The current version (same size and modified time) is in the Mirror.
    /// For a folder: it and every file beneath it are.
    Copied,
    /// Not in the Mirror yet, or the Mirror holds an older version.
    Pending,
}

/// The status of each direct child of `rel_dir` in the Synced Root, compared
/// with the Mirror in `provider_folder`. Ignored Files and symlinks are left out.
pub fn folder_status(
    synced_root: &Path,
    provider_folder: &Path,
    rel_dir: &str,
) -> Result<BTreeMap<String, CopyStatus>, PassError> {
    if !provider_folder.is_dir() {
        return Err(PassError::ProviderFolderMissing);
    }
    let root_tree = scan(&synced_root.join(rel_dir)).map_err(io_err)?;
    let mirror_dir = provider_folder.join(MIRROR_FOLDER_NAME).join(rel_dir);
    let mirror_tree = if mirror_dir.is_dir() { scan(&mirror_dir).map_err(io_err)? } else { Tree::new() };

    let mut out = BTreeMap::new();
    for (rel, entry) in &root_tree {
        let copied = match entry {
            Entry::File(_) | Entry::Dir => mirror_tree.get(rel) == Some(entry),
            Entry::Symlink | Entry::Leftover => continue,
        };
        let top = rel.split('/').next().unwrap_or(rel).to_string();
        let status = out.entry(top).or_insert(CopyStatus::Copied);
        if !copied {
            *status = CopyStatus::Pending;
        }
    }
    Ok(out)
}
