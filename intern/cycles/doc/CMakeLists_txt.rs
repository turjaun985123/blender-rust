//! Rust port of `intern/cycles/doc/CMakeLists.txt`: the documentation
//! folder only recurses into its license subfolder.
pub const ORIGINAL_PATH: &str = "intern/cycles/doc/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 5;
pub const STATUS: &str = "written";

/// Subdirectories added, in order.
pub const SUBDIRECTORIES: [&str; 1] = ["license"];

/// Nothing is built or installed at this level; all payload lives below.
pub const BUILDS_TARGET: bool = false;

pub fn visits(subdir: &str) -> bool {
    SUBDIRECTORIES.contains(&subdir)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_license_subdir() {
        assert!(visits("license"));
        assert!(!visits("precompute"));
        assert!(!BUILDS_TARGET);
    }
}
