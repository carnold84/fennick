//! Tauri commands: everything the UI asks the Rust side to do.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use sync_engine::{folder_status, inspect_mirror, provider_folder, CopyStatus, MirrorContents, ProviderId};
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::store::{ActivityEvent, Level};
use crate::syncer::{Command, ProviderRuntime, RootGuard};
use crate::workspace::{RootKind, Workspace};
use crate::AppState;

type CmdResult<T> = Result<T, String>;

fn to_message(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn workspace(state: &AppState) -> CmdResult<Workspace> {
    state.store.workspace().ok_or_else(|| "No Workspace set up yet".to_string())
}

// ---- Setup ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspacePaths {
    workspace: Option<String>,
    synced_root: Option<String>,
    local_root: Option<String>,
}

fn workspace_paths(ws: Option<Workspace>) -> WorkspacePaths {
    WorkspacePaths {
        workspace: ws.as_ref().map(|w| w.path.to_string_lossy().into_owned()),
        synced_root: ws.as_ref().map(|w| w.synced_root().to_string_lossy().into_owned()),
        local_root: ws.as_ref().map(|w| w.local_root().to_string_lossy().into_owned()),
    }
}

#[tauri::command]
pub fn get_setup(state: State<AppState>) -> WorkspacePaths {
    workspace_paths(state.store.workspace())
}

/// Create the Workspace (Synced Root and Local Root) inside `parent`.
#[tauri::command]
pub fn create_workspace(app: AppHandle, state: State<AppState>, parent: String) -> CmdResult<WorkspacePaths> {
    let ws = Workspace::create_in(Path::new(&parent)).map_err(to_message)?;
    state.store.set_workspace(&ws.path);
    // Open at login is on by default, but only for real builds: a dev build
    // would register a throwaway binary as a login item.
    if !cfg!(debug_assertions) {
        let _ = app.autolaunch().enable();
    }
    state.start_watcher(&app, &ws);
    state.syncer.send(Command::Reconfigure);
    state.log(Level::Info, None, &format!("Workspace set up at {}", ws.path.display()));
    Ok(workspace_paths(Some(ws)))
}

// ---- Providers and sync state ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    id: ProviderId,
    name: &'static str,
    /// The Provider Folder, or `None` if the Provider isn't installed.
    folder: Option<String>,
    enabled: bool,
    runtime: Option<ProviderRuntime>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncStateView {
    root_guard: Option<RootGuard>,
    providers: Vec<ProviderView>,
}

#[tauri::command]
pub fn get_sync_state(state: State<AppState>) -> SyncStateView {
    let snapshot = state.syncer.snapshot();
    let enabled = state.store.enabled_providers();
    let providers = ProviderId::ALL
        .into_iter()
        .map(|id| ProviderView {
            id,
            name: id.name(),
            folder: provider_folder(&state.home, id).map(|f| f.to_string_lossy().into_owned()),
            enabled: enabled.contains(&id),
            runtime: snapshot.providers.get(&id).cloned(),
        })
        .collect();
    SyncStateView { root_guard: snapshot.root_guard, providers }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EnableOutcome {
    Enabled,
    Disabled,
    /// The Mirror already has files: the user must confirm the Takeover.
    NeedsTakeover { contents: MirrorContents },
}

#[tauri::command]
pub fn set_provider_enabled(state: State<AppState>, id: ProviderId, enabled: bool) -> CmdResult<EnableOutcome> {
    if !enabled {
        state.store.set_enabled(id, false);
        state.log(Level::Info, Some(id), &format!("Disabled {}; its Mirror was left as it is", id.name()));
        state.syncer.send(Command::Reconfigure);
        return Ok(EnableOutcome::Disabled);
    }
    let folder = provider_folder(&state.home, id).ok_or_else(|| format!("{} isn't installed", id.name()))?;
    let contents = inspect_mirror(&folder).map_err(|e| format!("{e:?}"))?;
    if contents.needs_takeover() {
        state.pending_takeovers.lock().unwrap().insert(id, contents.clone());
        return Ok(EnableOutcome::NeedsTakeover { contents });
    }
    state.store.set_enabled(id, true);
    state.log(Level::Info, Some(id), &format!("Enabled {}", id.name()));
    state.syncer.send(Command::Reconfigure);
    Ok(EnableOutcome::Enabled)
}

#[tauri::command]
pub fn confirm_takeover(state: State<AppState>, id: ProviderId) -> CmdResult<()> {
    let contents = state.pending_takeovers.lock().unwrap().remove(&id).ok_or("No Takeover is waiting for confirmation")?;
    state.syncer.send(Command::ConfirmTakeover(id, contents));
    Ok(())
}

#[tauri::command]
pub fn approve_removals(state: State<AppState>, id: ProviderId) {
    state.syncer.send(Command::ApproveRemovals(id));
}

#[tauri::command]
pub fn keep_paused(state: State<AppState>, id: ProviderId) {
    state.syncer.send(Command::KeepPaused(id));
}

#[tauri::command]
pub fn resume_provider(state: State<AppState>, id: ProviderId) {
    state.syncer.send(Command::Resume(id));
}

#[tauri::command]
pub fn approve_empty_root(state: State<AppState>) {
    state.syncer.send(Command::ApproveEmptyRoot);
}

#[tauri::command]
pub fn sync_now(state: State<AppState>) {
    state.syncer.send(Command::SyncNow);
}

#[tauri::command]
pub fn get_activity(state: State<AppState>, limit: usize) -> Vec<ActivityEvent> {
    state.store.activity(limit)
}

// ---- Open at login ----

#[tauri::command]
pub fn get_open_at_login(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_open_at_login(app: AppHandle, enabled: bool) -> CmdResult<()> {
    let launcher = app.autolaunch();
    if enabled { launcher.enable() } else { launcher.disable() }.map_err(to_message)
}

// ---- File manager ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryStatus {
    Copied,
    Pending,
    Error,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryView {
    name: String,
    /// Relative to the root.
    path: String,
    is_dir: bool,
    size: u64,
    modified_ms: i64,
    /// Per Enabled Provider; empty in the Local Root.
    status: BTreeMap<ProviderId, EntryStatus>,
}

#[tauri::command]
pub fn list_dir(state: State<AppState>, root: RootKind, dir: String) -> CmdResult<Vec<EntryView>> {
    let ws = workspace(&state)?;
    let abs = ws.resolve(root, &dir)?;
    let statuses = if root == RootKind::Synced { provider_statuses(&state, &ws, &dir) } else { Vec::new() };

    let mut entries = Vec::new();
    for entry in fs::read_dir(&abs).map_err(to_message)? {
        let entry = entry.map_err(to_message)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || sync_engine::is_ignored(&name) {
            continue;
        }
        let meta = entry.metadata().map_err(to_message)?;
        let path = join_rel(&dir, &name);
        let status = statuses.iter().filter_map(|ps| Some((ps.id, ps.status_of(&name, &path)?))).collect();
        entries.push(EntryView {
            name,
            path,
            is_dir: meta.is_dir(),
            size: meta.len(),
            modified_ms: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as i64),
            status,
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

/// What one Enabled Provider knows about the entries of a folder.
struct ProviderStatus {
    id: ProviderId,
    /// The copy status of each child, or `None` if the Provider Folder is
    /// unavailable, in which case every entry shows an error.
    children: Option<BTreeMap<String, CopyStatus>>,
    /// Paths that failed in the Provider's last pass.
    failures: Vec<String>,
}

impl ProviderStatus {
    fn status_of(&self, name: &str, path: &str) -> Option<EntryStatus> {
        let Some(children) = &self.children else { return Some(EntryStatus::Error) };
        if self.failures.iter().any(|f| f == path || f.starts_with(&format!("{path}/"))) {
            return Some(EntryStatus::Error);
        }
        match children.get(name)? {
            CopyStatus::Copied => Some(EntryStatus::Copied),
            CopyStatus::Pending => Some(EntryStatus::Pending),
        }
    }
}

/// For each Enabled Provider: the copy status of `dir`'s children and the
/// paths that failed in its last pass.
fn provider_statuses(state: &AppState, ws: &Workspace, dir: &str) -> Vec<ProviderStatus> {
    let snapshot = state.syncer.snapshot();
    state
        .store
        .enabled_providers()
        .into_iter()
        .map(|id| ProviderStatus {
            id,
            children: provider_folder(&state.home, id)
                .and_then(|folder| folder_status(&ws.synced_root(), &folder, dir).ok()),
            failures: snapshot
                .providers
                .get(&id)
                .map(|rt| rt.failures.iter().map(|f| f.path.clone()).collect())
                .unwrap_or_default(),
        })
        .collect()
}

#[tauri::command]
pub fn create_folder(state: State<AppState>, root: RootKind, dir: String, name: String) -> CmdResult<String> {
    let ws = workspace(&state)?;
    check_name(&name)?;
    let rel = join_rel(&dir, &name);
    let abs = ws.resolve(root, &rel)?;
    if abs.exists() {
        return Err(format!("{name} already exists"));
    }
    fs::create_dir(&abs).map_err(to_message)?;
    Ok(rel)
}

#[tauri::command]
pub fn rename_entry(state: State<AppState>, root: RootKind, path: String, new_name: String) -> CmdResult<String> {
    let ws = workspace(&state)?;
    check_name(&new_name)?;
    let from = ws.resolve(root, &path)?;
    let parent = parent_rel(&path);
    let rel = join_rel(&parent, &new_name);
    let to = ws.resolve(root, &rel)?;
    // A case-only rename is the same file on a case-insensitive disk.
    let case_only = path.to_lowercase() == rel.to_lowercase();
    if to.exists() && !case_only {
        return Err(format!("{new_name} already exists"));
    }
    fs::rename(from, to).map_err(to_message)?;
    Ok(rel)
}

#[tauri::command]
pub fn move_entries(
    state: State<AppState>,
    from_root: RootKind,
    paths: Vec<String>,
    to_root: RootKind,
    to_dir: String,
) -> CmdResult<()> {
    let ws = workspace(&state)?;
    let target_dir = ws.resolve(to_root, &to_dir)?;
    for path in &paths {
        let from = ws.resolve(from_root, path)?;
        let name = from.file_name().ok_or("Can't move a root")?.to_owned();
        if from_root == to_root && (to_dir == *path || to_dir.starts_with(&format!("{path}/"))) {
            return Err(format!("Can't move {path} into itself"));
        }
        let to = target_dir.join(&name);
        if to == from {
            continue;
        }
        if to.exists() {
            return Err(format!("{} already exists there", name.to_string_lossy()));
        }
        fs::rename(&from, &to).map_err(to_message)?;
    }
    Ok(())
}

#[tauri::command]
pub fn trash_entries(state: State<AppState>, root: RootKind, paths: Vec<String>) -> CmdResult<()> {
    let ws = workspace(&state)?;
    let abs: Vec<PathBuf> = paths.iter().map(|p| ws.resolve(root, p)).collect::<Result<_, _>>()?;
    if abs.iter().any(|p| *p == ws.root(root)) {
        return Err("Can't move a root to the Trash".into());
    }
    trash::delete_all(abs).map_err(to_message)
}

#[tauri::command]
pub fn open_entry(app: AppHandle, state: State<AppState>, root: RootKind, path: String) -> CmdResult<()> {
    let ws = workspace(&state)?;
    let abs = ws.resolve(root, &path)?;
    app.opener().open_path(abs.to_string_lossy(), None::<&str>).map_err(to_message)
}

/// Copy files from outside the Workspace into it, never overwriting:
/// a clashing name gets a number added.
#[tauri::command]
pub fn import_paths(state: State<AppState>, sources: Vec<String>, root: RootKind, dir: String) -> CmdResult<usize> {
    let ws = workspace(&state)?;
    let target_dir = ws.resolve(root, &dir)?;
    let mut count = 0;
    for source in &sources {
        let source = Path::new(source);
        if source.starts_with(&ws.path) {
            continue; // already in the Workspace: use a move instead
        }
        let name = source.file_name().ok_or("Can't import a root folder")?;
        let to = unique_path(&target_dir, &name.to_string_lossy());
        copy_recursive(source, &to).map_err(to_message)?;
        count += 1;
    }
    if count > 0 {
        state.log(Level::Info, None, &format!("Imported {count} item(s)"));
    }
    Ok(count)
}

fn copy_recursive(from: &Path, to: &Path) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(from)?;
    if meta.file_type().is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(from)?, to)
    } else if meta.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

/// `dir/name`, or `dir/name 2.ext`, `dir/name 3.ext`... if it's taken.
fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], &name[i..]),
        _ => (name, ""),
    };
    (2..).map(|n| dir.join(format!("{stem} {n}{ext}"))).find(|p| !p.exists()).unwrap()
}

fn check_name(name: &str) -> CmdResult<()> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') {
        return Err(format!("\"{name}\" isn't a valid name"));
    }
    Ok(())
}

fn join_rel(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") }
}

fn parent_rel(path: &str) -> String {
    path.rsplit_once('/').map_or(String::new(), |(parent, _)| parent.to_string())
}
