//! Rust port of upstream `source/blender/blenloader/intern/versioning_405.cc`.
//!
//! Versioning for files older than Blender 4.5 subversions, over stand-in
//! DNA. The bulk of the original is compositor node options becoming
//! inputs (42 nodes, 143 sockets) plus the matching animation RNA-path
//! rewrites (156); those are encoded below as extracted data tables
//! (`OPTION_SPECS`) applied by one engine, exactly as upstream repeats
//! the same shape per node. Graph rewrites (alpha/premultiply/gamma/
//! relative-size insertions, Curve to Mesh scale, subdivision clamp)
//! and all non-node gates are implemented as logic.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_405.cc";
pub const ORIGINAL_LINES: u32 = 5899;
pub const STATUS: &str =
    "written-partial: RNA property resolution for F-Curve autoflags, Cycles ID-property lookup and UTF-8 slot-name stripping internals omitted; represented over stand-in fields";

pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_GEOMETRY: i32 = 2;
pub const FMODIFIER_TYPE_NOISE: i32 = 6;
pub const NURBS_KNOT_MODE_NORMAL: i32 = 0;
pub const NURBS_KNOT_MODE_CUSTOM: i32 = 3;
pub const CMP_NODE_MASK_FLAG_NO_FEATHER: i32 = 1 << 1;
pub const CMP_NODE_MASK_FLAG_MOTION_BLUR: i32 = 1 << 2;
pub const CMP_CHAN_RGB: i32 = 1;
pub const CMP_CHAN_A: i32 = 2;
pub const CMP_NODE_OUTPUT_IGNORE_ALPHA: i32 = 1;
pub const CMP_NODE_SCALE_RENDER_SIZE: i32 = 3;
pub const CMP_NODE_INTERPOLATION_BILINEAR: i32 = 1;
pub const CMP_NODE_INTERPOLATION_ANISOTROPIC: i32 = 2;
pub const CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA: i32 = 0;
pub const CMP_NODE_ALPHA_CONVERT_PREMULTIPLY: i32 = 0;
pub const CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY: i32 = 1;
pub const STRIP_TYPE_OVERDROP_REMOVED: i32 = 15;
pub const STRIP_TYPE_ALPHAOVER: i32 = 16;
pub const STRIP_BLEND_OVERDROP_REMOVED: i32 = 15;
pub const STRIP_BLEND_ALPHAOVER: i32 = 16;
pub const CD_PROP_FLOAT: i32 = 47;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_PROP_FLOAT3: i32 = 50;
pub const VOLUME_GRID_FLOAT: i32 = 2;
pub const VOLUME_GRID_VECTOR_FLOAT: i32 = 7;
pub const SI_NO_DRAW_TEXPAINT: i32 = 1 << 25;
pub const SI_NO_DRAW_UV_GUIDE: i32 = 1 << 31;
pub const SEQ_DRAW_UNUSED_0: i32 = 1 << 0;
pub const BRUSH_INVERT_TO_SCRAPE_FILL: i32 = 1 << 1;
pub const BRUSH_ORIGINAL_PLANE: i32 = 1 << 6;
pub const BRUSH_ORIGINAL_NORMAL: i32 = 1 << 15;
pub const BRUSH_PLANE_TRIM: i32 = 1 << 26;
pub const BRUSH_PLANE_INVERT_DISPLACEMENT: i32 = 0;
pub const BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH: i32 = 1;
pub const SCULPT_BRUSH_TYPE_FLATTEN: i32 = 10;
pub const SCULPT_BRUSH_TYPE_FILL: i32 = 11;
pub const SCULPT_BRUSH_TYPE_SCRAPE: i32 = 12;
pub const SCULPT_BRUSH_TYPE_PLANE: i32 = 13;
pub const NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY: i32 = 1 << 5;
pub const STRUCTURE_AUTO: i32 = 0;
pub const STRUCTURE_SINGLE: i32 = 1;
pub const BONE_CONNECTED: i32 = 1 << 4;
pub const ARM_DRAW_TYPE_ARMATURE_DEFINED: i32 = 0;
pub const OB_CURVES_LEGACY: i32 = 1;
pub const OB_FONT: i32 = 2;
pub const OB_SURF: i32 = 3;

/// Legacy storage field value stand-in.
#[derive(Debug, Clone, PartialEq)]
pub enum Scalar {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vec([f32; 4]),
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
    pub dimensions: i32,
    pub file_path: String,
}

#[derive(Debug, Clone, Default)]
pub struct BNode {
    pub name: String,
    pub idname: String,
    pub type_legacy: String,
    pub flag: i32,
    pub custom1: i32,
    pub custom2: i32,
    pub custom3: f32,
    pub custom4: f32,
    pub parent: Option<String>,
    pub location: [f32; 2],
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub storage: Option<Vec<(String, Scalar)>>,
    pub inputs: Vec<BNodeSocket>,
    pub outputs: Vec<BNodeSocket>,
}
impl BNode {
    pub fn storage_field(&self, name: &str) -> Option<&Scalar> {
        self.storage
            .as_ref()
            .and_then(|fields| fields.iter().find(|(n, _)| n == name).map(|(_, v)| v))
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
    pub has_socket_data: bool,
    pub dimensions: i32,
    pub structure_type: i32,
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
    pub fcurves: Vec<FCurve>,
}

#[derive(Debug, Clone, Default)]
pub struct FModifier {
    pub modifier_type: i32,
    pub legacy_noise: bool,
    pub offset: f32,
    pub size: f32,
}
#[derive(Debug, Clone, Default)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub values: Vec<f32>,
    pub modifiers: Vec<FModifier>,
    pub autoflags_property_type: Option<String>,
}
#[derive(Debug, Clone, Default)]
pub struct NlaStrip {
    pub fcurves: Vec<FCurve>,
    pub children: Vec<NlaStrip>,
}
#[derive(Debug, Clone, Default)]
pub struct AnimData {
    pub drivers: Vec<FCurve>,
    pub nla_strips: Vec<NlaStrip>,
}
#[derive(Debug, Clone, Default)]
pub struct Action {
    pub fcurves: Vec<FCurve>,
    /// (slot has users, resolved property types per fcurve index)
    pub slot_users: usize,
    pub resolved_property_types: Vec<Option<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct CurvesGeometry {
    pub has_custom_knots: bool,
    pub knot_modes: Option<Vec<i32>>,
    pub custom_knots_resized: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Brush {
    pub tip_scale_x: f32,
    pub sculpt_brush_type: i32,
    pub flag: i32,
    pub plane_height: f32,
    pub plane_depth: f32,
    pub plane_offset: f32,
    pub plane_trim: f32,
    pub area_radius_factor: f32,
    pub plane_inversion_mode: i32,
    pub stabilize_normal: f32,
    pub stabilize_plane: f32,
    pub has_gpencil_settings: bool,
    pub gp_flag2: i32,
    pub color_jitter_flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub snap_flag_seq: i32,
    pub sequencer_snap_mode: i32,
    pub gp_smaa_threshold: f32,
    pub gp_smaa_threshold_render: f32,
    pub gp_aa_samples: i32,
    pub ppm_factor: f32,
    pub ppm_base: f32,
    pub render_pic: String,
    pub tree_index: Option<usize>,
    pub strips: Vec<Strip>,
    pub jitter_curves: [bool; 3],
    pub snap_playhead_mode: i32,
    pub snap_step_frames: i32,
    pub snap_step_seconds: f32,
    pub playhead_snap_distance: f32,
}
#[derive(Debug, Clone, Default)]
pub struct Strip {
    pub strip_type: i32,
    pub blend_mode: i32,
    pub children: Vec<Strip>,
}
#[derive(Debug, Clone, Default)]
pub struct Space {
    pub space_type: String,
    pub flag: i32,
    pub uv_face_opacity: f32,
    pub visible_tabs: u32,
    pub asset_import_flags: i32,
    pub has_asset_params: bool,
    pub list_thumbnail_size: i32,
    pub list_column_size: i32,
    pub asset_list_thumbnail_size: i32,
    pub asset_list_column_size: i32,
    pub asset_details_flags: i32,
    pub has_params: bool,
    pub seq_keepzoom: i32,
    pub seq_keepofs: i32,
    pub seq_v2d_flag: i32,
    pub seq_draw_flag: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub name: String,
    pub spaces: Vec<Space>,
}
#[derive(Debug, Clone, Default)]
pub struct Object {
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub shadow_terminator_shading_offset: f32,
    pub cycles_geometry_offset: Option<f32>,
    pub cycles_shading_offset: Option<f32>,
    pub soft_fuzzyness: Option<i32>,
}
#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub parent: Option<usize>,
    pub flag: i32,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub drawtype: i32,
}
#[derive(Debug, Clone, Default)]
pub struct Armature {
    pub bones: Vec<Bone>,
    pub edit_bones: Vec<Bone>,
}
#[derive(Debug, Clone, Default)]
pub struct Curve {
    pub ob_type: i32,
    pub has_vfont: bool,
    pub nurb_pntsv: Vec<i32>,
}
#[derive(Debug, Clone, Default)]
pub struct Light {
    pub temperature: f32,
}
#[derive(Debug, Clone, Default)]
pub struct Image {
    pub render_slot_names: Vec<String>,
}

#[derive(Debug, Default)]
pub struct FileData;
#[derive(Debug, Default)]
pub struct Library;

#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
    pub node_trees: Vec<BNodeTree>,
    pub actions: Vec<Action>,
    pub animdata: Vec<AnimData>,
    pub hair_curves: Vec<CurvesGeometry>,
    pub gp_drawings: Vec<CurvesGeometry>,
    pub brushes: Vec<Brush>,
    pub scenes: Vec<Scene>,
    pub screens: Vec<Screen>,
    pub objects: Vec<Object>,
    pub armatures: Vec<Armature>,
    pub curves: Vec<Curve>,
    pub lights: Vec<Light>,
    pub images: Vec<Image>,
    pub anim_index_shifts: Vec<(i32, String, i32, i32, i32)>,
}

impl Main {
    pub fn older_than(&self, ver: i32, subver: i32) -> bool {
        !(self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver))
    }
    pub fn atleast(&self, ver: i32, subver: i32) -> bool {
        !self.older_than(ver, subver)
    }
}

/// One converted node option: socket created from a legacy source
/// expression over `storage->field` / `node->customN`.
#[derive(Debug, Clone, Copy)]
pub struct SocketSpec {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub source: &'static str,
}
/// One animation RNA-path rewrite for a converted option.
#[derive(Debug, Clone, Copy)]
pub struct AnimSpec {
    pub suffix: &'static str,
    pub input: i32,
    pub array_index: i32,
    pub transform: &'static str,
}
#[derive(Debug, Clone, Copy)]
pub struct OptionSpec {
    pub gate: i32,
    pub anim_gate: i32,
    pub legacy: &'static str,
    pub func: &'static str,
    pub requires_storage: bool,
    pub delete_storage: bool,
    pub sockets: &'static [SocketSpec],
    pub anim: &'static [AnimSpec],
}

pub static OPTION_SPECS: &[OptionSpec] = &[
    OptionSpec { gate: 21, anim_gate: 20, legacy: "CMP_NODE_GLARE", func: "do_version_glare_node_star_45_option_to_input", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Diagonal Star", identifier: "Diagonal", socket_type: "SOCK_BOOLEAN", source: "storage->star_45" },
    ], anim: &[
        AnimSpec { suffix: "use_rotate_45", input: 14, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 22, anim_gate: 22, legacy: "CMP_NODE_BOKEHIMAGE", func: "do_version_bokeh_image_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Flaps", identifier: "Flaps", socket_type: "SOCK_INT", source: "storage->flaps" },
        SocketSpec { name: "Angle", identifier: "Angle", socket_type: "SOCK_FLOAT", source: "storage->angle" },
        SocketSpec { name: "Roundness", identifier: "Roundness", socket_type: "SOCK_FLOAT", source: "storage->rounding" },
        SocketSpec { name: "Catadioptric Size", identifier: "Catadioptric Size", socket_type: "SOCK_FLOAT", source: "storage->catadioptric" },
        SocketSpec { name: "Color Shift", identifier: "Color Shift", socket_type: "SOCK_FLOAT", source: "storage->lensshift" },
    ], anim: &[
        AnimSpec { suffix: "flaps", input: 0, array_index: -1, transform: "" },
        AnimSpec { suffix: "angle", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "rounding", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "catadioptric", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "shift", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 23, anim_gate: 23, legacy: "CMP_NODE_TIME", func: "do_version_time_curve_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Start Frame", identifier: "Start Frame", socket_type: "SOCK_INT", source: "node->custom1" },
        SocketSpec { name: "End Frame", identifier: "End Frame", socket_type: "SOCK_INT", source: "node->custom2" },
    ], anim: &[
        AnimSpec { suffix: "frame_start", input: 0, array_index: -1, transform: "" },
        AnimSpec { suffix: "frame_end", input: 1, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 24, anim_gate: 24, legacy: "CMP_NODE_MASK", func: "do_version_mask_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Size X", identifier: "Size X", socket_type: "SOCK_INT", source: "storage->size_x" },
        SocketSpec { name: "Size Y", identifier: "Size Y", socket_type: "SOCK_INT", source: "storage->size_y" },
        SocketSpec { name: "Feather", identifier: "Feather", socket_type: "SOCK_BOOLEAN", source: "!( node->custom1 & CMP_NODE_MASK_FLAG_NO_FEATHER)" },
        SocketSpec { name: "Motion Blur", identifier: "Motion Blur", socket_type: "SOCK_BOOLEAN", source: "bool( node->custom1 & CMP_NODE_MASK_FLAG_MOTION_BLUR)" },
        SocketSpec { name: "Motion Blur Samples", identifier: "Samples", socket_type: "SOCK_INT", source: "node->custom2" },
        SocketSpec { name: "Motion Blur Shutter", identifier: "Shutter", socket_type: "SOCK_FLOAT", source: "node->custom3" },
    ], anim: &[
        AnimSpec { suffix: "size_x", input: 0, array_index: -1, transform: "" },
        AnimSpec { suffix: "size_y", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_feather", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_motion_blur", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "motion_blur_samples", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "motion_blur_shutter", input: 5, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 25, anim_gate: 25, legacy: "CMP_NODE_SWITCH", func: "do_version_switch_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Switch", identifier: "Switch", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1)" },
    ], anim: &[
        AnimSpec { suffix: "check", input: 0, array_index: -1, transform: "" },
        AnimSpec { suffix: "inputs[0].default_value", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "inputs[1].default_value", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 26, anim_gate: 26, legacy: "CMP_NODE_SPLIT", func: "do_version_split_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Factor", identifier: "Factor", socket_type: "SOCK_FLOAT", source: "node->custom1 / 100.0f" },
    ], anim: &[
        AnimSpec { suffix: "factor", input: 0, array_index: -1, transform: "value / 100.0f" },
        AnimSpec { suffix: "inputs[0].default_value", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "inputs[1].default_value", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 27, anim_gate: 27, legacy: "CMP_NODE_INVERT", func: "do_version_invert_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Invert Color", identifier: "Invert Color", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & CMP_CHAN_RGB)" },
        SocketSpec { name: "Invert Alpha", identifier: "Invert Alpha", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & CMP_CHAN_A)" },
    ], anim: &[
        AnimSpec { suffix: "invert_rgb", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "invert_alpha", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 28, anim_gate: 28, legacy: "CMP_NODE_ZCOMBINE", func: "do_version_z_combine_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Use Alpha", identifier: "Use Alpha", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1)" },
        SocketSpec { name: "Anti-Alias", identifier: "Anti-Alias", socket_type: "SOCK_BOOLEAN", source: "!bool(node->custom2)" },
    ], anim: &[
        AnimSpec { suffix: "use_alpha", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_antialias_z", input: 5, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 29, anim_gate: 29, legacy: "CMP_NODE_TONEMAP", func: "do_version_tone_map_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Key", identifier: "Key", socket_type: "SOCK_FLOAT", source: "storage->key" },
        SocketSpec { name: "Balance", identifier: "Balance", socket_type: "SOCK_FLOAT", source: "storage->offset" },
        SocketSpec { name: "Gamma", identifier: "Gamma", socket_type: "SOCK_FLOAT", source: "storage->gamma" },
        SocketSpec { name: "Intensity", identifier: "Intensity", socket_type: "SOCK_FLOAT", source: "storage->f" },
        SocketSpec { name: "Contrast", identifier: "Contrast", socket_type: "SOCK_FLOAT", source: "storage->m" },
        SocketSpec { name: "Light Adaptation", identifier: "Light Adaptation", socket_type: "SOCK_FLOAT", source: "storage->a" },
        SocketSpec { name: "Chromatic Adaptation", identifier: "Chromatic Adaptation", socket_type: "SOCK_FLOAT", source: "storage->c" },
    ], anim: &[
        AnimSpec { suffix: "key", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "offset", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "gamma", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "intensity", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "contrast", input: 5, array_index: -1, transform: "" },
        AnimSpec { suffix: "adaptation", input: 6, array_index: -1, transform: "" },
        AnimSpec { suffix: "correction", input: 7, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 30, anim_gate: 30, legacy: "CMP_NODE_DILATEERODE", func: "do_version_dilate_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_INT", source: "node->custom2" },
        SocketSpec { name: "Falloff Size", identifier: "Falloff Size", socket_type: "SOCK_FLOAT", source: "node->custom3" },
    ], anim: &[
        AnimSpec { suffix: "distance", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "edge", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 31, anim_gate: 31, legacy: "CMP_NODE_INPAINT", func: "do_version_inpaint_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_INT", source: "node->custom2" },
    ], anim: &[
        AnimSpec { suffix: "distance", input: 1, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 32, anim_gate: 32, legacy: "CMP_NODE_PIXELATE", func: "do_version_pixelate_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_INT", source: "node->custom1" },
    ], anim: &[
        AnimSpec { suffix: "pixel_size", input: 1, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 33, anim_gate: 33, legacy: "CMP_NODE_KUWAHARA", func: "do_version_kuwahara_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Uniformity", identifier: "Uniformity", socket_type: "SOCK_INT", source: "storage->uniformity" },
        SocketSpec { name: "Sharpness", identifier: "Sharpness", socket_type: "SOCK_FLOAT", source: "storage->sharpness" },
        SocketSpec { name: "Eccentricity", identifier: "Eccentricity", socket_type: "SOCK_FLOAT", source: "storage->eccentricity" },
        SocketSpec { name: "High Precision", identifier: "High Precision", socket_type: "SOCK_BOOLEAN", source: "storage->high_precision" },
    ], anim: &[
        AnimSpec { suffix: "uniformity", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "sharpness", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "eccentricity", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "high_precision", input: 5, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 34, anim_gate: 34, legacy: "CMP_NODE_DESPECKLE", func: "do_version_despeckle_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Color Threshold", identifier: "Color Threshold", socket_type: "SOCK_FLOAT", source: "node->custom3" },
        SocketSpec { name: "Neighbor Threshold", identifier: "Neighbor Threshold", socket_type: "SOCK_FLOAT", source: "node->custom4" },
    ], anim: &[
        AnimSpec { suffix: "threshold", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "threshold_neighbor", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 35, anim_gate: 35, legacy: "CMP_NODE_DENOISE", func: "do_version_denoise_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "HDR", identifier: "HDR", socket_type: "SOCK_BOOLEAN", source: "storage->hdr" },
    ], anim: &[
        AnimSpec { suffix: "use_hdr", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 36, anim_gate: 36, legacy: "CMP_NODE_ANTIALIASING", func: "do_version_anti_alias_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Threshold", identifier: "Threshold", socket_type: "SOCK_FLOAT", source: "storage->threshold" },
        SocketSpec { name: "Contrast Limit", identifier: "Contrast Limit", socket_type: "SOCK_FLOAT", source: "storage->contrast_limit * 10.0f" },
        SocketSpec { name: "Corner Rounding", identifier: "Corner Rounding", socket_type: "SOCK_FLOAT", source: "storage->corner_rounding" },
    ], anim: &[
        AnimSpec { suffix: "threshold", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "contrast_limit", input: 2, array_index: -1, transform: "value * 10.0f" },
        AnimSpec { suffix: "corner_rounding", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 37, anim_gate: 37, legacy: "CMP_NODE_VECBLUR", func: "do_version_vector_blur_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Samples", identifier: "Samples", socket_type: "SOCK_INT", source: "storage->samples" },
        SocketSpec { name: "Shutter", identifier: "Shutter", socket_type: "SOCK_FLOAT", source: "storage->fac * 2.0f" },
    ], anim: &[
        AnimSpec { suffix: "samples", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "factor", input: 4, array_index: -1, transform: "value * 2.0f" },
    ] },
    OptionSpec { gate: 38, anim_gate: 38, legacy: "CMP_NODE_CHANNEL_MATTE", func: "do_version_channel_matte_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Minimum", identifier: "Minimum", socket_type: "SOCK_FLOAT", source: "storage->t2" },
        SocketSpec { name: "Maximum", identifier: "Maximum", socket_type: "SOCK_FLOAT", source: "storage->t1" },
    ], anim: &[
        AnimSpec { suffix: "limit_min", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "limit_max", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 39, anim_gate: 39, legacy: "CMP_NODE_CHROMA_MATTE", func: "do_version_chroma_matte_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Minimum", identifier: "Minimum", socket_type: "SOCK_FLOAT", source: "storage->t2" },
        SocketSpec { name: "Maximum", identifier: "Maximum", socket_type: "SOCK_FLOAT", source: "storage->t1" },
        SocketSpec { name: "Falloff", identifier: "Falloff", socket_type: "SOCK_FLOAT", source: "storage->fstrength" },
    ], anim: &[
        AnimSpec { suffix: "threshold", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "tolerance", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "gain", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 40, anim_gate: 40, legacy: "CMP_NODE_COLOR_MATTE", func: "do_version_color_matte_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Hue", identifier: "Hue", socket_type: "SOCK_FLOAT", source: "storage->t1" },
        SocketSpec { name: "Saturation", identifier: "Saturation", socket_type: "SOCK_FLOAT", source: "storage->t2" },
        SocketSpec { name: "Value", identifier: "Value", socket_type: "SOCK_FLOAT", source: "storage->t3" },
    ], anim: &[
        AnimSpec { suffix: "color_hue", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "color_saturation", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "color_value", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 41, anim_gate: 41, legacy: "CMP_NODE_DIFF_MATTE", func: "do_version_difference_matte_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Tolerance", identifier: "Tolerance", socket_type: "SOCK_FLOAT", source: "storage->t1" },
        SocketSpec { name: "Falloff", identifier: "Falloff", socket_type: "SOCK_FLOAT", source: "storage->t2" },
    ], anim: &[
        AnimSpec { suffix: "tolerance", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "falloff", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 42, anim_gate: 42, legacy: "CMP_NODE_DIST_MATTE", func: "do_version_distance_matte_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Tolerance", identifier: "Tolerance", socket_type: "SOCK_FLOAT", source: "storage->t1" },
        SocketSpec { name: "Falloff", identifier: "Falloff", socket_type: "SOCK_FLOAT", source: "storage->t2" },
    ], anim: &[
        AnimSpec { suffix: "tolerance", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "falloff", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 43, anim_gate: 43, legacy: "CMP_NODE_LUMA_MATTE", func: "do_version_luminance_matte_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Minimum", identifier: "Minimum", socket_type: "SOCK_FLOAT", source: "storage->t2" },
        SocketSpec { name: "Maximum", identifier: "Maximum", socket_type: "SOCK_FLOAT", source: "storage->t1" },
    ], anim: &[
        AnimSpec { suffix: "limit_min", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "limit_max", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 44, anim_gate: 44, legacy: "CMP_NODE_COLOR_SPILL", func: "do_version_color_spill_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Limit Strength", identifier: "Limit Strength", socket_type: "SOCK_FLOAT", source: "storage->limscale" },
        SocketSpec { name: "Use Spill Strength", identifier: "Use Spill Strength", socket_type: "SOCK_BOOLEAN", source: "bool(storage->unspill)" },
        SocketSpec { name: "Spill Strength", identifier: "Spill Strength", socket_type: "SOCK_RGBA", source: "vec[storage->uspillr,storage->uspillg,storage->uspillb]" },
    ], anim: &[
        AnimSpec { suffix: "ratio", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_unspill", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "unspill_red", input: 4, array_index: 0, transform: "" },
        AnimSpec { suffix: "unspill_green", input: 4, array_index: 1, transform: "" },
        AnimSpec { suffix: "unspill_blue", input: 4, array_index: 2, transform: "" },
    ] },
    OptionSpec { gate: 45, anim_gate: 45, legacy: "CMP_NODE_KEYINGSCREEN", func: "do_version_keying_screen_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Smoothness", identifier: "Smoothness", socket_type: "SOCK_FLOAT", source: "storage->smoothness" },
    ], anim: &[
        AnimSpec { suffix: "smoothness", input: 0, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 47, anim_gate: 47, legacy: "CMP_NODE_KEYING", func: "do_version_keying_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Preprocess Blur Size", identifier: "Preprocess Blur Size", socket_type: "SOCK_INT", source: "storage->blur_pre" },
        SocketSpec { name: "Key Balance", identifier: "Key Balance", socket_type: "SOCK_FLOAT", source: "storage->screen_balance" },
        SocketSpec { name: "Edge Search Size", identifier: "Edge Search Size", socket_type: "SOCK_INT", source: "storage->edge_kernel_radius" },
        SocketSpec { name: "Edge Tolerance", identifier: "Edge Tolerance", socket_type: "SOCK_FLOAT", source: "storage->edge_kernel_tolerance" },
        SocketSpec { name: "Black Level", identifier: "Black Level", socket_type: "SOCK_FLOAT", source: "storage->clip_black" },
        SocketSpec { name: "White Level", identifier: "White Level", socket_type: "SOCK_FLOAT", source: "storage->clip_white" },
        SocketSpec { name: "Postprocess Blur Size", identifier: "Postprocess Blur Size", socket_type: "SOCK_INT", source: "storage->blur_post" },
        SocketSpec { name: "Postprocess Dilate Size", identifier: "Postprocess Dilate Size", socket_type: "SOCK_INT", source: "storage->dilate_distance" },
        SocketSpec { name: "Postprocess Feather Size", identifier: "Postprocess Feather Size", socket_type: "SOCK_INT", source: "storage->feather_distance" },
        SocketSpec { name: "Despill Strength", identifier: "Despill Strength", socket_type: "SOCK_FLOAT", source: "storage->despill_factor" },
        SocketSpec { name: "Despill Balance", identifier: "Despill Balance", socket_type: "SOCK_FLOAT", source: "storage->despill_balance" },
    ], anim: &[
        AnimSpec { suffix: "blur_pre", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "screen_balance", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "clip_black", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "clip_white", input: 5, array_index: -1, transform: "" },
        AnimSpec { suffix: "edge_kernel_radius", input: 6, array_index: -1, transform: "" },
        AnimSpec { suffix: "edge_kernel_tolerance", input: 7, array_index: -1, transform: "" },
        AnimSpec { suffix: "blur_post", input: 10, array_index: -1, transform: "" },
        AnimSpec { suffix: "dilate_distance", input: 11, array_index: -1, transform: "" },
        AnimSpec { suffix: "feather_distance", input: 12, array_index: -1, transform: "" },
        AnimSpec { suffix: "despill_factor", input: 13, array_index: -1, transform: "" },
        AnimSpec { suffix: "despill_balance", input: 14, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 48, anim_gate: 48, legacy: "CMP_NODE_ID_MASK", func: "do_version_id_mask_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Index", identifier: "Index", socket_type: "SOCK_INT", source: "node->custom1" },
        SocketSpec { name: "Anti-Alias", identifier: "Anti-Alias", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom2)" },
    ], anim: &[
        AnimSpec { suffix: "index", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_antialiasing", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 49, anim_gate: 49, legacy: "CMP_NODE_STABILIZE2D", func: "do_version_stabilize_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Invert", identifier: "Invert", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom2)" },
    ], anim: &[
        AnimSpec { suffix: "invert", input: 1, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 50, anim_gate: 50, legacy: "CMP_NODE_PLANETRACKDEFORM", func: "do_version_plane_track_deform_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Motion Blur", identifier: "Motion Blur", socket_type: "SOCK_BOOLEAN", source: "bool(storage->flag)" },
        SocketSpec { name: "Motion Blur Samples", identifier: "Samples", socket_type: "SOCK_INT", source: "storage->motion_blur_samples" },
        SocketSpec { name: "Motion Blur Shutter", identifier: "Shutter", socket_type: "SOCK_FLOAT", source: "storage->motion_blur_shutter" },
    ], anim: &[
        AnimSpec { suffix: "use_motion_blur", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "motion_blur_samples", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "motion_blur_shutter", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 52, anim_gate: 52, legacy: "CMP_NODE_COLORCORRECTION", func: "do_version_color_correction_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Master Saturation", identifier: "Master Saturation", socket_type: "SOCK_FLOAT", source: "storage->master.saturation" },
        SocketSpec { name: "Master Contrast", identifier: "Master Contrast", socket_type: "SOCK_FLOAT", source: "storage->master.contrast" },
        SocketSpec { name: "Master Gamma", identifier: "Master Gamma", socket_type: "SOCK_FLOAT", source: "storage->master.gamma" },
        SocketSpec { name: "Master Gain", identifier: "Master Gain", socket_type: "SOCK_FLOAT", source: "storage->master.gain" },
        SocketSpec { name: "Master Lift", identifier: "Master Lift", socket_type: "SOCK_FLOAT", source: "storage->master.lift" },
        SocketSpec { name: "Shadows Saturation", identifier: "Shadows Saturation", socket_type: "SOCK_FLOAT", source: "storage->shadows.saturation" },
        SocketSpec { name: "Shadows Contrast", identifier: "Shadows Contrast", socket_type: "SOCK_FLOAT", source: "storage->shadows.contrast" },
        SocketSpec { name: "Shadows Gamma", identifier: "Shadows Gamma", socket_type: "SOCK_FLOAT", source: "storage->shadows.gamma" },
        SocketSpec { name: "Shadows Gain", identifier: "Shadows Gain", socket_type: "SOCK_FLOAT", source: "storage->shadows.gain" },
        SocketSpec { name: "Shadows Lift", identifier: "Shadows Lift", socket_type: "SOCK_FLOAT", source: "storage->shadows.lift" },
        SocketSpec { name: "Midtones Saturation", identifier: "Midtones Saturation", socket_type: "SOCK_FLOAT", source: "storage->midtones.saturation" },
        SocketSpec { name: "Midtones Contrast", identifier: "Midtones Contrast", socket_type: "SOCK_FLOAT", source: "storage->midtones.contrast" },
        SocketSpec { name: "Midtones Gamma", identifier: "Midtones Gamma", socket_type: "SOCK_FLOAT", source: "storage->midtones.gamma" },
        SocketSpec { name: "Midtones Gain", identifier: "Midtones Gain", socket_type: "SOCK_FLOAT", source: "storage->midtones.gain" },
        SocketSpec { name: "Midtones Lift", identifier: "Midtones Lift", socket_type: "SOCK_FLOAT", source: "storage->midtones.lift" },
        SocketSpec { name: "Highlights Saturation", identifier: "Highlights Saturation", socket_type: "SOCK_FLOAT", source: "storage->highlights.saturation" },
        SocketSpec { name: "Highlights Contrast", identifier: "Highlights Contrast", socket_type: "SOCK_FLOAT", source: "storage->highlights.contrast" },
        SocketSpec { name: "Highlights Gamma", identifier: "Highlights Gamma", socket_type: "SOCK_FLOAT", source: "storage->highlights.gamma" },
        SocketSpec { name: "Highlights Gain", identifier: "Highlights Gain", socket_type: "SOCK_FLOAT", source: "storage->highlights.gain" },
        SocketSpec { name: "Highlights Lift", identifier: "Highlights Lift", socket_type: "SOCK_FLOAT", source: "storage->highlights.lift" },
        SocketSpec { name: "Midtones Start", identifier: "Midtones Start", socket_type: "SOCK_FLOAT", source: "storage->startmidtones" },
        SocketSpec { name: "Midtones End", identifier: "Midtones End", socket_type: "SOCK_FLOAT", source: "storage->endmidtones" },
        SocketSpec { name: "Apply On Red", identifier: "Apply On Red", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & (1 << 0))" },
        SocketSpec { name: "Apply On Green", identifier: "Apply On Green", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & (1 << 1))" },
        SocketSpec { name: "Apply On Blue", identifier: "Apply On Blue", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & (1 << 2))" },
    ], anim: &[
        AnimSpec { suffix: "use_motion_blur", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "master_saturation", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "master_contrast", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "master_gamma", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "master_gain", input: 5, array_index: -1, transform: "" },
        AnimSpec { suffix: "master_lift", input: 6, array_index: -1, transform: "" },
        AnimSpec { suffix: "highlights_saturation", input: 7, array_index: -1, transform: "" },
        AnimSpec { suffix: "highlights_contrast", input: 8, array_index: -1, transform: "" },
        AnimSpec { suffix: "highlights_gamma", input: 9, array_index: -1, transform: "" },
        AnimSpec { suffix: "highlights_gain", input: 10, array_index: -1, transform: "" },
        AnimSpec { suffix: "highlights_lift", input: 11, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_saturation", input: 12, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_contrast", input: 13, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_gamma", input: 14, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_gain", input: 15, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_lift", input: 16, array_index: -1, transform: "" },
        AnimSpec { suffix: "shadows_saturation", input: 17, array_index: -1, transform: "" },
        AnimSpec { suffix: "shadows_contrast", input: 18, array_index: -1, transform: "" },
        AnimSpec { suffix: "shadows_gamma", input: 19, array_index: -1, transform: "" },
        AnimSpec { suffix: "shadows_gain", input: 20, array_index: -1, transform: "" },
        AnimSpec { suffix: "shadows_lift", input: 21, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_start", input: 22, array_index: -1, transform: "" },
        AnimSpec { suffix: "midtones_end", input: 23, array_index: -1, transform: "" },
        AnimSpec { suffix: "red", input: 24, array_index: -1, transform: "" },
        AnimSpec { suffix: "green", input: 25, array_index: -1, transform: "" },
        AnimSpec { suffix: "blue", input: 26, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 53, anim_gate: 53, legacy: "CMP_NODE_LENSDIST", func: "do_version_lens_distortion_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Jitter", identifier: "Jitter", socket_type: "SOCK_BOOLEAN", source: "bool(storage->jit)" },
        SocketSpec { name: "Fit", identifier: "Fit", socket_type: "SOCK_BOOLEAN", source: "bool(storage->fit)" },
    ], anim: &[
        AnimSpec { suffix: "use_jitter", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_fit", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_projector", input: -1, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 54, anim_gate: 54, legacy: "CMP_NODE_MASK_BOX", func: "do_version_box_mask_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Position", identifier: "Position", socket_type: "SOCK_VECTOR", source: "vec[storage->x,storage->y]" },
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_VECTOR", source: "vec[storage->width,storage->height]" },
        SocketSpec { name: "Rotation", identifier: "Rotation", socket_type: "SOCK_FLOAT", source: "storage->rotation" },
    ], anim: &[
        AnimSpec { suffix: "x", input: 2, array_index: 0, transform: "" },
        AnimSpec { suffix: "y", input: 2, array_index: 1, transform: "" },
        AnimSpec { suffix: "mask_width", input: 3, array_index: 0, transform: "" },
        AnimSpec { suffix: "mask_height", input: 3, array_index: 1, transform: "" },
        AnimSpec { suffix: "rotation", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 55, anim_gate: 55, legacy: "CMP_NODE_MASK_ELLIPSE", func: "do_version_ellipse_mask_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Position", identifier: "Position", socket_type: "SOCK_VECTOR", source: "vec[storage->x,storage->y]" },
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_VECTOR", source: "vec[storage->width,storage->height]" },
        SocketSpec { name: "Rotation", identifier: "Rotation", socket_type: "SOCK_FLOAT", source: "storage->rotation" },
    ], anim: &[
        AnimSpec { suffix: "x", input: 2, array_index: 0, transform: "" },
        AnimSpec { suffix: "y", input: 2, array_index: 1, transform: "" },
        AnimSpec { suffix: "mask_width", input: 3, array_index: 0, transform: "" },
        AnimSpec { suffix: "mask_height", input: 3, array_index: 1, transform: "" },
        AnimSpec { suffix: "rotation", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 58, anim_gate: 58, legacy: "CMP_NODE_SUNBEAMS_DEPRECATED", func: "do_version_sun_beams_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Source", identifier: "Source", socket_type: "SOCK_VECTOR", source: "vec[storage->source[0],storage->source[1]]" },
        SocketSpec { name: "Length", identifier: "Length", socket_type: "SOCK_FLOAT", source: "storage->ray_length" },
    ], anim: &[
        AnimSpec { suffix: "source", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "ray_length", input: 2, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 59, anim_gate: 59, legacy: "CMP_NODE_DBLUR", func: "do_version_directional_blur_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Samples", identifier: "Samples", socket_type: "SOCK_INT", source: "storage->iter" },
        SocketSpec { name: "Center", identifier: "Center", socket_type: "SOCK_VECTOR", source: "vec[storage->center_x,storage->center_y]" },
        SocketSpec { name: "Translation Amount", identifier: "Amount", socket_type: "SOCK_FLOAT", source: "storage->distance" },
        SocketSpec { name: "Translation Direction", identifier: "Direction", socket_type: "SOCK_FLOAT", source: "storage->angle" },
        SocketSpec { name: "Rotation", identifier: "Rotation", socket_type: "SOCK_FLOAT", source: "storage->spin" },
        SocketSpec { name: "Scale", identifier: "Scale", socket_type: "SOCK_FLOAT", source: "storage->zoom + 1.0f" },
    ], anim: &[
        AnimSpec { suffix: "iterations", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "center_x", input: 2, array_index: 0, transform: "" },
        AnimSpec { suffix: "center_y", input: 2, array_index: 1, transform: "" },
        AnimSpec { suffix: "spin", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "zoom", input: 4, array_index: -1, transform: "value + 1.0f" },
        AnimSpec { suffix: "distance", input: 5, array_index: -1, transform: "" },
        AnimSpec { suffix: "angle", input: 6, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 60, anim_gate: 60, legacy: "CMP_NODE_BILATERALBLUR", func: "do_version_bilateral_blur_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Size", identifier: "Size", socket_type: "SOCK_INT", source: "std::ceil(storage->iter + storage->sigma_space)" },
        SocketSpec { name: "Threshold", identifier: "Threshold", socket_type: "SOCK_FLOAT", source: "storage->sigma_color / 3.0f" },
    ], anim: &[
        AnimSpec { suffix: "iterations", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "sigma_color", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 64, anim_gate: 64, legacy: "CMP_NODE_ALPHAOVER", func: "do_version_alpha_over_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Straight Alpha", identifier: "Straight Alpha", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1)" },
    ], anim: &[
        AnimSpec { suffix: "use_premultiply", input: 3, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 69, anim_gate: 69, legacy: "CMP_NODE_BOKEHBLUR", func: "do_version_bokeh_blur_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Extend Bounds", identifier: "Extend Bounds", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1)" },
    ], anim: &[
        AnimSpec { suffix: "use_extended_bounds", input: 4, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 75, anim_gate: 75, legacy: "CMP_NODE_CROP", func: "do_version_crop_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "X", identifier: "X", socket_type: "SOCK_INT", source: "storage->x1" },
        SocketSpec { name: "Y", identifier: "Y", socket_type: "SOCK_INT", source: "storage->y2" },
        SocketSpec { name: "Width", identifier: "Width", socket_type: "SOCK_INT", source: "storage->x2 - storage->x1" },
        SocketSpec { name: "Height", identifier: "Height", socket_type: "SOCK_INT", source: "storage->y1 - storage->y2" },
        SocketSpec { name: "Alpha Crop", identifier: "Alpha Crop", socket_type: "SOCK_BOOLEAN", source: "!bool(node->custom1)" },
    ], anim: &[
        AnimSpec { suffix: "min_x", input: 1, array_index: -1, transform: "" },
        AnimSpec { suffix: "max_y", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "max_x", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "min_y", input: 4, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_crop_size", input: 5, array_index: -1, transform: "1.0f - value" },
    ] },
    OptionSpec { gate: 77, anim_gate: 77, legacy: "CMP_NODE_COLORBALANCE", func: "do_version_color_balance_node_options_to_inputs", requires_storage: true, delete_storage: true, sockets: &[
        SocketSpec { name: "Color Lift", identifier: "Lift", socket_type: "SOCK_RGBA", source: "storage->lift" },
        SocketSpec { name: "Color Gamma", identifier: "Gamma", socket_type: "SOCK_RGBA", source: "storage->gamma" },
        SocketSpec { name: "Color Gain", identifier: "Gain", socket_type: "SOCK_RGBA", source: "storage->gain" },
        SocketSpec { name: "Color Offset", identifier: "Offset", socket_type: "SOCK_RGBA", source: "storage->offset" },
        SocketSpec { name: "Color Power", identifier: "Power", socket_type: "SOCK_RGBA", source: "storage->power" },
        SocketSpec { name: "Color Slope", identifier: "Slope", socket_type: "SOCK_RGBA", source: "storage->slope" },
        SocketSpec { name: "Base Offset", identifier: "Offset", socket_type: "SOCK_FLOAT", source: "storage->offset_basis" },
        SocketSpec { name: "Input Temperature", identifier: "Temperature", socket_type: "SOCK_FLOAT", source: "storage->input_temperature" },
        SocketSpec { name: "Input Tint", identifier: "Tint", socket_type: "SOCK_FLOAT", source: "storage->input_tint" },
        SocketSpec { name: "Output Temperature", identifier: "Temperature", socket_type: "SOCK_FLOAT", source: "storage->output_temperature" },
        SocketSpec { name: "Output Tint", identifier: "Tint", socket_type: "SOCK_FLOAT", source: "storage->output_tint" },
    ], anim: &[
        AnimSpec { suffix: "lift", input: 3, array_index: -1, transform: "" },
        AnimSpec { suffix: "gamma", input: 5, array_index: -1, transform: "" },
        AnimSpec { suffix: "gain", input: 7, array_index: -1, transform: "" },
        AnimSpec { suffix: "offset_basis", input: 8, array_index: -1, transform: "" },
        AnimSpec { suffix: "offset", input: 9, array_index: -1, transform: "" },
        AnimSpec { suffix: "power", input: 11, array_index: -1, transform: "" },
        AnimSpec { suffix: "slope", input: 13, array_index: -1, transform: "" },
        AnimSpec { suffix: "input_temperature", input: 14, array_index: -1, transform: "" },
        AnimSpec { suffix: "input_tint", input: 15, array_index: -1, transform: "" },
        AnimSpec { suffix: "output_temperature", input: 16, array_index: -1, transform: "" },
        AnimSpec { suffix: "output_tint", input: 17, array_index: -1, transform: "" },
    ] },
    OptionSpec { gate: 80, anim_gate: 80, legacy: "CMP_NODE_BLUR", func: "do_version_blur_node_options_to_inputs", requires_storage: true, delete_storage: false, sockets: &[
        SocketSpec { name: "Extend Bounds", identifier: "Extend Bounds", socket_type: "SOCK_BOOLEAN", source: "bool(node->custom1 & (1 << 1))" },
        SocketSpec { name: "Separable", identifier: "Separable", socket_type: "SOCK_BOOLEAN", source: "!bool(storage->bokeh)" },
    ], anim: &[
        AnimSpec { suffix: "size_x", input: 1, array_index: 0, transform: "" },
        AnimSpec { suffix: "size_y", input: 1, array_index: 1, transform: "" },
        AnimSpec { suffix: "use_extended_bounds", input: 2, array_index: -1, transform: "" },
        AnimSpec { suffix: "use_bokeh", input: 3, array_index: -1, transform: "1.0f - value" },
    ] },
    OptionSpec { gate: 85, anim_gate: -1, legacy: "CMP_NODE_FLIP", func: "do_version_flip_node_options_to_inputs", requires_storage: false, delete_storage: false, sockets: &[
        SocketSpec { name: "Flip X", identifier: "Flip X", socket_type: "SOCK_BOOLEAN", source: "ELEM(node->custom1, 0, 2)" },
        SocketSpec { name: "Flip Y", identifier: "Flip Y", socket_type: "SOCK_BOOLEAN", source: "ELEM(node->custom1, 1, 2)" },
    ], anim: &[
    ] },
];


fn constant_value(name: &str) -> Option<f32> {
    Some(match name {
        "CMP_NODE_MASK_FLAG_NO_FEATHER" => CMP_NODE_MASK_FLAG_NO_FEATHER as f32,
        "CMP_NODE_MASK_FLAG_MOTION_BLUR" => CMP_NODE_MASK_FLAG_MOTION_BLUR as f32,
        "CMP_CHAN_RGB" => CMP_CHAN_RGB as f32,
        "CMP_CHAN_A" => CMP_CHAN_A as f32,
        "true" => 1.0,
        "false" => 0.0,
        _ => return None,
    })
}

/// Evaluate a legacy source expression: storage fields, custom1-4,
/// `bool(...)`, `!`, `&`, `<<`, `ELEM(x, a, b)`, `std::ceil(...)` and
/// arithmetic. Unknown fields read as 0, matching zero-initialised DNA.
pub fn eval_source(expr: &str, node: &BNode) -> f32 {
    let expr = expr.trim();
    if let Some(inner) = expr.strip_prefix("vec[") {
        let first = inner.trim_end_matches(']').split(',').next().unwrap_or("0");
        return eval_source(first, node);
    }
    // Split on the lowest-precedence operator outside parentheses.
    for op in ["&", "+", "-"] {
        if let Some((lhs, rhs)) = split_top_level(expr, op) {
            let (l, r) = (eval_source(lhs, node), eval_source(rhs, node));
            return match op {
                "&" => (l as i32 & r as i32) as f32,
                "+" => l + r,
                _ => l - r,
            };
        }
    }
    for op in ["<<", "*", "/"] {
        if let Some((lhs, rhs)) = split_top_level(expr, op) {
            let (l, r) = (eval_source(lhs, node), eval_source(rhs, node));
            return match op {
                "<<" => ((l as i32) << (r as i32)) as f32,
                "*" => l * r,
                _ => {
                    if r == 0.0 {
                        0.0
                    } else {
                        l / r
                    }
                }
            };
        }
    }
    if let Some(inner) = strip_call(expr, "bool") {
        return if eval_source(inner, node) != 0.0 { 1.0 } else { 0.0 };
    }
    if let Some(inner) = strip_call(expr, "std::ceil") {
        return eval_source(inner, node).ceil();
    }
    if let Some(inner) = strip_call(expr, "ELEM") {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() == 3 {
            let value = eval_source(parts[0], node);
            return if value == eval_source(parts[1], node)
                || value == eval_source(parts[2], node)
            {
                1.0
            } else {
                0.0
            };
        }
    }
    if let Some(rest) = expr.strip_prefix('!') {
        return if eval_source(rest, node) == 0.0 { 1.0 } else { 0.0 };
    }
    if expr.starts_with('(') && expr.ends_with(')') {
        return eval_source(&expr[1..expr.len() - 1], node);
    }
    if let Some(field) = expr.strip_prefix("storage->") {
        let field = field.split('[').next().unwrap_or(field);
        return node.storage_field(field).map(|s| s.as_f32()).unwrap_or(0.0);
    }
    match expr {
        "node->custom1" => return node.custom1 as f32,
        "node->custom2" => return node.custom2 as f32,
        "node->custom3" => return node.custom3,
        "node->custom4" => return node.custom4,
        _ => {}
    }
    if let Some(value) = constant_value(expr) {
        return value;
    }
    expr.trim_end_matches('f').parse::<f32>().unwrap_or(0.0)
}

fn split_top_level<'a>(expr: &'a str, op: &str) -> Option<(&'a str, &'a str)> {
    let bytes = expr.as_bytes();
    let mut depth = 0i32;
    let mut i = bytes.len();
    while i > op.len() {
        i -= 1;
        match bytes[i] {
            b')' => depth += 1,
            b'(' => depth -= 1,
            _ => {}
        }
        if depth == 0 && expr[i..].starts_with(op) {
            // Skip unary minus / exponent signs.
            if op == "-" && (i == 0 || matches!(bytes[i - 1], b'(' | b',' | b'&')) {
                continue;
            }
            return Some((&expr[..i], &expr[i + op.len()..]));
        }
    }
    None
}

fn strip_call<'a>(expr: &'a str, name: &str) -> Option<&'a str> {
    let rest = expr.strip_prefix(name)?.trim_start();
    let inner = rest.strip_prefix('(')?.strip_suffix(')')?;
    Some(inner)
}

fn eval_vec_source(expr: &str, node: &BNode) -> [f32; 4] {
    if let Some(inner) = expr.trim().strip_prefix("vec[") {
        let mut out = [0.0; 4];
        for (i, part) in inner
            .trim_end_matches(']')
            .split(',')
            .take(4)
            .enumerate()
        {
            out[i] = eval_source(part, node);
        }
        return out;
    }
    if let Some(field) = expr.trim().strip_prefix("storage->") {
        if let Some(Scalar::Vec(v)) = node.storage_field(field) {
            return *v;
        }
    }
    [eval_source(expr, node), 0.0, 0.0, 0.0]
}

fn socket_value_for(spec: &SocketSpec, node: &BNode) -> SocketValue {
    match spec.socket_type {
        "SOCK_BOOLEAN" => SocketValue::Bool(eval_source(spec.source, node) != 0.0),
        "SOCK_INT" => SocketValue::Int(eval_source(spec.source, node) as i32),
        "SOCK_VECTOR" => SocketValue::Vector(eval_vec_source(spec.source, node)),
        "SOCK_RGBA" => {
            let mut v = eval_vec_source(spec.source, node);
            if v[3] == 0.0 {
                v[3] = 1.0;
            }
            SocketValue::Color(v)
        }
        _ => SocketValue::Float(eval_source(spec.source, node)),
    }
}

pub fn option_spec(legacy: &str) -> Option<&'static OptionSpec> {
    OPTION_SPECS.iter().find(|s| s.legacy == legacy)
}

/// Apply one `do_version_*_options_to_inputs` conversion. Idempotent:
/// existing inputs are left alone, as upstream.
pub fn apply_option_spec(tree: &mut BNodeTree, node_index: usize, spec: &OptionSpec) {
    if spec.requires_storage && tree.nodes[node_index].storage.is_none() {
        return;
    }
    // Blur/Crop read links and storage before conversion.
    let pre = tree.nodes[node_index].clone();
    for socket_spec in spec.sockets {
        if tree.nodes[node_index]
            .inputs
            .iter()
            .any(|s| s.name == socket_spec.name)
        {
            continue;
        }
        let value = socket_value_for(socket_spec, &pre);
        tree.nodes[node_index].inputs.push(BNodeSocket {
            name: socket_spec.name.into(),
            identifier: socket_spec.identifier.into(),
            socket_type: socket_spec.socket_type.into(),
            value,
            dimensions: 0,
            file_path: String::new(),
        });
    }
    match spec.legacy {
        "CMP_NODE_CROP" => do_version_crop_relative(tree, node_index, &pre),
        "CMP_NODE_BLUR" => do_version_blur_size(tree, node_index, &pre),
        _ => {}
    }
    if spec.delete_storage {
        tree.nodes[node_index].storage = None;
    }
}

/// Animation half of an options conversion: rewrite F-Curve RNA paths
/// from old property suffixes to `inputs[N].default_value`.
pub fn apply_option_animation(tree: &mut BNodeTree, node_index: usize, spec: &OptionSpec) {
    let node_name = tree.nodes[node_index].name.clone();
    let escaped = node_name.replace('\\', "\\\\").replace('"', "\\\"");
    let prefix = format!("nodes[\"{escaped}\"]");
    for fcurve in tree.fcurves.iter_mut() {
        if !fcurve.rna_path.starts_with(&prefix) {
            continue;
        }
        for anim in spec.anim {
            if fcurve.rna_path.ends_with(anim.suffix) {
                fcurve.rna_path = format!("{prefix}.inputs[{}].default_value", anim.input);
                if anim.array_index >= 0 {
                    fcurve.array_index = anim.array_index;
                }
                if !anim.transform.is_empty() {
                    for value in fcurve.values.iter_mut() {
                        *value = eval_transform(anim.transform, *value);
                    }
                }
                break;
            }
        }
    }
}

pub fn eval_transform(transform: &str, value: f32) -> f32 {
    let node = BNode::default();
    let substituted = transform.replace("value", &format!("({value})"));
    eval_source(&substituted, &node)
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
fn make_socket(name: &str, socket_type: &str, value: SocketValue) -> BNodeSocket {
    BNodeSocket {
        name: name.into(),
        identifier: name.into(),
        socket_type: socket_type.into(),
        value,
        dimensions: 0,
        file_path: String::new(),
    }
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

/// Insert a Relative To Pixel node feeding `input` of `node`, fed by the
/// node's Image link; returns the new node index.
fn insert_relative_to_pixel(
    tree: &mut BNodeTree,
    node_index: usize,
    input: &str,
    dimension: i32,
    value: f32,
    y_offset: f32,
) -> Option<usize> {
    let image_link = find_link_to(tree, node_index, "Image")?;
    let node = tree.nodes[node_index].clone();
    let relative = add_node(
        tree,
        BNode {
            idname: "CompositorNodeRelativeToPixel".into(),
            type_legacy: "CMP_NODE_RELATIVE_TO_PIXEL".into(),
            custom1: 0,
            custom2: dimension,
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1] + y_offset],
            inputs: vec![
                make_socket("Image", "SOCK_RGBA", SocketValue::None),
                make_socket("Float Value", "SOCK_FLOAT", SocketValue::Float(value)),
            ],
            outputs: vec![make_socket(
                "Float Value",
                "SOCK_FLOAT",
                SocketValue::Float(0.0),
            )],
            ..Default::default()
        },
    );
    add_link(
        tree,
        image_link.from_node,
        &image_link.from_socket,
        relative,
        "Image",
    );
    add_link(tree, relative, "Float Value", node_index, input);
    Some(relative)
}

/// Crop relative mode: X/Y/Width/Height become Relative To Pixel feeds.
fn do_version_crop_relative(tree: &mut BNodeTree, node_index: usize, pre: &BNode) {
    if pre.custom2 == 0 || find_link_to(tree, node_index, "Image").is_none() {
        return;
    }
    let field = |name: &str| pre.storage_field(name).map(|s| s.as_f32()).unwrap_or(0.0);
    let specs = [
        ("X", 0, field("fac_x1"), 0.0),
        ("Y", 1, field("fac_y2"), -10.0),
        ("Width", 0, field("fac_x2") - field("fac_x1"), -20.0),
        ("Height", 1, field("fac_y1") - field("fac_y2"), -30.0),
    ];
    for (input, dimension, value, y_offset) in specs {
        insert_relative_to_pixel(tree, node_index, input, dimension, value, y_offset);
    }
}

/// Blur: Size becomes a vector scaled by storage size/percent, with
/// multiply and Relative To Pixel insertions when linked/relative.
fn do_version_blur_size(tree: &mut BNodeTree, node_index: usize, pre: &BNode) {
    let field = |name: &str| pre.storage_field(name).map(|s| s.as_f32()).unwrap_or(0.0);
    let old_size = pre.input("Size").map(|s| s.value.as_f32()).unwrap_or(0.0);
    if let Some(size) = tree.nodes[node_index]
        .inputs
        .iter_mut()
        .find(|s| s.identifier == "Size")
    {
        size.socket_type = "SOCK_VECTOR".into();
        size.value = SocketValue::Vector([
            old_size * field("sizex"),
            old_size * field("sizey"),
            0.0,
            0.0,
        ]);
    }
    let image_link = find_link_to(tree, node_index, "Image");
    let mut size_link = find_link_to(tree, node_index, "Size");
    if let Some(link) = &size_link {
        let node = tree.nodes[node_index].clone();
        let vector_value = if field("relative") != 0.0 {
            [field("percentx") / 100.0, field("percenty") / 100.0, 0.0, 0.0]
        } else {
            [field("sizex"), field("sizey"), 0.0, 0.0]
        };
        let multiply = add_node(
            tree,
            BNode {
                idname: "ShaderNodeVectorMath".into(),
                custom1: 2, // NODE_VECTOR_MATH_SCALE
                parent: node.parent.clone(),
                location: [node.location[0] - node.width - 40.0, node.location[1]],
                inputs: vec![
                    make_socket("Vector", "SOCK_VECTOR", SocketValue::Vector(vector_value)),
                    make_socket("Scale", "SOCK_FLOAT", SocketValue::Float(0.0)),
                ],
                outputs: vec![make_socket(
                    "Vector",
                    "SOCK_VECTOR",
                    SocketValue::Vector([0.0; 4]),
                )],
                ..Default::default()
            },
        );
        add_link(tree, link.from_node, &link.from_socket, multiply, "Scale");
        add_link(tree, multiply, "Vector", node_index, "Size");
        remove_link(tree, link);
        size_link = Some(BNodeLink {
            from_node: multiply,
            from_socket: "Vector".into(),
            to_node: node_index,
            to_socket: "Size".into(),
        });
    }
    if field("relative") == 0.0 || image_link.is_none() {
        return;
    }
    let dimension = match field("aspect") as i32 {
        1 => 1, // ASPECT_Y -> REFERENCE_DIMENSION_Y
        2 => 0, // ASPECT_X
        _ => 2, // NONE -> PER_DIMENSION
    };
    let node = tree.nodes[node_index].clone();
    let relative = add_node(
        tree,
        BNode {
            idname: "CompositorNodeRelativeToPixel".into(),
            custom1: 1, // DATA_TYPE_VECTOR
            custom2: dimension,
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1]],
            inputs: vec![
                make_socket("Image", "SOCK_RGBA", SocketValue::None),
                make_socket(
                    "Vector Value",
                    "SOCK_VECTOR",
                    SocketValue::Vector([
                        field("percentx") / 100.0 * old_size,
                        field("percenty") / 100.0 * old_size,
                        0.0,
                        0.0,
                    ]),
                ),
            ],
            outputs: vec![make_socket(
                "Vector Value",
                "SOCK_VECTOR",
                SocketValue::Vector([0.0; 4]),
            )],
            ..Default::default()
        },
    );
    let image_link = image_link.unwrap();
    add_link(
        tree,
        image_link.from_node,
        &image_link.from_socket,
        relative,
        "Image",
    );
    if let Some(link) = &size_link {
        add_link(
            tree,
            link.from_node,
            &link.from_socket,
            relative,
            "Vector Value",
        );
        remove_link(tree, link);
    }
    add_link(tree, relative, "Vector Value", node_index, "Size");
}

/// `version_fix_fcurve_noise_offset`.
pub fn version_fix_fcurve_noise_offset(fcurve: &mut FCurve) {
    for modifier in fcurve.modifiers.iter_mut() {
        if modifier.modifier_type != FMODIFIER_TYPE_NOISE || modifier.legacy_noise {
            continue;
        }
        modifier.offset *= modifier.size;
    }
}

pub fn nlastrips_apply_fcurve_versioning(strips: &mut [NlaStrip]) {
    for strip in strips.iter_mut() {
        for fcurve in strip.fcurves.iter_mut() {
            version_fix_fcurve_noise_offset(fcurve);
        }
        nlastrips_apply_fcurve_versioning(&mut strip.children);
    }
}

/// `fix_curve_nurbs_knot_mode_custom`.
pub fn fix_curves_knot_mode(curves: &mut CurvesGeometry) {
    if curves.has_custom_knots {
        return;
    }
    if let Some(modes) = &mut curves.knot_modes {
        for mode in modes.iter_mut() {
            if *mode == NURBS_KNOT_MODE_CUSTOM {
                *mode = NURBS_KNOT_MODE_NORMAL;
            }
        }
        curves.custom_knots_resized = true;
    }
}
pub fn fix_curve_nurbs_knot_mode_custom(bmain: &mut Main) {
    for curves in bmain.hair_curves.iter_mut() {
        fix_curves_knot_mode(curves);
    }
    for curves in bmain.gp_drawings.iter_mut() {
        fix_curves_knot_mode(curves);
    }
}

/// `do_version_new_glare_clamp_input`.
pub fn do_version_new_glare_clamp_input(tree: &mut BNodeTree) {
    for (index, node) in tree.nodes.iter_mut().enumerate() {
        if node.type_legacy != "CMP_NODE_GLARE" {
            continue;
        }
        let maximum = node
            .input("Maximum Highlights")
            .map(|s| s.value.as_f32())
            .unwrap_or(0.0);
        let linked = tree
            .links
            .iter()
            .any(|l| l.to_node == index && l.to_socket == "Maximum Highlights");
        if linked || maximum != 0.0 {
            if let Some(clamp) = node
                .inputs
                .iter_mut()
                .find(|s| s.identifier == "Clamp Highlights")
            {
                clamp.value = SocketValue::Bool(true);
            }
        }
    }
}

fn insert_set_alpha(tree: &mut BNodeTree, node_index: usize) -> usize {
    let node = tree.nodes[node_index].clone();
    add_node(
        tree,
        BNode {
            idname: "CompositorNodeSetAlpha".into(),
            type_legacy: "CMP_NODE_SETALPHA".into(),
            parent: node.parent.clone(),
            location: [node.location[0] - node.width - 20.0, node.location[1]],
            inputs: vec![
                make_socket("Image", "SOCK_RGBA", SocketValue::None),
                make_socket("Alpha", "SOCK_FLOAT", SocketValue::Float(1.0)),
                make_socket(
                    "Type",
                    "SOCK_MENU",
                    SocketValue::Menu(CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA),
                ),
            ],
            outputs: vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)],
            ..Default::default()
        },
    )
}

/// `do_version_composite_viewer_remove_alpha`.
pub fn do_version_composite_viewer_remove_alpha(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.type_legacy == "CMP_NODE_COMPOSITE_DEPRECATED" || n.type_legacy == "CMP_NODE_VIEWER"
        })
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        let image_link = find_link_to(tree, index, "Image");
        let alpha_link = find_link_to(tree, index, "Alpha");
        if tree.nodes[index].custom2 & CMP_NODE_OUTPUT_IGNORE_ALPHA != 0 {
            match image_link {
                None => {
                    if let Some(image) = tree.nodes[index]
                        .inputs
                        .iter_mut()
                        .find(|s| s.identifier == "Image")
                    {
                        if let SocketValue::Color(v) = &mut image.value {
                            v[3] = 1.0;
                        }
                    }
                }
                Some(link) => {
                    let set_alpha = insert_set_alpha(tree, index);
                    add_link(tree, link.from_node, &link.from_socket, set_alpha, "Image");
                    add_link(tree, set_alpha, "Image", index, "Image");
                    remove_link(tree, &link);
                }
            }
            continue;
        }
        let Some(alpha) = alpha_link else { continue };
        let set_alpha = insert_set_alpha(tree, index);
        add_link(tree, alpha.from_node, &alpha.from_socket, set_alpha, "Alpha");
        add_link(tree, set_alpha, "Image", index, "Image");
        remove_link(tree, &alpha);
        match image_link {
            None => {
                let value = tree.nodes[index]
                    .input("Image")
                    .map(|s| s.value.clone())
                    .unwrap_or_default();
                if let Some(image) = tree.nodes[set_alpha]
                    .inputs
                    .iter_mut()
                    .find(|s| s.identifier == "Image")
                {
                    image.value = value;
                }
            }
            Some(link) => {
                add_link(tree, link.from_node, &link.from_socket, set_alpha, "Image");
                remove_link(tree, &link);
            }
        }
    }
}

fn insert_convert_alpha(
    tree: &mut BNodeTree,
    anchor: usize,
    mode: i32,
    after: bool,
) -> usize {
    let node = tree.nodes[anchor].clone();
    let x = if after {
        node.location[0] + node.width + 20.0
    } else {
        node.location[0] - node.width - 20.0
    };
    add_node(
        tree,
        BNode {
            idname: "CompositorNodeConvertAlpha".into(),
            type_legacy: "CMP_NODE_PREMULKEY".into(),
            parent: node.parent.clone(),
            location: [x, node.location[1]],
            inputs: vec![
                make_socket("Image", "SOCK_RGBA", SocketValue::None),
                make_socket("Type", "SOCK_MENU", SocketValue::Menu(mode)),
            ],
            outputs: vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)],
            ..Default::default()
        },
    )
}

/// Wrap links into/out of matching nodes with a converter node.
fn wrap_links(
    tree: &mut BNodeTree,
    legacy_types: &[&str],
    enabled: &dyn Fn(&BNode) -> bool,
    socket: Option<&str>,
    make: &dyn Fn(&mut BNodeTree, usize, bool) -> (usize, &'static str, &'static str),
) {
    // Incoming links.
    let incoming: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| {
            legacy_types.contains(&tree.nodes[l.to_node].type_legacy.as_str())
                && enabled(&tree.nodes[l.to_node])
                && socket.is_none_or(|s| l.to_socket == s)
        })
        .cloned()
        .collect();
    for link in incoming {
        let (inserted, in_socket, out_socket) = make(tree, link.to_node, false);
        add_link(tree, link.from_node, &link.from_socket, inserted, in_socket);
        add_link(tree, inserted, out_socket, link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
    // Outgoing links.
    let outgoing: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| {
            legacy_types.contains(&tree.nodes[l.from_node].type_legacy.as_str())
                && enabled(&tree.nodes[l.from_node])
        })
        .cloned()
        .collect();
    for link in outgoing {
        let (inserted, in_socket, out_socket) = make(tree, link.from_node, true);
        add_link(tree, link.from_node, &link.from_socket, inserted, in_socket);
        add_link(tree, inserted, out_socket, link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
}

/// `do_version_bright_contrast_remove_premultiplied`.
pub fn do_version_bright_contrast_remove_premultiplied(tree: &mut BNodeTree) {
    wrap_links(
        tree,
        &["CMP_NODE_BRIGHTCONTRAST"],
        &|node| node.custom1 != 0,
        Some("Image"),
        &|tree, anchor, after| {
            let mode = if after {
                CMP_NODE_ALPHA_CONVERT_PREMULTIPLY
            } else {
                CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY
            };
            (insert_convert_alpha(tree, anchor, mode, after), "Image", "Image")
        },
    );
}

/// `do_version_blur_defocus_nodes_remove_gamma`.
pub fn do_version_blur_defocus_nodes_remove_gamma(tree: &mut BNodeTree) {
    wrap_links(
        tree,
        &["CMP_NODE_BLUR", "CMP_NODE_DEFOCUS"],
        &|node| {
            let field = if node.type_legacy == "CMP_NODE_BLUR" {
                "gamma"
            } else {
                "gamco"
            };
            node.storage_field(field).map(|s| s.as_f32()).unwrap_or(0.0) != 0.0
        },
        Some("Image"),
        &|tree, anchor, after| {
            let node = tree.nodes[anchor].clone();
            let x = if after {
                node.location[0] + node.width + 20.0
            } else {
                node.location[0] - node.width - 20.0
            };
            let gamma = add_node(
                tree,
                BNode {
                    idname: "ShaderNodeGamma".into(),
                    type_legacy: "SH_NODE_GAMMA".into(),
                    parent: node.parent.clone(),
                    location: [x, node.location[1]],
                    inputs: vec![
                        make_socket("Color", "SOCK_RGBA", SocketValue::None),
                        make_socket(
                            "Gamma",
                            "SOCK_FLOAT",
                            SocketValue::Float(if after { 0.5 } else { 2.0 }),
                        ),
                    ],
                    outputs: vec![make_socket("Color", "SOCK_RGBA", SocketValue::None)],
                    ..Default::default()
                },
            );
            (gamma, "Color", "Color")
        },
    );
}

/// `do_version_alpha_over_remove_premultiply`.
pub fn do_version_alpha_over_remove_premultiply(tree: &mut BNodeTree) {
    let links: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| {
            tree.nodes[l.to_node].type_legacy == "CMP_NODE_ALPHAOVER"
                && l.to_socket == "Image_001"
                && tree.nodes[l.to_node]
                    .storage_field("x")
                    .map(|s| s.as_f32())
                    .unwrap_or(0.0)
                    != 0.0
        })
        .cloned()
        .collect();
    for link in links {
        let mix_factor = tree.nodes[link.to_node]
            .storage_field("x")
            .map(|s| s.as_f32())
            .unwrap_or(0.0);
        tree.nodes[link.to_node].custom1 = 0;
        let anchor = tree.nodes[link.to_node].clone();
        let mix = add_node(
            tree,
            BNode {
                idname: "ShaderNodeMix".into(),
                type_legacy: "SH_NODE_MIX".into(),
                parent: anchor.parent.clone(),
                location: [anchor.location[0] - anchor.width - 20.0, anchor.location[1]],
                storage: Some(vec![("data_type".into(), Scalar::Int(7))]),
                inputs: vec![
                    make_socket("Factor_Float", "SOCK_FLOAT", SocketValue::Float(mix_factor)),
                    make_socket("A_Color", "SOCK_RGBA", SocketValue::None),
                    make_socket("B_Color", "SOCK_RGBA", SocketValue::None),
                ],
                outputs: vec![make_socket("Result_Color", "SOCK_RGBA", SocketValue::None)],
                ..Default::default()
            },
        );
        let to_straight = insert_convert_alpha(
            tree,
            link.to_node,
            CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY,
            false,
        );
        let to_premultiplied = insert_convert_alpha(
            tree,
            link.to_node,
            CMP_NODE_ALPHA_CONVERT_PREMULTIPLY,
            false,
        );
        add_link(
            tree,
            link.from_node,
            &link.from_socket,
            to_premultiplied,
            "Image",
        );
        add_link(tree, to_premultiplied, "Image", to_straight, "Image");
        add_link(tree, to_premultiplied, "Image", mix, "B_Color");
        add_link(tree, to_straight, "Image", mix, "A_Color");
        add_link(tree, mix, "Result_Color", link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
    for node in tree.nodes.iter_mut() {
        if node.type_legacy == "CMP_NODE_ALPHAOVER" {
            node.storage = None;
        }
    }
}

/// `do_version_scale_node_remove_translate`.
pub fn do_version_scale_node_remove_translate(tree: &mut BNodeTree) {
    let links: Vec<BNodeLink> = tree
        .links
        .iter()
        .filter(|l| {
            let node = &tree.nodes[l.from_node];
            node.type_legacy == "CMP_NODE_SCALE"
                && node.storage.is_some()
                && node.custom1 == CMP_NODE_SCALE_RENDER_SIZE
                && (node.custom3 != 0.0 || node.custom4 != 0.0)
        })
        .cloned()
        .collect();
    for link in links {
        let source = tree.nodes[link.from_node].clone();
        let interpolation = source
            .storage_field("interpolation")
            .map(|s| s.as_f32() as i32)
            .unwrap_or(0);
        let translate = add_node(
            tree,
            BNode {
                idname: "CompositorNodeTranslate".into(),
                type_legacy: "CMP_NODE_TRANSLATE".into(),
                parent: source.parent.clone(),
                location: [source.location[0] + source.width + 20.0, source.location[1]],
                storage: Some(vec![
                    ("interpolation".into(), Scalar::Int(interpolation)),
                    ("relative".into(), Scalar::Bool(true)),
                ]),
                inputs: vec![
                    make_socket("Image", "SOCK_RGBA", SocketValue::None),
                    make_socket("X", "SOCK_FLOAT", SocketValue::Float(source.custom3)),
                    make_socket("Y", "SOCK_FLOAT", SocketValue::Float(source.custom4)),
                ],
                outputs: vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)],
                ..Default::default()
            },
        );
        add_link(tree, link.from_node, &link.from_socket, translate, "Image");
        add_link(tree, translate, "Image", link.to_node, &link.to_socket);
        remove_link(tree, &link);
    }
}

/// `version_escape_curly_braces`: `{`/`}` become `{{`/`}}`, bounded length.
pub fn version_escape_curly_braces(text: &str, max_len: usize) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let piece = match c {
            '{' => "{{",
            '}' => "}}",
            _ => {
                out.push(c);
                continue;
            }
        };
        if out.len() + piece.len() > max_len {
            break;
        }
        out.push_str(piece);
    }
    out.truncate(max_len);
    out
}

pub fn version_escape_curly_braces_in_file_output_nodes(tree: &mut BNodeTree) {
    if tree.tree_type != NTREE_COMPOSIT {
        return;
    }
    for node in tree.nodes.iter_mut() {
        if node.idname != "CompositorNodeOutputFile" || node.storage.is_none() {
            continue;
        }
        if let Some(fields) = &mut node.storage {
            for (name, value) in fields.iter_mut() {
                if name == "directory" {
                    if let Scalar::Vec(_) = value {
                        // Directory stored as text in socket paths below.
                    }
                }
            }
        }
        for input in node.inputs.iter_mut() {
            input.file_path = version_escape_curly_braces(&input.file_path.clone(), 1024);
        }
        if let Some(directory) = node
            .inputs
            .first_mut()
            .map(|_| ())
            .map(|_| node.label.clone())
        {
            node.label = version_escape_curly_braces(&directory, 1024);
        }
    }
}

/// `do_version_translate_node_remove_relative`.
pub fn do_version_translate_node_remove_relative(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.idname == "CompositorNodeTranslate"
                && n.storage_field("relative")
                    .map(|s| s.as_f32())
                    .unwrap_or(0.0)
                    != 0.0
        })
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        if find_link_to(tree, index, "Image").is_none() {
            continue;
        }
        for (input, dimension, y_offset) in [("X", 0, 0.0), ("Y", 1, -20.0)] {
            let value = tree.nodes[index]
                .input(input)
                .map(|s| s.value.as_f32())
                .unwrap_or(0.0);
            let existing = find_link_to(tree, index, input);
            if let Some(relative) =
                insert_relative_to_pixel(tree, index, input, dimension, value, y_offset)
            {
                if let Some(link) = existing {
                    add_link(
                        tree,
                        link.from_node,
                        &link.from_socket,
                        relative,
                        "Float Value",
                    );
                    remove_link(tree, &link);
                }
            }
        }
    }
}

/// `do_version_replace_image_info_node_coordinates`.
pub fn do_version_replace_image_info_node_coordinates(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.idname == "CompositorNodeImageInfo")
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        let texture_links: Vec<BNodeLink> = tree
            .links
            .iter()
            .filter(|l| l.from_node == index && l.from_socket == "Texture Coordinates")
            .cloned()
            .collect();
        let pixel_links: Vec<BNodeLink> = tree
            .links
            .iter()
            .filter(|l| l.from_node == index && l.from_socket == "Pixel Coordinates")
            .cloned()
            .collect();
        if texture_links.is_empty() && pixel_links.is_empty() {
            continue;
        }
        let node = tree.nodes[index].clone();
        let coordinates = add_node(
            tree,
            BNode {
                idname: "CompositorNodeImageCoordinates".into(),
                parent: node.parent.clone(),
                location: [node.location[0], node.location[1] - node.height - 10.0],
                inputs: vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)],
                outputs: vec![
                    make_socket("Uniform", "SOCK_VECTOR", SocketValue::Vector([0.0; 4])),
                    make_socket("Pixel", "SOCK_VECTOR", SocketValue::Vector([0.0; 4])),
                ],
                ..Default::default()
            },
        );
        if let Some(input) = tree.links.iter().find(|l| l.to_node == index).cloned() {
            add_link(
                tree,
                input.from_node,
                &input.from_socket,
                coordinates,
                "Image",
            );
        }
        for link in texture_links {
            add_link(tree, coordinates, "Uniform", link.to_node, &link.to_socket);
            remove_link(tree, &link);
        }
        for link in pixel_links {
            add_link(tree, coordinates, "Pixel", link.to_node, &link.to_socket);
            remove_link(tree, &link);
        }
    }
}

/// `do_version_vector_sockets_dimensions`.
pub fn do_version_vector_sockets_dimensions(tree: &mut BNodeTree) {
    fn fix_interface(items: &mut Vec<InterfaceSocket>) {
        items.retain(|item| {
            item.is_panel || item.socket_type != "NodeSocketVector" || item.has_socket_data
        });
        for item in items.iter_mut() {
            if item.is_panel {
                fix_interface(&mut item.children);
            } else if item.socket_type == "NodeSocketVector" {
                item.dimensions = 3;
            }
        }
    }
    fix_interface(&mut tree.interface);
    for node in tree.nodes.iter_mut() {
        for socket in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if socket.socket_type == "SOCK_VECTOR" {
                socket.dimensions = 3;
            }
        }
    }
}

pub fn do_init_default_jitter_curves(scene: &mut Scene) {
    scene.jitter_curves = [true; 3];
}

/// `do_convert_gp_jitter_flags`.
pub fn do_convert_gp_jitter_flags(brush: &mut Brush) {
    // GP_BRUSH_UNUSED_2..7 bits (1<<0,1,2,6,7,8) -> jitter flags 0..5.
    let table = [
        (1 << 0, 1 << 0),
        (1 << 1, 1 << 1),
        (1 << 2, 1 << 2),
        (1 << 6, 1 << 3),
        (1 << 7, 1 << 4),
        (1 << 8, 1 << 5),
    ];
    for (old, new) in table {
        if brush.gp_flag2 & old != 0 {
            brush.color_jitter_flag |= new;
        }
    }
}

/// `clamp_subdivision_node_level_input`.
pub fn clamp_subdivision_node_level_input(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.type_legacy == "GEO_NODE_SUBDIVISION_SURFACE"
                || n.type_legacy == "GEO_NODE_SUBDIVIDE_MESH"
        })
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        let Some(level) = tree.nodes[index].input("Level") else {
            continue;
        };
        if level.socket_type != "SOCK_INT" && level.socket_type != "NodeSocketInt" {
            continue;
        }
        match find_link_to(tree, index, "Level") {
            None => {
                if let Some(socket) = tree.nodes[index]
                    .inputs
                    .iter_mut()
                    .find(|s| s.identifier == "Level")
                {
                    let clamped = socket.value.as_f32().clamp(0.0, 11.0) as i32;
                    socket.value = SocketValue::Int(clamped);
                }
            }
            Some(link) => {
                let origin = &tree.nodes[link.from_node];
                if origin.type_legacy == "SH_NODE_CLAMP" {
                    if let Some(max) = origin.input("Max") {
                        let max_linked =
                            find_link_to(tree, link.from_node, "Max").is_some();
                        if !max_linked && max.value.as_f32() <= 11.0 {
                            continue;
                        }
                    }
                }
                let node = tree.nodes[index].clone();
                let clamp = add_node(
                    tree,
                    BNode {
                        idname: "ShaderNodeClamp".into(),
                        type_legacy: "SH_NODE_CLAMP".into(),
                        parent: node.parent.clone(),
                        location: [node.location[0] - 25.0, node.location[1]],
                        inputs: vec![
                            make_socket("Value", "SOCK_FLOAT", SocketValue::Float(0.0)),
                            make_socket("Min", "SOCK_FLOAT", SocketValue::Float(0.0)),
                            make_socket("Max", "SOCK_FLOAT", SocketValue::Float(11.0)),
                        ],
                        outputs: vec![make_socket(
                            "Result",
                            "SOCK_FLOAT",
                            SocketValue::Float(0.0),
                        )],
                        ..Default::default()
                    },
                );
                add_link(tree, link.from_node, &link.from_socket, clamp, "Value");
                add_link(tree, clamp, "Result", index, "Level");
                remove_link(tree, &link);
            }
        }
    }
}

/// `do_version_node_curve_to_mesh_scale_input`.
pub fn do_version_node_curve_to_mesh_scale_input(tree: &mut BNodeTree) {
    let targets: Vec<usize> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.idname == "GeometryNodeCurveToMesh")
        .map(|(i, _)| i)
        .collect();
    for index in targets {
        let profile_used = tree
            .links
            .iter()
            .any(|l| l.to_node == index && l.to_socket == "Profile Curve");
        if !profile_used || tree.nodes[index].input("Scale").is_some() {
            continue;
        }
        tree.nodes[index]
            .inputs
            .push(make_socket("Scale", "SOCK_FLOAT", SocketValue::Float(1.0)));
        let node = tree.nodes[index].clone();
        let named = add_node(
            tree,
            BNode {
                idname: "GeometryNodeInputNamedAttribute".into(),
                parent: node.parent.clone(),
                location: [node.location[0] - 25.0, node.location[1]],
                storage: Some(vec![("data_type".into(), Scalar::Int(CD_PROP_FLOAT))]),
                inputs: vec![make_socket(
                    "Name",
                    "SOCK_STRING",
                    SocketValue::Text("radius".into()),
                )],
                outputs: vec![
                    make_socket("Exists", "SOCK_BOOLEAN", SocketValue::Bool(false)),
                    make_socket("Attribute", "SOCK_FLOAT", SocketValue::Float(0.0)),
                ],
                ..Default::default()
            },
        );
        let switch = add_node(
            tree,
            BNode {
                idname: "GeometryNodeSwitch".into(),
                parent: node.parent.clone(),
                location: [node.location[0] - 25.0, node.location[1]],
                storage: Some(vec![("input_type".into(), Scalar::Int(2))]),
                inputs: vec![
                    make_socket("Switch", "SOCK_BOOLEAN", SocketValue::Bool(false)),
                    make_socket("False", "SOCK_FLOAT", SocketValue::Float(1.0)),
                    make_socket("True", "SOCK_FLOAT", SocketValue::Float(0.0)),
                ],
                outputs: vec![make_socket("Output", "SOCK_FLOAT", SocketValue::Float(0.0))],
                ..Default::default()
            },
        );
        add_link(tree, named, "Exists", switch, "Switch");
        add_link(tree, named, "Attribute", switch, "True");
        add_link(tree, switch, "Output", index, "Scale");
    }
}

pub fn strip_effect_overdrop_to_alphaover(strip: &mut Strip) {
    if strip.strip_type == STRIP_TYPE_OVERDROP_REMOVED {
        strip.strip_type = STRIP_TYPE_ALPHAOVER;
    }
    if strip.blend_mode == STRIP_BLEND_OVERDROP_REMOVED {
        strip.blend_mode = STRIP_BLEND_ALPHAOVER;
    }
    for child in strip.children.iter_mut() {
        strip_effect_overdrop_to_alphaover(child);
    }
}
pub fn version_sequencer_update_overdrop(bmain: &mut Main) {
    for scene in bmain.scenes.iter_mut() {
        for strip in scene.strips.iter_mut() {
            strip_effect_overdrop_to_alphaover(strip);
        }
    }
}

pub fn asset_browser_add_list_view(bmain: &mut Main) {
    for screen in bmain.screens.iter_mut() {
        for space in screen.spaces.iter_mut() {
            if space.space_type != "SPACE_FILE" {
                continue;
            }
            if space.has_params {
                if space.list_thumbnail_size == 0 {
                    space.list_thumbnail_size = 16;
                }
                if space.list_column_size == 0 {
                    space.list_column_size = 500;
                }
            }
            if space.has_asset_params {
                if space.asset_list_thumbnail_size == 0 {
                    space.asset_list_thumbnail_size = 32;
                }
                if space.asset_list_column_size == 0 {
                    space.asset_list_column_size = 220;
                }
                space.asset_details_flags = 0;
            }
        }
    }
}

pub fn version_show_texpaint_to_show_uv(bmain: &mut Main) {
    for screen in bmain.screens.iter_mut() {
        for space in screen.spaces.iter_mut() {
            if space.space_type == "SPACE_IMAGE" && space.flag & SI_NO_DRAW_TEXPAINT != 0 {
                space.flag |= SI_NO_DRAW_UV_GUIDE;
            }
        }
    }
}

pub fn version_set_uv_face_overlay_defaults(bmain: &mut Main) {
    for screen in bmain.screens.iter_mut() {
        if screen.name != "UV Editing" {
            continue;
        }
        for space in screen.spaces.iter_mut() {
            if space.space_type == "SPACE_IMAGE" {
                space.uv_face_opacity = 1.0;
            }
        }
    }
}

/// `version_convert_sculpt_planar_brushes`.
pub fn version_convert_sculpt_planar_brushes(bmain: &mut Main) {
    for brush in bmain.brushes.iter_mut() {
        if !matches!(
            brush.sculpt_brush_type,
            SCULPT_BRUSH_TYPE_FLATTEN | SCULPT_BRUSH_TYPE_FILL | SCULPT_BRUSH_TYPE_SCRAPE
        ) {
            continue;
        }
        match brush.sculpt_brush_type {
            SCULPT_BRUSH_TYPE_FLATTEN => {
                brush.plane_height = 1.0;
                brush.plane_depth = 1.0;
                brush.area_radius_factor = 1.0;
                brush.plane_inversion_mode = BRUSH_PLANE_INVERT_DISPLACEMENT;
            }
            SCULPT_BRUSH_TYPE_FILL => {
                brush.plane_height = 0.0;
                brush.plane_depth = 1.0;
                brush.plane_inversion_mode = if brush.flag & BRUSH_INVERT_TO_SCRAPE_FILL != 0 {
                    BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH
                } else {
                    BRUSH_PLANE_INVERT_DISPLACEMENT
                };
            }
            _ => {
                brush.plane_height = 1.0;
                brush.plane_depth = 0.0;
                brush.plane_inversion_mode = if brush.flag & BRUSH_INVERT_TO_SCRAPE_FILL != 0 {
                    BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH
                } else {
                    BRUSH_PLANE_INVERT_DISPLACEMENT
                };
                brush.plane_offset *= -1.0;
            }
        }
        if brush.flag & BRUSH_PLANE_TRIM != 0 {
            brush.plane_height *= brush.plane_trim;
            brush.plane_depth *= brush.plane_trim;
        }
        brush.stabilize_normal = if brush.flag & BRUSH_ORIGINAL_NORMAL != 0 {
            1.0
        } else {
            0.0
        };
        brush.stabilize_plane = if brush.flag & BRUSH_ORIGINAL_PLANE != 0 {
            1.0
        } else {
            0.0
        };
        brush.flag &= !BRUSH_ORIGINAL_NORMAL;
        brush.flag &= !BRUSH_ORIGINAL_PLANE;
        brush.sculpt_brush_type = SCULPT_BRUSH_TYPE_PLANE;
    }
}

/// `node_interface_single_value_to_structure_type` (recursive).
pub fn node_interface_single_value_to_structure_type(items: &mut [InterfaceSocket]) {
    for item in items.iter_mut() {
        if item.is_panel {
            node_interface_single_value_to_structure_type(&mut item.children);
        } else {
            item.structure_type =
                if item.flag & NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY != 0 {
                    STRUCTURE_SINGLE
                } else {
                    STRUCTURE_AUTO
                };
        }
    }
}

pub fn version_set_default_bone_drawtype(bmain: &mut Main) {
    for armature in bmain.armatures.iter_mut() {
        for bone in armature.bones.iter_mut() {
            bone.drawtype = ARM_DRAW_TYPE_ARMATURE_DEFINED;
        }
    }
}

pub fn do_versions_after_linking_405(_fd: &mut FileData, bmain: &mut Main) {
    if bmain.older_than(405, 12) {
        bmain
            .anim_index_shifts
            .push((NTREE_COMPOSIT, "CMP_NODE_GLARE".into(), 3, 1, 14));
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_new_glare_clamp_input(tree);
            }
        }
    }
    if bmain.atleast(404, 0) && bmain.older_than(405, 13) {
        for action in bmain.actions.iter_mut() {
            if action.slot_users == 0 {
                continue;
            }
            for (i, fcurve) in action.fcurves.iter_mut().enumerate() {
                if let Some(Some(property_type)) = action.resolved_property_types.get(i) {
                    fcurve.autoflags_property_type = Some(property_type.clone());
                }
            }
        }
    }
    // Backported to 4.4.32: exclude files already fixed there.
    if bmain.older_than(404, 32) || (bmain.older_than(405, 14) && bmain.versionfile >= 405) {
        for action in bmain.actions.iter_mut() {
            for fcurve in action.fcurves.iter_mut() {
                version_fix_fcurve_noise_offset(fcurve);
            }
        }
        for animdata in bmain.animdata.iter_mut() {
            for fcurve in animdata.drivers.iter_mut() {
                version_fix_fcurve_noise_offset(fcurve);
            }
            nlastrips_apply_fcurve_versioning(&mut animdata.nla_strips);
        }
    }
    for spec in OPTION_SPECS {
        if spec.anim_gate < 0 || !bmain.older_than(405, spec.anim_gate) {
            continue;
        }
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            let indices: Vec<usize> = tree
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.type_legacy == spec.legacy)
                .map(|(i, _)| i)
                .collect();
            for index in indices {
                apply_option_animation(tree, index, spec);
            }
        }
    }
    if bmain.older_than(405, 76) {
        let defaults = Scene::default();
        for scene in bmain.scenes.iter_mut() {
            scene.snap_playhead_mode = defaults.snap_playhead_mode;
            scene.snap_step_frames = defaults.snap_step_frames;
            scene.snap_step_seconds = defaults.snap_step_seconds;
            scene.playhead_snap_distance = defaults.playhead_snap_distance;
        }
    }
}

/// Non-node gates interleaved between the option conversions upstream;
/// run in gate order (independent of socket creation).
fn blo_interleaved_405(bmain: &mut Main) {
if bmain.older_than(405, 46) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_SEQ" {
                    space.seq_keepzoom |= 1;
                    space.seq_keepofs |= 1 | 2;
                }
            }
        }
    }
    if bmain.older_than(405, 51) {
        for object in bmain.objects.iter_mut() {
            object.shadow_terminator_normal_offset = 0.0;
            object.shadow_terminator_geometry_offset =
                object.cycles_geometry_offset.unwrap_or(0.0);
            object.shadow_terminator_shading_offset =
                object.cycles_shading_offset.unwrap_or(0.0);
        }
    }
    55 if bmain.older_than(405, 56) => version_convert_sculpt_planar_brushes(bmain),
    if bmain.older_than(405, 57) {
        for armature in bmain.armatures.iter_mut() {
            let tails: Vec<f32> = armature.bones.iter().map(|b| b.rad_tail).collect();
            for bone in armature.bones.iter_mut() {
                if bone.flag & BONE_CONNECTED != 0 {
                    if let Some(parent) = bone.parent {
                        bone.rad_head = tails[parent];
                    }
                }
            }
            let edit_tails: Vec<f32> =
                armature.edit_bones.iter().map(|b| b.rad_tail).collect();
            for bone in armature.edit_bones.iter_mut() {
                if bone.flag & BONE_CONNECTED != 0 {
                    if let Some(parent) = bone.parent {
                        bone.rad_head = edit_tails[parent];
                    }
                }
            }
        }
    }
    if bmain.older_than(405, 61) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_composite_viewer_remove_alpha(tree);
            }
        }
    }
    if bmain.older_than(405, 62) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_bright_contrast_remove_premultiplied(tree);
            }
        }
    }
    if bmain.older_than(405, 63) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_alpha_over_remove_premultiply(tree);
            }
        }
    }
    if bmain.older_than(405, 65) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_SEQ" {
                    space.seq_v2d_flag |= 1 << 3; // V2D_ZOOM_IGNORE_KEEPOFS
                }
            }
        }
    }
    if bmain.older_than(405, 66) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_SEQ" {
                    space.seq_draw_flag &= !SEQ_DRAW_UNUSED_0;
                }
            }
        }
    }
    if bmain.older_than(405, 67) {
        for scene in bmain.scenes.iter_mut() {
            scene.render_pic = version_escape_curly_braces(&scene.render_pic.clone(), 1024);
        }
        for tree in bmain.node_trees.iter_mut() {
            version_escape_curly_braces_in_file_output_nodes(tree);
        }
    }
    if bmain.older_than(405, 68) {
        for brush in bmain.brushes.iter_mut() {
            if brush.tip_scale_x == 0.0 {
                brush.tip_scale_x = 1.0;
            }
        }
    }
    if bmain.older_than(405, 70) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_scale_node_remove_translate(tree);
            }
        }
    }
    if bmain.older_than(405, 71) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_blur_defocus_nodes_remove_gamma(tree);
            }
        }
    }
    if bmain.older_than(405, 72) {
        version_set_default_bone_drawtype(bmain);
    }
    if bmain.older_than(405, 73) {
        for curve in bmain.curves.iter_mut() {
            if matches!(curve.ob_type, OB_CURVES_LEGACY | OB_FONT | OB_SURF) {
                continue;
            }
            curve.ob_type = if curve.has_vfont {
                OB_FONT
            } else if curve.nurb_pntsv.iter().any(|pntsv| *pntsv > 1) {
                OB_SURF
            } else {
                OB_CURVES_LEGACY
            };
        }
    }
    if bmain.older_than(405, 74) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_translate_node_remove_relative(tree);
            }
        }
    }
    if bmain.older_than(405, 76) {
        for light in bmain.lights.iter_mut() {
            if light.temperature == 0.0 {
                light.temperature = 6500.0;
            }
        }
    }
    if bmain.older_than(405, 78) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                do_version_replace_image_info_node_coordinates(tree);
            }
        }
    }
    if bmain.older_than(405, 79) {
        for tree in bmain.node_trees.iter_mut() {
            if matches!(
                tree.owner_kind.as_str(),
                "ID_MA" | "ID_LA" | "ID_WO" | "ID_TE" | "ID_SCE" | "ID_LS"
            ) {
                tree.interface.clear();
            }
            do_version_vector_sockets_dimensions(tree);
        }
    }
    _ => {}
}

pub fn blo_do_versions_405(_fd: &mut FileData, _lib: Option<&Library>, bmain: &mut Main) {
    if bmain.older_than(405, 2) {
        version_sequencer_update_overdrop(bmain);
    }
    if bmain.older_than(405, 4) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                do_version_node_curve_to_mesh_scale_input(tree);
            }
        }
    }
    if bmain.older_than(405, 5) {
        for scene in bmain.scenes.iter_mut() {
            scene.snap_flag_seq |= 1; // SCE_SNAP
            scene.sequencer_snap_mode |= 1 << 9; // SEQ_SNAP_TO_FRAME_RANGE
        }
    }
    if bmain.older_than(405, 6) {
        asset_browser_add_list_view(bmain);
    }
    if bmain.older_than(405, 7) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_GEOMETRY {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.idname == "GeometryNodeStoreNamedGrid" {
                    node.custom1 = match node.custom1 {
                        CD_PROP_FLOAT2 | CD_PROP_FLOAT3 => VOLUME_GRID_VECTOR_FLOAT,
                        _ => VOLUME_GRID_FLOAT,
                    };
                }
            }
        }
    }
    if bmain.older_than(405, 9) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_FILE" && space.has_asset_params {
                    space.asset_import_flags |= 1 << 2;
                }
            }
        }
    }
    if bmain.older_than(405, 15) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            for node in tree.nodes.iter_mut() {
                if node.type_legacy == "CMP_NODE_SCALE" && node.storage.is_none() {
                    node.storage = Some(vec![(
                        "interpolation".into(),
                        Scalar::Int(CMP_NODE_INTERPOLATION_BILINEAR),
                    )]);
                }
            }
        }
    }
    if bmain.older_than(405, 16) {
        for scene in bmain.scenes.iter_mut() {
            scene.gp_smaa_threshold_render = scene.gp_smaa_threshold;
            scene.gp_aa_samples = 1;
        }
    }
    if bmain.older_than(405, 17) {
        version_show_texpaint_to_show_uv(bmain);
        version_set_uv_face_overlay_defaults(bmain);
    }
    if bmain.older_than(405, 18) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_COMPOSIT {
                for node in tree.nodes.iter_mut() {
                    if node.type_legacy == "CMP_NODE_CORNERPIN" {
                        node.custom1 = CMP_NODE_INTERPOLATION_ANISOTROPIC;
                    }
                }
            }
        }
    }
    if bmain.older_than(405, 19) {
        for screen in bmain.screens.iter_mut() {
            for space in screen.spaces.iter_mut() {
                if space.space_type == "SPACE_PROPERTIES" {
                    space.visible_tabs = u32::MAX;
                }
            }
        }
    }
    if bmain.older_than(405, 20) {
        for scene in bmain.scenes.iter_mut() {
            scene.ppm_factor = 72.0;
            scene.ppm_base = 0.0254;
        }
    }
    // Options-to-inputs conversions, each at its own subversion gate.
    for spec in OPTION_SPECS {
        if !bmain.older_than(405, spec.gate) {
            continue;
        }
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type != NTREE_COMPOSIT {
                continue;
            }
            let indices: Vec<usize> = tree
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.type_legacy == spec.legacy)
                .map(|(i, _)| i)
                .collect();
            for index in indices {
                apply_option_spec(tree, index, spec);
            }
        }
    }
    blo_interleaved_405(bmain);
    if bmain.older_than(405, 81) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                node_interface_single_value_to_structure_type(&mut tree.interface);
            }
        }
    }
    if bmain.older_than(405, 83) {
        for object in bmain.objects.iter_mut() {
            if let Some(fuzzyness) = &mut object.soft_fuzzyness {
                *fuzzyness = (*fuzzyness).max(1);
            }
        }
    }
    if bmain.older_than(405, 84) {
        for scene in bmain.scenes.iter_mut() {
            do_init_default_jitter_curves(scene);
        }
        for brush in bmain.brushes.iter_mut() {
            if brush.has_gpencil_settings {
                do_convert_gp_jitter_flags(brush);
            }
        }
    }
    if bmain.older_than(405, 86) {
        fix_curve_nurbs_knot_mode_custom(bmain);
    }
    if bmain.older_than(405, 87) {
        for tree in bmain.node_trees.iter_mut() {
            if tree.tree_type == NTREE_GEOMETRY {
                clamp_subdivision_node_level_input(tree);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(legacy: &str, storage: Vec<(&str, Scalar)>) -> BNode {
        BNode {
            name: "Node".into(),
            type_legacy: legacy.into(),
            width: 140.0,
            storage: Some(
                storage
                    .into_iter()
                    .map(|(n, v)| (n.to_string(), v))
                    .collect(),
            ),
            ..Default::default()
        }
    }

    #[test]
    fn option_specs_cover_all_conversions() {
        assert_eq!(OPTION_SPECS.len(), 42);
        assert_eq!(
            OPTION_SPECS.iter().map(|s| s.sockets.len()).sum::<usize>(),
            143
        );
        assert_eq!(
            OPTION_SPECS.iter().map(|s| s.anim.len()).sum::<usize>(),
            156
        );
    }

    #[test]
    fn mask_options_and_animation_rewrite() {
        let mut tree = BNodeTree {
            tree_type: NTREE_COMPOSIT,
            nodes: vec![{
                let mut n = node(
                    "CMP_NODE_MASK",
                    vec![
                        ("size_x", Scalar::Int(256)),
                        ("size_y", Scalar::Int(128)),
                    ],
                );
                n.custom1 = CMP_NODE_MASK_FLAG_MOTION_BLUR;
                n.custom2 = 8;
                n.custom3 = 0.5;
                n
            }],
            fcurves: vec![FCurve {
                rna_path: "nodes[\"Node\"].size_x".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let spec = option_spec("CMP_NODE_MASK").unwrap();
        apply_option_spec(&mut tree, 0, spec);
        apply_option_spec(&mut tree, 0, spec); // idempotent
        let inputs = &tree.nodes[0].inputs;
        assert_eq!(inputs.len(), 6);
        assert_eq!(inputs[0].value, SocketValue::Int(256));
        assert_eq!(inputs[2].value, SocketValue::Bool(true)); // Feather
        assert_eq!(inputs[3].value, SocketValue::Bool(true)); // Motion Blur
        assert!(tree.nodes[0].storage.is_none());
        apply_option_animation(&mut tree, 0, spec);
        assert_eq!(
            tree.fcurves[0].rna_path,
            "nodes[\"Node\"].inputs[0].default_value"
        );
    }

    #[test]
    fn expression_evaluation() {
        let mut n = node("CMP_NODE_SPLIT", vec![("zoom", Scalar::Float(0.5))]);
        n.custom1 = 25;
        assert_eq!(eval_source("node->custom1 / 100.0f", &n), 0.25);
        assert_eq!(eval_source("storage->zoom + 1.0f", &n), 1.5);
        assert_eq!(eval_source("ELEM(node->custom1, 25, 2)", &n), 1.0);
        assert_eq!(eval_transform("1.0f - value", 0.25), 0.75);
    }

    #[test]
    fn noise_offset_and_escape() {
        let mut fcurve = FCurve {
            modifiers: vec![
                FModifier {
                    modifier_type: FMODIFIER_TYPE_NOISE,
                    offset: 2.0,
                    size: 3.0,
                    ..Default::default()
                },
                FModifier {
                    modifier_type: FMODIFIER_TYPE_NOISE,
                    legacy_noise: true,
                    offset: 2.0,
                    size: 3.0,
                },
            ],
            ..Default::default()
        };
        version_fix_fcurve_noise_offset(&mut fcurve);
        assert_eq!(fcurve.modifiers[0].offset, 6.0);
        assert_eq!(fcurve.modifiers[1].offset, 2.0);
        assert_eq!(version_escape_curly_braces("a{b}c", 1024), "a{{b}}c");
    }

    #[test]
    fn bright_contrast_premultiply_wrap() {
        let mut tree = BNodeTree {
            tree_type: NTREE_COMPOSIT,
            nodes: vec![
                node("CMP_NODE_IMAGE", vec![]),
                {
                    let mut n = node("CMP_NODE_BRIGHTCONTRAST", vec![]);
                    n.custom1 = 1;
                    n.inputs = vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)];
                    n.outputs = vec![make_socket("Image", "SOCK_RGBA", SocketValue::None)];
                    n
                },
                node("CMP_NODE_VIEWER", vec![]),
            ],
            links: vec![
                BNodeLink {
                    from_node: 0,
                    from_socket: "Image".into(),
                    to_node: 1,
                    to_socket: "Image".into(),
                },
                BNodeLink {
                    from_node: 1,
                    from_socket: "Image".into(),
                    to_node: 2,
                    to_socket: "Image".into(),
                },
            ],
            ..Default::default()
        };
        do_version_bright_contrast_remove_premultiplied(&mut tree);
        assert_eq!(
            tree.nodes
                .iter()
                .filter(|n| n.type_legacy == "CMP_NODE_PREMULKEY")
                .count(),
            2
        );
        assert!(!tree.links.iter().any(|l| l.from_node == 0 && l.to_node == 1));
    }
}
