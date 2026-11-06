//! Finding which Providers are installed and where their Provider Folders are.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderId {
    Dropbox,
    GoogleDrive,
    ICloudDrive,
}

impl ProviderId {
    pub const ALL: [ProviderId; 3] = [ProviderId::Dropbox, ProviderId::GoogleDrive, ProviderId::ICloudDrive];

    pub fn name(self) -> &'static str {
        match self {
            ProviderId::Dropbox => "Dropbox",
            ProviderId::GoogleDrive => "Google Drive",
            ProviderId::ICloudDrive => "iCloud Drive",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            ProviderId::Dropbox => "dropbox",
            ProviderId::GoogleDrive => "google-drive",
            ProviderId::ICloudDrive => "icloud-drive",
        }
    }

    pub fn from_key(key: &str) -> Option<ProviderId> {
        ProviderId::ALL.into_iter().find(|p| p.key() == key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DetectedProvider {
    pub id: ProviderId,
    /// The Provider Folder, or `None` if the Provider isn't installed.
    pub folder: Option<PathBuf>,
}

/// Every Provider, with its Provider Folder if it's installed under `home`.
pub fn detect_providers(home: &Path) -> Vec<DetectedProvider> {
    ProviderId::ALL.into_iter().map(|id| DetectedProvider { id, folder: provider_folder(home, id) }).collect()
}

/// Where `id`'s Provider Folder is under `home`, if it's installed.
pub fn provider_folder(home: &Path, id: ProviderId) -> Option<PathBuf> {
    let cloud_storage = home.join("Library/CloudStorage");
    match id {
        ProviderId::Dropbox => first_dir_with_prefix(&cloud_storage, "Dropbox"),
        ProviderId::GoogleDrive => {
            first_dir_with_prefix(&cloud_storage, "GoogleDrive").map(|d| d.join("My Drive")).filter(|d| d.is_dir())
        }
        ProviderId::ICloudDrive => {
            Some(home.join("Library/Mobile Documents/com~apple~CloudDocs")).filter(|d| d.is_dir())
        }
    }
}

fn first_dir_with_prefix(parent: &Path, prefix: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(parent)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.into_iter().next()
}
