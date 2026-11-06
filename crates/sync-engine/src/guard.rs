//! The Deletion Guard: big removals from a Mirror need the user's approval.

/// More removals than this always need approval.
pub const MAX_UNAPPROVED_REMOVALS: usize = 50;
/// At or above this many removals, the share of the Mirror matters too.
pub const SHARE_FLOOR: usize = 10;
/// Share of the Mirror's files (in percent) above which removals need approval.
pub const MAX_UNAPPROVED_SHARE_PERCENT: usize = 20;

/// True if removing `removals` files from a Mirror holding `mirror_files`
/// files needs the user's approval.
pub fn needs_approval(removals: usize, mirror_files: usize) -> bool {
    removals > MAX_UNAPPROVED_REMOVALS
        || (removals >= SHARE_FLOOR && removals * 100 > mirror_files * MAX_UNAPPROVED_SHARE_PERCENT)
}
