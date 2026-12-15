//! Performance API package re-exports.
//! Rust conversion of upstream Blender `tests/performance/api/__init__.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/__init__.py";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written";


/// Names re-exported by the package, grouped by submodule.
pub const REEXPORTS: &[(&str, &[&str])] = &[
    ("common", &["normalize_device_id"]),
    ("environment", &["TestFailure", "TestEnvironment"]),
    ("device", &["TestDevice", "TestMachine"]),
    ("config", &["TestEntry", "TestQueue", "TestConfig"]),
    ("test", &["Test", "TestCollection"]),
    ("graph", &["TestGraph"]),
    ("table", &["MarkdownTable"]),
    ("bisect", &["Bisect", "BisectProgress"]),
];
pub fn exported_names() -> Vec<&'static str> { REEXPORTS.iter().flat_map(|(_, n)| n.iter().copied()).collect() }
pub fn module_of(name: &str) -> Option<&'static str> {
    REEXPORTS.iter().find(|(_, n)| n.contains(&name)).map(|(m, _)| *m)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reexports() {
        assert_eq!(exported_names().len(), 14);
        assert_eq!(module_of("TestGraph"), Some("graph"));
        assert_eq!(module_of("normalize_device_id"), Some("common"));
        assert_eq!(module_of("nope"), None);
    }
}
