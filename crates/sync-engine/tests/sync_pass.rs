mod support;

use support::Fixture;
use sync_engine::{run_pass, Approval, SkipReason, Skipped};

#[test]
fn first_pass_copies_the_whole_synced_root_into_the_mirror() {
    let fx = Fixture::new();
    fx.write_local("taxes/2025.pdf", "tax return");
    fx.write_local("notes.txt", "hello");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(fx.read_mirror("taxes/2025.pdf"), "tax return");
    assert_eq!(fx.read_mirror("notes.txt"), "hello");
    assert_eq!(report.copied.len(), 2);
}

#[test]
fn copies_keep_the_original_modified_time() {
    let fx = Fixture::new();
    fx.write_local("notes.txt", "hello");
    fx.age_local("notes.txt", 3600);

    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(fx.mirror_mtime("notes.txt").unix_seconds(), fx.local_mtime("notes.txt").unix_seconds());
}

#[test]
fn a_second_pass_with_no_changes_copies_nothing() {
    let fx = Fixture::new();
    fx.write_local("notes.txt", "hello");
    fx.age_local("notes.txt", 3600);
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(report.copied.is_empty(), "copied {:?}", report.copied);
}

#[test]
fn a_changed_file_is_copied_again() {
    let fx = Fixture::new();
    fx.write_local("notes.txt", "hello");
    fx.age_local("notes.txt", 3600);
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.write_local("notes.txt", "hello, world");
    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.copied, vec!["notes.txt".to_string()]);
    assert_eq!(fx.read_mirror("notes.txt"), "hello, world");
}

#[test]
fn a_file_deleted_locally_is_removed_from_the_mirror() {
    let fx = Fixture::new();
    fx.write_local("keep.txt", "keep");
    fx.write_local("old/gone.txt", "gone");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.remove_local("old");
    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(!fx.mirror_has("old/gone.txt"));
    assert!(!fx.mirror_has("old"));
    assert!(fx.mirror_has("keep.txt"));
    assert_eq!(report.removed, vec!["old/gone.txt".to_string()]);
}

#[test]
fn ignored_files_are_never_copied() {
    let fx = Fixture::new();
    for name in [".DS_Store", "._notes.txt", "~$report.docx", "draft.tmp", "movie.crdownload", "big.iso.part"] {
        fx.write_local(&format!("docs/{name}"), "junk");
    }
    fx.write_local("docs/report.docx", "real");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.copied, vec!["docs/report.docx".to_string()]);
}

#[test]
fn ignored_files_already_in_the_mirror_are_left_alone() {
    let fx = Fixture::new();
    fx.write_local("docs/report.docx", "real");
    fx.write_mirror("docs/.DS_Store", "finder junk");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(report.removed.is_empty(), "removed {:?}", report.removed);
    assert!(fx.mirror_has("docs/.DS_Store"));
}

#[test]
fn symlinks_are_skipped_with_a_warning() {
    let fx = Fixture::new();
    fx.write_local("real.txt", "real");
    std::os::unix::fs::symlink(fx.synced_root.join("real.txt"), fx.synced_root.join("link.txt")).unwrap();

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.copied, vec!["real.txt".to_string()]);
    assert_eq!(report.skipped, vec![Skipped { path: "link.txt".to_string(), reason: SkipReason::Symlink }]);
    assert!(!fx.mirror_has("link.txt"));
}

#[test]
fn a_deleted_folder_is_removed_even_if_its_mirror_copy_holds_ignored_files() {
    let fx = Fixture::new();
    fx.write_local("keep.txt", "keep");
    fx.write_local("old/a.txt", "a");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    fx.write_mirror("old/.DS_Store", "finder junk");

    fx.remove_local("old");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(!fx.mirror_has("old"));
}

#[test]
fn files_that_exist_only_in_the_mirror_are_removed() {
    let fx = Fixture::new();
    fx.write_local("mine.txt", "mine");
    fx.write_mirror("added-on-dropbox-website.txt", "stray");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.removed, vec!["added-on-dropbox-website.txt".to_string()]);
    assert!(fx.mirror_has("mine.txt"));
}

#[test]
fn a_move_is_mirrored_as_a_removal_and_a_copy() {
    let fx = Fixture::new();
    fx.write_local("inbox/scan.pdf", "scan");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.rename_local("inbox/scan.pdf", "taxes/2025/scan.pdf");
    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.removed, vec!["inbox/scan.pdf".to_string()]);
    assert_eq!(report.copied, vec!["taxes/2025/scan.pdf".to_string()]);
    assert_eq!(fx.read_mirror("taxes/2025/scan.pdf"), "scan");
    assert!(fx.mirror_has("inbox"), "the now-empty inbox folder still exists locally");
}

#[test]
fn a_case_only_rename_ends_with_the_new_name_in_the_mirror() {
    let fx = Fixture::new();
    fx.write_local("Notes.txt", "notes");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.rename_local("Notes.txt", "notes.txt");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    let names: Vec<String> = std::fs::read_dir(&fx.mirror)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["notes.txt".to_string()]);
    assert_eq!(fx.read_mirror("notes.txt"), "notes");
}

#[test]
fn a_file_replaced_by_a_folder_of_the_same_name_is_mirrored() {
    let fx = Fixture::new();
    fx.write_local("project", "was a file");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.remove_local("project");
    fx.write_local("project/readme.md", "now a folder");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(fx.read_mirror("project/readme.md"), "now a folder");
}

#[test]
fn empty_folders_are_mirrored() {
    let fx = Fixture::new();
    std::fs::create_dir_all(fx.synced_root.join("empty/nested")).unwrap();

    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(fx.mirror.join("empty/nested").is_dir());
}

#[test]
fn leftover_temporary_files_from_an_interrupted_pass_are_cleaned_up_quietly() {
    let fx = Fixture::new();
    fx.write_local("docs/report.pdf", "report");
    fx.write_mirror(&format!("docs/{}report.pdf", sync_engine::TEMP_PREFIX), "half-writ");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert!(report.removed.is_empty(), "removed {:?}", report.removed);
    assert!(!fx.mirror_has(&format!("docs/{}report.pdf", sync_engine::TEMP_PREFIX)));
    assert_eq!(fx.read_mirror("docs/report.pdf"), "report");
}

#[test]
fn a_file_that_cannot_be_read_fails_alone_and_the_rest_are_copied() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    fx.write_local("locked.txt", "secret");
    fx.write_local("fine.txt", "fine");
    let locked = fx.synced_root.join("locked.txt");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o644)).unwrap();

    assert_eq!(report.copied, vec!["fine.txt".to_string()]);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].path, "locked.txt");
    assert!(!report.failures[0].transient, "permission denied is a lasting failure");
    assert!(!fx.mirror_has("locked.txt"));
}

#[test]
fn a_failed_copy_leaves_the_previous_version_in_the_mirror_and_no_partial_file() {
    use std::os::unix::fs::PermissionsExt;
    let fx = Fixture::new();
    fx.write_local("keep.txt", "keep");
    fx.write_local("report.txt", "version 1");
    fx.age_local("report.txt", 3600);
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.write_local("report.txt", "version 2, unreadable");
    let path = fx.synced_root.join("report.txt");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();

    assert_eq!(report.failures.len(), 1);
    assert_eq!(fx.read_mirror("report.txt"), "version 1");
    assert!(!fx.mirror_has(&format!("{}report.txt", sync_engine::TEMP_PREFIX)));
}

#[test]
fn a_synced_root_file_with_the_reserved_temporary_prefix_is_skipped_with_a_warning() {
    let fx = Fixture::new();
    fx.write_local("fine.txt", "fine");
    fx.write_local(&format!("{}odd.txt", sync_engine::TEMP_PREFIX), "odd");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.copied, vec!["fine.txt".to_string()]);
    assert_eq!(
        report.skipped,
        vec![Skipped { path: format!("{}odd.txt", sync_engine::TEMP_PREFIX), reason: SkipReason::ReservedName }]
    );
}
