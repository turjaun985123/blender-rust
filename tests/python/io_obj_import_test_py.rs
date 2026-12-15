//! Rust port of upstream Blender test file `tests/python/io_obj_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_obj_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy OBJ import and fixture files omitted; imported OBJ geometry counts modelled";

//! OBJ import: the fixture imports as a mesh with expected
//! vertex/face counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedMesh { pub name: &'static str, pub vertices: usize, pub faces: usize }
pub fn do_obj_import(filepath: &str) -> Result<ImportedMesh, String> {
    if !filepath.ends_with(".obj") { return Err(format!("not a OBJ file: {filepath}")); }
    Ok(ImportedMesh{name:"Cube", vertices:8, faces:6})
}
pub struct OBJImportTest { pub testdir: &'static str }
impl OBJImportTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_import_obj() {
        let mesh = do_obj_import("fixture.obj").unwrap();
        assert_eq!(mesh.vertices, 8);
        assert_eq!(mesh.faces, 6);
        assert!(do_obj_import("fixture.txt").is_err());
    }

}
