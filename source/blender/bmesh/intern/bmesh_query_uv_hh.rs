//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_query_uv.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! UV queries over a face's loops. Implementation is
//! `bmesh_query_uv_cc.rs`. A `cd_loop_uv_offset` of -1 means "no layer",
//! exactly as upstream; offsets index the loop custom-data block.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_query_uv.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

/// Custom-data offsets of a UV map and its pin layer (`BMUVOffsets`,
/// defined upstream in `BKE_customdata.hh`). -1 means the layer is absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmUvOffsets {
    pub uv: i32,
    pub pin: i32,
}

/// `BMUVOFFSETS_NONE`: all values reference no layers.
pub const BM_UV_OFFSETS_NONE: BmUvOffsets = BmUvOffsets { uv: -1, pin: -1 };

impl BmUvOffsets {
    pub fn is_none(&self) -> bool {
        *self == BM_UV_OFFSETS_NONE
    }
}

/// UV query operations a mesh type provides.
pub trait BMeshQueryUv {
    /// `BM_uv_map_offsets_from_layer`: offsets for the `layer`-th UV map
    /// (0 is the first), or [`BM_UV_OFFSETS_NONE`] when not found.
    fn bm_uv_map_offsets_from_layer(&self, layer: i32) -> BmUvOffsets;
    /// `BM_uv_map_offsets_get`: offsets for the active UV map and the
    /// layers used for user interaction with it.
    fn bm_uv_map_offsets_get(&self) -> BmUvOffsets;
    /// `BM_loop_uv_calc_edge_length_squared`. Declared upstream but defined
    /// nowhere in the tree at this commit; kept for interface parity.
    fn bm_loop_uv_calc_edge_length_squared(&self, l: LoopId, cd_loop_uv_offset: i32) -> f32;
    /// `BM_loop_uv_calc_edge_length`. Same upstream status as above.
    fn bm_loop_uv_calc_edge_length(&self, l: LoopId, cd_loop_uv_offset: i32) -> f32;
    /// `BM_face_uv_calc_center_median_weighted`: UV center weighted by
    /// edge length. `aspect` scales coordinates while weighting (correct
    /// weighting needs the true aspect) and is divided back out.
    fn bm_face_uv_calc_center_median_weighted(
        &self,
        f: FaceId,
        aspect: [f32; 2],
        cd_loop_uv_offset: i32,
    ) -> [f32; 2];
    /// `BM_face_uv_calc_center_median`.
    fn bm_face_uv_calc_center_median(&self, f: FaceId, cd_loop_uv_offset: i32) -> [f32; 2];
    /// `BM_face_uv_calc_cross`: UV cross product; sign gives the winding.
    fn bm_face_uv_calc_cross(&self, f: FaceId, cd_loop_uv_offset: i32) -> f32;
    /// `BM_face_uv_minmax`: grow initialized min/max by the face UVs.
    fn bm_face_uv_minmax(&self, f: FaceId, min: &mut [f32; 2], max: &mut [f32; 2], cd_loop_uv_offset: i32);
    /// `BM_loop_uv_share_edge_check_with_limit`. Declared upstream but
    /// defined nowhere in the tree at this commit.
    fn bm_loop_uv_share_edge_check_with_limit(
        &self,
        l_a: LoopId,
        l_b: LoopId,
        limit: [f32; 2],
        cd_loop_uv_offset: i32,
    ) -> bool;
    /// `BM_loop_uv_share_edge_check`: loops sharing an edge also share UVs.
    fn bm_loop_uv_share_edge_check(&self, l_a: LoopId, l_b: LoopId, cd_loop_uv_offset: i32) -> bool;
    /// `BM_edge_uv_share_vert_check`: loops sharing a vertex (across edge
    /// `e`) also share UVs at both ends.
    fn bm_edge_uv_share_vert_check(
        &self,
        e: EdgeId,
        l_a: LoopId,
        l_b: LoopId,
        cd_loop_uv_offset: i32,
    ) -> bool;
    /// `BM_loop_uv_share_vert_check`: loops sharing a vertex share its UV.
    fn bm_loop_uv_share_vert_check(&self, l_a: LoopId, l_b: LoopId, cd_loop_uv_offset: i32) -> bool;
    /// `BM_face_uv_point_inside_test`: is `co` inside the UV face?
    fn bm_face_uv_point_inside_test(&self, f: FaceId, co: [f32; 2], cd_loop_uv_offset: i32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_offsets() {
        assert!(BM_UV_OFFSETS_NONE.is_none());
        assert!(!BmUvOffsets { uv: 0, pin: -1 }.is_none());
        assert_eq!(BM_UV_OFFSETS_NONE.uv, -1);
        assert_eq!(BM_UV_OFFSETS_NONE.pin, -1);
    }
}
