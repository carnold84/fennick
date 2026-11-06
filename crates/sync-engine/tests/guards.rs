mod support;

use support::Fixture;
use sync_engine::{run_pass, Approval, PassError};

#[test]
fn root_guard_blocks_the_pass_when_the_synced_root_is_missing() {
    let fx = Fixture::new();
    fx.write_local("a.txt", "a");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    std::fs::remove_dir_all(&fx.synced_root).unwrap();
    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    assert!(matches!(result, Err(PassError::RootMissing)), "{result:?}");
    assert!(fx.mirror_has("a.txt"));
}

#[test]
fn root_guard_blocks_the_pass_when_the_synced_root_is_emptied_while_the_mirror_has_files() {
    let fx = Fixture::new();
    fx.write_local("a.txt", "a");
    fx.write_local("b/c.txt", "c");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    fx.remove_local("a.txt");
    fx.remove_local("b");
    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    assert!(matches!(result, Err(PassError::RootEmptied { mirror_files: 2 })), "{result:?}");
    assert!(fx.mirror_has("a.txt"));
}

#[test]
fn an_empty_synced_root_with_an_empty_mirror_is_fine() {
    let fx = Fixture::new();

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_missing_provider_folder_is_reported_and_never_created() {
    let fx = Fixture::new();
    fx.write_local("a.txt", "a");
    std::fs::remove_dir_all(&fx.provider_folder).unwrap();

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    assert!(matches!(result, Err(PassError::ProviderFolderMissing)), "{result:?}");
    assert!(!fx.provider_folder.exists());
}

/// Mirror `total` files, then delete `deleted` of them locally.
fn mirror_then_delete(total: usize, deleted: usize) -> Fixture {
    let fx = Fixture::new();
    for i in 0..total {
        fx.write_local(&format!("f{i:04}.txt"), "x");
    }
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    for i in 0..deleted {
        fx.remove_local(&format!("f{i:04}.txt"));
    }
    fx
}

#[test]
fn deletion_guard_blocks_more_than_50_removals() {
    let fx = mirror_then_delete(1000, 51);

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    let Err(PassError::DeletionGuard { removals, mirror_files }) = result else { panic!("{result:?}") };
    assert_eq!(removals.len(), 51);
    assert_eq!(mirror_files, 1000);
    assert!(fx.mirror_has("f0000.txt"));
}

#[test]
fn deletion_guard_allows_50_removals_that_are_a_small_share_of_the_mirror() {
    let fx = mirror_then_delete(300, 50);

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.removed.len(), 50);
}

#[test]
fn deletion_guard_blocks_ten_removals_that_are_over_20_percent_of_the_mirror() {
    let fx = mirror_then_delete(40, 10);

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none());

    assert!(matches!(result, Err(PassError::DeletionGuard { .. })), "{result:?}");
}

#[test]
fn deletion_guard_ignores_the_percentage_below_ten_removals() {
    let fx = mirror_then_delete(10, 9);

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();

    assert_eq!(report.removed.len(), 9);
}

#[test]
fn approved_removals_get_past_the_deletion_guard() {
    let fx = mirror_then_delete(40, 10);
    let Err(PassError::DeletionGuard { removals, .. }) =
        run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none())
    else {
        panic!("expected the Deletion Guard")
    };

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::removals(removals)).unwrap();

    assert_eq!(report.removed.len(), 10);
    assert!(!fx.mirror_has("f0000.txt"));
}

#[test]
fn an_approval_does_not_cover_removals_it_did_not_list() {
    let fx = mirror_then_delete(40, 10);
    let Err(PassError::DeletionGuard { removals, .. }) =
        run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none())
    else {
        panic!("expected the Deletion Guard")
    };
    fx.remove_local("f0039.txt");

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::removals(removals));

    assert!(matches!(result, Err(PassError::DeletionGuard { .. })), "{result:?}");
}

#[test]
fn an_emptied_synced_root_is_mirrored_once_the_user_approves_it() {
    let fx = Fixture::new();
    fx.write_local("a.txt", "a");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    fx.remove_local("a.txt");

    let report = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::empty_root()).unwrap();

    assert_eq!(report.removed, vec!["a.txt".to_string()]);
}

#[test]
fn approving_an_empty_root_does_not_bypass_a_missing_root() {
    let fx = Fixture::new();
    fx.write_local("a.txt", "a");
    run_pass(&fx.synced_root, &fx.provider_folder, &Approval::none()).unwrap();
    std::fs::remove_dir_all(&fx.synced_root).unwrap();

    let result = run_pass(&fx.synced_root, &fx.provider_folder, &Approval::empty_root());

    assert!(matches!(result, Err(PassError::RootMissing)), "{result:?}");
}
