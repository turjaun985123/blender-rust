//! Rust mirror of upstream `blender_project_config.h` (commit 7d892b4e).
//!
//! The upstream header is only a forward declaration of `Main` inside the
//! `blender` namespace (plus `<string>`); the actual project-config API is
//! declared in `BKE_blender_project.hh` and implemented in
//! `blender_project_config.cc`. This file therefore only provides the opaque
//! `Main` marker type that config code refers to.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_project_config.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 16;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Opaque stand-in for Blender's `Main` data-base struct.
///
/// Upstream this is merely forward-declared here; the full definition lives
/// in the DNA/Main headers. Only the fields the project-config code needs to
/// reason about are modelled: whether the loaded file belongs to a project
/// and the blend-file path used to locate that project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main {
    /// Mirrors `Main::is_part_of_project`.
    pub is_part_of_project: bool,
    /// Mirrors `Main::filepath` (empty for unsaved files).
    pub filepath: String,
}

impl Main {
    pub fn new(filepath: impl Into<String>) -> Self {
        Self {
            is_part_of_project: false,
            filepath: filepath.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_defaults() {
        let main = Main::new("/tmp/scene.blend");
        assert!(!main.is_part_of_project);
        assert_eq!(main.filepath, "/tmp/scene.blend");
        assert_eq!(Main::default().filepath, "");
    }
}
