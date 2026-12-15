//! Rust port of `source/blender/makesdna/CMakeLists.txt`.
//!
//! The original is a 10-line CMake fragment: it propagates the
//! `WITH_FREESTYLE` compile definition when Freestyle support is enabled
//! and recurses into the `intern` and `tests` subdirectories. There is no
//! library target here; the actual makesdna target is defined under
//! `intern`. This port records that build structure as data so the Rust
//! tree can mirror it.

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/CMakeLists.txt";
pub const ORIGINAL_LINES: usize = 10;
pub const STATUS: &str = "written";

/// Subdirectories the original recurses into, in order.
pub const SUBDIRECTORIES: [&str; 2] = ["intern", "tests"];

/// Compile definition added when the corresponding build option is on.
pub const FREESTYLE_DEFINE: &str = "WITH_FREESTYLE";

/// Build options this fragment reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MakesdnaBuildOptions {
    /// Mirrors the CMake `WITH_FREESTYLE` option.
    pub with_freestyle: bool,
}

impl MakesdnaBuildOptions {
    /// Definitions the original would add for these options.
    pub fn compile_definitions(&self) -> Vec<&'static str> {
        if self.with_freestyle {
            vec![FREESTYLE_DEFINE]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdirectories_match_original() {
        assert_eq!(SUBDIRECTORIES, ["intern", "tests"]);
    }

    #[test]
    fn freestyle_define_only_when_enabled() {
        let off = MakesdnaBuildOptions::default();
        assert!(off.compile_definitions().is_empty());
        let on = MakesdnaBuildOptions { with_freestyle: true };
        assert_eq!(on.compile_definitions(), vec!["WITH_FREESTYLE"]);
    }
}
