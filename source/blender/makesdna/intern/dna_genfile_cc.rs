//! Rust port of upstream `source/blender/makesdna/intern/dna_genfile.cc`.
//!
//! Lowest-level handling of the SDNA block stored in `.blend` files:
//! decoding the encoded struct descriptions, comparing an old SDNA
//! against the current one, reconstructing struct data field by field
//! across versions (including 32/64-bit pointer conversion and
//! primitive casts), encoding a subset SDNA for writing, alias
//! (renamed) name views, version-patch helpers, pointer gathering and
//! struct printing.
//!
//! SDNA blob layout: `SDNA`, then `NAME` (member names), `TYPE` (type
//! names), `TLEN` (type sizes as `short`s) and `STRC` (struct
//! definitions as short index pairs), each section 4-byte aligned.
//! Integers are stored in native endianness, as upstream.
//!
//! Self-contained: SDNA record types, rename tables and member-name
//! helpers are duplicated locally. Ownership replaces upstream's
//! borrowed pointers into the blob: names and structs are owned.

use std::collections::{HashMap, HashSet};
use std::io::Write;

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_genfile.cc";
pub const ORIGINAL_LINES: usize = 2528;
pub const STATUS: &str = "written-partial: DNA_sdna_current_get/print_struct_by_id need the generated DNAstr/DNAlen blob (not in this file) and take the current SDNA as a parameter instead; guardedalloc allocations become Vec; float printing uses Rust Display instead of fmt";

// ---------------------------------------------------------------------
// Neighbour types and tables (duplicated from DNA_sdna_types.h,
// DNA_genfile.h, dna_rename_defs.h, dna_utils).
// ---------------------------------------------------------------------

/// Struct index reserved for untyped raw byte buffers.
pub const SDNA_RAW_DATA_STRUCT_INDEX: i32 = 0;

/// Primitive SDNA types. Values are endianness-sensitive and must not
/// change; 5/6 were the deprecated `long`/`ulong`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SdnaType {
    Char = 0,
    Uchar = 1,
    Short = 2,
    Ushort = 3,
    Int = 4,
    Float = 7,
    Double = 8,
    Int64 = 9,
    Uint64 = 10,
    Void = 11,
    Int8 = 12,
    RawData = 13,
}

impl SdnaType {
    pub fn from_i32(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Char,
            1 => Self::Uchar,
            2 => Self::Short,
            3 => Self::Ushort,
            4 => Self::Int,
            7 => Self::Float,
            8 => Self::Double,
            9 => Self::Int64,
            10 => Self::Uint64,
            11 => Self::Void,
            12 => Self::Int8,
            13 => Self::RawData,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdnaBuiltinType {
    pub name: &'static str,
    pub size: i16,
    pub type_index: i32,
}

/// Built-in types in type-index order (`long`/`ulong` place-holders
/// keep indices aligned with [`SdnaType`]).
pub static BUILTIN_SDNA_TYPES: &[SdnaBuiltinType] = &[
    SdnaBuiltinType { name: "char", size: 1, type_index: 0 },
    SdnaBuiltinType { name: "uchar", size: 1, type_index: 1 },
    SdnaBuiltinType { name: "short", size: 2, type_index: 2 },
    SdnaBuiltinType { name: "ushort", size: 2, type_index: 3 },
    SdnaBuiltinType { name: "int", size: 4, type_index: 4 },
    SdnaBuiltinType { name: "long", size: 4, type_index: 5 },
    SdnaBuiltinType { name: "ulong", size: 4, type_index: 6 },
    SdnaBuiltinType { name: "float", size: 4, type_index: 7 },
    SdnaBuiltinType { name: "double", size: 8, type_index: 8 },
    SdnaBuiltinType { name: "int64_t", size: 8, type_index: 9 },
    SdnaBuiltinType { name: "uint64_t", size: 8, type_index: 10 },
    SdnaBuiltinType { name: "void", size: 0, type_index: 11 },
    SdnaBuiltinType { name: "int8_t", size: 1, type_index: 12 },
];

/// How an old struct compares to the current SDNA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SdnaStructCompare {
    /// Struct disappeared; its data will not be loaded.
    Removed = 0,
    /// Identical; can be loaded with a straight memory copy.
    Equal = 1,
    /// Different; needs field-by-field conversion.
    NotEqual = 2,
    /// Temporary state while compare flags are computed.
    Unknown = 3,
}

pub const SDNA_CMP_REMOVED: u8 = SdnaStructCompare::Removed as u8;
pub const SDNA_CMP_EQUAL: u8 = SdnaStructCompare::Equal as u8;
pub const SDNA_CMP_NOT_EQUAL: u8 = SdnaStructCompare::NotEqual as u8;
pub const SDNA_CMP_UNKNOWN: u8 = SdnaStructCompare::Unknown as u8;

/// One struct member: indices into the SDNA type/member name tables.
/// Layout is two `short`s, exactly as stored in the blob.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SdnaStructMember {
    pub type_index: i16,
    pub member_index: i16,
}

/// One struct definition. Upstream this is a header plus a flexible
/// array member pointing into the blob; here members are owned.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SdnaStruct {
    pub type_index: i16,
    pub members: Vec<SdnaStructMember>,
}

impl SdnaStruct {
    pub fn members_num(&self) -> i32 {
        self.members.len() as i32
    }
}

/// Alias (current-name) view of an SDNA, lazily built.
#[derive(Clone, Debug, Default)]
pub struct SdnaAlias {
    /// Aligned with `Sdna::types`.
    pub types: Vec<String>,
    /// Aligned with `Sdna::members` (after name expansion).
    pub members: Vec<String>,
    pub types_to_structs_map: HashMap<String, i32>,
}

/// Decoded SDNA.
#[derive(Clone, Debug, Default)]
pub struct Sdna {
    /// The encoded blob this was decoded from (owned copy).
    pub data: Vec<u8>,
    pub data_alloc: bool,
    /// Size of a pointer in the file this SDNA came from (4 or 8),
    /// derived from the `ListBase` struct size.
    pub pointer_size: i32,
    pub types: Vec<String>,
    pub types_size: Vec<i16>,
    /// Allocation alignment per type.
    pub types_alignment: Vec<i32>,
    pub structs: Vec<SdnaStruct>,
    pub members: Vec<String>,
    /// Array element count per member name (1 when not an array).
    pub members_array_num: Vec<i16>,
    pub types_to_structs_map: HashMap<String, i32>,
    pub alias: SdnaAlias,
    /// Arena for renamed strings created by patching/aliasing.
    pub mem_arena: Vec<String>,
}

impl Sdna {
    pub fn types_num(&self) -> i32 {
        self.types.len() as i32
    }
    pub fn members_num(&self) -> i32 {
        self.members.len() as i32
    }
    pub fn data_size(&self) -> i32 {
        self.data.len() as i32
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DnaRenameMaps {
    pub types: HashMap<String, String>,
    pub members: HashMap<(String, String), String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructRename {
    pub old_name: &'static str,
    pub new_name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemberRename {
    pub new_struct_name: &'static str,
    pub old_name: &'static str,
    pub new_name: &'static str,
}

pub const STRUCT_RENAMES: &[StructRename] = &[
    StructRename { old_name: "ActionChannelBag", new_name: "ActionChannelbag" },
    StructRename { old_name: "Lamp", new_name: "Light" },
    StructRename { old_name: "NodeImageMultiFile", new_name: "NodeCompositorFileOutput" },
    StructRename { old_name: "SeqConnection", new_name: "StripConnection" },
    StructRename { old_name: "SeqRetimingHandle", new_name: "SeqRetimingKey" },
    StructRename { old_name: "Sequence", new_name: "Strip" },
    StructRename { old_name: "SequenceModifierData", new_name: "StripModifierData" },
    StructRename { old_name: "SpaceButs", new_name: "SpaceProperties" },
    StructRename { old_name: "SpaceIpo", new_name: "SpaceGraph" },
    StructRename { old_name: "SpaceOops", new_name: "SpaceOutliner" },
    StructRename { old_name: "Strip", new_name: "StripData" },
    StructRename { old_name: "TransformVars", new_name: "TransformVarsLegacy" },
];

pub const MEMBER_RENAMES: &[MemberRename] = &[
    MemberRename { new_struct_name: "ActionSlot", old_name: "name", new_name: "identifier" },
    MemberRename { new_struct_name: "AnimData", old_name: "slot_name", new_name: "last_slot_identifier" },
    MemberRename { new_struct_name: "AnimData", old_name: "tmp_slot_name", new_name: "tmp_last_slot_identifier" },
    MemberRename { new_struct_name: "BPoint", old_name: "alfa", new_name: "tilt" },
    MemberRename { new_struct_name: "BezTriple", old_name: "alfa", new_name: "tilt" },
    MemberRename { new_struct_name: "Bone", old_name: "curveInX", new_name: "curve_in_x" },
    MemberRename { new_struct_name: "Bone", old_name: "curveInY", new_name: "curve_in_z" },
    MemberRename { new_struct_name: "Bone", old_name: "curveOutX", new_name: "curve_out_x" },
    MemberRename { new_struct_name: "Bone", old_name: "curveOutY", new_name: "curve_out_z" },
    MemberRename { new_struct_name: "Bone", old_name: "scaleIn", new_name: "scale_in_x" },
    MemberRename { new_struct_name: "Bone", old_name: "scaleOut", new_name: "scale_out_x" },
    MemberRename { new_struct_name: "Bone", old_name: "scale_in_y", new_name: "scale_in_z" },
    MemberRename { new_struct_name: "Bone", old_name: "scale_out_y", new_name: "scale_out_z" },
    MemberRename { new_struct_name: "Brush", old_name: "curve", new_name: "curve_distance_falloff" },
    MemberRename { new_struct_name: "Brush", old_name: "curve_preset", new_name: "curve_distance_falloff_preset" },
    MemberRename { new_struct_name: "Brush", old_name: "curves_sculpt_tool", new_name: "curves_sculpt_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "falloff_angle", new_name: "falloff_angle_legacy" },
    MemberRename { new_struct_name: "Brush", old_name: "gpencil_sculpt_tool", new_name: "gpencil_sculpt_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "gpencil_tool", new_name: "gpencil_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "gpencil_vertex_tool", new_name: "gpencil_vertex_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "gpencil_weight_tool", new_name: "gpencil_weight_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "imagepaint_tool", new_name: "image_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "sculpt_tool", new_name: "sculpt_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "unprojected_radius", new_name: "unprojected_size" },
    MemberRename { new_struct_name: "Brush", old_name: "vertexpaint_tool", new_name: "vertex_brush_type" },
    MemberRename { new_struct_name: "Brush", old_name: "weightpaint_tool", new_name: "weight_brush_type" },
    MemberRename { new_struct_name: "BrushGpencilSettings", old_name: "gradient_f", new_name: "hardness" },
    MemberRename { new_struct_name: "BrushGpencilSettings", old_name: "gradient_s", new_name: "aspect_ratio" },
    MemberRename { new_struct_name: "Camera", old_name: "YF_dofdist", new_name: "dof_distance" },
    MemberRename { new_struct_name: "Camera", old_name: "clipend", new_name: "clip_end" },
    MemberRename { new_struct_name: "Camera", old_name: "clipsta", new_name: "clip_start" },
    MemberRename { new_struct_name: "Camera", old_name: "dtx", new_name: "composition_guide_flags" },
    MemberRename { new_struct_name: "Collection", old_name: "dupli_ofs", new_name: "instance_offset" },
    MemberRename { new_struct_name: "Curve", old_name: "ext1", new_name: "extrude" },
    MemberRename { new_struct_name: "Curve", old_name: "ext2", new_name: "bevel_radius" },
    MemberRename { new_struct_name: "Curve", old_name: "len_wchar", new_name: "len_char32" },
    MemberRename { new_struct_name: "Curve", old_name: "loc", new_name: "texspace_location" },
    MemberRename { new_struct_name: "Curve", old_name: "size", new_name: "texspace_size" },
    MemberRename { new_struct_name: "Curve", old_name: "texflag", new_name: "texspace_flag" },
    MemberRename { new_struct_name: "Curve", old_name: "type", new_name: "ob_type" },
    MemberRename { new_struct_name: "Curve", old_name: "width", new_name: "offset" },
    MemberRename { new_struct_name: "Curves", old_name: "attributes_active_index", new_name: "attributes_active_index_legacy" },
    MemberRename { new_struct_name: "CurvesGeometry", old_name: "curve_data", new_name: "curve_data_legacy" },
    MemberRename { new_struct_name: "CurvesGeometry", old_name: "curve_size", new_name: "curve_num" },
    MemberRename { new_struct_name: "CurvesGeometry", old_name: "point_size", new_name: "point_num" },
    MemberRename { new_struct_name: "CustomDataExternal", old_name: "filename", new_name: "filepath" },
    MemberRename { new_struct_name: "Editing", old_name: "act_seq", new_name: "act_strip" },
    MemberRename { new_struct_name: "Editing", old_name: "over_border", new_name: "overlay_frame_rect" },
    MemberRename { new_struct_name: "Editing", old_name: "over_cfra", new_name: "overlay_frame_abs" },
    MemberRename { new_struct_name: "Editing", old_name: "over_flag", new_name: "overlay_frame_flag" },
    MemberRename { new_struct_name: "Editing", old_name: "over_ofs", new_name: "overlay_frame_ofs" },
    MemberRename { new_struct_name: "FCurve", old_name: "rna_path", new_name: "rna_path_ptr" },
    MemberRename { new_struct_name: "FileAssetSelectParams", old_name: "import_type", new_name: "import_method" },
    MemberRename { new_struct_name: "FileGlobal", old_name: "filename", new_name: "filepath" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "cache_frame_pause_guiding", new_name: "cache_frame_pause_guide" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "guiding_alpha", new_name: "guide_alpha" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "guiding_beta", new_name: "guide_beta" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "guiding_parent", new_name: "guide_parent" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "guiding_source", new_name: "guide_source" },
    MemberRename { new_struct_name: "FluidDomainSettings", old_name: "guiding_vel_factor", new_name: "guide_vel_factor" },
    MemberRename { new_struct_name: "FluidEffectorSettings", old_name: "guiding_mode", new_name: "guide_mode" },
    MemberRename { new_struct_name: "GreasePencil", old_name: "drawing_array_size", new_name: "drawing_array_num" },
    MemberRename { new_struct_name: "GreasePencil", old_name: "layers_data", new_name: "layers_data_legacy" },
    MemberRename { new_struct_name: "GreasePencil", old_name: "material_array_size", new_name: "material_array_num" },
    MemberRename { new_struct_name: "GreasePencilLayerFramesMapStorage", old_name: "size", new_name: "num" },
    MemberRename { new_struct_name: "GreasePencilLineartModifierData", old_name: "thickness", new_name: "thickness_legacy" },
    MemberRename { new_struct_name: "HookModifierData", old_name: "totindex", new_name: "indexar_num" },
    MemberRename { new_struct_name: "Image", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "ImageFormatData", old_name: "planes", new_name: "color_mode" },
    MemberRename { new_struct_name: "LaplacianDeformModifierData", old_name: "total_verts", new_name: "verts_num" },
    MemberRename { new_struct_name: "Library", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "Light", old_name: "clipend", new_name: "clipend_deprecated" },
    MemberRename { new_struct_name: "Light", old_name: "energy", new_name: "energy_deprecated" },
    MemberRename { new_struct_name: "Light", old_name: "energy_new", new_name: "energy" },
    MemberRename { new_struct_name: "LineartGpencilModifierData", old_name: "line_types", new_name: "edge_types" },
    MemberRename { new_struct_name: "LineartGpencilModifierData", old_name: "transparency_flags", new_name: "mask_switches" },
    MemberRename { new_struct_name: "LineartGpencilModifierData", old_name: "transparency_mask", new_name: "material_mask_bits" },
    MemberRename { new_struct_name: "MDefCell", old_name: "totinfluence", new_name: "influences_num" },
    MemberRename { new_struct_name: "MEdge", old_name: "bweight", new_name: "bweight_legacy" },
    MemberRename { new_struct_name: "MEdge", old_name: "crease", new_name: "crease_legacy" },
    MemberRename { new_struct_name: "MEdge", old_name: "flag", new_name: "flag_legacy" },
    MemberRename { new_struct_name: "MPoly", old_name: "flag", new_name: "flag_legacy" },
    MemberRename { new_struct_name: "MPoly", old_name: "mat_nr", new_name: "mat_nr_legacy" },
    MemberRename { new_struct_name: "MTex", old_name: "brush_angle_mode", new_name: "brush_angle_mode_legacy" },
    MemberRename { new_struct_name: "MTex", old_name: "random_angle", new_name: "random_angle_legacy" },
    MemberRename { new_struct_name: "MTex", old_name: "rot", new_name: "rot_legacy" },
    MemberRename { new_struct_name: "MVert", old_name: "bweight", new_name: "bweight_legacy" },
    MemberRename { new_struct_name: "MVert", old_name: "co", new_name: "co_legacy" },
    MemberRename { new_struct_name: "MVert", old_name: "flag", new_name: "flag_legacy" },
    MemberRename { new_struct_name: "MaskLayer", old_name: "restrictflag", new_name: "visibility_flag" },
    MemberRename { new_struct_name: "MaterialLineArt", old_name: "transparency_mask", new_name: "material_mask_bits" },
    MemberRename { new_struct_name: "Mesh", old_name: "edata", new_name: "edge_data" },
    MemberRename { new_struct_name: "Mesh", old_name: "fdata", new_name: "fdata_legacy" },
    MemberRename { new_struct_name: "Mesh", old_name: "ldata", new_name: "corner_data" },
    MemberRename { new_struct_name: "Mesh", old_name: "loc", new_name: "texspace_location" },
    MemberRename { new_struct_name: "Mesh", old_name: "pdata", new_name: "face_data" },
    MemberRename { new_struct_name: "Mesh", old_name: "poly_offset_indices", new_name: "face_offset_indices" },
    MemberRename { new_struct_name: "Mesh", old_name: "size", new_name: "texspace_size" },
    MemberRename { new_struct_name: "Mesh", old_name: "smoothresh", new_name: "smoothresh_legacy" },
    MemberRename { new_struct_name: "Mesh", old_name: "texflag", new_name: "texspace_flag" },
    MemberRename { new_struct_name: "Mesh", old_name: "totedge", new_name: "edges_num" },
    MemberRename { new_struct_name: "Mesh", old_name: "totface", new_name: "totface_legacy" },
    MemberRename { new_struct_name: "Mesh", old_name: "totloop", new_name: "corners_num" },
    MemberRename { new_struct_name: "Mesh", old_name: "totpoly", new_name: "faces_num" },
    MemberRename { new_struct_name: "Mesh", old_name: "totvert", new_name: "verts_num" },
    MemberRename { new_struct_name: "Mesh", old_name: "vdata", new_name: "vert_data" },
    MemberRename { new_struct_name: "MeshDeformModifierData", old_name: "totcagevert", new_name: "cage_verts_num" },
    MemberRename { new_struct_name: "MeshDeformModifierData", old_name: "totinfluence", new_name: "influences_num" },
    MemberRename { new_struct_name: "MeshDeformModifierData", old_name: "totvert", new_name: "verts_num" },
    MemberRename { new_struct_name: "MetaBall", old_name: "loc", new_name: "texspace_location" },
    MemberRename { new_struct_name: "MetaBall", old_name: "size", new_name: "texspace_size" },
    MemberRename { new_struct_name: "MetaBall", old_name: "texflag", new_name: "texspace_flag" },
    MemberRename { new_struct_name: "MetaStack", old_name: "parseq", new_name: "parent_strip" },
    MemberRename { new_struct_name: "MovieClip", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "MovieTracking", old_name: "act_plane_track", new_name: "act_plane_track_legacy" },
    MemberRename { new_struct_name: "MovieTracking", old_name: "act_track", new_name: "act_track_legacy" },
    MemberRename { new_struct_name: "MovieTracking", old_name: "plane_tracks", new_name: "plane_tracks_legacy" },
    MemberRename { new_struct_name: "MovieTracking", old_name: "reconstruction", new_name: "reconstruction_legacy" },
    MemberRename { new_struct_name: "MovieTracking", old_name: "tracks", new_name: "tracks_legacy" },
    MemberRename { new_struct_name: "MovieTrackingCamera", old_name: "principal", new_name: "principal_legacy" },
    MemberRename { new_struct_name: "MovieTrackingSettings", old_name: "keyframe1", new_name: "keyframe1_legacy" },
    MemberRename { new_struct_name: "MovieTrackingSettings", old_name: "keyframe2", new_name: "keyframe2_legacy" },
    MemberRename { new_struct_name: "MovieTrackingStabilization", old_name: "rot_track", new_name: "rot_track_legacy" },
    MemberRename { new_struct_name: "MovieTrackingTrack", old_name: "pat_max", new_name: "pat_max_legacy" },
    MemberRename { new_struct_name: "MovieTrackingTrack", old_name: "pat_min", new_name: "pat_min_legacy" },
    MemberRename { new_struct_name: "MovieTrackingTrack", old_name: "search_max", new_name: "search_max_legacy" },
    MemberRename { new_struct_name: "MovieTrackingTrack", old_name: "search_min", new_name: "search_min_legacy" },
    MemberRename { new_struct_name: "NlaStrip", old_name: "action_slot_name", new_name: "last_slot_identifier" },
    MemberRename { new_struct_name: "NodeCompositorFileOutput", old_name: "active_input", new_name: "active_item_index" },
    MemberRename { new_struct_name: "NodeCompositorFileOutput", old_name: "base_path", new_name: "directory" },
    MemberRename { new_struct_name: "NodeCryptomatte", old_name: "num_inputs", new_name: "inputs_num" },
    MemberRename { new_struct_name: "NodeGeometryAttributeCapture", old_name: "data_type", new_name: "data_type_legacy" },
    MemberRename { new_struct_name: "NodeGeometryViewer", old_name: "data_type", new_name: "data_type_legacy" },
    MemberRename { new_struct_name: "NodeTexSky", old_name: "dust_density", new_name: "aerosol_density" },
    MemberRename { new_struct_name: "NodesModifierData", old_name: "settings", new_name: "settings_legacy" },
    MemberRename { new_struct_name: "NodesModifierData", old_name: "simulation_bake_directory", new_name: "bake_directory" },
    MemberRename { new_struct_name: "Object", old_name: "col", new_name: "color" },
    MemberRename { new_struct_name: "Object", old_name: "dup_group", new_name: "instance_collection" },
    MemberRename { new_struct_name: "Object", old_name: "dupfacesca", new_name: "instance_faces_scale" },
    MemberRename { new_struct_name: "Object", old_name: "restrictflag", new_name: "visibility_flag" },
    MemberRename { new_struct_name: "Object", old_name: "size", new_name: "scale" },
    MemberRename { new_struct_name: "OpacityGpencilModifierData", old_name: "hardeness", new_name: "hardness" },
    MemberRename { new_struct_name: "Paint", old_name: "num_input_samples", new_name: "num_input_samples_deprecated" },
    MemberRename { new_struct_name: "ParticleSettings", old_name: "child_nbr", new_name: "child_percent" },
    MemberRename { new_struct_name: "ParticleSettings", old_name: "dup_group", new_name: "instance_collection" },
    MemberRename { new_struct_name: "ParticleSettings", old_name: "dup_ob", new_name: "instance_object" },
    MemberRename { new_struct_name: "ParticleSettings", old_name: "dupliweights", new_name: "instance_weights" },
    MemberRename { new_struct_name: "ParticleSettings", old_name: "ren_child_nbr", new_name: "child_render_percent" },
    MemberRename { new_struct_name: "PointCloud", old_name: "pdata", new_name: "pdata_legacy" },
    MemberRename { new_struct_name: "RenderData", old_name: "bake_filter", new_name: "bake_margin" },
    MemberRename { new_struct_name: "RenderData", old_name: "blurfac", new_name: "motion_blur_shutter" },
    MemberRename { new_struct_name: "RenderData", old_name: "planes", new_name: "color_mode" },
    MemberRename { new_struct_name: "RigidBodyWorld", old_name: "steps_per_second", new_name: "substeps_per_frame" },
    MemberRename { new_struct_name: "SDefBind", old_name: "numverts", new_name: "verts_num" },
    MemberRename { new_struct_name: "SDefVert", old_name: "numbinds", new_name: "binds_num" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "gtao_focus", new_name: "fast_gi_bias" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "gtao_quality", new_name: "fast_gi_quality" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "gtao_resolution", new_name: "fast_gi_resolution" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "motion_blur_position", new_name: "motion_blur_position_deprecated" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "motion_blur_shutter", new_name: "motion_blur_shutter_deprecated" },
    MemberRename { new_struct_name: "SceneEEVEE", old_name: "shadow_cube_size", new_name: "shadow_cube_size_deprecated" },
    MemberRename { new_struct_name: "Sculpt", old_name: "radial_symm", new_name: "radial_symm_legacy" },
    MemberRename { new_struct_name: "SpaceConsole", old_name: "lheight", new_name: "line_height" },
    MemberRename { new_struct_name: "SpaceImage", old_name: "pixel_snap_mode", new_name: "pixel_round_mode" },
    MemberRename { new_struct_name: "SpaceNode", old_name: "geometry_nodes_tool_tree", new_name: "selected_node_group" },
    MemberRename { new_struct_name: "SpaceNode", old_name: "geometry_nodes_type", new_name: "node_tree_sub_type" },
    MemberRename { new_struct_name: "SpaceSeq", old_name: "overlay_type", new_name: "overlay_frame_type" },
    MemberRename { new_struct_name: "SpaceText", old_name: "lheight", new_name: "line_height" },
    MemberRename { new_struct_name: "SpeedControlVars", old_name: "globalSpeed", new_name: "globalSpeed_legacy" },
    MemberRename { new_struct_name: "Strip", old_name: "endstill", new_name: "endstill_legacy" },
    MemberRename { new_struct_name: "Strip", old_name: "machine", new_name: "channel" },
    MemberRename { new_struct_name: "Strip", old_name: "pitch", new_name: "pitch_legacy" },
    MemberRename { new_struct_name: "Strip", old_name: "retiming_handle_num", new_name: "retiming_keys_num" },
    MemberRename { new_struct_name: "Strip", old_name: "retiming_handles", new_name: "retiming_keys" },
    MemberRename { new_struct_name: "Strip", old_name: "seq1", new_name: "input1" },
    MemberRename { new_struct_name: "Strip", old_name: "seq2", new_name: "input2" },
    MemberRename { new_struct_name: "Strip", old_name: "speed_fader", new_name: "speed_fader_legacy" },
    MemberRename { new_struct_name: "Strip", old_name: "startstill", new_name: "startstill_legacy" },
    MemberRename { new_struct_name: "Strip", old_name: "strip", new_name: "data" },
    MemberRename { new_struct_name: "StripConnection", old_name: "seq_ref", new_name: "strip_ref" },
    MemberRename { new_struct_name: "StripData", old_name: "color_balance", new_name: "color_balance_legacy" },
    MemberRename { new_struct_name: "StripData", old_name: "dir", new_name: "dirpath" },
    MemberRename { new_struct_name: "StripElem", old_name: "name", new_name: "filename" },
    MemberRename { new_struct_name: "StripModifierData", old_name: "mask_sequence", new_name: "mask_strip" },
    MemberRename { new_struct_name: "StripProxy", old_name: "dir", new_name: "dirpath" },
    MemberRename { new_struct_name: "StripProxy", old_name: "file", new_name: "filename" },
    MemberRename { new_struct_name: "SurfaceDeformModifierData", old_name: "num_mesh_verts", new_name: "mesh_verts_num" },
    MemberRename { new_struct_name: "SurfaceDeformModifierData", old_name: "numpoly", new_name: "target_polys_num" },
    MemberRename { new_struct_name: "SurfaceDeformModifierData", old_name: "numverts", new_name: "bind_verts_num" },
    MemberRename { new_struct_name: "Text", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "TextVars", old_name: "align_y", new_name: "align_y_legacy" },
    MemberRename { new_struct_name: "TextVars", old_name: "text", new_name: "text_legacy" },
    MemberRename { new_struct_name: "ThemeSpace", old_name: "show_back_grad", new_name: "background_type" },
    MemberRename { new_struct_name: "UVProjectModifierData", old_name: "num_projectors", new_name: "projectors_num" },
    MemberRename { new_struct_name: "UnifiedPaintSettings", old_name: "unprojected_radius", new_name: "unprojected_size" },
    MemberRename { new_struct_name: "UserDef", old_name: "autokey_flag", new_name: "keying_flag" },
    MemberRename { new_struct_name: "UserDef", old_name: "geometry_nodes_stack_limit", new_name: "nodes_stack_limit" },
    MemberRename { new_struct_name: "UserDef", old_name: "gp_manhattendist", new_name: "gp_manhattandist" },
    MemberRename { new_struct_name: "UserDef", old_name: "max_shader_compilation_subprocesses", new_name: "gpu_shader_workers" },
    MemberRename { new_struct_name: "UserDef", old_name: "ndof_orbit_sensitivity", new_name: "ndof_rotation_sensitivity" },
    MemberRename { new_struct_name: "UserDef", old_name: "ndof_sensitivity", new_name: "ndof_translation_sensitivity" },
    MemberRename { new_struct_name: "UserDef", old_name: "pythondir", new_name: "pythondir_legacy" },
    MemberRename { new_struct_name: "UserDef_Experimental", old_name: "use_sculpt_texture_paint", new_name: "use_3d_texture_paint" },
    MemberRename { new_struct_name: "UvSculpt", old_name: "curve_preset", new_name: "curve_distance_falloff_preset" },
    MemberRename { new_struct_name: "UvSculpt", old_name: "strength_curve", new_name: "curve_distance_falloff" },
    MemberRename { new_struct_name: "VFont", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "View3D", old_name: "far", new_name: "clip_end" },
    MemberRename { new_struct_name: "View3D", old_name: "local_collections_uuid", new_name: "local_collections_uid" },
    MemberRename { new_struct_name: "View3D", old_name: "local_view_uuid", new_name: "local_view_uid" },
    MemberRename { new_struct_name: "View3D", old_name: "near", new_name: "clip_start" },
    MemberRename { new_struct_name: "View3D", old_name: "ob_centre", new_name: "ob_center" },
    MemberRename { new_struct_name: "View3D", old_name: "ob_centre_bone", new_name: "ob_center_bone" },
    MemberRename { new_struct_name: "View3D", old_name: "ob_centre_cursor", new_name: "ob_center_cursor" },
    MemberRename { new_struct_name: "View3D", old_name: "vignette_aperture", new_name: "xr_vignette_aperture" },
    MemberRename { new_struct_name: "bActionConstraint", old_name: "action_slot_name", new_name: "last_slot_identifier" },
    MemberRename { new_struct_name: "bActionGroup", old_name: "channel_bag", new_name: "channelbag" },
    MemberRename { new_struct_name: "bArmature", old_name: "collections", new_name: "collections_legacy" },
    MemberRename { new_struct_name: "bGPDstroke", old_name: "gradient_f", new_name: "hardness" },
    MemberRename { new_struct_name: "bGPDstroke", old_name: "gradient_s", new_name: "aspect_ratio" },
    MemberRename { new_struct_name: "bNode", old_name: "locx", new_name: "locx_legacy" },
    MemberRename { new_struct_name: "bNode", old_name: "locy", new_name: "locy_legacy" },
    MemberRename { new_struct_name: "bNode", old_name: "offsetx", new_name: "offsetx_legacy" },
    MemberRename { new_struct_name: "bNode", old_name: "offsety", new_name: "offsety_legacy" },
    MemberRename { new_struct_name: "bNode", old_name: "type", new_name: "type_legacy" },
    MemberRename { new_struct_name: "bNodeLink", old_name: "multi_input_socket_index", new_name: "multi_input_sort_id" },
    MemberRename { new_struct_name: "bNodeTree", old_name: "inputs", new_name: "inputs_legacy" },
    MemberRename { new_struct_name: "bNodeTree", old_name: "outputs", new_name: "outputs_legacy" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "curveInX", new_name: "curve_in_x" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "curveInY", new_name: "curve_in_z" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "curveOutX", new_name: "curve_out_x" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "curveOutY", new_name: "curve_out_z" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "scaleIn", new_name: "scale_in_x" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "scaleOut", new_name: "scale_out_x" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "scale_in_y", new_name: "scale_in_z" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "scale_out_y", new_name: "scale_out_z" },
    MemberRename { new_struct_name: "bPoseChannel", old_name: "size", new_name: "scale" },
    MemberRename { new_struct_name: "bSameVolumeConstraint", old_name: "flag", new_name: "free_axis" },
    MemberRename { new_struct_name: "bSound", old_name: "name", new_name: "filepath" },
    MemberRename { new_struct_name: "bTheme", old_name: "tact", new_name: "space_action" },
    MemberRename { new_struct_name: "bTheme", old_name: "tbuts", new_name: "space_properties" },
    MemberRename { new_struct_name: "bTheme", old_name: "tclip", new_name: "space_clip" },
    MemberRename { new_struct_name: "bTheme", old_name: "tconsole", new_name: "space_console" },
    MemberRename { new_struct_name: "bTheme", old_name: "text", new_name: "space_text" },
    MemberRename { new_struct_name: "bTheme", old_name: "tfile", new_name: "space_file" },
    MemberRename { new_struct_name: "bTheme", old_name: "tima", new_name: "space_image" },
    MemberRename { new_struct_name: "bTheme", old_name: "tinfo", new_name: "space_info" },
    MemberRename { new_struct_name: "bTheme", old_name: "tipo", new_name: "space_graph" },
    MemberRename { new_struct_name: "bTheme", old_name: "tnla", new_name: "space_nla" },
    MemberRename { new_struct_name: "bTheme", old_name: "tnode", new_name: "space_node" },
    MemberRename { new_struct_name: "bTheme", old_name: "toops", new_name: "space_outliner" },
    MemberRename { new_struct_name: "bTheme", old_name: "tseq", new_name: "space_sequencer" },
    MemberRename { new_struct_name: "bTheme", old_name: "tstatusbar", new_name: "space_statusbar" },
    MemberRename { new_struct_name: "bTheme", old_name: "ttopbar", new_name: "space_topbar" },
    MemberRename { new_struct_name: "bTheme", old_name: "tuserpref", new_name: "space_preferences" },
    MemberRename { new_struct_name: "bTheme", old_name: "tv3d", new_name: "space_view3d" },
    MemberRename { new_struct_name: "bUserAssetLibrary", old_name: "path", new_name: "dirpath" },
    MemberRename { new_struct_name: "uiFontStyle", old_name: "shadow", new_name: "shadow_legacy" },
    MemberRename { new_struct_name: "uiFontStyle", old_name: "shadowalpha", new_name: "shadowalpha_legacy" },
    MemberRename { new_struct_name: "uiFontStyle", old_name: "shadowcolor", new_name: "shadowcolor_legacy" },
    MemberRename { new_struct_name: "uiFontStyle", old_name: "shadx", new_name: "shadx_legacy" },
    MemberRename { new_struct_name: "uiFontStyle", old_name: "shady", new_name: "shady_legacy" },
    MemberRename { new_struct_name: "bNodeTreeInterfaceSocket", old_name: "name", new_name: "name_" },
    MemberRename { new_struct_name: "bNodeTreeInterfaceSocket", old_name: "description", new_name: "description_" },
    MemberRename { new_struct_name: "bNodeTreeInterfacePanel", old_name: "name", new_name: "name_" },
    MemberRename { new_struct_name: "bNodeTreeInterfacePanel", old_name: "description", new_name: "description_" },
    MemberRename { new_struct_name: "ListBase", old_name: "first", new_name: "first_" },
    MemberRename { new_struct_name: "ListBase", old_name: "last", new_name: "last_" },
    MemberRename { new_struct_name: "wmWindow", old_name: "global_area_map", new_name: "global_areas" },
];

fn dna_rename_maps_static_to_alias() -> DnaRenameMaps {
    let mut data = DnaRenameMaps::default();
    let mut struct_alias_to_static: HashMap<String, String> = HashMap::new();
    for rename in STRUCT_RENAMES {
        data.types
            .insert(rename.old_name.to_owned(), rename.new_name.to_owned());
        struct_alias_to_static
            .insert(rename.new_name.to_owned(), rename.old_name.to_owned());
    }
    for rename in MEMBER_RENAMES {
        let struct_static = struct_alias_to_static
            .get(rename.new_struct_name)
            .cloned()
            .unwrap_or_else(|| rename.new_struct_name.to_owned());
        data.members.insert(
            (struct_static, rename.old_name.to_owned()),
            rename.new_name.to_owned(),
        );
    }
    data
}

/// Legacy hack, stored -> current. Compatibility only, never extend.
pub fn dna_struct_rename_legacy_hack_alias_from_static(name: &str) -> &str {
    match name {
        "Screen" => "bScreen",
        "Group" => "Collection",
        "GroupObject" => "CollectionObject",
        _ => name,
    }
}

/// Legacy hack, current -> stored. Compatibility only, never extend.
pub fn dna_struct_rename_legacy_hack_static_from_alias(name: &str) -> &str {
    match name {
        "bScreen" => "Screen",
        "Collection" => "Group",
        "CollectionObject" => "GroupObject",
        _ => name,
    }
}

pub fn dna_member_array_num(member_full: &str) -> i32 {
    let mut result = 1;
    let mut current = 0;
    for c in member_full.chars() {
        match c {
            '[' => current = 0,
            ']' => result *= current,
            '0'..='9' => current = current * 10 + (c as i32 - '0' as i32),
            _ => {}
        }
    }
    result
}

fn is_identifier(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

pub fn dna_member_id_offset_start(member_full: &str) -> u32 {
    let bytes = member_full.as_bytes();
    let mut offset = 0;
    while offset < bytes.len() && !is_identifier(bytes[offset]) {
        offset += 1;
    }
    offset as u32
}

pub fn dna_member_id_string_ref(member_full: &str) -> &str {
    let start = dna_member_id_offset_start(member_full) as usize;
    let rest = &member_full[start..];
    let mut end = 0;
    while end < rest.len() && is_identifier(rest.as_bytes()[end]) {
        end += 1;
    }
    &rest[..end]
}

pub fn dna_member_id_match(member_id: &str, member_full: &str) -> Option<u32> {
    let offset = dna_member_id_offset_start(member_full) as usize;
    let trimmed = &member_full[offset..];
    if let Some(rest) = trimmed.strip_prefix(member_id) {
        if rest.is_empty() || !is_identifier(rest.as_bytes()[0]) {
            return Some(offset as u32);
        }
    }
    None
}

fn dna_member_id_rename_owned(
    member_id_src: &str,
    member_id_dst: &str,
    member_full_src: &str,
    offset: u32,
) -> String {
    let offset = offset as usize;
    let mut renamed = String::new();
    renamed.push_str(&member_full_src[..offset]);
    renamed.push_str(member_id_dst);
    renamed.push_str(&member_full_src[offset + member_id_src.len()..]);
    renamed
}

// ---------------------------------------------------------------------
// Basic queries.
// ---------------------------------------------------------------------

pub fn dna_struct_size(sdna: &Sdna, struct_index: i32) -> i32 {
    i32::from(sdna.types_size[sdna.structs[struct_index as usize].type_index as usize])
}

/// True when the member name indicates a pointer or function pointer.
pub fn is_pointer(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first() == Some(&b'*') || (bytes.first() == Some(&b'(') && bytes.get(1) == Some(&b'*'))
}

pub fn dna_struct_member_size(sdna: &Sdna, type_index: i16, member_index: i16) -> i32 {
    let name = &sdna.members[member_index as usize];
    if is_pointer(name) {
        sdna.pointer_size * i32::from(sdna.members_array_num[member_index as usize])
    } else if sdna.types_size[type_index as usize] != 0 {
        i32::from(sdna.types_size[type_index as usize])
            * i32::from(sdna.members_array_num[member_index as usize])
    } else {
        0
    }
}

fn dna_struct_find_index_ex_impl(
    types: &[String],
    structs: &[SdnaStruct],
    structs_map: &HashMap<String, i32>,
    name: &str,
    struct_index_last: &mut u32,
) -> i32 {
    if (*struct_index_last as usize) < structs.len() {
        let struct_info = &structs[*struct_index_last as usize];
        if types[struct_info.type_index as usize] == name {
            return *struct_index_last as i32;
        }
    }
    // Upstream uses the hash map when WITH_DNA_GHASH is defined (the
    // normal build); the linear fallback is kept for empty maps.
    if let Some(index) = structs_map.get(name) {
        *struct_index_last = *index as u32;
        return *index;
    }
    if structs_map.is_empty() {
        for (index, struct_info) in structs.iter().enumerate() {
            if types[struct_info.type_index as usize] == name {
                *struct_index_last = index as u32;
                return index as i32;
            }
        }
    }
    -1
}

/// Find a struct by stored (static) name; `struct_index_last` caches
/// the previous result (initialize to `u32::MAX`). -1 when absent.
pub fn dna_struct_find_index_without_alias_ex(
    sdna: &Sdna,
    name: &str,
    struct_index_last: &mut u32,
) -> i32 {
    dna_struct_find_index_ex_impl(
        &sdna.types,
        &sdna.structs,
        &sdna.types_to_structs_map,
        name,
        struct_index_last,
    )
}

/// Find a struct by current (alias) name. Alias data must be ensured.
pub fn dna_struct_find_index_with_alias_ex(
    sdna: &Sdna,
    name: &str,
    struct_index_last: &mut u32,
) -> i32 {
    dna_struct_find_index_ex_impl(
        &sdna.alias.types,
        &sdna.structs,
        &sdna.alias.types_to_structs_map,
        name,
        struct_index_last,
    )
}

pub fn dna_struct_find_index_without_alias(sdna: &Sdna, name: &str) -> i32 {
    let mut index_last = u32::MAX;
    dna_struct_find_index_without_alias_ex(sdna, name, &mut index_last)
}

pub fn dna_struct_find_with_alias(sdna: &Sdna, name: &str) -> i32 {
    let mut index_last = u32::MAX;
    dna_struct_find_index_with_alias_ex(sdna, name, &mut index_last)
}

pub fn dna_struct_exists_with_alias(sdna: &Sdna, name: &str) -> bool {
    dna_struct_find_with_alias(sdna, name) != -1
}

pub fn dna_struct_exists_without_alias(sdna: &Sdna, name: &str) -> bool {
    dna_struct_find_index_without_alias(sdna, name) != -1
}

// ---------------------------------------------------------------------
// Decoding the SDNA blob.
// ---------------------------------------------------------------------

/// Round an offset up to a multiple of 4 (upstream rounds the pointer
/// itself; the blob base is required to be 4-byte aligned).
fn pad_up_4(offset: usize) -> usize {
    (offset + 3) & !3
}

struct SdnaReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> SdnaReader<'a> {
    fn remaining(&self) -> i64 {
        (self.data.len() - self.pos) as i64
    }

    /// Consume `num` elements of `elem_size` bytes, returning the
    /// start offset, or an error when that runs past the end.
    fn read(&mut self, num: i64, elem_size: i64) -> Result<usize, &'static str> {
        debug_assert!(num >= 0);
        if num < 0 || num.saturating_mul(elem_size) > self.remaining() {
            return Err("Invalid data in SDNA file");
        }
        let start = self.pos;
        self.pos += (num * elem_size) as usize;
        Ok(start)
    }

    fn validate_array_size(&self, size: i64) -> Result<(), &'static str> {
        if size < 0 || size > self.remaining() {
            return Err("Invalid array size data in SDNA file");
        }
        Ok(())
    }

    fn read_i32(&mut self) -> Result<i32, &'static str> {
        let start = self.read(1, 4)?;
        Ok(i32::from_ne_bytes(
            self.data[start..start + 4].try_into().unwrap(),
        ))
    }

    fn read_i16(&mut self) -> Result<i16, &'static str> {
        let start = self.read(1, 2)?;
        Ok(i16::from_ne_bytes(
            self.data[start..start + 2].try_into().unwrap(),
        ))
    }

    /// Read a NUL-terminated, non-empty string.
    fn read_string(&mut self) -> Result<String, &'static str> {
        let rest = &self.data[self.pos..];
        let Some(end) = rest.iter().position(|byte| *byte == 0) else {
            return Err("Invalid string data in SDNA file");
        };
        if end == 0 {
            return Err("Invalid string data in SDNA file");
        }
        let text = String::from_utf8_lossy(&rest[..end]).into_owned();
        self.pos += end + 1;
        Ok(text)
    }
}

/// `MAKE_ID` magic values are endianness-sensitive; comparing the raw
/// 4 bytes is equivalent on the native-endian files SDNA supports.
fn check_magic(reader: &mut SdnaReader<'_>, magic: &[u8; 4]) -> Result<bool, &'static str> {
    let start = reader.read(1, 4)?;
    Ok(&reader.data[start..start + 4] == magic)
}

/// Check a struct's declared size matches the sum of its member sizes.
/// Blender's own DNA always satisfies this (explicit `_pad` members,
/// never implicit padding), so a mismatch means corrupt sizes.
fn sdna_struct_size_check(
    sdna: &Sdna,
    struct_info: &SdnaStruct,
    voided_members_size: i64,
) -> Result<(), &'static str> {
    let mut members_size = voided_members_size;
    for member in &struct_info.members {
        let member_name = &sdna.members[member.member_index as usize];
        let array_num = i64::from(sdna.members_array_num[member.member_index as usize]);
        let member_size = if is_pointer(member_name) {
            i64::from(sdna.pointer_size)
        } else {
            i64::from(sdna.types_size[member.type_index as usize])
        };
        if member_size < 0 {
            return Err("Invalid struct member size in SDNA file");
        }
        members_size += member_size * array_num;
    }
    if members_size != i64::from(sdna.types_size[struct_info.type_index as usize]) {
        return Err("Invalid struct size in SDNA file");
    }
    Ok(())
}

fn init_struct_dna(sdna: &mut Sdna) -> Result<(), &'static str> {
    let mut member_index_gravity_fix: i32 = -1;
    let mut gravity_fix_struct: Option<usize> = None;

    // Take the blob out so the reader can borrow it while `sdna` is
    // mutated; it is put back before returning.
    let data = std::mem::take(&mut sdna.data);
    let result = init_struct_dna_inner(
        sdna,
        &data,
        &mut member_index_gravity_fix,
        &mut gravity_fix_struct,
    );
    sdna.data = data;
    result
}

fn init_struct_dna_inner(
    sdna: &mut Sdna,
    data: &[u8],
    member_index_gravity_fix: &mut i32,
    gravity_fix_struct: &mut Option<usize>,
) -> Result<(), &'static str> {
    let mut reader = SdnaReader { data, pos: 0 };
    sdna.alias = SdnaAlias::default();

    if !check_magic(&mut reader, b"SDNA")? {
        return Err("SDNA error in SDNA file");
    }

    // NAME: member names.
    if check_magic(&mut reader, b"NAME")? {
        let count = reader.read_i32()?;
        reader.validate_array_size(i64::from(count))?;
        if count > i32::from(i16::MAX) {
            return Err("Invalid member name count in SDNA file");
        }
        sdna.members = vec![String::new(); count.max(0) as usize];
    }
    if sdna.members.is_empty() {
        return Err("NAME error in SDNA file");
    }
    for member_index in 0..sdna.members.len() {
        let orig_member_name = reader.read_string()?;
        // A mis-parsed `float gravity [3]` produced both `gravity` and
        // `[3]` members in old files; rename `[3]` here and void the
        // `gravity` type below so offsets work out.
        if orig_member_name == "[3]"
            && member_index > 0
            && sdna.members[member_index - 1] == "Cvi"
        {
            sdna.members[member_index] = "gravity[3]".to_owned();
            *member_index_gravity_fix = member_index as i32;
        } else {
            sdna.members[member_index] = orig_member_name;
        }
    }
    reader.pos = pad_up_4(reader.pos);

    // TYPE: type names.
    if check_magic(&mut reader, b"TYPE")? {
        let count = reader.read_i32()?;
        reader.validate_array_size(i64::from(count))?;
        sdna.types = vec![String::new(); count.max(0) as usize];
    }
    if sdna.types.is_empty() {
        return Err("TYPE error in SDNA file");
    }
    for type_index in 0..sdna.types.len() {
        let orig_type_name = reader.read_string()?;
        sdna.types[type_index] =
            dna_struct_rename_legacy_hack_static_from_alias(&orig_type_name).to_owned();
    }
    reader.pos = pad_up_4(reader.pos);

    // TLEN: type sizes.
    let mut types_size: Vec<i16> = Vec::new();
    if check_magic(&mut reader, b"TLEN")? {
        for _ in 0..sdna.types.len() {
            types_size.push(reader.read_i16()?);
        }
    }
    if types_size.is_empty() {
        return Err("TLEN error in SDNA file");
    }
    sdna.types_size = types_size;
    if sdna.types.len() & 1 != 0 {
        reader.read(1, 2)?;
    }

    // STRC: struct definitions.
    let mut structs_num = 0i32;
    if check_magic(&mut reader, b"STRC")? {
        structs_num = reader.read_i32()?;
        reader.validate_array_size(i64::from(structs_num))?;
    }
    if structs_num <= 0 {
        return Err("STRC error in SDNA file");
    }
    sdna.structs = vec![SdnaStruct::default(); structs_num as usize];

    let mut struct_type_indices: HashSet<i16> = HashSet::new();
    let mut struct_members_total: i64 = 0;
    for struct_index in 0..sdna.structs.len() {
        let type_index = reader.read_i16()?;
        let members_num = reader.read_i16()?;
        if members_num < 0 {
            return Err("Invalid data in SDNA file");
        }
        reader.validate_array_size(i64::from(members_num) * 2)?;
        let mut members = Vec::with_capacity(members_num as usize);
        for _ in 0..members_num {
            let member_type = reader.read_i16()?;
            let member_name = reader.read_i16()?;
            members.push(SdnaStructMember {
                type_index: member_type,
                member_index: member_name,
            });
        }
        sdna.structs[struct_index] = SdnaStruct {
            type_index,
            members,
        };

        struct_members_total += i64::from(members_num);
        if struct_members_total > i64::from(i16::MAX) {
            return Err("Invalid total struct member count in SDNA file");
        }
        if type_index < 0 || i32::from(type_index) >= sdna.types_num() {
            return Err("Invalid struct type index in SDNA file");
        }
        if !struct_type_indices.insert(type_index) {
            return Err("Invalid duplicate struct type index in SDNA file");
        }
        for member in &sdna.structs[struct_index].members {
            if member.type_index < 0 || i32::from(member.type_index) >= sdna.types_num() {
                return Err("Invalid struct member's type index in SDNA file");
            }
            if member.member_index < 0 || i32::from(member.member_index) >= sdna.members_num() {
                return Err("Invalid struct member's member index in SDNA file");
            }
        }

        // Second half of the gravity fix: retype `gravity` from float
        // to void. Only pre-2011 files are affected; in their SDNA
        // `void` sits at type index 9.
        if *member_index_gravity_fix > -1
            && sdna.types[type_index as usize] == "ClothSimSettings"
        {
            const FLOAT_TYPE_INDEX: i16 = 7;
            const VOID_TYPE_INDEX: i16 = 9;
            const GRAVITY_MEMBER_INDEX: usize = 4;
            let struct_info = &sdna.structs[struct_index];
            let valid = struct_info.members.len() >= GRAVITY_MEMBER_INDEX + 2
                && struct_info.members[GRAVITY_MEMBER_INDEX].type_index == FLOAT_TYPE_INDEX
                && sdna.members
                    [struct_info.members[GRAVITY_MEMBER_INDEX].member_index as usize]
                    == "gravity"
                && sdna.members
                    [struct_info.members[GRAVITY_MEMBER_INDEX + 1].member_index as usize]
                    == "gravity[3]"
                && (FLOAT_TYPE_INDEX as usize) < sdna.types.len()
                && sdna.types[FLOAT_TYPE_INDEX as usize] == "float"
                && (VOID_TYPE_INDEX as usize) < sdna.types.len()
                && sdna.types[VOID_TYPE_INDEX as usize] == "void";
            if !valid {
                return Err("Invalid data in SDNA file");
            }
            sdna.structs[struct_index].members[GRAVITY_MEMBER_INDEX].type_index =
                VOID_TYPE_INDEX;
            *gravity_fix_struct = Some(struct_index);
        }
    }

    // The whole blob should have been consumed exactly.
    if reader.pos != data.len() {
        return Err("Invalid data in SDNA file");
    }

    sdna.types_to_structs_map.clear();
    for (struct_index, struct_info) in sdna.structs.iter().enumerate() {
        sdna.types_to_structs_map.insert(
            sdna.types[struct_info.type_index as usize].clone(),
            struct_index as i32,
        );
    }

    // Pointer size of the file: half the size of `ListBase` (two
    // pointers), since the file may come from another platform.
    let struct_index = dna_struct_find_index_without_alias(sdna, "ListBase");
    if struct_index == -1 {
        return Err("ListBase struct error! Not found.");
    }
    let struct_info = &sdna.structs[struct_index as usize];
    sdna.pointer_size = i32::from(sdna.types_size[struct_info.type_index as usize]) / 2;
    if struct_info.members.len() != 2 || (sdna.pointer_size != 4 && sdna.pointer_size != 8) {
        return Err("ListBase struct error: invalid computed pointer-size.");
    }

    // Cache array element counts per member name.
    sdna.members_array_num = Vec::with_capacity(sdna.members.len());
    for member_name in &sdna.members {
        let array_num = dna_member_array_num(member_name);
        if !(0..=i32::from(i16::MAX)).contains(&array_num) {
            return Err("Invalid struct member array size in SDNA file");
        }
        sdna.members_array_num.push(array_num as i16);
    }

    // Reject internally inconsistent DNA before reconstruction. The
    // gravity-fix struct counted the voided float in its size.
    for (struct_index, struct_info) in sdna.structs.iter().enumerate() {
        let voided = if *gravity_fix_struct == Some(struct_index) {
            std::mem::size_of::<f32>() as i64
        } else {
            0
        };
        sdna_struct_size_check(sdna, struct_info, voided)?;
    }

    // Default allocation alignment (`__STDCPP_DEFAULT_NEW_ALIGNMENT__`,
    // 16 on the usual 64-bit platforms), with an over-aligned matrix
    // type special case.
    sdna.types_alignment = vec![16; sdna.types.len()];
    let mat4x4f_struct_index = dna_struct_find_index_without_alias(sdna, "mat4x4f");
    if mat4x4f_struct_index > 0 {
        let type_index = sdna.structs[mat4x4f_struct_index as usize].type_index;
        sdna.types_alignment[type_index as usize] = 16; // alignof(float4x4)
    }
    Ok(())
}

/// Decode an SDNA blob. `data_alloc` records whether the caller
/// handed over ownership (here the data is always copied/owned).
/// On failure returns the upstream error message.
pub fn dna_sdna_from_data(
    data: &[u8],
    data_alloc: bool,
    do_alias: bool,
) -> Result<Box<Sdna>, &'static str> {
    let mut sdna = Box::new(Sdna {
        data: data.to_vec(),
        data_alloc,
        ..Sdna::default()
    });
    init_struct_dna(&mut sdna)?;
    if do_alias {
        dna_sdna_alias_data_ensure_structs_map(&mut sdna);
    }
    Ok(sdna)
}

/// Upstream `DNA_sdna_current_get` decodes the generated `DNAstr`
/// blob once and caches it. That blob is not part of this file, so
/// the caller supplies it (see STATUS).
pub fn dna_sdna_current_get_from(dna_str: &[u8]) -> Option<Box<Sdna>> {
    match dna_sdna_from_data(dna_str, false, true) {
        Ok(sdna) => Some(sdna),
        Err(message) => {
            eprintln!("Error decoding blend file SDNA: {message}");
            None
        }
    }
}


// ---------------------------------------------------------------------
// Encoding a subset SDNA for writing.
// ---------------------------------------------------------------------

fn expand_sdna_structs_to_write(
    sdna: &Sdna,
    structs_to_write: &mut [bool],
    type_names_to_write: &mut [bool],
) {
    debug_assert_eq!(structs_to_write.len(), sdna.structs.len());
    structs_to_write[SDNA_RAW_DATA_STRUCT_INDEX as usize] = true;

    // Always expected to exist (pointer size, ID offsets, ...).
    for required_name in ["ListBase", "ID", "Library"] {
        let struct_index = dna_struct_find_index_without_alias(sdna, required_name);
        debug_assert!(struct_index > 0);
        if struct_index > 0 {
            structs_to_write[struct_index as usize] = true;
        }
    }

    // Recursively include inlined structs.
    let mut structs_to_check: Vec<i32> = structs_to_write
        .iter()
        .enumerate()
        .filter(|(_, write)| **write)
        .map(|(index, _)| index as i32)
        .collect();
    while let Some(struct_i) = structs_to_check.pop() {
        let sdna_struct = &sdna.structs[struct_i as usize];
        type_names_to_write[sdna_struct.type_index as usize] = true;
        for member in &sdna_struct.members {
            if is_pointer(&sdna.members[member.member_index as usize]) {
                type_names_to_write[member.type_index as usize] = true;
                continue;
            }
            let substruct_i = dna_struct_find_index_without_alias(
                sdna,
                &sdna.types[member.type_index as usize],
            );
            if substruct_i == -1 || structs_to_write[substruct_i as usize] {
                continue;
            }
            structs_to_write[substruct_i as usize] = true;
            structs_to_check.push(substruct_i);
        }
    }
}

/// Encode a compact SDNA blob containing only the structs flagged in
/// `structs_to_write` (which may gain extra required/inlined structs).
/// Unwritten structs keep their slot with zero members and zero size,
/// and completely unused type names shrink to `#<index>` dummies.
pub fn dna_sdna_encode_subset(sdna: &Sdna, structs_to_write: &mut [bool]) -> Vec<u8> {
    let mut type_names_to_write = vec![false; sdna.types.len()];
    for builtin in BUILTIN_SDNA_TYPES {
        type_names_to_write[builtin.type_index as usize] = true;
    }
    expand_sdna_structs_to_write(sdna, structs_to_write, &mut type_names_to_write);
    debug_assert_eq!(sdna.structs.len(), structs_to_write.len());

    let mut type_names: Vec<String> = Vec::with_capacity(sdna.types.len());
    let mut type_sizes: Vec<i16> = vec![0; sdna.types.len()];
    for type_i in 0..sdna.types.len() {
        type_names.push(
            dna_struct_rename_legacy_hack_alias_from_static(&sdna.types[type_i]).to_owned(),
        );
        if type_names_to_write[type_i] {
            type_sizes[type_i] = sdna.types_size[type_i];
        }
    }
    for (struct_i, sdna_struct) in sdna.structs.iter().enumerate() {
        let type_i = sdna_struct.type_index as usize;
        if !structs_to_write[struct_i] {
            type_sizes[type_i] = 0;
            if !type_names_to_write[type_i] {
                type_names[type_i] = format!("#{struct_i}");
            }
        }
    }

    let mut used_member_names: Vec<String> = Vec::new();
    for (struct_i, sdna_struct) in sdna.structs.iter().enumerate() {
        if !structs_to_write[struct_i] {
            continue;
        }
        for member in &sdna_struct.members {
            let name = &sdna.members[member.member_index as usize];
            if !used_member_names.contains(name) {
                used_member_names.push(name.clone());
            }
        }
    }

    let mut dst: Vec<u8> = Vec::with_capacity(32 * 1024);
    fn write_str(dst: &mut Vec<u8>, text: &str) {
        dst.extend_from_slice(text.as_bytes());
        dst.push(0);
    }
    fn pad_to_4(dst: &mut Vec<u8>) {
        let pad = (4 - (dst.len() & 3)) & 3;
        dst.resize(dst.len() + pad, 0);
    }

    dst.extend_from_slice(b"SDNA");
    dst.extend_from_slice(b"NAME");
    dst.extend_from_slice(&(used_member_names.len() as i32).to_ne_bytes());
    for name in &used_member_names {
        write_str(&mut dst, name);
    }
    pad_to_4(&mut dst);

    dst.extend_from_slice(b"TYPE");
    dst.extend_from_slice(&(type_names.len() as i32).to_ne_bytes());
    for type_name in &type_names {
        write_str(&mut dst, type_name);
    }
    pad_to_4(&mut dst);

    dst.extend_from_slice(b"TLEN");
    for size in &type_sizes {
        dst.extend_from_slice(&size.to_ne_bytes());
    }
    pad_to_4(&mut dst);

    dst.extend_from_slice(b"STRC");
    dst.extend_from_slice(&(sdna.structs.len() as i32).to_ne_bytes());
    for (struct_i, sdna_struct) in sdna.structs.iter().enumerate() {
        dst.extend_from_slice(&sdna_struct.type_index.to_ne_bytes());
        if structs_to_write[struct_i] {
            dst.extend_from_slice(&(sdna_struct.members.len() as i16).to_ne_bytes());
            for member in &sdna_struct.members {
                dst.extend_from_slice(&member.type_index.to_ne_bytes());
                let name_index = used_member_names
                    .iter()
                    .position(|name| name == &sdna.members[member.member_index as usize])
                    .unwrap() as i16;
                dst.extend_from_slice(&name_index.to_ne_bytes());
            }
        } else {
            dst.extend_from_slice(&0i16.to_ne_bytes());
        }
    }
    dst
}

/// Write the types and structs of `sdna` as text.
pub fn dna_sdna_print(sdna: &Sdna, stream: &mut dyn Write) {
    let mut out = String::new();
    out.push_str("<DNA>\n");
    out.push_str(&format!("Types ({}):\n", sdna.types_num()));
    for type_i in 0..sdna.types.len() {
        out.push_str(&format!(
            "  [{}] {} ({})\n",
            type_i, sdna.types[type_i], sdna.types_size[type_i]
        ));
    }
    out.push_str(&format!("Structs ({}):\n", sdna.structs.len()));
    for sdna_struct in &sdna.structs {
        out.push_str(&format!(
            "  struct {} {{\n",
            sdna.types[sdna_struct.type_index as usize]
        ));
        for member in &sdna_struct.members {
            out.push_str(&format!(
                "    {} {}\n",
                sdna.types[member.type_index as usize],
                sdna.members[member.member_index as usize]
            ));
        }
        out.push_str("  }\n");
    }
    let _ = stream.write_all(out.as_bytes());
}

// ---------------------------------------------------------------------
// Comparing old and new SDNA.
// ---------------------------------------------------------------------

fn set_compare_flags_for_struct(
    oldsdna: &Sdna,
    newsdna: &Sdna,
    compare_flags: &mut [u8],
    old_struct_index: i32,
) {
    if compare_flags[old_struct_index as usize] != SDNA_CMP_UNKNOWN {
        return;
    }
    let old_struct = &oldsdna.structs[old_struct_index as usize];
    let struct_name = &oldsdna.types[old_struct.type_index as usize];

    let new_struct_index = dna_struct_find_index_without_alias(newsdna, struct_name);
    if new_struct_index == -1 {
        compare_flags[old_struct_index as usize] = SDNA_CMP_REMOVED;
        return;
    }
    let new_struct = &newsdna.structs[new_struct_index as usize];
    if old_struct.members.len() != new_struct.members.len()
        || oldsdna.types_size[old_struct.type_index as usize]
            != newsdna.types_size[new_struct.type_index as usize]
    {
        compare_flags[old_struct_index as usize] = SDNA_CMP_NOT_EQUAL;
        return;
    }

    for (old_member, new_member) in old_struct.members.iter().zip(&new_struct.members) {
        let old_type_name = &oldsdna.types[old_member.type_index as usize];
        let new_type_name = &newsdna.types[new_member.type_index as usize];
        if old_type_name != new_type_name {
            compare_flags[old_struct_index as usize] = SDNA_CMP_NOT_EQUAL;
            return;
        }
        let old_member_name = &oldsdna.members[old_member.member_index as usize];
        let new_member_name = &newsdna.members[new_member.member_index as usize];
        if old_member_name != new_member_name {
            compare_flags[old_struct_index as usize] = SDNA_CMP_NOT_EQUAL;
            return;
        }
        if is_pointer(old_member_name) {
            if oldsdna.pointer_size != newsdna.pointer_size {
                compare_flags[old_struct_index as usize] = SDNA_CMP_NOT_EQUAL;
                return;
            }
        } else {
            let old_member_struct_index =
                dna_struct_find_index_without_alias(oldsdna, old_type_name);
            if old_member_struct_index >= 0 {
                set_compare_flags_for_struct(
                    oldsdna,
                    newsdna,
                    compare_flags,
                    old_member_struct_index,
                );
                if compare_flags[old_member_struct_index as usize] != SDNA_CMP_EQUAL {
                    compare_flags[old_struct_index as usize] = SDNA_CMP_NOT_EQUAL;
                    return;
                }
            }
        }
    }
    compare_flags[old_struct_index as usize] = SDNA_CMP_EQUAL;
}

/// One compare flag per struct in `oldsdna` (see [`SdnaStructCompare`]).
/// `None` when the old SDNA has no structs.
pub fn dna_struct_get_compareflags(oldsdna: &Sdna, newsdna: &Sdna) -> Option<Vec<u8>> {
    if oldsdna.structs.is_empty() {
        println!("error: file without SDNA");
        return None;
    }
    let mut compare_flags = vec![SDNA_CMP_UNKNOWN; oldsdna.structs.len()];
    for old_struct_index in 0..oldsdna.structs.len() {
        set_compare_flags_for_struct(
            oldsdna,
            newsdna,
            &mut compare_flags,
            old_struct_index as i32,
        );
        debug_assert!(compare_flags[old_struct_index] != SDNA_CMP_UNKNOWN);
    }
    // The first struct is the fake raw-data one; by definition it is
    // always equal. (Historically index 0 was a real struct and this
    // unconditional assignment was a dirty patch; readers have long
    // assumed SDNAnr 0 means raw data.)
    compare_flags[SDNA_RAW_DATA_STRUCT_INDEX as usize] = SDNA_CMP_EQUAL;
    Some(compare_flags)
}

// ---------------------------------------------------------------------
// Primitive/pointer casts used by reconstruction. Values are read and
// written in native endianness, matching upstream's direct casts.
// ---------------------------------------------------------------------

pub fn dna_elem_type_size(elem_nr: SdnaType) -> i32 {
    match elem_nr {
        SdnaType::Char | SdnaType::Uchar | SdnaType::Int8 => 1,
        SdnaType::Short | SdnaType::Ushort => 2,
        SdnaType::Int | SdnaType::Float => 4,
        SdnaType::Double | SdnaType::Int64 | SdnaType::Uint64 => 8,
        SdnaType::Void => 0,
        SdnaType::RawData => {
            debug_assert!(false, "size of SDNA_TYPE_RAW_DATA is not supported");
            0
        }
    }
}

fn read_native<T: Copy>(data: &[u8], offset: usize, convert: impl Fn(&[u8]) -> T) -> T {
    let size = std::mem::size_of::<T>();
    convert(&data[offset..offset + size])
}

/// Convert `array_len` values of one primitive type to another.
/// Char/uchar values widen to float/double divided by 255. Signed
/// values sign-extend through an unsigned 64-bit intermediate.
pub fn cast_primitive_type(
    old_type: SdnaType,
    new_type: SdnaType,
    array_len: i32,
    old_data: &[u8],
    new_data: &mut [u8],
) {
    let old_len = dna_elem_type_size(old_type) as usize;
    let new_len = dna_elem_type_size(new_type) as usize;

    for index in 0..array_len as usize {
        let old_offset = index * old_len;
        let (old_value_i, old_value_f): (u64, f64) = match old_type {
            SdnaType::Char => {
                let value = old_data[old_offset] as i8;
                (value as i64 as u64, f64::from(value))
            }
            SdnaType::Uchar => {
                let value = old_data[old_offset];
                (u64::from(value), f64::from(value))
            }
            SdnaType::Short => {
                let value = read_native(old_data, old_offset, |b| {
                    i16::from_ne_bytes(b.try_into().unwrap())
                });
                (value as i64 as u64, f64::from(value))
            }
            SdnaType::Ushort => {
                let value = read_native(old_data, old_offset, |b| {
                    u16::from_ne_bytes(b.try_into().unwrap())
                });
                (u64::from(value), f64::from(value))
            }
            SdnaType::Int => {
                let value = read_native(old_data, old_offset, |b| {
                    i32::from_ne_bytes(b.try_into().unwrap())
                });
                (value as i64 as u64, f64::from(value))
            }
            SdnaType::Float => {
                let value = read_native(old_data, old_offset, |b| {
                    f32::from_ne_bytes(b.try_into().unwrap())
                });
                (value as i64 as u64, f64::from(value))
            }
            SdnaType::Double => {
                let value = read_native(old_data, old_offset, |b| {
                    f64::from_ne_bytes(b.try_into().unwrap())
                });
                (value as i64 as u64, value)
            }
            SdnaType::Int64 => {
                let value = read_native(old_data, old_offset, |b| {
                    i64::from_ne_bytes(b.try_into().unwrap())
                });
                (value as u64, value as f64)
            }
            SdnaType::Uint64 => {
                let value = read_native(old_data, old_offset, |b| {
                    u64::from_ne_bytes(b.try_into().unwrap())
                });
                (value, value as f64)
            }
            SdnaType::Int8 => {
                let value = old_data[old_offset] as i8;
                (value as i64 as u64, f64::from(value))
            }
            SdnaType::Void | SdnaType::RawData => {
                debug_assert!(false, "conversion from void/raw-data is not supported");
                (0, 0.0)
            }
        };

        let new_offset = index * new_len;
        let out = &mut new_data[new_offset..new_offset + new_len];
        match new_type {
            SdnaType::Char | SdnaType::Uchar | SdnaType::Int8 => {
                out[0] = old_value_i as u8;
            }
            SdnaType::Short | SdnaType::Ushort => {
                out.copy_from_slice(&(old_value_i as u16).to_ne_bytes());
            }
            SdnaType::Int => {
                out.copy_from_slice(&(old_value_i as u32).to_ne_bytes());
            }
            SdnaType::Float => {
                let value = if (old_type as i32) < 2 {
                    old_value_f / 255.0
                } else {
                    old_value_f
                };
                out.copy_from_slice(&(value as f32).to_ne_bytes());
            }
            SdnaType::Double => {
                let value = if (old_type as i32) < 2 {
                    old_value_f / 255.0
                } else {
                    old_value_f
                };
                out.copy_from_slice(&value.to_ne_bytes());
            }
            SdnaType::Int64 | SdnaType::Uint64 => {
                out.copy_from_slice(&old_value_i.to_ne_bytes());
            }
            SdnaType::Void | SdnaType::RawData => {
                debug_assert!(false, "conversion to void/raw-data is not supported");
            }
        }
    }
}

pub fn cast_pointer_32_to_64(array_len: i32, old_data: &[u8], new_data: &mut [u8]) {
    for index in 0..array_len as usize {
        let value = u32::from_ne_bytes(
            old_data[index * 4..index * 4 + 4].try_into().unwrap(),
        );
        new_data[index * 8..index * 8 + 8].copy_from_slice(&u64::from(value).to_ne_bytes());
    }
}

pub fn cast_pointer_64_to_32(array_len: i32, old_data: &[u8], new_data: &mut [u8]) {
    // Pointers may lose uniqueness on truncation; shifting right by 3
    // preserves distinctness for aligned addresses.
    for index in 0..array_len as usize {
        let value = u64::from_ne_bytes(
            old_data[index * 8..index * 8 + 8].try_into().unwrap(),
        );
        new_data[index * 4..index * 4 + 4]
            .copy_from_slice(&((value >> 3) as u32).to_ne_bytes());
    }
}

// ---------------------------------------------------------------------
// Member existence/offset queries.
// ---------------------------------------------------------------------

/// Equality of member names ignoring any array-size suffix.
pub fn elem_streq(name: &str, oname: &str) -> bool {
    let name = name.as_bytes();
    let oname = oname.as_bytes();
    for index in 0..name.len().min(oname.len()) {
        if name[index] != oname[index] {
            return false;
        }
        if name[index] == b'[' || oname[index] == b'[' {
            return true;
        }
    }
    name.len() == oname.len()
}

fn elem_exists_impl(
    types: &[String],
    names: &[String],
    type_name: &str,
    name: &str,
    old: &SdnaStruct,
) -> bool {
    for member in &old.members {
        if elem_streq(name, &names[member.member_index as usize]) {
            return type_name == types[member.type_index as usize];
        }
    }
    false
}

fn elem_offset_impl(
    sdna: &Sdna,
    types: &[String],
    names: &[String],
    type_name: &str,
    name: &str,
    old: &SdnaStruct,
) -> i32 {
    let mut offset = 0;
    for member in &old.members {
        if elem_streq(name, &names[member.member_index as usize]) {
            if type_name == types[member.type_index as usize] {
                return offset;
            }
            break;
        }
        offset += dna_struct_member_size(sdna, member.type_index, member.member_index);
    }
    -1
}

/// Offset of a member by stored struct/type/member names, -1 if absent.
/// Member name may omit the array size (`name[]`).
pub fn dna_struct_member_offset_by_name_without_alias(
    sdna: &Sdna,
    struct_type: &str,
    var_type: &str,
    name: &str,
) -> i32 {
    let struct_index = dna_struct_find_index_without_alias(sdna, struct_type);
    debug_assert!(struct_index != -1);
    if struct_index == -1 {
        return -1;
    }
    elem_offset_impl(
        sdna,
        &sdna.types,
        &sdna.members,
        var_type,
        name,
        &sdna.structs[struct_index as usize],
    )
}

/// Offset of a member by current (alias) names, -1 if absent.
pub fn dna_struct_member_offset_by_name_with_alias(
    sdna: &Sdna,
    struct_type: &str,
    var_type: &str,
    name: &str,
) -> i32 {
    let struct_index = dna_struct_find_with_alias(sdna, struct_type);
    debug_assert!(struct_index != -1);
    if struct_index == -1 {
        return -1;
    }
    elem_offset_impl(
        sdna,
        &sdna.alias.types,
        &sdna.alias.members,
        var_type,
        name,
        &sdna.structs[struct_index as usize],
    )
}

pub fn dna_struct_member_exists_without_alias(
    sdna: &Sdna,
    struct_type: &str,
    var_type: &str,
    name: &str,
) -> bool {
    let struct_index = dna_struct_find_index_without_alias(sdna, struct_type);
    struct_index != -1
        && elem_exists_impl(
            &sdna.types,
            &sdna.members,
            var_type,
            name,
            &sdna.structs[struct_index as usize],
        )
}

pub fn dna_struct_member_exists_with_alias(
    sdna: &Sdna,
    struct_type: &str,
    var_type: &str,
    name: &str,
) -> bool {
    let struct_index = dna_struct_find_with_alias(sdna, struct_type);
    struct_index != -1
        && elem_exists_impl(
            &sdna.alias.types,
            &sdna.alias.members,
            var_type,
            name,
            &sdna.structs[struct_index as usize],
        )
}

/// Allocation alignment for a struct. Note upstream indexes the
/// per-type alignment array by struct index; kept as-is.
pub fn dna_struct_alignment(sdna: &Sdna, struct_index: i32) -> i32 {
    sdna.types_alignment[struct_index as usize]
}

/// Current (alias) name of a struct, ensuring alias data first.
pub fn dna_struct_identifier(sdna: &mut Sdna, struct_index: i32) -> String {
    dna_sdna_alias_data_ensure(sdna);
    let type_index = sdna.structs[struct_index as usize].type_index;
    sdna.alias.types[type_index as usize].clone()
}


// ---------------------------------------------------------------------
// Struct reconstruction across SDNA versions.
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StructMemberCategory {
    Struct = 0,
    Primitive = 1,
    Pointer = 2,
}

pub fn get_struct_member_category(sdna: &Sdna, member: &SdnaStructMember) -> StructMemberCategory {
    if is_pointer(&sdna.members[member.member_index as usize]) {
        return StructMemberCategory::Pointer;
    }
    if dna_struct_exists_without_alias(sdna, &sdna.types[member.type_index as usize]) {
        return StructMemberCategory::Struct;
    }
    StructMemberCategory::Primitive
}

pub fn get_member_size_in_bytes(sdna: &Sdna, member: &SdnaStructMember) -> i32 {
    let array_length = i32::from(sdna.members_array_num[member.member_index as usize]);
    if is_pointer(&sdna.members[member.member_index as usize]) {
        sdna.pointer_size * array_length
    } else {
        i32::from(sdna.types_size[member.type_index as usize]) * array_length
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ReconstructStepType {
    Memcpy = 0,
    CastPrimitive = 1,
    CastPointerTo32 = 2,
    CastPointerTo64 = 3,
    Substruct = 4,
    InitZero = 5,
}

/// One preprocessed reconstruction step. Upstream this is a tag plus a
/// union; here it is a tagged enum with the same payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconstructStep {
    Memcpy {
        old_offset: i32,
        new_offset: i32,
        size: i32,
    },
    CastPrimitive {
        old_offset: i32,
        new_offset: i32,
        array_len: i32,
        old_type: SdnaType,
        new_type: SdnaType,
    },
    CastPointerTo32 {
        old_offset: i32,
        new_offset: i32,
        array_len: i32,
    },
    CastPointerTo64 {
        old_offset: i32,
        new_offset: i32,
        array_len: i32,
    },
    Substruct {
        old_offset: i32,
        new_offset: i32,
        array_len: i32,
        old_struct_index: i16,
        new_struct_index: i16,
    },
    InitZero,
}

impl ReconstructStep {
    pub fn step_type(&self) -> ReconstructStepType {
        match self {
            Self::Memcpy { .. } => ReconstructStepType::Memcpy,
            Self::CastPrimitive { .. } => ReconstructStepType::CastPrimitive,
            Self::CastPointerTo32 { .. } => ReconstructStepType::CastPointerTo32,
            Self::CastPointerTo64 { .. } => ReconstructStepType::CastPointerTo64,
            Self::Substruct { .. } => ReconstructStepType::Substruct,
            Self::InitZero => ReconstructStepType::InitZero,
        }
    }
}

/// Preprocessed reconstruction information for a pair of SDNAs.
#[derive(Debug)]
pub struct DnaReconstructInfo<'a> {
    pub oldsdna: &'a Sdna,
    pub newsdna: &'a Sdna,
    pub compare_flags: &'a [u8],
    /// Steps per new struct index (empty when the struct is new).
    pub steps: Vec<Vec<ReconstructStep>>,
}

impl DnaReconstructInfo<'_> {
    pub fn step_counts(&self) -> Vec<i32> {
        self.steps.iter().map(|steps| steps.len() as i32).collect()
    }
}

fn reconstruct_struct(
    info: &DnaReconstructInfo<'_>,
    new_struct_index: i32,
    old_block: &[u8],
    new_block: &mut [u8],
) {
    for step in &info.steps[new_struct_index as usize] {
        match *step {
            ReconstructStep::Memcpy {
                old_offset,
                new_offset,
                size,
            } => {
                let (old_offset, new_offset, size) =
                    (old_offset as usize, new_offset as usize, size as usize);
                new_block[new_offset..new_offset + size]
                    .copy_from_slice(&old_block[old_offset..old_offset + size]);
            }
            ReconstructStep::CastPrimitive {
                old_offset,
                new_offset,
                array_len,
                old_type,
                new_type,
            } => {
                let old_size = (dna_elem_type_size(old_type) * array_len) as usize;
                let new_size = (dna_elem_type_size(new_type) * array_len) as usize;
                // Split the buffers to satisfy the borrow checker.
                let old_slice = &old_block[old_offset as usize..old_offset as usize + old_size];
                let old_owned: Vec<u8> = old_slice.to_vec();
                cast_primitive_type(
                    old_type,
                    new_type,
                    array_len,
                    &old_owned,
                    &mut new_block[new_offset as usize..new_offset as usize + new_size],
                );
            }
            ReconstructStep::CastPointerTo32 {
                old_offset,
                new_offset,
                array_len,
            } => {
                let old_owned: Vec<u8> =
                    old_block[old_offset as usize..old_offset as usize + array_len as usize * 8]
                        .to_vec();
                cast_pointer_64_to_32(
                    array_len,
                    &old_owned,
                    &mut new_block
                        [new_offset as usize..new_offset as usize + array_len as usize * 4],
                );
            }
            ReconstructStep::CastPointerTo64 {
                old_offset,
                new_offset,
                array_len,
            } => {
                let old_owned: Vec<u8> =
                    old_block[old_offset as usize..old_offset as usize + array_len as usize * 4]
                        .to_vec();
                cast_pointer_32_to_64(
                    array_len,
                    &old_owned,
                    &mut new_block
                        [new_offset as usize..new_offset as usize + array_len as usize * 8],
                );
            }
            ReconstructStep::Substruct {
                old_offset,
                new_offset,
                array_len,
                old_struct_index,
                new_struct_index: sub_new_index,
            } => {
                let old_struct = &info.oldsdna.structs[old_struct_index as usize];
                let new_struct = &info.newsdna.structs[sub_new_index as usize];
                let old_size = info.oldsdna.types_size[old_struct.type_index as usize] as usize
                    * array_len as usize;
                let new_size = info.newsdna.types_size[new_struct.type_index as usize] as usize
                    * array_len as usize;
                let old_owned: Vec<u8> =
                    old_block[old_offset as usize..old_offset as usize + old_size].to_vec();
                reconstruct_structs(
                    info,
                    array_len,
                    i32::from(old_struct_index),
                    i32::from(sub_new_index),
                    &old_owned,
                    &mut new_block[new_offset as usize..new_offset as usize + new_size],
                );
            }
            ReconstructStep::InitZero => {
                // New block is already zeroed. Defaults are not applied:
                // that complicates versioning, especially flags.
            }
        }
    }
}

fn reconstruct_structs(
    info: &DnaReconstructInfo<'_>,
    blocks: i32,
    old_struct_index: i32,
    new_struct_index: i32,
    old_blocks: &[u8],
    new_blocks: &mut [u8],
) {
    let old_struct = &info.oldsdna.structs[old_struct_index as usize];
    let new_struct = &info.newsdna.structs[new_struct_index as usize];
    let old_block_size =
        info.oldsdna.types_size[old_struct.type_index as usize] as usize;
    let new_block_size =
        info.newsdna.types_size[new_struct.type_index as usize] as usize;
    for block in 0..blocks as usize {
        let old_block = &old_blocks[block * old_block_size..(block + 1) * old_block_size];
        let old_owned: Vec<u8> = old_block.to_vec();
        reconstruct_struct(
            info,
            new_struct_index,
            &old_owned,
            &mut new_blocks[block * new_block_size..(block + 1) * new_block_size],
        );
    }
}

/// Reconstruct `blocks` structs of an old type into the new layout.
/// Returns the zero-initialized, converted allocation and its size,
/// or `None` when the type no longer exists. `alloc_name` is accepted
/// for signature compatibility (upstream allocation naming).
pub fn dna_struct_reconstruct(
    info: &DnaReconstructInfo<'_>,
    old_struct_index: i32,
    blocks: i32,
    old_blocks: &[u8],
    _alloc_name: &str,
) -> Option<(Vec<u8>, i64)> {
    let old_struct = &info.oldsdna.structs[old_struct_index as usize];
    let type_name = &info.oldsdna.types[old_struct.type_index as usize];
    let new_struct_index = dna_struct_find_index_without_alias(info.newsdna, type_name);
    if new_struct_index == -1 {
        return None;
    }
    let new_struct = &info.newsdna.structs[new_struct_index as usize];
    let new_block_size = info.newsdna.types_size[new_struct.type_index as usize] as usize;
    let _alignment = dna_struct_alignment(info.newsdna, new_struct_index);
    let mut new_blocks = vec![0u8; new_block_size * blocks as usize];
    reconstruct_structs(
        info,
        blocks,
        old_struct_index,
        new_struct_index,
        old_blocks,
        &mut new_blocks,
    );
    let alloc_size = new_blocks.len() as i64;
    Some((new_blocks, alloc_size))
}

fn find_member_with_matching_name<'a>(
    sdna: &'a Sdna,
    struct_info: &'a SdnaStruct,
    name: &str,
) -> Option<(&'a SdnaStructMember, i32)> {
    let mut offset = 0;
    for member in &struct_info.members {
        if elem_streq(name, &sdna.members[member.member_index as usize]) {
            return Some((member, offset));
        }
        offset += get_member_size_in_bytes(sdna, member);
    }
    None
}

fn init_reconstruct_step_for_member(
    oldsdna: &Sdna,
    newsdna: &Sdna,
    compare_flags: &[u8],
    old_struct: &SdnaStruct,
    new_member: &SdnaStructMember,
    new_member_offset: i32,
) -> ReconstructStep {
    let new_name = &newsdna.members[new_member.member_index as usize];
    let Some((old_member, old_member_offset)) =
        find_member_with_matching_name(oldsdna, old_struct, new_name)
    else {
        return ReconstructStep::InitZero;
    };

    let new_category = get_struct_member_category(newsdna, new_member);
    let old_category = get_struct_member_category(oldsdna, old_member);
    if new_category != old_category {
        return ReconstructStep::InitZero;
    }

    let new_array_length = i32::from(newsdna.members_array_num[new_member.member_index as usize]);
    let old_array_length = i32::from(oldsdna.members_array_num[old_member.member_index as usize]);
    let shared_array_length = new_array_length.min(old_array_length);
    let new_type_name = &newsdna.types[new_member.type_index as usize];
    let old_type_name = &oldsdna.types[old_member.type_index as usize];

    match new_category {
        StructMemberCategory::Struct => {
            if new_type_name != old_type_name {
                return ReconstructStep::InitZero;
            }
            let old_struct_index =
                dna_struct_find_index_without_alias(oldsdna, old_type_name);
            debug_assert!(old_struct_index != -1);
            let compare_flag = compare_flags[old_struct_index as usize];
            debug_assert!(compare_flag != SDNA_CMP_REMOVED);
            if compare_flag == SDNA_CMP_EQUAL {
                ReconstructStep::Memcpy {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    size: i32::from(newsdna.types_size[new_member.type_index as usize])
                        * shared_array_length,
                }
            } else {
                let new_struct_index =
                    dna_struct_find_index_without_alias(newsdna, new_type_name);
                debug_assert!(new_struct_index != -1);
                debug_assert!(compare_flag == SDNA_CMP_NOT_EQUAL);
                ReconstructStep::Substruct {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    array_len: shared_array_length,
                    old_struct_index: old_struct_index as i16,
                    new_struct_index: new_struct_index as i16,
                }
            }
        }
        StructMemberCategory::Primitive => {
            if new_type_name == old_type_name {
                ReconstructStep::Memcpy {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    size: i32::from(newsdna.types_size[new_member.type_index as usize])
                        * shared_array_length,
                }
            } else {
                ReconstructStep::CastPrimitive {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    array_len: shared_array_length,
                    old_type: SdnaType::from_i32(i32::from(old_member.type_index))
                        .unwrap_or(SdnaType::Void),
                    new_type: SdnaType::from_i32(i32::from(new_member.type_index))
                        .unwrap_or(SdnaType::Void),
                }
            }
        }
        StructMemberCategory::Pointer => {
            if newsdna.pointer_size == oldsdna.pointer_size {
                ReconstructStep::Memcpy {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    size: newsdna.pointer_size * shared_array_length,
                }
            } else if newsdna.pointer_size == 8 && oldsdna.pointer_size == 4 {
                ReconstructStep::CastPointerTo64 {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    array_len: shared_array_length,
                }
            } else if newsdna.pointer_size == 4 && oldsdna.pointer_size == 8 {
                ReconstructStep::CastPointerTo32 {
                    old_offset: old_member_offset,
                    new_offset: new_member_offset,
                    array_len: shared_array_length,
                }
            } else {
                debug_assert!(false, "invalid pointer size");
                ReconstructStep::InitZero
            }
        }
    }
}

/// Debug formatting of one reconstruct step.
pub fn print_reconstruct_step(
    step: &ReconstructStep,
    oldsdna: &Sdna,
    newsdna: &Sdna,
) -> String {
    match *step {
        ReconstructStep::InitZero => "initialize zero".to_owned(),
        ReconstructStep::Memcpy {
            old_offset,
            new_offset,
            size,
        } => format!("memcpy, size: {size}, old offset: {old_offset}, new offset: {new_offset}"),
        ReconstructStep::CastPrimitive {
            old_offset,
            new_offset,
            array_len,
            old_type,
            new_type,
        } => format!(
            "cast element, old type: {} ('{}'), new type: {} ('{}'), old offset: {}, new offset: {}, length: {}",
            old_type as i32,
            oldsdna.types[old_type as usize],
            new_type as i32,
            newsdna.types[new_type as usize],
            old_offset,
            new_offset,
            array_len
        ),
        ReconstructStep::CastPointerTo32 {
            old_offset,
            new_offset,
            array_len,
        } => format!(
            "pointer to 32, old offset: {old_offset}, new offset: {new_offset}, length: {array_len}"
        ),
        ReconstructStep::CastPointerTo64 {
            old_offset,
            new_offset,
            array_len,
        } => format!(
            "pointer to 64, old offset: {old_offset}, new offset: {new_offset}, length: {array_len}"
        ),
        ReconstructStep::Substruct {
            old_offset,
            new_offset,
            array_len,
            new_struct_index,
            ..
        } => {
            let new_struct = &newsdna.structs[new_struct_index as usize];
            format!(
                "substruct, old offset: {old_offset}, new offset: {new_offset}, new struct: {} ('{}', size per struct: {}), length: {}",
                new_struct_index,
                newsdna.types[new_struct.type_index as usize],
                newsdna.types_size[new_struct.type_index as usize],
                array_len
            )
        }
    }
}

fn create_reconstruct_steps_for_struct(
    oldsdna: &Sdna,
    newsdna: &Sdna,
    compare_flags: &[u8],
    old_struct: &SdnaStruct,
    new_struct: &SdnaStruct,
) -> Vec<ReconstructStep> {
    let mut steps = Vec::with_capacity(new_struct.members.len());
    let mut new_member_offset = 0;
    for new_member in &new_struct.members {
        steps.push(init_reconstruct_step_for_member(
            oldsdna,
            newsdna,
            compare_flags,
            old_struct,
            new_member,
            new_member_offset,
        ));
        new_member_offset += get_member_size_in_bytes(newsdna, new_member);
    }
    steps
}

/// Drop zero-init steps and merge adjacent contiguous memcpy steps.
pub fn compress_reconstruct_steps(steps: Vec<ReconstructStep>) -> Vec<ReconstructStep> {
    let mut compressed: Vec<ReconstructStep> = Vec::with_capacity(steps.len());
    for step in steps {
        match step {
            ReconstructStep::InitZero => {}
            ReconstructStep::Memcpy {
                old_offset,
                new_offset,
                size,
            } => {
                if let Some(ReconstructStep::Memcpy {
                    old_offset: prev_old,
                    new_offset: prev_new,
                    size: prev_size,
                }) = compressed.last_mut()
                {
                    if *prev_old + *prev_size == old_offset
                        && *prev_new + *prev_size == new_offset
                    {
                        *prev_size += size;
                        continue;
                    }
                }
                compressed.push(step);
            }
            _ => compressed.push(step),
        }
    }
    compressed
}

/// Preprocess reconstruction steps for every struct in `newsdna`.
pub fn dna_reconstruct_info_create<'a>(
    oldsdna: &'a Sdna,
    newsdna: &'a Sdna,
    compare_flags: &'a [u8],
) -> Box<DnaReconstructInfo<'a>> {
    let mut steps = Vec::with_capacity(newsdna.structs.len());
    for new_struct in &newsdna.structs {
        let new_struct_name = &newsdna.types[new_struct.type_index as usize];
        let old_struct_index = dna_struct_find_index_without_alias(oldsdna, new_struct_name);
        if old_struct_index < 0 {
            steps.push(Vec::new());
            continue;
        }
        let old_struct = &oldsdna.structs[old_struct_index as usize];
        let struct_steps = create_reconstruct_steps_for_struct(
            oldsdna,
            newsdna,
            compare_flags,
            old_struct,
            new_struct,
        );
        steps.push(compress_reconstruct_steps(struct_steps));
    }
    Box::new(DnaReconstructInfo {
        oldsdna,
        newsdna,
        compare_flags,
        steps,
    })
}

/// Free reconstruction info (upstream frees each step array).
pub fn dna_reconstruct_info_free(info: Box<DnaReconstructInfo<'_>>) {
    drop(info);
}

// ---------------------------------------------------------------------
// Version patching of SDNA names.
// ---------------------------------------------------------------------

fn dna_sdna_patch_struct(sdna: &mut Sdna, struct_index: i32, new_type_name: &str) -> bool {
    let type_index = sdna.structs[struct_index as usize].type_index as usize;
    let old_name = sdna.types[type_index].clone();
    sdna.types_to_structs_map.remove(&old_name);
    sdna.types_to_structs_map
        .insert(new_type_name.to_owned(), struct_index);
    sdna.types[type_index] = new_type_name.to_owned();
    true
}

pub fn dna_sdna_patch_struct_by_name(
    sdna: &mut Sdna,
    old_type_name: &str,
    new_type_name: &str,
) -> bool {
    let struct_index = dna_struct_find_index_without_alias(sdna, old_type_name);
    if struct_index != -1 {
        return dna_sdna_patch_struct(sdna, struct_index, new_type_name);
    }
    false
}

fn dna_sdna_patch_struct_member(
    sdna: &mut Sdna,
    struct_index: i32,
    old_member_name: &str,
    new_member_name: &str,
) -> bool {
    // Alias member names are not maintained here; they must not have
    // been built yet or the arrays would go out of sync.
    debug_assert!(sdna.alias.members.is_empty());
    debug_assert!(!new_member_name.is_empty());
    if sdna.members_num() > i32::from(i16::MAX) {
        return false;
    }
    let members_len = sdna.structs[struct_index as usize].members.len();
    for member_pos in (0..members_len).rev() {
        let member_index = sdna.structs[struct_index as usize].members[member_pos].member_index;
        let old_member_name_full = sdna.members[member_index as usize].clone();
        if let Some(offset) = dna_member_id_match(old_member_name, &old_member_name_full) {
            let new_member_name_full = dna_member_id_rename_owned(
                old_member_name,
                new_member_name,
                &old_member_name_full,
                offset,
            );
            let old_array_num = sdna.members_array_num[member_index as usize];
            let new_member_index = sdna.members.len() as i16;
            sdna.structs[struct_index as usize].members[member_pos].member_index =
                new_member_index;
            sdna.mem_arena.push(new_member_name_full.clone());
            sdna.members.push(new_member_name_full);
            sdna.members_array_num.push(old_array_num);
            return true;
        }
    }
    false
}

pub fn dna_sdna_patch_struct_member_by_name(
    sdna: &mut Sdna,
    type_name: &str,
    old_member_name: &str,
    new_member_name: &str,
) -> bool {
    let struct_index = dna_struct_find_index_without_alias(sdna, type_name);
    if struct_index != -1 {
        return dna_sdna_patch_struct_member(sdna, struct_index, old_member_name, new_member_name);
    }
    false
}

// ---------------------------------------------------------------------
// Alias (forward-compatible) name views.
// ---------------------------------------------------------------------

/// Give every struct member its own name slot, so renaming one
/// member never affects another struct sharing the name. The result
/// is never written to disk.
fn sdna_expand_names(sdna: &mut Sdna) {
    let names_expand_len: usize = sdna.structs.iter().map(|s| s.members.len()).sum();
    let mut names_expand: Vec<String> = Vec::with_capacity(names_expand_len);
    let mut names_array_len_expand: Vec<i16> = Vec::with_capacity(names_expand_len);

    for struct_info in &mut sdna.structs {
        for member in &mut struct_info.members {
            names_expand.push(sdna.members[member.member_index as usize].clone());
            names_array_len_expand
                .push(sdna.members_array_num[member.member_index as usize]);
            debug_assert!(names_expand.len() - 1 < i16::MAX as usize);
            member.member_index = (names_expand.len() - 1) as i16;
        }
    }
    sdna.members = names_expand;
    sdna.members_array_num = names_array_len_expand;
}

fn dna_sdna_alias_from_static_elem_full(
    rename_maps: &DnaRenameMaps,
    struct_name_static: &str,
    elem_static_full: &str,
) -> Option<String> {
    let elem_static = dna_member_id_string_ref(elem_static_full);
    let elem_alias = rename_maps
        .members
        .get(&(struct_name_static.to_owned(), elem_static.to_owned()))?;
    Some(dna_member_id_rename_owned(
        elem_static,
        elem_alias,
        elem_static_full,
        dna_member_id_offset_start(elem_static_full),
    ))
}

/// Build the alias type/member name arrays if not already built.
pub fn dna_sdna_alias_data_ensure(sdna: &mut Sdna) {
    if !sdna.alias.members.is_empty() && !sdna.alias.types.is_empty() {
        return;
    }
    let rename_maps = dna_rename_maps_static_to_alias();

    if sdna.alias.types.is_empty() {
        sdna.alias.types = sdna
            .types
            .iter()
            .map(|type_name_static| {
                let type_name_static =
                    dna_struct_rename_legacy_hack_alias_from_static(type_name_static);
                rename_maps
                    .types
                    .get(type_name_static)
                    .cloned()
                    .unwrap_or_else(|| type_name_static.to_owned())
            })
            .collect();
    }

    if sdna.alias.members.is_empty() {
        sdna_expand_names(sdna);
        sdna.alias.members = vec![String::new(); sdna.members.len()];
        for struct_index in 0..sdna.structs.len() {
            let struct_info = sdna.structs[struct_index].clone();
            let struct_name_static = dna_struct_rename_legacy_hack_alias_from_static(
                &sdna.types[struct_info.type_index as usize],
            )
            .to_owned();
            for member in &struct_info.members {
                let member_name = sdna.members[member.member_index as usize].clone();
                let alias_full = dna_sdna_alias_from_static_elem_full(
                    &rename_maps,
                    &struct_name_static,
                    &member_name,
                );
                sdna.alias.members[member.member_index as usize] =
                    alias_full.unwrap_or(member_name);
            }
        }
    }
}

/// Ensure alias data plus the alias struct lookup map.
pub fn dna_sdna_alias_data_ensure_structs_map(sdna: &mut Sdna) {
    if !sdna.alias.types_to_structs_map.is_empty() {
        return;
    }
    dna_sdna_alias_data_ensure(sdna);
    sdna.alias.types_to_structs_map.clear();
    for (struct_index, struct_info) in sdna.structs.iter().enumerate() {
        sdna.alias.types_to_structs_map.insert(
            sdna.alias.types[struct_info.type_index as usize].clone(),
            struct_index as i32,
        );
    }
}


// ---------------------------------------------------------------------
// Pointer locations within DNA structs.
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointerInfo {
    /// Offset in bytes from the start of the struct.
    pub offset: i64,
    pub member_type_name: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StructPointerInfo {
    pub pointers: Vec<PointerInfo>,
    pub size_in_bytes: i32,
}

impl StructPointerInfo {
    pub fn has_pointer_at_offset(&self, offset: i64) -> bool {
        self.pointers.iter().any(|info| info.offset == offset)
    }
}

/// Where pointers are stored in every DNA struct, including nested
/// inlined structs and arrays.
#[derive(Clone, Debug, Default)]
pub struct PointersInDna {
    structs: Vec<StructPointerInfo>,
}

impl PointersInDna {
    pub fn new(sdna: &Sdna) -> Self {
        let mut result = Self {
            structs: vec![StructPointerInfo::default(); sdna.structs.len()],
        };
        for struct_i in 0..sdna.structs.len() {
            let sdna_struct = &sdna.structs[struct_i];
            result.structs[struct_i].size_in_bytes = sdna_struct
                .members
                .iter()
                .map(|member| get_member_size_in_bytes(sdna, member))
                .sum();
            let mut info = std::mem::take(&mut result.structs[struct_i]);
            Self::gather_pointer_members_recursive(sdna, sdna_struct, 0, &mut info);
            result.structs[struct_i] = info;
        }
        result
    }

    pub fn get_for_struct(&self, struct_nr: i32) -> &StructPointerInfo {
        &self.structs[struct_nr as usize]
    }

    fn gather_pointer_members_recursive(
        sdna: &Sdna,
        sdna_struct: &SdnaStruct,
        initial_offset: i32,
        result: &mut StructPointerInfo,
    ) {
        let mut offset = initial_offset;
        for member in &sdna_struct.members {
            let member_type_name = &sdna.types[member.type_index as usize];
            let category = get_struct_member_category(sdna, member);
            let array_elem_num = i32::from(sdna.members_array_num[member.member_index as usize]);
            match category {
                StructMemberCategory::Pointer => {
                    for elem_i in 0..array_elem_num {
                        result.pointers.push(PointerInfo {
                            offset: i64::from(offset + elem_i * sdna.pointer_size),
                            member_type_name: member_type_name.clone(),
                            name: sdna.members[member.member_index as usize].clone(),
                        });
                    }
                }
                StructMemberCategory::Struct => {
                    let substruct_i =
                        dna_struct_find_index_without_alias(sdna, member_type_name);
                    let sub_sdna_struct = &sdna.structs[substruct_i as usize];
                    let substruct_size =
                        i32::from(sdna.types_size[member.type_index as usize]);
                    for elem_i in 0..array_elem_num {
                        Self::gather_pointer_members_recursive(
                            sdna,
                            sub_sdna_struct,
                            offset + elem_i * substruct_size,
                            result,
                        );
                    }
                }
                StructMemberCategory::Primitive => {}
            }
            offset += get_member_size_in_bytes(sdna, member);
        }
    }
}

// ---------------------------------------------------------------------
// Printing DNA struct contents.
// ---------------------------------------------------------------------

/// Heuristic: should this char array print as a string?
fn char_array_startswith_simple_name(data: &[u8]) -> bool {
    let Some(string_length) = data.iter().position(|byte| *byte == 0) else {
        return false;
    };
    // Simple printable check; multi-byte UTF-8 is not covered, a
    // wrong guess only changes how the data is printed.
    data[..string_length]
        .iter()
        .all(|byte| byte.is_ascii_graphic() || *byte == b' ')
}

fn print_struct_array_recursive(
    sdna: &Sdna,
    sdna_struct: &SdnaStruct,
    data: &[u8],
    element_num: i64,
    indent: usize,
    out: &mut String,
) {
    if element_num == 1 {
        print_single_struct_recursive(sdna, sdna_struct, data, indent, out);
        return;
    }
    let struct_name = &sdna.types[sdna_struct.type_index as usize];
    let struct_size = sdna.types_size[sdna_struct.type_index as usize] as usize;
    for index in 0..element_num {
        let start = index as usize * struct_size;
        out.push_str(&format!(
            "{:indent$}{index}: <{struct_name}>\n",
            "",
            indent = indent
        ));
        print_single_struct_recursive(
            sdna,
            sdna_struct,
            &data[start..start + struct_size],
            indent + 2,
            out,
        );
    }
}

fn primitive_value_string(sdna: &Sdna, member: &SdnaStructMember, data: &[u8]) -> String {
    let type_size = sdna.types_size[member.type_index as usize] as usize;
    let array_len = sdna.members_array_num[member.member_index as usize] as usize;
    let mut out = String::new();
    for elem_i in 0..array_len {
        let current = &data[elem_i * type_size..(elem_i + 1) * type_size];
        let text = match SdnaType::from_i32(i32::from(member.type_index)) {
            Some(SdnaType::Char) => format!("{}", current[0] as i8),
            Some(SdnaType::Uchar) => format!("{}", current[0]),
            Some(SdnaType::Int8) => format!("{}", current[0] as i8),
            Some(SdnaType::Short) => {
                format!("{}", i16::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Ushort) => {
                format!("{}", u16::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Int) => {
                format!("{}", i32::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Float) => {
                format!("{}", f32::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Double) => {
                format!("{}", f64::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Int64) => {
                format!("{}", i64::from_ne_bytes(current.try_into().unwrap()))
            }
            Some(SdnaType::Uint64) => {
                format!("{}", u64::from_ne_bytes(current.try_into().unwrap()))
            }
            _ => {
                debug_assert!(false, "void/raw-data member in print");
                String::new()
            }
        };
        out.push_str(&text);
        out.push(' ');
    }
    out
}

fn print_single_struct_recursive(
    sdna: &Sdna,
    sdna_struct: &SdnaStruct,
    data: &[u8],
    indent: usize,
    out: &mut String,
) {
    let mut offset = 0usize;
    for member in &sdna_struct.members {
        let member_type_name = &sdna.types[member.type_index as usize];
        let member_name = &sdna.members[member.member_index as usize];
        let category = get_struct_member_category(sdna, member);
        let member_array_len = sdna.members_array_num[member.member_index as usize];
        let member_size = get_member_size_in_bytes(sdna, member) as usize;
        let member_data = &data[offset..offset + member_size];

        out.push_str(&format!(
            "{:indent$}{member_type_name} {member_name}:",
            "",
            indent = indent
        ));

        if category == StructMemberCategory::Primitive
            && member.type_index == SdnaType::Char as i16
            && member_array_len > 1
        {
            out.push(' ');
            if char_array_startswith_simple_name(member_data) {
                let end = member_data.iter().position(|byte| *byte == 0).unwrap();
                out.push_str(&format!(
                    "'{}'",
                    String::from_utf8_lossy(&member_data[..end])
                ));
            } else {
                for byte in member_data {
                    out.push_str(&format!("{} ", *byte as i8));
                }
            }
            out.push('\n');
        } else {
            match category {
                StructMemberCategory::Struct => {
                    out.push('\n');
                    let substruct_i =
                        dna_struct_find_index_without_alias(sdna, member_type_name);
                    let sub_sdna_struct = &sdna.structs[substruct_i as usize];
                    print_struct_array_recursive(
                        sdna,
                        sub_sdna_struct,
                        member_data,
                        i64::from(member_array_len),
                        indent + 2,
                        out,
                    );
                }
                StructMemberCategory::Primitive => {
                    out.push(' ');
                    out.push_str(&primitive_value_string(sdna, member, member_data));
                    out.push('\n');
                }
                StructMemberCategory::Pointer => {
                    for elem_i in 0..member_array_len as usize {
                        let start = elem_i * sdna.pointer_size as usize;
                        let mut value = 0u64;
                        for (i, byte) in member_data
                            [start..start + sdna.pointer_size as usize]
                            .iter()
                            .enumerate()
                        {
                            value |= u64::from(*byte) << (8 * i);
                        }
                        // Native-endian pointer value; on a
                        // little-endian host this is the stored value.
                        let value = if cfg!(target_endian = "little") {
                            value
                        } else {
                            value.swap_bytes() >> (64 - 8 * sdna.pointer_size)
                        };
                        out.push_str(&format!(" {value:#x}"));
                    }
                    out.push('\n');
                }
            }
        }
        offset += member_size;
    }
}

/// Print all members of `element_num` structs at `data`, labelled
/// with the address they notionally live at.
pub fn print_structs_at_address(
    sdna: &Sdna,
    struct_id: i32,
    data: &[u8],
    address: usize,
    element_num: i64,
    stream: &mut dyn Write,
) {
    let sdna_struct = &sdna.structs[struct_id as usize];
    let struct_name = &sdna.types[sdna_struct.type_index as usize];
    let mut out = format!("<{struct_name}> {element_num}x at {address:#x}\n");
    print_struct_array_recursive(sdna, sdna_struct, data, element_num, 2, &mut out);
    let _ = stream.write_all(out.as_bytes());
}

/// Upstream `print_struct_by_id` uses the current SDNA and stdout;
/// both are parameters here (see STATUS).
pub fn print_struct_by_id_in(sdna: &Sdna, struct_id: i32, data: &[u8], stream: &mut dyn Write) {
    print_structs_at_address(sdna, struct_id, data, data.as_ptr() as usize, 1, stream);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a small SDNA blob: builtins + raw_data, ListBase, and a
    /// caller-supplied extra struct. Types/members are assembled in
    /// first-use order like makesdna does.
    fn build_blob(extra_types: &[(&str, i16)], structs: &[(&str, &[(&str, &str)])]) -> Vec<u8> {
        let mut type_names: Vec<String> =
            BUILTIN_SDNA_TYPES.iter().map(|t| t.name.to_owned()).collect();
        let mut type_sizes: Vec<i16> = BUILTIN_SDNA_TYPES.iter().map(|t| t.size).collect();
        type_names.push("raw_data".to_owned());
        type_sizes.push(0);
        for (name, size) in extra_types {
            type_names.push((*name).to_owned());
            type_sizes.push(*size);
        }
        let type_index = |name: &str| type_names.iter().position(|t| t == name).unwrap() as i16;

        let mut member_names: Vec<String> = Vec::new();
        for (_, members) in structs {
            for (_, member_name) in *members {
                if !member_names.iter().any(|n| n == member_name) {
                    member_names.push((*member_name).to_owned());
                }
            }
        }
        let member_index = |name: &str| {
            member_names.iter().position(|n| n == name).unwrap() as i16
        };

        let mut dst: Vec<u8> = Vec::new();
        let pad = |dst: &mut Vec<u8>| {
            while dst.len() % 4 != 0 {
                dst.push(0);
            }
        };
        dst.extend_from_slice(b"SDNA");
        dst.extend_from_slice(b"NAME");
        dst.extend_from_slice(&(member_names.len() as i32).to_ne_bytes());
        for name in &member_names {
            dst.extend_from_slice(name.as_bytes());
            dst.push(0);
        }
        pad(&mut dst);
        dst.extend_from_slice(b"TYPE");
        dst.extend_from_slice(&(type_names.len() as i32).to_ne_bytes());
        for name in &type_names {
            dst.extend_from_slice(name.as_bytes());
            dst.push(0);
        }
        pad(&mut dst);
        dst.extend_from_slice(b"TLEN");
        for size in &type_sizes {
            dst.extend_from_slice(&size.to_ne_bytes());
        }
        pad(&mut dst);
        dst.extend_from_slice(b"STRC");
        dst.extend_from_slice(&((structs.len() + 1) as i32).to_ne_bytes());
        dst.extend_from_slice(&type_index("raw_data").to_ne_bytes());
        dst.extend_from_slice(&0i16.to_ne_bytes());
        for (struct_name, members) in structs {
            dst.extend_from_slice(&type_index(struct_name).to_ne_bytes());
            dst.extend_from_slice(&(members.len() as i16).to_ne_bytes());
            for (member_type, member_name) in *members {
                dst.extend_from_slice(&type_index(member_type).to_ne_bytes());
                dst.extend_from_slice(&member_index(member_name).to_ne_bytes());
            }
        }
        dst
    }

    fn test_sdna() -> Box<Sdna> {
        // ListBase (16) + Lamp { float energy; int _pad; void *next }
        // stored under static names, size 16.
        let blob = build_blob(
            &[("ListBase", 16), ("Lamp", 16)],
            &[
                ("ListBase", &[("void", "*first"), ("void", "*last")]),
                (
                    "Lamp",
                    &[("float", "energy"), ("int", "_pad"), ("void", "*next")],
                ),
            ],
        );
        dna_sdna_from_data(&blob, true, true).expect("valid blob")
    }

    #[test]
    fn decode_and_query() {
        let sdna = test_sdna();
        assert_eq!(sdna.pointer_size, 8);
        assert_eq!(sdna.structs.len(), 3);
        assert_eq!(dna_struct_find_index_without_alias(&sdna, "raw_data"), 0);
        assert_eq!(dna_struct_find_index_without_alias(&sdna, "ListBase"), 1);
        assert_eq!(dna_struct_find_index_without_alias(&sdna, "Lamp"), 2);
        assert_eq!(dna_struct_size(&sdna, 2), 16);
        assert_eq!(
            dna_struct_member_offset_by_name_without_alias(&sdna, "Lamp", "void", "*next"),
            8
        );
        assert!(dna_struct_member_exists_without_alias(
            &sdna, "Lamp", "float", "energy"
        ));
        assert!(!dna_struct_member_exists_without_alias(
            &sdna, "Lamp", "int", "energy"
        ));
    }

    #[test]
    fn alias_names_come_from_rename_table() {
        let sdna = test_sdna();
        // Lamp -> Light, ListBase first/last -> first_/last_.
        assert_eq!(dna_struct_find_with_alias(&sdna, "Light"), 2);
        assert!(dna_struct_exists_with_alias(&sdna, "Light"));
        assert_eq!(
            dna_struct_member_offset_by_name_with_alias(&sdna, "ListBase", "void", "*first_"),
            0
        );
    }

    #[test]
    fn corrupt_blob_is_rejected() {
        assert!(dna_sdna_from_data(b"XXXX", false, false).is_err());
        let mut blob = build_blob(&[("ListBase", 16)], &[("ListBase", &[("void", "*first"), ("void", "*last")])]);
        blob.truncate(blob.len() - 2);
        assert!(dna_sdna_from_data(&blob, false, false).is_err());
    }

    #[test]
    fn compare_and_reconstruct() {
        // Old: Lamp { uchar alpha; char _pad[3]; int tag } (8 bytes)
        // New: Lamp { float alpha; int tag; int extra } (12 bytes)
        let old_blob = build_blob(
            &[("ListBase", 16), ("Lamp", 8)],
            &[
                ("ListBase", &[("void", "*first"), ("void", "*last")]),
                (
                    "Lamp",
                    &[("uchar", "alpha"), ("char", "_pad[3]"), ("int", "tag")],
                ),
            ],
        );
        let new_blob = build_blob(
            &[("ListBase", 16), ("Lamp", 12)],
            &[
                ("ListBase", &[("void", "*first"), ("void", "*last")]),
                (
                    "Lamp",
                    &[("float", "alpha"), ("int", "tag"), ("int", "extra")],
                ),
            ],
        );
        let oldsdna = dna_sdna_from_data(&old_blob, false, false).unwrap();
        let newsdna = dna_sdna_from_data(&new_blob, false, false).unwrap();
        let flags = dna_struct_get_compareflags(&oldsdna, &newsdna).unwrap();
        assert_eq!(flags[0], SDNA_CMP_EQUAL);
        assert_eq!(flags[1], SDNA_CMP_EQUAL);
        assert_eq!(flags[2], SDNA_CMP_NOT_EQUAL);

        let info = dna_reconstruct_info_create(&oldsdna, &newsdna, &flags);
        let mut old_block = [0u8; 8];
        old_block[0] = 255; // alpha
        old_block[4..8].copy_from_slice(&42i32.to_ne_bytes());
        let (new_block, size) =
            dna_struct_reconstruct(&info, 2, 1, &old_block, "test").unwrap();
        assert_eq!(size, 12);
        // uchar 255 -> float 1.0, tag copied, extra zero-initialized.
        assert_eq!(f32::from_ne_bytes(new_block[0..4].try_into().unwrap()), 1.0);
        assert_eq!(i32::from_ne_bytes(new_block[4..8].try_into().unwrap()), 42);
        assert_eq!(i32::from_ne_bytes(new_block[8..12].try_into().unwrap()), 0);
        dna_reconstruct_info_free(info);
    }

    #[test]
    fn encode_subset_round_trips() {
        let sdna = test_sdna();
        let mut to_write = vec![false, true, false];
        let blob = dna_sdna_encode_subset(&sdna, &mut to_write);
        // raw_data and ListBase forced on; Lamp stays off but keeps
        // its slot, so the blob still decodes.
        assert!(to_write[0] && to_write[1] && !to_write[2]);
        let decoded = dna_sdna_from_data(&blob, false, false).unwrap();
        assert_eq!(decoded.structs.len(), 3);
        assert_eq!(decoded.structs[2].members.len(), 0);
        assert_eq!(dna_struct_size(&decoded, 1), 16);
    }

    #[test]
    fn pointers_and_printing() {
        let sdna = test_sdna();
        let pointers = PointersInDna::new(&sdna);
        let lamp = pointers.get_for_struct(2);
        assert_eq!(lamp.size_in_bytes, 16);
        assert!(lamp.has_pointer_at_offset(8));
        assert!(!lamp.has_pointer_at_offset(0));

        let mut block = [0u8; 16];
        block[0..4].copy_from_slice(&2.5f32.to_ne_bytes());
        let mut out: Vec<u8> = Vec::new();
        print_structs_at_address(&sdna, 2, &block, 0x1000, 1, &mut out);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("<Lamp> 1x at 0x1000"), "{text}");
        assert!(text.contains("float energy: 2.5"), "{text}");

        let mut out: Vec<u8> = Vec::new();
        dna_sdna_print(&sdna, &mut out);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("struct Lamp {"), "{text}");
    }

    #[test]
    fn patch_member_renames_one_struct_only() {
        let blob = build_blob(
            &[("ListBase", 16), ("Lamp", 16)],
            &[
                ("ListBase", &[("void", "*first"), ("void", "*last")]),
                (
                    "Lamp",
                    &[("float", "energy"), ("int", "_pad"), ("void", "*next")],
                ),
            ],
        );
        let mut sdna = dna_sdna_from_data(&blob, false, false).unwrap();
        assert!(dna_sdna_patch_struct_member_by_name(
            &mut sdna, "Lamp", "energy", "power"
        ));
        assert!(dna_struct_member_exists_without_alias(
            &sdna, "Lamp", "float", "power"
        ));
        assert!(dna_sdna_patch_struct_by_name(&mut sdna, "Lamp", "Light"));
        assert_eq!(dna_struct_find_index_without_alias(&sdna, "Light"), 2);
    }

    #[test]
    fn elem_streq_and_casts() {
        assert!(elem_streq("name[]", "name[258]"));
        assert!(elem_streq("name[64]", "name[258]"));
        assert!(!elem_streq("name", "names"));
        assert_eq!(dna_elem_type_size(SdnaType::Double), 8);
        assert_eq!(dna_elem_type_size(SdnaType::Void), 0);

        let mut out = [0u8; 8];
        cast_pointer_32_to_64(1, &0x1234u32.to_ne_bytes(), &mut out);
        assert_eq!(u64::from_ne_bytes(out), 0x1234);
        let mut out32 = [0u8; 4];
        cast_pointer_64_to_32(1, &0x1238u64.to_ne_bytes(), &mut out32);
        assert_eq!(u32::from_ne_bytes(out32), 0x1238 >> 3);
    }
}
