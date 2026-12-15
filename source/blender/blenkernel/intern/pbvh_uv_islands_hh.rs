//! UV-island data model for paint-BVH pixel extraction.
//!
//! Primitives sharing a UV edge belong to one island. Polygons enter
//! as corner triangles. This header unit owns the types and the
//! geometry queries that need only the island itself; construction,
//! border extraction/extension and mask rasterization are in the
//! companion `.cc` unit. Linked border edges use indices instead of
//! pointers, so an island stays a plain owned value.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pbvh_uv_islands.hh";
pub const ORIGINAL_LINES: usize = 311;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];

/// Input geometry flattened for island work: faces as corner ranges,
/// corner triangles, and per-corner UVs.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    /// Face corner offsets, `faces.len() - 1` faces.
    pub face_offsets: Vec<i32>,
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub mesh_edges: Vec<[i32; 2]>,
    pub uv_map: Vec<Float2>,
    pub vert_positions: Vec<Float3>,
    /// Grouped faces per vertex: offsets + indices.
    pub vert_to_face_offsets: Vec<i32>,
    pub vert_to_face_indices: Vec<i32>,
    /// Grouped faces per mesh edge.
    pub edge_to_face_offsets: Vec<i32>,
    pub edge_to_face_indices: Vec<i32>,
    /// Island id per corner triangle.
    pub uv_island_ids: Vec<i32>,
    pub uv_island_len: i64,
    /// Per mesh edge: is it an island border?
    pub uv_edge_is_border: Vec<bool>,
}

impl MeshData {
    pub fn faces_num(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
    pub fn edge_faces(&self, edge: usize) -> &[i32] {
        let (a, b) = (self.edge_to_face_offsets[edge] as usize,
                      self.edge_to_face_offsets[edge + 1] as usize);
        &self.edge_to_face_indices[a..b]
    }
    pub fn vert_faces(&self, vert: usize) -> &[i32] {
        let (a, b) = (self.vert_to_face_offsets[vert] as usize,
                      self.vert_to_face_offsets[vert + 1] as usize);
        &self.vert_to_face_indices[a..b]
    }
    pub fn is_edge_manifold(&self, edge: usize) -> bool {
        self.edge_faces(edge).len() == 2
    }
    /// Corner triangles of a face: fan triangulation count is
    /// `corners - 2`, stored consecutively in `corner_tris` by the
    /// builder; here we recompute the range from corner counts.
    pub fn face_tri_range(&self, face: usize) -> std::ops::Range<usize> {
        let start: usize = (0..face)
            .map(|f| self.face_range(f).len().saturating_sub(2)).sum();
        start..start + self.face_range(face).len().saturating_sub(2)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVVert {
    pub vert: i32,
    pub uv: Float2,
    /// Indices of UV edges touching this vertex (within its island).
    pub uv_edges: Vec<i32>,
    pub is_border: bool,
    pub is_extended: bool,
}
impl UVVert {
    pub fn new() -> Self { Self { vert: -1, ..Default::default() } }
    pub fn from_corner(mesh: &MeshData, corner: usize) -> Self {
        Self { vert: mesh.corner_verts[corner], uv: mesh.uv_map[corner],
               uv_edges: Vec::new(), is_border: false, is_extended: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVEdge {
    pub verts: [i32; 2], // indices into island.uv_verts
    pub uv_primitive_indices: Vec<i32>,
    pub is_border: bool,
}
impl UVEdge {
    pub fn has_same_verts(&self, island: &UVIsland, edge: [i32; 2]) -> bool {
        // Compare mesh-vertex identity, not island-local indices:
        // two UV verts can denote the same mesh vertex at a seam.
        let a = island.uv_verts[self.verts[0] as usize].vert;
        let b = island.uv_verts[self.verts[1] as usize].vert;
        (a == edge[0] && b == edge[1]) || (a == edge[1] && b == edge[0])
    }
    pub fn get_other_uv_vert(&self, vert: i32) -> Option<i32> {
        if self.verts[0] == vert { Some(self.verts[1]) }
        else if self.verts[1] == vert { Some(self.verts[0]) } else { None }
    }
    pub fn length(&self, island: &UVIsland) -> f32 {
        let a = island.uv_verts[self.verts[0] as usize].uv;
        let b = island.uv_verts[self.verts[1] as usize].uv;
        ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2)).sqrt()
    }
}

#[derive(Clone, Debug)]
pub struct UVPrimitive {
    /// Index of the corner triangle in the original mesh.
    pub primitive_i: i32,
    pub edges: [i32; 3], // indices into island.uv_edges
}
impl UVPrimitive {
    pub fn new(primitive_i: i32) -> Self { Self { primitive_i, edges: [-1; 3] } }
    /// UV vert of this primitive matching mesh corner position `k`
    /// (0..3) of its corner triangle.
    pub fn get_uv_vert(&self, island: &UVIsland, mesh: &MeshData, k: usize) -> Option<i32> {
        let corner = mesh.corner_tris[self.primitive_i as usize][k] as usize;
        let (vert, uv) = (mesh.corner_verts[corner], mesh.uv_map[corner]);
        self.uv_verts(island).into_iter()
            .find(|&v| { let u = &island.uv_verts[v as usize];
                         u.vert == vert && u.uv == uv })
    }
    pub fn uv_verts(&self, island: &UVIsland) -> Vec<i32> {
        let mut out = Vec::with_capacity(3);
        for &e in &self.edges {
            if e < 0 { continue; }
            for v in island.uv_edges[e as usize].verts {
                if !out.contains(&v) { out.push(v); }
            }
        }
        out
    }
    pub fn get_uv_edge(&self, island: &UVIsland, v1: i32, v2: i32) -> Option<i32> {
        self.edges.iter().copied().filter(|&e| e >= 0).find(|&e| {
            let vs = island.uv_edges[e as usize].verts;
            (vs[0] == v1 && vs[1] == v2) || (vs[0] == v2 && vs[1] == v1)
        })
    }
    pub fn get_uv_edge_by_uv(&self, island: &UVIsland, uv1: Float2, uv2: Float2) -> Option<i32> {
        self.edges.iter().copied().filter(|&e| e >= 0).find(|&e| {
            let vs = island.uv_edges[e as usize].verts;
            let (a, b) = (island.uv_verts[vs[0] as usize].uv,
                          island.uv_verts[vs[1] as usize].uv);
            (a == uv1 && b == uv2) || (a == uv2 && b == uv1)
        })
    }
    pub fn contains_uv_vert(&self, island: &UVIsland, v: i32) -> bool {
        self.uv_verts(island).contains(&v)
    }
    pub fn get_other_uv_vert(&self, island: &UVIsland, v1: i32, v2: i32) -> Option<i32> {
        self.uv_verts(island).into_iter().find(|&v| v != v1 && v != v2)
    }
}

#[derive(Clone, Debug)]
pub struct UVBorderEdge {
    pub uv_edge_i: i32,
    pub uv_primitive: i32, // index into island.uv_primitives
    pub reverse_order: bool,
    pub removed: bool,
    pub prev: Option<usize>, // index within the owning border list
    pub next: Option<usize>,
    pub border_index: i64,
    /// Stable tie-break id for priority queues.
    pub order: i64,
}
impl UVBorderEdge {
    pub fn new(uv_edge_i: i32, uv_primitive: i32) -> Self {
        Self { uv_edge_i, uv_primitive, reverse_order: false, removed: false,
               prev: None, next: None, border_index: -1, order: -1 }
    }
    pub fn get_uv_vert(&self, island: &UVIsland, index: usize) -> i32 {
        let vs = island.uv_edges[self.uv_edge_i as usize].verts;
        vs[if self.reverse_order { 1 - index } else { index }]
    }
    pub fn get_other_uv_vert(&self, island: &UVIsland) -> Option<i32> {
        let prim = &island.uv_primitives[self.uv_primitive as usize];
        prim.get_other_uv_vert(island, self.get_uv_vert(island, 0),
                               self.get_uv_vert(island, 1))
    }
    pub fn is_extendable(&self, island: &UVIsland) -> bool {
        !self.removed
            && !island.uv_verts[self.get_uv_vert(island, 0) as usize].is_extended
            && !island.uv_verts[self.get_uv_vert(island, 1) as usize].is_extended
    }
    pub fn length(&self, island: &UVIsland) -> f32 {
        island.uv_edges[self.uv_edge_i as usize].length(island)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UVBorderCorner {
    pub first: usize,  // border-edge indices within one border list
    pub second: usize,
    pub angle: f32,
}
impl UVBorderCorner {
    pub fn new(first: usize, second: usize, angle: f32) -> Self {
        Self { first, second, angle }
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVBorder {
    pub edges: Vec<UVBorderEdge>,
    /// Edges appended by border extension.
    pub edges_extend_border: Vec<UVBorderEdge>,
}
impl UVBorder {
    /// Signed area of the border polygon in UV space.
    pub fn signed_area(&self, island: &UVIsland) -> f32 {
        let mut area = 0.0;
        for e in &self.edges {
            let a = island.uv_verts[e.get_uv_vert(island, 0) as usize].uv;
            let b = island.uv_verts[e.get_uv_vert(island, 1) as usize].uv;
            area += a[0] * b[1] - b[0] * a[1];
        }
        area * 0.5
    }
    pub fn is_ccw(&self, island: &UVIsland) -> bool { self.signed_area(island) > 0.0 }
    pub fn flip_order(&mut self) {
        self.edges.reverse();
        for e in &mut self.edges { e.reverse_order = !e.reverse_order; }
    }
    /// Turn edges into a doubly linked ring via prev/next indices.
    pub fn setup_links(&mut self, border_index: i64) {
        let n = self.edges.len();
        for i in 0..n {
            self.edges[i].border_index = border_index;
            self.edges[i].prev = if n > 0 { Some((i + n - 1) % n) } else { None };
            self.edges[i].next = if n > 0 { Some((i + 1) % n) } else { None };
        }
    }
    /// Outside angle at the shared vertex of `edge` and its successor.
    pub fn outside_angle(&self, island: &UVIsland, edge_index: usize) -> f32 {
        let n = self.edges.len();
        if n < 2 { return 0.0; }
        let cur = &self.edges[edge_index];
        let nxt = &self.edges[(edge_index + 1) % n];
        let p = island.uv_verts[cur.get_uv_vert(island, 1) as usize].uv;
        let a = island.uv_verts[cur.get_uv_vert(island, 0) as usize].uv;
        let b = island.uv_verts[nxt.get_uv_vert(island, 1) as usize].uv;
        let (u, v) = ([a[0]-p[0], a[1]-p[1]], [b[0]-p[0], b[1]-p[1]]);
        let cross = u[0]*v[1] - u[1]*v[0];
        let dot = u[0]*v[0] + u[1]*v[1];
        std::f32::consts::PI - cross.atan2(dot)
    }
}

#[derive(Clone, Debug, Default)]
pub struct UVIsland {
    pub id: i32,
    pub uv_verts: Vec<UVVert>,
    pub uv_edges: Vec<UVEdge>,
    pub uv_primitives: Vec<UVPrimitive>,
    pub num_original_primitives: i64,
    pub borders: Vec<UVBorder>,
    /// Mesh vert -> island UV verts denoting it.
    pub uv_vert_lookup: HashMap<i32, Vec<i32>>,
}
impl UVIsland {
    pub fn lookup_vert(&self, vert: &UVVert) -> Option<i32> {
        self.uv_vert_lookup.get(&vert.vert)?.iter().copied()
            .find(|&i| self.uv_verts[i as usize].uv == vert.uv)
    }
    pub fn lookup_or_create_vert(&mut self, vert: UVVert) -> i32 {
        if let Some(i) = self.lookup_vert(&vert) { return i; }
        let i = self.uv_verts.len() as i32;
        self.uv_vert_lookup.entry(vert.vert).or_default().push(i);
        self.uv_verts.push(vert);
        i
    }
    pub fn lookup_edge(&self, edge: &UVEdge) -> Option<i32> {
        self.uv_edges.iter().position(|e| {
            (e.verts[0] == edge.verts[0] && e.verts[1] == edge.verts[1])
                || (e.verts[0] == edge.verts[1] && e.verts[1] == edge.verts[0])
        }).map(|i| i as i32)
    }
    pub fn lookup_or_create_edge(&mut self, edge: UVEdge) -> i32 {
        if let Some(i) = self.lookup_edge(&edge) { return i; }
        let i = self.uv_edges.len() as i32;
        for v in edge.verts {
            self.uv_verts[v as usize].uv_edges.push(i);
        }
        self.uv_edges.push(edge);
        i
    }
}

/// Per-UDIM-tile mask recording which island covers each texel.
#[derive(Clone, Debug)]
pub struct UVIslandsMask {
    pub tiles: Vec<MaskTile>,
}

#[derive(Clone, Debug)]
pub struct MaskTile {
    pub udim_offset: Float2,
    pub tile_resolution: [u16; 2],
    pub mask_resolution: [u16; 2],
    pub mask: Vec<u16>, // island index, 0xffff = empty
}

impl MaskTile {
    pub fn new(udim_offset: Float2, tile_resolution: [u16; 2]) -> Self {
        // Quarter resolution, at least 256 per axis; 0xffff = empty.
        let mask_resolution = [(tile_resolution[0] >> 2).max(256),
                               (tile_resolution[1] >> 2).max(256)];
        Self { udim_offset, tile_resolution, mask_resolution,
               mask: vec![0xffff;
                   mask_resolution[0] as usize * mask_resolution[1] as usize] }
    }
    pub fn contains(&self, uv: Float2) -> bool {
        uv[0] >= self.udim_offset[0] && uv[0] <= self.udim_offset[0] + 1.0
            && uv[1] >= self.udim_offset[1] && uv[1] <= self.udim_offset[1] + 1.0
    }
    pub fn is_masked_xy(&self, island_index: u16, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.mask_resolution[0] as i32
            || y >= self.mask_resolution[1] as i32 { return false; }
        self.mask[y as usize * self.mask_resolution[0] as usize + x as usize] == island_index
    }
    pub fn is_masked(&self, island_index: u16, uv: Float2) -> bool {
        if !self.contains(uv) { return false; }
        let x = ((uv[0] - self.udim_offset[0]) * self.mask_resolution[0] as f32) as i32;
        let y = ((uv[1] - self.udim_offset[1]) * self.mask_resolution[1] as f32) as i32;
        self.is_masked_xy(island_index, x, y)
    }
    pub fn pixel_size_in_uv_space(&self) -> f32 {
        (1.0 / self.tile_resolution[0].max(1) as f32)
            .min(1.0 / self.tile_resolution[1].max(1) as f32)
    }
}

impl UVIslandsMask {
    pub fn add_tile(&mut self, udim_offset: Float2, resolution: [u16; 2]) {
        self.tiles.push(MaskTile::new(udim_offset, resolution));
    }
    pub fn find_tile(&self, uv: Float2) -> Option<&MaskTile> {
        self.tiles.iter().find(|t| t.contains(uv))
    }
    pub fn is_masked(&self, island_index: u16, uv: Float2) -> bool {
        self.find_tile(uv).map_or(false, |t| t.is_masked(island_index, uv))
    }
}
impl Default for UVIslandsMask {
    fn default() -> Self { Self { tiles: Vec::new() } }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn island_with_tri() -> UVIsland {
        let mut isl = UVIsland::default();
        for (vert, uv) in [(0,[0.0,0.0]),(1,[1.0,0.0]),(2,[0.0,1.0])] {
            isl.lookup_or_create_vert(UVVert{vert, uv, ..Default::default()});
        }
        let mut prim = UVPrimitive::new(0);
        for (k, vs) in [[0,1],[1,2],[2,0]].iter().enumerate() {
            prim.edges[k] = isl.lookup_or_create_edge(
                UVEdge{verts:*vs, ..Default::default()});
        }
        isl.uv_primitives.push(prim);
        isl
    }
    #[test]
    fn lookup_dedupes() {
        let mut isl = island_with_tri();
        assert_eq!(isl.lookup_or_create_vert(
            UVVert{vert:1, uv:[1.0,0.0], ..Default::default()}), 1);
        // Same mesh vert, different UV (a seam) is a new UV vert.
        assert_eq!(isl.lookup_or_create_vert(
            UVVert{vert:1, uv:[0.5,0.5], ..Default::default()}), 3);
        assert_eq!(isl.uv_edges.len(), 3);
        assert_eq!(isl.lookup_edge(&UVEdge{verts:[1,0],..Default::default()}), Some(0));
    }
    #[test]
    fn border_ccw_and_flip() {
        let isl = island_with_tri();
        let mut border = UVBorder::default();
        for e in 0..3 { border.edges.push(UVBorderEdge::new(e, 0)); }
        border.setup_links(0);
        assert_eq!(border.edges[0].prev, Some(2));
        assert!(border.is_ccw(&isl));
        border.flip_order();
        assert!(!border.is_ccw(&isl));
    }
    #[test]
    fn mask_tile_lookup() {
        let mut mask = UVIslandsMask::default();
        mask.add_tile([1.0, 0.0], [1024, 1024]);
        mask.tiles[0].mask[25 * 256 + 25] = 7;
        assert!(mask.is_masked(7, [1.1, 0.1]));
        assert!(!mask.is_masked(7, [0.1, 0.1]));
        assert!(!mask.is_masked(3, [1.1, 0.1]));
    }
}
