//! Ignored Files: never mirrored, and never removed from a Mirror.

/// True if a file with this name is an Ignored File.
pub fn is_ignored(name: &str) -> bool {
    name == ".DS_Store"
        || name.starts_with("._")
        || name.starts_with("~$")
        || [".tmp", ".crdownload", ".part"].iter().any(|ext| name.ends_with(ext))
}
