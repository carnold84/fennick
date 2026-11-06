//! Settings, Provider configuration and the activity log, in SQLite.
//! There are no per-file records: the Mirrors on disk are their own record.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sync_engine::ProviderId;

use crate::workspace::Workspace;

/// How many activity events to keep.
const ACTIVITY_LIMIT: i64 = 1000;

pub struct Store {
    conn: Mutex<Connection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    fn as_str(self) -> &'static str {
        match self {
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }

    fn parse(s: &str) -> Level {
        match s {
            "warn" => Level::Warn,
            "error" => Level::Error,
            _ => Level::Info,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: i64,
    /// Unix time in milliseconds.
    pub at: i64,
    pub level: Level,
    pub provider: Option<ProviderId>,
    pub message: String,
}

/// The current time in Unix milliseconds.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

impl Store {
    pub fn open(dir: &Path) -> rusqlite::Result<Store> {
        std::fs::create_dir_all(dir).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let conn = Connection::open(dir.join("document-manager.sqlite3"))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS providers (id TEXT PRIMARY KEY, enabled INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS activity (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 at INTEGER NOT NULL,
                 level TEXT NOT NULL,
                 provider TEXT,
                 message TEXT NOT NULL
             );",
        )?;
        Ok(Store { conn: Mutex::new(conn) })
    }

    pub fn workspace(&self) -> Option<Workspace> {
        self.setting("workspace").map(|path| Workspace { path: PathBuf::from(path) })
    }

    pub fn set_workspace(&self, path: &Path) {
        self.set_setting("workspace", &path.to_string_lossy());
    }

    pub fn enabled_providers(&self) -> BTreeSet<ProviderId> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id FROM providers WHERE enabled = 1").unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .filter_map(|id| id.ok().and_then(|id| ProviderId::from_key(&id)))
            .collect()
    }

    pub fn set_enabled(&self, id: ProviderId, enabled: bool) {
        self.conn
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO providers (id, enabled) VALUES (?1, ?2)
                 ON CONFLICT(id) DO UPDATE SET enabled = excluded.enabled",
                params![id.key(), enabled as i64],
            )
            .unwrap();
    }

    pub fn log(&self, level: Level, provider: Option<ProviderId>, message: &str) -> ActivityEvent {
        let at = now_ms();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO activity (at, level, provider, message) VALUES (?1, ?2, ?3, ?4)",
            params![at, level.as_str(), provider.map(|p| p.key()), message],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        conn.execute("DELETE FROM activity WHERE id <= ?1", params![id - ACTIVITY_LIMIT]).unwrap();
        ActivityEvent { id, at, level, provider, message: message.to_string() }
    }

    pub fn activity(&self, limit: usize) -> Vec<ActivityEvent> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, at, level, provider, message FROM activity ORDER BY id DESC LIMIT ?1")
            .unwrap();
        stmt.query_map(params![limit as i64], |r| {
            Ok(ActivityEvent {
                id: r.get(0)?,
                at: r.get(1)?,
                level: Level::parse(&r.get::<_, String>(2)?),
                provider: r.get::<_, Option<String>>(3)?.and_then(|p| ProviderId::from_key(&p)),
                message: r.get(4)?,
            })
        })
        .unwrap()
        .filter_map(Result::ok)
        .collect()
    }

    fn setting(&self, key: &str) -> Option<String> {
        self.conn
            .lock()
            .unwrap()
            .query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0))
            .optional()
            .unwrap()
    }

    fn set_setting(&self, key: &str, value: &str) {
        self.conn
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .unwrap();
    }
}
