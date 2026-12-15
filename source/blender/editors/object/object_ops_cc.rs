//! Object operator registration, macros and keymaps.
//! Mirrors `object_ops.cc`: `operatortypes_object` registers every
//! object/collection/constraint/vertex-group/shape-key/hook/bake/
//! light-linking operator (in upstream order), `operatormacros_object`
//! defines the duplicate-move macros, and `keymap_object` ensures the
//! "Object Non-modal" and "Object Mode" keymaps (the latter polled on
//! object mode) plus the transform-axis-target modal keymap.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_ops.cc";
pub const ORIGINAL_LINES: u32 = 353;
pub const STATUS: &str = "written";

/// Every `WM_operatortype_append` in `operatortypes_object`, in order.
/// Namespaced entries (`bake_simulation::...`) keep their qualifier.
pub const OPERATORTYPES_OBJECT: &[&str] = &[
    "OBJECT_OT_location_clear",
    "OBJECT_OT_rotation_clear",
    "OBJECT_OT_scale_clear",
    "OBJECT_OT_origin_clear",
    "OBJECT_OT_visual_transform_apply",
    "OBJECT_OT_transform_apply",
    "OBJECT_OT_parent_inverse_apply",
    "OBJECT_OT_transform_axis_target",
    "OBJECT_OT_origin_set",
    "OBJECT_OT_mode_set",
    "OBJECT_OT_mode_set_with_submode",
    "OBJECT_OT_editmode_toggle",
    "OBJECT_OT_posemode_toggle",
    "OBJECT_OT_shade_smooth",
    "OBJECT_OT_shade_smooth_by_angle",
    "OBJECT_OT_shade_auto_smooth",
    "OBJECT_OT_shade_flat",
    "OBJECT_OT_paths_calculate",
    "OBJECT_OT_paths_update",
    "OBJECT_OT_paths_clear",
    "OBJECT_OT_paths_update_visible",
    "OBJECT_OT_forcefield_toggle",
    "OBJECT_OT_transfer_mode",
    "OBJECT_OT_parent_set",
    "OBJECT_OT_parent_no_inverse_set",
    "OBJECT_OT_parent_clear",
    "OBJECT_OT_vertex_parent_set",
    "OBJECT_OT_track_set",
    "OBJECT_OT_track_clear",
    "OBJECT_OT_make_local",
    "OBJECT_OT_make_single_user",
    "OBJECT_OT_make_links_scene",
    "OBJECT_OT_make_links_data",
    "OBJECT_OT_make_override_library",
    "OBJECT_OT_reset_override_library",
    "OBJECT_OT_clear_override_library",
    "OBJECT_OT_select_random",
    "OBJECT_OT_select_all",
    "OBJECT_OT_select_same_collection",
    "OBJECT_OT_select_by_type",
    "OBJECT_OT_select_linked",
    "OBJECT_OT_select_grouped",
    "OBJECT_OT_select_mirror",
    "OBJECT_OT_select_more",
    "OBJECT_OT_select_less",
    "COLLECTION_OT_create",
    "COLLECTION_OT_objects_remove_all",
    "COLLECTION_OT_objects_remove",
    "COLLECTION_OT_objects_add_active",
    "COLLECTION_OT_objects_remove_active",
    "OBJECT_OT_delete",
    "OBJECT_OT_text_add",
    "OBJECT_OT_armature_add",
    "OBJECT_OT_empty_add",
    "OBJECT_OT_lightprobe_add",
    "OBJECT_OT_empty_image_add",
    "OBJECT_OT_grease_pencil_add",
    "OBJECT_OT_light_add",
    "OBJECT_OT_camera_add",
    "OBJECT_OT_speaker_add",
    "OBJECT_OT_curves_random_add",
    "OBJECT_OT_curves_empty_hair_add",
    "OBJECT_OT_pointcloud_random_add",
    "OBJECT_OT_volume_add",
    "OBJECT_OT_volume_import",
    "OBJECT_OT_add",
    "OBJECT_OT_lattice_add_to_selected",
    "OBJECT_OT_add_named",
    "OBJECT_OT_transform_to_mouse",
    "OBJECT_OT_effector_add",
    "OBJECT_OT_collection_instance_add",
    "OBJECT_OT_collection_external_asset_drop",
    "OBJECT_OT_data_instance_add",
    "OBJECT_OT_metaball_add",
    "OBJECT_OT_duplicates_make_real",
    "OBJECT_OT_duplicate",
    "OBJECT_OT_join",
    "OBJECT_OT_join_shapes",
    "OBJECT_OT_update_shapes",
    "OBJECT_OT_convert",
    "OBJECT_OT_visual_geometry_to_objects",
    "OBJECT_OT_modifier_add",
    "OBJECT_OT_modifier_remove",
    "OBJECT_OT_modifiers_clear",
    "OBJECT_OT_modifier_move_up",
    "OBJECT_OT_modifier_move_down",
    "OBJECT_OT_modifier_move_to_index",
    "OBJECT_OT_modifier_apply",
    "OBJECT_OT_modifier_apply_as_shapekey",
    "OBJECT_OT_modifier_convert",
    "OBJECT_OT_modifier_copy",
    "OBJECT_OT_modifier_copy_to_selected",
    "OBJECT_OT_modifiers_copy_to_selected",
    "OBJECT_OT_modifier_set_active",
    "OBJECT_OT_multires_subdivide",
    "OBJECT_OT_multires_reshape",
    "OBJECT_OT_multires_higher_levels_delete",
    "OBJECT_OT_multires_base_apply",
    "OBJECT_OT_multires_unsubdivide",
    "OBJECT_OT_multires_rebuild_subdiv",
    "OBJECT_OT_multires_external_save",
    "OBJECT_OT_multires_external_pack",
    "OBJECT_OT_skin_root_mark",
    "OBJECT_OT_skin_loose_mark_clear",
    "OBJECT_OT_skin_radii_equalize",
    "OBJECT_OT_skin_armature_create",
    "OBJECT_OT_geometry_nodes_input_attribute_toggle",
    "OBJECT_OT_geometry_node_tree_copy_assign",
    "OBJECT_OT_grease_pencil_dash_modifier_segment_add",
    "OBJECT_OT_grease_pencil_dash_modifier_segment_remove",
    "OBJECT_OT_grease_pencil_dash_modifier_segment_move",
    "OBJECT_OT_grease_pencil_time_modifier_segment_add",
    "OBJECT_OT_grease_pencil_time_modifier_segment_remove",
    "OBJECT_OT_grease_pencil_time_modifier_segment_move",
    "OBJECT_OT_shaderfx_add",
    "OBJECT_OT_shaderfx_remove",
    "OBJECT_OT_shaderfx_move_up",
    "OBJECT_OT_shaderfx_move_down",
    "OBJECT_OT_shaderfx_move_to_index",
    "OBJECT_OT_shaderfx_copy",
    "OBJECT_OT_correctivesmooth_bind",
    "OBJECT_OT_meshdeform_bind",
    "OBJECT_OT_explode_refresh",
    "OBJECT_OT_ocean_bake",
    "OBJECT_OT_constraint_add",
    "OBJECT_OT_constraint_add_with_targets",
    "POSE_OT_constraint_add",
    "POSE_OT_constraint_add_with_targets",
    "OBJECT_OT_constraints_copy",
    "POSE_OT_constraints_copy",
    "OBJECT_OT_constraints_clear",
    "POSE_OT_constraints_clear",
    "POSE_OT_ik_add",
    "POSE_OT_ik_clear",
    "CONSTRAINT_OT_delete",
    "CONSTRAINT_OT_apply",
    "CONSTRAINT_OT_copy",
    "CONSTRAINT_OT_copy_to_selected",
    "CONSTRAINT_OT_move_up",
    "CONSTRAINT_OT_move_down",
    "CONSTRAINT_OT_move_to_index",
    "CONSTRAINT_OT_stretchto_reset",
    "CONSTRAINT_OT_limitdistance_reset",
    "CONSTRAINT_OT_childof_set_inverse",
    "CONSTRAINT_OT_childof_clear_inverse",
    "CONSTRAINT_OT_objectsolver_set_inverse",
    "CONSTRAINT_OT_objectsolver_clear_inverse",
    "CONSTRAINT_OT_followpath_path_animate",
    "OBJECT_OT_vertex_group_add",
    "OBJECT_OT_vertex_group_remove",
    "OBJECT_OT_vertex_group_assign",
    "OBJECT_OT_vertex_group_assign_new",
    "OBJECT_OT_vertex_group_remove_from",
    "OBJECT_OT_vertex_group_select",
    "OBJECT_OT_vertex_group_deselect",
    "OBJECT_OT_vertex_group_copy_to_selected",
    "OBJECT_OT_vertex_group_copy",
    "OBJECT_OT_vertex_group_normalize",
    "OBJECT_OT_vertex_group_normalize_all",
    "OBJECT_OT_vertex_group_lock",
    "OBJECT_OT_vertex_group_invert",
    "OBJECT_OT_vertex_group_levels",
    "OBJECT_OT_vertex_group_smooth",
    "OBJECT_OT_vertex_group_clean",
    "OBJECT_OT_vertex_group_quantize",
    "OBJECT_OT_vertex_group_limit_total",
    "OBJECT_OT_vertex_group_mirror",
    "OBJECT_OT_vertex_group_set_active",
    "OBJECT_OT_vertex_group_sort",
    "OBJECT_OT_vertex_group_move",
    "OBJECT_OT_vertex_weight_paste",
    "OBJECT_OT_vertex_weight_delete",
    "OBJECT_OT_vertex_weight_set_active",
    "OBJECT_OT_vertex_weight_normalize_active_vertex",
    "OBJECT_OT_vertex_weight_copy",
    "TRANSFORM_OT_vertex_warp",
    "OBJECT_OT_move_to_collection",
    "OBJECT_OT_link_to_collection",
    "OBJECT_OT_shape_key_add",
    "OBJECT_OT_shape_key_copy",
    "OBJECT_OT_shape_key_remove",
    "OBJECT_OT_shape_key_clear",
    "OBJECT_OT_shape_key_retime",
    "OBJECT_OT_shape_key_mirror",
    "OBJECT_OT_shape_key_move",
    "OBJECT_OT_shape_key_lock",
    "OBJECT_OT_shape_key_make_basis",
    "OBJECT_OT_shape_key_apply_to_basis",
    "OBJECT_OT_collection_add",
    "OBJECT_OT_collection_link",
    "OBJECT_OT_collection_remove",
    "OBJECT_OT_collection_unlink",
    "OBJECT_OT_collection_objects_select",
    "OBJECT_OT_hook_add_selob",
    "OBJECT_OT_hook_add_newob",
    "OBJECT_OT_hook_remove",
    "OBJECT_OT_hook_select",
    "OBJECT_OT_hook_assign",
    "OBJECT_OT_hook_reset",
    "OBJECT_OT_hook_recenter",
    "OBJECT_OT_bake_image",
    "OBJECT_OT_bake",
    "bake_simulation::OBJECT_OT_simulation_nodes_cache_calculate_to_frame",
    "bake_simulation::OBJECT_OT_simulation_nodes_cache_bake",
    "bake_simulation::OBJECT_OT_simulation_nodes_cache_delete",
    "bake_simulation::OBJECT_OT_geometry_node_bake_single",
    "bake_simulation::OBJECT_OT_geometry_node_bake_delete_single",
    "bake_simulation::OBJECT_OT_geometry_node_bake_pack_single",
    "bake_simulation::OBJECT_OT_geometry_node_bake_unpack_single",
    "OBJECT_OT_drop_named_material",
    "OBJECT_OT_drop_geometry_nodes",
    "OBJECT_OT_unlink_data",
    "OBJECT_OT_laplaciandeform_bind",
    "TRANSFORM_OT_vertex_random",
    "OBJECT_OT_data_transfer",
    "OBJECT_OT_datalayout_transfer",
    "OBJECT_OT_surfacedeform_bind",
    "OBJECT_OT_hide_view_clear",
    "OBJECT_OT_hide_view_set",
    "OBJECT_OT_hide_collection",
    "OBJECT_OT_voxel_remesh",
    "OBJECT_OT_voxel_size_edit",
    "OBJECT_OT_quadriflow_remesh",
    "OBJECT_OT_light_linking_receiver_collection_new",
    "OBJECT_OT_light_linking_receivers_select",
    "OBJECT_OT_light_linking_receivers_link",
    "OBJECT_OT_light_linking_blocker_collection_new",
    "OBJECT_OT_light_linking_blockers_select",
    "OBJECT_OT_light_linking_blockers_link",
    "OBJECT_OT_light_linking_unlink_from_collection",
    "OBJECT_OT_camera_custom_update",
];

/// Menu registrations interleaved with the operator appends.
pub const MENU_REGISTRATIONS: &[&str] = &[
    "move_to_collection_menu_register",
    "link_to_collection_menu_register",
];

/// Asset/importer/exporter registrations at the end of the function.
pub const ASSET_REGISTRATIONS: &[&str] = &[
    "object_modifier_add_asset_register",
    "collection_importer_register",
    "collection_exporter_register",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorGroup {
    Transform, Mode, Shade, Paths, Parent, Select, Collection, Add,
    DuplicateJoinConvert, Modifier, Multires, Skin, GeometryNodes,
    GreasePencilModifier, ShaderFx, BindBake, Constraint, VertexGroup,
    Warp, ShapeKey, Hook, Bake, Drop, Hide, Remesh, LightLinking, Camera, Other,
}

/// Classify a registered operator into the block it was appended in,
/// by idname shape. Used for audits (counts per group, duplicates).
pub fn operator_group(name: &str) -> OperatorGroup {
    let n = name.rsplit("::").next().unwrap_or(name);
    let has = |s: &str| n.contains(s);
    if has("light_linking") { OperatorGroup::LightLinking }
    else if has("camera_custom") { OperatorGroup::Camera }
    else if has("voxel") || has("quadriflow") { OperatorGroup::Remesh }
    else if has("hide_") { OperatorGroup::Hide }
    else if has("drop_") || has("unlink_data") { OperatorGroup::Drop }
    else if has("bake") { OperatorGroup::Bake }
    else if has("hook_") { OperatorGroup::Hook }
    else if has("shape_key") { OperatorGroup::ShapeKey }
    else if has("vertex_warp") { OperatorGroup::Warp }
    else if has("vertex_group") || has("vertex_weight") { OperatorGroup::VertexGroup }
    else if has("constraint") || has("ik_") || n.starts_with("CONSTRAINT_OT") { OperatorGroup::Constraint }
    else if has("correctivesmooth") || has("meshdeform") || has("explode")
        || has("ocean") || has("laplaciandeform") || has("surfacedeform") { OperatorGroup::BindBake }
    else if has("shaderfx") { OperatorGroup::ShaderFx }
    else if has("grease_pencil_dash") || has("grease_pencil_time") { OperatorGroup::GreasePencilModifier }
    else if has("geometry_node") { OperatorGroup::GeometryNodes }
    else if has("skin_") { OperatorGroup::Skin }
    else if has("multires") { OperatorGroup::Multires }
    else if has("modifier") { OperatorGroup::Modifier }
    else if has("duplicate") || has("join") || has("convert") || has("visual_geometry") { OperatorGroup::DuplicateJoinConvert }
    else if has("_add") || has("delete") || has("text_") || has("empty") { OperatorGroup::Add }
    else if n.starts_with("COLLECTION_OT") || has("collection_") || has("move_to_collection")
        || has("link_to_collection") { OperatorGroup::Collection }
    else if has("select") { OperatorGroup::Select }
    else if has("parent") || has("track_") || has("make_local") || has("make_single")
        || has("make_links") || has("override_library") { OperatorGroup::Parent }
    else if has("paths_") || has("forcefield") { OperatorGroup::Paths }
    else if has("shade_") { OperatorGroup::Shade }
    else if has("mode_") || has("editmode") || has("posemode") || has("transfer_mode") { OperatorGroup::Mode }
    else if has("clear") || has("transform") || has("origin") { OperatorGroup::Transform }
    else { OperatorGroup::Other }
}

#[derive(Clone, Debug, Default)]
pub struct OperatorRegistry {
    pub registered: Vec<&'static str>,
    pub menus: Vec<&'static str>,
    pub assets: Vec<&'static str>,
}
impl OperatorRegistry {
    /// `operatortypes_object`: append all, skipping duplicates the way
    /// the window manager would reject a second registration.
    pub fn operatortypes_object(&mut self) -> usize {
        let mut added = 0;
        for name in OPERATORTYPES_OBJECT {
            if !self.registered.contains(name) {
                self.registered.push(name);
                added += 1;
            }
        }
        self.menus.extend_from_slice(MENU_REGISTRATIONS);
        self.assets.extend_from_slice(ASSET_REGISTRATIONS);
        added
    }
    pub fn count_in_group(&self, group: OperatorGroup) -> usize {
        self.registered.iter().filter(|n| operator_group(n) == group).count()
    }
    pub fn contains(&self, name: &str) -> bool { self.registered.contains(&name) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MacroStep {
    pub operator: &'static str,
    /// RNA boolean properties set on the macro step.
    pub bool_props: &'static [(&'static str, bool)],
}
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub steps: &'static [MacroStep],
}
const MACRO_FLAGS: &[&str] = &["OPTYPE_UNDO", "OPTYPE_REGISTER"];
pub const OPERATOR_MACROS: &[OperatorMacro] = &[
    OperatorMacro {
        idname: "OBJECT_OT_duplicate_move", name: "Duplicate Objects",
        description: "Duplicate the selected objects and move them", flags: MACRO_FLAGS,
        steps: &[
            MacroStep { operator: "OBJECT_OT_duplicate", bool_props: &[] },
            MacroStep { operator: "TRANSFORM_OT_translate",
                        bool_props: &[("use_proportional_edit", false)] },
        ],
    },
    OperatorMacro {
        idname: "OBJECT_OT_duplicate_move_linked", name: "Duplicate Linked",
        description: "Duplicate the selected objects, but not their object data, and move them",
        flags: MACRO_FLAGS,
        steps: &[
            MacroStep { operator: "OBJECT_OT_duplicate", bool_props: &[("linked", true)] },
            MacroStep { operator: "TRANSFORM_OT_translate",
                        bool_props: &[("use_proportional_edit", false)] },
        ],
    },
];
/// `collection_importer_macros_register` runs after the two macros.
pub const MACRO_REGISTRATIONS: &[&str] = &["collection_importer_macros_register"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Edit, Pose, Sculpt, WeightPaint, VertexPaint, TexturePaint, Particle }

/// `object_mode_poll`: no active object, or active object in object mode.
pub fn object_mode_poll(active_mode: Option<ObjectMode>) -> bool {
    matches!(active_mode, None | Some(ObjectMode::Object))
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyMapDef {
    pub name: &'static str,
    pub space_type: &'static str,
    pub region_type: &'static str,
    pub poll: Option<&'static str>,
}
/// `keymap_object`: non-modal (always), object-mode (polled, disabled
/// outside object mode), then the modal axis-target keymap.
pub const KEYMAPS: &[KeyMapDef] = &[
    KeyMapDef { name: "Object Non-modal", space_type: "SPACE_EMPTY",
                region_type: "RGN_TYPE_WINDOW", poll: None },
    KeyMapDef { name: "Object Mode", space_type: "SPACE_EMPTY",
                region_type: "RGN_TYPE_WINDOW", poll: Some("object_mode_poll") },
];
pub const MODAL_KEYMAP_REGISTRATIONS: &[&str] =
    &["object_transform_axis_target_modal_keymap"];

pub fn keymap_object() -> Vec<KeyMapDef> { KEYMAPS.to_vec() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_is_complete_unique_and_ordered() {
        let mut reg = OperatorRegistry::default();
        let added = reg.operatortypes_object();
        assert_eq!(added, OPERATORTYPES_OBJECT.len());
        assert_eq!(reg.registered.first(), Some(&"OBJECT_OT_location_clear"));
        assert_eq!(reg.registered.last(), Some(&"OBJECT_OT_camera_custom_update"));
        assert!(reg.contains("OBJECT_OT_modifier_add"));
        assert!(reg.contains("bake_simulation::OBJECT_OT_geometry_node_bake_single"));
        // Second registration adds nothing.
        assert_eq!(reg.operatortypes_object(), 0);
        assert!(reg.count_in_group(OperatorGroup::Modifier) >= 10);
        assert!(reg.count_in_group(OperatorGroup::Select) >= 9);
    }
    #[test]
    fn macros_and_keymaps() {
        assert_eq!(OPERATOR_MACROS.len(), 2);
        assert_eq!(OPERATOR_MACROS[1].steps[0].bool_props, &[("linked", true)]);
        assert!(object_mode_poll(None));
        assert!(object_mode_poll(Some(ObjectMode::Object)));
        assert!(!object_mode_poll(Some(ObjectMode::Edit)));
        assert_eq!(keymap_object()[1].poll, Some("object_mode_poll"));
    }
}
