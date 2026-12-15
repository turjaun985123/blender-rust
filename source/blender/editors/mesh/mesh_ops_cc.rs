//! Mesh operator registration: the full ED_operatortypes_mesh table
//! in registration order (with build-condition markers), the macro
//! operators of ED_operatormacros_mesh, and the Mesh keymap.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_ops.cc";
pub const ORIGINAL_LINES: u32 = 381;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorRegistration {
    pub idname: &'static str,
    /// Build flag gating registration, when conditional.
    pub condition: Option<&'static str>,
}
/// ED_operatortypes_mesh, in order (152 operators).
pub const OPERATOR_TYPES: &[OperatorRegistration] = &[
    OperatorRegistration { idname: "MESH_OT_select_all", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_interior_faces", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_more", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_less", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_non_manifold", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_linked", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_linked_pick", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_random", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_ungrouped", condition: None },
    OperatorRegistration { idname: "MESH_OT_hide", condition: None },
    OperatorRegistration { idname: "MESH_OT_reveal", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_face_by_sides", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_by_pole_count", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_loose", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_mirror", condition: None },
    OperatorRegistration { idname: "MESH_OT_normals_make_consistent", condition: None },
    OperatorRegistration { idname: "MESH_OT_merge", condition: None },
    OperatorRegistration { idname: "MESH_OT_subdivide", condition: None },
    OperatorRegistration { idname: "MESH_OT_subdivide_edgering", condition: None },
    OperatorRegistration { idname: "MESH_OT_unsubdivide", condition: None },
    OperatorRegistration { idname: "MESH_OT_faces_select_linked_flat", condition: None },
    OperatorRegistration { idname: "MESH_OT_edges_select_sharp", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_plane_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_cube_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_circle_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_cylinder_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_cone_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_grid_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_monkey_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_uv_sphere_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_ico_sphere_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_quad_sphere_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_primitive_cube_add_gizmo", condition: None },
    OperatorRegistration { idname: "MESH_OT_attribute_set", condition: None },
    OperatorRegistration { idname: "MESH_OT_duplicate", condition: None },
    OperatorRegistration { idname: "MESH_OT_remove_doubles", condition: None },
    OperatorRegistration { idname: "MESH_OT_spin", condition: None },
    OperatorRegistration { idname: "MESH_OT_screw", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_region", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_context", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_faces_indiv", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_edges_indiv", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_verts_indiv", condition: None },
    OperatorRegistration { idname: "MESH_OT_split", condition: None },
    OperatorRegistration { idname: "MESH_OT_extrude_repeat", condition: None },
    OperatorRegistration { idname: "MESH_OT_edge_rotate", condition: None },
    OperatorRegistration { idname: "MESH_OT_shortest_path_select", condition: None },
    OperatorRegistration { idname: "MESH_OT_loop_to_region", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_by_attribute", condition: None },
    OperatorRegistration { idname: "MESH_OT_region_to_loop", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_axis", condition: None },
    OperatorRegistration { idname: "MESH_OT_uvs_rotate", condition: None },
    OperatorRegistration { idname: "MESH_OT_uvs_reverse", condition: None },
    OperatorRegistration { idname: "MESH_OT_colors_rotate", condition: None },
    OperatorRegistration { idname: "MESH_OT_colors_reverse", condition: None },
    OperatorRegistration { idname: "MESH_OT_fill", condition: None },
    OperatorRegistration { idname: "MESH_OT_fill_grid", condition: None },
    OperatorRegistration { idname: "MESH_OT_fill_holes", condition: None },
    OperatorRegistration { idname: "MESH_OT_beautify_fill", condition: None },
    OperatorRegistration { idname: "MESH_OT_quads_convert_to_tris", condition: None },
    OperatorRegistration { idname: "MESH_OT_tris_convert_to_quads", condition: None },
    OperatorRegistration { idname: "MESH_OT_decimate", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_verts", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_edges", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_faces", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_mode", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_limited", condition: None },
    OperatorRegistration { idname: "MESH_OT_dissolve_degenerate", condition: None },
    OperatorRegistration { idname: "MESH_OT_delete_edgeloop", condition: None },
    OperatorRegistration { idname: "MESH_OT_faces_shade_smooth", condition: None },
    OperatorRegistration { idname: "MESH_OT_faces_shade_flat", condition: None },
    OperatorRegistration { idname: "MESH_OT_set_sharpness_by_angle", condition: None },
    OperatorRegistration { idname: "MESH_OT_sort_elements", condition: None },
    OperatorRegistration { idname: "MESH_OT_mark_freestyle_face", condition: Some("WITH_FREESTYLE") },
    OperatorRegistration { idname: "MESH_OT_delete", condition: None },
    OperatorRegistration { idname: "MESH_OT_delete_loose", condition: None },
    OperatorRegistration { idname: "MESH_OT_edge_collapse", condition: None },
    OperatorRegistration { idname: "MESH_OT_separate", condition: None },
    OperatorRegistration { idname: "MESH_OT_dupli_extrude_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_loop_select", condition: None },
    OperatorRegistration { idname: "MESH_OT_edge_face_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_shortest_path_pick", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_similar", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_similar_region", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_mode", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_edge_loop_multi", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_edge_ring_multi", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_boundary_loop_multi", condition: None },
    OperatorRegistration { idname: "MESH_OT_mark_seam", condition: None },
    OperatorRegistration { idname: "MESH_OT_mark_sharp", condition: None },
    OperatorRegistration { idname: "MESH_OT_mark_freestyle_edge", condition: Some("WITH_FREESTYLE") },
    OperatorRegistration { idname: "MESH_OT_vertices_smooth", condition: None },
    OperatorRegistration { idname: "MESH_OT_vertices_smooth_laplacian", condition: None },
    OperatorRegistration { idname: "MESH_OT_flip_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_rip", condition: None },
    OperatorRegistration { idname: "MESH_OT_rip_edge", condition: None },
    OperatorRegistration { idname: "MESH_OT_blend_from_shape", condition: None },
    OperatorRegistration { idname: "MESH_OT_shape_propagate_to_all", condition: None },
    OperatorRegistration { idname: "MESH_OT_polybuild_face_at_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_polybuild_split_at_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_polybuild_dissolve_at_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_polybuild_transform_at_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_polybuild_delete_at_cursor", condition: None },
    OperatorRegistration { idname: "MESH_OT_uv_texture_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_uv_texture_remove", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_mask_clear", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_face_sets_clear", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_skin_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_skin_clear", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_custom_splitnormals_add", condition: None },
    OperatorRegistration { idname: "MESH_OT_customdata_custom_splitnormals_clear", condition: None },
    OperatorRegistration { idname: "MESH_OT_edgering_select", condition: None },
    OperatorRegistration { idname: "MESH_OT_loopcut", condition: None },
    OperatorRegistration { idname: "MESH_OT_solidify", condition: None },
    OperatorRegistration { idname: "MESH_OT_select_nth", condition: None },
    OperatorRegistration { idname: "MESH_OT_vert_connect", condition: None },
    OperatorRegistration { idname: "MESH_OT_vert_connect_path", condition: None },
    OperatorRegistration { idname: "MESH_OT_vert_connect_concave", condition: None },
    OperatorRegistration { idname: "MESH_OT_vert_connect_nonplanar", condition: None },
    OperatorRegistration { idname: "MESH_OT_face_make_planar", condition: None },
    OperatorRegistration { idname: "MESH_OT_knife_tool", condition: None },
    OperatorRegistration { idname: "MESH_OT_knife_project", condition: None },
    OperatorRegistration { idname: "MESH_OT_bevel", condition: None },
    OperatorRegistration { idname: "MESH_OT_bridge_edge_loops", condition: None },
    OperatorRegistration { idname: "MESH_OT_inset", condition: None },
    OperatorRegistration { idname: "MESH_OT_offset_edge_loops", condition: None },
    OperatorRegistration { idname: "MESH_OT_intersect", condition: None },
    OperatorRegistration { idname: "MESH_OT_intersect_boolean", condition: None },
    OperatorRegistration { idname: "MESH_OT_face_split_by_edges", condition: None },
    OperatorRegistration { idname: "MESH_OT_poke", condition: None },
    OperatorRegistration { idname: "MESH_OT_wireframe", condition: None },
    OperatorRegistration { idname: "MESH_OT_edge_split", condition: None },
    OperatorRegistration { idname: "MESH_OT_convex_hull", condition: Some("WITH_BULLET") },
    OperatorRegistration { idname: "MESH_OT_bisect", condition: None },
    OperatorRegistration { idname: "MESH_OT_symmetrize", condition: None },
    OperatorRegistration { idname: "MESH_OT_symmetry_snap", condition: None },
    OperatorRegistration { idname: "MESH_OT_point_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_merge_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_split_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_normals_tools", condition: None },
    OperatorRegistration { idname: "MESH_OT_set_normals_from_faces", condition: None },
    OperatorRegistration { idname: "MESH_OT_average_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_smooth_normals", condition: None },
    OperatorRegistration { idname: "MESH_OT_mod_weighted_strength", condition: None },
    OperatorRegistration { idname: "MESH_OT_flip_quad_tessellation", condition: None },
    OperatorRegistration { idname: "MESH_OT_reorder_vertices_spatial", condition: None },
    OperatorRegistration { idname: "MESH_OT_circularize", condition: None },
    OperatorRegistration { idname: "MESH_OT_flatten", condition: None },
    OperatorRegistration { idname: "MESH_OT_space_edge_loops_evenly", condition: None },
    OperatorRegistration { idname: "MESH_OT_relax_edge_loops", condition: None },
    OperatorRegistration { idname: "MESH_OT_curve_edge_loops_between_selected", condition: None },
    OperatorRegistration { idname: "MESH_OT_fit_edge_loops_to_annotation", condition: None },
];
pub fn operatortypes_mesh(with_freestyle: bool, with_bullet: bool) -> Vec<&'static str> {
    OPERATOR_TYPES.iter().filter(|o| match o.condition {
        None => true,
        Some("WITH_FREESTYLE") => with_freestyle,
        Some("WITH_BULLET") => with_bullet,
        Some(_) => false,
    }).map(|o| o.idname).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacroStep {
    pub idname: &'static str,
    /// Boolean RNA properties preset on this step.
    pub presets: &'static [(&'static str, bool)],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorMacro {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: Option<&'static str>,
    pub steps: &'static [MacroStep],
}
const NO_PRESETS: &[(&str, bool)] = &[];
const TRANSLATE_PRESETS: &[(&str, bool)] = &[("use_proportional_edit", false), ("mirror", false)];
/// ED_operatormacros_mesh (all OPTYPE_UNDO | OPTYPE_REGISTER).
pub const OPERATOR_MACROS: &[OperatorMacro] = &[
    OperatorMacro { idname: "MESH_OT_loopcut_slide", name: "Loop Cut and Slide", description: Some("Cut mesh loop and slide it"),
        steps: &[MacroStep { idname: "MESH_OT_loopcut", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_edge_slide", presets: NO_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_offset_edge_loops_slide", name: "Offset Edge Slide", description: Some("Offset edge loop slide"),
        steps: &[MacroStep { idname: "MESH_OT_offset_edge_loops", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_edge_slide", presets: &[("single_side", true)] }] },
    OperatorMacro { idname: "MESH_OT_duplicate_move", name: "Add Duplicate", description: Some("Duplicate mesh and move"),
        steps: &[MacroStep { idname: "MESH_OT_duplicate", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_rip_move", name: "Rip", description: Some("Rip polygons and move the result"),
        steps: &[MacroStep { idname: "MESH_OT_rip", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_rip_edge_move", name: "Extend Vertices", description: Some("Extend vertices and move the result"),
        steps: &[MacroStep { idname: "MESH_OT_rip_edge", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_region_move", name: "Extrude Region and Move", description: Some("Extrude region and move result"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_region", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_manifold", name: "Extrude Manifold", description: Some("Extrude, dissolves edges whose faces form a flat surface and intersect new edges"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_region", presets: &[("use_dissolve_ortho_edges", true)] },
                 MacroStep { idname: "TRANSFORM_OT_translate", presets: &[("use_proportional_edit", false), ("mirror", false), ("use_automerge_and_split", true)] }] },
    OperatorMacro { idname: "MESH_OT_extrude_context_move", name: "Extrude Region and Move", description: Some("Extrude region together along the average normal"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_context", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_region_shrink_fatten", name: "Extrude Region and Shrink/Fatten", description: Some("Extrude region together along local normals"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_region", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_shrink_fatten", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_faces_move", name: "Extrude Individual Faces and Move", description: Some("Extrude each individual face separately along local normals"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_faces_indiv", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_shrink_fatten", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_edges_move", name: "Extrude Only Edges and Move", description: Some("Extrude edges and move result"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_edges_indiv", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_extrude_vertices_move", name: "Extrude Only Vertices and Move", description: Some("Extrude vertices and move result"),
        steps: &[MacroStep { idname: "MESH_OT_extrude_verts_indiv", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_polybuild_face_at_cursor_move", name: "Face at Cursor Move", description: None,
        steps: &[MacroStep { idname: "MESH_OT_polybuild_face_at_cursor", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_polybuild_split_at_cursor_move", name: "Split at Cursor Move", description: None,
        steps: &[MacroStep { idname: "MESH_OT_polybuild_split_at_cursor", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_polybuild_transform_at_cursor_move", name: "Transform at Cursor Move", description: None,
        steps: &[MacroStep { idname: "MESH_OT_polybuild_transform_at_cursor", presets: NO_PRESETS }, MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
    OperatorMacro { idname: "MESH_OT_polybuild_extrude_at_cursor_move", name: "Extrude at Cursor Move", description: None,
        steps: &[MacroStep { idname: "MESH_OT_polybuild_transform_at_cursor", presets: NO_PRESETS },
                 MacroStep { idname: "MESH_OT_extrude_edges_indiv", presets: NO_PRESETS },
                 MacroStep { idname: "TRANSFORM_OT_translate", presets: TRANSLATE_PRESETS }] },
];
pub fn macro_by_idname(idname: &str) -> Option<&'static OperatorMacro> {
    OPERATOR_MACROS.iter().find(|m| m.idname == idname)
}

/// ED_keymap_mesh: keymap identity, poll and modal sub-keymaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeymapDef {
    pub name: &'static str,
    pub space: &'static str,
    pub region: &'static str,
    pub poll: &'static str,
    pub modal_keymaps: &'static [&'static str],
}
pub const KEYMAP_MESH: KeymapDef = KeymapDef {
    name: "Mesh", space: "SPACE_EMPTY", region: "RGN_TYPE_WINDOW",
    poll: "ED_operator_editmesh",
    modal_keymaps: &["knifetool_modal_keymap", "point_normals_modal_keymap", "bevel_modal_keymap"],
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registration() {
        assert_eq!(OPERATOR_TYPES.len(), 152);
        assert_eq!(operatortypes_mesh(false, false).len(), 152 - 3);
        assert_eq!(operatortypes_mesh(true, true).len(), 152);
        assert_eq!(OPERATOR_MACROS.len(), 16);
        assert_eq!(macro_by_idname("MESH_OT_extrude_manifold").unwrap().steps.len(), 2);
        assert_eq!(KEYMAP_MESH.modal_keymaps.len(), 3);
    }
}
