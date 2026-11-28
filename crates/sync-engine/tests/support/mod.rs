#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use filetime::FileTime;
use tempfile::TempDir;

/// A Synced Root and a fake Provider Folder in a temporary directory.
pub struct Fixture {
    _dir: TempDir,
    pub synced_root: PathBuf,
    pub provider_folder: PathBuf,
    pub mirror: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let synced_root = dir.path().join("Workspace/Synced");
        let provider_folder = dir.path().join("CloudStorage/Dropbox");
        fs::create_dir_all(&synced_root).unwrap();
        fs::create_dir_all(&provider_folder).unwrap();
        let mirror = provider_folder.join(sync_engine::MIRROR_FOLDER_NAME);
        Fixture { _dir: dir, synced_root, provider_folder, mirror }
    }

    pub fn write_local(&self, rel: &str, contents: &str) {
        write(&self.synced_root.join(rel), contents);
    }

    pub fn write_mirror(&self, rel: &str, contents: &str) {
        write(&self.mirror.join(rel), contents);
    }

    pub fn read_mirror(&self, rel: &str) -> String {
        fs::read_to_string(self.mirror.join(rel)).unwrap()
    }

    pub fn mirror_has(&self, rel: &str) -> bool {
        self.mirror.join(rel).symlink_metadata().is_ok()
    }

    pub fn remove_local(&self, rel: &str) {
        let p = self.synced_root.join(rel);
        if p.is_dir() {
            fs::remove_dir_all(p).unwrap();
        } else {
            fs::remove_file(p).unwrap();
        }
    }

    pub fn rename_local(&self, from: &str, to: &str) {
        let to = self.synced_root.join(to);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::rename(self.synced_root.join(from), to).unwrap();
    }

    pub fn local_mtime(&self, rel: &str) -> FileTime {
        FileTime::from_last_modification_time(&fs::metadata(self.synced_root.join(rel)).unwrap())
    }

    pub fn mirror_mtime(&self, rel: &str) -> FileTime {
        FileTime::from_last_modification_time(&fs::metadata(self.mirror.join(rel)).unwrap())
    }

    /// Set a local file's modified time to `secs_ago` seconds in the past.
    pub fn age_local(&self, rel: &str, secs_ago: u64) {
        let t = SystemTime::now() - Duration::from_secs(secs_ago);
        filetime::set_file_mtime(self.synced_root.join(rel), FileTime::from_system_time(t)).unwrap();
    }
}

fn write(path: &Path, contents: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
