// Internal mesh-editor declarations: every operator/gizmo/utility
// declared by the original header, grouped, plus the shared stand-in
// types those declarations operate on.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_intern.hh";
pub const ORIGINAL_LINES: u32 = 361;
pub const STATUS: &str = "written";

/// All declarations in header order (156 entries).
pub const DECLARATIONS: &[&str] = &[
    "EDBM_stats_update",
    "MESH_OT_primitive_plane_add",
    "MESH_OT_primitive_cube_add",
    "MESH_OT_primitive_circle_add",
    "MESH_OT_primitive_cylinder_add",
    "MESH_OT_primitive_cone_add",
    "MESH_OT_primitive_grid_add",
    "MESH_OT_primitive_monkey_add",
    "MESH_OT_primitive_uv_sphere_add",
    "MESH_OT_primitive_ico_sphere_add",
    "MESH_OT_primitive_quad_sphere_add",
    "MESH_OT_primitive_cube_add_gizmo",
    "MESH_OT_attribute_set",
    "MESH_OT_bevel",
    "MESH_OT_bisect",
    "MESH_OT_circularize",
    "MESH_OT_curve_edge_loops_between_selected",
    "MESH_OT_fit_edge_loops_to_annotation",
    "MESH_OT_flatten",
    "MESH_OT_relax_edge_loops",
    "MESH_OT_extrude_repeat",
    "MESH_OT_extrude_region",
    "MESH_OT_extrude_context",
    "MESH_OT_extrude_verts_indiv",
    "MESH_OT_extrude_edges_indiv",
    "MESH_OT_extrude_faces_indiv",
    "MESH_OT_dupli_extrude_cursor",
    "MESH_OT_screw",
    "MESH_OT_spin",
    "MESH_GGT_spin",
    "MESH_GGT_spin_redo",
    "MESH_OT_polybuild_face_at_cursor",
    "MESH_OT_polybuild_split_at_cursor",
    "MESH_OT_polybuild_dissolve_at_cursor",
    "MESH_OT_polybuild_transform_at_cursor",
    "MESH_OT_polybuild_delete_at_cursor",
    "MESH_OT_inset",
    "MESH_OT_intersect",
    "MESH_OT_intersect_boolean",
    "MESH_OT_face_split_by_edges",
    "MESH_OT_knife_tool",
    "MESH_OT_knife_project",
    "EDBM_mesh_knife",
    "MESH_OT_loopcut",
    "MESH_OT_rip",
    "MESH_OT_rip_edge",
    "MESH_OT_select_similar",
    "MESH_OT_select_similar_region",
    "MESH_OT_select_mode",
    "MESH_OT_select_edge_loop_multi",
    "MESH_OT_select_edge_ring_multi",
    "MESH_OT_select_boundary_loop_multi",
    "MESH_OT_loop_select",
    "MESH_OT_edgering_select",
    "MESH_OT_select_all",
    "MESH_OT_select_interior_faces",
    "MESH_OT_shortest_path_pick",
    "MESH_OT_select_linked",
    "MESH_OT_select_linked_pick",
    "MESH_OT_select_face_by_sides",
    "MESH_OT_select_by_pole_count",
    "MESH_OT_select_loose",
    "MESH_OT_select_mirror",
    "MESH_OT_select_more",
    "MESH_OT_select_less",
    "MESH_OT_select_nth",
    "MESH_OT_edges_select_sharp",
    "MESH_OT_faces_select_linked_flat",
    "MESH_OT_select_non_manifold",
    "MESH_OT_select_random",
    "MESH_OT_select_ungrouped",
    "MESH_OT_select_axis",
    "MESH_OT_region_to_loop",
    "MESH_OT_loop_to_region",
    "MESH_OT_select_by_attribute",
    "MESH_OT_shortest_path_select",
    "MESH_OT_space_edge_loops_evenly",
    "MESH_OT_subdivide",
    "MESH_OT_subdivide_edgering",
    "MESH_OT_unsubdivide",
    "MESH_OT_normals_make_consistent",
    "MESH_OT_vertices_smooth",
    "MESH_OT_vertices_smooth_laplacian",
    "MESH_OT_vert_connect",
    "MESH_OT_vert_connect_path",
    "MESH_OT_vert_connect_concave",
    "MESH_OT_vert_connect_nonplanar",
    "MESH_OT_face_make_planar",
    "MESH_OT_edge_split",
    "MESH_OT_bridge_edge_loops",
    "MESH_OT_offset_edge_loops",
    "MESH_OT_wireframe",
    "MESH_OT_convex_hull",
    "MESH_OT_symmetrize",
    "MESH_OT_symmetry_snap",
    "MESH_OT_shape_propagate_to_all",
    "MESH_OT_blend_from_shape",
    "MESH_OT_sort_elements",
    "MESH_OT_uvs_rotate",
    "MESH_OT_uvs_reverse",
    "MESH_OT_colors_rotate",
    "MESH_OT_colors_reverse",
    "MESH_OT_delete",
    "MESH_OT_delete_loose",
    "MESH_OT_edge_collapse",
    "MESH_OT_faces_shade_smooth",
    "MESH_OT_faces_shade_flat",
    "MESH_OT_set_sharpness_by_angle",
    "MESH_OT_split",
    "MESH_OT_edge_rotate",
    "MESH_OT_hide",
    "MESH_OT_reveal",
    "MESH_OT_mark_seam",
    "MESH_OT_mark_sharp",
    "MESH_OT_flip_normals",
    "MESH_OT_solidify",
    "MESH_OT_separate",
    "MESH_OT_fill",
    "MESH_OT_fill_grid",
    "MESH_OT_fill_holes",
    "MESH_OT_beautify_fill",
    "MESH_OT_quads_convert_to_tris",
    "MESH_OT_tris_convert_to_quads",
    "MESH_OT_decimate",
    "MESH_OT_dissolve_verts",
    "MESH_OT_dissolve_edges",
    "MESH_OT_dissolve_faces",
    "MESH_OT_dissolve_mode",
    "MESH_OT_dissolve_limited",
    "MESH_OT_dissolve_degenerate",
    "MESH_OT_delete_edgeloop",
    "MESH_OT_edge_face_add",
    "MESH_OT_duplicate",
    "MESH_OT_merge",
    "MESH_OT_remove_doubles",
    "MESH_OT_poke",
    "MESH_OT_point_normals",
    "MESH_OT_merge_normals",
    "MESH_OT_split_normals",
    "MESH_OT_normals_tools",
    "MESH_OT_set_normals_from_faces",
    "MESH_OT_average_normals",
    "MESH_OT_smooth_normals",
    "MESH_OT_mod_weighted_strength",
    "MESH_OT_flip_quad_tessellation",
    "MESH_OT_mark_freestyle_edge",
    "MESH_OT_mark_freestyle_face",
    "MESH_OT_uv_texture_add",
    "MESH_OT_uv_texture_remove",
    "MESH_OT_customdata_mask_clear",
    "MESH_OT_customdata_face_sets_clear",
    "MESH_OT_customdata_skin_add",
    "MESH_OT_customdata_skin_clear",
    "MESH_OT_customdata_custom_splitnormals_add",
    "MESH_OT_customdata_custom_splitnormals_clear",
    "MESH_OT_reorder_vertices_spatial",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind { Operator, GizmoGroup, Utility }
pub fn declaration_kind(name: &str) -> DeclKind {
    if name.starts_with("MESH_GGT_") { DeclKind::GizmoGroup }
    else if name.starts_with("MESH_OT_") { DeclKind::Operator }
    else { DeclKind::Utility }
}
pub fn operators() -> impl Iterator<Item = &'static str> {
    DECLARATIONS.iter().copied().filter(|d| declaration_kind(d) == DeclKind::Operator)
}
pub fn is_declared(name: &str) -> bool { DECLARATIONS.contains(&name) }
/// Category by idname infix, mirroring the header's section grouping.
pub fn category(name: &str) -> &'static str {
    let n = name.strip_prefix("MESH_OT_").unwrap_or(name);
    if n.starts_with("primitive_") { "primitive" }
    else if n.starts_with("select_") || n.contains("_select") { "select" }
    else if n.starts_with("extrude") || n.starts_with("polybuild") { "extrude" }
    else if n.starts_with("customdata_") || n.starts_with("uv_texture") { "data" }
    else if n.contains("normal") { "normals" }
    else if n.starts_with("dissolve") || n.starts_with("delete") { "delete" }
    else { "tools" }
}

/// Shared forward-declared types of the header, as stand-ins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectRef(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode { Vert, Edge, Face }
impl SelectMode {
    pub fn flag(self) -> u8 { match self { Self::Vert => 1, Self::Edge => 2, Self::Face => 4 } }
}
/// EDBM_op_* calling convention flags.
pub const OP_FLAG_SELECT_RESULT: u32 = 1;
pub const OP_FLAG_SILENT: u32 = 2;

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn declarations() {
        assert_eq!(DECLARATIONS.len(), 156);
        assert!(is_declared("MESH_OT_subdivide"));
        assert_eq!(declaration_kind("MESH_GGT_spin"), DeclKind::GizmoGroup);
        assert_eq!(category("MESH_OT_primitive_cube_add"), "primitive");
        assert!(operators().count() > 100);
    }
}
