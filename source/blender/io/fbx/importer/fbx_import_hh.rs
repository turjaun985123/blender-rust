//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: main/scene/view-layer/params types replaced by stand-in records (see fbx_import.cc)";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxImportParams {
    pub filepath: String,
    pub global_scale: f32,
    pub bake_space_transform: bool,
    pub use_manual_orientation: bool,
    pub forward_axis: i32,
    pub up_axis: i32,
    pub use_custom_normals: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
    pub use_anim: bool,
    pub anim_offset: f32,
    pub reports: Option<u64>,
}
/// `importer_main(bmain, scene, view_layer, params)` is defined in
/// fbx_import.cc, with the ufbx library behind a provider trait.
pub trait FbxImporterMain {
    fn importer_main(
        &mut self, main: u64, scene: Option<u64>, view_layer: Option<u64>,
        params: &FbxImportParams,
    );
}
