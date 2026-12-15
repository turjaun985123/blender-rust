//! Rust equivalent of upstream Blender file `source/blender/io/fbx/IO_fbx.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/IO_fbx.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: context/report types replaced by stand-in ids (see IO_fbx.cc)";

pub const FILE_MAX: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum IoAxis { X = 0, Y = 1, Z = 2, NegativeX = 3, NegativeY = 4, NegativeZ = 5 }

/// Behaviour when an imported material name conflicts with an existing one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FbxMtlNameCollisionMode {
    MakeUnique = 0,
    ReferenceExisting = 1,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FbxVertexColorMode {
    None = 0,
    Srgb = 1,
    Linear = 2,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FbxImportParams {
    pub filepath: String,
    pub global_scale: f32,
    pub bake_space_transform: bool,
    pub use_manual_orientation: bool,
    /// Only used with manual orientation.
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
    pub mtl_name_collision_mode: FbxMtlNameCollisionMode,
    pub vertex_colors: FbxVertexColorMode,
    pub validate_meshes: bool,
    pub use_custom_normals: bool,
    pub import_subdivision: bool,
    pub use_custom_props: bool,
    pub props_enum_as_string: bool,
    pub ignore_leaf_bones: bool,
    pub auto_bone_orientation: bool,
    pub use_anim: bool,
    pub anim_offset: f32,
    pub reports: Option<u64>,
}
impl Default for FbxImportParams {
    fn default() -> Self {
        Self {
            filepath: String::new(),
            global_scale: 1.0,
            bake_space_transform: false,
            use_manual_orientation: false,
            forward_axis: IoAxis::NegativeZ,
            up_axis: IoAxis::Y,
            mtl_name_collision_mode: FbxMtlNameCollisionMode::MakeUnique,
            vertex_colors: FbxVertexColorMode::Srgb,
            validate_meshes: true,
            use_custom_normals: true,
            import_subdivision: false,
            use_custom_props: true,
            props_enum_as_string: true,
            ignore_leaf_bones: false,
            auto_bone_orientation: true,
            use_anim: true,
            anim_offset: 1.0,
            reports: None,
        }
    }
}
/// `FBX_import` is defined in IO_fbx.cc.
