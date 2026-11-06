//! Document Manager: a Tauri shell around the sync engine (ADR-0003).

mod commands;
mod store;
mod syncer;
mod watcher;
mod workspace;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use sync_engine::{MirrorContents, ProviderId};
use tauri_plugin_autostart::MacosLauncher;

use store::{Level, Store};
use syncer::{Notice, Syncer};
use watcher::WorkspaceWatcher;
use workspace::Workspace;

/// Passed by the login item so the app starts without a window.
const HIDDEN_ARG: &str = "--hidden";

type Notify = Arc<dyn Fn(Notice) + Send + Sync>;

pub struct AppState {
    store: Arc<Store>,
    syncer: Arc<Syncer>,
    home: PathBuf,
    notify: Notify,
    watcher: Mutex<Option<WorkspaceWatcher>>,
    /// Mirror contents shown to the user, waiting for them to confirm a Takeover.
    pending_takeovers: Mutex<HashMap<ProviderId, MirrorContents>>,
}

impl AppState {
    /// Add to the activity log and tell the UI.
    fn log(&self, level: Level, provider: Option<ProviderId>, message: &str) {
        let event = self.store.log(level, provider, message);
        (self.notify)(Notice::Activity(event));
    }

    fn start_watcher(&self, app: &AppHandle, ws: &Workspace) {
        let handle = app.clone();
        let watcher = watcher::watch(ws, self.syncer.clone(), move || {
            let _ = handle.emit("fs-changed", ());
        });
        match watcher {
            Ok(w) => *self.watcher.lock().unwrap() = Some(w),
            Err(e) => self.log(Level::Error, None, &format!("Couldn't watch the Workspace: {e}")),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_ARG])))
        .setup(|app| {
            let store = Arc::new(Store::open(&app.path().app_data_dir()?)?);
            let home = app.path().home_dir()?;
            let handle = app.handle().clone();
            let notify: Notify = Arc::new(move |notice: Notice| {
                let _ = match notice {
                    Notice::StateChanged => handle.emit("sync-state", ()),
                    Notice::Activity(event) => handle.emit("activity", event),
                };
            });
            let syncer = Arc::new(Syncer::start(store.clone(), home.clone(), notify.clone()));
            let state = AppState {
                store: store.clone(),
                syncer,
                home,
                notify,
                watcher: Mutex::new(None),
                pending_takeovers: Mutex::new(HashMap::new()),
            };
            if let Some(ws) = store.workspace() {
                state.start_watcher(app.handle(), &ws);
            }
            app.manage(state);

            if !std::env::args().any(|a| a == HIDDEN_ARG) {
                show_main_window(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the window keeps the app (and mirroring) running.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_setup,
            commands::create_workspace,
            commands::get_sync_state,
            commands::set_provider_enabled,
            commands::confirm_takeover,
            commands::approve_removals,
            commands::keep_paused,
            commands::resume_provider,
            commands::approve_empty_root,
            commands::sync_now,
            commands::get_activity,
            commands::get_open_at_login,
            commands::set_open_at_login,
            commands::list_dir,
            commands::create_folder,
            commands::rename_entry,
            commands::move_entries,
            commands::trash_entries,
            commands::open_entry,
            commands::import_paths,
        ])
        .build(tauri::generate_context!())
        .expect("error while building the app")
        .run(|app, event| {
            // Clicking the Dock icon brings the window back.
            if let RunEvent::Reopen { .. } = event {
                show_main_window(app);
            }
        });
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
