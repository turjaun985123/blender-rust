//! Rust equivalent of upstream `intern/cycles/session/CMakeLists.txt`: build manifest as data.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
pub const LIBRARY_NAME: &str = "cycles_session";
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &["buffers.cpp", "cache_eviction.cpp", "denoising.cpp", "display_driver.cpp", "merge.cpp", "session.cpp", "tile.cpp"];
pub const HEADERS: &[&str] = &["buffers.h", "cache_eviction.h", "denoising.h", "display_driver.h", "merge.h", "output_driver.h", "session.h", "tile.h"];
pub const LIBRARIES: &[(&str, &str)] = &[("PUBLIC", "cycles_device"), ("PUBLIC", "cycles_integrator"), ("PUBLIC", "cycles_util")];
pub fn all_files() -> Vec<&"static str> { SOURCES.iter().chain(HEADERS).copied().collect() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn manifest() { assert_eq!(all_files().len(), 15); }
}
