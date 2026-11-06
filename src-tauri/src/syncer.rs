//! The background sync worker: runs Sync Passes for every Enabled Provider,
//! debounces changes, retries temporary failures and holds each Provider State.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sync_engine::{provider_folder, run_pass, Approval, Failure, MirrorContents, PassError, PassReport, ProviderId};

use crate::store::{ActivityEvent, Level, Store};

/// How long the Synced Root must be quiet before a Sync Pass runs.
const DEBOUNCE: Duration = Duration::from_secs(5);
/// A steady stream of changes can't hold off a Sync Pass for longer than this.
const MAX_DEBOUNCE: Duration = Duration::from_secs(30);
/// How often to look again at a Provider in the error state, or at a
/// tripped Root Guard.
const RECHECK: Duration = Duration::from_secs(60);
/// Temporary failures are retried this many times before the Provider moves
/// to the error state.
const MAX_RETRIES: u32 = 5;
/// Above this many copies or removals in one pass, log a summary instead of each file.
const MAX_LOGGED_FILES: usize = 20;

pub enum Command {
    /// Something changed in the Synced Root.
    Changed,
    SyncNow,
    /// The Workspace or the set of Enabled Providers changed.
    Reconfigure,
    /// Enable a Provider whose Takeover the user confirmed, having been shown
    /// these Mirror contents.
    ConfirmTakeover(ProviderId, MirrorContents),
    /// Approve the removals the Deletion Guard is holding back.
    ApproveRemovals(ProviderId),
    /// Don't approve them; keep the Provider paused.
    KeepPaused(ProviderId),
    Resume(ProviderId),
    /// Mirror an emptied Synced Root, removing everything from the Mirrors.
    ApproveEmptyRoot,
}

/// Something the UI should hear about.
pub enum Notice {
    StateChanged,
    Activity(ActivityEvent),
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RootGuard {
    Missing,
    #[serde(rename_all = "camelCase")]
    Emptied { mirror_files: usize },
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PauseReason {
    #[serde(rename_all = "camelCase")]
    DeletionGuard { removals: Vec<String>, mirror_files: usize },
    /// The user kept the Provider paused instead of approving removals.
    User,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProviderState {
    Active,
    Paused { reason: PauseReason },
    Error { message: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRuntime {
    pub state: ProviderState,
    pub syncing: bool,
    /// Files that failed in the last pass.
    pub failures: Vec<Failure>,
    /// Unix milliseconds of the last pass that finished without failures.
    pub last_copied_at: Option<i64>,
    pub retrying: bool,
    #[serde(skip)]
    attempts: u32,
    #[serde(skip)]
    next_attempt: Option<Instant>,
    /// The Mirror contents the user confirmed a Takeover of: the next pass
    /// may remove exactly those files.
    #[serde(skip)]
    takeover: Option<MirrorContents>,
    /// Skipped entries already warned about, so each is logged once.
    #[serde(skip)]
    warned_skips: BTreeSet<String>,
}

impl ProviderRuntime {
    fn new() -> Self {
        ProviderRuntime {
            state: ProviderState::Active,
            syncing: false,
            failures: Vec::new(),
            last_copied_at: None,
            retrying: false,
            attempts: 0,
            next_attempt: None,
            takeover: None,
            warned_skips: BTreeSet::new(),
        }
    }

    fn is_paused(&self) -> bool {
        matches!(self.state, ProviderState::Paused { .. })
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    pub root_guard: Option<RootGuard>,
    /// Enabled Providers only.
    pub providers: BTreeMap<ProviderId, ProviderRuntime>,
}

pub struct Syncer {
    tx: Sender<Command>,
    state: Arc<Mutex<SyncState>>,
}

impl Syncer {
    pub fn start(store: Arc<Store>, home: PathBuf, notify: Arc<dyn Fn(Notice) + Send + Sync>) -> Syncer {
        let (tx, rx) = channel();
        let state = Arc::new(Mutex::new(SyncState::default()));
        let mut worker = Worker { store, home, notify, state: state.clone(), dirty: None };
        thread::Builder::new()
            .name("sync-worker".into())
            .spawn(move || {
                worker.reconcile_enabled();
                worker.run_all(&Approval::none());
                loop {
                    let msg = match worker.next_deadline() {
                        Some(at) => rx.recv_timeout(at.saturating_duration_since(Instant::now())),
                        None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    };
                    match msg {
                        Ok(cmd) => worker.handle(cmd),
                        Err(RecvTimeoutError::Timeout) => worker.run_due(),
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
            })
            .expect("failed to start the sync worker");
        Syncer { tx, state }
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
    }

    pub fn snapshot(&self) -> SyncState {
        self.state.lock().unwrap().clone()
    }
}

struct Worker {
    store: Arc<Store>,
    home: PathBuf,
    notify: Arc<dyn Fn(Notice) + Send + Sync>,
    state: Arc<Mutex<SyncState>>,
    /// When the Synced Root first and last changed since the last pass.
    dirty: Option<(Instant, Instant)>,
}

/// A pass stopped by the Root Guard stops every Provider.
struct RootGuardTripped(RootGuard);

impl Worker {
    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::Changed => {
                let now = Instant::now();
                self.dirty = Some((self.dirty.map_or(now, |(first, _)| first), now));
            }
            Command::SyncNow => self.run_all(&Approval::none()),
            Command::Reconfigure => {
                self.reconcile_enabled();
                self.run_all(&Approval::none());
            }
            Command::ConfirmTakeover(id, contents) => {
                self.store.set_enabled(id, true);
                self.reconcile_enabled();
                self.update(id, |rt| rt.takeover = Some(contents));
                self.log(Level::Info, Some(id), &format!("Took over the existing {} Mirror", id.name()));
                self.run_one(id, &Approval::none());
            }
            Command::ApproveRemovals(id) => {
                let removals = match self.runtime(id).map(|rt| rt.state) {
                    Some(ProviderState::Paused { reason: PauseReason::DeletionGuard { removals, .. } }) => removals,
                    _ => return,
                };
                self.log(Level::Info, Some(id), &format!("Approved removing {} files", removals.len()));
                self.update(id, |rt| rt.state = ProviderState::Active);
                self.run_one(id, &Approval::removals(removals));
            }
            Command::KeepPaused(id) => {
                self.update(id, |rt| rt.state = ProviderState::Paused { reason: PauseReason::User });
                self.log(Level::Warn, Some(id), "Kept paused: removals not approved");
            }
            Command::Resume(id) => {
                self.update(id, |rt| {
                    rt.state = ProviderState::Active;
                    rt.attempts = 0;
                });
                self.run_one(id, &Approval::none());
            }
            Command::ApproveEmptyRoot => {
                self.log(Level::Warn, None, "Approved mirroring the empty Synced Root");
                self.run_all(&Approval::empty_root());
            }
        }
    }

    /// Keep the runtime map in step with the Enabled Providers in the store.
    fn reconcile_enabled(&mut self) {
        let enabled = self.store.enabled_providers();
        {
            let mut state = self.state.lock().unwrap();
            state.providers.retain(|id, _| enabled.contains(id));
            for id in enabled {
                state.providers.entry(id).or_insert_with(ProviderRuntime::new);
            }
        }
        (self.notify)(Notice::StateChanged);
    }

    fn next_deadline(&self) -> Option<Instant> {
        let state = self.state.lock().unwrap();
        let retries = state.providers.values().filter(|rt| !rt.is_paused()).filter_map(|rt| rt.next_attempt);
        let root_recheck = state.root_guard.as_ref().map(|_| Instant::now() + RECHECK);
        self.debounce_deadline().into_iter().chain(retries).chain(root_recheck).min()
    }

    /// When the pending change should be mirrored: once things go quiet, but
    /// no later than [`MAX_DEBOUNCE`] after the first change.
    fn debounce_deadline(&self) -> Option<Instant> {
        self.dirty.map(|(first, last)| (last + DEBOUNCE).min(first + MAX_DEBOUNCE))
    }

    /// A deadline passed: run whatever is due.
    fn run_due(&mut self) {
        let now = Instant::now();
        let debounced = self.debounce_deadline().is_some_and(|t| t <= now);
        let root_guarded = self.state.lock().unwrap().root_guard.is_some();
        if debounced || root_guarded {
            self.run_all(&Approval::none());
            return;
        }
        let due: Vec<ProviderId> = {
            let state = self.state.lock().unwrap();
            state
                .providers
                .iter()
                .filter(|(_, rt)| !rt.is_paused() && rt.next_attempt.is_some_and(|t| t <= now))
                .map(|(id, _)| *id)
                .collect()
        };
        for id in due {
            self.run_one(id, &Approval::none());
        }
    }

    fn run_all(&mut self, approval: &Approval) {
        self.dirty = None;
        let ids: Vec<ProviderId> = {
            let state = self.state.lock().unwrap();
            state.providers.iter().filter(|(_, rt)| !rt.is_paused()).map(|(id, _)| *id).collect()
        };
        for id in ids {
            if let Err(RootGuardTripped(guard)) = self.sync_provider(id, approval) {
                self.trip_root_guard(guard);
                return;
            }
        }
        self.clear_root_guard();
    }

    fn run_one(&mut self, id: ProviderId, approval: &Approval) {
        match self.sync_provider(id, approval) {
            Err(RootGuardTripped(guard)) => self.trip_root_guard(guard),
            Ok(()) => self.clear_root_guard(),
        }
    }

    fn sync_provider(&mut self, id: ProviderId, approval: &Approval) -> Result<(), RootGuardTripped> {
        let Some(ws) = self.store.workspace() else { return Ok(()) };
        let Some(rt) = self.runtime(id) else { return Ok(()) };
        let Some(folder) = provider_folder(&self.home, id) else {
            self.set_error(id, folder_missing_message(id));
            return Ok(());
        };

        self.update(id, |rt| rt.syncing = true);
        let takeover_approval = rt.takeover.as_ref().map(Approval::takeover);
        let result = run_pass(&ws.synced_root(), &folder, takeover_approval.as_ref().unwrap_or(approval));
        self.update(id, |rt| {
            rt.syncing = false;
            rt.takeover = None;
        });

        match result {
            Ok(report) => self.record_report(id, report),
            Err(PassError::RootMissing) => return Err(RootGuardTripped(RootGuard::Missing)),
            Err(PassError::RootEmptied { mirror_files }) => {
                return Err(RootGuardTripped(RootGuard::Emptied { mirror_files }))
            }
            Err(PassError::ProviderFolderMissing) => self.set_error(id, folder_missing_message(id)),
            Err(PassError::DeletionGuard { removals, mirror_files }) => {
                self.log(
                    Level::Warn,
                    Some(id),
                    &format!(
                        "Paused: this pass would remove {} of {mirror_files} files from the {} Mirror",
                        removals.len(),
                        id.name()
                    ),
                );
                self.update(id, |rt| {
                    rt.state = ProviderState::Paused { reason: PauseReason::DeletionGuard { removals, mirror_files } }
                });
            }
            Err(PassError::Io(message)) => self.retry_or_fail(id, message),
        }
        Ok(())
    }

    fn record_report(&mut self, id: ProviderId, report: PassReport) {
        self.log_files(id, "Copied", &report.copied);
        self.log_files(id, "Removed", &report.removed);

        let new_skips: Vec<_> = {
            let state = self.state.lock().unwrap();
            let warned = &state.providers[&id].warned_skips;
            report.skipped.iter().filter(|s| !warned.contains(&s.path)).cloned().collect()
        };
        for skip in &new_skips {
            self.log(Level::Warn, Some(id), &format!("Skipped {} ({})", skip.path, skip.reason.explain()));
        }

        let lasting = report.failures.iter().find(|f| !f.transient).cloned();
        let transient = report.failures.first().cloned();
        self.update(id, |rt| {
            rt.warned_skips = report.skipped.iter().map(|s| s.path.clone()).collect();
            rt.failures = report.failures.clone();
        });
        match (lasting, transient) {
            (Some(f), _) => self.set_error(id, format!("{}: {}", f.path, f.message)),
            (None, Some(f)) => self.retry_or_fail(id, format!("{}: {}", f.path, f.message)),
            (None, None) => {
                let was_error = matches!(self.runtime(id).map(|rt| rt.state), Some(ProviderState::Error { .. }));
                if was_error {
                    self.log(Level::Info, Some(id), &format!("{} is mirroring normally again", id.name()));
                }
                self.update(id, |rt| {
                    rt.state = ProviderState::Active;
                    rt.retrying = false;
                    rt.attempts = 0;
                    rt.next_attempt = None;
                    rt.last_copied_at = Some(crate::store::now_ms());
                });
            }
        }
    }

    /// A temporary failure: retry with an increasing delay, then give up.
    fn retry_or_fail(&mut self, id: ProviderId, message: String) {
        let attempts = self.runtime(id).map_or(0, |rt| rt.attempts) + 1;
        if attempts > MAX_RETRIES {
            self.set_error(id, message);
            return;
        }
        let delay = Duration::from_secs(5 * 2u64.pow(attempts));
        self.log(Level::Warn, Some(id), &format!("{message}. Retrying in {}s", delay.as_secs()));
        self.update(id, |rt| {
            rt.attempts = attempts;
            rt.retrying = true;
            rt.next_attempt = Some(Instant::now() + delay);
        });
    }

    fn set_error(&mut self, id: ProviderId, message: String) {
        let unchanged = matches!(
            self.runtime(id).map(|rt| rt.state),
            Some(ProviderState::Error { message: ref m }) if *m == message
        );
        if !unchanged {
            self.log(Level::Error, Some(id), &message);
        }
        self.update(id, |rt| {
            rt.state = ProviderState::Error { message };
            rt.retrying = false;
            rt.attempts = 0;
            rt.next_attempt = Some(Instant::now() + RECHECK);
        });
    }

    fn trip_root_guard(&mut self, guard: RootGuard) {
        let changed = self.state.lock().unwrap().root_guard.as_ref() != Some(&guard);
        if changed {
            let message = match &guard {
                RootGuard::Missing => "Paused all mirroring: the Synced Root is missing".to_string(),
                RootGuard::Emptied { mirror_files } => {
                    format!("Paused all mirroring: the Synced Root is empty but a Mirror still has {mirror_files} files")
                }
            };
            self.log(Level::Error, None, &message);
        }
        self.state.lock().unwrap().root_guard = Some(guard);
        (self.notify)(Notice::StateChanged);
    }

    fn clear_root_guard(&mut self) {
        let was = self.state.lock().unwrap().root_guard.take();
        if was.is_some() {
            self.log(Level::Info, None, "The Synced Root is back; mirroring resumed");
            (self.notify)(Notice::StateChanged);
        }
    }

    fn log_files(&mut self, id: ProviderId, verb: &str, files: &[String]) {
        if files.len() > MAX_LOGGED_FILES {
            self.log(Level::Info, Some(id), &format!("{verb} {} files", files.len()));
        } else {
            for f in files {
                self.log(Level::Info, Some(id), &format!("{verb} {f}"));
            }
        }
    }

    fn log(&self, level: Level, provider: Option<ProviderId>, message: &str) {
        let event = self.store.log(level, provider, message);
        (self.notify)(Notice::Activity(event));
    }

    fn runtime(&self, id: ProviderId) -> Option<ProviderRuntime> {
        self.state.lock().unwrap().providers.get(&id).cloned()
    }

    fn update(&self, id: ProviderId, f: impl FnOnce(&mut ProviderRuntime)) {
        if let Some(rt) = self.state.lock().unwrap().providers.get_mut(&id) {
            f(rt);
        }
        (self.notify)(Notice::StateChanged);
    }
}

fn folder_missing_message(id: ProviderId) -> String {
    format!("{0} folder not found. Is {0} installed and signed in?", id.name())
}
