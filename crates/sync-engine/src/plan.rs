//! Working out what a Sync Pass must do, before anything touches the disk.

use crate::tree::{Entry, FileMeta, Tree};
use crate::{RelPath, SkipReason, Skipped};

#[derive(Debug, Default)]
pub struct Plan {
    /// Mirror entries to remove, ordered so children come before their parent.
    pub removals: Vec<(RelPath, Entry)>,
    /// Folders to create in the Mirror.
    pub dirs: Vec<RelPath>,
    /// Files to copy from the Synced Root into the Mirror.
    pub copies: Vec<(RelPath, FileMeta)>,
    /// Synced Root entries that are never mirrored.
    pub skipped: Vec<Skipped>,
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

/// What it takes to turn `mirror_tree` into an exact copy of `root_tree`.
pub fn plan(root_tree: &Tree, mirror_tree: &Tree) -> Plan {
    let mut plan = Plan::default();
    for (rel, entry) in mirror_tree.iter().rev() {
        if *entry == Entry::Leftover {
            plan.leftovers.push(rel.clone());
        } else if !same_kind(root_tree.get(rel), entry) {
            plan.removals.push((rel.clone(), entry.clone()));
        }
    }
    for (rel, entry) in root_tree {
        match entry {
            Entry::Dir if !matches!(mirror_tree.get(rel), Some(Entry::Dir)) => plan.dirs.push(rel.clone()),
            Entry::File(meta) if mirror_tree.get(rel) != Some(entry) => plan.copies.push((rel.clone(), *meta)),
            Entry::Symlink => plan.skipped.push(Skipped { path: rel.clone(), reason: SkipReason::Symlink }),
            Entry::Leftover => plan.skipped.push(Skipped { path: rel.clone(), reason: SkipReason::ReservedName }),
            _ => {}
        }
    }
    plan
}

fn same_kind(in_root: Option<&Entry>, in_mirror: &Entry) -> bool {
    matches!((in_root, in_mirror), (Some(Entry::File(_)), Entry::File(_)) | (Some(Entry::Dir), Entry::Dir))
}
