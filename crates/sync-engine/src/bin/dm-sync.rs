//! Dev command: run one Sync Pass from a Synced Root into a Provider Folder.
//!
//! Usage: dm-sync <synced-root> <provider-folder> [--approve]
//!
//! `--approve` re-runs a pass blocked by the Deletion Guard with those
//! removals approved.

use std::path::PathBuf;
use std::process::ExitCode;

use sync_engine::{run_pass, Approval, PassError};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let [synced_root, provider_folder] = paths.as_slice() else {
        eprintln!("usage: dm-sync <synced-root> <provider-folder> [--approve]");
        return ExitCode::from(2);
    };
    let (synced_root, provider_folder) = (PathBuf::from(synced_root), PathBuf::from(provider_folder));
    let approve = args.iter().any(|a| a == "--approve");

    let mut result = run_pass(&synced_root, &provider_folder, &Approval::none());
    if let (true, Err(PassError::DeletionGuard { removals, .. })) = (approve, &result) {
        result = run_pass(&synced_root, &provider_folder, &Approval::removals(removals.clone()));
    }
    match result {
        Ok(report) => {
            for p in &report.copied {
                println!("copied   {p}");
            }
            for p in &report.removed {
                println!("removed  {p}");
            }
            for s in &report.skipped {
                println!("skipped  {} ({})", s.path, s.reason.explain());
            }
            for f in &report.failures {
                println!("failed   {} ({}{})", f.path, f.message, if f.transient { ", will retry" } else { "" });
            }
            println!(
                "{} copied, {} removed, {} failed",
                report.copied.len(),
                report.removed.len(),
                report.failures.len()
            );
            ExitCode::SUCCESS
        }
        Err(PassError::DeletionGuard { removals, mirror_files }) => {
            eprintln!(
                "Deletion Guard: this pass would remove {} of {mirror_files} files. Re-run with --approve to go ahead.",
                removals.len()
            );
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("pass blocked: {e:?}");
            ExitCode::FAILURE
        }
    }
}
