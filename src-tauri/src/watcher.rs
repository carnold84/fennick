//! Watches the Workspace: changes refresh the UI, and changes in the Synced
//! Root trigger a (debounced) Sync Pass.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebounceEventResult, Debouncer};

use crate::syncer::{Command, Syncer};
use crate::workspace::{RootKind, Workspace};

pub type WorkspaceWatcher = Debouncer<notify::RecommendedWatcher>;

pub fn watch(
    ws: &Workspace,
    syncer: Arc<Syncer>,
    on_change: impl Fn() + Send + 'static,
) -> notify::Result<WorkspaceWatcher> {
    let workspace = ws.clone();
    let mut debouncer = new_debouncer(Duration::from_millis(300), move |res: DebounceEventResult| {
        let Ok(events) = res else { return };
        let touches_synced_root = events.iter().any(|e| {
            !is_ignored_path(&e.path) && workspace.locate(&e.path).is_some_and(|(kind, _)| kind == RootKind::Synced)
                || e.path == workspace.synced_root()
        });
        if touches_synced_root {
            syncer.send(Command::Changed);
        }
        on_change();
    })?;
    debouncer.watcher().watch(&ws.path, RecursiveMode::Recursive)?;
    Ok(debouncer)
}

fn is_ignored_path(path: &Path) -> bool {
    path.file_name().is_some_and(|n| sync_engine::is_ignored(&n.to_string_lossy()))
}
