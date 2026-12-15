//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_query.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Topological/geometric query declarations; tool authors should use
//! these instead of inspecting mesh structure directly. Implementation is
//! `bmesh_query_cc.rs`, inline predicates are in
//! `bmesh_query_inline_hh.rs` (re-exported upstream). Elements are arena
//! indices, out-parameters become return values, and C callbacks with
//! user-data become closures.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_query.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 812;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// Element-type bits for group stepping (`BM_VERT`/`BM_EDGE`).
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;

/// Subdivision falloff kinds (`SUBD_FALLOFF_*`, aligned with PROP_*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SubdFalloff {
    Smooth = 0,
    Sphere = 1,
    Root = 2,
    Sharp = 3,
    Lin = 4,
    InvSquare = 7,
}

/// Query operations a mesh type provides.
pub trait BMeshQuery {
    /* Membership */
    /// `BM_vert_in_face`.
    fn bm_vert_in_face(&self, v: VertId, f: FaceId) -> bool;
    /// `BM_verts_in_face_count`: how many of `verts` the face uses.
    fn bm_verts_in_face_count(&self, verts: &[VertId], f: FaceId) -> i32;
    /// `BM_verts_in_face`: every face vert is in `verts`.
    fn bm_verts_in_face(&self, verts: &[VertId], f: FaceId) -> bool;
    /// `BM_edge_in_face`.
    fn bm_edge_in_face(&self, e: EdgeId, f: FaceId) -> bool;
    // Inline predicates (BM_edge_in_loop, BM_vert_in_edge, BM_verts_in_edge,
    // BM_edge_other_vert, BM_edge_is_wire/manifold/boundary/contiguous,
    // BM_loop_is_adjacent/manifold) live in bmesh_query_inline_hh.rs.

    /* Edge geometry / pairing */
    /// `BM_edge_calc_length`.
    fn bm_edge_calc_length(&self, e: EdgeId) -> f32;
    /// `BM_edge_calc_length_squared`.
    fn bm_edge_calc_length_squared(&self, e: EdgeId) -> f32;
    /// `BM_edge_face_pair`: the two faces of a manifold edge.
    fn bm_edge_face_pair(&self, e: EdgeId) -> Option<(FaceId, FaceId)>;
    /// `BM_edge_loop_pair`: the two loops of a manifold edge.
    fn bm_edge_loop_pair(&self, e: EdgeId) -> Option<(LoopId, LoopId)>;
    /// `BM_edge_other_loop`: loop across the edge at the same vertex.
    fn bm_edge_other_loop(&self, e: EdgeId, l: LoopId) -> LoopId;
    /// `BM_face_other_edge_loop`: loop of `f` on the other side of `e`/`v`.
    fn bm_face_other_edge_loop(&self, f: FaceId, e: EdgeId, v: VertId) -> LoopId;
    /// `BM_loop_other_edge_loop`.
    fn bm_loop_other_edge_loop(&self, l: LoopId, v: VertId) -> LoopId;
    /// `BM_face_other_vert_loop`: loop after/before the `v_prev`->`v` step.
    fn bm_face_other_vert_loop(&self, f: FaceId, v_prev: VertId, v: VertId) -> Option<LoopId>;
    /// `BM_loop_other_vert_loop_by_edge`.
    fn bm_loop_other_vert_loop_by_edge(&self, l: LoopId, e: EdgeId) -> Option<LoopId>;
    /// `BM_loop_other_vert_loop`.
    fn bm_loop_other_vert_loop(&self, l: LoopId, v: VertId) -> LoopId;
    /// `BM_vert_step_fan_loop`: step around a vertex fan; updates `e_step`.
    fn bm_vert_step_fan_loop(&self, l: LoopId, e_step: &mut EdgeId) -> Option<LoopId>;
    /// `BM_vert_find_first_loop`.
    fn bm_vert_find_first_loop(&self, v: VertId) -> Option<LoopId>;
    /// `BM_vert_find_first_loop_visible`.
    fn bm_vert_find_first_loop_visible(&self, v: VertId) -> Option<LoopId>;
    /// `BM_edge_find_first_loop_visible`.
    fn bm_edge_find_first_loop_visible(&self, e: EdgeId) -> Option<LoopId>;

    /* Shared faces */
    /// `BM_vert_pair_share_face_check`.
    fn bm_vert_pair_share_face_check(&self, v_a: VertId, v_b: VertId) -> bool;
    /// `BM_vert_pair_share_face_check_cb`: only faces passing `test_fn`.
    fn bm_vert_pair_share_face_check_cb(
        &self,
        v_a: VertId,
        v_b: VertId,
        test_fn: &dyn Fn(FaceId) -> bool,
    ) -> bool;
    /// `BM_vert_pair_shared_face_cb`: first shared face whose loops pass
    /// `callback`; returns face and both loops.
    fn bm_vert_pair_shared_face_cb(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
        callback: &dyn Fn(FaceId, LoopId, LoopId) -> bool,
    ) -> Option<(FaceId, LoopId, LoopId)>;
    /// `BM_vert_pair_share_face_by_len`: shortest shared face.
    fn bm_vert_pair_share_face_by_len(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)>;
    /// `BM_vert_pair_share_face_by_angle`: flattest split across the pair.
    fn bm_vert_pair_share_face_by_angle(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)>;
    /// `BM_edge_pair_share_face_by_len`.
    fn bm_edge_pair_share_face_by_len(
        &self,
        e_a: EdgeId,
        e_b: EdgeId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)>;

    /* Counts */
    /// `BM_vert_edge_count_nonwire`.
    fn bm_vert_edge_count_nonwire(&self, v: VertId) -> i32;
    /// `BM_vert_edge_count_at_most`.
    fn bm_vert_edge_count_at_most(&self, v: VertId, count_max: i32) -> i32;
    /// `BM_vert_edge_count`.
    fn bm_vert_edge_count(&self, v: VertId) -> i32;
    /// `BM_edge_face_count_at_most`.
    fn bm_edge_face_count_at_most(&self, e: EdgeId, count_max: i32) -> i32;
    /// `BM_edge_face_count`.
    fn bm_edge_face_count(&self, e: EdgeId) -> i32;
    /// `BM_vert_face_count_at_most`.
    fn bm_vert_face_count_at_most(&self, v: VertId, count_max: i32) -> i32;
    /// `BM_vert_face_count`.
    fn bm_vert_face_count(&self, v: VertId) -> i32;
    /// `BM_vert_other_disk_edge`: edge opposite `e` in a manifold fan.
    fn bm_vert_other_disk_edge(&self, v: VertId, e: EdgeId) -> Option<EdgeId>;
    /// `BM_vert_is_edge_pair`: exactly two incident edges.
    fn bm_vert_is_edge_pair(&self, v: VertId) -> bool;
    /// `BM_vert_is_edge_pair_manifold`.
    fn bm_vert_is_edge_pair_manifold(&self, v: VertId) -> bool;
    /// `BM_vert_edge_pair`: the two incident edges, when there are two.
    fn bm_vert_edge_pair(&self, v: VertId) -> Option<(EdgeId, EdgeId)>;
    /// `BM_vert_face_check`: any incident face?
    fn bm_vert_face_check(&self, v: VertId) -> bool;
    /// `BM_vert_is_wire`: incident edges, all wire.
    fn bm_vert_is_wire(&self, v: VertId) -> bool;
    /// `BM_vert_is_manifold`.
    fn bm_vert_is_manifold(&self, v: VertId) -> bool;
    /// `BM_vert_is_manifold_region`: one connected fan region.
    fn bm_vert_is_manifold_region(&self, v: VertId) -> bool;
    /// `BM_vert_is_boundary`.
    fn bm_vert_is_boundary(&self, v: VertId) -> bool;
    /// `BM_edge_is_convex`.
    fn bm_edge_is_convex(&self, e: EdgeId) -> bool;
    /// `BM_edge_is_contiguous_loop_cd`: loop custom data matches across
    /// the edge for the given layer type/offset.
    fn bm_edge_is_contiguous_loop_cd(&self, e: EdgeId, cd_loop_type: i32, cd_loop_offset: i32) -> bool;
    /// `BM_loop_region_loops_count_at_most`: (region loops, total loops).
    fn bm_loop_region_loops_count_at_most(&mut self, l: LoopId) -> (i32, i32);
    /// `BM_loop_region_loops_count`.
    fn bm_loop_region_loops_count(&mut self, l: LoopId) -> i32;
    /// `BM_loop_is_convex`.
    fn bm_loop_is_convex(&self, l: LoopId) -> bool;
    /// `BM_loop_point_side_of_loop_test`: signed squared distance of `co`
    /// from the corner at `l`, along the face normal.
    fn bm_loop_point_side_of_loop_test(&self, l: LoopId, co: [f32; 3]) -> f32;
    /// `BM_loop_point_side_of_edge_test`.
    fn bm_loop_point_side_of_edge_test(&self, l: LoopId, co: [f32; 3]) -> f32;
    /// `BM_loop_find_prev_nodouble`: previous loop not coincident with `l`,
    /// stopping at `l_stop`.
    fn bm_loop_find_prev_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId>;
    /// `BM_loop_find_next_nodouble`.
    fn bm_loop_find_next_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId>;

    /* Angles, normals, tangents */
    /// `BM_loop_calc_face_angle`: interior angle at the loop vertex.
    fn bm_loop_calc_face_angle(&self, l: LoopId) -> f32;
    /// `BM_loop_calc_face_normal`: (length, normal), face normal fallback.
    fn bm_loop_calc_face_normal(&self, l: LoopId) -> (f32, [f32; 3]);
    /// `BM_loop_calc_face_normal_safe`.
    fn bm_loop_calc_face_normal_safe(&self, l: LoopId) -> (f32, [f32; 3]);
    /// `BM_loop_calc_face_normal_safe_ex`: collinearity epsilon squared.
    fn bm_loop_calc_face_normal_safe_ex(&self, l: LoopId, epsilon_sq: f32) -> (f32, [f32; 3]);
    /// `BM_loop_calc_face_normal_safe_vcos_ex`: caller positions/fallback.
    fn bm_loop_calc_face_normal_safe_vcos_ex(
        &self,
        l: LoopId,
        normal_fallback: [f32; 3],
        vertex_cos: &[[f32; 3]],
        epsilon_sq: f32,
    ) -> (f32, [f32; 3]);
    /// `BM_loop_calc_face_normal_safe_vcos`.
    fn bm_loop_calc_face_normal_safe_vcos(
        &self,
        l: LoopId,
        normal_fallback: [f32; 3],
        vertex_cos: &[[f32; 3]],
    ) -> (f32, [f32; 3]);
    /// `BM_loop_calc_face_direction`: normalized sum of edge directions.
    fn bm_loop_calc_face_direction(&self, l: LoopId) -> [f32; 3];
    /// `BM_loop_calc_face_tangent`.
    fn bm_loop_calc_face_tangent(&self, l: LoopId) -> [f32; 3];
    /// `BM_edge_calc_face_angle_ex`: dihedral angle or `fallback`.
    fn bm_edge_calc_face_angle_ex(&self, e: EdgeId, fallback: f32) -> f32;
    /// `BM_edge_calc_face_angle` (fallback: 90 degrees).
    fn bm_edge_calc_face_angle(&self, e: EdgeId) -> f32;
    /// `BM_edge_calc_face_angle_signed_ex`: sign from convexity.
    fn bm_edge_calc_face_angle_signed_ex(&self, e: EdgeId, fallback: f32) -> f32;
    /// `BM_edge_calc_face_angle_with_imat3_ex`.
    fn bm_edge_calc_face_angle_with_imat3_ex(&self, e: EdgeId, imat3: &[[f32; 3]; 3], fallback: f32) -> f32;
    /// `BM_edge_calc_face_angle_with_imat3`.
    fn bm_edge_calc_face_angle_with_imat3(&self, e: EdgeId, imat3: &[[f32; 3]; 3]) -> f32;
    /// `BM_edge_calc_face_angle_signed`.
    fn bm_edge_calc_face_angle_signed(&self, e: EdgeId) -> f32;
    /// `BM_edge_calc_face_tangent`.
    fn bm_edge_calc_face_tangent(&self, e: EdgeId, e_loop: LoopId) -> [f32; 3];
    /// `BM_vert_calc_edge_angle`: pi minus the angle at a 2-edge vertex.
    fn bm_vert_calc_edge_angle(&self, v: VertId) -> f32;
    /// `BM_vert_calc_edge_angle_ex`.
    fn bm_vert_calc_edge_angle_ex(&self, v: VertId, fallback: f32) -> f32;
    /// `BM_vert_calc_shell_factor`: solidify shell factor at the vertex.
    fn bm_vert_calc_shell_factor(&self, v: VertId) -> f32;
    /// `BM_vert_calc_shell_factor_with_coincident_neighbors`.
    fn bm_vert_calc_shell_factor_with_coincident_neighbors(&self, v: VertId) -> f32;
    /// `BM_vert_calc_shell_factor_ex`: explicit normal, flagged faces.
    fn bm_vert_calc_shell_factor_ex(&self, v: VertId, no: [f32; 3], hflag: u8) -> f32;
    /// `BM_vert_calc_shell_factor_with_coincident_neighbors_ex`.
    fn bm_vert_calc_shell_factor_with_coincident_neighbors_ex(&self, v: VertId, no: [f32; 3], hflag: u8) -> f32;
    /// `BM_vert_calc_median_tagged_edge_length`: mean length over all
    /// incident edges, summing only tagged neighbours (upstream quirk).
    fn bm_vert_calc_median_tagged_edge_length(&self, v: VertId) -> f32;
    /// `BM_face_find_shortest_loop`.
    fn bm_face_find_shortest_loop(&self, f: FaceId) -> LoopId;
    /// `BM_face_find_longest_loop`.
    fn bm_face_find_longest_loop(&self, f: FaceId) -> LoopId;

    /* Existence */
    /// `BM_edge_exists`: first edge between the verts (doubles possible).
    fn bm_edge_exists(&self, v_a: VertId, v_b: VertId) -> Option<EdgeId>;
    /// `BM_edge_find_double`: another edge with the same endpoints.
    fn bm_edge_find_double(&self, e: EdgeId) -> Option<EdgeId>;
    /// `BM_face_exists`: face with exactly these verts, either winding.
    fn bm_face_exists(&self, verts: &[VertId]) -> Option<FaceId>;
    /// `BM_face_exists_subset_from_face`: face matching the `l_a..l_b`
    /// subset of their face, of length `f_len`.
    fn bm_face_exists_subset_from_face(&self, l_a: LoopId, l_b: LoopId, f_len: usize) -> Option<FaceId>;
    /// `BM_face_find_double`.
    fn bm_face_find_double(&self, f: FaceId) -> Option<FaceId>;
    /// `BM_face_exists_multi`: boundary is already filled by faces.
    fn bm_face_exists_multi(&mut self, verts: &[VertId], edges: &[EdgeId]) -> bool;
    /// `BM_face_exists_multi_edge`.
    fn bm_face_exists_multi_edge(&mut self, edges: &[EdgeId]) -> bool;
    /// `BM_face_exists_overlap`: face containing all of `verts`.
    fn bm_face_exists_overlap(&mut self, verts: &[VertId]) -> Option<FaceId>;
    /// `BM_face_exists_overlap_subset`: a face wholly inside `verts`.
    fn bm_face_exists_overlap_subset(&mut self, verts: &[VertId]) -> bool;

    /* Sharing */
    /// `BM_face_share_face_count`: faces sharing an edge with both.
    fn bm_face_share_face_count(&self, f_a: FaceId, f_b: FaceId) -> i32;
    /// `BM_face_share_edge_count`.
    fn bm_face_share_edge_count(&self, f_a: FaceId, f_b: FaceId) -> i32;
    /// `BM_face_share_vert_count`.
    fn bm_face_share_vert_count(&self, f_a: FaceId, f_b: FaceId) -> i32;
    /// `BM_face_share_face_check`.
    fn bm_face_share_face_check(&self, f_a: FaceId, f_b: FaceId) -> bool;
    /// `BM_face_share_edge_check`.
    fn bm_face_share_edge_check(&self, f_a: FaceId, f_b: FaceId) -> bool;
    /// `BM_face_share_vert_check`.
    fn bm_face_share_vert_check(&self, f_a: FaceId, f_b: FaceId) -> bool;
    /// `BM_loop_share_edge_check` (loops share a vertex).
    fn bm_loop_share_edge_check(&self, l_a: LoopId, l_b: LoopId) -> bool;
    /// `BM_edge_share_face_check`.
    fn bm_edge_share_face_check(&self, e1: EdgeId, e2: EdgeId) -> bool;
    /// `BM_edge_share_quad_check`.
    fn bm_edge_share_quad_check(&self, e1: EdgeId, e2: EdgeId) -> bool;
    /// `BM_edge_share_vert_check`.
    fn bm_edge_share_vert_check(&self, e1: EdgeId, e2: EdgeId) -> bool;
    /// `BM_edge_share_vert`: the common endpoint, if any.
    fn bm_edge_share_vert(&self, e1: EdgeId, e2: EdgeId) -> Option<VertId>;
    /// `BM_edge_vert_share_loop`: loop of the edge at vertex `v`.
    fn bm_edge_vert_share_loop(&self, l: LoopId, v: VertId) -> LoopId;
    /// `BM_face_vert_share_loop`.
    fn bm_face_vert_share_loop(&self, f: FaceId, v: VertId) -> Option<LoopId>;
    /// `BM_face_edge_share_loop`.
    fn bm_face_edge_share_loop(&self, f: FaceId, e: EdgeId) -> Option<LoopId>;
    /// `BM_edge_ordered_verts`: endpoints in the edge loop's order.
    fn bm_edge_ordered_verts(&self, e: EdgeId) -> (VertId, VertId);
    /// `BM_edge_ordered_verts_ex`: ordered by the given loop.
    fn bm_edge_ordered_verts_ex(&self, e: EdgeId, edge_loop: LoopId) -> (VertId, VertId);

    /* Flag tests */
    /// `BM_vert_is_all_edge_flag_test`.
    fn bm_vert_is_all_edge_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool;
    /// `BM_vert_is_all_face_flag_test`.
    fn bm_vert_is_all_face_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool;
    /// `BM_edge_is_all_face_flag_test`.
    fn bm_edge_is_all_face_flag_test(&self, e: EdgeId, hflag: u8, respect_hide: bool) -> bool;
    /// `BM_edge_is_any_vert_flag_test`.
    fn bm_edge_is_any_vert_flag_test(&self, e: EdgeId, hflag: u8) -> bool;
    /// `BM_edge_is_any_face_flag_test`.
    fn bm_edge_is_any_face_flag_test(&self, e: EdgeId, hflag: u8) -> bool;
    /// `BM_face_is_any_vert_flag_test`.
    fn bm_face_is_any_vert_flag_test(&self, f: FaceId, hflag: u8) -> bool;
    /// `BM_face_is_any_edge_flag_test`.
    fn bm_face_is_any_edge_flag_test(&self, f: FaceId, hflag: u8) -> bool;
    /// `BM_edge_is_any_face_len_test`.
    fn bm_edge_is_any_face_len_test(&self, e: EdgeId, len: usize) -> bool;
    /// `BM_face_is_normal_valid`: stored normal matches a fresh calculation.
    fn bm_face_is_normal_valid(&self, f: FaceId) -> bool;

    /* Whole mesh */
    /// `BM_mesh_calc_volume`: signed or absolute enclosed volume.
    fn bm_mesh_calc_volume(&self, is_signed: bool) -> f64;
    /// `BM_mesh_calc_face_groups`: connected face groups. Fills
    /// `groups_array` with face indices and returns (start, length) pairs.
    /// `hflag_test` 0 means all faces; `htype_step` is `BM_VERT`/`BM_EDGE`.
    fn bm_mesh_calc_face_groups(
        &mut self,
        groups_array: &mut [i32],
        filter_fn: Option<&dyn Fn(LoopId) -> bool>,
        filter_pair_fn: Option<&dyn Fn(LoopId, LoopId) -> bool>,
        hflag_test: u8,
        htype_step: u8,
    ) -> Vec<[i32; 2]>;
    /// `BM_mesh_calc_edge_groups`: connected edge groups over verts.
    fn bm_mesh_calc_edge_groups(
        &mut self,
        groups_array: &mut [i32],
        filter_fn: Option<&dyn Fn(VertId) -> bool>,
        hflag_test: u8,
    ) -> Vec<[i32; 2]>;
    /// `BM_mesh_calc_edge_groups_as_arrays`: loose parts as vert/edge/face
    /// arrays plus per-group (verts, edges, faces) counts.
    fn bm_mesh_calc_edge_groups_as_arrays(
        &mut self,
        verts: &mut Vec<VertId>,
        edges: &mut Vec<EdgeId>,
        faces: &mut Vec<FaceId>,
    ) -> Vec<[i32; 3]>;
}

/// `bmesh_subd_falloff_calc`: shape a 0..1 falloff value. Declared with
/// the queries upstream though it is a plain function; implemented here.
pub fn bmesh_subd_falloff_calc(falloff: SubdFalloff, val: f32) -> f32 {
    match falloff {
        SubdFalloff::Smooth => 3.0 * val * val - 2.0 * val * val * val,
        SubdFalloff::Sphere => (2.0 * val - val * val).sqrt(),
        SubdFalloff::Root => val.sqrt(),
        SubdFalloff::Sharp => val * val,
        SubdFalloff::Lin => val,
        SubdFalloff::InvSquare => val * (2.0 - val),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falloff_endpoints_and_midpoints() {
        for kind in [SubdFalloff::Smooth, SubdFalloff::Sphere, SubdFalloff::Root,
                     SubdFalloff::Sharp, SubdFalloff::Lin, SubdFalloff::InvSquare] {
            assert_eq!(bmesh_subd_falloff_calc(kind, 0.0), 0.0);
            assert!((bmesh_subd_falloff_calc(kind, 1.0) - 1.0).abs() < 1e-6);
        }
        assert!((bmesh_subd_falloff_calc(SubdFalloff::Smooth, 0.5) - 0.5).abs() < 1e-6);
        assert!((bmesh_subd_falloff_calc(SubdFalloff::Sharp, 0.5) - 0.25).abs() < 1e-6);
        assert_eq!(SubdFalloff::InvSquare as i32, 7);
    }
}
