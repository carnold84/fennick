mod support;

use support::Fixture;
use sync_engine::{inspect_mirror, run_pass, Approval, PassError};

#[test]
fn a_missing_mirror_needs_no_takeover() {
    let fx = Fixture::new();

    let contents = inspect_mirror(&fx.provider_folder).unwrap();

    assert_eq!(contents.files, 0);
    assert!(!contents.needs_takeover());
}

#[test]
fn a_mirror_holding_only_ignored_files_needs_no_takeover() {
    let fx = Fixture::new();
    fx.write_mirror(".DS_Store", "junk");

    assert!(!inspect_mirror(&fx.provider_folder).unwrap().needs_takeover());
}

#[test]
fn a_mirror_with_files_needs_a_takeover_and_lists_a_sample() {
    let fx = Fixture::new();
    for i in 0..30 {
        fx.write_mirror(&format!("old/{i:02}.txt"), "x");
    }

    let contents = inspect_mirror(&fx.provider_folder).unwrap();

    assert!(contents.needs_takeover());
    assert_eq!(contents.files, 30);
    assert_eq!(contents.sample.len(), 20);
    assert_eq!(contents.sample[0], "old/00.txt");
}

fn takeover_fixture() -> Fixture {
    let fx = Fixture::new();
    fx.write_local("mine.txt", "mine");
    for i in 0..30 {
        fx.write_mirror(&format!("old/{i:02}.txt"), "x");
    }
    fx
}

#[test]
fn a_confirmed_takeover_removes_the_files_the_mirror_held() {
    let fx = takeover_fixture();
    let contents = inspect_mirror(&fx.provider_folder).unwrap();

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::takeover(&contents)).unwrap();

    assert_eq!(report.removed.len(), 30);
    assert_eq!(fx.read_mirror("mine.txt"), "mine");
}

#[test]
fn a_takeover_approval_does_not_cover_files_added_after_it_was_shown() {
    let fx = takeover_fixture();
    let contents = inspect_mirror(&fx.provider_folder).unwrap();
    fx.write_mirror("old/late.txt", "added after the user looked");

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::takeover(&contents));

    assert!(matches!(result, Err(PassError::DeletionGuard { .. })), "{result:?}");
}
