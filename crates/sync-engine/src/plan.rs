//! Working out what a Sync Pass must do, before anything touches the disk.

use crate::tree::{Entry, FileMeta, Tree};
use crate::RelPath;

#[derive(Debug, Default)]
pub struct Plan {
    /// Mirror entries to remove, ordered so children come before their parent.
    pub removals: Vec<(RelPath, Entry)>,
    /// Folders to create in the Mirror.
    pub dirs: Vec<RelPath>,
    /// Files to copy from the Synced Root into the Mirror.
    pub copies: Vec<(RelPath, FileMeta)>,
    /// Symlinks in the Synced Root, which are never mirrored.
    pub skipped_symlinks: Vec<RelPath>,
    /// Temporary files left in the Mirror by an interrupted copy.
    pub leftovers: Vec<RelPath>,
}

impl Plan {
    /// The files (not folders) this plan removes from the Mirror.
    pub fn removed_files(&self) -> Vec<RelPath> {
        self.removals
            .iter()
            .filter(|(_, e)| !matches!(e, Entry::Dir))
            .map(|(rel, _)| rel.clone())
            .collect()
    }
}

pub fn plan(local: &Tree, remote: &Tree) -> Plan {
    let mut plan = Plan::default();
    for (rel, entry) in remote.iter().rev() {
        if *entry == Entry::Leftover {
            plan.leftovers.push(rel.clone());
        } else if !same_kind(local.get(rel), entry) {
            plan.removals.push((rel.clone(), entry.clone()));
        }
    }
    for (rel, entry) in local {
        match entry {
            Entry::Dir if !matches!(remote.get(rel), Some(Entry::Dir)) => plan.dirs.push(rel.clone()),
            Entry::File(meta) if remote.get(rel) != Some(entry) => plan.copies.push((rel.clone(), *meta)),
            Entry::Symlink => plan.skipped_symlinks.push(rel.clone()),
            _ => {}
        }
    }
    plan
}

fn same_kind(local: Option<&Entry>, remote: &Entry) -> bool {
    matches!((local, remote), (Some(Entry::File(_)), Entry::File(_)) | (Some(Entry::Dir), Entry::Dir))
}
