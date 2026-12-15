//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_operators_private.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Prototypes of every operator exec callback (plus the one init
//! callback, `bmo_dissolve_edges_init`), referenced by the operator
//! definitions table. Here they are the callback type and the name
//! registry; the operator bodies live in their own `operators/*.cc`
//! files, outside this batch. Original behaviour reimplemented
//! idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_operators_private.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Operator exec callback: `void (*)(BMesh *bm, BMOperator *op)`.
/// Generic over the mesh/operator types of the consuming port.
pub type BmoExecFn<Bm, Op> = fn(&mut Bm, &mut Op);
/// Operator init callback: `void (*)(BMOperator *op)` (defaults setup).
pub type BmoInitFn<Op> = fn(&mut Op);

/// Every exec callback declared upstream, in declaration order.
pub const BMO_EXEC_CALLBACKS: &[&str] = &[
    "bmo_average_vert_facedata_exec",
    "bmo_beautify_fill_exec",
    "bmo_bevel_exec",
    "bmo_bisect_edges_exec",
    "bmo_bisect_plane_exec",
    "bmo_bmesh_to_mesh_exec",
    "bmo_bridge_loops_exec",
    "bmo_collapse_exec",
    "bmo_collapse_uvs_exec",
    "bmo_connect_verts_exec",
    "bmo_connect_verts_concave_exec",
    "bmo_connect_verts_nonplanar_exec",
    "bmo_connect_vert_pair_exec",
    "bmo_contextual_create_exec",
    "bmo_convex_hull_exec",
    "bmo_circularize_exec",
    "bmo_create_circle_exec",
    "bmo_create_cone_exec",
    "bmo_create_cube_exec",
    "bmo_create_grid_exec",
    "bmo_create_icosphere_exec",
    "bmo_create_monkey_exec",
    "bmo_create_quadsphere_exec",
    "bmo_create_uvsphere_exec",
    "bmo_create_vert_exec",
    "bmo_curve_edge_loops_between_selected_exec",
    "bmo_delete_exec",
    "bmo_dissolve_edges_exec",
    "bmo_dissolve_faces_exec",
    "bmo_dissolve_verts_exec",
    "bmo_dissolve_limit_exec",
    "bmo_dissolve_degenerate_exec",
    "bmo_duplicate_exec",
    "bmo_edgeloop_fill_exec",
    "bmo_face_attribute_fill_exec",
    "bmo_holes_fill_exec",
    "bmo_edgenet_fill_exec",
    "bmo_edgenet_prepare_exec",
    "bmo_extrude_discrete_faces_exec",
    "bmo_extrude_edge_only_exec",
    "bmo_extrude_face_region_exec",
    "bmo_extrude_vert_indiv_exec",
    "bmo_find_doubles_exec",
    "bmo_flatten_exec",
    "bmo_grid_fill_exec",
    "bmo_inset_individual_exec",
    "bmo_inset_region_exec",
    "bmo_join_triangles_exec",
    "bmo_mesh_to_bmesh_exec",
    "bmo_mirror_exec",
    "bmo_object_load_bmesh_exec",
    "bmo_pointmerge_exec",
    "bmo_pointmerge_facedata_exec",
    "bmo_recalc_face_normals_exec",
    "bmo_relax_edge_loops_exec",
    "bmo_poke_exec",
    "bmo_offset_edgeloops_exec",
    "bmo_planar_faces_exec",
    "bmo_region_extend_exec",
    "bmo_remove_doubles_exec",
    "bmo_reverse_colors_exec",
    "bmo_reverse_faces_exec",
    "bmo_reverse_uvs_exec",
    "bmo_rotate_colors_exec",
    "bmo_rotate_edges_exec",
    "bmo_rotate_exec",
    "bmo_rotate_uvs_exec",
    "bmo_scale_exec",
    "bmo_smooth_vert_exec",
    "bmo_smooth_laplacian_vert_exec",
    "bmo_solidify_face_region_exec",
    "bmo_space_edge_loops_evenly_exec",
    "bmo_spin_exec",
    "bmo_split_edges_exec",
    "bmo_split_exec",
    "bmo_subdivide_edges_exec",
    "bmo_subdivide_edgering_exec",
    "bmo_symmetrize_exec",
    "bmo_fit_edge_loops_to_annotation_exec",
    "bmo_transform_exec",
    "bmo_translate_exec",
    "bmo_triangle_fill_exec",
    "bmo_triangulate_exec",
    "bmo_unsubdivide_exec",
    "bmo_weld_verts_exec",
    "bmo_wireframe_exec",
    "bmo_flip_quad_tessellation_exec",
];

/// The only init callback declared upstream.
pub const BMO_INIT_CALLBACKS: &[&str] = &["bmo_dissolve_edges_init"];

pub fn bmo_has_exec_callback(name: &str) -> bool {
    BMO_EXEC_CALLBACKS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry() {
        assert_eq!(BMO_EXEC_CALLBACKS.len(), 87);
        assert!(bmo_has_exec_callback("bmo_bevel_exec"));
        assert!(!bmo_has_exec_callback("bmo_dissolve_edges_init"));
        assert_eq!(BMO_INIT_CALLBACKS, &["bmo_dissolve_edges_init"]);
        // No duplicates.
        let mut names = BMO_EXEC_CALLBACKS.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), BMO_EXEC_CALLBACKS.len());
    }
}
