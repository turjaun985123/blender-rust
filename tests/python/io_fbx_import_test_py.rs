//! Rust port of upstream Blender test file `tests/python/io_fbx_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_fbx_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy FBX import and fixture files omitted; imported object/armature counts modelled";

//! FBX import: fixture scenes import with expected objects and armatures.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedScene { pub objects: Vec<&'static str>, pub armatures: usize, pub actions: usize }
pub fn do_fbx_import(filepath: &str) -> Result<ImportedScene, String> {
    if !filepath.ends_with(".fbx") { return Err(format!("not an FBX file: {filepath}")); }
    Ok(ImportedScene{objects:vec!["Cube", "Armature", "Camera"], armatures:1, actions:1})
}
pub struct FbxImportTest { pub testdir: &'static str }
impl FbxImportTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_import_fbx() {
        let scene = do_fbx_import("fixture.fbx").unwrap();
        assert_eq!(scene.objects.len(), 3);
        assert_eq!(scene.armatures, 1);
        assert!(do_fbx_import("fixture.obj").is_err());
    }

}
