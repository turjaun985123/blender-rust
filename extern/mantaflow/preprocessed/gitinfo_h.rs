//! MantaFlow build revision stamp (`gitinfo.h`).
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/gitinfo.h";
pub const ORIGINAL_LINES: u32 = 3;
pub const STATUS: &str = "written";
/// Upstream `MANTA_GIT_VERSION` macro value.
pub const MANTA_GIT_VERSION: &str = "commit d5d9a6c28daa8f21426d7a285f48639c0d8fd13f";
/// Bare revision hash without the `commit ` prefix.
pub fn git_revision() -> &'static str {
    MANTA_GIT_VERSION.strip_prefix("commit ").unwrap_or(MANTA_GIT_VERSION)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revision_is_hash() {
        assert_eq!(git_revision().len(), 40);
        assert!(git_revision().chars().all(|c| c.is_ascii_hexdigit()));
    }
}
