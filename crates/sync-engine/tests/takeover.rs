mod support;

use support::Fixture;
use sync_engine::inspect_mirror;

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
