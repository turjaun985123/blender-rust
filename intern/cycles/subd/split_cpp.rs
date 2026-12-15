//! Rust port of upstream Blender file `intern/cycles/subd/split.cpp` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/split.cpp";
pub const ORIGINAL_LINES: u32 = 782;
pub const STATUS: &str = "written-partial: Patch/Mesh/Camera scene pointers replaced by eval closure, plain mesh data and raster-size closure; patch byte-stride replaced by patch indices";

//! DiagSplit implementation: edge-factor estimation by sampling patch
//! edges, recursive quad/triangle splitting with shared edges so adjacent
//! patches stay crack-free. Patch evaluation, mesh and camera are local
//! stand-ins (closures / plain data instead of scene pointers).
use std::collections::HashMap;
pub const DSPLIT_NON_UNIFORM: i32 = -1;
pub const DSPLIT_MAX_DEPTH: i32 = 16;
pub const DSPLIT_MAX_SEGMENTS: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 { pub const fn new(x: f32, y: f32) -> Self { Self { x, y } } }
impl std::ops::Add for Float2 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y) } }
impl std::ops::Sub for Float2 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y) } }
impl std::ops::Mul<f32> for Float2 { type Output = Self;
    fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) } }
pub fn interp2(a: Float2, b: Float2, t: f32) -> Float2 { a * (1.0 - t) + b * t }
pub fn len2(v: Float2) -> f32 { (v.x*v.x + v.y*v.y).sqrt() }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
}
impl std::ops::Add for Float3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self;
    fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32;4], pub y: [f32;4], pub z: [f32;4] }
impl Transform {
    pub const IDENTITY: Self = Self { x:[1.0,0.0,0.0,0.0], y:[0.0,1.0,0.0,0.0], z:[0.0,0.0,1.0,0.0] };
}
pub fn transform_point(t: &Transform, p: Float3) -> Float3 {
    let dot = |r: [f32;4]| r[0]*p.x + r[1]*p.y + r[2]*p.z + r[3];
    Float3::new(dot(t.x), dot(t.y), dot(t.z))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubEdge {
    pub start_vert_index: i32, pub end_vert_index: i32, pub mid_vert_index: i32,
    pub t: i32, pub length: f32, pub second_vert_index: i32, pub depth: i32,
}
impl SubEdge {
    pub fn new(start: i32, end: i32, depth: i32) -> Self {
        Self { start_vert_index: start, end_vert_index: end, mid_vert_index: -1,
               t: 0, length: 0.0, second_vert_index: -1, depth }
    }
    pub fn must_split(&self) -> bool { self.t == DSPLIT_NON_UNIFORM }
    pub fn get_vert_along_edge(&self, n: i32) -> i32 {
        if n == 0 { self.start_vert_index }
        else if n == self.t { self.end_vert_index }
        else { self.second_vert_index + n - 1 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubPatchShape { Triangle, Quad }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub edge: usize, pub reversed: bool, pub own_vertex: bool, pub own_edge: bool,
}
impl Default for Edge {
    fn default() -> Self { Self { edge: 0, reversed: false, own_vertex: false, own_edge: false } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SubPatch {
    pub patch: usize, pub face_index: i32, pub corner: i32,
    pub shape: SubPatchShape, pub inner_grid_vert_offset: i32,
    pub triangles_offset: i32, pub uvs: [Float2; 4], pub edges: [Edge; 4],
}
impl SubPatch {
    pub fn new(patch: usize, face_index: i32, corner: i32) -> Self {
        Self { patch, face_index, corner, shape: SubPatchShape::Quad,
               inner_grid_vert_offset: 0, triangles_offset: 0,
               uvs: [Float2::new(0.0,0.0), Float2::new(1.0,0.0),
                     Float2::new(1.0,1.0), Float2::new(0.0,1.0)],
               edges: [Edge::default(); 4] }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubdFace { pub start_corner: i32, pub num_corners: i32, pub ptex_offset: i32 }
impl SubdFace { pub fn is_quad(&self) -> bool { self.num_corners == 4 } }
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub subd_face_corners: Vec<i32>,
    pub subd_faces: Vec<SubdFace>,
    pub num_subd_base_verts: i32,
}
/// Patch evaluation supplied by caller: (patch index, u, v) -> position.
pub type PatchEval<'a> = &'a dyn Fn(usize, f32, f32) -> Float3;
pub struct SubdParams<'a> {
    pub mesh: Mesh,
    pub ptex: bool,
    pub test_steps: i32,
    pub split_threshold: i32,
    pub dicing_rate: f32,
    pub max_level: i32,
    /// Camera::world_to_raster_size when a camera is present.
    pub camera: Option<&'a dyn Fn(Float3) -> f32>,
    pub objecttoworld: Transform,
    pub patch_from_ngon: Vec<bool>,
    pub eval: PatchEval<'a>,
}
impl<'a> SubdParams<'a> {
    pub fn new(mesh: Mesh, eval: PatchEval<'a>) -> Self {
        Self { mesh, ptex: false, test_steps: 3, split_threshold: 1, dicing_rate: 1.0,
               max_level: 12, camera: None, objecttoworld: Transform::IDENTITY,
               patch_from_ngon: Vec::new(), eval }
    }
    fn from_ngon(&self, patch: usize) -> bool {
        self.patch_from_ngon.get(patch).copied().unwrap_or(false)
    }
}
pub struct DiagSplit<'a> {
    params: SubdParams<'a>,
    subpatches: Vec<SubPatch>,
    owned_verts: Vec<bool>,
    edges: Vec<SubEdge>,
    edge_map: HashMap<(i32, i32), usize>,
    num_verts: i32,
    num_triangles: i32,
}
impl<'a> DiagSplit<'a> {
    pub fn new(params: SubdParams<'a>) -> Self {
        Self { params, subpatches: Vec::new(), owned_verts: Vec::new(),
               edges: Vec::new(), edge_map: HashMap::new(), num_verts: 0, num_triangles: 0 }
    }
    pub fn get_num_subpatches(&self) -> usize { self.subpatches.len() }
    pub fn get_subpatch(&self, i: usize) -> &SubPatch { &self.subpatches[i] }
    pub fn subpatches(&self) -> &[SubPatch] { &self.subpatches }
    pub fn edges(&self) -> &[SubEdge] { &self.edges }
    pub fn get_num_verts(&self) -> i32 { self.num_verts }
    pub fn get_num_triangles(&self) -> i32 { self.num_triangles }
    fn alloc_verts(&mut self, num: i32) -> i32 {
        let index = self.num_verts;
        self.num_verts += num;
        index
    }
    fn alloc_edge_raw(&mut self, v0: i32, v1: i32, depth: i32) -> (usize, bool) {
        let key = (v0.min(v1), v0.max(v1));
        if let Some(&i) = self.edge_map.get(&key) { return (i, false); }
        let i = self.edges.len();
        self.edges.push(SubEdge::new(v0, v1, depth));
        self.edge_map.insert(key, i);
        (i, true)
    }
    fn alloc_edge(&mut self, v0: i32, v1: i32, depth: i32,
                  want_to_own_edge: bool, want_to_own_vertex: bool) -> Edge {
        let (idx, was_missing) = if v0 < v1 {
            self.alloc_edge_raw(v0, v1, depth)
        } else {
            self.alloc_edge_raw(v1, v0, depth)
        };
        let mut e = Edge { edge: idx, reversed: self.edges[idx].start_vert_index != v0,
                           own_vertex: false, own_edge: was_missing && want_to_own_edge };
        if want_to_own_vertex {
            if (v0 as usize) < self.owned_verts.len() {
                if !self.owned_verts[v0 as usize] {
                    self.owned_verts[v0 as usize] = true;
                    e.own_vertex = true;
                }
            } else {
                e.own_vertex = true;
            }
        }
        e
    }
    fn edge_t(&self, e: &Edge) -> i32 { self.edges[e.edge].t }
    fn edge_len(&self, e: &Edge) -> f32 { self.edges[e.edge].length }
    fn start_vert(&self, e: &Edge) -> i32 {
        let s = &self.edges[e.edge];
        if e.reversed { s.end_vert_index } else { s.start_vert_index }
    }
    fn mid_vert(&self, e: &Edge) -> i32 { self.edges[e.edge].mid_vert_index }
    fn end_vert(&self, e: &Edge) -> i32 {
        let s = &self.edges[e.edge];
        if e.reversed { s.start_vert_index } else { s.end_vert_index }
    }
    fn calc_num_inner_verts(&self, sub: &SubPatch) -> i32 {
        let t = |i: usize| self.edge_t(&sub.edges[i]);
        if sub.shape == SubPatchShape::Triangle {
            let m = t(0).max(t(1)).max(t(2));
            if m <= 2 { return 0; }
            return m * (m - 1) / 2;
        }
        (t(0).max(t(2)) - 1) * (t(3).max(t(1)) - 1)
    }
    fn calc_num_triangles(&self, sub: &SubPatch) -> i32 {
        let t = |i: usize| self.edge_t(&sub.edges[i]);
        if sub.shape == SubPatchShape::Triangle {
            let m = t(0).max(t(1)).max(t(2));
            if m == 1 { return 1; }
            if m == 2 { return t(0) + t(1) + t(2) - 2; }
            let inner_m = m - 2;
            return inner_m * inner_m + t(0) + t(1) + t(2) + inner_m * 3;
        }
        let mu = t(0).max(t(2));
        let mv = t(3).max(t(1));
        if mu == 1 { return t(3) + t(1); }
        if mv == 1 { return t(0) + t(2); }
        (mu - 2) * (mv - 2) * 2 + t(0) + t(2) + t(3) + t(1) + (mu - 2) * 2 + (mv - 2) * 2
    }
    fn alloc_subpatch(&mut self, mut sub: SubPatch) {
        debug_assert!(self.edge_t(&sub.edges[0]) >= 1);
        debug_assert!(self.edge_t(&sub.edges[1]) >= 1);
        debug_assert!(self.edge_t(&sub.edges[2]) >= 1);
        if sub.shape == SubPatchShape::Quad {
            debug_assert!(self.edge_t(&sub.edges[3]) >= 1);
        }
        sub.inner_grid_vert_offset = self.alloc_verts(self.calc_num_inner_verts(&sub));
        sub.triangles_offset = self.num_triangles;
        self.num_triangles += self.calc_num_triangles(&sub);
        self.subpatches.push(sub);
    }
    fn to_world(&self, patch: usize, uv: Float2) -> Float3 {
        let p = (self.params.eval)(patch, uv.x, uv.y);
        if self.params.camera.is_some() {
            transform_point(&self.params.objecttoworld, p)
        } else { p }
    }
    /// Edge factor estimate: (segments or DSPLIT_NON_UNIFORM, world length).
    fn t_factor(&self, patch: usize, mut uv_start: Float2, mut uv_end: Float2,
                depth: i32, recursive_resolve: bool) -> (i32, f32) {
        if uv_end.x < uv_start.x || uv_end.y < uv_start.y {
            std::mem::swap(&mut uv_start, &mut uv_end);
        }
        let mut lsum = 0.0f32;
        let mut lmax = 0.0f32;
        let mut lsum_world = 0.0f32;
        let mut plast = self.to_world(patch, uv_start);
        for i in 1..self.params.test_steps {
            let t = i as f32 / (self.params.test_steps - 1) as f32;
            let p = self.to_world(patch, uv_start + (uv_end - uv_start) * t);
            let mut l = (p - plast).len();
            lsum_world += l;
            if let Some(cam) = self.params.camera {
                l /= cam((p + plast) * 0.5);
            }
            lsum += l;
            lmax = l.max(lmax);
            plast = p;
        }
        let tmin = (lsum / self.params.dicing_rate).ceil() as i32;
        let tmax = ((self.params.test_steps - 1) as f32 * lmax
            / self.params.dicing_rate).ceil() as i32;
        let mut res = tmax.max(1);
        if tmax - tmin > self.params.split_threshold {
            if !recursive_resolve {
                res = DSPLIT_NON_UNIFORM;
            } else {
                let uv_mid = (uv_start + uv_end) * 0.5;
                let a = self.t_factor(patch, uv_start, uv_mid, depth, true);
                let b = self.t_factor(patch, uv_mid, uv_end, depth, true);
                res = a.0 + b.0;
                lsum_world = a.1 + b.1;
            }
        }
        if !recursive_resolve && res > DSPLIT_MAX_SEGMENTS {
            res = DSPLIT_NON_UNIFORM;
        }
        res = self.limit_edge_factor(patch, uv_start, uv_end, res);
        if depth >= DSPLIT_MAX_DEPTH - 3 && res == DSPLIT_NON_UNIFORM {
            res = DSPLIT_MAX_SEGMENTS;
        }
        (res, lsum_world)
    }
    fn limit_edge_factor(&self, patch: usize, uv_start: Float2, uv_end: Float2, t: i32) -> i32 {
        let max_t = 1i32 << self.params.max_level;
        let mut max_t_for_edge = (max_t as f32 * len2(uv_start - uv_end)) as i32;
        if self.params.from_ngon(patch) {
            max_t_for_edge >>= 1;
        }
        let limit = if max_t_for_edge <= 1 { 1 } else { t.min(max_t_for_edge) };
        debug_assert!(limit != 0);
        limit
    }
    fn assign_edge_factor(&mut self, edge: usize, patch: usize,
                          uv_start: Float2, uv_end: Float2, recursive_resolve: bool) {
        debug_assert!(self.edges[edge].t <= 0);
        let depth = self.edges[edge].depth;
        let (mut t, length) = self.t_factor(patch, uv_start, uv_end, depth, recursive_resolve);
        if depth == -1 && t == 1 { t = 2; }
        self.edges[edge].t = t;
        self.edges[edge].length = length;
        if t > 0 {
            let second = self.alloc_verts(t - 1);
            self.edges[edge].second_vert_index = second;
        }
    }
    fn resolve_edge_factors(&mut self, sub: &SubPatch) {
        let patch = sub.patch;
        let uvs = sub.uvs;
        let idx: Vec<usize> = sub.edges.iter().map(|e| e.edge).collect();
        if self.edges[idx[0]].t == 0 {
            self.assign_edge_factor(idx[0], patch, uvs[0], uvs[1], true);
        }
        if self.edges[idx[1]].t == 0 {
            self.assign_edge_factor(idx[1], patch, uvs[1], uvs[2], true);
        }
        if sub.shape == SubPatchShape::Triangle {
            if self.edges[idx[2]].t == 0 {
                self.assign_edge_factor(idx[2], patch, uvs[2], uvs[0], true);
            }
        } else {
            if self.edges[idx[2]].t == 0 {
                self.assign_edge_factor(idx[2], patch, uvs[2], uvs[3], true);
            }
            if self.edges[idx[3]].t == 0 {
                self.assign_edge_factor(idx[3], patch, uvs[3], uvs[0], true);
            }
        }
    }
    /// Split one subpatch edge; returns (mid uv, edge_a, edge_b) in the
    /// subpatch's direction.
    fn split_edge(&mut self, patch: usize, subedge: Edge,
                  mut uv_start: Float2, mut uv_end: Float2) -> (Float2, Edge, Edge) {
        if subedge.reversed { std::mem::swap(&mut uv_start, &mut uv_end); }
        let edge = subedge.edge;
        let p;
        if self.edges[edge].must_split() {
            p = (uv_start + uv_end) * 0.5;
            if self.edges[edge].mid_vert_index == -1 {
                let mid = self.alloc_verts(1);
                self.edges[edge].mid_vert_index = mid;
                let (sv, ev, depth) = (self.edges[edge].start_vert_index,
                                       self.edges[edge].end_vert_index,
                                       self.edges[edge].depth);
                let (ea, _) = self.alloc_edge_raw(sv, mid, depth + 1);
                let (eb, _) = self.alloc_edge_raw(mid, ev, depth + 1);
                self.assign_edge_factor(ea, patch, uv_start, p, false);
                self.assign_edge_factor(eb, patch, p, uv_end, false);
            }
        } else {
            let t = self.edges[edge].t;
            debug_assert!(t >= 2);
            let mid = t / 2;
            if self.edges[edge].mid_vert_index == -1 {
                let mid_vert = self.edges[edge].second_vert_index - 1 + mid;
                self.edges[edge].mid_vert_index = mid_vert;
                let (sv, ev, depth, second) = (self.edges[edge].start_vert_index,
                    self.edges[edge].end_vert_index, self.edges[edge].depth,
                    self.edges[edge].second_vert_index);
                let (ea, _) = self.alloc_edge_raw(sv, mid_vert, depth + 1);
                let (eb, _) = self.alloc_edge_raw(mid_vert, ev, depth + 1);
                self.edges[ea].t = mid;
                self.edges[eb].t = t - mid;
                self.edges[ea].second_vert_index = second;
                self.edges[eb].second_vert_index = second + mid;
            }
            p = interp2(uv_start, uv_end, mid as f32 / t as f32);
        }
        let depth = self.edges[edge].depth;
        let (sv, mv, ev) = (self.start_vert(&subedge), self.mid_vert(&subedge),
                            self.end_vert(&subedge));
        let mut a = self.alloc_edge(sv, mv, depth + 1, false, false);
        let mut b = self.alloc_edge(mv, ev, depth + 1, false, false);
        a.own_edge = subedge.own_edge;
        b.own_edge = subedge.own_edge;
        a.own_vertex = subedge.own_vertex;
        b.own_vertex = subedge.own_edge;
        debug_assert!((0.0..=1.0).contains(&p.x) && (0.0..=1.0).contains(&p.y));
        (p, a, b)
    }
    fn split_quad(&mut self, sub: SubPatch) {
        self.resolve_edge_factors(&sub);
        let t = |s: &Self, i: usize| s.edge_t(&sub.edges[i]);
        let min_t_u = t(self, 0).min(t(self, 2));
        let max_t_u = t(self, 0).max(t(self, 2));
        let min_t_v = t(self, 3).min(t(self, 1));
        let max_t_v = t(self, 3).max(t(self, 1));
        // Ratio uses integer division upstream, so it only fires at >= 2x.
        let mut split_u = self.edges[sub.edges[0].edge].must_split()
            || self.edges[sub.edges[2].edge].must_split()
            || (min_t_u >= 2 && min_t_v > DSPLIT_MAX_SEGMENTS
                && (max_t_v / min_t_v) as f32 > 1.5);
        let mut split_v = self.edges[sub.edges[3].edge].must_split()
            || self.edges[sub.edges[1].edge].must_split()
            || (min_t_v >= 2 && min_t_u > DSPLIT_MAX_SEGMENTS
                && (max_t_u / min_t_u) as f32 > 1.5);
        if split_u && split_v {
            let bias = 1.00012345f32;
            if (self.edge_len(&sub.edges[0]) + self.edge_len(&sub.edges[2])) * bias
                >= self.edge_len(&sub.edges[1]) + self.edge_len(&sub.edges[3]) {
                split_u = true; split_v = false;
            } else {
                split_u = false; split_v = true;
            }
        }
        if !split_u && !split_v {
            self.alloc_subpatch(sub);
            return;
        }
        if (split_u && (t(self, 0) == 1 || t(self, 2) == 1))
            || (!split_u && (t(self, 1) == 1 || t(self, 3) == 1)) {
            self.split_quad_into_triangles(sub);
            return;
        }
        let mut sub_a = sub.clone();
        let mut sub_b = sub.clone();
        for i in 0..4 {
            sub_a.edges[i].own_edge = false; sub_a.edges[i].own_vertex = false;
            sub_b.edges[i].own_edge = false; sub_b.edges[i].own_vertex = false;
        }
        // (across0, across1, a_across0, a_across1, b_across0, b_across1,
        //  a_split, b_split, uv_a, uv_b, uv_c, uv_d) index tables per axis.
        let (across, a_across, b_across, a_split, b_split, uv_idx) = if split_u {
            sub_a.edges[3].own_edge = sub.edges[3].own_edge;
            sub_a.edges[3].own_vertex = sub.edges[3].own_vertex;
            sub_b.edges[1].own_edge = sub.edges[1].own_edge;
            sub_b.edges[1].own_vertex = sub.edges[1].own_vertex;
            ((0usize, 2usize), (0usize, 2usize), (0usize, 2usize), 1usize, 3usize,
             (2usize, 1usize, 3usize, 0usize))
        } else {
            sub_a.edges[2].own_edge = sub.edges[2].own_edge;
            sub_a.edges[2].own_vertex = sub.edges[2].own_vertex;
            sub_b.edges[0].own_edge = sub.edges[0].own_edge;
            sub_b.edges[0].own_vertex = sub.edges[0].own_vertex;
            ((3usize, 1usize), (3usize, 1usize), (3usize, 1usize), 0usize, 2usize,
             (1usize, 0usize, 2usize, 3usize))
        };
        let (uv_a_i, uv_b_i, uv_c_i, uv_d_i) = uv_idx;
        let patch = sub.patch;
        let (uv0, a0, b0) = self.split_edge(patch, sub.edges[across.0],
                                            sub_b.uvs[uv_d_i], sub_a.uvs[uv_b_i]);
        let (uv1, b1, a1) = self.split_edge(patch, sub.edges[across.1],
                                            sub_a.uvs[uv_a_i], sub_b.uvs[uv_c_i]);
        sub_a.edges[a_across.0] = a0;
        sub_b.edges[b_across.0] = b0;
        sub_a.edges[a_across.1] = a1;
        sub_b.edges[b_across.1] = b1;
        debug_assert!(self.edge_t(&sub_a.edges[a_across.0]) != 0);
        debug_assert!(self.edge_t(&sub_b.edges[b_across.0]) != 0);
        sub_a.uvs[uv_a_i] = uv1;
        sub_a.uvs[uv_b_i] = uv0;
        sub_b.uvs[uv_c_i] = uv1;
        sub_b.uvs[uv_d_i] = uv0;
        let split_depth = if split_u {
            self.edges[sub.edges[1].edge].depth.max(self.edges[sub.edges[3].edge].depth)
        } else {
            self.edges[sub.edges[0].edge].depth.max(self.edges[sub.edges[2].edge].depth)
        };
        let mid0 = self.mid_vert(&sub.edges[across.0]);
        let mid1 = self.mid_vert(&sub.edges[across.1]);
        sub_a.edges[a_split] = self.alloc_edge(mid0, mid1, split_depth, true, false);
        sub_b.edges[b_split] = self.alloc_edge(mid1, mid0, split_depth, true, false);
        let split_edge_idx = sub_a.edges[a_split].edge;
        self.assign_edge_factor(split_edge_idx, patch, uv0, uv1, false);
        self.split_quad(sub_a);
        self.split_quad(sub_b);
    }
    fn split_quad_into_triangles(&mut self, sub: SubPatch) {
        debug_assert!(sub.shape == SubPatchShape::Quad);
        let mut sub_a = sub.clone();
        let mut sub_b = sub.clone();
        sub_a.shape = SubPatchShape::Triangle;
        sub_b.shape = SubPatchShape::Triangle;
        for i in 0..4 {
            sub_a.edges[i].own_edge = false; sub_a.edges[i].own_vertex = false;
            sub_b.edges[i].own_edge = false; sub_b.edges[i].own_vertex = false;
        }
        let depth = (0..4).map(|i| self.edges[sub.edges[i].edge].depth).max().unwrap();
        sub_a.edges[0] = sub.edges[0];
        sub_a.edges[1] = sub.edges[1];
        sub_a.uvs[0] = sub.uvs[0]; sub_a.uvs[1] = sub.uvs[1]; sub_a.uvs[2] = sub.uvs[2];
        let (s2, s0) = (self.start_vert(&sub.edges[2]), self.start_vert(&sub.edges[0]));
        sub_a.edges[2] = self.alloc_edge(s2, s0, depth, true, false);
        sub_b.edges[1] = sub.edges[2];
        sub_b.edges[2] = sub.edges[3];
        sub_b.uvs[0] = sub.uvs[0]; sub_b.uvs[1] = sub.uvs[2]; sub_b.uvs[2] = sub.uvs[3];
        sub_b.edges[0] = self.alloc_edge(s0, s2, depth, true, false);
        let idx = sub_b.edges[0].edge;
        self.assign_edge_factor(idx, sub.patch, sub.uvs[0], sub.uvs[2], false);
        self.split_triangle(sub_a);
        self.split_triangle(sub_b);
    }
    fn split_triangle(&mut self, sub: SubPatch) {
        debug_assert!(sub.shape == SubPatchShape::Triangle);
        self.resolve_edge_factors(&sub);
        let do_split = (0..3).any(|i| self.edges[sub.edges[i].edge].must_split());
        if !do_split {
            self.alloc_subpatch(sub);
            return;
        }
        let bias = 1.00012345f32;
        let mut max_length = 0.0f32;
        let mut split0: i32 = -1;
        for i in 0..3 {
            if self.edges[sub.edges[i].edge].must_split()
                && (split0 == -1 || self.edge_len(&sub.edges[i]) > max_length) {
                split0 = i as i32;
                max_length = self.edge_len(&sub.edges[i]) * bias;
            }
        }
        let split0 = split0 as usize;
        let split1 = (split0 + 1) % 3;
        let split2 = (split0 + 2) % 3;
        let mut sub_a = sub.clone();
        let mut sub_b = sub.clone();
        for i in 0..4 {
            sub_a.edges[i].own_edge = false; sub_a.edges[i].own_vertex = false;
            sub_b.edges[i].own_edge = false; sub_b.edges[i].own_vertex = false;
        }
        sub_a.edges[2] = sub.edges[split2];
        sub_b.edges[1] = sub.edges[split1];
        let patch = sub.patch;
        let (uv_split, ea, eb) = self.split_edge(patch, sub.edges[split0],
                                                 sub.uvs[split0], sub.uvs[split1]);
        sub_a.edges[0] = ea;
        sub_b.edges[0] = eb;
        sub_a.uvs[0] = sub.uvs[split0];
        sub_a.uvs[1] = uv_split;
        sub_a.uvs[2] = sub.uvs[split2];
        sub_b.uvs[0] = uv_split;
        sub_b.uvs[1] = sub.uvs[split1];
        sub_b.uvs[2] = sub.uvs[split2];
        let vsplit = self.mid_vert(&sub.edges[split0]);
        let vopposite = self.start_vert(&sub.edges[split2]);
        let depth = self.edges[sub.edges[split0].edge].depth + 1;
        sub_a.edges[1] = self.alloc_edge(vsplit, vopposite, depth, true, false);
        sub_b.edges[2] = self.alloc_edge(vopposite, vsplit, depth, true, false);
        let idx = sub_a.edges[1].edge;
        self.assign_edge_factor(idx, patch, uv_split, sub.uvs[split2], false);
        self.split_triangle(sub_a);
        self.split_triangle(sub_b);
    }
    fn split_quad_face(&mut self, face: SubdFace, face_index: i32, patch: usize) {
        let corners = &self.params.mesh.subd_face_corners;
        let v: Vec<i32> = (0..4).map(|i| corners[(face.start_corner + i) as usize]).collect();
        let depth = -1;
        let mut sub = SubPatch::new(patch, face_index, 0);
        sub.edges[0] = self.alloc_edge(v[0], v[1], depth, true, true);
        sub.edges[1] = self.alloc_edge(v[1], v[2], depth, true, true);
        sub.edges[2] = self.alloc_edge(v[2], v[3], depth, true, true);
        sub.edges[3] = self.alloc_edge(v[3], v[0], depth, true, true);
        // Force a split in both axes, matching n-gon quad splits.
        for i in 0..4 {
            let idx = sub.edges[i].edge;
            self.edges[idx].t = DSPLIT_NON_UNIFORM;
        }
        self.split_quad(sub);
    }
    fn split_ngon(&mut self, face: SubdFace, face_index: i32, patch_base: usize) {
        let v2 = self.alloc_verts(1);
        let depth = 0;
        let n = face.num_corners;
        let mut edges: Vec<Edge> = Vec::new();
        for corner in 0..n {
            let corners = &self.params.mesh.subd_face_corners;
            let v = corners[(face.start_corner + corner) as usize];
            let vnext = corners[(face.start_corner + (corner + 1).rem_euclid(n)) as usize];
            let e = self.alloc_edge(v, vnext, depth, true, true);
            if self.edges[e.edge].mid_vert_index == -1 {
                let mid = self.alloc_verts(1);
                self.edges[e.edge].mid_vert_index = mid;
            }
            edges.push(e);
        }
        for corner in 0..n {
            let patch = patch_base + corner as usize;
            let edge3 = edges[(corner + n - 1).rem_euclid(n) as usize];
            let edge0 = edges[corner as usize];
            let v0 = self.start_vert(&edge0);
            let v1 = self.mid_vert(&edge0);
            let v3 = self.mid_vert(&edge3);
            let mut sub = SubPatch::new(patch, face_index, corner);
            sub.edges[0] = self.alloc_edge(v0, v1, depth, false, false);
            sub.edges[1] = self.alloc_edge(v1, v2, depth, true, false);
            sub.edges[2] = self.alloc_edge(v2, v3, depth, true, corner == 0);
            sub.edges[3] = self.alloc_edge(v3, v0, depth, false, false);
            sub.edges[0].own_edge = edge0.own_edge;
            sub.edges[0].own_vertex = edge0.own_vertex;
            sub.edges[3].own_edge = edge3.own_edge;
            sub.edges[3].own_vertex = edge3.own_edge;
            self.split_quad(sub);
        }
    }
    pub fn split_patches(&mut self) {
        self.num_verts = self.params.mesh.num_subd_base_verts;
        self.num_triangles = 0;
        self.owned_verts = vec![false; self.num_verts as usize];
        let faces = self.params.mesh.subd_faces.clone();
        for (f, face) in faces.iter().enumerate() {
            let patch = face.ptex_offset as usize;
            if face.is_quad() {
                self.split_quad_face(*face, f as i32, patch);
            } else {
                self.split_ngon(*face, f as i32, patch);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> Mesh {
        Mesh { subd_face_corners: vec![0, 1, 2, 3],
               subd_faces: vec![SubdFace { start_corner: 0, num_corners: 4, ptex_offset: 0 }],
               num_subd_base_verts: 4 }
    }
    #[test] fn flat_quad() {
        let eval = |_: usize, u: f32, v: f32| Float3::new(u, v, 0.0);
        let mut params = SubdParams::new(quad_mesh(), &eval);
        params.dicing_rate = 0.25;
        let mut split = DiagSplit::new(params);
        split.split_patches();
        assert!(split.get_num_subpatches() >= 4);
        assert!(split.get_num_verts() > 4);
        assert!(split.get_num_triangles() > 0);
        for sub in split.subpatches() {
            let n = if sub.shape == SubPatchShape::Triangle { 3 } else { 4 };
            for i in 0..n {
                assert!(split.edges()[sub.edges[i].edge].t >= 1);
            }
        }
    }
    #[test] fn pentagon_ngon() {
        let mesh = Mesh { subd_face_corners: vec![0, 1, 2, 3, 4],
            subd_faces: vec![SubdFace { start_corner: 0, num_corners: 5, ptex_offset: 0 }],
            num_subd_base_verts: 5 };
        let eval = |_: usize, u: f32, v: f32| Float3::new(u, v, 0.0);
        let mut params = SubdParams::new(mesh, &eval);
        params.patch_from_ngon = vec![true; 5];
        let mut split = DiagSplit::new(params);
        split.split_patches();
        assert!(split.get_num_subpatches() >= 5);
        assert!(split.get_num_triangles() > 0);
    }
    #[test] fn coarse_quad_still_splits_once() {
        // Depth -1 edges are forced non-uniform: at least one split level.
        let eval = |_: usize, u: f32, v: f32| Float3::new(u * 0.01, v * 0.01, 0.0);
        let params = SubdParams::new(quad_mesh(), &eval);
        let mut split = DiagSplit::new(params);
        split.split_patches();
        assert!(split.get_num_subpatches() >= 2);
    }
}
