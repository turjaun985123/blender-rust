//! Rust port of upstream Blender file `intern/cycles/subd/subpatch.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/subpatch.h";
pub const ORIGINAL_LINES: u32 = 310;
pub const STATUS: &str = "written";

//! SubEdge/SubPatch: tessellation bookkeeping for DiagSplit.
//! Upstream edges are shared pointers; here SubPatch::Edge owns a copy of
//! the SubEdge record (the split.cpp port uses arena indices instead).
pub const DSPLIT_NON_UNIFORM: i32 = -1;
pub const DSPLIT_MAX_DEPTH: i32 = 16;
pub const DSPLIT_MAX_SEGMENTS: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 {
    pub const fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn clamp(self, lo: Float2, hi: Float2) -> Float2 {
        Float2::new(self.x.clamp(lo.x, hi.x), self.y.clamp(lo.y, hi.y))
    }
}
impl std::ops::Add for Float2 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y) } }
impl std::ops::Mul<f32> for Float2 { type Output = Self;
    fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) } }
pub fn interp(a: Float2, b: Float2, t: f32) -> Float2 { a * (1.0 - t) + b * t }
/// util/hash.h hash_uint2 stand-in (integer mix, order matters).
pub fn hash_uint2(a: u32, b: u32) -> u64 {
    let mut h = (a as u64) << 32 | b as u64;
    h ^= h >> 33; h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33; h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^ (h >> 33)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubEdge {
    pub start_vert_index: i32,
    pub end_vert_index: i32,
    pub mid_vert_index: i32,
    /// Segments the edge is diced into; DSPLIT_NON_UNIFORM means split.
    pub t: i32,
    pub length: f32,
    pub second_vert_index: i32,
    pub depth: i32,
}
impl Default for SubEdge {
    fn default() -> Self {
        Self { start_vert_index: 0, end_vert_index: 0, mid_vert_index: -1, t: 0,
               length: 0.0, second_vert_index: -1, depth: 0 }
    }
}
impl SubEdge {
    pub fn new(start: i32, end: i32, depth: i32) -> Self {
        Self { start_vert_index: start, end_vert_index: end, depth, ..Self::default() }
    }
    pub fn get_vert_along_edge(&self, n: i32) -> i32 {
        debug_assert!(n >= 0 && n <= self.t);
        if n == 0 { return self.start_vert_index; }
        if n == self.t { return self.end_vert_index; }
        self.second_vert_index + n - 1
    }
    pub fn must_split(&self) -> bool { self.t == DSPLIT_NON_UNIFORM }
    /// Undirected hash: larger index first, as upstream.
    pub fn hash(&self) -> u64 {
        let (mut a, mut b) = (self.start_vert_index, self.end_vert_index);
        if b > a { std::mem::swap(&mut a, &mut b); }
        hash_uint2(a as u32, b as u32)
    }
    pub fn equal(&self, o: &SubEdge) -> bool {
        (self.start_vert_index == o.start_vert_index
            && self.end_vert_index == o.end_vert_index)
        || (self.start_vert_index == o.end_vert_index
            && self.end_vert_index == o.start_vert_index)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubPatchEdge {
    pub edge: SubEdge,
    pub reversed: bool,
    pub own_vertex: bool,
    pub own_edge: bool,
}
impl SubPatchEdge {
    pub fn start_vert_index(&self) -> i32 {
        if self.reversed { self.edge.end_vert_index } else { self.edge.start_vert_index }
    }
    pub fn mid_vert_index(&self) -> i32 { self.edge.mid_vert_index }
    pub fn end_vert_index(&self) -> i32 {
        if self.reversed { self.edge.start_vert_index } else { self.edge.end_vert_index }
    }
    pub fn get_vert_along_edge(&self, n_relative: i32) -> i32 {
        debug_assert!(n_relative >= 0 && n_relative <= self.edge.t);
        let n = if self.reversed { self.edge.t - n_relative } else { n_relative };
        self.edge.get_vert_along_edge(n)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubPatchShape { Triangle, #[default] Quad }
#[derive(Clone, Debug, PartialEq)]
pub struct SubPatch {
    /// Patch index (upstream: const Patch*).
    pub patch: usize,
    pub face_index: i32,
    pub corner: i32,
    pub shape: SubPatchShape,
    pub inner_grid_vert_offset: i32,
    pub triangles_offset: i32,
    pub uvs: [Float2; 4],
    pub edges: [SubPatchEdge; 4],
}
impl SubPatch {
    pub fn new(patch: usize, face_index: i32, corner: i32) -> Self {
        Self { patch, face_index, corner, shape: SubPatchShape::Quad,
               inner_grid_vert_offset: 0, triangles_offset: 0,
               uvs: [Float2::new(0.0,0.0), Float2::new(1.0,0.0),
                     Float2::new(1.0,1.0), Float2::new(0.0,1.0)],
               edges: [SubPatchEdge::default(); 4] }
    }
    fn t(&self, i: usize) -> i32 { self.edges[i].edge.t }
    pub fn calc_num_inner_verts(&self) -> i32 {
        if self.shape == SubPatchShape::Triangle {
            let m = self.t(0).max(self.t(1)).max(self.t(2));
            if m <= 2 { return 0; }
            return m * (m - 1) / 2;
        }
        let mu = self.t(0).max(self.t(2));
        let mv = self.t(3).max(self.t(1));
        (mu - 1) * (mv - 1)
    }
    pub fn calc_num_triangles(&self) -> i32 {
        if self.shape == SubPatchShape::Triangle {
            let m = self.t(0).max(self.t(1)).max(self.t(2));
            if m == 1 { return 1; }
            if m == 2 { return self.t(0) + self.t(1) + self.t(2) - 2; }
            let inner_m = m - 2;
            let inner = inner_m * inner_m;
            let edge = self.t(0) + self.t(1) + self.t(2) + inner_m * 3;
            return inner + edge;
        }
        let mu = self.t(0).max(self.t(2));
        let mv = self.t(3).max(self.t(1));
        if mu == 1 { return self.t(3) + self.t(1); }
        if mv == 1 { return self.t(0) + self.t(2); }
        let inner = (mu - 2) * (mv - 2) * 2;
        let edge = self.t(0) + self.t(2) + self.t(3) + self.t(1)
            + (mu - 2) * 2 + (mv - 2) * 2;
        inner + edge
    }
    pub fn get_vert_along_edge(&self, edge: usize, n: i32) -> i32 {
        self.edges[edge].get_vert_along_edge(n)
    }
    pub fn get_vert_along_edge_reverse(&self, edge: usize, n: i32) -> i32 {
        self.get_vert_along_edge(edge, self.edges[edge].edge.t - n)
    }
    pub fn get_inner_grid_vert_triangle(&self, i: i32, j: i32) -> i32 {
        let offset = j * (j + 1) / 2 + i;
        debug_assert!(offset < self.calc_num_inner_verts());
        self.inner_grid_vert_offset + offset
    }
    pub fn get_vert_along_grid_edge(&self, edge: usize, n: i32) -> i32 {
        if self.shape == SubPatchShape::Triangle {
            let m = self.t(0).max(self.t(1)).max(self.t(2));
            let inner_m = m - 2;
            debug_assert!(m >= 2);
            return match edge {
                0 => self.get_inner_grid_vert_triangle(n, n),
                1 => self.get_inner_grid_vert_triangle(inner_m - n, inner_m),
                2 => self.get_inner_grid_vert_triangle(0, inner_m - n),
                _ => -1,
            };
        }
        let mu = self.t(0).max(self.t(2));
        let mv = self.t(3).max(self.t(1));
        debug_assert!(mu >= 2 && mv >= 2);
        match edge {
            0 => self.inner_grid_vert_offset + n,
            1 => self.inner_grid_vert_offset + (mu - 2) + n * (mu - 1),
            2 => self.inner_grid_vert_offset + (mu - 1) * (mv - 2) + ((mu - 2) - n),
            3 => self.inner_grid_vert_offset + ((mv - 2) - n) * (mu - 1),
            _ => -1,
        }
    }
    pub fn map_uv(&self, uv: Float2) -> Float2 {
        let zero = Float2::new(0.0, 0.0);
        let one = Float2::new(1.0, 1.0);
        if self.shape == SubPatchShape::Triangle {
            return (self.uvs[0] * (1.0 - uv.x - uv.y)
                + self.uvs[1] * uv.x + self.uvs[2] * uv.y).clamp(zero, one);
        }
        let d0 = interp(self.uvs[0], self.uvs[3], uv.y);
        let d1 = interp(self.uvs[1], self.uvs[2], uv.y);
        interp(d0, d1, uv.x).clamp(zero, one)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad(ts: [i32; 4]) -> SubPatch {
        let mut s = SubPatch::new(0, 0, 0);
        for i in 0..4 { s.edges[i].edge.t = ts[i]; }
        s
    }
    #[test] fn counts() {
        assert_eq!(quad([1,1,1,1]).calc_num_triangles(), 2);
        assert_eq!(quad([2,2,2,2]).calc_num_inner_verts(), 1);
        assert_eq!(quad([2,2,2,2]).calc_num_triangles(), 8);
        let mut tri = quad([3,3,3,0]);
        tri.shape = SubPatchShape::Triangle;
        assert_eq!(tri.calc_num_inner_verts(), 3);
        assert_eq!(tri.calc_num_triangles(), 1 + 9 + 3);
        assert_eq!(quad([1,1,1,1]).map_uv(Float2::new(0.25, 0.75)),
                   Float2::new(0.25, 0.75));
    }
    #[test] fn edge_verts() {
        let mut e = SubEdge::new(10, 20, 0);
        e.t = 4; e.second_vert_index = 30;
        assert_eq!(e.get_vert_along_edge(0), 10);
        assert_eq!(e.get_vert_along_edge(2), 31);
        assert_eq!(e.get_vert_along_edge(4), 20);
        assert!(e.equal(&SubEdge::new(20, 10, 0)));
        assert_eq!(e.hash(), SubEdge::new(20, 10, 0).hash());
    }
}
