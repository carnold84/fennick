//! The sync engine: mirrors a Synced Root, one way, into a Provider's Mirror.

mod guard;
mod ignore;
mod plan;
mod providers;
mod status;
mod tree;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use plan::{plan, Plan};
use tree::{scan, Entry, FileMeta};

pub use ignore::is_ignored;
pub use providers::{detect_providers, provider_folder, DetectedProvider, ProviderId};
pub use status::{folder_status, CopyStatus};

/// The name of the Mirror folder inside every Provider Folder.
pub const MIRROR_FOLDER_NAME: &str = "Document Manager";

/// Prefix of the temporary file a copy is written to before being renamed
/// into place, so a Provider never uploads a half-written file.
pub const TEMP_PREFIX: &str = ".dm-tmp-";

/// A path relative to the Synced Root (or Mirror), always `/`-separated.
pub type RelPath = String;

/// Removals the user has explicitly confirmed past the Deletion Guard.
/// It only covers the files it lists, so a pass that would remove anything
/// else is still checked by the guard.
#[derive(Debug, Default, Clone)]
pub struct Approval {
    removals: BTreeSet<RelPath>,
    /// The user chose to mirror an emptied Synced Root, removing everything.
    empty_root: bool,
}

impl Approval {
    pub fn none() -> Self {
        Approval::default()
    }

    pub fn removals(removals: impl IntoIterator<Item = RelPath>) -> Self {
        Approval { removals: removals.into_iter().collect(), empty_root: false }
    }

    /// Get past the Root Guard for an emptied (not missing) Synced Root, and
    /// approve every removal that follows from it.
    /// Approve removing exactly the files a Mirror held when the user
    /// confirmed its Takeover; anything added since still needs approval.
    pub fn takeover(contents: &MirrorContents) -> Self {
        Approval::removals(contents.paths.iter().cloned())
    }

    pub fn empty_root() -> Self {
        Approval { removals: BTreeSet::new(), empty_root: true }
    }

    fn covers(&self, removals: &[RelPath]) -> bool {
        self.empty_root || removals.iter().all(|r| self.removals.contains(r))
    }
}

#[derive(Debug, Default)]
pub struct PassReport {
    pub copied: Vec<RelPath>,
    /// Files removed from the Mirror (folders are removed silently).
    pub removed: Vec<RelPath>,
    /// Synced Root entries that are never mirrored, each worth a warning.
    pub skipped: Vec<Skipped>,
    /// Files that could not be copied or removed. The rest of the pass went ahead.
    pub failures: Vec<Failure>,
}

impl PassReport {
    fn record(&mut self, path: &str, result: std::io::Result<()>) {
        if let Err(e) = result {
            self.failures.push(Failure::new(path, &e));
        }
    }
}

/// A Synced Root entry the engine never mirrors.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Skipped {
    pub path: RelPath,
    pub reason: SkipReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkipReason {
    /// Symlinks are never followed or copied.
    Symlink,
    /// The name starts with [`TEMP_PREFIX`], which the engine reserves for its
    /// own temporary files.
    ReservedName,
}

impl SkipReason {
    pub fn explain(self) -> &'static str {
        match self {
            SkipReason::Symlink => "symlinks are never mirrored",
            SkipReason::ReservedName => "names starting with .dm-tmp- are reserved",
        }
    }
}

/// One file the pass could not copy or remove.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Failure {
    pub path: RelPath,
    pub message: String,
    /// Temporary failures (a locked file, a busy disk) are worth retrying;
    /// lasting ones (permission denied, disk full) need the user.
    pub transient: bool,
}

impl Failure {
    fn new(path: &str, e: &std::io::Error) -> Self {
        use std::io::ErrorKind::*;
        let lasting = matches!(e.kind(), PermissionDenied | StorageFull | ReadOnlyFilesystem | QuotaExceeded);
        Failure { path: path.to_string(), message: e.to_string(), transient: !lasting }
    }
}

/// Why a Sync Pass did not run. Nothing in the Mirror was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassError {
    /// Root Guard: the Synced Root doesn't exist.
    RootMissing,
    /// Root Guard: the Synced Root has no files, but the Mirror still does.
    RootEmptied { mirror_files: usize },
    /// The Provider Folder is gone (its client was quit, signed out or uninstalled).
    ProviderFolderMissing,
    /// Deletion Guard: the pass would remove too many files from the Mirror.
    /// Re-run with an [`Approval`] listing `removals` to go ahead.
    DeletionGuard { removals: Vec<RelPath>, mirror_files: usize },
    /// Scanning failed before any change was made.
    Io(String),
}

pub fn run_pass(
    synced_root: &Path,
    provider_folder: &Path,
    approval: &Approval,
) -> Result<PassReport, PassError> {
    if !synced_root.is_dir() {
        return Err(PassError::RootMissing);
    }
    if !provider_folder.is_dir() {
        return Err(PassError::ProviderFolderMissing);
    }
    let mirror = provider_folder.join(MIRROR_FOLDER_NAME);
    let root_tree = scan(synced_root).map_err(io_err)?;
    let mirror_tree = if mirror.exists() { scan(&mirror).map_err(io_err)? } else { Default::default() };
    let mirror_files = count_files(&mirror_tree);
    if count_files(&root_tree) == 0 && mirror_files > 0 && !approval.empty_root {
        return Err(PassError::RootEmptied { mirror_files });
    }
    let plan = plan(&root_tree, &mirror_tree);
    let removals = plan.removed_files();
    if guard::needs_approval(removals.len(), mirror_files) && !approval.covers(&removals) {
        return Err(PassError::DeletionGuard { removals, mirror_files });
    }
    Ok(execute(&plan, synced_root, &mirror))
}

/// What a Mirror already holds, for deciding whether enabling its Provider
/// is a Takeover.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MirrorContents {
    pub files: usize,
    /// Up to [`MirrorContents::SAMPLE_SIZE`] paths, in order, to show the user.
    pub sample: Vec<RelPath>,
    /// Every file, for [`Approval::takeover`].
    #[serde(skip)]
    pub paths: Vec<RelPath>,
}

impl MirrorContents {
    pub const SAMPLE_SIZE: usize = 20;

    /// Enabling the Provider would replace existing files, so the user must confirm.
    pub fn needs_takeover(&self) -> bool {
        self.files > 0
    }
}

/// Look at what a Provider's Mirror holds, without changing anything.
pub fn inspect_mirror(provider_folder: &Path) -> Result<MirrorContents, PassError> {
    let mirror = provider_folder.join(MIRROR_FOLDER_NAME);
    let tree = if mirror.is_dir() { scan(&mirror).map_err(io_err)? } else { Default::default() };
    let paths: Vec<RelPath> =
        tree.into_iter().filter(|(_, e)| matches!(e, Entry::File(_))).map(|(r, _)| r).collect();
    Ok(MirrorContents {
        files: paths.len(),
        sample: paths.iter().take(MirrorContents::SAMPLE_SIZE).cloned().collect(),
        paths,
    })
}

fn execute(plan: &Plan, synced_root: &Path, mirror: &Path) -> PassReport {
    let mut report = PassReport { skipped: plan.skipped.clone(), ..Default::default() };
    for rel in &plan.leftovers {
        let _ = fs::remove_file(mirror.join(rel));
    }
    for (rel, entry) in &plan.removals {
        let path = mirror.join(rel);
        let result = match entry {
            // Anything left inside is an Ignored File; everything else was
            // already removed, since children come before their parent.
            Entry::Dir => fs::remove_dir_all(&path),
            _ => fs::remove_file(&path).map(|_| report.removed.push(rel.clone())),
        };
        report.record(rel, result);
    }
    for rel in &plan.dirs {
        report.record(rel, fs::create_dir_all(mirror.join(rel)));
    }
    for (rel, meta) in &plan.copies {
        let result = copy_file(&synced_root.join(rel), &mirror.join(rel), meta);
        if result.is_ok() {
            report.copied.push(rel.clone());
        }
        report.record(rel, result);
    }
    report
}

/// Copy through a temporary file in the same folder, then rename into place.
fn copy_file(from: &Path, to: &Path, meta: &FileMeta) -> std::io::Result<()> {
    let dir = to.parent().expect("a Mirror path always has a parent");
    fs::create_dir_all(dir)?;
    let name = to.file_name().expect("a Mirror path always has a file name");
    let temp = dir.join(format!("{TEMP_PREFIX}{}", name.to_string_lossy()));
    let result = fs::copy(from, &temp)
        .and_then(|_| filetime::set_file_mtime(&temp, meta.mtime()))
        .and_then(|_| fs::rename(&temp, to));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn count_files(tree: &tree::Tree) -> usize {
    tree.values().filter(|e| matches!(e, Entry::File(_))).count()
}

fn io_err(e: std::io::Error) -> PassError {
    PassError::Io(e.to_string())
}
