//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_mesh.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_mesh.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: ufbx scene, mapping and params replaced by stand-in records (see fbx_import_mesh.cc)";

/// `import_meshes(bmain, fbx, mapping, params)` and
/// `setup_skinned_mesh_parenting(mapping)` are defined in
/// fbx_import_mesh.cc.
pub trait FbxImportMeshes {
    fn import_meshes(&mut self);
    fn setup_skinned_mesh_parenting(&mut self);
}
