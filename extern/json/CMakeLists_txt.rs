//! Rust representation of `extern/json/CMakeLists.txt`.
//! Build-file license: GPL-2.0-or-later (2026 Blender Foundation).
//! Header-only INTERFACE library (nlohmann/json include tree) as data.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "extern/json/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "extern_json";
pub const ALIAS: &str = "bf::extern::json";
pub const INTERFACE_INCLUDE_DIRS: &[&str] = &["include"];
/// SYSTEM interface includes: consumers get no warnings from these headers.
pub const SYSTEM_INTERFACE: bool = true;
pub const IS_INTERFACE_LIBRARY: bool = true;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InterfaceLibrary {
    pub name: &'static str,
    pub alias: &'static str,
    pub include_dirs: &'static [&'static str],
    pub system: bool,
}
pub const LIBRARY: InterfaceLibrary = InterfaceLibrary {
    name: LIBRARY_NAME,
    alias: ALIAS,
    include_dirs: INTERFACE_INCLUDE_DIRS,
    system: SYSTEM_INTERFACE,
};
impl InterfaceLibrary {
    pub fn cmake_lines(&self) -> [String; 3] {
        [
            format!("add_library({} INTERFACE)", self.name),
            format!(
                "target_include_directories({} SYSTEM INTERFACE \"{}\")",
                self.name, self.include_dirs[0]
            ),
            format!("add_library({} ALIAS {})", self.alias, self.name),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decl() {
        assert_eq!(LIBRARY.alias, "bf::extern::json");
        assert!(LIBRARY.system);
        assert_eq!(LIBRARY.cmake_lines()[0], "add_library(extern_json INTERFACE)");
    }
}
