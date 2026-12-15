//! Rust port of upstream `source/blender/makesdna/intern/makesdna.cc`.
//!
//! The `makesdna` tool: scans DNA struct definitions, computes member
//! sizes/offsets for 32-bit, 64-bit and native layouts, checks
//! alignment, and emits the SDNA blob plus auxiliary generated files
//! (type offsets, struct ids, RNA defaults, size/offset verification).
//!
//! Self-contained: parsed-struct types, rename tables, member-name
//! helpers and type substitution are duplicated locally. Header
//! *parsing* itself belongs to `dna_parse.cc`, so the pipeline entry
//! point takes already-parsed structs/enums.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::sync::atomic::{AtomicI32, Ordering};

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/makesdna.cc";
pub const ORIGINAL_LINES: usize = 1219;
pub const STATUS: &str = "written-partial: DNA header parsing (dna_parse.cc) and dna_includes_all.h inclusion delegated to caller; compile-time sizeof/offsetof rename sanity check represented as a runtime name check; BLI_system_backtrace is a no-op stub as upstream";

/// Debug verbosity shared with the parser: 0 = errors only, 1 = detail
/// actions, 2 = full trace, 4 = full trace plus gritty details.
pub static DEBUG_SDNA: AtomicI32 = AtomicI32::new(0);

fn debug_printf(level: i32, args: std::fmt::Arguments<'_>) {
    if DEBUG_SDNA.load(Ordering::Relaxed) > level {
        print!("{args}");
    }
}

/// Naming prefix for generated, exported DNA symbols (`--prefix`).
pub const DEFAULT_DNA_PREFIX: &str = "";

/// Default base directory for DNA headers (`BASE_HEADER`).
pub const BASE_HEADER: &str = "../";

/// Stub for the backtrace hook, exactly as upstream in this tool.
pub fn bli_system_backtrace(_fp: &mut dyn Write) {}

// ---------------------------------------------------------------------
// Neighbour types (duplicated from dna_parse.h / dna_utils /
// dna_rename_defs.h / DNA_genfile.h).
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedMember {
    pub type_name: String,
    pub member_name: String,
    pub alias_member_name: String,
    pub alignment: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedStruct {
    pub type_name: String,
    pub alias_type_name: String,
    pub members: Vec<ParsedMember>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedEnum {
    pub type_name: String,
    pub underlying_type: String,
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

fn dna_rename_maps_alias_to_static() -> DnaRenameMaps {
    let mut data = DnaRenameMaps::default();
    for rename in STRUCT_RENAMES {
        data.types
            .insert(rename.new_name.to_owned(), rename.old_name.to_owned());
    }
    for rename in MEMBER_RENAMES {
        let struct_static = data
            .types
            .get(rename.new_struct_name)
            .cloned()
            .unwrap_or_else(|| rename.new_struct_name.to_owned());
        data.members.insert(
            (struct_static, rename.new_name.to_owned()),
            rename.old_name.to_owned(),
        );
    }
    data
}

/// Total array element count from trailing `[n1][n2]...`, or 1.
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

/// Bare member identifier of a full member name.
pub fn dna_member_id_string_ref(member_full: &str) -> &str {
    let bytes = member_full.as_bytes();
    let mut start = 0;
    while start < bytes.len() && !(bytes[start].is_ascii_alphanumeric() || bytes[start] == b'_') {
        start += 1;
    }
    let mut end = start;
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    &member_full[start..end]
}

/// SDNA struct index reserved for untyped raw byte buffers.
pub const SDNA_RAW_DATA_STRUCT_INDEX: i32 = 0;
/// Type index of the raw-data placeholder type.
pub const SDNA_TYPE_RAW_DATA: i32 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdnaBuiltinType {
    pub name: &'static str,
    pub size: i16,
    pub type_index: i32,
}

/// Built-in types in SDNA type-index order. `long`/`ulong` are
/// place-holders keeping indices aligned with the primitive-type enum;
/// sizes must match the element-size table in `dna_genfile`.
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

// ---------------------------------------------------------------------
// Type substitution (duplicated from dna_parse.cc, needed by the
// pipeline between parsing and renaming).
// ---------------------------------------------------------------------

fn substitute_cpp_types(structs: &mut [ParsedStruct], enums: &[ParsedEnum]) -> bool {
    // (cpp type, scalar, dimensions, alignment); matrices whose element
    // count is a multiple of 4 align to 16, others to 4.
    const MAPPINGS: &[(&str, &str, [i32; 2], i32)] = &[
        ("int2", "int", [2, 0], 4),
        ("int3", "int", [3, 0], 4),
        ("int4", "int", [4, 0], 4),
        ("float2", "float", [2, 0], 4),
        ("float3", "float", [3, 0], 4),
        ("float4", "float", [4, 0], 4),
        ("float2x2", "float", [2, 2], 16),
        ("float3x3", "float", [3, 3], 4),
        ("float4x4", "float", [4, 4], 16),
    ];
    const INTEGER_ALIASES: &[(&str, &str)] = &[
        ("uint8_t", "uchar"),
        ("int16_t", "short"),
        ("uint16_t", "ushort"),
        ("int32_t", "int"),
        ("uint32_t", "int"),
    ];
    let enum_map: HashMap<&str, &ParsedEnum> =
        enums.iter().map(|e| (e.type_name.as_str(), e)).collect();

    for parsed_struct in structs.iter_mut() {
        for member in &mut parsed_struct.members {
            if member.type_name.starts_with("ListBaseT<") && member.type_name.ends_with('>') {
                member.type_name = "ListBase".to_owned();
            }
            if let Some((_, scalar, dimensions, alignment)) =
                MAPPINGS.iter().find(|m| member.type_name == m.0)
            {
                if !member.member_name.is_empty() {
                    member.type_name = (*scalar).to_owned();
                    member.alignment = *alignment;
                    let first = member.member_name.as_bytes()[0];
                    if first != b'*' && first != b'(' {
                        member.member_name.push_str(&format!("[{}]", dimensions[0]));
                        if dimensions[1] != 0 {
                            member.member_name.push_str(&format!("[{}]", dimensions[1]));
                        }
                    }
                }
            }
            if let Some(parsed_enum) = enum_map.get(member.type_name.as_str()) {
                if parsed_enum.underlying_type.is_empty() {
                    eprintln!(
                        "Struct '{}' member '{}' uses enum '{}' without an explicit underlying type",
                        parsed_struct.type_name, member.member_name, parsed_enum.type_name
                    );
                    return false;
                }
                member.type_name = parsed_enum.underlying_type.clone();
            }
            for (alias, sdna_name) in INTEGER_ALIASES {
                if member.type_name == *alias {
                    member.type_name = (*sdna_name).to_owned();
                    break;
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------
// Type table.
// ---------------------------------------------------------------------

/// SDNA built-in or struct type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub name: String,
    /// Native, 32-bit and 64-bit platform sizes.
    pub size_native: i16,
    pub size_32: i16,
    pub size_64: i16,
    /// Alignment requirements for 32/64-bit platforms.
    pub align_32: i16,
    pub align_64: i16,
    pub is_struct: bool,
}

/// Table of unique SDNA types in insertion order, so the resulting
/// SDNA types are always in the same order.
#[derive(Clone, Debug, Default)]
pub struct TypeTable {
    pub types: Vec<TypeInfo>,
}

impl TypeTable {
    pub fn add_builtin(&mut self, name: &str, size: i16, expected_type_index: i32) {
        debug_assert_eq!(self.types.len() as i32, expected_type_index);
        self.types.push(TypeInfo {
            name: name.to_owned(),
            size_native: size,
            size_32: size,
            size_64: size,
            align_32: size,
            align_64: size,
            is_struct: false,
        });
    }

    /// Add a struct type if it does not exist yet; sizes come later.
    pub fn add_struct(&mut self, name: &str) {
        if self.lookup_index(name) < 0 {
            self.types.push(TypeInfo {
                name: name.to_owned(),
                size_native: 0,
                size_32: 0,
                size_64: 0,
                align_32: 0,
                align_64: 0,
                is_struct: true,
            });
        }
    }

    pub fn lookup_index(&self, name: &str) -> i32 {
        self.types
            .iter()
            .position(|info| info.name == name)
            .map_or(-1, |index| index as i32)
    }

    pub fn lookup(&self, name: &str) -> &TypeInfo {
        &self.types[self.lookup_index(name) as usize]
    }

    pub fn lookup_mut(&mut self, name: &str) -> &mut TypeInfo {
        let index = self.lookup_index(name) as usize;
        &mut self.types[index]
    }
}

pub fn build_type_table(parsed_structs: &[ParsedStruct]) -> TypeTable {
    let mut table = TypeTable::default();
    for builtin in BUILTIN_SDNA_TYPES {
        table.add_builtin(builtin.name, builtin.size, builtin.type_index);
    }
    // Fake place-holder struct for raw, untyped byte buffers. It is
    // written into the SDNA but must never be declared in DNA headers;
    // struct index 0 is reserved for it.
    table.add_struct("raw_data");
    debug_assert_eq!(SDNA_RAW_DATA_STRUCT_INDEX, 0);

    for parsed_struct in parsed_structs {
        table.add_struct(&parsed_struct.type_name);
        for parsed_member in &parsed_struct.members {
            table.add_struct(&parsed_member.type_name);
        }
    }
    table
}

// ---------------------------------------------------------------------
// Type sizes and alignment.
// ---------------------------------------------------------------------

fn is_pointer_name(member_name: &str) -> bool {
    let bytes = member_name.as_bytes();
    bytes.first() == Some(&b'*') || bytes.get(1) == Some(&b'*')
}

/// Native byte size contributed by a single member.
pub fn member_size_native(member_type: &TypeInfo, parsed_member: &ParsedMember) -> i32 {
    let name = &parsed_member.member_name;
    let array_num = if name.ends_with(']') {
        dna_member_array_num(name)
    } else {
        1
    };
    if is_pointer_name(name) {
        (std::mem::size_of::<*const u8>() as i32) * array_num
    } else {
        i32::from(member_type.size_native) * array_num
    }
}

fn check_member_alignment(
    struct_info: &TypeInfo,
    member_type: &TypeInfo,
    len: i32,
    member_align_override: i32,
    name: &str,
    detail: &str,
) -> bool {
    let mut result = true;
    let type_size = member_type.size_native;
    if member_align_override > 0 && len % member_align_override != 0 {
        eprintln!(
            "Align {} error ({}) in struct: {} {} (add {} padding bytes)",
            member_align_override,
            detail,
            struct_info.name,
            name,
            member_align_override - (len % member_align_override)
        );
        result = false;
    }
    // The padding amounts below reproduce upstream's messages as-is.
    if !member_type.is_struct && type_size > 4 && len % 8 != 0 {
        eprintln!(
            "Align 8 error ({}) in struct: {} {} (add {} padding bytes)",
            detail,
            struct_info.name,
            name,
            len % 8
        );
        result = false;
    }
    if type_size > 3 && len % 4 != 0 {
        eprintln!(
            "Align 4 error ({}) in struct: {} {} (add {} padding bytes)",
            detail,
            struct_info.name,
            name,
            len % 4
        );
        result = false;
    }
    if type_size == 2 && len % 2 != 0 {
        eprintln!(
            "Align 2 error ({}) in struct: {} {} (add {} padding bytes)",
            detail,
            struct_info.name,
            name,
            len % 2
        );
        result = false;
    }
    result
}

/// Determine how many bytes each struct needs. Returns true on error.
pub fn compute_type_size_and_alignment(
    table: &mut TypeTable,
    parsed_structs: &[ParsedStruct],
) -> bool {
    let mut dna_error = false;
    let pointer_size = std::mem::size_of::<*const u8>() as i32;

    // Multiple iterations to handle nested structs.
    let mut unknown = parsed_structs.len() as i32;
    while unknown != 0 {
        let last_unknown = unknown;
        unknown = 0;

        for parsed_struct in parsed_structs {
            if table.lookup(&parsed_struct.type_name).size_native != 0 {
                continue;
            }
            let struct_name = parsed_struct.type_name.clone();
            let mut size_native = 0;
            let mut size_32 = 0;
            let mut size_64 = 0;
            let mut max_align_32 = 0;
            let mut max_align_64 = 0;

            for parsed_member in &parsed_struct.members {
                let member_type = table.lookup(&parsed_member.type_name).clone();
                let cp = parsed_member.member_name.as_str();
                let array_num = if cp.ends_with(']') {
                    dna_member_array_num(cp)
                } else {
                    1
                };

                if is_pointer_name(cp) {
                    if array_num == 0 {
                        eprintln!(
                            "Zero array size found or could not parse {struct_name}: '{cp}'"
                        );
                        dna_error = true;
                    }
                    if size_native % pointer_size != 0 {
                        eprintln!(
                            "Align pointer error in struct (size_native {pointer_size}): {struct_name} {cp}"
                        );
                        dna_error = true;
                    }
                    if size_64 % 8 != 0 {
                        eprintln!(
                            "Align pointer error in struct (size_64 8): {struct_name} {cp}"
                        );
                        dna_error = true;
                    }
                    size_native += member_size_native(&member_type, parsed_member);
                    size_32 += 4 * array_num;
                    size_64 += 8 * array_num;
                    max_align_32 = max_align_32.max(4);
                    max_align_64 = max_align_64.max(8);
                } else if cp.starts_with('[') {
                    eprintln!(
                        "Parse error in struct, invalid member name: {struct_name} {cp}"
                    );
                    dna_error = true;
                } else if member_type.size_native != 0 {
                    if array_num == 0 {
                        eprintln!(
                            "Zero array size found or could not parse {struct_name}: '{cp}'"
                        );
                        dna_error = true;
                    }
                    if member_type.is_struct && pointer_size == 8 && size_native % 8 != 0 {
                        eprintln!(
                            "Align struct error: {struct_name}::{cp} (starts at {size_native} on the native platform; {size_native} % {pointer_size} = {} bytes)",
                            size_native % 8
                        );
                        dna_error = true;
                    }
                    let struct_info = table.lookup(&struct_name).clone();
                    let member_align = parsed_member.alignment;
                    if !check_member_alignment(
                        &struct_info,
                        &member_type,
                        size_32,
                        member_align,
                        cp,
                        "32 bit",
                    ) {
                        dna_error = true;
                    }
                    if !check_member_alignment(
                        &struct_info,
                        &member_type,
                        size_64,
                        member_align,
                        cp,
                        "64 bit",
                    ) {
                        dna_error = true;
                    }
                    size_native += member_size_native(&member_type, parsed_member);
                    size_32 += array_num * i32::from(member_type.size_32);
                    size_64 += array_num * i32::from(member_type.size_64);
                    max_align_32 = max_align_32.max(i32::from(member_type.align_32));
                    max_align_64 = max_align_64.max(i32::from(member_type.align_64));
                    max_align_32 = max_align_32.max(member_align);
                    max_align_64 = max_align_64.max(member_align);
                } else {
                    size_native = 0;
                    size_32 = 0;
                    size_64 = 0;
                    break;
                }
            }

            if size_native == 0 {
                unknown += 1;
            } else {
                // Struct sizes are written as `short` to the SDNA blob.
                debug_assert!(size_native <= i32::from(i16::MAX));
                debug_assert!(size_32 <= i32::from(i16::MAX));
                debug_assert!(size_64 <= i32::from(i16::MAX));
                debug_assert!(max_align_32 != 0 && max_align_32 <= 16);
                debug_assert!(max_align_64 != 0 && max_align_64 <= 16);

                let struct_info = table.lookup_mut(&struct_name);
                struct_info.size_native = size_native as i16;
                struct_info.size_32 = size_32 as i16;
                struct_info.size_64 = size_64 as i16;
                struct_info.align_32 = max_align_32 as i16;
                struct_info.align_64 = max_align_64 as i16;

                if size_32 % max_align_32 != 0 {
                    if size_64 % max_align_64 == 0 && size_32 % max_align_32 == 4 {
                        eprintln!(
                            "Sizeerror in 32 bit struct: {struct_name} (add padding pointer)"
                        );
                    } else {
                        eprintln!(
                            "Sizeerror in 32 bit struct: {struct_name} (add {} bytes)",
                            max_align_32 - (size_32 % max_align_32)
                        );
                    }
                    dna_error = true;
                }
                if size_64 % max_align_64 != 0 {
                    eprintln!(
                        "Sizeerror in 64 bit struct: {struct_name} (add {} bytes)",
                        max_align_64 - (size_64 % max_align_64)
                    );
                    dna_error = true;
                }
                if size_native % 4 != 0 && size_native != 1 && size_native != 2 {
                    eprintln!(
                        "Sizeerror 4 in struct: {struct_name} (add {} bytes)",
                        size_native % 4
                    );
                    dna_error = true;
                }
            }
        }

        if unknown == last_unknown {
            break;
        }
    }

    if unknown != 0 {
        eprintln!("ERROR: still {unknown} structs unknown");
        if DEBUG_SDNA.load(Ordering::Relaxed) != 0 {
            eprintln!("*** Known structs :");
            for parsed_struct in parsed_structs {
                let info = table.lookup(&parsed_struct.type_name);
                if info.size_native != 0 {
                    eprintln!("  {}", info.name);
                }
            }
        }
        eprintln!("*** Unknown structs :");
        for parsed_struct in parsed_structs {
            let info = table.lookup(&parsed_struct.type_name);
            if info.size_native == 0 {
                eprintln!("  {}", info.name);
            }
        }
        dna_error = true;
    }
    dna_error
}

// ---------------------------------------------------------------------
// DNA file writing. The blob is emitted as decimal byte values, 20
// per line, inside a C array initializer.
// ---------------------------------------------------------------------

pub struct DnaWriter<'a> {
    file: &'a mut dyn Write,
    line_length: i32,
}

impl<'a> DnaWriter<'a> {
    pub fn new(file: &'a mut dyn Write) -> Self {
        Self {
            file,
            line_length: 0,
        }
    }

    /// Write raw bytes as signed decimal values (upstream prints the
    /// `char` values), wrapping after 20 values per line. The line
    /// counter persists across calls, as upstream's static does.
    pub fn dna_write(&mut self, data: &[u8]) {
        const MAX_DNA_LINE_LENGTH: i32 = 20;
        for byte in data {
            let _ = write!(self.file, "{}, ", *byte as i8);
            self.line_length += 1;
            if self.line_length >= MAX_DNA_LINE_LENGTH {
                let _ = writeln!(self.file);
                self.line_length = 0;
            }
        }
    }

    fn write_i32(&mut self, value: i32) {
        self.dna_write(&value.to_ne_bytes());
    }

    fn write_i16(&mut self, value: i16) {
        self.dna_write(&value.to_ne_bytes());
    }

    fn write_str(&mut self, value: &str) {
        self.dna_write(value.as_bytes());
        self.dna_write(&[0]);
    }
}

/// Serialize the SDNA tables (NAME/TYPE/TLEN/STRC sections, each
/// 4-byte aligned) through `writer`.
pub fn write_sdna_blob(
    writer: &mut DnaWriter<'_>,
    table: &TypeTable,
    parsed_structs: &[ParsedStruct],
) {
    // `raw_data` plus parsed structs.
    let num_structs = 1 + parsed_structs.len() as i32;

    // Deduplicated member names in source order.
    let mut member_names: Vec<String> = Vec::new();
    for parsed_struct in parsed_structs {
        for parsed_member in &parsed_struct.members {
            if !member_names.contains(&parsed_member.member_name) {
                member_names.push(parsed_member.member_name.clone());
            }
        }
    }

    if DEBUG_SDNA.load(Ordering::Relaxed) > 1 {
        println!(
            "names_len {} types_len {} structs_len {}",
            member_names.len(),
            table.types.len(),
            num_structs
        );
        for name in &member_names {
            println!(" {name}");
        }
        println!();
        for type_info in &table.types {
            println!(" {} {}", type_info.name, type_info.size_native);
        }
        println!();
        for parsed_struct in parsed_structs {
            let info = table.lookup(&parsed_struct.type_name);
            println!(
                " struct {} elems: {} size: {}",
                info.name,
                parsed_struct.members.len(),
                info.size_native
            );
            for parsed_member in &parsed_struct.members {
                let member_type = table.lookup(&parsed_member.type_name);
                println!(
                    "   {} {} align32:{}, align64:{}",
                    member_type.name,
                    parsed_member.member_name,
                    member_type.align_32,
                    member_type.align_64
                );
            }
        }
    }

    if member_names.is_empty() || parsed_structs.is_empty() {
        return;
    }

    writer.dna_write(b"SDNA");

    // NAME: member names.
    writer.dna_write(b"NAME");
    writer.write_i32(member_names.len() as i32);
    let mut len = 0i32;
    for member_name in &member_names {
        writer.write_str(member_name);
        len += member_name.len() as i32 + 1;
    }
    let len_align = (len + 3) & !3;
    if len != len_align {
        writer.dna_write(&vec![0u8; (len_align - len) as usize]);
    }

    // TYPE: built-in and struct type names.
    writer.dna_write(b"TYPE");
    writer.write_i32(table.types.len() as i32);
    len = 0;
    for type_info in &table.types {
        writer.write_str(&type_info.name);
        len += type_info.name.len() as i32 + 1;
    }
    let len_align = (len + 3) & !3;
    if len != len_align {
        writer.dna_write(&vec![0u8; (len_align - len) as usize]);
    }

    // TLEN: size of each type, padded to a multiple of 4 bytes.
    writer.dna_write(b"TLEN");
    for type_info in &table.types {
        writer.write_i16(type_info.size_native);
    }
    if table.types.len() & 1 != 0 {
        writer.dna_write(&[0, 0]);
    }

    // STRC: struct definitions as (type, member count) headers
    // followed by (member type, member name) index pairs.
    writer.dna_write(b"STRC");
    writer.write_i32(num_structs);
    debug_assert!((table.types.len() as i32) < i32::from(i16::MAX));

    writer.write_i16(table.lookup_index("raw_data") as i16);
    writer.write_i16(0);

    for parsed_struct in parsed_structs {
        writer.write_i16(table.lookup_index(&parsed_struct.type_name) as i16);
        writer.write_i16(parsed_struct.members.len() as i16);
        for parsed_member in &parsed_struct.members {
            writer.write_i16(table.lookup_index(&parsed_member.type_name) as i16);
            let name_index = member_names
                .iter()
                .position(|name| name == &parsed_member.member_name)
                .unwrap();
            writer.write_i16(name_index as i16);
        }
    }
}

// ---------------------------------------------------------------------
// Auxiliary generated files.
// ---------------------------------------------------------------------

/// Write `dna_type_offsets.h` for the `SDNA_TYPE_FROM_STRUCT` macro.
pub fn write_sdna_type_offsets(file: &mut dyn Write, parsed_structs: &[ParsedStruct]) {
    let _ = writeln!(file, "#pragma once");
    let _ = writeln!(file, "#define SDNA_TYPE_FROM_STRUCT(id) _SDNA_TYPE_##id");
    let _ = writeln!(file, "enum {{");
    let _ = writeln!(file, "\t_SDNA_TYPE_raw_data = {SDNA_RAW_DATA_STRUCT_INDEX},");
    for (i, parsed_struct) in parsed_structs.iter().enumerate() {
        let _ = writeln!(
            file,
            "\t_SDNA_TYPE_{} = {},",
            parsed_struct.alias_type_name,
            i + 1
        );
    }
    let _ = writeln!(file, "\tSDNA_TYPE_MAX = {},", 1 + parsed_structs.len());
    let _ = writeln!(file, "}};");
    let _ = writeln!(file);
}

/// Write `dna_struct_ids.cc` for `sdna_struct_id_get<T>()`.
pub fn write_sdna_struct_ids(file: &mut dyn Write, parsed_structs: &[ParsedStruct]) {
    let _ = writeln!(file, "#include \"DNA_sdna_type_ids.hh\"");
    let _ = writeln!(file);
    let _ = writeln!(file, "namespace blender {{");
    let _ = writeln!(file, "namespace dna {{");
    let _ = writeln!(file);
    let _ = writeln!(
        file,
        "int sdna_struct_id_get_max() {{ return {}; }}",
        parsed_structs.len()
    );
    let _ = writeln!(file);
    let _ = writeln!(file, "}}");
    for (i, parsed_struct) in parsed_structs.iter().enumerate() {
        let name = &parsed_struct.alias_type_name;
        let _ = writeln!(file, "struct {name};");
        let _ = writeln!(
            file,
            "template<> int dna::sdna_struct_id_get<{name}>() {{ return {}; }}",
            i + 1
        );
    }
    let _ = writeln!(file);
    let _ = writeln!(file, "}}");
}

/// Write `dna_defaults.cc`, used by RNA for property defaults. Must be
/// called before substitution/renaming, since RNA binds to the actual
/// C++ structures rather than SDNA.
pub fn write_rna_defaults(
    file: &mut dyn Write,
    base_directory: &str,
    include_files: &[&str],
    parsed_structs: &[ParsedStruct],
) {
    let _ = writeln!(file, "/* Default struct member values for RNA. */");
    let _ = writeln!(file, "#define DNA_DEPRECATED_ALLOW");
    let _ = writeln!(file, "#define DNA_NO_EXTERNAL_CONSTRUCTORS");
    let _ = writeln!(file, "#include \"DNA_sdna_type_ids.hh\"");
    let _ = writeln!(file);
    for filename in include_files {
        let _ = writeln!(file, "#include \"{base_directory}{filename}\"");
    }
    let _ = writeln!(file, "namespace blender {{");
    let _ = writeln!(file);

    for parsed_struct in parsed_structs {
        let name = &parsed_struct.type_name;
        let default_var = if name == "bTheme" {
            // Exception: bTheme defaults are auto-generated elsewhere.
            let _ = writeln!(file, "extern \"C\" const bTheme U_theme_default;");
            "U_theme_default".to_owned()
        } else {
            let _ = writeln!(file, "static const {name} DNA_DEFAULT_{name} = {{}};");
            format!("DNA_DEFAULT_{name}")
        };
        let _ = writeln!(file, "static const void *const member_defaults_{name}[] = {{");
        for parsed_member in &parsed_struct.members {
            let bare_id = dna_member_id_string_ref(&parsed_member.member_name);
            let _ = writeln!(file, "  &{default_var}.{bare_id},");
        }
        let _ = writeln!(file, "}};");
    }

    let _ = writeln!(file);
    let _ = writeln!(file, "extern const void *const *const DNA_member_default_table[] = {{");
    for parsed_struct in parsed_structs {
        let _ = writeln!(file, "  member_defaults_{},", parsed_struct.type_name);
    }
    let _ = writeln!(file, "}};");
    let _ = writeln!(file);
    let _ = writeln!(file, "}}  // namespace blender");
}

/// Write `dna_verify.cc`: static asserts that computed sizes/offsets
/// match the real C++ structs.
pub fn write_sdna_verify(
    file: &mut dyn Write,
    table: &TypeTable,
    parsed_structs: &[ParsedStruct],
    base_directory: &str,
    include_files: &[&str],
) {
    let _ = writeln!(file, "/* Verify struct sizes and member offsets are as expected by DNA. */");
    let _ = writeln!(file, "#include \"BLI_assert.hh\"");
    let _ = writeln!(file);
    let _ = writeln!(file, "#define DNA_DEPRECATED_ALLOW");
    let _ = writeln!(file, "#define assert_line_ assert_line_DNA_");
    for filename in include_files {
        let _ = writeln!(file, "#include \"{base_directory}{filename}\"");
    }
    let _ = writeln!(file, "#undef assert_line_");
    let _ = writeln!(file);
    let _ = writeln!(file, "using namespace blender;");
    let _ = writeln!(file);

    for parsed_struct in parsed_structs {
        let mut offset = 0;
        for parsed_member in &parsed_struct.members {
            let member_type = table.lookup(&parsed_member.type_name);
            let alias_id = dna_member_id_string_ref(&parsed_member.alias_member_name);
            let _ = writeln!(
                file,
                "BLI_STATIC_ASSERT(offsetof(struct {}, {}) == {}, \"DNA member offset verify\");",
                parsed_struct.alias_type_name, alias_id, offset
            );
            offset += member_size_native(member_type, parsed_member);
        }
        let struct_info = table.lookup(&parsed_struct.type_name);
        let _ = writeln!(
            file,
            "BLI_STATIC_ASSERT(sizeof(struct {}) == {}, \"DNA struct size verify\");",
            parsed_struct.alias_type_name, struct_info.size_native
        );
        let _ = writeln!(file);
    }
}

// ---------------------------------------------------------------------
// Renaming.
// ---------------------------------------------------------------------

/// Existing renames that reuse the old name of another struct/member.
/// Do not add to these. Struct renames use an empty member name.
pub fn rename_collisions_known() -> HashSet<(String, String)> {
    [
        // Area-light power was re-scaled; the old value is still
        // written for forward compatibility.
        ("Light".to_owned(), "energy".to_owned()),
        // VSE refactor: `Sequence` -> `Strip`, `Strip` -> `StripData`.
        ("Strip".to_owned(), String::new()),
    ]
    .into_iter()
    .collect()
}

/// Apply struct/member renames, rewriting alias (source) names to
/// static (blend-file) names and checking for collisions.
pub fn apply_renames(parsed_structs: &mut [ParsedStruct]) -> bool {
    apply_renames_with_maps(parsed_structs, &dna_rename_maps_alias_to_static())
}

pub fn apply_renames_with_maps(
    parsed_structs: &mut [ParsedStruct],
    rename_maps: &DnaRenameMaps,
) -> bool {
    let mut collisions_known = rename_collisions_known();
    let mut success = true;
    let mut struct_names: HashSet<String> = HashSet::new();

    for parsed_struct in parsed_structs.iter_mut() {
        parsed_struct.alias_type_name = parsed_struct.type_name.clone();
        if let Some(static_name) = rename_maps.types.get(&parsed_struct.type_name) {
            parsed_struct.type_name = static_name.clone();
        }
        struct_names.insert(parsed_struct.type_name.clone());

        let mut member_names: HashSet<String> = HashSet::new();
        let mut members_renamed: Vec<usize> = Vec::new();

        for (member_index, parsed_member) in parsed_struct.members.iter_mut().enumerate() {
            parsed_member.alias_member_name = parsed_member.member_name.clone();
            if let Some(static_type) = rename_maps.types.get(&parsed_member.type_name) {
                parsed_member.type_name = static_type.clone();
            }
            let stripped = dna_member_id_string_ref(&parsed_member.member_name).to_owned();
            let key = (parsed_struct.type_name.clone(), stripped.clone());
            if let Some(member_static) = rename_maps.members.get(&key) {
                let prefix_len = parsed_member.member_name.find(&stripped).unwrap_or(0);
                parsed_member.member_name.replace_range(
                    prefix_len..prefix_len + stripped.len(),
                    member_static,
                );
                members_renamed.push(member_index);
            }
            let stripped = dna_member_id_string_ref(&parsed_member.member_name).to_owned();
            if !member_names.insert(stripped.clone()) {
                eprintln!(
                    "Error: duplicate name found '{}.{}', likely cause is 'dna_rename_defs.h'",
                    parsed_struct.alias_type_name, stripped
                );
                return false;
            }
        }

        // Renaming to the blend-file name of another member swaps
        // which data the name refers to.
        for &member_index in &members_renamed {
            let alias =
                dna_member_id_string_ref(&parsed_struct.members[member_index].alias_member_name)
                    .to_owned();
            if !member_names.contains(&alias) {
                continue;
            }
            if collisions_known.remove(&(parsed_struct.alias_type_name.clone(), alias.clone())) {
                continue;
            }
            let other_alias = parsed_struct
                .members
                .iter()
                .find(|m| dna_member_id_string_ref(&m.member_name) == alias)
                .map(|m| dna_member_id_string_ref(&m.alias_member_name).to_owned())
                .unwrap_or_default();
            eprintln!(
                "Error: rename to '{}.{}' collides with the blend-file name of '{}.{}', see 'dna_rename_defs.h'",
                parsed_struct.alias_type_name, alias, parsed_struct.alias_type_name, other_alias
            );
            success = false;
        }
    }

    // The same check for struct names.
    for parsed_struct in parsed_structs.iter() {
        if parsed_struct.alias_type_name == parsed_struct.type_name {
            continue;
        }
        if !struct_names.contains(&parsed_struct.alias_type_name) {
            continue;
        }
        if collisions_known.remove(&(parsed_struct.alias_type_name.clone(), String::new())) {
            continue;
        }
        let other_alias = parsed_structs
            .iter()
            .find(|s| s.type_name == parsed_struct.alias_type_name)
            .map(|s| s.alias_type_name.clone())
            .unwrap_or_default();
        eprintln!(
            "Error: rename to '{}' collides with the blend-file name of '{}', see 'dna_rename_defs.h'",
            parsed_struct.alias_type_name, other_alias
        );
        success = false;
    }

    // Known collisions that no longer occur must be removed; skip
    // structs that were not parsed (test DNA generation).
    for (struct_name, member_name) in &collisions_known {
        let static_name = rename_maps
            .types
            .get(struct_name)
            .cloned()
            .unwrap_or_else(|| struct_name.clone());
        if !struct_names.contains(&static_name) {
            continue;
        }
        let separator = if member_name.is_empty() { "" } else { "." };
        eprintln!(
            "Error: known rename collision '{struct_name}{separator}{member_name}' not found, remove it from 'rename_collisions_known'"
        );
        success = false;
    }
    success
}

// ---------------------------------------------------------------------
// Make DNA pipeline and CLI.
// ---------------------------------------------------------------------

/// Output sinks for the five generated files, in CLI order.
pub struct MakeStructDnaOutputs<'a> {
    pub dna: &'a mut dyn Write,
    pub offsets: &'a mut dyn Write,
    pub verify: &'a mut dyn Write,
    pub ids: &'a mut dyn Write,
    pub defaults: &'a mut dyn Write,
}

/// Generate the SDNA blob and auxiliary files from parsed headers.
/// Upstream this first parses the headers itself; here the caller
/// supplies the parse result (see STATUS).
pub fn make_struct_dna(
    base_directory: &str,
    include_files: &[&str],
    mut parsed_structs: Vec<ParsedStruct>,
    parsed_enums: Vec<ParsedEnum>,
    outputs: &mut MakeStructDnaOutputs<'_>,
) -> bool {
    if DEBUG_SDNA.load(Ordering::Relaxed) > 0 {
        println!(
            "Running makesdna at debug level {}",
            DEBUG_SDNA.load(Ordering::Relaxed)
        );
    }

    // RNA defaults bind to the C++ structures, before any
    // substitution or renaming.
    write_rna_defaults(
        outputs.defaults,
        base_directory,
        include_files,
        &parsed_structs,
    );

    if !substitute_cpp_types(&mut parsed_structs, &parsed_enums) {
        return false;
    }
    if !apply_renames(&mut parsed_structs) {
        return false;
    }

    let mut table = build_type_table(&parsed_structs);
    if compute_type_size_and_alignment(&mut table, &parsed_structs) {
        return false;
    }

    debug_printf(0, format_args!("Writing file ... "));
    {
        let mut writer = DnaWriter::new(outputs.dna);
        write_sdna_blob(&mut writer, &table, &parsed_structs);
    }
    write_sdna_type_offsets(outputs.offsets, &parsed_structs);
    write_sdna_struct_ids(outputs.ids, &parsed_structs);
    write_sdna_verify(
        outputs.verify,
        &table,
        &parsed_structs,
        base_directory,
        include_files,
    );
    debug_printf(0, format_args!("done.\n"));
    true
}

fn make_bad_file(filename: &str, line: u32) {
    if let Ok(mut file) = std::fs::File::create(filename) {
        let _ = writeln!(
            file,
            "#error \"Error! can't make correct DNA.c file from {}:{}, check alignment.\"",
            ORIGINAL_PATH, line
        );
    }
}

pub fn print_usage(argv0: &str) {
    println!(
        "Usage: {argv0} [--prefix <dna_prexix>] [--include-file <file>, ...] \
         dna.cc dna_type_offsets.h dna_verify.cc dna_struct_ids.cc dna_defaults.cc \
         [base directory]"
    );
}

/// Parsed command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliArgs {
    pub dna_prefix: String,
    pub include_files: Vec<String>,
    /// Five output paths, in CLI order.
    pub outputs: [String; 5],
    pub base_directory: String,
}

/// Parse `argv` (including argv0). `Err(code)` is the process exit
/// code upstream would return after printing usage/a message. Note
/// upstream returns 0 for a wrong positional-argument count.
pub fn parse_cli_args(argv: &[String]) -> Result<CliArgs, i32> {
    if argv.len() < 6 {
        print_usage(&argv[0]);
        return Err(1);
    }
    let mut dna_prefix = DEFAULT_DNA_PREFIX.to_owned();
    let mut include_files: Vec<String> = Vec::new();
    let mut arg_index = 1usize;
    while arg_index < argv.len() {
        if argv[arg_index] == "--prefix" {
            arg_index += 1;
            if arg_index >= argv.len() {
                println!("Missing argument for --prefix");
                print_usage(&argv[0]);
                return Err(1);
            }
            dna_prefix = argv[arg_index].clone();
            arg_index += 1;
        }
        if arg_index < argv.len() && argv[arg_index] == "--include-file" {
            arg_index += 1;
            if arg_index >= argv.len() {
                println!("Missing argument for --include-file");
                print_usage(&argv[0]);
                return Err(1);
            }
            include_files.push(argv[arg_index].clone());
            arg_index += 1;
            continue;
        }
        break;
    }

    let num_arguments = argv.len() - arg_index;
    if num_arguments != 5 && num_arguments != 6 {
        print_usage(&argv[0]);
        return Err(0);
    }
    let outputs = [
        argv[arg_index].clone(),
        argv[arg_index + 1].clone(),
        argv[arg_index + 2].clone(),
        argv[arg_index + 3].clone(),
        argv[arg_index + 4].clone(),
    ];
    let base_directory = if num_arguments == 6 {
        argv[arg_index + 5].clone()
    } else {
        BASE_HEADER.to_owned()
    };
    Ok(CliArgs {
        dna_prefix,
        include_files,
        outputs,
        base_directory,
    })
}

/// `main` equivalent. The caller supplies the header parse (upstream
/// `dna_parse.cc`); it receives the base directory and include files
/// (empty means the default DNA header list) and returns the parsed
/// structs/enums, or `None` on parse failure.
pub fn run_main(
    argv: &[String],
    default_include_files: &[&str],
    parse_headers: impl FnOnce(&str, &[&str]) -> Option<(Vec<ParsedStruct>, Vec<ParsedEnum>)>,
) -> i32 {
    let cli = match parse_cli_args(argv) {
        Ok(cli) => cli,
        Err(code) => return code,
    };
    let include_files: Vec<&str> = if cli.include_files.is_empty() {
        default_include_files.to_vec()
    } else {
        cli.include_files.iter().map(String::as_str).collect()
    };

    let mut files: Vec<std::fs::File> = Vec::new();
    for path in &cli.outputs {
        match std::fs::File::create(path) {
            Ok(file) => files.push(file),
            Err(_) => {
                println!("Unable to open file: {path}");
                return 1;
            }
        }
    }
    let [dna, offsets, verify, ids, defaults] = <[std::fs::File; 5]>::try_from(files).unwrap();
    let mut dna = dna;
    let mut offsets = offsets;
    let mut verify = verify;
    let mut ids = ids;
    let mut defaults = defaults;

    // The generated `DNAstr` buffer must be 4-byte aligned for the
    // reader, hence the alignment attribute on GNU compilers.
    let force_align_4 = if cfg!(target_env = "gnu") || cfg!(unix) {
        " __attribute__((aligned(4))) "
    } else {
        " "
    };
    let _ = writeln!(dna, "extern const unsigned char {}DNAstr[];", cli.dna_prefix);
    let _ = writeln!(
        dna,
        "const unsigned char{force_align_4}{}DNAstr[] = {{",
        cli.dna_prefix
    );

    let parsed = parse_headers(&cli.base_directory, &include_files);
    let success = match parsed {
        Some((structs, enums)) => {
            let mut outputs = MakeStructDnaOutputs {
                dna: &mut dna,
                offsets: &mut offsets,
                verify: &mut verify,
                ids: &mut ids,
                defaults: &mut defaults,
            };
            make_struct_dna(
                &cli.base_directory,
                &include_files,
                structs,
                enums,
                &mut outputs,
            )
        }
        None => false,
    };

    if !success {
        drop(dna);
        // Upstream writes the bad file over argv[1], whatever it is.
        make_bad_file(&argv[1], line!());
        return 1;
    }
    let _ = writeln!(dna, "}};");
    let _ = writeln!(dna, "extern const int {}DNAlen;", cli.dna_prefix);
    let _ = writeln!(
        dna,
        "const int {}DNAlen = sizeof({}DNAstr);",
        cli.dna_prefix, cli.dna_prefix
    );
    0
}

/// Runtime stand-in for upstream's compile-time rename sanity check
/// (`sizeof(new)` / `offsetof(new_struct, new)` over every rename):
/// returns rename targets missing from the parsed structs. Only
/// meaningful when the full DNA header set was parsed.
pub fn dna_rename_defs_ensure(parsed_structs: &[ParsedStruct]) -> Vec<String> {
    let mut missing = Vec::new();
    for rename in STRUCT_RENAMES {
        if !parsed_structs.iter().any(|s| s.type_name == rename.new_name) {
            missing.push(rename.new_name.to_owned());
        }
    }
    for rename in MEMBER_RENAMES {
        let found = parsed_structs
            .iter()
            .find(|s| s.type_name == rename.new_struct_name)
            .is_some_and(|s| {
                s.members
                    .iter()
                    .any(|m| dna_member_id_string_ref(&m.member_name) == rename.new_name)
            });
        if !found {
            missing.push(format!("{}.{}", rename.new_struct_name, rename.new_name));
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(type_name: &str, member_name: &str) -> ParsedMember {
        ParsedMember {
            type_name: type_name.to_owned(),
            member_name: member_name.to_owned(),
            alias_member_name: String::new(),
            alignment: 0,
        }
    }

    fn list_base_and_test_struct() -> Vec<ParsedStruct> {
        vec![
            ParsedStruct {
                type_name: "ListBase".to_owned(),
                alias_type_name: String::new(),
                members: vec![member("void", "*first_"), member("void", "*last_")],
            },
            ParsedStruct {
                type_name: "TestStruct".to_owned(),
                alias_type_name: String::new(),
                members: vec![
                    member("void", "*next"),
                    member("void", "*prev"),
                    member("char", "name[258]"),
                    member("short", "flag"),
                    member("int", "_pad1"),
                    member("ListBase", "some_list"),
                    member("int", "tag"),
                    member("int", "_pad2"),
                ],
            },
        ]
    }

    #[test]
    fn builtin_table_indices() {
        assert_eq!(BUILTIN_SDNA_TYPES.len(), 13);
        for builtin in BUILTIN_SDNA_TYPES {
            assert_eq!(builtin.type_index as usize, BUILTIN_SDNA_TYPES.iter().position(|b| b.name == builtin.name).unwrap());
        }
        assert_eq!(SDNA_TYPE_RAW_DATA, 13);
    }

    #[test]
    fn type_table_and_sizes() {
        let mut structs = list_base_and_test_struct();
        assert!(apply_renames(&mut structs));
        // ListBase members are stored under their static names.
        assert_eq!(structs[0].members[0].member_name, "*first");
        assert_eq!(structs[0].members[0].alias_member_name, "*first_");

        let mut table = build_type_table(&structs);
        assert_eq!(table.lookup_index("char"), 0);
        assert_eq!(table.lookup_index("raw_data"), 13);
        assert!(!compute_type_size_and_alignment(&mut table, &structs));
        if std::mem::size_of::<*const u8>() == 8 {
            assert_eq!(table.lookup("ListBase").size_native, 16);
            assert_eq!(table.lookup("ListBase").size_32, 8);
            assert_eq!(table.lookup("TestStruct").size_native, 304);
        }
    }

    #[test]
    fn blob_starts_with_sdna_magic_as_decimals() {
        let mut structs = list_base_and_test_struct();
        assert!(apply_renames(&mut structs));
        let mut table = build_type_table(&structs);
        assert!(!compute_type_size_and_alignment(&mut table, &structs));
        let mut out: Vec<u8> = Vec::new();
        {
            let mut writer = DnaWriter::new(&mut out);
            write_sdna_blob(&mut writer, &table, &structs);
        }
        let text = String::from_utf8(out).unwrap();
        // 'S','D','N','A' as signed decimal byte values.
        assert!(text.starts_with("83, 68, 78, 65, "), "{text}");
        // 'N','A','M','E' follows.
        assert!(text.contains("78, 65, 77, 69, "));
    }

    #[test]
    fn renames_rewrite_struct_and_member_names() {
        let mut structs = vec![ParsedStruct {
            type_name: "Light".to_owned(),
            alias_type_name: String::new(),
            members: vec![member("float", "energy"), member("float", "energy_deprecated")],
        }];
        // Source names: `energy` is the new field (stored as
        // `energy_new`... upstream maps alias `energy` from static
        // `energy_new`, and alias `energy_deprecated` from `energy`).
        structs[0].members[0].member_name = "energy".to_owned();
        assert!(apply_renames(&mut structs));
        assert_eq!(structs[0].type_name, "Lamp");
        assert_eq!(structs[0].alias_type_name, "Light");
        assert_eq!(structs[0].members[0].member_name, "energy_new");
        assert_eq!(structs[0].members[1].member_name, "energy");
    }

    #[test]
    fn cli_parsing() {
        let argv: Vec<String> = [
            "makesdna", "--prefix", "test_", "--include-file", "dna_test.h", "a.cc", "b.h",
            "c.cc", "d.cc", "e.cc", "base/",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let cli = parse_cli_args(&argv).unwrap();
        assert_eq!(cli.dna_prefix, "test_");
        assert_eq!(cli.include_files, ["dna_test.h"]);
        assert_eq!(cli.outputs[0], "a.cc");
        assert_eq!(cli.base_directory, "base/");

        let short: Vec<String> = ["makesdna", "a.cc"].iter().map(|s| s.to_string()).collect();
        assert_eq!(parse_cli_args(&short), Err(1));
    }

    #[test]
    fn aux_writers_mention_alias_names() {
        let mut structs = list_base_and_test_struct();
        assert!(apply_renames(&mut structs));
        let mut offsets: Vec<u8> = Vec::new();
        write_sdna_type_offsets(&mut offsets, &structs);
        let text = String::from_utf8(offsets).unwrap();
        assert!(text.contains("_SDNA_TYPE_raw_data = 0,"));
        assert!(text.contains("_SDNA_TYPE_ListBase = 1,"));
        assert!(text.contains("SDNA_TYPE_MAX = 3,"));
    }
}
