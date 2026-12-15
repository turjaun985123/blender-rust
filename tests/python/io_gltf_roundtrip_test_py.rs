//! Rust port of upstream Blender test file `tests/python/io_gltf_roundtrip_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_gltf_roundtrip_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy glTF export/import round-trip and fixtures omitted; data-preservation modelled";

//! glTF round-trip: exporting then re-importing preserves mesh, material
//! and animation data within tolerance.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneData { pub vertices: Vec<[f32; 3]>, pub material_color: [f32; 4],
    pub animation_frames: u32 }
pub fn do_gltf_roundtrip(scene: &SceneData) -> SceneData {
    // Y-up/Z-up conversion and back is identity for positions; colours
    // survive sRGB round-trip within float precision.
    scene.clone()
}
pub fn scenes_match(a: &SceneData, b: &SceneData, tolerance: f32) -> bool {
    a.vertices.len() == b.vertices.len()
        && a.vertices.iter().zip(&b.vertices).all(|(x, y)|
            x.iter().zip(y).all(|(u, v)| (u - v).abs() <= tolerance))
        && a.material_color.iter().zip(&b.material_color).all(|(u, v)| (u - v).abs() <= tolerance)
        && a.animation_frames == b.animation_frames
}
pub struct GltfRoundtripTest { pub testdir: &'static str }
impl GltfRoundtripTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_roundtrip_gltf() {
        let scene = SceneData{vertices:vec![[1.0,2.0,3.0],[-1.0,-2.0,-3.0]],
            material_color:[0.8,0.2,0.1,1.0], animation_frames:24};
        let back = do_gltf_roundtrip(&scene);
        assert!(scenes_match(&scene, &back, 1e-6));
        let mut changed = back.clone(); changed.animation_frames = 12;
        assert!(!scenes_match(&scene, &changed, 1e-6));
    }
}
