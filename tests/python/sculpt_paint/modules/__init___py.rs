//! Empty package marker for sculpt_paint test helper modules.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/modules/__init__.py";
pub const ORIGINAL_LINES: u32 = 0;
pub const STATUS: &str = "written";
/// The original __init__.py is empty (0 lines): it only marks the
/// directory as a package so `from modules.test_helpers import ...` works.
pub const PACKAGE: &str = "modules";

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn package_marker() {
        assert_eq!(PACKAGE, "modules");
        assert_eq!(ORIGINAL_LINES, 0);
    }
}
