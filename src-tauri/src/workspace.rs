//! The Workspace: a Synced Root and a Local Root side by side (ADR-0004).

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const WORKSPACE_FOLDER_NAME: &str = "Document Manager";
const SYNCED: &str = "Synced";
const LOCAL: &str = "Local";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RootKind {
    Synced,
    Local,
}

#[derive(Debug, Clone)]
pub struct Workspace {
    pub path: PathBuf,
}

impl Workspace {
    /// Create (or reuse) the Workspace folder inside `parent`.
    pub fn create_in(parent: &Path) -> std::io::Result<Workspace> {
        let ws = Workspace { path: parent.join(WORKSPACE_FOLDER_NAME) };
        std::fs::create_dir_all(ws.synced_root())?;
        std::fs::create_dir_all(ws.local_root())?;
        Ok(ws)
    }

    pub fn synced_root(&self) -> PathBuf {
        self.path.join(SYNCED)
    }

    pub fn local_root(&self) -> PathBuf {
        self.path.join(LOCAL)
    }

    pub fn root(&self, kind: RootKind) -> PathBuf {
        match kind {
            RootKind::Synced => self.synced_root(),
            RootKind::Local => self.local_root(),
        }
    }

    /// The absolute path of `rel` inside a root, refusing anything that could
    /// escape it.
    pub fn resolve(&self, kind: RootKind, rel: &str) -> Result<PathBuf, String> {
        let rel_path = Path::new(rel);
        if rel_path.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err(format!("Invalid path: {rel}"));
        }
        Ok(self.root(kind).join(rel_path))
    }

    /// Which root `path` is in, and its relative path there.
    pub fn locate(&self, path: &Path) -> Option<(RootKind, String)> {
        [RootKind::Synced, RootKind::Local].into_iter().find_map(|kind| {
            path.strip_prefix(self.root(kind)).ok().map(|rel| (kind, rel.to_string_lossy().into_owned()))
        })
    }
}
