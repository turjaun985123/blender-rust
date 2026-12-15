//! Rust conversion of `source/blender/editors/object/object_intern.hh`
//! (upstream commit 7d892b4e): internal declarations for the object editor
//! — every operator registration function, grouped by defining file, plus
//! the hook-add-mode enum and modifier-edit helper declarations.
//! This is a declaration header upstream, so the conversion is the full
//! declaration table with lookup helpers; definitions live in their files.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_intern.hh";
pub const ORIGINAL_LINES: u32 = 395;
pub const STATUS: &str = "written";

/// Forward-declared types in the header.
pub const FORWARD_DECLARATIONS: &[&str] = &[
    "bContext", "ModifierData", "Object", "StructRNA", "wmKeyConfig",
    "wmOperator", "wmOperatorType",
];

/// eObject_Hook_Add_Mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectHookAddMode {
    NewObject = 1,
    SelectedObject = 2,
    SelectedObjectBone = 3,
}
impl ObjectHookAddMode {
    pub fn from_value(value: i32) -> Option<Self> {
        match value { 1 => Some(Self::NewObject), 2 => Some(Self::SelectedObject),
                       3 => Some(Self::SelectedObjectBone), _ => None }
    }
}

/// One internal declaration: symbol and the file that defines it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decl {
    pub source_file: &'static str,
    pub symbol: &'static str,
}
impl Decl {
    /// Operator idname for `*_OT_*` registration functions.
    pub fn is_operator(&self) -> bool { self.symbol.contains("_OT_") }
}

pub const DECLARATIONS: &[Decl] = &[
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_location_clear" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_rotation_clear" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_scale_clear" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_origin_clear" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_visual_transform_apply" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_transform_apply" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_parent_inverse_apply" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_transform_axis_target" },
    Decl { source_file: "object_transform.cc", symbol: "object_transform_axis_target_modal_keymap" },
    Decl { source_file: "object_transform.cc", symbol: "OBJECT_OT_origin_set" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_parent_set" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_parent_no_inverse_set" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_parent_clear" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_vertex_parent_set" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_track_set" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_track_clear" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_make_local" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_make_single_user" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_make_links_scene" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_make_links_data" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_make_override_library" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_reset_override_library" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_clear_override_library" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_drop_named_material" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_drop_geometry_nodes" },
    Decl { source_file: "object_relations.cc", symbol: "OBJECT_OT_unlink_data" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_hide_view_set" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_hide_view_clear" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_hide_collection" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_mode_set" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_mode_set_with_submode" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_editmode_toggle" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_posemode_toggle" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_shade_smooth" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_shade_smooth_by_angle" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_shade_auto_smooth" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_shade_flat" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_paths_calculate" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_paths_update" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_paths_clear" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_paths_update_visible" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_forcefield_toggle" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_move_to_collection" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_link_to_collection" },
    Decl { source_file: "object_edit.cc", symbol: "move_to_collection_menu_register" },
    Decl { source_file: "object_edit.cc", symbol: "link_to_collection_menu_register" },
    Decl { source_file: "object_edit.cc", symbol: "OBJECT_OT_transfer_mode" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_all" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_random" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_by_type" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_linked" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_grouped" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_mirror" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_more" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_less" },
    Decl { source_file: "object_select.cc", symbol: "OBJECT_OT_select_same_collection" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_lattice_add_to_selected" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_add_named" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_transform_to_mouse" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_metaball_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_text_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_armature_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_empty_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_lightprobe_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_empty_image_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_grease_pencil_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_light_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_effector_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_camera_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_speaker_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_curves_random_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_curves_empty_hair_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_pointcloud_random_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_collection_instance_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_collection_external_asset_drop" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_data_instance_add" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_duplicates_make_real" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_duplicate" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_delete" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_join" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_join_shapes" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_update_shapes" },
    Decl { source_file: "object_add.cc", symbol: "OBJECT_OT_convert" },
    Decl { source_file: "object_volume.cc", symbol: "OBJECT_OT_volume_add" },
    Decl { source_file: "object_volume.cc", symbol: "OBJECT_OT_volume_import" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_add_selob" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_add_newob" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_remove" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_select" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_assign" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_reset" },
    Decl { source_file: "object_hook.cc", symbol: "OBJECT_OT_hook_recenter" },
    Decl { source_file: "object_collection.cc", symbol: "COLLECTION_OT_create" },
    Decl { source_file: "object_collection.cc", symbol: "COLLECTION_OT_objects_remove_all" },
    Decl { source_file: "object_collection.cc", symbol: "COLLECTION_OT_objects_remove" },
    Decl { source_file: "object_collection.cc", symbol: "COLLECTION_OT_objects_add_active" },
    Decl { source_file: "object_collection.cc", symbol: "COLLECTION_OT_objects_remove_active" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_receiver_collection_new" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_receivers_select" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_receivers_link" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_blocker_collection_new" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_blockers_select" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_blockers_link" },
    Decl { source_file: "object_light_linking_ops.cc", symbol: "OBJECT_OT_light_linking_unlink_from_collection" },
    Decl { source_file: "object_camera.cc", symbol: "OBJECT_OT_camera_custom_update" },
    Decl { source_file: "object_modifier.cc", symbol: "edit_modifier_poll_generic" },
    Decl { source_file: "object_modifier.cc", symbol: "edit_modifier_invoke_properties" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_add" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_remove" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifiers_clear" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_move_up" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_move_down" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_move_to_index" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_apply" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_apply_as_shapekey" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_convert" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_copy" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_copy_to_selected" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifiers_copy_to_selected" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_modifier_set_active" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_subdivide" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_reshape" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_higher_levels_delete" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_base_apply" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_unsubdivide" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_rebuild_subdiv" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_external_save" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_multires_external_pack" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_correctivesmooth_bind" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_meshdeform_bind" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_explode_refresh" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_ocean_bake" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_skin_root_mark" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_skin_loose_mark_clear" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_skin_radii_equalize" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_skin_armature_create" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_laplaciandeform_bind" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_surfacedeform_bind" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_geometry_nodes_input_attribute_toggle" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_geometry_node_tree_copy_assign" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_dash_modifier_segment_add" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_dash_modifier_segment_remove" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_dash_modifier_segment_move" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_time_modifier_segment_add" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_time_modifier_segment_remove" },
    Decl { source_file: "object_modifier.cc", symbol: "OBJECT_OT_grease_pencil_time_modifier_segment_move" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_add" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_copy" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_remove" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_move_up" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_move_down" },
    Decl { source_file: "object_shader_fx.cc", symbol: "OBJECT_OT_shaderfx_move_to_index" },
    Decl { source_file: "object_constraint.cc", symbol: "OBJECT_OT_constraint_add" },
    Decl { source_file: "object_constraint.cc", symbol: "OBJECT_OT_constraint_add_with_targets" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_constraint_add" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_constraint_add_with_targets" },
    Decl { source_file: "object_constraint.cc", symbol: "OBJECT_OT_constraints_copy" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_constraints_copy" },
    Decl { source_file: "object_constraint.cc", symbol: "OBJECT_OT_constraints_clear" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_constraints_clear" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_ik_add" },
    Decl { source_file: "object_constraint.cc", symbol: "POSE_OT_ik_clear" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_delete" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_apply" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_copy" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_copy_to_selected" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_move_up" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_move_to_index" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_move_down" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_stretchto_reset" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_limitdistance_reset" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_childof_set_inverse" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_childof_clear_inverse" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_objectsolver_set_inverse" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_objectsolver_clear_inverse" },
    Decl { source_file: "object_constraint.cc", symbol: "CONSTRAINT_OT_followpath_path_animate" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_add" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_remove" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_assign" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_assign_new" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_remove_from" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_select" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_deselect" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_copy_to_selected" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_copy" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_normalize" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_normalize_all" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_levels" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_lock" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_invert" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_smooth" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_clean" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_quantize" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_limit_total" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_mirror" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_set_active" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_sort" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_group_move" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_weight_paste" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_weight_delete" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_weight_set_active" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_weight_normalize_active_vertex" },
    Decl { source_file: "object_vgroup.cc", symbol: "OBJECT_OT_vertex_weight_copy" },
    Decl { source_file: "object_warp.cc", symbol: "TRANSFORM_OT_vertex_warp" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_add" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_copy" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_remove" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_clear" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_retime" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_mirror" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_move" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_lock" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_make_basis" },
    Decl { source_file: "object_shapekey.cc", symbol: "OBJECT_OT_shape_key_apply_to_basis" },
    Decl { source_file: "object_collection.cc", symbol: "OBJECT_OT_collection_add" },
    Decl { source_file: "object_collection.cc", symbol: "OBJECT_OT_collection_link" },
    Decl { source_file: "object_collection.cc", symbol: "OBJECT_OT_collection_remove" },
    Decl { source_file: "object_collection.cc", symbol: "OBJECT_OT_collection_unlink" },
    Decl { source_file: "object_collection.cc", symbol: "OBJECT_OT_collection_objects_select" },
    Decl { source_file: "object_bake.cc", symbol: "OBJECT_OT_bake_image" },
    Decl { source_file: "object_bake.cc", symbol: "OBJECT_OT_bake" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_simulation_nodes_cache_calculate_to_frame" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_simulation_nodes_cache_bake" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_simulation_nodes_cache_delete" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_geometry_node_bake_single" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_geometry_node_bake_delete_single" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_geometry_node_bake_pack_single" },
    Decl { source_file: "object_bake_simulation.cc", symbol: "OBJECT_OT_geometry_node_bake_unpack_single" },
    Decl { source_file: "object_random.cc", symbol: "TRANSFORM_OT_vertex_random" },
    Decl { source_file: "object_remesh.cc", symbol: "OBJECT_OT_voxel_remesh" },
    Decl { source_file: "object_remesh.cc", symbol: "OBJECT_OT_voxel_size_edit" },
    Decl { source_file: "object_remesh.cc", symbol: "OBJECT_OT_quadriflow_remesh" },
    Decl { source_file: "object_data_transfer.cc", symbol: "OBJECT_OT_data_transfer" },
    Decl { source_file: "object_data_transfer.cc", symbol: "OBJECT_OT_datalayout_transfer" },
    Decl { source_file: "object_data_transfer.cc", symbol: "object_modifier_add_asset_register" },
    Decl { source_file: "object_data_transfer.cc", symbol: "collection_importer_register" },
    Decl { source_file: "object_data_transfer.cc", symbol: "collection_importer_macros_register" },
    Decl { source_file: "object_data_transfer.cc", symbol: "collection_exporter_register" },
    Decl { source_file: "object_data_transfer.cc", symbol: "modifier_get_edit_objects" },
    Decl { source_file: "object_data_transfer.cc", symbol: "modifier_register_use_selected_objects_prop" },
    Decl { source_file: "object_visual_geometry_to_objects.cc", symbol: "OBJECT_OT_visual_geometry_to_objects" },
];

pub fn declarations_from(source_file: &str) -> Vec<&'static Decl> {
    DECLARATIONS.iter().filter(|d| d.source_file == source_file).collect()
}
pub fn find_declaration(symbol: &str) -> Option<&'static Decl> {
    DECLARATIONS.iter().find(|d| d.symbol == symbol)
}
pub fn operator_declarations() -> Vec<&'static Decl> {
    DECLARATIONS.iter().filter(|d| d.is_operator()).collect()
}
/// Distinct defining files, in declaration order.
pub fn source_files() -> Vec<&'static str> {
    let mut files: Vec<&'static str> = Vec::new();
    for d in DECLARATIONS {
        if !files.contains(&d.source_file) { files.push(d.source_file); }
    }
    files
}

/// Modifier-edit helpers declared here (defined in object_modifier.cc):
/// poll/properties/invoke signatures as data.
pub const MODIFIER_EDIT_HELPERS: &[(&str, &str)] = &[
    ("edit_modifier_poll_generic", "bool(bContext, StructRNA, obtype_flag, is_editmode_allowed, is_liboverride_allowed)"),
    ("edit_modifier_properties", "void(wmOperatorType)"),
    ("edit_modifier_invoke_properties", "bool(bContext, wmOperator)"),
    ("edit_modifier_property_get", "ModifierData*(wmOperator, Object, type)"),
    ("modifier_get_edit_objects", "Vector<PointerRNA>(bContext, wmOperator)"),
    ("modifier_register_use_selected_objects_prop", "void(wmOperatorType)"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_is_populated_and_unique() {
        assert!(DECLARATIONS.len() > 150);
        let mut symbols: Vec<&str> = DECLARATIONS.iter().map(|d| d.symbol).collect();
        symbols.sort_unstable();
        symbols.dedup();
        assert_eq!(symbols.len(), DECLARATIONS.len());
    }
    #[test]
    fn lookup_by_file_and_symbol() {
        assert!(find_declaration("OBJECT_OT_hook_add_selob").is_some());
        assert!(!declarations_from("object_hook.cc").is_empty());
        assert!(operator_declarations().len() > 100);
        assert_eq!(ObjectHookAddMode::from_value(3), Some(ObjectHookAddMode::SelectedObjectBone));
    }
}
