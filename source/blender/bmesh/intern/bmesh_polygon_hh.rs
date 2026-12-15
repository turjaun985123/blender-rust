//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_polygon.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Face geometry declarations: normals, area, perimeter, tangents,
//! centers, tessellation, triangulation and split checks. Implementation
//! is `bmesh_polygon_cc.rs`. Elements are arena indices; out-parameters
//! become return values. Upstream's forward-declared `Heap`, `LinkNode`
//! and `MemArena` scratch types are represented by plain owned buffers
//! (`Vec`) in the signatures that used them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_polygon.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 306;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// Quad diagonal choice (`MOD_TRIANGULATE_QUAD_*` values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TriangulateQuadMethod {
    Beauty = 0,
    Fixed = 1,
    Alternate = 2,
    ShortEdge = 3,
    LongEdge = 4,
}

/// Ngon triangulation choice (`MOD_TRIANGULATE_NGON_*` values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum TriangulateNgonMethod {
    Beauty = 0,
    EarClip = 1,
}

/// Result of `BM_face_triangulate`: faces/edges created, plus duplicates
/// the caller must de-duplicate (upstream `r_faces_double` list).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TriangulateResult {
    pub faces_new: Vec<FaceId>,
    pub edges_new: Vec<EdgeId>,
    pub faces_double: Vec<FaceId>,
}

/// Face-geometry operations a mesh type provides.
pub trait BMeshPolygon {
    /// `BM_face_calc_tessellation`: loops plus triangle index triples into
    /// them. `use_fixed_quad` always splits a quad along 0->2.
    fn bm_face_calc_tessellation(&self, f: FaceId, use_fixed_quad: bool)
        -> (Vec<LoopId>, Vec<[u32; 3]>);
    /// `BM_face_calc_point_in_face`: a point inside the face.
    fn bm_face_calc_point_in_face(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_normal`: (length before normalization, unit normal).
    fn bm_face_calc_normal(&self, f: FaceId) -> (f32, [f32; 3]);
    /// `BM_face_calc_normal_vcos`: same, with caller vertex positions
    /// indexed by vertex index.
    fn bm_face_calc_normal_vcos(&self, f: FaceId, vertex_cos: &[[f32; 3]]) -> (f32, [f32; 3]);
    /// `BM_verts_calc_normal_from_cloud_ex`: (normal, center, tangent index).
    fn bm_verts_calc_normal_from_cloud_ex(&self, verts: &[VertId])
        -> ([f32; 3], [f32; 3], usize);
    /// `BM_verts_calc_normal_from_cloud`.
    fn bm_verts_calc_normal_from_cloud(&self, verts: &[VertId]) -> [f32; 3] {
        self.bm_verts_calc_normal_from_cloud_ex(verts).0
    }
    /// `BM_face_calc_normal_subset`: normal of the loop range first..=last.
    fn bm_face_calc_normal_subset(&self, first: LoopId, last: LoopId) -> (f32, [f32; 3]);
    /// `BM_face_calc_area`.
    fn bm_face_calc_area(&self, f: FaceId) -> f32;
    /// `BM_face_calc_area_with_mat3`: area after a 3x3 transform (rows).
    fn bm_face_calc_area_with_mat3(&self, f: FaceId, mat3: &[[f32; 3]; 3]) -> f32;
    /// `BM_face_calc_area_uv_signed` for the UV layer at `cd_loop_uv_offset`.
    fn bm_face_calc_area_uv_signed(&self, f: FaceId, cd_loop_uv_offset: i32) -> f32;
    /// `BM_face_calc_area_uv`.
    fn bm_face_calc_area_uv(&self, f: FaceId, cd_loop_uv_offset: i32) -> f32 {
        self.bm_face_calc_area_uv_signed(f, cd_loop_uv_offset).abs()
    }
    /// `BM_face_calc_perimeter`.
    fn bm_face_calc_perimeter(&self, f: FaceId) -> f32;
    /// `BM_face_calc_perimeter_with_mat3`.
    fn bm_face_calc_perimeter_with_mat3(&self, f: FaceId, mat3: &[[f32; 3]; 3]) -> f32;
    /// `BM_face_calc_tangent_from_edge`: longest-edge tangent.
    fn bm_face_calc_tangent_from_edge(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_tangent_pair_from_edge`.
    fn bm_face_calc_tangent_pair_from_edge(&self, f: FaceId) -> ([f32; 3], [f32; 3]);
    /// `BM_face_calc_tangent_from_edge_pair`: two longest disconnected edges.
    fn bm_face_calc_tangent_from_edge_pair(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_tangent_from_edge_diagonal`: edge farthest from a vert.
    fn bm_face_calc_tangent_from_edge_diagonal(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_tangent_from_vert_diagonal`: longest vert distance.
    fn bm_face_calc_tangent_from_vert_diagonal(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_tangent_auto`: a meaningful in-face direction;
    /// callers must not depend on the exact method.
    fn bm_face_calc_tangent_auto(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_tangent_pair_auto`: two tangents, for when one fails.
    fn bm_face_calc_tangent_pair_auto(&self, f: FaceId) -> ([f32; 3], [f32; 3]);
    /// `BM_face_calc_center_bounds`: bounding-box center.
    fn bm_face_calc_center_bounds(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_center_bounds_vcos`.
    fn bm_face_calc_center_bounds_vcos(&self, f: FaceId, vert_positions: &[[f32; 3]]) -> [f32; 3];
    /// `BM_face_calc_center_median`: mean of the corners.
    fn bm_face_calc_center_median(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_center_median_vcos`.
    fn bm_face_calc_center_median_vcos(&self, f: FaceId, vert_positions: &[[f32; 3]]) -> [f32; 3];
    /// `BM_face_calc_center_median_weighted`: edge-length weighted mean.
    fn bm_face_calc_center_median_weighted(&self, f: FaceId) -> [f32; 3];
    /// `BM_face_calc_bounds_expand`: grow initialized min/max by the face.
    fn bm_face_calc_bounds_expand(&self, f: FaceId, min: &mut [f32; 3], max: &mut [f32; 3]);
    /// `BM_face_normal_update`: store the calculated normal on the face.
    fn bm_face_normal_update(&mut self, f: FaceId);
    /// `BM_edge_normals_update`: incident faces, then both endpoint verts.
    fn bm_edge_normals_update(&mut self, e: EdgeId);
    /// `BM_vert_calc_normal_ex`: only faces whose header flag matches
    /// `hflag`; `None` when no such face contributes.
    fn bm_vert_calc_normal_ex(&self, v: VertId, hflag: u8) -> Option<[f32; 3]>;
    /// `BM_vert_calc_normal`.
    fn bm_vert_calc_normal(&self, v: VertId) -> Option<[f32; 3]>;
    /// `BM_vert_normal_update`: store the vertex normal.
    fn bm_vert_normal_update(&mut self, v: VertId);
    /// `BM_vert_normal_update_all`: also refresh incident face normals.
    fn bm_vert_normal_update_all(&mut self, v: VertId);
    /// `BM_face_normal_flip_ex`: reverse winding (and multires loop data
    /// when `use_loop_mdisp_flip`), then negate the stored normal.
    fn bm_face_normal_flip_ex(&mut self, f: FaceId, cd_loop_mdisp_offset: i32, use_loop_mdisp_flip: bool);
    /// `BM_face_normal_flip`.
    fn bm_face_normal_flip(&mut self, f: FaceId);
    /// `BM_face_point_inside_test`: best-axis projection containment test.
    fn bm_face_point_inside_test(&self, f: FaceId, co: [f32; 3]) -> bool;
    /// `BM_face_triangulate`: split a quad/ngon into triangles in place.
    /// New-face count is almost always `len - 3`; duplicates are reported
    /// for the caller to resolve. `use_tag` tags new faces/edges.
    fn bm_face_triangulate(
        &mut self,
        f: FaceId,
        quad_method: TriangulateQuadMethod,
        ngon_method: TriangulateNgonMethod,
        use_tag: bool,
    ) -> TriangulateResult;
    /// `BM_face_splits_check_legal`: null out (here: `None`) split pairs
    /// that are concave, cross the boundary, or cross an earlier split.
    fn bm_face_splits_check_legal(&mut self, f: FaceId, loops: &mut [Option<[LoopId; 2]>]);
    /// `BM_face_splits_check_optimal`: null splits that are not the most
    /// optimal connection between their verts (correctness not checked).
    fn bm_face_splits_check_optimal(&self, f: FaceId, loops: &mut [Option<[LoopId; 2]>]);
    /// `BM_face_as_array_vert_tri` (face must be a triangle).
    fn bm_face_as_array_vert_tri(&self, f: FaceId) -> [VertId; 3];
    /// `BM_face_as_array_vert_quad` (face must be a quad).
    fn bm_face_as_array_vert_quad(&self, f: FaceId) -> [VertId; 4];
    /// `BM_face_as_array_loop_tri`.
    fn bm_face_as_array_loop_tri(&self, f: FaceId) -> [LoopId; 3];
    /// `BM_face_as_array_loop_quad`.
    fn bm_face_as_array_loop_quad(&self, f: FaceId) -> [LoopId; 4];
    /// `BM_vert_tri_calc_tangent_from_edge`: most-unique-edge tangent.
    fn bm_vert_tri_calc_tangent_from_edge(&self, verts: [VertId; 3]) -> [f32; 3];
    /// `BM_vert_tri_calc_tangent_pair_from_edge`.
    fn bm_vert_tri_calc_tangent_pair_from_edge(&self, verts: [VertId; 3]) -> ([f32; 3], [f32; 3]);
    /// `BM_vert_tri_calc_tangent_edge_pair`: unique-edge center to opposite.
    fn bm_vert_tri_calc_tangent_edge_pair(&self, verts: [VertId; 3]) -> [f32; 3];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_values_match_upstream() {
        assert_eq!(TriangulateQuadMethod::Beauty as i32, 0);
        assert_eq!(TriangulateQuadMethod::Fixed as i32, 1);
        assert_eq!(TriangulateQuadMethod::LongEdge as i32, 4);
        assert_eq!(TriangulateNgonMethod::Beauty as i32, 0);
        assert_eq!(TriangulateNgonMethod::EarClip as i32, 1);
    }

    #[test]
    fn triangulate_result_defaults_empty() {
        let result = TriangulateResult::default();
        assert!(result.faces_new.is_empty());
        assert!(result.edges_new.is_empty());
        assert!(result.faces_double.is_empty());
    }
}
