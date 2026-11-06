mod support;

use support::Fixture;
use sync_engine::{folder_status, run_pass, Approval, CopyStatus};

#[test]
fn files_and_folders_report_whether_their_current_version_is_copied() {
    let fx = Fixture::new();
    fx.write_local("copied.txt", "a");
    fx.write_local("changed.txt", "b");
    fx.write_local("done/x.txt", "x");
    fx.write_local("partly/y.txt", "y");
    fx.age_local("changed.txt", 3600);
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.write_local("changed.txt", "b, edited");
    fx.write_local("new.txt", "new");
    fx.write_local("partly/z.txt", "z");
    fx.write_local(".DS_Store", "junk");
    let status = folder_status(&fx.synced_root, &fx.provider_folder, "").unwrap();

    assert_eq!(status.get("copied.txt"), Some(&CopyStatus::Copied));
    assert_eq!(status.get("changed.txt"), Some(&CopyStatus::Pending));
    assert_eq!(status.get("new.txt"), Some(&CopyStatus::Pending));
    assert_eq!(status.get("done"), Some(&CopyStatus::Copied));
    assert_eq!(status.get("partly"), Some(&CopyStatus::Pending));
    assert_eq!(status.get(".DS_Store"), None);
}

#[test]
fn status_can_be_asked_for_a_subfolder() {
    let fx = Fixture::new();
    fx.write_local("a/b/c.txt", "c");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    fx.write_local("a/b/d.txt", "d");

    let status = folder_status(&fx.synced_root, &fx.provider_folder, "a/b").unwrap();

    assert_eq!(status.len(), 2);
    assert_eq!(status.get("c.txt"), Some(&CopyStatus::Copied));
    assert_eq!(status.get("d.txt"), Some(&CopyStatus::Pending));
}
