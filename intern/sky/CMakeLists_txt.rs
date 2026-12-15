//! Port of upstream Blender file `intern/sky/CMakeLists.txt`.
//!
//! Build description for the `bf_intern_sky` static library: the Nishita
//! single/multiple-scattering sky model plus the Hosek-Wilkie sky model,
//! optionally parallelised with TBB. Expressed here as data constants.

pub const ORIGINAL_PATH: &str = "intern/sky/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

/// SPDX license of the original file.
pub const LICENSE: &str = "GPL-2.0-or-later";

/// CMake target created by `blender_add_lib`.
pub const TARGET: &str = "bf_intern_sky";

/// Public include directories (`INC`).
pub const INCLUDE_DIRS: &[&str] = &["include"];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// Sources and headers compiled into the library (`SRC`).
pub const SOURCES: &[&str] = &[
    "source/sky_single_scattering.cpp",
    "source/sky_multiple_scattering.cpp",
    "source/sky_hosek.cpp",
    "source/sky_hosek_data.h",
    "include/sky_hosek.h",
    "include/sky_nishita.h",
    "source/sky_math.h",
];

/// Linked libraries (`LIB`): TBB is optional and only used for the
/// row-parallel texture precomputation loops.
pub const LIBRARIES: &[&str] = &["PRIVATE bf::dependencies::optional::tbb"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_shape() {
        assert_eq!(TARGET, "bf_intern_sky");
        assert_eq!(SOURCES.len(), 7);
        assert!(SYSTEM_INCLUDE_DIRS.is_empty());
        assert!(SOURCES.contains(&"source/sky_math.h"));
    }
}
