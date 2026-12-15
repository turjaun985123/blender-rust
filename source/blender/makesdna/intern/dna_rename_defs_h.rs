//! Rust port of upstream `source/blender/makesdna/intern/dna_rename_defs.h`.
//!
//! This header exists only to define blend-file storage names. It lets
//! structs and members be renamed in the C++ source without breaking
//! file compatibility: the *old* (static) name is what is written into
//! the SDNA blob, the *new* (alias) name is what current code uses.
//!
//! Rules carried over from upstream, in my own words:
//! - When renaming a member of a renamed struct, refer to the newer
//!   struct name.
//! - Entries here only affect generated `makesdna`/`makesrna` output;
//!   they do not change runtime layout.
//! - Re-renaming something is done by editing the existing entry; the
//!   intermediate name was never written to disk.
//! - A new name must not be the old name of another struct, or of
//!   another member in the same struct (`makesdna` errors, apart from
//!   a small known-collisions list).
//! - Old names are not sanity-checked anywhere else, so a typo here
//!   silently breaks backwards and forwards compatibility.
//! - Old names may also appear as strings in versioning code, which
//!   must be updated together with this table.
//! - Before editing, hash the generated `dna.cc` and compare after the
//!   edit to prove the DNA itself is unchanged.
//!
//! Upstream has no include guard on purpose: the file is included
//! several times with different macro definitions. Here the two macro
//! kinds become two constant tables, in upstream (sorted) order. The
//! trailing `wmWindow.global_areas` entry is kept last, as upstream,
//! because old versions crash on a non-null `global_areas`.

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_rename_defs.h";
pub const ORIGINAL_LINES: usize = 336;
pub const STATUS: &str = "written";

/// `DNA_STRUCT_RENAME(old, new)`: stored struct name -> current name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructRename {
    pub old_name: &'static str,
    pub new_name: &'static str,
}

/// `DNA_STRUCT_RENAME_MEMBER(new_struct, old, new)`: the struct is named
/// by its current (alias) name; member stored name -> current name.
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

/// Current (alias) struct name for a stored (static) name, if renamed.
pub fn struct_alias_from_static(old_name: &str) -> Option<&'static str> {
    STRUCT_RENAMES
        .iter()
        .find(|rename| rename.old_name == old_name)
        .map(|rename| rename.new_name)
}

/// Stored (static) struct name for a current (alias) name, if renamed.
pub fn struct_static_from_alias(new_name: &str) -> Option<&'static str> {
    STRUCT_RENAMES
        .iter()
        .find(|rename| rename.new_name == new_name)
        .map(|rename| rename.old_name)
}

/// Current member name for `(alias struct name, stored member name)`.
pub fn member_alias_from_static(new_struct_name: &str, old_name: &str) -> Option<&'static str> {
    MEMBER_RENAMES
        .iter()
        .find(|rename| rename.new_struct_name == new_struct_name && rename.old_name == old_name)
        .map(|rename| rename.new_name)
}

/// Stored member name for `(alias struct name, current member name)`.
pub fn member_static_from_alias(new_struct_name: &str, new_name: &str) -> Option<&'static str> {
    MEMBER_RENAMES
        .iter()
        .find(|rename| rename.new_struct_name == new_struct_name && rename.new_name == new_name)
        .map(|rename| rename.old_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_sizes_match_upstream() {
        assert_eq!(STRUCT_RENAMES.len(), 12);
        assert_eq!(MEMBER_RENAMES.len(), 268);
    }

    #[test]
    fn known_renames_round_trip() {
        assert_eq!(struct_alias_from_static("Lamp"), Some("Light"));
        assert_eq!(struct_static_from_alias("Light"), Some("Lamp"));
        // The Strip/StripData/Sequence chain behind the known collision.
        assert_eq!(struct_static_from_alias("Strip"), Some("Sequence"));
        assert_eq!(struct_static_from_alias("StripData"), Some("Strip"));
        assert_eq!(member_static_from_alias("Mesh", "verts_num"), Some("totvert"));
        assert_eq!(member_alias_from_static("Mesh", "totvert"), Some("verts_num"));
        assert_eq!(member_static_from_alias("ListBase", "first_"), Some("first"));
        assert_eq!(struct_alias_from_static("Mesh"), None);
    }

    #[test]
    fn trailing_window_entry_is_last() {
        let last = MEMBER_RENAMES[MEMBER_RENAMES.len() - 1];
        assert_eq!(last.new_struct_name, "wmWindow");
        assert_eq!(last.old_name, "global_area_map");
        assert_eq!(last.new_name, "global_areas");
    }
}
