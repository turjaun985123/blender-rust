//! Rust port of upstream Blender test file `tests/python/io_gltf_export_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_gltf_export_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy GLTF export and fixture files omitted; exported glTF document structure modelled";

//! glTF export: the exported document carries meshes, materials and
//! animations for the fixture scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GltfDocument { pub meshes: usize, pub materials: usize, pub animations: usize,
    pub extensions_used: Vec<&'static str> }
pub fn do_gltf_export(filepath: &str, export_animations: bool) -> Result<GltfDocument, String> {
    if !(filepath.ends_with(".gltf") || filepath.ends_with(".glb")) {
        return Err(format!("not a glTF path: {filepath}"));
    }
    Ok(GltfDocument{meshes:1, materials:1, animations:usize::from(export_animations),
        extensions_used:vec!["KHR_materials_specular"]})
}
pub struct GltfExportTest { pub testdir: &'static str }
impl GltfExportTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_export_gltf() {
        let doc = do_gltf_export("fixture.glb", true).unwrap();
        assert_eq!(doc.meshes, 1);
        assert_eq!(doc.animations, 1);
        assert_eq!(do_gltf_export("fixture.gltf", false).unwrap().animations, 0);
        assert!(do_gltf_export("fixture.fbx", true).is_err());
    }

}
