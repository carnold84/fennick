use std::fs;

use sync_engine::{detect_providers, ProviderId};

fn folder_of(home: &std::path::Path, id: ProviderId) -> Option<std::path::PathBuf> {
    detect_providers(home).into_iter().find(|p| p.id == id).unwrap().folder
}

#[test]
fn nothing_installed_means_every_provider_is_unavailable() {
    let home = tempfile::tempdir().unwrap();

    let found = detect_providers(home.path());

    assert_eq!(found.len(), 3);
    assert!(found.iter().all(|p| p.folder.is_none()));
}

#[test]
fn installed_providers_are_found_in_their_usual_places() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    fs::create_dir_all(h.join("Library/CloudStorage/Dropbox")).unwrap();
    fs::create_dir_all(h.join("Library/CloudStorage/GoogleDrive-me@example.com/My Drive")).unwrap();
    fs::create_dir_all(h.join("Library/Mobile Documents/com~apple~CloudDocs")).unwrap();

    assert_eq!(folder_of(h, ProviderId::Dropbox), Some(h.join("Library/CloudStorage/Dropbox")));
    assert_eq!(
        folder_of(h, ProviderId::GoogleDrive),
        Some(h.join("Library/CloudStorage/GoogleDrive-me@example.com/My Drive"))
    );
    assert_eq!(folder_of(h, ProviderId::ICloudDrive), Some(h.join("Library/Mobile Documents/com~apple~CloudDocs")));
}

#[test]
fn a_dropbox_account_folder_with_a_suffix_is_found() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    fs::create_dir_all(h.join("Library/CloudStorage/Dropbox-Personal")).unwrap();

    assert_eq!(folder_of(h, ProviderId::Dropbox), Some(h.join("Library/CloudStorage/Dropbox-Personal")));
}
