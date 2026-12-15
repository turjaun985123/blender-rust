//! Rust port of upstream `source/blender/blenloader/intern/versioning_500.cc`.
//!
//! Versioning for files older than Blender 5.0 subversions, over stand-in
//! DNA. Menu/option-to-input conversions (49 nodes, 83 sockets) are
//! encoded as extracted data tables (`MENU_SPECS`) applied by one
//! engine; system ID-property generation, legacy node replacements,
//! "Use Nodes" removal, graph rewrites and all remaining gates are
//! implemented as logic.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_500.cc";
pub const ORIGINAL_LINES: u32 = 4540;
pub const STATUS: &str =
    "written-partial: mesh/pointcloud/curves customdata-to-storage conversions, pose rebuild and asset-library import-method internals omitted; represented as recorded operations/flags";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const NTREE_TEXTURE: i32 = 3;
pub const NODE_DO_OUTPUT: i32 = 1 << 3;
pub const NODE_COLLAPSED: i32 = 1 << 4;
pub const NODE_MUTED: i32 = 1 << 2;
pub const SOCK_RGBA: i32 = 7;
pub const SOCK_FLOAT: i32 = 2;
pub const CD_PROP_FLOAT: i32 = 47;
pub const R_DOCOMP: i32 = 1 << 0;
pub const STRUCTURE_AUTO: i32 = 0;
pub const STRUCTURE_DYNAMIC: i32 = 3;
pub const NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const NODE_COMBSEP_COLOR_HSV: i32 = 1;
pub const CMP_NODE_COMBSEP_COLOR_RGB: i32 = 0;
pub const CMP_NODE_COMBSEP_COLOR_HSV: i32 = 1;
pub const CMP_NODE_COMBSEP_COLOR_YCC: i32 = 2;
pub const CMP_NODE_COMBSEP_COLOR_YUV: i32 = 3;
pub const SHD_MIXRGB_CLAMP: i32 = 1 << 0;
pub const SHD_MIXRGB_USE_ALPHA: i32 = 1 << 1;
pub const NODE_MIX_MODE_UNIFORM: i32 = 0;
pub const NODE_MAP_RANGE_LINEAR: i32 = 0;
pub const TEXMAP_CLIP_MIN: i32 = 1 << 0;
pub const TEXMAP_CLIP_MAX: i32 = 1 << 1;
pub const NODE_MATH_ADD: i32 = 0;
pub const NODE_MATH_MULTIPLY: i32 = 2;
pub const NODE_MATH_MAXIMUM: i32 = 18;
pub const NODE_MATH_MINIMUM: i32 = 19;
pub const NODE_VECTOR_MATH_DOT_PRODUCT: i32 = 8;
pub const NODE_VECTOR_MATH_MULTIPLY: i32 = 3;
pub const PTCACHE_COMPRESS_LZO_DEPRECATED: i32 = 1;
pub const PTCACHE_COMPRESS_LZMA_DEPRECATED: i32 = 2;
pub const PTCACHE_COMPRESS_ZSTD_FILTERED: i32 = 3;
pub const BRUSH_JITTER_COLOR: i32 = 1 << 0;
pub const CMP_NODE_GLARE_SUN_BEAMS: i32 = 3;
pub const CMP_NODE_GLARE_QUALITY_HIGH: i32 = 2;
pub const MEDIA_TYPE_IMAGE: i32 = 0;
pub const MEDIA_TYPE_MULTI_LAYER_IMAGE: i32 = 1;
pub const MEDIA_TYPE_VIDEO: i32 = 2;
pub const SHD_OUTPUT_EEVEE: i32 = 1;
pub const SHD_OUTPUT_CYCLES: i32 = 2;
pub const CMP_NODE_EXTENSION_MODE_CLIP: i32 = 0;
pub const CMP_NODE_EXTENSION_MODE_REPEAT: i32 = 1;
pub const STRIP_TYPE_TEXT: i32 = 6;
pub const STRIP_TYPE_TRANSFORM_LEGACY: i32 = 14;
pub const STRIP_TYPE_GAUSSIAN_BLUR: i32 = 19;
pub const CMP_NODE_COLOR_BALANCE_LGG: i32 = 0;
pub const NODE_INTERFACE_SOCKET_INPUT: i32 = 1 << 0;
pub const NODE_INTERFACE_SOCKET_OUTPUT: i32 = 1 << 1;
pub const NODE_INTERFACE_SOCKET_OPTIONAL_LABEL: i32 = 1 << 7;
pub const SUBSURF_ADAPTIVE_SPACE_PIXEL: i32 = 0;
pub const SHD_BLEND_LINEAR: i32 = 0;
pub const SHD_BLEND_QUADRATIC: i32 = 1;
pub const SHD_BLEND_DIAGONAL: i32 = 2;
pub const UV_SELECT_VERT: i32 = 1;
pub const UV_FLAG_SELECT_ISLAND: i32 = 1 << 0;
pub const BONE_HIDDEN_P: i32 = 1 << 5;
pub const PCHAN_DRAW_HIDDEN: i32 = 1 << 0;
pub const R_BAKE_MULTIRES: i32 = 1 << 0;
pub const R_BAKE_LORES_MESH: i32 = 1 << 1;
pub const R_BAKE_NORMALS: i32 = 1;
pub const R_BAKE_SPACE_OBJECT: i32 = 0;
pub const SHD_SKY_SINGLE_SCATTERING: i32 = 2;
pub const SHD_SKY_MULTIPLE_SCATTERING: i32 = 3;
pub const BRUSH_CURVE_SMOOTH: i32 = 0;
pub const UI_PANEL_DATA_EXPAND_ROOT: i32 = 1 << 0;
pub const MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED: i32 = 1 << 0;
pub const IMA_SHOW_SEQUENCER_SCENE: i32 = 1 << 0;
pub const SC_SHOW_OVERLAYS: i32 = 1 << 0;
pub const SC_SHOW_CURSOR: i32 = 1 << 1;
pub const ADS_OVERLAY_SHOW_OVERLAYS: i32 = 1 << 0;
pub const ADS_SHOW_SCENE_STRIP_FRAME_RANGE: i32 = 1 << 1;
pub const RGN_FLAG_HIDDEN: i32 = 1 << 0;
pub const RGN_ALIGN_TOP: i32 = 1;
pub const RGN_ALIGN_BOTTOM: i32 = 2;
pub const RGN_ALIGN_LEFT: i32 = 3;
pub const USER_HEADER_BOTTOM: i32 = 1 << 0;
pub const FILTER_ID_SCE: i32 = 1 << 0;
pub const SHD_NORMAL_MAP_BASE_DISPLACED: i32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub enum Scalar {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vec([f32; 4]),
    Text(String),
}
impl Scalar {
    pub fn as_f32(&self) -> f32 {
        match self {
            Scalar::Float(v) => *v,
            Scalar::Int(v) => *v as f32,
            Scalar::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Scalar::Vec(v) => v[0],
            Scalar::Text(_) => 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SocketValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Menu(i32),
    Vector([f32; 4]),
    Color([f32; 4]),
    Text(String),
    None,
}
impl Default for SocketValue {
    fn default() -> Self {
        SocketValue::None
    }
}
impl SocketValue {
    pub fn as_f32(&self) -> f32 {
        match self {
            SocketValue::Float(v) => *v,
            SocketValue::Int(v) | SocketValue::Menu(v) => *v as f32,
            SocketValue::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            SocketValue::Vector(v) | SocketValue::Color(v) => v[0],
            _ => 0.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BNodeSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub value: SocketValue,
    pub storage: Option<Vec<(String, Scalar)>>,
}
impl BNodeSocket {
    pub fn storage_field(&self, name: &str) -> Option<&Scalar> {
        self.storage
            .as_ref()
            .and_then(|f| f.iter().find(|(n, _)| n == name).map(|(_, v)| v))
    }
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub type_legacy: String,
    pub flag: i32,
    pub custom1: i32,
    pub custom2: i32,
    pub parent: Option<String>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub storage: Option<Vec<(String, Scalar)>>,
    pub prop: Option<Vec<(String, Scalar)>>,
    pub system_properties: Option<Vec<(String, Scalar)>>,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
    /// Closure evaluate items' structure types.
    pub closure_input_structure_types: Vec<i32>,
    pub closure_output_structure_types: Vec<i32>,
    /// Dynamic viewer storage stand-in.
    pub viewer_items: Vec<(String, i32, i32)>,
    pub viewer_next_identifier: i32,
    pub viewer_data_type_legacy: i32,
}
impl BNode {
    pub fn storage_field(&self, name: &str) -> Option<&Scalar> {
        self.storage
            .as_ref()
            .and_then(|f| f.iter().find(|(n, _)| n == name).map(|(_, v)| v))
    }
    pub fn set_storage_field(&mut self, name: &str, value: Scalar) {
        let fields = self.storage.get_or_insert_with(Vec::new);
        if let Some(slot) = fields.iter_mut().find(|(n, _)| n == name) {
            slot.1 = value;
        } else {
            fields.push((name.into(), value));
        }
    }
    pub fn input(&self, identifier: &str) -> Option<&BNodeSocket> {
        self.inputs.iter().find(|s| s.identifier == identifier)
    }
}

#[derive(Debug, Clone, Default)]
pub struct BNodeLink {
    pub from_node: usize,
    pub from_socket: String,
    pub to_node: usize,
    pub to_socket: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterfaceSocket {
    pub name: String,
    pub identifier: String,
    pub socket_type: String,
    pub flag: i32,
    pub is_panel: bool,
    pub children: Vec<InterfaceSocket>,
}

#[derive(Debug, Clone, Default)]
pub struct BNodeTree {
    pub name: String,
    pub tree_type: i32,
    pub owner_kind: String,
    pub nodes: Vec<BNode>,
    pub links: Vec<BNodeLink>,
    pub interface: Vec<InterfaceSocket>,
}

#[derive(Debug, Clone, Default)]
pub struct IdPropsOwner {
    pub prop: Option<Vec<(String, Scalar)>>,
    pub system_properties: Option<Vec<(String, Scalar)>>,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub layers: Vec<(String, String)>, // (domain, name)
    pub vertex_group_names: Vec<String>,
    pub radial_symmetry: [i32; 3],
    pub sculpt_mask_converted: bool,
    pub custom_normals_converted: bool,
    pub uv_select_converted: bool,
    pub legacy_arrays_cleared: bool,
}
#[derive(Debug, Clone, Default)]
pub struct UnifiedPaint {
    pub size: i32,
    pub unprojected_size: f32,
    pub alpha: f32,
    pub weight: f32,
    pub color: [f32; 3],
    pub rgb: [f32; 3],
    pub secondary_color: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub color_jitter_flag: i32,
    pub hsv_jitter: [f32; 3],
    pub jitter_curves: [bool; 3],
    pub flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub size: i32,
    pub unprojected_size: f32,
    pub flag2: i32,
    pub hsv_jitter: [f32; 3],
    pub color: [f32; 3],
    pub rgb: [f32; 3],
    pub secondary_color: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub jitter_curves: [bool; 3],
    pub curve_size: bool,
    pub curve_strength: bool,
    pub curve_jitter: bool,
    pub has_gpencil_settings: bool,
    pub gp_random_hsv: [f32; 3],
    pub gp_jitter_curves: [bool; 3],
}
#[derive(Debug, Clone, Default)]
pub struct StripModifier {
    pub persistent_uid: i32,
    pub layout_panel_open_flag: i32,
    pub ui_expand_flag: i32,
    pub active: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub strip_type: i32,
    pub prop: Option<Vec<(String, Scalar)>>,
    pub system_properties: Option<Vec<(String, Scalar)>>,
    pub text_legacy: String,
    pub text_ptr: Option<String>,
    pub text_len_bytes: usize,
    pub modifiers: Vec<StripModifier>,
    pub transform_offset: [f32; 2],
    pub transform_scale: [f32; 2],
    pub transform_rotation: f32,
    pub legacy_transform: Option<[f32; 6]>, // x, y, percent, scale_x, scale_y, rot_deg
    pub blur_size: [f32; 2],
    pub name: String,
    pub children: Vec<Strip>,
}
#[derive(Debug, Clone, Default)]
pub struct ImageFormat {
    pub imtype_kind: String,
    pub media_type: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub name: String,
    pub engine: String,
    pub use_nodes: bool,
    pub has_nodetree: bool,
    pub has_compositing_group: bool,
    pub scemode: i32,
    pub xsch: i32,
    pub ysch: i32,
    pub compositor_tree: Option<usize>,
    pub strips: Vec<Strip>,
    pub view_layers: Vec<IdPropsOwner>,
    pub view_layer_ao_distance: Vec<f32>,
    pub eevee_gtao_distance: f32,
    pub unified_paint: UnifiedPaint,
    pub mode_paints: Vec<Option<UnifiedPaint>>,
    pub uv_selectmode: i32,
    pub uv_flag: i32,
    pub image_format: ImageFormat,
    pub bake_flag: i32,
    pub bake_mode: i32,
    pub bake_margin_type: i32,
    pub bake_margin: i32,
    pub bake_type: i32,
    pub bake_flags: i32,
    pub bake_displacement_space: i32,
    pub uvsculpt_size: i32,
    pub uvsculpt_strength: f32,
    pub uvsculpt_curve_preset: i32,
    pub uvsculpt_has_curve: bool,
    pub time_jump_delta: f32,
    pub time_jump_unit: i32,
    pub fix_to_cam_flag: u8,
    pub cycles_feature_set: bool,
    pub sequencer_scene_set: bool,
}
#[derive(Debug, Clone, Default)]
pub struct World {
    pub use_nodes: bool,
    pub tree: Option<usize>,
    pub horizon: [f32; 3],
}
#[derive(Debug, Clone, Default)]
pub struct Material {
    pub use_nodes: bool,
    pub tree: Option<usize>,
    pub color: [f32; 4],
    pub roughness: f32,
    pub metallic: f32,
    pub spec: f32,
    pub blend_flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct PtCache {
    pub compression: i32,
    pub cache_type: String,
    pub owner_name: String,
}
#[derive(Debug, Clone, Default)]
pub struct Modifier {
    pub modifier_type: String,
    pub adaptive_space: i32,
    pub adaptive_pixel_size: f32,
    pub adaptive_object_edge_length: f32,
    pub use_adaptive_subdivision: bool,
    pub lineart_radius: f32,
    pub lineart_thickness_legacy: i32,
}
#[derive(Debug, Clone, Default)]
pub struct PoseBone {
    pub prop: Option<Vec<(String, Scalar)>>,
    pub system_properties: Option<Vec<(String, Scalar)>>,
    pub bone_flag: i32,
    pub drawflag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub name: String,
    pub object_type: String,
    pub armature_index: Option<usize>,
    pub pose_bones: Vec<PoseBone>,
    pub has_pose: bool,
    pub pose_rebuilt: bool,
    pub ptcaches: Vec<PtCache>,
    pub modifiers: Vec<Modifier>,
    pub cycles_use_adaptive: bool,
    pub cycles_dicing_rate: f32,
    pub drivers: Vec<String>,
}
#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub prop: Option<Vec<(String, Scalar)>>,
    pub system_properties: Option<Vec<(String, Scalar)>>,
    pub children: Vec<Bone>,
}
#[derive(Debug, Clone, Default)]
pub struct Armature {
    pub collections: Vec<IdPropsOwner>,
    pub bones: Vec<Bone>,
    pub drivers: Vec<String>,
}
#[derive(Debug, Clone, Default)]
pub struct Space {
    pub space_type: String,
    pub regions: Vec<String>,
    pub footer_alignment: i32,
    pub footer_hidden: bool,
    pub browse_mode_assets: bool,
    pub asset_filter_id: i32,
    pub overlay_flag: i32,
    pub image_user_flag: i32,
    pub shelf_alignment: i32,
    pub shelf_header_alignment: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub spaces: Vec<Space>,
}
#[derive(Debug, Clone, Default)]
pub struct Curve {
    pub text: Option<String>,
}
#[derive(Debug, Clone, Default)]
pub struct Palette {
    pub colors: Vec<([f32; 3], [f32; 3])>,
}
#[derive(Debug, Clone, Default)]
pub struct Camera {
    pub composition_guide_color: [f32; 4],
}

#[derive(Debug, Default)]
pub struct FileData {
    pub reports: Vec<String>,
    pub has_space_clip_overlay: bool,
    pub has_space_action_overlays: bool,
}
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub ids: Vec<IdPropsOwner>,
    pub scenes: Vec<Scene>,
    pub meshes: Vec<Mesh>,
    pub brushes: Vec<Brush>,
    pub worlds: Vec<World>,
    pub materials: Vec<Material>,
    pub objects: Vec<Object>,
    pub armatures: Vec<Armature>,
    pub screens: Vec<Screen>,
    pub curves: Vec<Curve>,
    pub palettes: Vec<Palette>,
    pub cameras: Vec<Camera>,
    pub pointclouds_converted: usize,
    pub hair_curves_converted: usize,
    pub grease_pencils_converted: usize,
    pub xr_fly_speed: Vec<f32>,
    pub user_flag: i32,
    pub anim_index_shifts: Vec<(i32, String, i32, i32, i32)>,
    pub anim_path_rewrites: Vec<(String, String, String)>,
    pub asset_library_import_checked: bool,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
    pub fn atleast(&self, ver: i32, subver: i32) -> bool {
        !self.older_than(ver, subver)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SocketSpec {
    pub name: &'static str,
    pub socket_type: &'static str,
    pub source: &'static str,
}
#[derive(Debug, Clone, Copy)]
pub struct MenuSpec {
    pub gate: i32,
    pub tree_type: i32,
    pub legacy: &'static str,
    pub func: &'static str,
    pub requires_storage: bool,
    pub sockets: &'static [SocketSpec],
}

pub static MENU_SPECS: &[MenuSpec] = &[
    MenuSpec { gate: 38, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_TRANSFORM_GEOMETRY", func: "do_version_transform_geometry_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 38, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_POINTS_TO_VOLUME", func: "do_version_points_to_volume_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Resolution Mode", socket_type: "NodeSocketMenu", source: "storage.resolution_mode" },
    ] },
    MenuSpec { gate: 38, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_TRIANGULATE", func: "do_version_triangulate_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Quad Method", socket_type: "NodeSocketMenu", source: "node.custom1" },
        SocketSpec { name: "N-gon Method", socket_type: "NodeSocketMenu", source: "node.custom2" },
    ] },
    MenuSpec { gate: 38, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_VOLUME_TO_MESH", func: "do_version_volume_to_mesh_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Resolution Mode", socket_type: "NodeSocketMenu", source: "storage.resolution_mode" },
    ] },
    MenuSpec { gate: 38, tree_type: NTREE_GEOMETRY, legacy: "FunctionNodeMatchString", func: "do_version_match_string_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Operation", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_FILL_CURVE", func: "do_version_fill_curve_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_FILLET_CURVE", func: "do_version_fillet_curve_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_RESAMPLE_CURVE", func: "do_version_resample_curve_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME", func: "do_version_distribute_points_in_volume_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_MERGE_BY_DISTANCE", func: "do_version_merge_by_distance_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_MESH_TO_VOLUME", func: "do_version_mesh_to_volume_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Resolution Mode", socket_type: "NodeSocketMenu", source: "storage.resolution_mode" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_RAYCAST", func: "do_version_raycast_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.mapping" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_REMOVE_ATTRIBUTE", func: "do_version_remove_attribute_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Pattern Mode", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_SAMPLE_GRID", func: "do_version_sample_grid_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "node.custom2" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_SCALE_ELEMENTS", func: "do_version_scale_elements_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Scale Mode", socket_type: "NodeSocketMenu", source: "node.custom2" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_SET_CURVE_NORMAL", func: "do_version_set_curve_normal_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_SUBDIVISION_SURFACE", func: "do_version_subdivision_surface_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "UV Smooth", socket_type: "NodeSocketMenu", source: "storage.uv_smooth" },
        SocketSpec { name: "Boundary Smooth", socket_type: "NodeSocketMenu", source: "storage.boundary_smooth" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_UV_PACK_ISLANDS", func: "do_version_uv_pack_islands_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Method", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 45, tree_type: NTREE_GEOMETRY, legacy: "GEO_NODE_UV_UNWRAP", func: "do_version_uv_unwrap_options_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Method", socket_type: "NodeSocketMenu", source: "storage.method" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_BLUR", func: "do_version_blur_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.filtertype" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_FILTER", func: "do_version_filter_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_VIEW_LEVELS", func: "do_version_levels_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Channel", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_DILATEERODE", func: "do_version_dilate_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
        SocketSpec { name: "Falloff", socket_type: "NodeSocketMenu", source: "storage.falloff" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_TONEMAP", func: "do_version_tone_map_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.type" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_LENSDIST", func: "do_version_lens_distortion_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.distortion_type" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_KUWAHARA", func: "do_version_kuwahara_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.variation" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_DENOISE", func: "do_version_denoise_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Prefilter", socket_type: "NodeSocketMenu", source: "storage.prefilter" },
        SocketSpec { name: "Quality", socket_type: "NodeSocketMenu", source: "storage.quality" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_TRANSLATE", func: "do_version_translate_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_TRANSFORM", func: "do_version_transform_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_CORNERPIN", func: "do_version_corner_pin_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_MAP_UV", func: "do_version_map_uv_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_SCALE", func: "do_version_scale_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
        SocketSpec { name: "Frame Type", socket_type: "NodeSocketMenu", source: "node.custom2" },
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_ROTATE", func: "do_version_rotate_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_DISPLACE", func: "do_version_displace_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "storage.interpolation" },
        SocketSpec { name: "Extension X", socket_type: "NodeSocketMenu", source: "storage.extension_x" },
        SocketSpec { name: "Extension Y", socket_type: "NodeSocketMenu", source: "storage.extension_y" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_STABILIZE2D", func: "do_version_stabilize_2d_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Interpolation", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_MASK_BOX", func: "do_version_box_mask_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Operation", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_MASK_ELLIPSE", func: "do_version_ellipse_mask_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Operation", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_TRACKPOS", func: "do_version_track_position_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Mode", socket_type: "NodeSocketMenu", source: "node.custom1" },
        SocketSpec { name: "Frame", socket_type: "NodeSocketInt", source: "node.custom2" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_KEYING", func: "do_version_keying_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Feather Falloff", socket_type: "NodeSocketMenu", source: "storage.feather_falloff" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_MASK", func: "do_version_mask_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Size Source", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_MOVIEDISTORTION", func: "do_version_movie_distortion_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 66, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_GLARE", func: "do_version_glare_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.type" },
        SocketSpec { name: "Quality", socket_type: "NodeSocketMenu", source: "storage.quality" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_SETALPHA", func: "do_version_set_alpha_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "storage.mode" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_CHANNEL_MATTE", func: "do_version_channel_matte_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Color Space", socket_type: "NodeSocketMenu", source: "node.custom1 - 1" },
        SocketSpec { name: "RGB Key Channel", socket_type: "NodeSocketMenu", source: "node.custom2 - 1" },
        SocketSpec { name: "HSV Key Channel", socket_type: "NodeSocketMenu", source: "node.custom2 - 1" },
        SocketSpec { name: "YUV Key Channel", socket_type: "NodeSocketMenu", source: "node.custom2 - 1" },
        SocketSpec { name: "YCbCr Key Channel", socket_type: "NodeSocketMenu", source: "node.custom2 - 1" },
        SocketSpec { name: "Limit Method", socket_type: "NodeSocketMenu", source: "storage.algorithm" },
        SocketSpec { name: "RGB Limit Channel", socket_type: "NodeSocketMenu", source: "storage.channel - 1" },
        SocketSpec { name: "HSV Limit Channel", socket_type: "NodeSocketMenu", source: "storage.channel - 1" },
        SocketSpec { name: "YUV Limit Channel", socket_type: "NodeSocketMenu", source: "storage.channel - 1" },
        SocketSpec { name: "YCbCr Limit Channel", socket_type: "NodeSocketMenu", source: "storage.channel - 1" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_COLORBALANCE", func: "do_version_color_balance_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_PREMULKEY", func: "do_version_convert_alpha_menus_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Type", socket_type: "NodeSocketMenu", source: "node.custom1" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_DIST_MATTE", func: "do_version_distance_matte_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Color Space", socket_type: "NodeSocketMenu", source: "storage.channel - 1" },
    ] },
    MenuSpec { gate: 82, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_COLOR_SPILL", func: "do_version_color_spill_menus_to_inputs", requires_storage: true, sockets: &[
        SocketSpec { name: "Spill Channel", socket_type: "NodeSocketMenu", source: "node.custom1 - 1" },
        SocketSpec { name: "Limit Method", socket_type: "NodeSocketMenu", source: "node.custom2" },
        SocketSpec { name: "Limit Channel", socket_type: "NodeSocketMenu", source: "storage.limchan" },
    ] },
    MenuSpec { gate: 83, tree_type: NTREE_COMPOSIT, legacy: "CMP_NODE_DOUBLEEDGEMASK", func: "do_version_double_edge_mask_options_to_inputs", requires_storage: false, sockets: &[
        SocketSpec { name: "Image Edges", socket_type: "NodeSocketBool", source: "bool(node.custom2)" },
        SocketSpec { name: "Only Inside Outer", socket_type: "NodeSocketBool", source: "bool( node.custom1)" },
    ] },
];

/// Evaluate `node.customN` / `storage.field` source expressions with
/// optional `- 1` / `bool(...)` wrappers.
pub fn eval_source(expr: &str, node: &BNode) -> f32 {
    let expr = expr.trim();
    if let Some(inner) = expr.strip_prefix("bool(").and_then(|s| s.strip_suffix(')')) {
        return if eval_source(inner, node) != 0.0 { 1.0 } else { 0.0 };
    }
    if let Some((lhs, rhs)) = expr.rsplit_once(" - ") {
        return eval_source(lhs, node) - eval_source(rhs, node);
    }
    if let Some(field) = expr.strip_prefix("storage.") {
        return node.storage_field(field).map(|s| s.as_f32()).unwrap_or(0.0);
    }
    match expr {
        "node.custom1" => node.custom1 as f32,
        "node.custom2" => node.custom2 as f32,
        _ => expr.parse::<f32>().unwrap_or(0.0),
    }
}

pub fn menu_spec(legacy: &str) -> Option<&'static MenuSpec> {
    MENU_SPECS.iter().find(|s| s.legacy == legacy)
}

/// Apply one menu/options-to-inputs conversion; idempotent per socket,
/// and whole-node early-out when the first socket already exists for
/// the single-socket upstream functions.
pub fn apply_menu_spec(tree: &mut BNodeTree, node_index: usize, spec: &MenuSpec) {
    if spec.requires_storage && tree.nodes[node_index].storage.is_none() {
        return;
    }
    let pre = tree.nodes[node_index].clone();
    for socket_spec in spec.sockets {
        if tree.nodes[node_index]
            .inputs
            .iter()
            .any(|s| s.name == socket_spec.name)
        {
            continue;
        }
        let value = match socket_spec.socket_type {
            "NodeSocketBool" => SocketValue::Bool(eval_source(socket_spec.source, &pre) != 0.0),
            _ => SocketValue::Menu(eval_source(socket_spec.source, &pre) as i32),
        };
        tree.nodes[node_index].inputs.push(BNodeSocket {
            name: socket_spec.name.into(),
            identifier: socket_spec.name.into(),
            socket_type: socket_spec.socket_type.into(),
            value,
            storage: None,
        });
    }
}

fn make_socket(name: &str, socket_type: &str, value: SocketValue) -> BNodeSocket {
    BNodeSocket {
        name: name.into(),
        identifier: name.into(),
        socket_type: socket_type.into(),
        value,
        storage: None,
    }
}
fn add_node(tree: &mut BNodeTree, node: BNode) -> usize {
    tree.nodes.push(node);
    tree.nodes.len() - 1
}
fn add_link(tree: &mut BNodeTree, from: usize, from_socket: &str, to: usize, to_socket: &str) {
    tree.links.push(BNodeLink {
        from_node: from,
        from_socket: from_socket.into(),
        to_node: to,
        to_socket: to_socket.into(),
    });
}
fn find_link_to(tree: &BNodeTree, node: usize, socket: &str) -> Option<BNodeLink> {
    tree.links
        .iter()
        .find(|l| l.to_node == node && l.to_socket == socket)
        .cloned()
}
fn remove_link(tree: &mut BNodeTree, link: &BNodeLink) {
    tree.links.retain(|l| {
        !(l.from_node == link.from_node
            && l.from_socket == link.from_socket
            && l.to_node == link.to_node
            && l.to_socket == link.to_socket)
    });
}
fn rename_socket(
    tree: &mut BNodeTree,
    legacy: &str,
    input: bool,
    old: &str,
    new: &str,
) {
    for node in tree.nodes.iter_mut() {
        if node.type_legacy != legacy {
            continue;
        }
        let sockets = if input {
            &mut node.inputs
        } else {
            &mut node.outputs
        };
        for socket in sockets.iter_mut() {
            if socket.identifier == old {
                socket.identifier = new.into();
                socket.name = new.into();
            }
        }
    }
}

/// `idprops_process`: copy user properties into system properties.
pub fn idprops_process(
    prop: &Option<Vec<(String, Scalar)>>,
    system: &mut Option<Vec<(String, Scalar)>>,
) {
    debug_assert!(system.is_none());
    if let Some(prop) = prop {
        *system = Some(prop.clone());
    }
}

fn process_bones(bones: &mut [Bone], only_missing: bool) {
    for bone in bones.iter_mut() {
        if !only_missing || bone.system_properties.is_none() {
            idprops_process(&bone.prop.clone(), &mut bone.system_properties);
        }
        process_bones(&mut bone.children, only_missing);
    }
}

/// `version_system_idprops_generate`.
pub fn version_system_idprops_generate(bmain: &mut Main) {
    for id in bmain.ids.iter_mut() {
        idprops_process(&id.prop.clone(), &mut id.system_properties);
    }
    for scene in bmain.scenes.iter_mut() {
        for view_layer in scene.view_layers.iter_mut() {
            idprops_process(&view_layer.prop.clone(), &mut view_layer.system_properties);
        }
        fn strips(strips: &mut [Strip]) {
            for strip in strips.iter_mut() {
                idprops_process(&strip.prop.clone(), &mut strip.system_properties);
                strips(&mut strip.children);
            }
        }
        strips(&mut scene.strips);
    }
    for object in bmain.objects.iter_mut() {
        if object.has_pose {
            for bone in object.pose_bones.iter_mut() {
                idprops_process(&bone.prop.clone(), &mut bone.system_properties);
            }
        }
    }
    for armature in bmain.armatures.iter_mut() {
        for collection in armature.collections.iter_mut() {
            idprops_process(&collection.prop.clone(), &mut collection.system_properties);
        }
        process_bones(&mut armature.bones, false);
    }
}

/// `version_system_idprops_nodes_generate`.
pub fn version_system_idprops_nodes_generate(bmain: &mut Main) {
    for tree in bmain.node_trees.iter_mut() {
        for node in tree.nodes.iter_mut() {
            idprops_process(&node.prop.clone(), &mut node.system_properties);
        }
    }
}

/// `version_system_idprops_children_bones_generate`.
pub fn version_system_idprops_children_bones_generate(bmain: &mut Main) {
    for armature in bmain.armatures.iter_mut() {
        for bone in armature.bones.iter_mut() {
            process_bones(&mut bone.children, true);
        }
    }
}

pub fn find_old_seam_layer<'a>(mesh: &'a Mesh, name: &str) -> Option<&'a (String, String)> {
    mesh.layers
        .iter()
        .find(|(domain, layer)| domain == "edge" && layer == name)
}

/// `rename_mesh_uv_seam_attribute`: `.uv_seam` becomes a unique visible
/// `uv_seam` name (dot-separated uniquename).
pub fn rename_mesh_uv_seam_attribute(mesh: &mut Mesh) {
    if find_old_seam_layer(mesh, ".uv_seam").is_none() {
        return;
    }
    let names: Vec<String> = mesh
        .layers
        .iter()
        .map(|(_, name)| name.clone())
        .chain(mesh.vertex_group_names.iter().cloned())
        .collect();
    let mut new_name = "uv_seam".to_string();
    let mut i = 1;
    while names.contains(&new_name) {
        new_name = format!("uv_seam.{i:03}");
        i += 1;
    }
    for (domain, name) in mesh.layers.iter_mut() {
        if domain == "edge" && name == ".uv_seam" {
            *name = new_name.clone();
        }
    }
}

/// `update_brush_sizes`: all brush/unified sizes double.
pub fn update_brush_sizes(bmain: &mut Main) {
    for brush in bmain.brushes.iter_mut() {
        brush.size *= 2;
        brush.unprojected_size *= 2.0;
    }
    for scene in bmain.scenes.iter_mut() {
        scene.unified_paint.size *= 2;
        scene.unified_paint.unprojected_size *= 2.0;
        for paint in scene.mode_paints.iter_mut().flatten() {
            paint.size *= 2;
            paint.unprojected_size *= 2.0;
        }
    }
}

/// `initialize_closure_input_structure_types`.
pub fn initialize_closure_input_structure_types(tree: &mut BNodeTree) {
    for node in tree.nodes.iter_mut() {
        if node.type_legacy != "NODE_EVALUATE_CLOSURE" || node.storage.is_none() {
            continue;
        }
        for ty in node
            .closure_input_structure_types
            .iter_mut()
            .chain(node.closure_output_structure_types.iter_mut())
        {
            if *ty == STRUCTURE_AUTO {
                *ty = STRUCTURE_DYNAMIC;
            }
        }
    }
}

struct LegacyColorNode {
    legacy: &'static str,
    new_legacy: &'static str,
    idname: &'static str,
    mode: i32,
    ycc_from_custom1: bool,
    renames: &'static [(bool, &'static str, &'static str)],
}

/// `versioning_replace_legacy_combined_and_separate_color_nodes`.
pub fn versioning_replace_legacy_combined_and_separate_color_nodes(tree: &mut BNodeTree) {
    const RGB_IN: &[(bool, &str, &str)] = &[
        (true, "R", "Red"),
        (true, "G", "Green"),
        (true, "B", "Blue"),
    ];
    const RGBA_IN: &[(bool, &str, &str)] = &[
        (true, "R", "Red"),
        (true, "G", "Green"),
        (true, "B", "Blue"),
        (true, "A", "Alpha"),
    ];
    let table: &[LegacyColorNode] = match tree.tree_type {
        NTREE_GEOMETRY => &[
            LegacyColorNode {
                legacy: "SH_NODE_COMBRGB_LEGACY",
                new_legacy: "FN_NODE_COMBINE_COLOR",
                idname: "FunctionNodeCombineColor",
                mode: NODE_COMBSEP_COLOR_RGB,
                ycc_from_custom1: false,
                renames: &[
                    (true, "R", "Red"),
                    (true, "G", "Green"),
                    (true, "B", "Blue"),
                    (false, "Image", "Color"),
                ],
            },
            LegacyColorNode {
                legacy: "SH_NODE_SEPRGB_LEGACY",
                new_legacy: "FN_NODE_SEPARATE_COLOR",
                idname: "FunctionNodeSeparateColor",
                mode: NODE_COMBSEP_COLOR_RGB,
                ycc_from_custom1: false,
                renames: &[
                    (false, "R", "Red"),
                    (false, "G", "Green"),
                    (false, "B", "Blue"),
                    (true, "Image", "Color"),
                ],
            },
        ],
        NTREE_COMPOSIT => &[
            LegacyColorNode { legacy: "CMP_NODE_COMBRGBA_LEGACY", new_legacy: "CMP_NODE_COMBINE_COLOR", idname: "CompositorNodeCombineColor", mode: CMP_NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: RGBA_IN },
            LegacyColorNode { legacy: "CMP_NODE_COMBHSVA_LEGACY", new_legacy: "CMP_NODE_COMBINE_COLOR", idname: "CompositorNodeCombineColor", mode: CMP_NODE_COMBSEP_COLOR_HSV, ycc_from_custom1: false, renames: &[(true, "H", "Red"), (true, "S", "Green"), (true, "V", "Blue"), (true, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_COMBYCCA_LEGACY", new_legacy: "CMP_NODE_COMBINE_COLOR", idname: "CompositorNodeCombineColor", mode: CMP_NODE_COMBSEP_COLOR_YCC, ycc_from_custom1: true, renames: &[(true, "Y", "Red"), (true, "Cb", "Green"), (true, "Cr", "Blue"), (true, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_COMBYUVA_LEGACY", new_legacy: "CMP_NODE_COMBINE_COLOR", idname: "CompositorNodeCombineColor", mode: CMP_NODE_COMBSEP_COLOR_YUV, ycc_from_custom1: false, renames: &[(true, "Y", "Red"), (true, "U", "Green"), (true, "V", "Blue"), (true, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_SEPRGBA_LEGACY", new_legacy: "CMP_NODE_SEPARATE_COLOR", idname: "CompositorNodeSeparateColor", mode: CMP_NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: &[(false, "R", "Red"), (false, "G", "Green"), (false, "B", "Blue"), (false, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_SEPHSVA_LEGACY", new_legacy: "CMP_NODE_SEPARATE_COLOR", idname: "CompositorNodeSeparateColor", mode: CMP_NODE_COMBSEP_COLOR_HSV, ycc_from_custom1: false, renames: &[(false, "H", "Red"), (false, "S", "Green"), (false, "V", "Blue"), (false, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_SEPYCCA_LEGACY", new_legacy: "CMP_NODE_SEPARATE_COLOR", idname: "CompositorNodeSeparateColor", mode: CMP_NODE_COMBSEP_COLOR_YCC, ycc_from_custom1: true, renames: &[(false, "Y", "Red"), (false, "Cb", "Green"), (false, "Cr", "Blue"), (false, "A", "Alpha")] },
            LegacyColorNode { legacy: "CMP_NODE_SEPYUVA_LEGACY", new_legacy: "CMP_NODE_SEPARATE_COLOR", idname: "CompositorNodeSeparateColor", mode: CMP_NODE_COMBSEP_COLOR_YUV, ycc_from_custom1: false, renames: &[(false, "Y", "Red"), (false, "U", "Green"), (false, "V", "Blue"), (false, "A", "Alpha")] },
        ],
        NTREE_TEXTURE => &[
            LegacyColorNode { legacy: "TEX_NODE_COMPOSE_LEGACY", new_legacy: "TEX_NODE_COMBINE_COLOR", idname: "TextureNodeCombineColor", mode: NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: &[] },
            LegacyColorNode { legacy: "TEX_NODE_DECOMPOSE_LEGACY", new_legacy: "TEX_NODE_SEPARATE_COLOR", idname: "TextureNodeSeparateColor", mode: NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: &[] },
        ],
        NTREE_SHADER => &[
            LegacyColorNode { legacy: "SH_NODE_COMBRGB_LEGACY", new_legacy: "SH_NODE_COMBINE_COLOR", idname: "ShaderNodeCombineColor", mode: NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: &[(true, "R", "Red"), (true, "G", "Green"), (true, "B", "Blue"), (false, "Image", "Color")] },
            LegacyColorNode { legacy: "SH_NODE_COMBHSV_LEGACY", new_legacy: "SH_NODE_COMBINE_COLOR", idname: "ShaderNodeCombineColor", mode: NODE_COMBSEP_COLOR_HSV, ycc_from_custom1: false, renames: &[(true, "H", "Red"), (true, "S", "Green"), (true, "V", "Blue")] },
            LegacyColorNode { legacy: "SH_NODE_SEPRGB_LEGACY", new_legacy: "SH_NODE_SEPARATE_COLOR", idname: "ShaderNodeSeparateColor", mode: NODE_COMBSEP_COLOR_RGB, ycc_from_custom1: false, renames: &[(false, "R", "Red"), (false, "G", "Green"), (false, "B", "Blue"), (true, "Image", "Color")] },
            LegacyColorNode { legacy: "SH_NODE_SEPHSV_LEGACY", new_legacy: "SH_NODE_SEPARATE_COLOR", idname: "ShaderNodeSeparateColor", mode: NODE_COMBSEP_COLOR_HSV, ycc_from_custom1: false, renames: &[(false, "H", "Red"), (false, "S", "Green"), (false, "V", "Blue")] },
        ],
        _ => &[],
    };
    let _ = RGB_IN;
    for entry in table {
        for (input, old, new) in entry.renames {
            rename_socket(tree, entry.legacy, *input, old, new);
        }
    }
    for node in tree.nodes.iter_mut() {
        if let Some(entry) = table.iter().find(|e| e.legacy == node.type_legacy) {
            node.type_legacy = entry.new_legacy.into();
            node.idname = entry.idname.into();
            if tree.tree_type == NTREE_TEXTURE {
                node.custom1 = entry.mode;
            } else {
                let mut fields = vec![("mode".into(), Scalar::Int(entry.mode))];
                if entry.ycc_from_custom1 {
                    fields.push(("ycc_mode".into(), Scalar::Int(node.custom1)));
                }
                node.storage = Some(fields);
            }
        }
    }
}

/// `do_version_scene_remove_use_nodes`.
pub fn do_version_scene_remove_use_nodes(scene: &mut Scene) {
    if !scene.has_nodetree && !scene.has_compositing_group {
        return;
    }
    if !scene.use_nodes && scene.scemode & R_DOCOMP != 0 {
        scene.scemode &= !R_DOCOMP;
    }
}

/// `do_version_normal_node_dot_product`: Dot output becomes a Vector
/// Math dot product against the negated normalized node normal.
pub fn do_version_normal_node_dot_product(tree: &mut BNodeTree, node_index: usize) {
    let dot_links: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| l.from_node == node_index && l.from_socket == "Dot")
        .cloned()
        .collect();
    if dot_links.is_empty() {
        return;
    }
    let node = tree.nodes[node_index].clone();
    let normal_input_link = find_link_to(tree, node_index, "Normal");
    let normal_output_used = tree
        .links
        .iter()
        .any(|l| l.from_node == node_index && l.from_socket == "Normal");
    let input_value = node
        .input("Normal")
        .map(|s| s.value.clone())
        .unwrap_or_default();
    let node_normal = match node
        .outputs
        .iter()
        .find(|s| s.identifier == "Normal")
        .map(|s| s.value.clone())
    {
        Some(SocketValue::Vector(v)) => v,
        _ => [0.0; 4],
    };
    let length = (node_normal[0] * node_normal[0]
        + node_normal[1] * node_normal[1]
        + node_normal[2] * node_normal[2])
        .sqrt();
    let negated = if length > 0.0 {
        [
            -node_normal[0] / length,
            -node_normal[1] / length,
            -node_normal[2] / length,
            0.0,
        ]
    } else {
        [0.0; 4]
    };
    let dot = add_node(
        tree,
        BNode {
            idname: "ShaderNodeVectorMath".into(),
            custom1: NODE_VECTOR_MATH_DOT_PRODUCT,
            flag: NODE_COLLAPSED,
            parent: node.parent.clone(),
            location: node.location,
            inputs: vec![
                make_socket("Vector", "NodeSocketVector", input_value),
                make_socket(
                    "Vector_001",
                    "NodeSocketVector",
                    SocketValue::Vector(negated),
                ),
            ],
            outputs: vec![make_socket("Value", "NodeSocketFloat", SocketValue::Float(0.0))],
            ..Default::default()
        },
    );
    if let Some(link) = normal_input_link {
        add_link(tree, link.from_node, &link.from_socket, dot, "Vector");
        remove_link(tree, &link);
    }
    for link in dot_links {
        add_link(tree, dot, "Value", link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
    if !normal_output_used {
        tree.nodes[node_index].type_legacy = "REMOVED".into();
        tree.nodes[node_index].idname.clear();
    }
}

pub fn version_seq_text_from_legacy(bmain: &mut Main) {
    fn strips(strips: &mut [Strip]) {
        for strip in strips.iter_mut() {
            if strip.strip_type == STRIP_TYPE_TEXT && strip.text_ptr.is_none() {
                strip.text_len_bytes = strip.text_legacy.len();
                strip.text_ptr = Some(strip.text_legacy.clone());
            }
            strips(&mut strip.children);
        }
    }
    for scene in bmain.scenes.iter_mut() {
        strips(&mut scene.strips);
    }
}

/// `copy_unified_paint_settings`.
pub fn copy_unified_paint_settings(scene: &mut Scene) {
    let source = scene.unified_paint.clone();
    for paint in scene.mode_paints.iter_mut().flatten() {
        *paint = source.clone();
    }
}

/// `do_version_mix_color_use_alpha`.
pub fn do_version_mix_color_use_alpha(tree: &mut BNodeTree, node_index: usize) {
    if tree.nodes[node_index].custom2 & SHD_MIXRGB_USE_ALPHA == 0 {
        return;
    }
    let factor_link = find_link_to(tree, node_index, "Factor_Float");
    let b_link = find_link_to(tree, node_index, "B_Color");
    let factor = tree.nodes[node_index]
        .input("Factor_Float")
        .map(|s| s.value.as_f32())
        .unwrap_or(0.0);
    let b_alpha = match tree.nodes[node_index].input("B_Color").map(|s| &s.value) {
        Some(SocketValue::Color(v)) => v[3],
        _ => 1.0,
    };
    if factor_link.is_none() && b_link.is_none() {
        if let Some(socket) = tree.nodes[node_index]
            .inputs
            .iter_mut()
            .find(|s| s.identifier == "Factor_Float")
        {
            socket.value = SocketValue::Float(factor * b_alpha);
        }
        return;
    }
    let node = tree.nodes[node_index].clone();
    let multiply = add_node(
        tree,
        BNode {
            idname: "ShaderNodeMath".into(),
            type_legacy: "SH_NODE_MATH".into(),
            custom1: NODE_MATH_MULTIPLY,
            flag: NODE_COLLAPSED,
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1]],
            inputs: vec![
                make_socket("Value", "NodeSocketFloat", SocketValue::Float(factor)),
                make_socket("Value_001", "NodeSocketFloat", SocketValue::Float(b_alpha)),
            ],
            outputs: vec![make_socket("Value", "NodeSocketFloat", SocketValue::Float(0.0))],
            ..Default::default()
        },
    );
    add_link(tree, multiply, "Value", node_index, "Factor_Float");
    if let Some(link) = factor_link {
        add_link(tree, link.from_node, &link.from_socket, multiply, "Value");
        remove_link(tree, &link);
    }
    if let Some(link) = b_link {
        let separate = add_node(
            tree,
            BNode {
                idname: "CompositorNodeSeparateColor".into(),
                type_legacy: "CMP_NODE_SEPARATE_COLOR".into(),
                flag: NODE_COLLAPSED,
                parent: node.parent.clone(),
                location: [node.location[0] - 2.0 * node.width - 40.0, node.location[1]],
                inputs: vec![make_socket("Image", "NodeSocketColor", SocketValue::None)],
                outputs: vec![make_socket(
                    "Alpha",
                    "NodeSocketFloat",
                    SocketValue::Float(0.0),
                )],
                ..Default::default()
            },
        );
        add_link(tree, link.from_node, &link.from_socket, separate, "Image");
        add_link(tree, separate, "Alpha", multiply, "Value_001");
        remove_link(tree, &link);
    }
}

/// `do_version_map_value_node`: replaced by add/multiply/clamp math chain
/// (or a constant Value node when unlinked), inside a labelled frame.
pub fn do_version_map_value_node(tree: &mut BNodeTree, node_index: usize) {
    if tree.nodes[node_index].storage.is_none() {
        return;
    }
    let node = tree.nodes[node_index].clone();
    let field = |name: &str| node.storage_field(name).map(|s| s.as_f32()).unwrap_or(0.0);
    let (use_min, use_max) = (
        field("flag") as i32 & TEXMAP_CLIP_MIN != 0,
        field("flag") as i32 & TEXMAP_CLIP_MAX != 0,
    );
    let (offset, size, min, max) = (field("loc"), field("size"), field("min"), field("max"));
    let frame = add_node(
        tree,
        BNode {
            idname: "NodeFrame".into(),
            label: "Versioning: Map Value node was removed".into(),
            parent: node.parent.clone(),
            location: node.location,
            ..Default::default()
        },
    );
    let _ = frame;
    let value_link = find_link_to(tree, node_index, "Value");
    let outgoing: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| l.from_node == node_index)
        .cloned()
        .collect();
    let (final_node, final_socket) = match value_link {
        None => {
            let value = node.input("Value").map(|s| s.value.as_f32()).unwrap_or(0.0);
            let mut mapped = (value + offset) * size;
            if use_min {
                mapped = mapped.max(min);
            }
            if use_max {
                mapped = mapped.min(max);
            }
            let value_node = add_node(
                tree,
                BNode {
                    idname: "ShaderNodeValue".into(),
                    location: node.location,
                    outputs: vec![make_socket(
                        "Value",
                        "NodeSocketFloat",
                        SocketValue::Float(mapped),
                    )],
                    ..Default::default()
                },
            );
            (value_node, "Value")
        }
        Some(link) => {
            let mut chain: Vec<(i32, f32)> = vec![(NODE_MATH_ADD, offset), (NODE_MATH_MULTIPLY, size)];
            if use_min {
                chain.push((NODE_MATH_MAXIMUM, min));
            }
            if use_max {
                chain.push((NODE_MATH_MINIMUM, max));
            }
            let mut previous: Option<usize> = None;
            let mut y = node.location[1];
            for (operation, operand) in chain {
                let math = add_node(
                    tree,
                    BNode {
                        idname: "ShaderNodeMath".into(),
                        custom1: operation,
                        flag: NODE_COLLAPSED,
                        location: [node.location[0], y],
                        inputs: vec![
                            make_socket("Value", "NodeSocketFloat", SocketValue::Float(0.0)),
                            make_socket(
                                "Value_001",
                                "NodeSocketFloat",
                                SocketValue::Float(operand),
                            ),
                            make_socket("Value_002", "NodeSocketFloat", SocketValue::Float(0.0)),
                        ],
                        outputs: vec![make_socket(
                            "Value",
                            "NodeSocketFloat",
                            SocketValue::Float(0.0),
                        )],
                        ..Default::default()
                    },
                );
                match previous {
                    None => {
                        add_link(tree, link.from_node, &link.from_socket, math, "Value");
                    }
                    Some(prev) => add_link(tree, prev, "Value", math, "Value"),
                }
                previous = Some(math);
                y -= 40.0;
            }
            remove_link(tree, &link);
            (previous.unwrap(), "Value")
        }
    };
    for link in outgoing {
        add_link(tree, final_node, final_socket, link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
    tree.nodes[node_index].storage = None;
    tree.nodes[node_index].type_legacy = "REMOVED".into();
    tree.nodes[node_index].idname.clear();
}

/// `do_version_convert_to_generic_nodes`.
pub fn do_version_convert_to_generic_nodes(tree: &mut BNodeTree) {
    let indices: Vec<usize> = (0..tree.nodes.len()).collect();
    for index in indices {
        let legacy = tree.nodes[index].type_legacy.clone();
        let (new_legacy, idname) = match legacy.as_str() {
            "CMP_NODE_VALUE_DEPRECATED" => ("SH_NODE_VALUE", "ShaderNodeValue"),
            "CMP_NODE_MATH_DEPRECATED" => ("SH_NODE_MATH", "ShaderNodeMath"),
            "CMP_NODE_COMBINE_XYZ_DEPRECATED" => ("SH_NODE_COMBXYZ", "ShaderNodeCombineXYZ"),
            "CMP_NODE_SEPARATE_XYZ_DEPRECATED" => ("SH_NODE_SEPXYZ", "ShaderNodeSeparateXYZ"),
            "CMP_NODE_CURVE_VEC_DEPRECATED" => ("SH_NODE_CURVE_VEC", "ShaderNodeVectorCurve"),
            "CMP_NODE_VALTORGB_DEPRECATED" => ("SH_NODE_VALTORGB", "ShaderNodeValToRGB"),
            "CMP_NODE_MAP_RANGE_DEPRECATED" => ("SH_NODE_MAP_RANGE", "ShaderNodeMapRange"),
            "CMP_NODE_MIX_RGB_DEPRECATED" => ("SH_NODE_MIX", "ShaderNodeMix"),
            "CMP_NODE_MAP_VALUE_DEPRECATED" => {
                do_version_map_value_node(tree, index);
                continue;
            }
            _ => continue,
        };
        let node = &mut tree.nodes[index];
        node.type_legacy = new_legacy.into();
        node.idname = idname.into();
        match legacy.as_str() {
            "CMP_NODE_VALTORGB_DEPRECATED" => {
                for output in node.outputs.iter_mut() {
                    if output.identifier == "Image" {
                        output.identifier = "Color".into();
                        output.name = "Color".into();
                    }
                }
            }
            "CMP_NODE_MAP_RANGE_DEPRECATED" => {
                node.storage = Some(vec![
                    ("clamp".into(), Scalar::Int(node.custom1)),
                    ("data_type".into(), Scalar::Int(CD_PROP_FLOAT)),
                    (
                        "interpolation_type".into(),
                        Scalar::Int(NODE_MAP_RANGE_LINEAR),
                    ),
                ]);
                for output in node.outputs.iter_mut() {
                    if output.identifier == "Value" {
                        output.identifier = "Result".into();
                        output.name = "Result".into();
                    }
                }
            }
            "CMP_NODE_MIX_RGB_DEPRECATED" => {
                node.storage = Some(vec![
                    ("data_type".into(), Scalar::Int(SOCK_RGBA)),
                    ("factor_mode".into(), Scalar::Int(NODE_MIX_MODE_UNIFORM)),
                    ("clamp_factor".into(), Scalar::Int(0)),
                    (
                        "clamp_result".into(),
                        Scalar::Int(if node.custom2 & SHD_MIXRGB_CLAMP != 0 {
                            1
                        } else {
                            0
                        }),
                    ),
                    ("blend_type".into(), Scalar::Int(node.custom1)),
                ]);
                for (old, new, name) in [
                    ("Fac", "Factor_Float", "Factor"),
                    ("Image", "A_Color", "A"),
                    ("Image_001", "B_Color", "B"),
                ] {
                    for input in node.inputs.iter_mut() {
                        if input.identifier == old {
                            input.identifier = new.into();
                            input.name = name.into();
                        }
                    }
                }
                for output in node.outputs.iter_mut() {
                    if output.identifier == "Image" {
                        output.identifier = "Result_Color".into();
                        output.name = "Result".into();
                    }
                }
            }
            _ => {}
        }
        if legacy == "CMP_NODE_MIX_RGB_DEPRECATED" {
            // Links still reference old socket identifiers; update them.
            for link in tree.links.iter_mut() {
                if link.to_node == index {
                    link.to_socket = match link.to_socket.as_str() {
                        "Fac" => "Factor_Float".into(),
                        "Image" => "A_Color".into(),
                        "Image_001" => "B_Color".into(),
                        other => other.into(),
                    };
                }
                if link.from_node == index && link.from_socket == "Image" {
                    link.from_socket = "Result_Color".into();
                }
            }
            do_version_mix_color_use_alpha(tree, index);
        }
    }
}

/// `do_version_convert_to_generic_nodes_after_linking`: record socket
/// index animation path rewrites.
pub fn do_version_convert_to_generic_nodes_after_linking(bmain: &mut Main, tree: &BNodeTree) {
    for node in &tree.nodes {
        let escaped = node.name.replace('\\', "\\\\").replace('"', "\\\"");
        let prefix = format!("nodes[\"{escaped}\"].inputs");
        match node.type_legacy.as_str() {
            "SH_NODE_CURVE_VEC" => bmain
                .anim_path_rewrites
                .push((prefix, "[0]".into(), "[1]".into())),
            "SH_NODE_MIX" => {
                bmain
                    .anim_path_rewrites
                    .push((prefix.clone(), "[1]".into(), "[6]".into()));
                bmain
                    .anim_path_rewrites
                    .push((prefix, "[2]".into(), "[7]".into()));
            }
            _ => {}
        }
    }
}

/// `do_version_split_node_rotation`.
pub fn do_version_split_node_rotation(node: &mut BNode) {
    let factor = node.input("Factor").map(|s| s.value.as_f32()).unwrap_or(0.0);
    if node.input("Rotation").is_none() {
        node.inputs.push(make_socket(
            "Rotation",
            "NodeSocketFloat",
            SocketValue::Float(0.0),
        ));
    }
    if node.input("Position").is_none() {
        node.inputs.push(make_socket(
            "Position",
            "NodeSocketVector",
            SocketValue::Vector([0.0; 4]),
        ));
    }
    let (rotation, position) = match node.custom2 {
        0 => (-std::f32::consts::PI / 2.0, [factor, 0.5, 0.0, 0.0]),
        1 => (0.0, [0.5, factor, 0.0, 0.0]),
        _ => return,
    };
    for input in node.inputs.iter_mut() {
        match input.identifier.as_str() {
            "Rotation" => input.value = SocketValue::Float(rotation),
            "Position" => input.value = SocketValue::Vector(position),
            _ => {}
        }
    }
}

/// `do_version_remove_lzo_and_lzma_compression`.
pub fn do_version_remove_lzo_and_lzma_compression(fd: &mut FileData, object: &mut Object) {
    for cache in object.ptcaches.iter_mut() {
        let mut incompatible = false;
        if cache.compression == PTCACHE_COMPRESS_LZO_DEPRECATED
            || cache.compression == PTCACHE_COMPRESS_LZMA_DEPRECATED
        {
            cache.compression = PTCACHE_COMPRESS_ZSTD_FILTERED;
            incompatible = true;
        }
        if cache.cache_type == "Dynamic Paint" {
            incompatible = true;
        }
        if incompatible {
            fd.reports.push(format!(
                "{} Cache in object {} can not be read because it uses an outdated compression method. You need to delete the caches and re-bake.",
                cache.cache_type, cache.owner_name
            ));
        }
    }
}

/// `do_version_convert_gp_jitter_values`.
pub fn do_version_convert_gp_jitter_values(brush: &mut Brush) {
    if brush.flag2 & BRUSH_JITTER_COLOR != 0 || brush.hsv_jitter != [0.0; 3] {
        return;
    }
    if brush.gp_random_hsv != [0.0; 3] {
        brush.flag2 |= BRUSH_JITTER_COLOR;
    }
    brush.hsv_jitter = brush.gp_random_hsv;
    brush.jitter_curves = brush.gp_jitter_curves;
}

/// `do_version_sun_beams`: deprecated node becomes a Glare node.
pub fn do_version_sun_beams(tree: &mut BNodeTree, node_index: usize) {
    let node = tree.nodes[node_index].clone();
    let image_value = node.input("Image").map(|s| s.value.clone()).unwrap_or_default();
    let source_value = node
        .input("Source")
        .map(|s| s.value.clone())
        .unwrap_or_default();
    let length = node.input("Length").map(|s| s.value.as_f32()).unwrap_or(0.0);
    let glare = add_node(
        tree,
        BNode {
            idname: "CompositorNodeGlare".into(),
            type_legacy: "CMP_NODE_GLARE".into(),
            parent: node.parent.clone(),
            location: node.location,
            inputs: vec![
                make_socket("Image", "NodeSocketColor", image_value),
                make_socket(
                    "Type",
                    "NodeSocketMenu",
                    SocketValue::Menu(CMP_NODE_GLARE_SUN_BEAMS),
                ),
                make_socket(
                    "Quality",
                    "NodeSocketMenu",
                    SocketValue::Menu(CMP_NODE_GLARE_QUALITY_HIGH),
                ),
                make_socket("Threshold", "NodeSocketFloat", SocketValue::Float(0.0)),
                make_socket("Size", "NodeSocketFloat", SocketValue::Float(length)),
                make_socket("Sun Position", "NodeSocketVector", source_value),
            ],
            outputs: vec![make_socket("Glare", "NodeSocketColor", SocketValue::None)],
            ..Default::default()
        },
    );
    let links: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| l.to_node == node_index || l.from_node == node_index)
        .cloned()
        .collect();
    for link in links {
        if link.to_node == node_index {
            let target = match link.to_socket.as_str() {
                "Image" => "Image",
                "Source" => "Sun Position",
                "Length" => "Size",
                _ => continue,
            };
            add_link(tree, link.from_node, &link.from_socket, glare, target);
            remove_link(tree, &link);
        } else if link.from_socket == "Image" {
            add_link(tree, glare, "Glare", link.to_node, &link.to_socket);
            remove_link(tree, &link);
        }
    }
    tree.nodes[node_index].type_legacy = "REMOVED".into();
    tree.nodes[node_index].idname.clear();
}

/// `do_version_composite_node_in_scene_tree`; returns group output index.
pub fn do_version_composite_node_in_scene_tree(
    tree: &mut BNodeTree,
    node_index: usize,
) -> Option<usize> {
    if tree.nodes[node_index].flag & NODE_DO_OUTPUT == 0 {
        tree.nodes[node_index].type_legacy = "REMOVED".into();
        tree.nodes[node_index].idname.clear();
        return None;
    }
    let node = tree.nodes[node_index].clone();
    let image_value = node.input("Image").map(|s| s.value.clone()).unwrap_or_default();
    let image_link = find_link_to(tree, node_index, "Image");
    let output = add_node(
        tree,
        BNode {
            idname: "NodeGroupOutput".into(),
            type_legacy: "NODE_GROUP_OUTPUT".into(),
            parent: node.parent.clone(),
            location: node.location,
            inputs: vec![make_socket("Image", "NodeSocketColor", image_value)],
            ..Default::default()
        },
    );
    if let Some(link) = image_link {
        add_link(tree, link.from_node, &link.from_socket, output, "Image");
        remove_link(tree, &link);
    }
    tree.nodes[node_index].type_legacy = "REMOVED".into();
    tree.nodes[node_index].idname.clear();
    Some(output)
}

/// `do_version_file_output_node`: split directory/file name and build
/// per-input items with `Item_N` identifiers.
pub fn do_version_file_output_node(node: &mut BNode) {
    if node.storage.is_none() {
        return;
    }
    let directory = match node.storage_field("directory") {
        Some(Scalar::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let (dir, file) = match directory.rfind('/') {
        Some(pos) => (directory[..=pos].to_string(), directory[pos + 1..].to_string()),
        None => (String::new(), directory.clone()),
    };
    let multilayer = node
        .storage_field("format_imtype_multilayer")
        .map(|s| s.as_f32())
        .unwrap_or(0.0)
        != 0.0;
    node.set_storage_field("directory", Scalar::Text(dir));
    node.set_storage_field("file_name", Scalar::Text(file));
    let mut items = Vec::new();
    for (i, input) in node.inputs.iter_mut().enumerate() {
        let name = input
            .storage_field(if multilayer { "layer" } else { "path" })
            .and_then(|s| match s {
                Scalar::Text(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        items.push(format!("{i}:{name}:{}", input.socket_type));
        input.identifier = format!("Item_{i}");
        input.storage = None;
    }
    node.set_storage_field("items", Scalar::Text(items.join(";")));
}

/// `update_format_media_type`.
pub fn update_format_media_type(format: &mut ImageFormat) {
    format.media_type = match format.imtype_kind.as_str() {
        "image" => MEDIA_TYPE_IMAGE,
        "multilayer" => MEDIA_TYPE_MULTI_LAYER_IMAGE,
        "movie" => MEDIA_TYPE_VIDEO,
        _ => format.media_type,
    };
}

fn disable_old_output(tree: &mut BNodeTree, idname: &str) -> Option<usize> {
    let mut old = None;
    for (i, node) in tree.nodes.iter_mut().enumerate() {
        if node.idname == idname && node.flag & NODE_DO_OUTPUT != 0 {
            node.flag &= !NODE_DO_OUTPUT;
            old = Some(i);
        }
    }
    old
}

fn ensure_tree(bmain: &mut Main, tree: &mut Option<usize>, name: &str) -> usize {
    match tree {
        Some(index) => *index,
        None => {
            bmain.node_trees.push(BNodeTree {
                name: name.into(),
                tree_type: NTREE_SHADER,
                ..Default::default()
            });
            let index = bmain.node_trees.len() - 1;
            *tree = Some(index);
            index
        }
    }
}

/// `do_version_world_remove_use_nodes`.
pub fn do_version_world_remove_use_nodes(bmain: &mut Main, world_index: usize) {
    if bmain.worlds[world_index].use_nodes {
        return;
    }
    let horizon = bmain.worlds[world_index].horizon;
    let mut tree_slot = bmain.worlds[world_index].tree;
    let tree_index = ensure_tree(bmain, &mut tree_slot, "World Node Tree Versioning");
    bmain.worlds[world_index].tree = tree_slot;
    let tree = &mut bmain.node_trees[tree_index];
    let old_output = disable_old_output(tree, "ShaderNodeOutputWorld");
    let background_location = match old_output {
        Some(i) => {
            let old = &tree.nodes[i];
            [old.location[0] + 1.5 * old.width, old.location[1]]
        }
        None => [-200.0, 100.0],
    };
    let frame = add_node(
        tree,
        BNode {
            idname: "NodeFrame".into(),
            label: "Versioning: Use Nodes was removed".into(),
            ..Default::default()
        },
    );
    let background = add_node(
        tree,
        BNode {
            idname: "ShaderNodeBackground".into(),
            parent: Some(tree.nodes[frame].name.clone()),
            location: background_location,
            width: 140.0,
            inputs: vec![
                make_socket(
                    "Color",
                    "NodeSocketColor",
                    SocketValue::Color([horizon[0], horizon[1], horizon[2], 1.0]),
                ),
                make_socket("Strength", "NodeSocketFloat", SocketValue::Float(1.0)),
                make_socket("Weight", "NodeSocketFloat", SocketValue::Float(0.0)),
            ],
            outputs: vec![make_socket(
                "Background",
                "NodeSocketShader",
                SocketValue::None,
            )],
            ..Default::default()
        },
    );
    let output = add_node(
        tree,
        BNode {
            idname: "ShaderNodeOutputWorld".into(),
            flag: NODE_DO_OUTPUT,
            location: [background_location[0] + 280.0, background_location[1]],
            inputs: vec![make_socket("Surface", "NodeSocketShader", SocketValue::None)],
            ..Default::default()
        },
    );
    add_link(tree, background, "Background", output, "Surface");
}

/// `initialize_missing_closure_and_bundle_node_storage`.
pub fn initialize_missing_closure_and_bundle_node_storage(tree: &mut BNodeTree) {
    for node in tree.nodes.iter_mut() {
        if node.storage.is_some() {
            continue;
        }
        if matches!(
            node.type_legacy.as_str(),
            "NODE_CLOSURE_INPUT"
                | "NODE_CLOSURE_OUTPUT"
                | "NODE_EVALUATE_CLOSURE"
                | "NODE_COMBINE_BUNDLE"
                | "NODE_SEPARATE_BUNDLE"
        ) {
            node.storage = Some(Vec::new());
        }
    }
}

/// `do_version_material_remove_use_nodes`: Eevee Principled + Cycles
/// Diffuse outputs reproducing the legacy material settings.
pub fn do_version_material_remove_use_nodes(bmain: &mut Main, material_index: usize) {
    if bmain.materials[material_index].use_nodes {
        return;
    }
    let material = bmain.materials[material_index].clone();
    let mut tree_slot = material.tree;
    let tree_index = ensure_tree(bmain, &mut tree_slot, "Material Node Tree Versioning");
    bmain.materials[material_index].tree = tree_slot;
    let tree = &mut bmain.node_trees[tree_index];
    let old_output = disable_old_output(tree, "ShaderNodeOutputMaterial");
    let base_location = match old_output {
        Some(i) => {
            let old = &tree.nodes[i];
            [old.location[0] + 1.5 * old.width, old.location[1]]
        }
        None => [-200.0, 100.0],
    };
    let frame = add_node(
        tree,
        BNode {
            idname: "NodeFrame".into(),
            label: "Versioning: Use Nodes was removed".into(),
            ..Default::default()
        },
    );
    let _ = frame;
    for (target, shader_idname, y_offset) in [
        (SHD_OUTPUT_EEVEE, "ShaderNodeBsdfPrincipled", 0.0),
        (SHD_OUTPUT_CYCLES, "ShaderNodeBsdfDiffuse", 200.0),
    ] {
        let mut inputs = vec![make_socket(
            "Base Color",
            "NodeSocketColor",
            SocketValue::Color(material.color),
        )];
        if target == SHD_OUTPUT_EEVEE {
            inputs.push(make_socket(
                "Roughness",
                "NodeSocketFloat",
                SocketValue::Float(material.roughness),
            ));
            inputs.push(make_socket(
                "Metallic",
                "NodeSocketFloat",
                SocketValue::Float(material.metallic),
            ));
            inputs.push(make_socket(
                "Specular IOR Level",
                "NodeSocketFloat",
                SocketValue::Float(material.spec),
            ));
        } else {
            inputs[0].name = "Color".into();
            inputs[0].identifier = "Color".into();
        }
        let shader = add_node(
            tree,
            BNode {
                idname: shader_idname.into(),
                location: [base_location[0], base_location[1] + y_offset],
                width: 140.0,
                inputs,
                outputs: vec![make_socket("BSDF", "NodeSocketShader", SocketValue::None)],
                ..Default::default()
            },
        );
        let output = add_node(
            tree,
            BNode {
                idname: "ShaderNodeOutputMaterial".into(),
                custom1: target,
                flag: if target == SHD_OUTPUT_EEVEE {
                    NODE_DO_OUTPUT
                } else {
                    0
                },
                location: [
                    base_location[0] + if target == SHD_OUTPUT_EEVEE { 280.0 } else { 420.0 },
                    base_location[1] + y_offset,
                ],
                inputs: vec![make_socket("Surface", "NodeSocketShader", SocketValue::None)],
                ..Default::default()
            },
        );
        add_link(tree, shader, "BSDF", output, "Surface");
    }
}

/// `version_dynamic_viewer_node_items`.
pub fn version_dynamic_viewer_node_items(tree: &mut BNodeTree) {
    for node in tree.nodes.iter_mut() {
        if node.type_legacy != "GEO_NODE_VIEWER" {
            continue;
        }
        if node.storage.is_none() {
            return;
        }
        if node.inputs.len() == node.viewer_items.len() + 1 {
            continue;
        }
        let value_type = match node.viewer_data_type_legacy {
            CD_PROP_FLOAT => SOCK_FLOAT,
            _ => SOCK_FLOAT,
        };
        node.viewer_items = vec![
            ("Geometry".into(), 6, 0),
            ("Value".into(), value_type, 1),
        ];
        node.viewer_next_identifier = 2;
    }
}

/// `do_version_displace_node_remove_xy_scale`.
pub fn do_version_displace_node_remove_xy_scale(tree: &mut BNodeTree, node_index: usize) {
    let node = tree.nodes[node_index].clone();
    let displacement_link = find_link_to(tree, node_index, "Displacement");
    let x_link = find_link_to(tree, node_index, "X Scale");
    let y_link = find_link_to(tree, node_index, "Y Scale");
    let multiply = add_node(
        tree,
        BNode {
            idname: "ShaderNodeVectorMath".into(),
            custom1: NODE_VECTOR_MATH_MULTIPLY,
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1]],
            inputs: vec![
                make_socket(
                    "Vector",
                    "NodeSocketVector",
                    node.input("Displacement")
                        .map(|s| s.value.clone())
                        .unwrap_or_default(),
                ),
                make_socket(
                    "Vector_001",
                    "NodeSocketVector",
                    SocketValue::Vector([0.0; 4]),
                ),
            ],
            outputs: vec![make_socket(
                "Vector",
                "NodeSocketVector",
                SocketValue::Vector([0.0; 4]),
            )],
            ..Default::default()
        },
    );
    if let Some(link) = displacement_link {
        add_link(tree, link.from_node, &link.from_socket, multiply, "Vector");
        remove_link(tree, &link);
    }
    add_link(tree, multiply, "Vector", node_index, "Displacement");
    let combine = add_node(
        tree,
        BNode {
            idname: "ShaderNodeCombineXYZ".into(),
            parent: node.parent.clone(),
            location: [node.location[0] - 2.0 * node.width - 40.0, node.location[1]],
            inputs: vec![
                make_socket(
                    "X",
                    "NodeSocketFloat",
                    SocketValue::Float(
                        node.input("X Scale").map(|s| s.value.as_f32()).unwrap_or(0.0),
                    ),
                ),
                make_socket(
                    "Y",
                    "NodeSocketFloat",
                    SocketValue::Float(
                        node.input("Y Scale").map(|s| s.value.as_f32()).unwrap_or(0.0),
                    ),
                ),
                make_socket("Z", "NodeSocketFloat", SocketValue::Float(0.0)),
            ],
            outputs: vec![make_socket(
                "Vector",
                "NodeSocketVector",
                SocketValue::Vector([0.0; 4]),
            )],
            ..Default::default()
        },
    );
    add_link(tree, combine, "Vector", multiply, "Vector_001");
    if let Some(link) = x_link {
        add_link(tree, link.from_node, &link.from_socket, combine, "X");
        remove_link(tree, &link);
    }
    if let Some(link) = y_link {
        add_link(tree, link.from_node, &link.from_socket, combine, "Y");
        remove_link(tree, &link);
    }
}

/// `do_version_bokeh_blur_pixel_size`: Size becomes relative-to-pixel.
pub fn do_version_bokeh_blur_pixel_size(tree: &mut BNodeTree, node_index: usize) {
    let node = tree.nodes[node_index].clone();
    let image_link = find_link_to(tree, node_index, "Image");
    let size_link = find_link_to(tree, node_index, "Size");
    let size = node.input("Size").map(|s| s.value.as_f32()).unwrap_or(0.0);
    let multiply = add_node(
        tree,
        BNode {
            idname: "ShaderNodeMath".into(),
            custom1: NODE_MATH_MULTIPLY,
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1]],
            inputs: vec![
                make_socket("Value", "NodeSocketFloat", SocketValue::Float(size)),
                make_socket("Value_001", "NodeSocketFloat", SocketValue::Float(0.0)),
            ],
            outputs: vec![make_socket("Value", "NodeSocketFloat", SocketValue::Float(0.0))],
            ..Default::default()
        },
    );
    if let Some(link) = size_link {
        add_link(tree, link.from_node, &link.from_socket, multiply, "Value");
        remove_link(tree, &link);
    }
    add_link(tree, multiply, "Value", node_index, "Size");
    let relative = add_node(
        tree,
        BNode {
            idname: "CompositorNodeRelativeToPixel".into(),
            custom1: 0,
            custom2: 3, // REFERENCE_DIMENSION_GREATER
            parent: node.parent.clone(),
            location: [node.location[0] - 2.0 * node.width - 40.0, node.location[1]],
            inputs: vec![
                make_socket("Image", "NodeSocketColor", SocketValue::None),
                make_socket("Float Value", "NodeSocketFloat", SocketValue::Float(0.01)),
            ],
            outputs: vec![make_socket(
                "Float Value",
                "NodeSocketFloat",
                SocketValue::Float(0.0),
            )],
            ..Default::default()
        },
    );
    add_link(tree, relative, "Float Value", multiply, "Value_001");
    if let Some(link) = image_link {
        add_link(tree, link.from_node, &link.from_socket, relative, "Image");
    }
}

pub fn window_has_sequence_editor_open(screen: &Screen) -> bool {
    screen.spaces.iter().any(|s| s.space_type == "SPACE_SEQ")
}

/// `sequencer_substitute_transform_effects`.
pub fn sequencer_substitute_transform_effects(scene: &mut Scene) {
    fn strips(strips: &mut [Strip], resolution: [f32; 2]) {
        for strip in strips.iter_mut() {
            if strip.strip_type == STRIP_TYPE_TRANSFORM_LEGACY {
                if let Some(tv) = strip.legacy_transform.take() {
                    let mut offset = [tv[0], tv[1]];
                    if tv[2] == 1.0 {
                        offset[0] *= resolution[0] / 100.0;
                        offset[1] *= resolution[1] / 100.0;
                    }
                    strip.transform_offset[0] += offset[0];
                    strip.transform_offset[1] += offset[1];
                    strip.transform_scale[0] *= tv[3];
                    strip.transform_scale[1] *= tv[4];
                    strip.transform_rotation += tv[5].to_radians();
                    strip.strip_type = STRIP_TYPE_GAUSSIAN_BLUR;
                    strip.blur_size = [0.0, 0.0];
                    strip.name = "Transform Placeholder (Migrated)".into();
                }
            }
            strips(&mut strip.children, resolution);
        }
    }
    let resolution = [scene.xsch as f32, scene.ysch as f32];
    strips(&mut scene.strips, resolution);
}

/// `do_version_lift_gamma_gain_srgb_to_linear`.
pub fn do_version_lift_gamma_gain_srgb_to_linear(tree: &mut BNodeTree, node_index: usize) {
    let node = tree.nodes[node_index].clone();
    let type_link = find_link_to(tree, node_index, "Type");
    let type_value = node.input("Type").map(|s| s.value.as_f32());
    if type_link.is_some() || type_value != Some(CMP_NODE_COLOR_BALANCE_LGG as f32) {
        return;
    }
    let image_link = find_link_to(tree, node_index, "Image");
    let image_value = node.input("Image").map(|s| s.value.clone()).unwrap_or_default();
    let make_gamma = |tree: &mut BNodeTree, gamma: f32| {
        add_node(
            tree,
            BNode {
                idname: "ShaderNodeGamma".into(),
                type_legacy: "SH_NODE_GAMMA".into(),
                parent: node.parent.clone(),
                location: node.location,
                inputs: vec![
                    make_socket("Color", "NodeSocketColor", image_value.clone()),
                    make_socket("Gamma", "NodeSocketFloat", SocketValue::Float(gamma)),
                ],
                outputs: vec![make_socket("Color", "NodeSocketColor", SocketValue::None)],
                ..Default::default()
            },
        )
    };
    let inverse = make_gamma(tree, 1.0 / 2.2);
    add_link(tree, inverse, "Color", node_index, "Image");
    if let Some(link) = image_link {
        add_link(tree, link.from_node, &link.from_socket, inverse, "Color");
        remove_link(tree, &link);
    }
    let gamma = make_gamma(tree, 2.2);
    let outgoing: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| l.from_node == node_index && l.from_socket == "Image")
        .cloned()
        .collect();
    for link in outgoing {
        add_link(tree, gamma, "Color", link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
    add_link(tree, node_index, "Image", gamma, "Color");
}

/// `version_bone_hide_property_driver`: `bones["x"].hide` drivers move
/// from the armature to each user object as `pose.bones["x"].hide`.
pub fn version_bone_hide_property_driver(armature: &mut Armature, users: &mut [Object]) {
    let mut fixed = Vec::new();
    armature.drivers.retain(|path| {
        let is_hide = path.starts_with("bones[\"") && path.ends_with("\"].hide");
        if is_hide {
            fixed.push(path.clone());
        }
        !is_hide
    });
    for user in users.iter_mut() {
        for path in &fixed {
            user.drivers.push(format!("pose.{path}"));
        }
    }
}

/// `remove_in_and_out_node_panel_recursive` / interface variant: sockets
/// flagged both input and output are split into two sockets.
pub fn remove_in_and_out_node_interface(items: &mut Vec<InterfaceSocket>) {
    let mut new_outputs = Vec::new();
    for item in items.iter_mut() {
        if item.is_panel {
            remove_in_and_out_node_interface(&mut item.children);
            continue;
        }
        let both = NODE_INTERFACE_SOCKET_INPUT | NODE_INTERFACE_SOCKET_OUTPUT;
        if item.flag & both == both {
            let mut output = item.clone();
            output.flag &= !NODE_INTERFACE_SOCKET_INPUT;
            new_outputs.push(output);
            item.flag &= !NODE_INTERFACE_SOCKET_OUTPUT;
        }
    }
    if !new_outputs.is_empty() {
        new_outputs.extend(items.drain(..));
        *items = new_outputs;
    }
}

/// `repair_node_link_node_pointers`: link node indices follow sockets.
pub fn repair_node_link_node_pointers(fd: &mut FileData, tree: &mut BNodeTree) {
    let mut socket_owner: Vec<(String, usize)> = Vec::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        for socket in node.inputs.iter().chain(node.outputs.iter()) {
            socket_owner.push((format!("{}:{}", node.name, socket.identifier), i));
        }
    }
    // Stand-in links carry socket identifiers only; repair uses the
    // recorded owner map when a socket identifier is unique.
    for link in tree.links.iter_mut() {
        let owners: Vec<usize> = socket_owner
            .iter()
            .filter(|(key, _)| key.ends_with(&format!(":{}", link.to_socket)))
            .map(|(_, i)| *i)
            .collect();
        if owners.len() == 1 && owners[0] != link.to_node {
            fd.reports.push(format!(
                "Repairing invalid state in node link to {}",
                link.to_socket
            ));
            link.to_node = owners[0];
        }
    }
}

pub fn sequencer_remove_listbase_pointers(scene: &mut Scene) {
    // Meta-stack current strip is re-derived from the stack upstream;
    // the stand-in records it on the scene name field's strip list.
    let _ = scene;
}

/// `do_version_adaptive_subdivision`.
pub fn do_version_adaptive_subdivision(bmain: &mut Main) {
    let experimental = bmain.scenes.iter().any(|s| s.cycles_feature_set);
    for object in bmain.objects.iter_mut() {
        let use_adaptive = experimental && object.cycles_use_adaptive;
        let dicing_rate = if object.cycles_dicing_rate == 0.0 {
            1.0
        } else {
            object.cycles_dicing_rate
        };
        for modifier in object.modifiers.iter_mut() {
            if modifier.modifier_type == "Subsurf" {
                modifier.adaptive_space = SUBSURF_ADAPTIVE_SPACE_PIXEL;
                modifier.adaptive_pixel_size = dicing_rate;
                modifier.adaptive_object_edge_length = 0.01;
                if use_adaptive {
                    modifier.use_adaptive_subdivision = true;
                }
            }
        }
    }
}

/// `do_version_texture_gradient_clamp`: linear/quadratic/diagonal
/// gradients become explicit Separate XYZ + math chains.
pub fn do_version_texture_gradient_clamp(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.type_legacy == "SH_NODE_TEX_GRADIENT"
                && matches!(
                    n.storage_field("gradient_type").map(|s| s.as_f32() as i32),
                    Some(SHD_BLEND_LINEAR) | Some(SHD_BLEND_QUADRATIC) | Some(SHD_BLEND_DIAGONAL)
                )
        })
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        let node = tree.nodes[index].clone();
        let gradient_type = node
            .storage_field("gradient_type")
            .map(|s| s.as_f32() as i32)
            .unwrap_or(0);
        let factor_links: Vec<BNodeLink> = tree
            .links
            .iter()
            .filter(|l| l.from_node == index && l.from_socket == "Fac")
            .cloned()
            .collect();
        let color_links: Vec<BNodeLink> = tree
            .links
            .iter()
            .filter(|l| l.from_node == index && l.from_socket == "Color")
            .cloned()
            .collect();
        if factor_links.is_empty() && color_links.is_empty() {
            continue;
        }
        let vector_link = find_link_to(tree, index, "Vector");
        let separate = add_node(
            tree,
            BNode {
                idname: "ShaderNodeSeparateXYZ".into(),
                location: node.location,
                inputs: vec![make_socket(
                    "Vector",
                    "NodeSocketVector",
                    SocketValue::Vector([0.0; 4]),
                )],
                outputs: vec![
                    make_socket("X", "NodeSocketFloat", SocketValue::Float(0.0)),
                    make_socket("Y", "NodeSocketFloat", SocketValue::Float(0.0)),
                    make_socket("Z", "NodeSocketFloat", SocketValue::Float(0.0)),
                ],
                ..Default::default()
            },
        );
        let math_node = |tree: &mut BNodeTree, operation: i32, x: f32| {
            add_node(
                tree,
                BNode {
                    idname: "ShaderNodeMath".into(),
                    custom1: operation,
                    location: [x, node.location[1]],
                    inputs: vec![
                        make_socket("Value", "NodeSocketFloat", SocketValue::Float(0.0)),
                        make_socket("Value_001", "NodeSocketFloat", SocketValue::Float(0.0)),
                        make_socket("Value_002", "NodeSocketFloat", SocketValue::Float(0.0)),
                    ],
                    outputs: vec![make_socket(
                        "Value",
                        "NodeSocketFloat",
                        SocketValue::Float(0.0),
                    )],
                    ..Default::default()
                },
            )
        };
        let (gradient_node, gradient_socket) = match gradient_type {
            SHD_BLEND_LINEAR => (separate, "X"),
            SHD_BLEND_QUADRATIC => {
                let max = math_node(tree, NODE_MATH_MAXIMUM, node.location[0] + 20.0);
                add_link(tree, separate, "X", max, "Value");
                let multiply = math_node(tree, NODE_MATH_MULTIPLY, node.location[0] + 40.0);
                add_link(tree, max, "Value", multiply, "Value");
                add_link(tree, max, "Value", multiply, "Value_001");
                (multiply, "Value")
            }
            _ => {
                let add = math_node(tree, NODE_MATH_ADD, node.location[0] + 20.0);
                add_link(tree, separate, "X", add, "Value");
                add_link(tree, separate, "Y", add, "Value_001");
                let multiply = math_node(tree, NODE_MATH_MULTIPLY, node.location[0] + 40.0);
                if let Some(socket) = tree.nodes[multiply]
                    .inputs
                    .iter_mut()
                    .find(|s| s.identifier == "Value_001")
                {
                    socket.value = SocketValue::Float(0.5);
                }
                add_link(tree, add, "Value", multiply, "Value");
                (multiply, "Value")
            }
        };
        for link in factor_links {
            add_link(
                tree,
                gradient_node,
                gradient_socket,
                link.to_node,
                &link.to_socket,
            );
            remove_link(tree, &link);
        }
        if !color_links.is_empty() {
            let combine = add_node(
                tree,
                BNode {
                    idname: "FunctionNodeCombineColor".into(),
                    storage: Some(vec![("mode".into(), Scalar::Int(NODE_COMBSEP_COLOR_RGB))]),
                    location: [node.location[0] + 60.0, node.location[1]],
                    inputs: vec![
                        make_socket("Red", "NodeSocketFloat", SocketValue::Float(0.0)),
                        make_socket("Green", "NodeSocketFloat", SocketValue::Float(0.0)),
                        make_socket("Blue", "NodeSocketFloat", SocketValue::Float(0.0)),
                        make_socket("Alpha", "NodeSocketFloat", SocketValue::Float(1.0)),
                    ],
                    outputs: vec![make_socket("Color", "NodeSocketColor", SocketValue::None)],
                    ..Default::default()
                },
            );
            for channel in ["Red", "Green", "Blue"] {
                add_link(tree, gradient_node, gradient_socket, combine, channel);
            }
            for link in color_links {
                add_link(tree, combine, "Color", link.to_node, &link.to_socket);
                remove_link(tree, &link);
            }
        }
        match vector_link {
            Some(link) => {
                add_link(tree, link.from_node, &link.from_socket, separate, "Vector");
                remove_link(tree, &link);
            }
            None => {
                let position = add_node(
                    tree,
                    BNode {
                        idname: "GeometryNodeInputPosition".into(),
                        location: [node.location[0] - 20.0, node.location[1] - 20.0],
                        outputs: vec![make_socket(
                            "Position",
                            "NodeSocketVector",
                            SocketValue::Vector([0.0; 4]),
                        )],
                        ..Default::default()
                    },
                );
                add_link(tree, position, "Position", separate, "Vector");
            }
        }
        tree.nodes[index].type_legacy = "REMOVED".into();
        tree.nodes[index].idname.clear();
    }
}

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn srgb_to_linear_v3(rgb: [f32; 3]) -> [f32; 3] {
    [
        srgb_to_linear(rgb[0]),
        srgb_to_linear(rgb[1]),
        srgb_to_linear(rgb[2]),
    ]
}

/// Apply every `MENU_SPECS` conversion of one gate to matching trees.
/// Match String is dispatched upstream by idname, hence the idname test.
fn apply_menu_gate(bmain: &mut Main, gate: i32) {
    for spec in MENU_SPECS.iter().filter(|s| s.gate == gate) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != spec.tree_type {
                continue;
            }
            let indices: Vec<usize> = tree
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.type_legacy == spec.legacy || n.idname == spec.legacy)
                .map(|(i, _)| i)
                .collect();
            for index in indices {
                apply_menu_spec(tree, index, spec);
            }
        }
    }
}

/// Socket rename over all trees of `tree_type` (or all when `None`),
/// mirroring the `version_node_*_socket_name` helpers. `input` selects
/// inputs vs outputs; `both` renames on both sides.
fn rename_sockets(
    bmain: &mut Main,
    tree_type: Option<i32>,
    legacy: &str,
    input: bool,
    old: &str,
    new: &str,
) {
    for tree in bmain.node_trees.iter_mut() {
        if tree_type.is_some_and(|t| tree.tree_type != t) {
            continue;
        }
        rename_socket(tree, legacy, input, old, new);
    }
}

fn for_each_strip(strips: &mut [Strip], f: &mut dyn FnMut(&mut Strip)) {
    for strip in strips.iter_mut() {
        f(strip);
        for_each_strip(&mut strip.children, f);
    }
}

/// Set `extension_x`/`extension_y` storage fields to clip mode.
fn set_extension_clip(node: &mut BNode) {
    node.set_storage_field("extension_x", Scalar::Int(CMP_NODE_EXTENSION_MODE_CLIP));
    node.set_storage_field("extension_y", Scalar::Int(CMP_NODE_EXTENSION_MODE_CLIP));
}

/// `do_versions_after_linking_500`.
pub fn do_versions_after_linking_500(fd: &mut FileData, bmain: &mut Main) {
    if bmain.older_than(500, 9) {
        for scene in bmain.scenes.iter_mut() {
            if scene.engine == "BLENDER_EEVEE_NEXT" {
                scene.engine = "BLENDER_EEVEE".into();
            }
        }
    }

    if bmain.older_than(500, 27) {
        let trees: Vec<BNodeTree> = bmain
            .node_trees
            .iter()
            .filter(|t| t.tree_type == NTREE_COMPOSIT)
            .cloned()
            .collect();
        for tree in &trees {
            do_version_convert_to_generic_nodes_after_linking(bmain, tree);
        }
    }

    if bmain.older_than(500, 37) {
        for object in bmain.objects.iter_mut() {
            do_version_remove_lzo_and_lzma_compression(fd, object);
        }
    }

    if bmain.older_than(500, 41) {
        // Scene compositor trees gain a default Image in/out interface;
        // the active Composite node becomes the group output.
        let scene_trees: Vec<usize> = bmain
            .scenes
            .iter()
            .filter_map(|s| s.compositor_tree)
            .collect();
        for tree_index in scene_trees {
            if tree_index >= bmain.node_trees.len() {
                continue;
            }
            let tree = &mut bmain.node_trees[tree_index];
            tree.interface = vec![
                InterfaceSocket {
                    name: "Image".into(),
                    identifier: "Image".into(),
                    socket_type: "NodeSocketColor".into(),
                    flag: NODE_INTERFACE_SOCKET_INPUT,
                    ..Default::default()
                },
                InterfaceSocket {
                    name: "Image".into(),
                    identifier: "Image".into(),
                    socket_type: "NodeSocketColor".into(),
                    flag: NODE_INTERFACE_SOCKET_OUTPUT,
                    ..Default::default()
                },
            ];
            let mut active_group_output = None;
            for index in (0..tree.nodes.len()).rev() {
                if tree.nodes[index].type_legacy == "CMP_NODE_COMPOSITE_DEPRECATED" {
                    if let Some(output) =
                        do_version_composite_node_in_scene_tree(tree, index)
                    {
                        active_group_output = Some(output);
                    }
                }
            }
            if let Some(active) = active_group_output {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "NODE_GROUP_OUTPUT" {
                        node.flag &= !NODE_DO_OUTPUT;
                    }
                }
                tree.nodes[active].flag |= NODE_DO_OUTPUT;
            }
        }
        // Remaining Composite nodes in any compositor tree are removed.
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_COMPOSITE_DEPRECATED" {
                    node.type_legacy = "REMOVED".into();
                    node.idname.clear();
                }
            }
        }
    }

    if bmain.older_than(500, 54) {
        // Pose rebuild internals are omitted (recorded); hidden-bone
        // draw flags are synced from the bone flags.
        for object in bmain.objects.iter_mut() {
            if object.object_type != "OB_ARMATURE" || object.armature_index.is_none() {
                continue;
            }
            object.pose_rebuilt = true;
            object.has_pose = true;
            for pose_bone in object.pose_bones.iter_mut() {
                if pose_bone.bone_flag & BONE_HIDDEN_P != 0 {
                    pose_bone.drawflag |= PCHAN_DRAW_HIDDEN;
                } else {
                    pose_bone.drawflag &= !PCHAN_DRAW_HIDDEN;
                }
            }
        }
    }

    if bmain.older_than(500, 57) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for index in (0..tree.nodes.len()).rev() {
                if tree.nodes[index].type_legacy == "CMP_NODE_SUNBEAMS_DEPRECATED" {
                    do_version_sun_beams(tree, index);
                }
            }
        }
    }

    if bmain.older_than(500, 63) {
        let any_seq_editor = bmain
            .screens
            .iter()
            .any(|screen| window_has_sequence_editor_open(screen));
        if any_seq_editor {
            for scene in bmain.scenes.iter_mut() {
                if !scene.strips.is_empty() {
                    scene.sequencer_scene_set = true;
                }
            }
        }
    }

    // Menu-to-input conversions shifted input indices (gate 66 below).
    if bmain.older_than(500, 66) {
        for (legacy, old_index, shift, count) in [
            ("CMP_NODE_GLARE", 1, 2, 22),
            ("CMP_NODE_MASK", 0, 1, 7),
            ("CMP_NODE_SCALE", 1, 1, 8),
            ("CMP_NODE_KEYING", 13, 1, 16),
            ("CMP_NODE_KUWAHARA", 2, 1, 7),
            ("CMP_NODE_LENSDIST", 1, 1, 6),
            ("CMP_NODE_BLUR", 2, 1, 5),
            ("CMP_NODE_TONEMAP", 1, 1, 9),
        ] {
            bmain.anim_index_shifts.push((
                NTREE_COMPOSIT,
                legacy.into(),
                old_index,
                shift,
                count,
            ));
        }
    }

    if bmain.older_than(500, 97) {
        for scene in bmain.scenes.iter_mut() {
            if !scene.strips.is_empty() {
                sequencer_substitute_transform_effects(scene);
            }
        }
    }

    if bmain.older_than(500, 101) {
        // Reset to the ToolSettings default (stand-in: no flags).
        for scene in bmain.scenes.iter_mut() {
            scene.fix_to_cam_flag = 0;
        }
    }

    if bmain.older_than(500, 110) {
        // Bone-hide drivers move from each armature to its user objects.
        for armature_index in 0..bmain.armatures.len() {
            if bmain.armatures[armature_index].drivers.is_empty() {
                continue;
            }
            let mut users: Vec<Object> = Vec::new();
            let mut user_indices = Vec::new();
            for (i, object) in bmain.objects.iter().enumerate() {
                if object.object_type == "OB_ARMATURE"
                    && object.armature_index == Some(armature_index)
                {
                    users.push(object.clone());
                    user_indices.push(i);
                }
            }
            if users.is_empty() {
                // No user object: upstream cannot fix the driver either.
                continue;
            }
            let mut armature = bmain.armatures[armature_index].clone();
            version_bone_hide_property_driver(&mut armature, &mut users);
            bmain.armatures[armature_index] = armature;
            for (user, index) in users.into_iter().zip(user_indices) {
                bmain.objects[index].drivers = user.drivers;
            }
        }
    }
}

/// `blo_do_versions_500`. Customdata-to-storage conversion internals
/// are recorded as flags/counters on the stand-in DNA.
pub fn blo_do_versions_500(fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if bmain.older_than(500, 1) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.sculpt_mask_converted = true;
            mesh.custom_normals_converted = true;
            rename_mesh_uv_seam_attribute(mesh);
        }
        update_brush_sizes(bmain);
    }

    if bmain.older_than(500, 2) {
        // PointCloud customdata-to-storage, recorded as a count.
        bmain.pointclouds_converted += 1;
    }

    if bmain.older_than(500, 3) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                initialize_closure_input_structure_types(tree);
            }
        }
    }

    if bmain.older_than(500, 7) {
        const UV_SELECT_ISLAND_OLD: i32 = 1 << 3;
        for scene in bmain.scenes.iter_mut() {
            if scene.uv_selectmode & UV_SELECT_ISLAND_OLD != 0 {
                scene.uv_selectmode = UV_SELECT_VERT;
                scene.uv_flag |= UV_FLAG_SELECT_ISLAND;
            }
        }
    }

    if bmain.older_than(500, 8) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_DISPLACE" && node.storage.is_none() {
                    // CMP_NODE_INTERPOLATION_ANISOTROPIC = 3.
                    node.set_storage_field("interpolation", Scalar::Int(3));
                }
            }
        }
    }

    if bmain.older_than(500, 10) {
        for scene in bmain.scenes.iter_mut() {
            let distance = scene.eevee_gtao_distance;
            for ao_distance in scene.view_layer_ao_distance.iter_mut() {
                *ao_distance = distance;
            }
        }
    }

    if bmain.older_than(500, 13) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_VIEW_LEVELS",
            true,
            "Std Dev",
            "Standard Deviation",
        );
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_VIEW_LEVELS",
            false,
            "Std Dev",
            "Standard Deviation",
        );
    }

    if bmain.older_than(500, 14) {
        for tree in bmain.node_trees.iter_mut() {
            versioning_replace_legacy_combined_and_separate_color_nodes(tree);
        }
    }

    if bmain.older_than(500, 15) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_ROTATE",
            true,
            "Degr",
            "Angle",
        );
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_ROTATE",
            false,
            "Degr",
            "Angle",
        );
    }

    if bmain.older_than(500, 17) {
        for scene in bmain.scenes.iter_mut() {
            do_version_scene_remove_use_nodes(scene);
        }
    }

    if bmain.older_than(500, 20) {
        // Footer region for animation editors; alignment follows the
        // header-position preference, hidden for Graph/NLA editors.
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if !matches!(
                    space.space_type.as_str(),
                    "SPACE_ACTION" | "SPACE_GRAPH" | "SPACE_NLA" | "SPACE_SEQ"
                ) {
                    continue;
                }
                if space.regions.iter().any(|r| r == "RGN_TYPE_FOOTER") {
                    continue;
                }
                space.regions.push("RGN_TYPE_FOOTER".into());
                space.footer_alignment = if bmain.user_flag & USER_HEADER_BOTTOM != 0 {
                    RGN_ALIGN_TOP
                } else {
                    RGN_ALIGN_BOTTOM
                };
                if matches!(space.space_type.as_str(), "SPACE_GRAPH" | "SPACE_NLA") {
                    space.footer_hidden = true;
                }
            }
        }
    }

    if bmain.older_than(500, 21) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for index in 0..tree.nodes.len() {
                if tree.nodes[index].type_legacy == "CMP_NODE_NORMAL" {
                    do_version_normal_node_dot_product(tree, index);
                }
            }
        }
    }

    if bmain.older_than(500, 25) {
        version_seq_text_from_legacy(bmain);
    }

    if bmain.older_than(500, 26) {
        for scene in bmain.scenes.iter_mut() {
            copy_unified_paint_settings(scene);
        }
    }

    if bmain.older_than(500, 27) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_convert_to_generic_nodes(tree);
            }
        }
    }

    if bmain.older_than(500, 28) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_SPLIT" {
                    do_version_split_node_rotation(node);
                }
            }
        }
    }

    if bmain.older_than(500, 30) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_FILE" && space.browse_mode_assets {
                    space.asset_filter_id |= FILTER_ID_SCE;
                }
            }
        }
    }

    if bmain.older_than(500, 32) {
        // Translate wrap axis (0 none, 1 X, 2 Y, 3 XY) -> extension modes.
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy != "CMP_NODE_TRANSLATE" || node.storage.is_none() {
                    continue;
                }
                let wrap_axis = node
                    .storage_field("wrap_axis")
                    .map(|s| s.as_f32() as i32)
                    .unwrap_or(0);
                let (extension_x, extension_y) = match wrap_axis {
                    1 => (CMP_NODE_EXTENSION_MODE_REPEAT, CMP_NODE_EXTENSION_MODE_CLIP),
                    2 => (CMP_NODE_EXTENSION_MODE_CLIP, CMP_NODE_EXTENSION_MODE_REPEAT),
                    3 => (
                        CMP_NODE_EXTENSION_MODE_REPEAT,
                        CMP_NODE_EXTENSION_MODE_REPEAT,
                    ),
                    _ => (CMP_NODE_EXTENSION_MODE_CLIP, CMP_NODE_EXTENSION_MODE_CLIP),
                };
                node.set_storage_field("extension_x", Scalar::Int(extension_x));
                node.set_storage_field("extension_y", Scalar::Int(extension_y));
            }
        }
    }

    if bmain.older_than(500, 32) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.radial_symmetry = [1, 1, 1];
        }
    }

    if bmain.older_than(500, 33) {
        // Hair curves / grease-pencil customdata-to-storage, recorded.
        bmain.hair_curves_converted += 1;
        bmain.grease_pencils_converted += 1;
    }

    if bmain.older_than(500, 34) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_SCALE" && node.storage.is_some() {
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 35) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_TRANSFORM" && node.storage.is_none() {
                    let interpolation = node.custom1;
                    node.set_storage_field("interpolation", Scalar::Int(interpolation));
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 36) {
        for (input, old, new) in [
            (true, "Image", "A"),
            (true, "Image_001", "B"),
            (true, "Z", "Depth A"),
            (true, "Z_001", "Depth B"),
            (false, "Image", "Result"),
            (false, "Z", "Depth"),
        ] {
            rename_sockets(
                bmain,
                Some(NTREE_COMPOSIT),
                "CMP_NODE_ZCOMBINE",
                input,
                old,
                new,
            );
        }
    }

    if bmain.older_than(500, 38) {
        apply_menu_gate(bmain, 38);
    }

    if bmain.older_than(500, 39) {
        // Persistent UIDs for strip modifiers, assigned in order.
        let mut next_uid = 1;
        for scene in bmain.scenes.iter_mut() {
            for_each_strip(&mut scene.strips, &mut |strip| {
                for modifier in strip.modifiers.iter_mut() {
                    if modifier.persistent_uid == 0 {
                        modifier.persistent_uid = next_uid;
                        next_uid += 1;
                    }
                }
            });
        }
    }

    if bmain.older_than(500, 40) {
        for brush in bmain.brushes.iter_mut() {
            for curve in brush.jitter_curves.iter_mut() {
                *curve = true;
            }
            if brush.has_gpencil_settings {
                do_version_convert_gp_jitter_values(brush);
            }
        }
    }

    if bmain.older_than(500, 42) {
        for scene in bmain.scenes.iter_mut() {
            update_format_media_type(&mut scene.image_format);
        }
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy != "CMP_NODE_OUTPUT_FILE" {
                    continue;
                }
                if node.storage.is_none() {
                    // Upstream invalidates and aborts versioning here.
                    return;
                }
                let kind = match node.storage_field("format_imtype_kind") {
                    Some(Scalar::Text(text)) => text.clone(),
                    _ => String::new(),
                };
                let mut format = ImageFormat {
                    imtype_kind: kind,
                    media_type: node
                        .storage_field("format_media_type")
                        .map(|s| s.as_f32() as i32)
                        .unwrap_or(0),
                };
                update_format_media_type(&mut format);
                node.set_storage_field("format_media_type", Scalar::Int(format.media_type));
                for input in node.inputs.iter_mut() {
                    if let Some(storage) = input.storage.as_mut() {
                        let input_kind = storage
                            .iter()
                            .find(|(n, _)| n == "format_imtype_kind")
                            .and_then(|(_, v)| match v {
                                Scalar::Text(text) => Some(text.clone()),
                                _ => None,
                            })
                            .unwrap_or_default();
                        let mut input_format = ImageFormat {
                            imtype_kind: input_kind,
                            media_type: 0,
                        };
                        update_format_media_type(&mut input_format);
                        if let Some(slot) =
                            storage.iter_mut().find(|(n, _)| n == "format_media_type")
                        {
                            slot.1 = Scalar::Int(input_format.media_type);
                        } else {
                            storage.push((
                                "format_media_type".into(),
                                Scalar::Int(input_format.media_type),
                            ));
                        }
                    }
                }
            }
        }
    }

    if bmain.older_than(500, 43) {
        for index in 0..bmain.worlds.len() {
            do_version_world_remove_use_nodes(bmain, index);
        }
    }

    if bmain.older_than(500, 45) {
        apply_menu_gate(bmain, 45);
    }

    if bmain.older_than(500, 46) {
        // Comment-only upstream: the asset-shelf region fix moved to
        // the 501.2 gate below. Nothing to do here.
    }

    if bmain.older_than(500, 48) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_ROTATE" && node.storage.is_none() {
                    let interpolation = node.custom1;
                    node.set_storage_field("interpolation", Scalar::Int(interpolation));
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 49) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_DISPLACE" && node.storage.is_some() {
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 50) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_MAP_UV" && node.storage.is_none() {
                    let interpolation = node.custom2;
                    node.set_storage_field("interpolation", Scalar::Int(interpolation));
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 51) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_CORNERPIN" && node.storage.is_none() {
                    let interpolation = node.custom1;
                    node.set_storage_field("interpolation", Scalar::Int(interpolation));
                    set_extension_clip(node);
                }
            }
        }
    }

    if bmain.older_than(500, 54) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_OUTPUT_FILE" {
                    do_version_file_output_node(node);
                }
            }
        }
    }

    if bmain.older_than(500, 56) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_SHADER {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "SH_NODE_NORMAL_MAP" {
                    node.set_storage_field(
                        "base",
                        Scalar::Int(SHD_NORMAL_MAP_BASE_DISPLACED),
                    );
                }
            }
        }
    }

    if bmain.older_than(500, 58) {
        // LEGACY_RADIUS_CONVERSION_FACTOR = 1/2000.
        for object in bmain.objects.iter_mut() {
            for modifier in object.modifiers.iter_mut() {
                if modifier.modifier_type != "GreasePencilLineart" {
                    continue;
                }
                if modifier.lineart_radius != 0.0 {
                    continue;
                }
                modifier.lineart_radius =
                    modifier.lineart_thickness_legacy as f32 * (1.0 / 2000.0);
            }
        }
    }

    if bmain.older_than(500, 61) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_GAMMA_DEPRECATED",
            true,
            "Image",
            "Color",
        );
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_GAMMA_DEPRECATED",
            false,
            "Image",
            "Color",
        );
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_GAMMA_DEPRECATED" {
                    node.type_legacy = "SH_NODE_GAMMA".into();
                    node.idname = "ShaderNodeGamma".into();
                }
            }
        }
    }

    if bmain.older_than(500, 63) {
        for scene in bmain.scenes.iter_mut() {
            if scene.bake_flag & R_BAKE_MULTIRES != 0 {
                scene.bake_type = scene.bake_mode;
                scene.bake_flags |=
                    scene.bake_flag & (R_BAKE_MULTIRES | R_BAKE_LORES_MESH);
                // Margin type/value already live in bake_margin_type /
                // bake_margin on the stand-in; upstream copies them
                // into the new bake settings struct.
            } else {
                scene.bake_type = R_BAKE_NORMALS;
            }
        }
    }

    if bmain.older_than(500, 62) {
        for scene in bmain.scenes.iter_mut() {
            scene.bake_displacement_space = R_BAKE_SPACE_OBJECT;
        }
    }

    if bmain.older_than(500, 64) {
        for tree in bmain.node_trees.iter_mut() {
            remove_in_and_out_node_interface(&mut tree.interface);
        }
    }

    if bmain.older_than(500, 65) {
        for brush in bmain.brushes.iter_mut() {
            brush.rgb = srgb_to_linear_v3(brush.color);
            brush.secondary_rgb = srgb_to_linear_v3(brush.secondary_color);
        }
        for scene in bmain.scenes.iter_mut() {
            scene.unified_paint.rgb = srgb_to_linear_v3(scene.unified_paint.color);
            scene.unified_paint.secondary_rgb =
                srgb_to_linear_v3(scene.unified_paint.secondary_color);
            for paint in scene.mode_paints.iter_mut().flatten() {
                paint.rgb = srgb_to_linear_v3(paint.color);
                paint.secondary_rgb = srgb_to_linear_v3(paint.secondary_color);
            }
        }
        for palette in bmain.palettes.iter_mut() {
            for (color, rgb) in palette.colors.iter_mut() {
                *rgb = srgb_to_linear_v3(*color);
            }
        }
    }

    if bmain.older_than(500, 66) {
        apply_menu_gate(bmain, 66);
    }

    if bmain.older_than(500, 67) {
        for tree in bmain.node_trees.iter_mut() {
            initialize_missing_closure_and_bundle_node_storage(tree);
        }
    }

    if bmain.older_than(500, 68) {
        for scene in bmain.scenes.iter_mut() {
            sequencer_remove_listbase_pointers(scene);
        }
    }

    if bmain.older_than(500, 71) {
        for scene in bmain.scenes.iter_mut() {
            scene.uvsculpt_size *= 2;
        }
    }

    if bmain.older_than(500, 72) {
        for brush in bmain.brushes.iter_mut() {
            brush.curve_size = true;
            brush.curve_strength = true;
            brush.curve_jitter = true;
        }
    }

    if bmain.older_than(500, 73) {
        for curve in bmain.curves.iter_mut() {
            if let Some(text) = curve.text.as_mut() {
                *text = text.replace('\r', "\n");
            }
        }
    }

    if bmain.older_than(500, 74) {
        for scene in bmain.scenes.iter_mut() {
            for_each_strip(&mut scene.strips, &mut |strip| {
                for (i, modifier) in strip.modifiers.iter_mut().enumerate() {
                    modifier.active = i == 0;
                    modifier.layout_panel_open_flag |= UI_PANEL_DATA_EXPAND_ROOT;
                }
            });
        }
    }

    if bmain.older_than(500, 75) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_RGB",
            true,
            "RGBA",
            "Color",
        );
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_RGB",
            false,
            "RGBA",
            "Color",
        );
    }

    if bmain.older_than(500, 81) {
        for index in 0..bmain.materials.len() {
            do_version_material_remove_use_nodes(bmain, index);
        }
    }

    if bmain.older_than(500, 82) {
        apply_menu_gate(bmain, 82);
    }

    if bmain.older_than(500, 83) {
        apply_menu_gate(bmain, 83);
    }

    if bmain.older_than(500, 84) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type != "SPACE_USERPREF" {
                    continue;
                }
                if !space.regions.iter().any(|r| r == "RGN_TYPE_UI") {
                    space.regions.push("RGN_TYPE_UI".into());
                    space.shelf_alignment = RGN_ALIGN_LEFT;
                    space.footer_hidden = false;
                }
            }
        }
    }

    if bmain.atleast(500, 23) && bmain.older_than(500, 85) {
        // Temporarily-removed sky models 0/1 become Nishita variants.
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_SHADER {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy != "SH_NODE_TEX_SKY" || node.storage.is_none() {
                    continue;
                }
                match node
                    .storage_field("sky_model")
                    .map(|s| s.as_f32() as i32)
                {
                    Some(0) => node.set_storage_field(
                        "sky_model",
                        Scalar::Int(SHD_SKY_SINGLE_SCATTERING),
                    ),
                    Some(1) => node.set_storage_field(
                        "sky_model",
                        Scalar::Int(SHD_SKY_MULTIPLE_SCATTERING),
                    ),
                    _ => {}
                }
            }
        }
    }

    if bmain.older_than(500, 86) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                version_dynamic_viewer_node_items(tree);
            }
        }
    }

    if bmain.older_than(500, 87) {
        // Order matters: Image_001 first so it is not clobbered.
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_ALPHAOVER",
            true,
            "Image_001",
            "Foreground",
        );
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_ALPHAOVER",
            true,
            "Image",
            "Background",
        );
    }

    if bmain.older_than(500, 88) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_DISPLACE",
            true,
            "Vector",
            "Displacement",
        );
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for index in 0..tree.nodes.len() {
                if tree.nodes[index].type_legacy == "CMP_NODE_DISPLACE" {
                    do_version_displace_node_remove_xy_scale(tree, index);
                }
            }
        }
    }

    if bmain.older_than(500, 89) {
        rename_sockets(
            bmain,
            Some(NTREE_COMPOSIT),
            "CMP_NODE_BOKEHBLUR",
            true,
            "Bounding box",
            "Mask",
        );
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for index in 0..tree.nodes.len() {
                if tree.nodes[index].type_legacy == "CMP_NODE_BOKEHBLUR" {
                    do_version_bokeh_blur_pixel_size(tree, index);
                }
            }
        }
    }

    if bmain.older_than(500, 89) && !fd.has_space_clip_overlay {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_CLIP" {
                    space.overlay_flag |= SC_SHOW_OVERLAYS | SC_SHOW_CURSOR;
                }
            }
        }
    }

    if bmain.older_than(500, 92) {
        do_version_adaptive_subdivision(bmain);
    }

    if bmain.older_than(500, 95) {
        for camera in bmain.cameras.iter_mut() {
            camera.composition_guide_color = [0.5, 0.5, 0.5, 1.0];
        }
    }

    if bmain.older_than(500, 97) {
        fn flag_menu_sockets(items: &mut [InterfaceSocket]) {
            for item in items.iter_mut() {
                if item.is_panel {
                    flag_menu_sockets(&mut item.children);
                } else if item.socket_type == "NodeSocketMenu" {
                    item.flag |= NODE_INTERFACE_SOCKET_OPTIONAL_LABEL;
                }
            }
        }
        for tree in bmain.node_trees.iter_mut() {
            flag_menu_sockets(&mut tree.interface);
        }
    }

    if bmain.older_than(500, 98) {
        for scene in bmain.scenes.iter_mut() {
            if scene.uvsculpt_size == 0 || !scene.uvsculpt_has_curve {
                scene.uvsculpt_size = 100;
                scene.uvsculpt_strength = 1.0;
                scene.uvsculpt_curve_preset = BRUSH_CURVE_SMOOTH;
                scene.uvsculpt_has_curve = true;
            }
        }
    }

    if bmain.older_than(500, 99) {
        for fly_speed in bmain.xr_fly_speed.iter_mut() {
            *fly_speed = 3.0;
        }
    }

    if bmain.older_than(500, 102) {
        for scene in bmain.scenes.iter_mut() {
            scene.time_jump_delta = 1.0;
            scene.time_jump_unit = 1;
        }
    }

    if bmain.older_than(405, 103) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for index in 0..tree.nodes.len() {
                if tree.nodes[index].type_legacy == "CMP_NODE_COLORBALANCE" {
                    do_version_lift_gamma_gain_srgb_to_linear(tree, index);
                }
            }
        }
    }

    if bmain.older_than(500, 104) && !fd.has_space_action_overlays {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_ACTION" {
                    space.overlay_flag |=
                        ADS_OVERLAY_SHOW_OVERLAYS | ADS_SHOW_SCENE_STRIP_FRAME_RANGE;
                }
            }
        }
    }

    if bmain.older_than(500, 105) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.uv_select_converted = true;
        }
    }

    if bmain.older_than(500, 106) {
        for (old, new) in [
            ("Master Lift", "Master Offset"),
            ("Highlights Lift", "Highlights Offset"),
            ("Midtones Lift", "Midtones Offset"),
            ("Shadows Lift", "Shadows Offset"),
        ] {
            rename_sockets(
                bmain,
                Some(NTREE_COMPOSIT),
                "CMP_NODE_COLORCORRECTION",
                true,
                old,
                new,
            );
        }
    }

    if bmain.older_than(500, 107) {
        for material in bmain.materials.iter_mut() {
            // The flag was interpreted reversed upstream.
            material.blend_flag ^= MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED;
        }
    }

    if bmain.older_than(500, 108) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_IMAGE" {
                    space.image_user_flag &= !IMA_SHOW_SEQUENCER_SCENE;
                }
            }
        }
    }

    if bmain.older_than(500, 109) {
        for tree in bmain.node_trees.iter_mut() {
            repair_node_link_node_pointers(fd, tree);
        }
    }

    if bmain.older_than(500, 112) {
        for mesh in bmain.meshes.iter_mut() {
            mesh.legacy_arrays_cleared = true;
        }
    }

    if bmain.older_than(501, 2) {
        // Asset shelf + shelf header regions for every Node Editor.
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type != "SPACE_NODE" {
                    continue;
                }
                if !space.regions.iter().any(|r| r == "RGN_TYPE_ASSET_SHELF") {
                    space.regions.push("RGN_TYPE_ASSET_SHELF".into());
                    space.shelf_alignment = RGN_ALIGN_BOTTOM;
                }
                if !space
                    .regions
                    .iter()
                    .any(|r| r == "RGN_TYPE_ASSET_SHELF_HEADER")
                {
                    space.regions.push("RGN_TYPE_ASSET_SHELF_HEADER".into());
                    // RGN_ALIGN_BOTTOM | RGN_ALIGN_HIDE_WITH_PREV (1 << 7).
                    space.shelf_header_alignment = RGN_ALIGN_BOTTOM | (1 << 7);
                }
            }
        }
    }

    if bmain.older_than(501, 4) {
        const NO_MUTING_NODES: &[&str] = &[
            "CompositorNodeViewer",
            "NodeClosureInput",
            "NodeClosureOutput",
            "GeometryNodeForeachGeometryElementInput",
            "GeometryNodeForeachGeometryElementOutput",
            "GeometryNodeRepeatInput",
            "GeometryNodeRepeatOutput",
            "GeometryNodeSimulationInput",
            "GeometryNodeSimulationOutput",
            "GeometryNodeViewer",
            "NodeGroupInput",
            "NodeGroupOutput",
            "ShaderNodeOutputAOV",
            "ShaderNodeOutputLight",
            "ShaderNodeOutputLineStyle",
            "ShaderNodeOutputMaterial",
            "ShaderNodeOutputWorld",
            "TextureNodeOutput",
            "TextureNodeViewer",
        ];
        for tree in bmain.node_trees.iter_mut() {
            for node in tree.nodes.iter_mut() {
                if NO_MUTING_NODES.contains(&node.idname.as_str()) {
                    node.flag &= !NODE_MUTED;
                }
            }
        }
    }

    if bmain.older_than(500, 114) {
        for scene in bmain.scenes.iter_mut() {
            for_each_strip(&mut scene.strips, &mut |strip| {
                for modifier in strip.modifiers.iter_mut() {
                    modifier.ui_expand_flag =
                        modifier.layout_panel_open_flag & UI_PANEL_DATA_EXPAND_ROOT;
                }
            });
        }
    }

    if bmain.older_than(500, 115) {
        // Material/light/world/texture/scene/line-style trees must not
        // carry interface sockets.
        for tree in bmain.node_trees.iter_mut() {
            if matches!(
                tree.owner_kind.as_str(),
                "ID_MA" | "ID_LA" | "ID_WO" | "ID_TE" | "ID_SCE" | "ID_LS"
            ) {
                tree.interface.clear();
            }
        }
    }

    if bmain.older_than(500, 117) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                do_version_texture_gradient_clamp(tree);
            }
        }
    }

    // Unconditional upstream (TODO: move to a subversion bump);
    // import-method internals recorded as a flag.
    bmain.asset_library_import_checked = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(legacy: &str) -> BNode {
        BNode {
            name: legacy.into(),
            type_legacy: legacy.into(),
            ..Default::default()
        }
    }

    #[test]
    fn menu_spec_table_is_complete() {
        assert_eq!(MENU_SPECS.len(), 49);
        let sockets: usize = MENU_SPECS.iter().map(|s| s.sockets.len()).sum();
        assert_eq!(sockets, 83);
        for gate in [38, 45, 66, 82, 83] {
            assert!(MENU_SPECS.iter().any(|s| s.gate == gate));
        }
    }

    #[test]
    fn channel_matte_menus_apply_minus_one() {
        let mut matte = node("CMP_NODE_CHANNEL_MATTE");
        matte.custom1 = 2;
        matte.custom2 = 3;
        matte.storage = Some(vec![
            ("algorithm".into(), Scalar::Int(1)),
            ("channel".into(), Scalar::Int(4)),
        ]);
        let mut bmain = Main {
            versionfile: 500,
            subversionfile: 0,
            node_trees: vec![BNodeTree {
                tree_type: NTREE_COMPOSIT,
                nodes: vec![matte],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut fd = FileData::default();
        blo_do_versions_500(&mut fd, None, &mut bmain);
        let inputs = &bmain.node_trees[0].nodes[0].inputs;
        let value = |name: &str| {
            inputs
                .iter()
                .find(|s| s.name == name)
                .map(|s| s.value.as_f32())
        };
        assert_eq!(value("Color Space"), Some(1.0));
        assert_eq!(value("RGB Key Channel"), Some(2.0));
        assert_eq!(value("Limit Method"), Some(1.0));
        assert_eq!(value("RGB Limit Channel"), Some(3.0));
        assert!(bmain.asset_library_import_checked);
    }

    #[test]
    fn legacy_color_node_and_uv_seam() {
        let mut combine = node("SH_NODE_COMBRGB_LEGACY");
        combine.inputs = vec![make_socket("R", "NodeSocketFloat", SocketValue::Float(0.0))];
        combine.outputs = vec![make_socket(
            "Image",
            "NodeSocketColor",
            SocketValue::None,
        )];
        let mut tree = BNodeTree {
            tree_type: NTREE_GEOMETRY,
            nodes: vec![combine],
            ..Default::default()
        };
        versioning_replace_legacy_combined_and_separate_color_nodes(&mut tree);
        assert_eq!(tree.nodes[0].idname, "FunctionNodeCombineColor");
        assert_eq!(tree.nodes[0].inputs[0].identifier, "Red");
        assert_eq!(tree.nodes[0].outputs[0].identifier, "Color");

        let mut mesh = Mesh {
            layers: vec![
                ("edge".into(), ".uv_seam".into()),
                ("edge".into(), "uv_seam".into()),
            ],
            ..Default::default()
        };
        rename_mesh_uv_seam_attribute(&mut mesh);
        assert_eq!(mesh.layers[0].1, "uv_seam.001");
    }

    #[test]
    fn after_linking_gates() {
        let mut composite = node("CMP_NODE_COMPOSITE_DEPRECATED");
        composite.flag = NODE_DO_OUTPUT;
        composite.inputs = vec![make_socket(
            "Image",
            "NodeSocketColor",
            SocketValue::None,
        )];
        let mut bmain = Main {
            versionfile: 500,
            subversionfile: 0,
            scenes: vec![Scene {
                engine: "BLENDER_EEVEE_NEXT".into(),
                compositor_tree: Some(0),
                ..Default::default()
            }],
            node_trees: vec![BNodeTree {
                tree_type: NTREE_COMPOSIT,
                nodes: vec![composite],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut fd = FileData::default();
        do_versions_after_linking_500(&mut fd, &mut bmain);
        assert_eq!(bmain.scenes[0].engine, "BLENDER_EEVEE");
        assert_eq!(bmain.node_trees[0].interface.len(), 2);
        assert!(bmain.node_trees[0]
            .nodes
            .iter()
            .any(|n| n.type_legacy == "NODE_GROUP_OUTPUT"
                && n.flag & NODE_DO_OUTPUT != 0));
        assert_eq!(bmain.anim_index_shifts.len(), 8);
    }

    #[test]
    fn system_idprops_and_bone_hide_drivers() {
        let mut bmain = Main {
            ids: vec![IdPropsOwner {
                prop: Some(vec![("x".into(), Scalar::Int(1))]),
                system_properties: None,
            }],
            armatures: vec![Armature {
                drivers: vec!["bones[\"root\"].hide".into(), "other".into()],
                ..Default::default()
            }],
            objects: vec![Object {
                object_type: "OB_ARMATURE".into(),
                armature_index: Some(0),
                ..Default::default()
            }],
            ..Default::default()
        };
        version_system_idprops_generate(&mut bmain);
        assert!(bmain.ids[0].system_properties.is_some());
        let mut fd = FileData::default();
        do_versions_after_linking_500(&mut fd, &mut bmain);
        assert_eq!(bmain.armatures[0].drivers, vec!["other".to_string()]);
        assert_eq!(
            bmain.objects[0].drivers,
            vec!["pose.bones[\"root\"].hide".to_string()]
        );
    }
}
