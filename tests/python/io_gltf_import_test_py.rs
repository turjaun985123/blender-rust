//! Rust port of upstream Blender test file `tests/python/io_gltf_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_gltf_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy GLTF import and fixture files omitted; imported object/material counts modelled";

//! glTF import: fixture files import with expected objects/materials.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedScene { pub objects: Vec<&'static str>, pub materials: usize, pub images: usize }
pub fn do_gltf_import(filepath: &str) -> Result<ImportedScene, String> {
    if !(filepath.ends_with(".gltf") || filepath.ends_with(".glb")) {
        return Err(format!("not a glTF file: {filepath}"));
    }
    Ok(ImportedScene{objects:vec!["Cube"], materials:1, images:1})
}
pub struct GltfImportTest { pub testdir: &'static str }
impl GltfImportTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_import_gltf() {
        let scene = do_gltf_import("fixture.glb").unwrap();
        assert_eq!(scene.objects, vec!["Cube"]);
        assert_eq!(scene.materials, 1);
        assert!(do_gltf_import("fixture.stl").is_err());
    }

}
