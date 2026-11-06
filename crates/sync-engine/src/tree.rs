//! Scanning a folder tree into a flat map of relative paths.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use filetime::FileTime;

use crate::RelPath;

/// What the engine needs to know about a file to decide whether it changed.
/// Modified time is compared at whole-second precision, because some
/// Providers don't keep sub-second times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMeta {
    pub size: u64,
    pub mtime_secs: i64,
}

impl FileMeta {
    pub fn mtime(&self) -> FileTime {
        FileTime::from_unix_time(self.mtime_secs, 0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    File(FileMeta),
    Dir,
    /// Never followed or copied. In the Synced Root it is skipped with a
    /// warning; in a Mirror it is removed.
    Symlink,
    /// A Leftover File: a temporary file left in a Mirror by an interrupted copy.
    Leftover,
}

pub type Tree = BTreeMap<RelPath, Entry>;

pub fn scan(root: &Path) -> io::Result<Tree> {
    let mut out = Tree::new();
    walk(root, "", &mut out)?;
    Ok(out)
}

fn walk(root: &Path, rel: &str, out: &mut Tree) -> io::Result<()> {
    for entry in fs::read_dir(root.join(rel))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if crate::is_ignored(&name) {
            continue;
        }
        let child = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let meta = entry.metadata()?;
        if name.starts_with(crate::TEMP_PREFIX) {
            out.insert(child, Entry::Leftover);
        } else if meta.file_type().is_symlink() {
            out.insert(child, Entry::Symlink);
        } else if meta.is_dir() {
            out.insert(child.clone(), Entry::Dir);
            walk(root, &child, out)?;
        } else {
            let mtime = FileTime::from_last_modification_time(&meta);
            out.insert(child, Entry::File(FileMeta { size: meta.len(), mtime_secs: mtime.unix_seconds() }));
        }
    }
    Ok(())
}
