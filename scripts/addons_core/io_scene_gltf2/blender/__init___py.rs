//! Rust port of `scripts/addons_core/io_scene_gltf2/blender/__init__.py`.
//! The original is a license header only (no code).

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/__init__.py";
pub const ORIGINAL_LINES: u32 = 3;
pub const STATUS: &str = "written";

pub const PACKAGE: &str = "io_scene_gltf2.blender";
pub const SUBPACKAGES: &[&str] = &["com", "exp", "imp"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn package_layout() {
        assert_eq!(PACKAGE, "io_scene_gltf2.blender");
        assert!(SUBPACKAGES.contains(&"com"));
    }
}
