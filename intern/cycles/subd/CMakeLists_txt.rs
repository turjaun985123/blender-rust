//! Rust equivalent of upstream `intern/cycles/subd/CMakeLists.txt`: build manifest as data.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "cycles_subd";
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["dice.cpp", "interpolation.cpp", "osd.cpp", "patch.cpp", "split.cpp"];
pub const HEADERS: &[&str] = &["dice.h", "interpolation.h", "osd.h", "patch.h", "split.h", "subpatch.h"];
pub const LIBRARIES: &[(&str, &str)] = &[("PUBLIC", "cycles_scene"), ("PRIVATE", "bf::dependencies::openimageio"), ("PUBLIC", "bf::dependencies::optional::opensubdiv")];
pub fn all_files() -> Vec<&"static str> { SOURCES.iter().chain(HEADERS).copied().collect() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn manifest() { assert_eq!(all_files().len(), 11); }
}
