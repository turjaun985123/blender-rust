//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_anim.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_anim.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: ufbx scene and element mapping replaced by stand-in records (see fbx_import_anim.cc)";

/// `import_animations(bmain, fbx, mapping, fps, anim_offset)` is
/// defined in fbx_import_anim.cc.
pub trait FbxImportAnimations {
    fn import_animations(&mut self, fps: f64, anim_offset: f32);
}
