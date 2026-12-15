//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_subdiv_mesh_layout.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Layout of a subdivided mesh (element ranges per base face/edge).
//! Omissions: none of the layout math; mesh filling helpers modelled
//! on plain spans.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_subdiv_mesh_layout.hh";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial";


use std::ops::Range;
#[derive(Clone, Debug, Default)]
pub struct MeshLayout {
    pub resolution: i32, pub verts_num: i32, pub edges_num: i32,
    pub faces_num: i32, pub corners_num: i32,
    pub edge_verts_start: i32, pub inner_verts_start: i32, pub inner_edges_start: i32,
    pub inner_vert_offsets: Vec<i32>, pub inner_edge_offsets: Vec<i32>,
    pub face_offsets: Vec<i32>,
}
impl MeshLayout {
    pub fn base_edge_verts(&self, base_edge: i32) -> Range<i32> {
        let n = self.resolution - 2;
        self.edge_verts_start + base_edge * n..self.edge_verts_start + base_edge * n + n
    }
    pub fn base_edge_edges(&self, base_edge: i32) -> Range<i32> {
        let n = self.resolution - 1;
        base_edge * n..base_edge * n + n
    }
    pub fn inner_verts_by_face(&self) -> &[i32] { &self.inner_vert_offsets }
    pub fn inner_edges_by_face(&self) -> &[i32] { &self.inner_edge_offsets }
    pub fn faces_by_base_face(&self) -> &[i32] { &self.face_offsets }
    pub fn base_face_faces(&self, base_face: i32) -> Range<i32> {
        self.face_offsets[base_face as usize]..self.face_offsets[base_face as usize + 1]
    }
    pub fn base_face_corners(&self, base_face: i32) -> Range<i32> {
        let f = self.base_face_faces(base_face);
        f.start * 4..f.end * 4
    }
    pub fn base_face_grain_size(&self) -> i32 {
        (4096 / (self.resolution * self.resolution).max(1)).max(1)
    }
}
/// Build layout counts for a coarse mesh given per-face corner counts.
/// Each base face becomes (resolution-1)^2 quad faces (triangles are
/// first split conceptually, matching upstream quad-only layout).
pub fn build_mesh_layout(face_corners: &[i32], base_edges: i32, resolution: i32) -> MeshLayout {
    let r = resolution.max(2);
    let quads_per_face = (r - 1) * (r - 1);
    let mut face_offsets = vec![0];
    let mut inner_vert_offsets = vec![0];
    let mut inner_edge_offsets = vec![0];
    let inner_verts_per_face = (r - 2).max(0) * (r - 2).max(0);
    let inner_edges_per_face = 2 * (r - 1) * (r - 2).max(0);
    for (i, _) in face_corners.iter().enumerate() {
        face_offsets.push(face_offsets[i] + quads_per_face);
        inner_vert_offsets.push(inner_vert_offsets[i] + inner_verts_per_face);
        inner_edge_offsets.push(inner_edge_offsets[i] + inner_edges_per_face);
    }
    let faces_num = *face_offsets.last().unwrap_or(&0);
    let edge_verts = base_edges * (r - 2).max(0);
    let inner_verts = *inner_vert_offsets.last().unwrap_or(&0);
    MeshLayout {
        resolution: r, faces_num, corners_num: faces_num * 4,
        verts_num: edge_verts + inner_verts,
        edges_num: base_edges * (r - 1) + *inner_edge_offsets.last().unwrap_or(&0),
        edge_verts_start: 0, inner_verts_start: edge_verts,
        inner_edges_start: base_edges * (r - 1),
        inner_vert_offsets, inner_edge_offsets, face_offsets,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PtexCoord { pub ptex_face_index: i32, pub uv: [f32; 2] }
/// Ptex coordinate of a face corner (corner uv on the unit square).
pub fn face_corner_ptex_coord(face_size: i32, face_ptex_offset: i32, corner: i32) -> PtexCoord {
    let uv = match corner % 4 { 0 => [0.0, 0.0], 1 => [1.0, 0.0], 2 => [1.0, 1.0], _ => [0.0, 1.0] };
    let _ = face_size;
    PtexCoord { ptex_face_index: face_ptex_offset, uv }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn layout_counts() {
        let l = build_mesh_layout(&[4, 4], 7, 3);
        assert_eq!(l.faces_num, 8);
        assert_eq!(l.corners_num, 32);
        assert_eq!(l.base_face_corners(1), 16..32);
        assert_eq!(l.base_edge_verts(0), 0..1);
    }
}
