//! Rust port of upstream `source/blender/makesdna/intern/dna_utils.cc`.
//!
//! Utilities shared by the stand-alone `makesdna` tool and Blender:
//! member-name parsing/manipulation, rename-map construction from
//! `dna_rename_defs.h`, the legacy struct-name hack, and the internal
//! byte-copy helpers. Self-contained: neighbour types and the rename
//! tables are duplicated locally.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_utils.cc";
pub const ORIGINAL_LINES: usize = 286;
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------
// Neighbour types (duplicated from dna_utils.h / dna_rename_defs.h).
// ---------------------------------------------------------------------

/// Owning arena for renamed strings; handles are indices into it.
#[derive(Clone, Debug, Default)]
pub struct MemArena {
    strings: Vec<String>,
}

impl MemArena {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn alloc_string(&mut self, value: String) -> usize {
        self.strings.push(value);
        self.strings.len() - 1
    }
    pub fn get(&self, handle: usize) -> Option<&str> {
        self.strings.get(handle).map(String::as_str)
    }
}

/// Rename maps: "static" is the stored blend-file name, "alias" is the
/// current source name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DnaRenameMaps {
    pub types: HashMap<String, String>,
    /// Key is `(static struct name, member name)`.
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

// ---------------------------------------------------------------------
// Struct member evaluation.
// ---------------------------------------------------------------------

/// Parse trailing `[n1][n2]...`: total element count `n1 * n2 * ...`,
/// or 1 if the member is not an array. Faithful to upstream, digits
/// anywhere accumulate into the current bracket group.
pub fn dna_member_array_num(member_full: &str) -> i32 {
    let mut result: i32 = 1;
    let mut current: i32 = 0;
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

// ---------------------------------------------------------------------
// Struct member manipulation.
// ---------------------------------------------------------------------

fn is_identifier(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Start offset of the member id within the full member definition.
/// Invalid names such as a bare `*` (written by very old versions)
/// yield an empty id instead of crashing.
pub fn dna_member_id_offset_start(member_full: &str) -> u32 {
    let bytes = member_full.as_bytes();
    let mut offset = 0usize;
    while offset < bytes.len() && !is_identifier(bytes[offset]) {
        offset += 1;
    }
    offset as u32
}

fn dna_member_id_length(member_full_trimmed: &str) -> u32 {
    let bytes = member_full_trimmed.as_bytes();
    let mut offset = 0usize;
    while offset < bytes.len() && is_identifier(bytes[offset]) {
        offset += 1;
    }
    offset as u32
}

/// The bare member identifier portion of `member_full`.
pub fn dna_member_id_string_ref(member_full: &str) -> &str {
    let id_start = dna_member_id_offset_start(member_full) as usize;
    let rest = &member_full[id_start..];
    &rest[..dna_member_id_length(rest) as usize]
}

/// Whether `member_id` matches the id of `member_full` (so `var`
/// matches `*var[3]` but not `variable`). On success returns the
/// offset of the match inside `member_full`.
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

/// Rename a member id inside its full definition, preserving prefix and
/// suffix. The result is allocated from `mem_arena`; the returned
/// handle indexes into it. `member_full_src_offset_len` must be the
/// offset of the source id.
pub fn dna_member_id_rename(
    mem_arena: &mut MemArena,
    member_id_src: &str,
    member_id_dst: &str,
    member_full_src: &str,
    member_full_src_offset_len: u32,
) -> usize {
    debug_assert_eq!(
        dna_member_id_offset_start(member_full_src),
        member_full_src_offset_len
    );
    let offset = member_full_src_offset_len as usize;
    debug_assert_eq!(
        dna_member_id_length(&member_full_src[offset..]) as usize,
        member_id_src.len()
    );
    let mut renamed = String::with_capacity(
        member_full_src.len() - member_id_src.len() + member_id_dst.len(),
    );
    renamed.push_str(&member_full_src[..offset]);
    renamed.push_str(member_id_dst);
    renamed.push_str(&member_full_src[offset + member_id_src.len()..]);
    mem_arena.alloc_string(renamed)
}

/// Owned-string convenience wrapper around [`dna_member_id_rename`]
/// for callers that do not keep an arena.
pub fn dna_member_id_rename_owned(
    member_id_src: &str,
    member_id_dst: &str,
    member_full_src: &str,
    member_full_src_offset_len: u32,
) -> String {
    let mut arena = MemArena::new();
    let handle = dna_member_id_rename(
        &mut arena,
        member_id_src,
        member_id_dst,
        member_full_src,
        member_full_src_offset_len,
    );
    arena.strings.swap_remove(handle)
}

// ---------------------------------------------------------------------
// Rename maps.
// ---------------------------------------------------------------------

/// Maps from current (alias) names to stored (static) names.
pub fn dna_rename_maps_alias_to_static() -> DnaRenameMaps {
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

/// Maps from stored (static) names to current (alias) names.
pub fn dna_rename_maps_static_to_alias() -> DnaRenameMaps {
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

// ---------------------------------------------------------------------
// Struct name legacy hack. Compatibility only: never add new entries.
// The renaming is incomplete on purpose; fixing it properly would
// break forward compatibility of stored files.
// ---------------------------------------------------------------------

/// Current name -> stored name for the few legacy cases.
pub fn dna_struct_rename_legacy_hack_static_from_alias(name: &str) -> &str {
    match name {
        // Replaced the old IrisGL screen struct.
        "bScreen" => "Screen",
        // Groups became collections in 2.8.
        "Collection" => "Group",
        "CollectionObject" => "GroupObject",
        _ => name,
    }
}

/// Stored name -> current name for the few legacy cases.
pub fn dna_struct_rename_legacy_hack_alias_from_static(name: &str) -> &str {
    match name {
        "Screen" => "bScreen",
        "Group" => "Collection",
        "GroupObject" => "CollectionObject",
        _ => name,
    }
}

// ---------------------------------------------------------------------
// Internal helpers for C++ callers (safe slice versions here).
// ---------------------------------------------------------------------

/// Copy `src` into the start of `dst` (upstream: raw `memcpy`).
pub fn dna_internal_memcpy(dst: &mut [u8], src: &[u8]) {
    dst[..src.len()].copy_from_slice(src);
}

/// Zero `dst` (upstream: raw `memset`).
pub fn dna_internal_memzero(dst: &mut [u8]) {
    dst.fill(0);
}

/// Swap the contents of two equal-length buffers (upstream uses a
/// stack temporary via `alloca`).
pub fn dna_internal_swap(a: &mut [u8], b: &mut [u8]) {
    debug_assert_eq!(a.len(), b.len());
    a.swap_with_slice(b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_num_counts_elements() {
        assert_eq!(dna_member_array_num("var"), 1);
        assert_eq!(dna_member_array_num("*var"), 1);
        assert_eq!(dna_member_array_num("name[258]"), 258);
        assert_eq!(dna_member_array_num("mat[4][4]"), 16);
        assert_eq!(dna_member_array_num("(*func)()"), 1);
    }

    #[test]
    fn member_id_extraction_and_match() {
        assert_eq!(dna_member_id_offset_start("*var[3]"), 1);
        assert_eq!(dna_member_id_offset_start("(*func)()"), 2);
        assert_eq!(dna_member_id_offset_start("*"), 1);
        assert_eq!(dna_member_id_string_ref("*var[3]"), "var");
        assert_eq!(dna_member_id_string_ref("name[64]"), "name");
        assert_eq!(dna_member_id_match("var", "*var[3]"), Some(1));
        assert_eq!(dna_member_id_match("var", "variable"), None);
        assert_eq!(dna_member_id_match("var", "var"), Some(0));
    }

    #[test]
    fn member_id_rename_preserves_decorators() {
        let mut arena = MemArena::new();
        let handle = dna_member_id_rename(&mut arena, "totvert", "verts_num", "totvert", 0);
        assert_eq!(arena.get(handle), Some("verts_num"));
        assert_eq!(
            dna_member_id_rename_owned("first", "first_", "*first", 1),
            "*first_"
        );
        assert_eq!(
            dna_member_id_rename_owned("name", "filepath", "name[1024]", 0),
            "filepath[1024]"
        );
    }

    #[test]
    fn rename_maps_both_directions() {
        let alias_to_static = dna_rename_maps_alias_to_static();
        assert_eq!(
            alias_to_static.types.get("Light").map(String::as_str),
            Some("Lamp")
        );
        assert_eq!(
            alias_to_static
                .members
                .get(&("Mesh".to_owned(), "verts_num".to_owned()))
                .map(String::as_str),
            Some("totvert")
        );
        // Member of a renamed struct keys by the static struct name:
        // Strip (alias) is stored as Sequence, its `data` member as `strip`.
        assert_eq!(
            alias_to_static
                .members
                .get(&("Sequence".to_owned(), "data".to_owned()))
                .map(String::as_str),
            Some("strip")
        );

        let static_to_alias = dna_rename_maps_static_to_alias();
        assert_eq!(
            static_to_alias.types.get("Lamp").map(String::as_str),
            Some("Light")
        );
        assert_eq!(
            static_to_alias
                .members
                .get(&("Sequence".to_owned(), "strip".to_owned()))
                .map(String::as_str),
            Some("data")
        );
    }

    #[test]
    fn legacy_hack_round_trips() {
        for (alias, static_name) in [
            ("bScreen", "Screen"),
            ("Collection", "Group"),
            ("CollectionObject", "GroupObject"),
        ] {
            assert_eq!(
                dna_struct_rename_legacy_hack_static_from_alias(alias),
                static_name
            );
            assert_eq!(
                dna_struct_rename_legacy_hack_alias_from_static(static_name),
                alias
            );
        }
        assert_eq!(dna_struct_rename_legacy_hack_static_from_alias("Mesh"), "Mesh");
    }

    #[test]
    fn internal_byte_helpers() {
        let mut dst = [0u8; 4];
        dna_internal_memcpy(&mut dst, &[1, 2, 3]);
        assert_eq!(dst, [1, 2, 3, 0]);
        dna_internal_memzero(&mut dst);
        assert_eq!(dst, [0; 4]);
        let mut a = [1u8, 2];
        let mut b = [3u8, 4];
        dna_internal_swap(&mut a, &mut b);
        assert_eq!(a, [3, 4]);
        assert_eq!(b, [1, 2]);
    }
}
