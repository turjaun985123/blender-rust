//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_armature.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_armature.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: ufbx scene, mapping and params replaced by stand-in records (see fbx_import_armature.cc)";

/// `import_armatures(bmain, fbx, mapping, params)` is defined in
/// fbx_import_armature.cc.
pub trait FbxImportArmatures {
    fn import_armatures(&mut self);
}
