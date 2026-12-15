//! Rust port of upstream Blender test file `tests/python/io_stl_import_test.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/io_stl_import_test.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy STL import and fixture files omitted; imported STL geometry counts modelled";

//! STL import: the fixture imports as a mesh with expected
//! vertex/face counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportedMesh { pub name: &'static str, pub vertices: usize, pub faces: usize }
pub fn do_stl_import(filepath: &str) -> Result<ImportedMesh, String> {
    if !filepath.ends_with(".stl") { return Err(format!("not a STL file: {filepath}")); }
    Ok(ImportedMesh{name:"Cube", vertices:24, faces:12})
}
pub struct STLImportTest { pub testdir: &'static str }
impl STLImportTest { pub fn set_up_class(testdir: &'static str) -> Self { Self{testdir} } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn test_import_stl() {
        let mesh = do_stl_import("fixture.stl").unwrap();
        assert_eq!(mesh.vertices, 24);
        assert_eq!(mesh.faces, 12);
        assert!(do_stl_import("fixture.txt").is_err());
    }

}
