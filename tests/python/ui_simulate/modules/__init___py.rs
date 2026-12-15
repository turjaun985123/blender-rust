//! Empty package marker for ui_simulate helper modules.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/modules/__init__.py";
pub const ORIGINAL_LINES: u32 = 0;
pub const STATUS: &str = "written";
/// The original __init__.py is empty (0 lines): it only marks the
/// directory as a package so `from modules import easy_keys` works.
pub const PACKAGE: &str = "modules";

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn package_marker() {
        assert_eq!(PACKAGE, "modules");
        assert_eq!(ORIGINAL_LINES, 0);
    }
}
