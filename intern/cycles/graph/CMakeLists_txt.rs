//! Rust port of `intern/cycles/graph/CMakeLists.txt`: build description
//! for the `cycles_graph` static library (node graph core).
pub const ORIGINAL_PATH: &str = "intern/cycles/graph/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "cycles_graph";
/// Include directories relative to this folder (parent = cycles root).
pub const INCLUDE_DIRS: [&str; 1] = [".."];
/// No system include directories are added.
pub const SYSTEM_INCLUDE_DIRS: [&str; 0] = [];

pub const SOURCES: [&str; 3] = ["node.cpp", "node_type.cpp", "node_xml.cpp"];
pub const HEADERS: [&str; 4] = ["node.h", "node_enum.h", "node_type.h", "node_xml.h"];

/// One linked library with its CMake visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkedLib {
    pub name: &'static str,
    pub visibility: &'static str,
}

pub const LIBRARIES: [LinkedLib; 2] = [
    LinkedLib { name: "cycles_util", visibility: "PUBLIC" },
    LinkedLib { name: "bf::dependencies::optional::pugixml", visibility: "PUBLIC" },
];

/// Every file the target compiles or exposes, sources first.
pub fn target_files() -> Vec<&'static str> {
    SOURCES.iter().chain(HEADERS.iter()).copied().collect()
}

pub fn links_publicly(name: &str) -> bool {
    LIBRARIES.iter().any(|l| l.name == name && l.visibility == "PUBLIC")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_shape() {
        assert_eq!(target_files().len(), 7);
        assert!(links_publicly("cycles_util"));
        assert!(!links_publicly("cycles_kernel"));
    }
}
