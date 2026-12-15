//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_material.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_material.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: ufbx scene, mapping and params replaced by stand-in records (see fbx_import_material.cc)";

/// `import_materials(bmain, fbx, mapping, params, base_dir)` is
/// defined in fbx_import_material.cc.
pub trait FbxImportMaterials {
    fn import_materials(&mut self, base_dir: &str);
}
