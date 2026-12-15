//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_build_config_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (build-config constants from `cfg`)
//! below the header consts. Upstream `static_assert`s become const assertions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_build_config_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub const ARCH_CPU_31_BITS: bool = false;
pub const ARCH_CPU_32_BITS: bool = cfg!(target_pointer_width = "32");
pub const ARCH_CPU_64_BITS: bool = cfg!(target_pointer_width = "64");
pub const ARCH_CPU_128_BITS: bool = cfg!(target_pointer_width = "128");
pub const ARCH_CPU_LITTLE_ENDIAN: bool = cfg!(target_endian = "little");
pub const ARCH_CPU_BIG_ENDIAN: bool = cfg!(target_endian = "big");

#[cfg(test)]
mod tests {
    use super::*;

    // Some basic tests to ensure simple code compiles, and that there are no
    // obvious mistakes in the build_config implementation.
    #[test]
    fn basic() {
        const _: () =
            assert!(ARCH_CPU_31_BITS || ARCH_CPU_32_BITS || ARCH_CPU_64_BITS || ARCH_CPU_128_BITS);
    }

    #[test]
    fn endian() {
        const _: () = assert!(ARCH_CPU_LITTLE_ENDIAN || ARCH_CPU_BIG_ENDIAN);

        // Verify the build_config is aligned with the CMake configuration.
        #[cfg(target_endian = "big")]
        {
            const _: () = assert!(ARCH_CPU_BIG_ENDIAN);
            const _: () = assert!(!ARCH_CPU_LITTLE_ENDIAN);
            // Blender does not build on big endian systems.
            const _: () = assert!(false, "Blender does not build on big endian systems");
        }
        #[cfg(target_endian = "little")]
        {
            const _: () = assert!(!ARCH_CPU_BIG_ENDIAN);
            const _: () = assert!(ARCH_CPU_LITTLE_ENDIAN);
        }
    }
}
