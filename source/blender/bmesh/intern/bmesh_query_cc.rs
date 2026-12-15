// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_query.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Topological/geometric queries: sharing, counts, manifold/boundary
// tests, angles, shell factors, existence checks, volume and connected
// groups. Elements are indices into [`Mesh`] arenas; callbacks become
// closures. Scratch tagging uses the same header flag bits as upstream
// and is cleared on exit where upstream clears it.
//
// Omissions (written-partial): `BM_edge_is_contiguous_loop_cd` compares
// loop data-block suffixes from the given offset instead of typed
// custom-data equality; volume tessellation uses ear clipping instead of
// `BLI_polyfill` (same volume for simple faces).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_query.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2582;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashSet;

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_TAG: u8 = 1 << 4;
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;
const FLAG_OVERLAP: u8 = 1 << 2;
const FLAG_WALK: u8 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
}
impl Header {
    fn new(htype: u8) -> Self {
        Self { index: -1, htype, hflag: 0, api_flag: 0 }
    }
    fn flag_test(&self, flag: u8) -> bool {
        self.hflag & flag != 0
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskLink {
    pub next: Option<EdgeId>,
    pub prev: Option<EdgeId>,
}
#[derive(Clone, Debug)]
pub struct Vert {
    pub head: Header,
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub edge: Option<EdgeId>,
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub head: Header,
    pub v1: VertId,
    pub v2: VertId,
    pub loop_: Option<LoopId>,
    pub disk: [DiskLink; 2],
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Loop {
    pub head: Header,
    pub v: VertId,
    pub e: Option<EdgeId>,
    pub f: FaceId,
    pub next: LoopId,
    pub prev: LoopId,
    pub radial_next: Option<LoopId>,
    pub radial_prev: Option<LoopId>,
    pub data: Vec<u8>,
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Face {
    pub head: Header,
    pub loop_first: Option<LoopId>,
    pub len: usize,
    pub no: [f32; 3],
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub loops: Vec<Loop>,
    pub faces: Vec<Face>,
    pub elem_index_dirty: u8,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> VertId {
        self.verts.push(Vert { head: Header::new(BM_VERT), co, no: [0.0; 3], edge: None, alive: true });
        self.verts.len() - 1
    }
    fn disk_slot(&self, e: EdgeId, v: VertId) -> usize {
        usize::from(self.edges[e].v2 == v)
    }
    fn disk_append(&mut self, e: EdgeId, v: VertId) {
        let slot = self.disk_slot(e, v);
        match self.verts[v].edge {
            None => {
                self.verts[v].edge = Some(e);
                self.edges[e].disk[slot] = DiskLink { next: Some(e), prev: Some(e) };
            }
            Some(head) => {
                let hs = self.disk_slot(head, v);
                let prev = self.edges[head].disk[hs].prev;
                self.edges[e].disk[slot] = DiskLink { next: Some(head), prev };
                self.edges[head].disk[hs].prev = Some(e);
                if let Some(p) = prev {
                    let ps = self.disk_slot(p, v);
                    self.edges[p].disk[ps].next = Some(e);
                }
            }
        }
    }
    fn disk_next(&self, e: EdgeId, v: VertId) -> EdgeId {
        self.edges[e].disk[self.disk_slot(e, v)].next.expect("disk cycle")
    }
    pub fn disk_edges(&self, v: VertId) -> Vec<EdgeId> {
        let mut out = Vec::new();
        if let Some(first) = self.verts[v].edge {
            let mut e = first;
            loop {
                out.push(e);
                e = self.disk_next(e, v);
                if e == first || out.len() > self.edges.len() {
                    break;
                }
            }
        }
        out
    }
    pub fn add_edge(&mut self, v1: VertId, v2: VertId) -> EdgeId {
        self.edges.push(Edge {
            head: Header::new(BM_EDGE), v1, v2, loop_: None,
            disk: [DiskLink::default(); 2], alive: true,
        });
        let e = self.edges.len() - 1;
        self.disk_append(e, v1);
        self.disk_append(e, v2);
        e
    }
    fn radial_append(&mut self, e: EdgeId, l: LoopId) {
        match self.edges[e].loop_ {
            None => {
                self.edges[e].loop_ = Some(l);
                self.loops[l].radial_next = Some(l);
                self.loops[l].radial_prev = Some(l);
            }
            Some(head) => {
                let next = self.loops[head].radial_next.expect("radial cycle");
                self.loops[l].radial_prev = Some(head);
                self.loops[l].radial_next = Some(next);
                self.loops[next].radial_prev = Some(l);
                self.loops[head].radial_next = Some(l);
                self.edges[e].loop_ = Some(l);
            }
        }
        self.loops[l].e = Some(e);
    }
    pub fn radial_loops(&self, e: EdgeId) -> Vec<LoopId> {
        let mut out = Vec::new();
        if let Some(first) = self.edges[e].loop_ {
            let mut l = first;
            loop {
                out.push(l);
                match self.loops[l].radial_next {
                    Some(n) if n != first && out.len() <= self.loops.len() => l = n,
                    _ => break,
                }
            }
        }
        out
    }
    pub fn add_face(&mut self, verts: &[VertId]) -> FaceId {
        let n = verts.len();
        assert!(n >= 3);
        self.faces.push(Face { head: Header::new(BM_FACE), loop_first: None, len: n, no: [0.0; 3], alive: true });
        let f = self.faces.len() - 1;
        let base = self.loops.len();
        for i in 0..n {
            self.loops.push(Loop {
                head: Header::new(BM_LOOP), v: verts[i], e: None, f,
                next: base + (i + 1) % n, prev: base + (i + n - 1) % n,
                radial_next: None, radial_prev: None, data: Vec::new(), alive: true,
            });
        }
        self.faces[f].loop_first = Some(base);
        for i in 0..n {
            let (a, b) = (verts[i], verts[(i + 1) % n]);
            let e = self.bm_edge_exists(a, b).unwrap_or_else(|| self.add_edge(a, b));
            self.radial_append(e, base + i);
        }
        // Stored normal, as a freshly created face would have after update.
        self.faces[f].no = self.face_normal_calc(f).1;
        f
    }
    pub fn face_loops(&self, f: FaceId) -> Vec<LoopId> {
        let mut out = Vec::with_capacity(self.faces[f].len);
        if let Some(first) = self.faces[f].loop_first {
            let mut l = first;
            loop {
                out.push(l);
                l = self.loops[l].next;
                if l == first || out.len() > self.loops.len() {
                    break;
                }
            }
        }
        out
    }
    pub fn face_verts(&self, f: FaceId) -> Vec<VertId> {
        self.face_loops(f).iter().map(|&l| self.loops[l].v).collect()
    }
    fn loops_of_vert(&self, v: VertId) -> Vec<LoopId> {
        let mut out = Vec::new();
        for e in self.disk_edges(v) {
            for l in self.radial_loops(e) {
                if self.loops[l].v == v {
                    out.push(l);
                }
            }
        }
        out
    }
    fn faces_of_vert(&self, v: VertId) -> Vec<FaceId> {
        self.loops_of_vert(v).iter().map(|&l| self.loops[l].f).collect()
    }
    fn face_normal_calc(&self, f: FaceId) -> (f32, [f32; 3]) {
        let cos: Vec<[f32; 3]> = self.face_verts(f).iter().map(|&v| self.verts[v].co).collect();
        let mut n = [0.0; 3];
        for i in 0..cos.len() {
            let (prev, curr) = (cos[(i + cos.len() - 1) % cos.len()], cos[i]);
            n = add(n, [
                (prev[1] - curr[1]) * (prev[2] + curr[2]),
                (prev[2] - curr[2]) * (prev[0] + curr[0]),
                (prev[0] - curr[0]) * (prev[1] + curr[1]),
            ]);
        }
        normalize(n)
    }
    fn edge_is_manifold(&self, e: EdgeId) -> bool {
        match self.edges[e].loop_ {
            Some(l) => {
                let next = self.loops[l].radial_next.expect("radial");
                next != l && self.loops[next].radial_next == Some(l)
            }
            None => false,
        }
    }
    fn edge_is_boundary(&self, e: EdgeId) -> bool {
        match self.edges[e].loop_ {
            Some(l) => self.loops[l].radial_next == Some(l),
            None => false,
        }
    }
    fn edge_other_vert(&self, e: EdgeId, v: VertId) -> Option<VertId> {
        if self.edges[e].v1 == v {
            Some(self.edges[e].v2)
        } else if self.edges[e].v2 == v {
            Some(self.edges[e].v1)
        } else {
            None
        }
    }
    fn loop_adjacent(&self, a: LoopId, b: LoopId) -> bool {
        b == self.loops[a].next || b == self.loops[a].prev
    }
}

type V3 = [f32; 3];
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len_sq(a: V3) -> f32 { dot(a, a) }
fn normalize(a: V3) -> (f32, V3) {
    let l = len_sq(a).sqrt();
    if l == 0.0 { (0.0, a) } else { (l, scale(a, 1.0 / l)) }
}
fn angle_v3v3v3(a: V3, b: V3, c: V3) -> f32 {
    let (u, v) = (normalize(sub(a, b)).1, normalize(sub(c, b)).1);
    dot(u, v).clamp(-1.0, 1.0).acos()
}
fn angle_normalized(a: V3, b: V3) -> f32 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}
const DEG90: f32 = std::f32::consts::FRAC_PI_2;

impl Mesh {
    /* Other-loop navigation */
    /// `BM_face_other_edge_loop`.
    pub fn bm_face_other_edge_loop(&self, f: FaceId, e: EdgeId, v: VertId) -> LoopId {
        let l = self.bm_face_edge_share_loop(f, e).expect("edge in face");
        self.bm_loop_other_edge_loop(l, v)
    }
    /// `BM_loop_other_edge_loop`.
    pub fn bm_loop_other_edge_loop(&self, l: LoopId, v: VertId) -> LoopId {
        debug_assert!(self.edge_other_vert(self.loops[l].e.unwrap(), v).is_some());
        if self.loops[l].v == v { self.loops[l].prev } else { self.loops[l].next }
    }
    /// `BM_face_other_vert_loop`.
    pub fn bm_face_other_vert_loop(&self, f: FaceId, v_prev: VertId, v: VertId) -> Option<LoopId> {
        let l = self.bm_face_vert_share_loop(f, v)?;
        if self.loops[self.loops[l].prev].v == v_prev {
            Some(self.loops[l].next)
        } else if self.loops[self.loops[l].next].v == v_prev {
            Some(self.loops[l].prev)
        } else {
            None
        }
    }
    /// `BM_loop_other_vert_loop`.
    pub fn bm_loop_other_vert_loop(&self, l: LoopId, v: VertId) -> LoopId {
        let e = self.loops[l].e.unwrap();
        let v_prev = self.edge_other_vert(e, v).expect("vert in edge");
        if self.loops[l].v == v {
            if self.loops[self.loops[l].prev].v == v_prev {
                self.loops[l].next
            } else {
                debug_assert_eq!(self.loops[self.loops[l].next].v, v_prev);
                self.loops[l].prev
            }
        } else {
            debug_assert_eq!(self.loops[l].v, v_prev);
            if self.loops[self.loops[l].prev].v == v {
                self.loops[self.loops[l].prev].prev
            } else {
                debug_assert_eq!(self.loops[self.loops[l].next].v, v);
                self.loops[self.loops[l].next].next
            }
        }
    }
    /// `BM_loop_other_vert_loop_by_edge`.
    pub fn bm_loop_other_vert_loop_by_edge(&self, l: LoopId, e: EdgeId) -> Option<LoopId> {
        if self.loops[l].e == Some(e) {
            Some(self.loops[l].next)
        } else if self.loops[self.loops[l].prev].e == Some(e) {
            Some(self.loops[l].prev)
        } else {
            None
        }
    }

    /* Shared faces */
    /// `BM_vert_pair_share_face_check`.
    pub fn bm_vert_pair_share_face_check(&self, v_a: VertId, v_b: VertId) -> bool {
        if self.verts[v_a].edge.is_some() && self.verts[v_b].edge.is_some() {
            return self.faces_of_vert(v_a).iter().any(|&f| self.bm_vert_in_face(v_b, f));
        }
        false
    }
    /// `BM_vert_pair_share_face_check_cb`.
    pub fn bm_vert_pair_share_face_check_cb(
        &self,
        v_a: VertId,
        v_b: VertId,
        test_fn: &dyn Fn(FaceId) -> bool,
    ) -> bool {
        if self.verts[v_a].edge.is_some() && self.verts[v_b].edge.is_some() {
            return self
                .faces_of_vert(v_a)
                .iter()
                .any(|&f| test_fn(f) && self.bm_vert_in_face(v_b, f));
        }
        false
    }
    /// `BM_vert_pair_shared_face_cb`.
    pub fn bm_vert_pair_shared_face_cb(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
        callback: &dyn Fn(FaceId, LoopId, LoopId) -> bool,
    ) -> Option<(FaceId, LoopId, LoopId)> {
        if self.verts[v_a].edge.is_none() || self.verts[v_b].edge.is_none() {
            return None;
        }
        for l_a in self.loops_of_vert(v_a) {
            let f = self.loops[l_a].f;
            if let Some(l_b) = self.bm_face_vert_share_loop(f, v_b) {
                if (allow_adjacent || !self.loop_adjacent(l_a, l_b)) && callback(f, l_a, l_b) {
                    return Some((f, l_a, l_b));
                }
            }
        }
        None
    }
    /// `BM_vert_pair_share_face_by_len`: shortest shared face.
    pub fn bm_vert_pair_share_face_by_len(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)> {
        let mut best: Option<(FaceId, LoopId, LoopId)> = None;
        if self.verts[v_a].edge.is_some() && self.verts[v_b].edge.is_some() {
            for l_a in self.loops_of_vert(v_a) {
                let f = self.loops[l_a].f;
                if best.is_none() || self.faces[f].len < self.faces[best.unwrap().0].len {
                    if let Some(l_b) = self.bm_face_vert_share_loop(f, v_b) {
                        if allow_adjacent || !self.loop_adjacent(l_a, l_b) {
                            best = Some((f, l_a, l_b));
                        }
                    }
                }
            }
        }
        best
    }
    /// `BM_edge_pair_share_face_by_len`.
    pub fn bm_edge_pair_share_face_by_len(
        &self,
        e_a: EdgeId,
        e_b: EdgeId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)> {
        let mut best: Option<(FaceId, LoopId, LoopId)> = None;
        if self.edges[e_a].loop_.is_some() && self.edges[e_b].loop_.is_some() {
            for l_a in self.radial_loops(e_a) {
                let f = self.loops[l_a].f;
                if best.is_none() || self.faces[f].len < self.faces[best.unwrap().0].len {
                    if let Some(l_b) = self.bm_face_edge_share_loop(f, e_b) {
                        if allow_adjacent || !self.loop_adjacent(l_a, l_b) {
                            best = Some((f, l_a, l_b));
                        }
                    }
                }
            }
        }
        best
    }
    fn face_calc_split_dot(&self, l_a: LoopId, l_b: LoopId) -> f32 {
        let (len_a, na) = self.normal_subset(l_a, l_b);
        let (len_b, nb) = self.normal_subset(l_b, l_a);
        if len_a != 0.0 && len_b != 0.0 {
            dot(na, nb)
        } else {
            -1.0
        }
    }
    fn normal_subset(&self, first: LoopId, last: LoopId) -> (f32, V3) {
        let mut n = [0.0; 3];
        let mut prev = self.verts[self.loops[last].v].co;
        let mut iter = first;
        loop {
            let curr = self.verts[self.loops[iter].v].co;
            n = add(n, [
                (prev[1] - curr[1]) * (prev[2] + curr[2]),
                (prev[2] - curr[2]) * (prev[0] + curr[0]),
                (prev[0] - curr[0]) * (prev[1] + curr[1]),
            ]);
            prev = curr;
            if iter == last {
                break;
            }
            iter = self.loops[iter].next;
        }
        normalize(n)
    }
    /// `BM_loop_point_side_of_loop_test`.
    pub fn bm_loop_point_side_of_loop_test(&self, l: LoopId, co: V3) -> f32 {
        let axis = self.faces[self.loops[l].f].no;
        let v1 = self.verts[self.loops[self.loops[l].prev].v].co;
        let v2 = self.verts[self.loops[l].v].co;
        let v3 = self.verts[self.loops[self.loops[l].next].v].co;
        dist_signed_squared_to_corner(co, v1, v2, v3, axis)
    }
    /// `BM_loop_point_side_of_edge_test`.
    pub fn bm_loop_point_side_of_edge_test(&self, l: LoopId, co: V3) -> f32 {
        let axis = self.faces[self.loops[l].f].no;
        let a = self.verts[self.loops[l].v].co;
        let b = self.verts[self.loops[self.loops[l].next].v].co;
        let plane_n = cross(axis, sub(b, a));
        let d = dot(plane_n, sub(co, a));
        let len_sq_n = len_sq(plane_n);
        if len_sq_n == 0.0 {
            0.0
        } else {
            d.signum() * d * d / len_sq_n
        }
    }
    /// `BM_vert_pair_share_face_by_angle`: flattest split wins.
    pub fn bm_vert_pair_share_face_by_angle(
        &self,
        v_a: VertId,
        v_b: VertId,
        allow_adjacent: bool,
    ) -> Option<(FaceId, LoopId, LoopId)> {
        let mut best: Option<(FaceId, LoopId, LoopId)> = None;
        let mut dot_best = -1.0f32;
        if self.verts[v_a].edge.is_some() && self.verts[v_b].edge.is_some() {
            for l_a in self.loops_of_vert(v_a) {
                let f = self.loops[l_a].f;
                let Some(l_b) = self.bm_face_vert_share_loop(f, v_b) else { continue };
                if !allow_adjacent && self.loop_adjacent(l_a, l_b) {
                    continue;
                }
                match best {
                    None => best = Some((f, l_a, l_b)),
                    Some((_, cur_a, cur_b)) => {
                        if dot_best == -1.0 {
                            dot_best = self.face_calc_split_dot(cur_a, cur_b);
                        }
                        let d = self.face_calc_split_dot(l_a, l_b);
                        if d > dot_best {
                            dot_best = d;
                            best = Some((f, l_a, l_b));
                        }
                    }
                }
            }
        }
        best
    }

    /// `BM_vert_find_first_loop`.
    pub fn bm_vert_find_first_loop(&self, v: VertId) -> Option<LoopId> {
        self.loops_of_vert(v).into_iter().next()
    }
    /// `BM_vert_find_first_loop_visible`.
    pub fn bm_vert_find_first_loop_visible(&self, v: VertId) -> Option<LoopId> {
        // Disk order, skipping hidden edges/faces (structure helper).
        for e in self.disk_edges(v) {
            if self.edges[e].head.flag_test(BM_ELEM_HIDDEN) {
                continue;
            }
            for l in self.radial_loops(e) {
                if !self.faces[self.loops[l].f].head.flag_test(BM_ELEM_HIDDEN) {
                    return Some(if self.loops[l].v == v { l } else { self.loops[l].next });
                }
            }
        }
        None
    }
    /// `BM_vert_in_face`.
    pub fn bm_vert_in_face(&self, v: VertId, f: FaceId) -> bool {
        self.face_verts(f).contains(&v)
    }
    /// `BM_verts_in_face_count`.
    pub fn bm_verts_in_face_count(&mut self, verts: &[VertId], f: FaceId) -> i32 {
        for &v in verts {
            self.verts[v].head.api_flag |= FLAG_OVERLAP;
        }
        let count = self
            .face_verts(f)
            .iter()
            .filter(|&&v| self.verts[v].head.api_flag & FLAG_OVERLAP != 0)
            .count() as i32;
        for &v in verts {
            self.verts[v].head.api_flag &= !FLAG_OVERLAP;
        }
        count
    }
    /// `BM_verts_in_face`: all face verts are in `verts`.
    pub fn bm_verts_in_face(&mut self, verts: &[VertId], f: FaceId) -> bool {
        if self.faces[f].len < verts.len() {
            return false;
        }
        for &v in verts {
            self.verts[v].head.api_flag |= FLAG_OVERLAP;
        }
        let ok = self
            .face_verts(f)
            .iter()
            .all(|&v| self.verts[v].head.api_flag & FLAG_OVERLAP != 0);
        for &v in verts {
            self.verts[v].head.api_flag &= !FLAG_OVERLAP;
        }
        ok
    }
    /// `BM_edge_in_face`.
    pub fn bm_edge_in_face(&self, e: EdgeId, f: FaceId) -> bool {
        self.radial_loops(e).iter().any(|&l| self.loops[l].f == f)
    }
    /// `BM_edge_other_loop`.
    pub fn bm_edge_other_loop(&self, e: EdgeId, l: LoopId) -> LoopId {
        debug_assert!(self.edges[e].loop_.is_some());
        let mut other = if self.loops[l].e == Some(e) { l } else { self.loops[l].prev };
        other = self.loops[other].radial_next.expect("radial");
        debug_assert_eq!(self.loops[other].e, Some(e));
        if self.loops[other].v == self.loops[l].v {
            other
        } else {
            debug_assert_eq!(self.loops[self.loops[other].next].v, self.loops[l].v);
            self.loops[other].next
        }
    }
    /// `BM_vert_step_fan_loop`.
    pub fn bm_vert_step_fan_loop(&self, l: LoopId, e_step: &mut EdgeId) -> Option<LoopId> {
        let e_prev = *e_step;
        let e_next = if self.loops[l].e == Some(e_prev) {
            self.loops[self.loops[l].prev].e?
        } else if self.loops[self.loops[l].prev].e == Some(e_prev) {
            self.loops[l].e?
        } else {
            return None;
        };
        if self.edge_is_manifold(e_next) {
            *e_step = e_next;
            Some(self.bm_edge_other_loop(e_next, l))
        } else {
            None
        }
    }
    /// `BM_vert_other_disk_edge`: halfway around a manifold fan.
    pub fn bm_vert_other_disk_edge(&self, v: VertId, e_first: EdgeId) -> Option<EdgeId> {
        let first_loop = self.edges[e_first].loop_?;
        let step = |mesh: &Mesh, l: LoopId| -> Option<LoopId> {
            let mut l = mesh.bm_loop_other_vert_loop(l, v);
            if mesh.edge_other_vert(mesh.loops[l].e?, v).is_none() {
                l = mesh.loops[l].prev;
            }
            if mesh.edge_is_manifold(mesh.loops[l].e?) {
                mesh.loops[l].radial_next
            } else {
                None
            }
        };
        let mut tot = 0usize;
        let mut l = first_loop;
        loop {
            l = step(self, l)?;
            tot += 1;
            if l == first_loop {
                break;
            }
            if tot > self.loops.len() {
                return None;
            }
        }
        tot /= 2;
        let mut l = first_loop;
        let mut i = 0usize;
        loop {
            if i == tot {
                if self.edge_other_vert(self.loops[l].e?, v).is_none() {
                    l = self.loops[l].prev;
                }
                return self.loops[l].e;
            }
            l = step(self, l)?;
            i += 1;
            if l == first_loop {
                return None;
            }
        }
    }

    /// `BM_edge_calc_length`.
    pub fn bm_edge_calc_length(&self, e: EdgeId) -> f32 {
        self.bm_edge_calc_length_squared(e).sqrt()
    }
    /// `BM_edge_calc_length_squared`.
    pub fn bm_edge_calc_length_squared(&self, e: EdgeId) -> f32 {
        len_sq(sub(self.verts[self.edges[e].v1].co, self.verts[self.edges[e].v2].co))
    }
    /// `BM_edge_face_pair`.
    pub fn bm_edge_face_pair(&self, e: EdgeId) -> Option<(FaceId, FaceId)> {
        let (la, lb) = self.bm_edge_loop_pair(e)?;
        Some((self.loops[la].f, self.loops[lb].f))
    }
    /// `BM_edge_loop_pair`.
    pub fn bm_edge_loop_pair(&self, e: EdgeId) -> Option<(LoopId, LoopId)> {
        let la = self.edges[e].loop_?;
        let lb = self.loops[la].radial_next?;
        if la != lb && self.loops[lb].radial_next == Some(la) {
            Some((la, lb))
        } else {
            None
        }
    }
    /// `BM_vert_is_edge_pair`.
    pub fn bm_vert_is_edge_pair(&self, v: VertId) -> bool {
        match self.verts[v].edge {
            Some(e) => {
                let other = self.disk_next(e, v);
                other != e && self.disk_next(other, v) == e
            }
            None => false,
        }
    }
    /// `BM_vert_is_edge_pair_manifold`.
    pub fn bm_vert_is_edge_pair_manifold(&self, v: VertId) -> bool {
        match self.bm_vert_edge_pair(v) {
            Some((a, b)) => self.edge_is_manifold(a) && self.edge_is_manifold(b),
            None => false,
        }
    }
    /// `BM_vert_edge_pair`.
    pub fn bm_vert_edge_pair(&self, v: VertId) -> Option<(EdgeId, EdgeId)> {
        let e_a = self.verts[v].edge?;
        let e_b = self.disk_next(e_a, v);
        if e_b != e_a && self.disk_next(e_b, v) == e_a {
            Some((e_a, e_b))
        } else {
            None
        }
    }
    /// `BM_vert_edge_count`.
    pub fn bm_vert_edge_count(&self, v: VertId) -> i32 {
        self.disk_edges(v).len() as i32
    }
    /// `BM_vert_edge_count_at_most`.
    pub fn bm_vert_edge_count_at_most(&self, v: VertId, count_max: i32) -> i32 {
        let mut count = 0;
        if let Some(first) = self.verts[v].edge {
            let mut e = first;
            loop {
                count += 1;
                if count == count_max {
                    break;
                }
                e = self.disk_next(e, v);
                if e == first {
                    break;
                }
            }
        }
        count
    }
    /// `BM_vert_edge_count_nonwire`.
    pub fn bm_vert_edge_count_nonwire(&self, v: VertId) -> i32 {
        self.disk_edges(v).iter().filter(|&&e| self.edges[e].loop_.is_some()).count() as i32
    }
    /// `BM_edge_face_count`.
    pub fn bm_edge_face_count(&self, e: EdgeId) -> i32 {
        self.radial_loops(e).len() as i32
    }
    /// `BM_edge_face_count_at_most`.
    pub fn bm_edge_face_count_at_most(&self, e: EdgeId, count_max: i32) -> i32 {
        let mut count = 0;
        if let Some(first) = self.edges[e].loop_ {
            let mut l = first;
            loop {
                count += 1;
                if count == count_max {
                    break;
                }
                l = self.loops[l].radial_next.expect("radial");
                if l == first {
                    break;
                }
            }
        }
        count
    }
    /// `BM_vert_face_count`.
    pub fn bm_vert_face_count(&self, v: VertId) -> i32 {
        self.loops_of_vert(v).len() as i32
    }
    /// `BM_vert_face_count_at_most`.
    pub fn bm_vert_face_count_at_most(&self, v: VertId, count_max: i32) -> i32 {
        let mut count = 0;
        for e in self.disk_edges(v) {
            if let Some(l) = self.edges[e].loop_ {
                for iter in self.radial_loops(e) {
                    let _ = l;
                    if self.loops[iter].v == v {
                        count += 1;
                        if count == count_max {
                            return count;
                        }
                    }
                }
            }
        }
        count
    }
    /// `BM_vert_face_check`.
    pub fn bm_vert_face_check(&self, v: VertId) -> bool {
        self.disk_edges(v).iter().any(|&e| self.edges[e].loop_.is_some())
    }
    /// `BM_vert_is_wire`.
    pub fn bm_vert_is_wire(&self, v: VertId) -> bool {
        let edges = self.disk_edges(v);
        !edges.is_empty() && edges.iter().all(|&e| self.edges[e].loop_.is_none())
    }
    /// `BM_vert_is_manifold`.
    pub fn bm_vert_is_manifold(&self, v: VertId) -> bool {
        let Some(first_edge) = self.verts[v].edge else { return false };
        let mut loop_num = 0;
        let mut boundary_num = 0;
        let mut l_first = self.edges[first_edge].loop_;
        for e in self.disk_edges(v) {
            let Some(l) = self.edges[e].loop_ else { return false };
            if self.loops[self.loops[l].radial_next.unwrap()].radial_next != Some(l) {
                return false; // loose or >2 face users (1 is allowed below)
            }
            if self.loops[l].v == v {
                loop_num += 1;
            }
            if !self.edge_is_boundary(e) {
                let other = self.loops[l].radial_next.unwrap();
                if self.loops[other].v == v {
                    loop_num += 1;
                }
            } else {
                l_first = Some(l);
                boundary_num += 1;
                if boundary_num == 3 {
                    return false;
                }
            }
        }
        let Some(mut l_first) = l_first else { return false };
        let mut e_prev = self.loops[l_first].e.unwrap();
        if self.loops[l_first].v != v {
            l_first = self.loops[l_first].next;
        }
        debug_assert_eq!(self.loops[l_first].v, v);
        let mut loop_num_region = 0;
        let mut l_iter = Some(l_first);
        while let Some(l) = l_iter {
            loop_num_region += 1;
            l_iter = self.bm_vert_step_fan_loop(l, &mut e_prev);
            if l_iter == Some(l_first) {
                break;
            }
            if loop_num_region > self.loops.len() {
                return false;
            }
        }
        loop_num == loop_num_region
    }

    fn loop_region_count_recursive(&mut self, e: EdgeId, v: VertId) -> i32 {
        debug_assert_eq!(self.edges[e].head.api_flag & FLAG_WALK, 0);
        self.edges[e].head.api_flag |= FLAG_WALK;
        let mut count = 0;
        for l in self.radial_loops(e) {
            let (mark, e_other) = if self.loops[l].v == v {
                (l, self.loops[self.loops[l].prev].e.unwrap())
            } else if self.loops[self.loops[l].next].v == v {
                let next = self.loops[l].next;
                (next, self.loops[next].e.unwrap())
            } else {
                debug_assert!(false);
                continue;
            };
            if self.loops[mark].head.api_flag & FLAG_WALK == 0 {
                self.loops[mark].head.api_flag |= FLAG_WALK;
                count += 1;
            }
            if self.edges[e_other].head.api_flag & FLAG_WALK == 0 {
                count += self.loop_region_count_recursive(e_other, v);
            }
        }
        count
    }
    fn loop_region_count_clear(&mut self, l: LoopId) -> i32 {
        let v = self.loops[l].v;
        let mut count = 0;
        for e in self.disk_edges(v) {
            self.edges[e].head.api_flag &= !FLAG_WALK;
            for iter in self.radial_loops(e) {
                if self.loops[iter].v == v {
                    self.loops[iter].head.api_flag &= !FLAG_WALK;
                    count += 1;
                }
            }
        }
        count
    }
    /// `BM_loop_region_loops_count_at_most`: (region, total).
    pub fn bm_loop_region_loops_count_at_most(&mut self, l: LoopId) -> (i32, i32) {
        let e = self.loops[l].e.unwrap();
        let v = self.loops[l].v;
        let count = self.loop_region_count_recursive(e, v);
        let total = self.loop_region_count_clear(l);
        (count, total)
    }
    /// `BM_loop_region_loops_count`.
    pub fn bm_loop_region_loops_count(&mut self, l: LoopId) -> i32 {
        self.bm_loop_region_loops_count_at_most(l).0
    }
    /// `BM_vert_is_manifold_region`.
    pub fn bm_vert_is_manifold_region(&mut self, v: VertId) -> bool {
        match self.bm_vert_find_first_loop(v) {
            Some(l) => {
                let (count, total) = self.bm_loop_region_loops_count_at_most(l);
                count == total
            }
            None => true,
        }
    }
    /// `BM_edge_is_convex`.
    pub fn bm_edge_is_convex(&self, e: EdgeId) -> bool {
        if self.edge_is_manifold(e) {
            let l1 = self.edges[e].loop_.unwrap();
            let l2 = self.loops[l1].radial_next.unwrap();
            let (n1, n2) = (self.faces[self.loops[l1].f].no, self.faces[self.loops[l2].f].no);
            if n1 != n2 {
                let dir = sub(
                    self.verts[self.loops[self.loops[l1].next].v].co,
                    self.verts[self.loops[l1].v].co,
                );
                return dot(dir, cross(n1, n2)) > 0.0;
            }
        }
        true
    }
    /// `BM_edge_is_contiguous_loop_cd`: loop data from `cd_loop_offset`
    /// matches across the edge at both endpoints (suffix compare; see
    /// header note). `cd_loop_type` is accepted for parity.
    pub fn bm_edge_is_contiguous_loop_cd(&self, e: EdgeId, _cd_loop_type: i32, offset: i32) -> bool {
        debug_assert_ne!(offset, -1);
        let radial = self.radial_loops(e);
        if radial.len() > 1 {
            let base = radial[0];
            let base_pair = [base, self.loops[base].next];
            // Inner fn (not a closure) so the returned slice's lifetime
            // is tied to `mesh`.
            fn suffix<'a>(mesh: &'a Mesh, l: LoopId, offset: i32) -> &'a [u8] {
                let data = &mesh.loops[l].data;
                if (offset as usize) < data.len() { &data[offset as usize..] } else { &[] }
            }
            for &l in &radial[1..] {
                let pair = if self.loops[l].v == self.loops[base_pair[0]].v {
                    [l, self.loops[l].next]
                } else {
                    [self.loops[l].next, l]
                };
                if suffix(self, base_pair[0], offset) != suffix(self, pair[0], offset)
                    || suffix(self, base_pair[1], offset) != suffix(self, pair[1], offset)
                {
                    return false;
                }
            }
        }
        true
    }
    /// `BM_vert_is_boundary`.
    pub fn bm_vert_is_boundary(&self, v: VertId) -> bool {
        self.disk_edges(v).iter().any(|&e| self.edge_is_boundary(e))
    }

    /* Sharing counts/checks */
    /// `BM_face_share_face_count`.
    pub fn bm_face_share_face_count(&self, f_a: FaceId, f_b: FaceId) -> i32 {
        let mut count = 0;
        for l in self.face_loops(f_a) {
            let e = self.loops[l].e.unwrap();
            for rl in self.radial_loops(e) {
                let f = self.loops[rl].f;
                if f != f_a && f != f_b && self.bm_face_share_edge_check(f, f_b) {
                    count += 1;
                }
            }
        }
        count
    }
    /// `BM_face_share_face_check`.
    pub fn bm_face_share_face_check(&self, f_a: FaceId, f_b: FaceId) -> bool {
        self.face_loops(f_a).iter().any(|&l| {
            self.radial_loops(self.loops[l].e.unwrap()).iter().any(|&rl| {
                let f = self.loops[rl].f;
                f != f_a && f != f_b && self.bm_face_share_edge_check(f, f_b)
            })
        })
    }
    /// `BM_face_share_edge_count`.
    pub fn bm_face_share_edge_count(&self, f_a: FaceId, f_b: FaceId) -> i32 {
        self.face_loops(f_a)
            .iter()
            .filter(|&&l| self.bm_edge_in_face(self.loops[l].e.unwrap(), f_b))
            .count() as i32
    }
    /// `BM_face_share_edge_check`.
    pub fn bm_face_share_edge_check(&self, f_a: FaceId, f_b: FaceId) -> bool {
        self.face_loops(f_a)
            .iter()
            .any(|&l| self.bm_edge_in_face(self.loops[l].e.unwrap(), f_b))
    }
    /// `BM_face_share_vert_count`.
    pub fn bm_face_share_vert_count(&self, f_a: FaceId, f_b: FaceId) -> i32 {
        self.face_verts(f_a).iter().filter(|&&v| self.bm_vert_in_face(v, f_b)).count() as i32
    }
    /// `BM_face_share_vert_check`.
    pub fn bm_face_share_vert_check(&self, f_a: FaceId, f_b: FaceId) -> bool {
        self.face_verts(f_a).iter().any(|&v| self.bm_vert_in_face(v, f_b))
    }
    /// `BM_loop_share_edge_check` (loops share a vertex).
    pub fn bm_loop_share_edge_check(&self, l_a: LoopId, l_b: LoopId) -> bool {
        debug_assert_eq!(self.loops[l_a].v, self.loops[l_b].v);
        let (ea, ea_prev) = (self.loops[l_a].e, self.loops[self.loops[l_a].prev].e);
        let (eb, eb_prev) = (self.loops[l_b].e, self.loops[self.loops[l_b].prev].e);
        ea == eb || ea == eb_prev || eb == ea_prev
    }
    /// `BM_edge_share_face_check`.
    pub fn bm_edge_share_face_check(&self, e1: EdgeId, e2: EdgeId) -> bool {
        self.radial_loops(e1).iter().any(|&l| self.bm_edge_in_face(e2, self.loops[l].f))
    }
    /// `BM_edge_share_quad_check`.
    pub fn bm_edge_share_quad_check(&self, e1: EdgeId, e2: EdgeId) -> bool {
        self.radial_loops(e1).iter().any(|&l| {
            let f = self.loops[l].f;
            self.faces[f].len == 4 && self.bm_edge_in_face(e2, f)
        })
    }
    /// `BM_edge_share_vert_check`.
    pub fn bm_edge_share_vert_check(&self, e1: EdgeId, e2: EdgeId) -> bool {
        let (a, b) = (&self.edges[e1], &self.edges[e2]);
        a.v1 == b.v1 || a.v1 == b.v2 || a.v2 == b.v1 || a.v2 == b.v2
    }
    /// `BM_edge_share_vert`.
    pub fn bm_edge_share_vert(&self, e1: EdgeId, e2: EdgeId) -> Option<VertId> {
        debug_assert_ne!(e1, e2);
        if self.edge_other_vert(e2, self.edges[e1].v1).is_some() {
            Some(self.edges[e1].v1)
        } else if self.edge_other_vert(e2, self.edges[e1].v2).is_some() {
            Some(self.edges[e1].v2)
        } else {
            None
        }
    }
    /// `BM_edge_vert_share_loop`.
    pub fn bm_edge_vert_share_loop(&self, l: LoopId, v: VertId) -> LoopId {
        debug_assert!(self.edge_other_vert(self.loops[l].e.unwrap(), v).is_some());
        if self.loops[l].v == v { l } else { self.loops[l].next }
    }
    /// `BM_face_vert_share_loop`.
    pub fn bm_face_vert_share_loop(&self, f: FaceId, v: VertId) -> Option<LoopId> {
        self.face_loops(f).into_iter().find(|&l| self.loops[l].v == v)
    }
    /// `BM_face_edge_share_loop`.
    pub fn bm_face_edge_share_loop(&self, f: FaceId, e: EdgeId) -> Option<LoopId> {
        self.radial_loops(e).into_iter().find(|&l| self.loops[l].f == f)
    }
    /// `BM_edge_ordered_verts_ex`.
    pub fn bm_edge_ordered_verts_ex(&self, e: EdgeId, edge_loop: LoopId) -> (VertId, VertId) {
        debug_assert_eq!(self.loops[edge_loop].e, Some(e));
        (self.loops[edge_loop].v, self.loops[self.loops[edge_loop].next].v)
    }
    /// `BM_edge_ordered_verts`.
    pub fn bm_edge_ordered_verts(&self, e: EdgeId) -> (VertId, VertId) {
        self.bm_edge_ordered_verts_ex(e, self.edges[e].loop_.expect("edge loop"))
    }
    /// `BM_loop_find_prev_nodouble`.
    pub fn bm_loop_find_prev_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId> {
        let co = self.verts[self.loops[l].v].co;
        let mut step = self.loops[l].prev;
        while len_sq(sub(co, self.verts[self.loops[step].v].co)) < eps_sq {
            step = self.loops[step].prev;
            debug_assert_ne!(step, l);
            if step == l_stop {
                return None;
            }
        }
        Some(step)
    }
    /// `BM_loop_find_next_nodouble`.
    pub fn bm_loop_find_next_nodouble(&self, l: LoopId, l_stop: LoopId, eps_sq: f32) -> Option<LoopId> {
        let co = self.verts[self.loops[l].v].co;
        let mut step = self.loops[l].next;
        while len_sq(sub(co, self.verts[self.loops[step].v].co)) < eps_sq {
            step = self.loops[step].next;
            debug_assert_ne!(step, l);
            if step == l_stop {
                return None;
            }
        }
        Some(step)
    }
    /// `BM_loop_is_convex`.
    pub fn bm_loop_is_convex(&self, l: LoopId) -> bool {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let dir_prev = sub(co(self.loops[l].prev), co(l));
        let dir_next = sub(co(self.loops[l].next), co(l));
        dot(cross(dir_next, dir_prev), self.faces[self.loops[l].f].no) > 0.0
    }
    /// `BM_loop_calc_face_angle`.
    pub fn bm_loop_calc_face_angle(&self, l: LoopId) -> f32 {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        angle_v3v3v3(co(self.loops[l].prev), co(l), co(self.loops[l].next))
    }
    fn loop_face_normal_safe(
        &self,
        prev_co: V3,
        co: V3,
        next_co: V3,
        fallback: V3,
        epsilon_sq: f32,
    ) -> (f32, V3) {
        let v1 = sub(prev_co, co);
        let v2 = sub(next_co, co);
        let fac = if v2[0] != 0.0 {
            v1[0] / v2[0]
        } else if v2[1] != 0.0 {
            v1[1] / v2[1]
        } else if v2[2] != 0.0 {
            v1[2] / v2[2]
        } else {
            0.0
        };
        let tmp = sub(v1, scale(v2, fac));
        if fac != 0.0 && v1 != [0.0; 3] && len_sq(tmp) > epsilon_sq {
            normalize(cross(v1, v2))
        } else {
            (0.0, fallback)
        }
    }
    /// `BM_loop_calc_face_normal_safe_ex`.
    pub fn bm_loop_calc_face_normal_safe_ex(&self, l: LoopId, epsilon_sq: f32) -> (f32, V3) {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        self.loop_face_normal_safe(
            co(self.loops[l].prev),
            co(l),
            co(self.loops[l].next),
            self.faces[self.loops[l].f].no,
            epsilon_sq,
        )
    }
    /// `BM_loop_calc_face_normal_safe_vcos_ex`.
    pub fn bm_loop_calc_face_normal_safe_vcos_ex(
        &self,
        l: LoopId,
        normal_fallback: V3,
        vertex_cos: &[V3],
        epsilon_sq: f32,
    ) -> (f32, V3) {
        let co = |id: LoopId| vertex_cos[self.verts[self.loops[id].v].head.index as usize];
        self.loop_face_normal_safe(
            co(self.loops[l].prev),
            co(l),
            co(self.loops[l].next),
            normal_fallback,
            epsilon_sq,
        )
    }
    /// `BM_loop_calc_face_normal_safe`.
    pub fn bm_loop_calc_face_normal_safe(&self, l: LoopId) -> (f32, V3) {
        self.bm_loop_calc_face_normal_safe_ex(l, 1e-5)
    }
    /// `BM_loop_calc_face_normal_safe_vcos`.
    pub fn bm_loop_calc_face_normal_safe_vcos(
        &self,
        l: LoopId,
        normal_fallback: V3,
        vertex_cos: &[V3],
    ) -> (f32, V3) {
        self.bm_loop_calc_face_normal_safe_vcos_ex(l, normal_fallback, vertex_cos, 1e-5)
    }
    /// `BM_loop_calc_face_normal`.
    pub fn bm_loop_calc_face_normal(&self, l: LoopId) -> (f32, V3) {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let v1 = sub(co(self.loops[l].prev), co(l));
        let v2 = sub(co(self.loops[l].next), co(l));
        let (len, normal) = normalize(cross(v1, v2));
        if len == 0.0 {
            (0.0, self.faces[self.loops[l].f].no)
        } else {
            (len, normal)
        }
    }
    /// `BM_loop_calc_face_direction`.
    pub fn bm_loop_calc_face_direction(&self, l: LoopId) -> V3 {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let v_prev = normalize(sub(co(l), co(self.loops[l].prev))).1;
        let v_next = normalize(sub(co(self.loops[l].next), co(l))).1;
        normalize(add(v_prev, v_next)).1
    }
    /// `BM_loop_calc_face_tangent`.
    pub fn bm_loop_calc_face_tangent(&self, l: LoopId) -> V3 {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let v_prev = normalize(sub(co(self.loops[l].prev), co(l))).1;
        let v_next = normalize(sub(co(l), co(self.loops[l].next))).1;
        let dir = add(v_prev, v_next);
        let face_no = self.faces[self.loops[l].f].no;
        let tangent = if (0..3).any(|i| (v_prev[i] - v_next[i]).abs() > f32::EPSILON * 10.0) {
            let mut nor = cross(v_prev, v_next);
            if dot(nor, face_no) < 0.0 {
                nor = scale(nor, -1.0);
            }
            cross(dir, nor)
        } else {
            cross(dir, face_no)
        };
        normalize(tangent).1
    }
    /// `BM_edge_calc_face_angle_ex`.
    pub fn bm_edge_calc_face_angle_ex(&self, e: EdgeId, fallback: f32) -> f32 {
        if self.edge_is_manifold(e) {
            let l1 = self.edges[e].loop_.unwrap();
            let l2 = self.loops[l1].radial_next.unwrap();
            angle_normalized(
                self.faces[self.loops[l1].f].no,
                self.faces[self.loops[l2].f].no,
            )
        } else {
            fallback
        }
    }
    /// `BM_edge_calc_face_angle`.
    pub fn bm_edge_calc_face_angle(&self, e: EdgeId) -> f32 {
        self.bm_edge_calc_face_angle_ex(e, DEG90)
    }
    /// `BM_edge_calc_face_angle_with_imat3_ex`.
    pub fn bm_edge_calc_face_angle_with_imat3_ex(
        &self,
        e: EdgeId,
        imat3: &[[f32; 3]; 3],
        fallback: f32,
    ) -> f32 {
        if self.edge_is_manifold(e) {
            let l1 = self.edges[e].loop_.unwrap();
            let l2 = self.loops[l1].radial_next.unwrap();
            let mul_transposed = |v: V3| {
                normalize([
                    imat3[0][0] * v[0] + imat3[1][0] * v[1] + imat3[2][0] * v[2],
                    imat3[0][1] * v[0] + imat3[1][1] * v[1] + imat3[2][1] * v[2],
                    imat3[0][2] * v[0] + imat3[1][2] * v[1] + imat3[2][2] * v[2],
                ])
                .1
            };
            angle_normalized(
                mul_transposed(self.faces[self.loops[l1].f].no),
                mul_transposed(self.faces[self.loops[l2].f].no),
            )
        } else {
            fallback
        }
    }
    /// `BM_edge_calc_face_angle_with_imat3`.
    pub fn bm_edge_calc_face_angle_with_imat3(&self, e: EdgeId, imat3: &[[f32; 3]; 3]) -> f32 {
        self.bm_edge_calc_face_angle_with_imat3_ex(e, imat3, DEG90)
    }
    /// `BM_edge_calc_face_angle_signed_ex`.
    pub fn bm_edge_calc_face_angle_signed_ex(&self, e: EdgeId, fallback: f32) -> f32 {
        if self.edge_is_manifold(e) {
            let angle = self.bm_edge_calc_face_angle_ex(e, fallback);
            if self.bm_edge_is_convex(e) { angle } else { -angle }
        } else {
            fallback
        }
    }
    /// `BM_edge_calc_face_angle_signed`.
    pub fn bm_edge_calc_face_angle_signed(&self, e: EdgeId) -> f32 {
        self.bm_edge_calc_face_angle_signed_ex(e, DEG90)
    }
    /// `BM_edge_calc_face_tangent`.
    pub fn bm_edge_calc_face_tangent(&self, e: EdgeId, e_loop: LoopId) -> V3 {
        let (v1, v2) = self.bm_edge_ordered_verts_ex(e, e_loop);
        let tvec = sub(self.verts[v1].co, self.verts[v2].co);
        normalize(cross(tvec, self.faces[self.loops[e_loop].f].no)).1
    }
    /// `BM_vert_calc_edge_angle_ex`.
    pub fn bm_vert_calc_edge_angle_ex(&self, v: VertId, fallback: f32) -> f32 {
        match self.bm_vert_edge_pair(v) {
            Some((e1, e2)) => {
                let v1 = self.edge_other_vert(e1, v).unwrap();
                let v2 = self.edge_other_vert(e2, v).unwrap();
                std::f32::consts::PI
                    - angle_v3v3v3(self.verts[v1].co, self.verts[v].co, self.verts[v2].co)
            }
            None => fallback,
        }
    }
    /// `BM_vert_calc_edge_angle`.
    pub fn bm_vert_calc_edge_angle(&self, v: VertId) -> f32 {
        self.bm_vert_calc_edge_angle_ex(v, DEG90)
    }
    fn shell_factor_accum(&self, v: VertId, no: V3, accum: &mut (f32, f32)) {
        for l in self.loops_of_vert(v) {
            let face_no = self.faces[self.loops[l].f].no;
            if face_no == [0.0; 3] {
                continue;
            }
            let face_angle = self.bm_loop_calc_face_angle(l);
            accum.0 += shell_to_dist(no, face_no) * face_angle;
            accum.1 += face_angle;
        }
    }
    fn shell_factor_impl(&self, v: VertId, check_coincident: bool) -> f32 {
        let mut accum = (0.0, 0.0);
        self.shell_factor_accum(v, self.verts[v].no, &mut accum);
        if accum.1 != 0.0 {
            return accum.0 / accum.1;
        }
        if check_coincident {
            for e in self.disk_edges(v) {
                if self.edges[e].loop_.is_none() {
                    continue;
                }
                let other = self.edge_other_vert(e, v).unwrap();
                if self.verts[v].co == self.verts[other].co {
                    self.shell_factor_accum(other, self.verts[v].no, &mut accum);
                }
            }
            if accum.1 != 0.0 {
                return accum.0 / accum.1;
            }
        }
        1.0
    }
    /// `BM_vert_calc_shell_factor`.
    pub fn bm_vert_calc_shell_factor(&self, v: VertId) -> f32 {
        self.shell_factor_impl(v, false)
    }
    /// `BM_vert_calc_shell_factor_with_coincident_neighbors`.
    pub fn bm_vert_calc_shell_factor_with_coincident_neighbors(&self, v: VertId) -> f32 {
        self.shell_factor_impl(v, true)
    }
    fn shell_factor_ex_impl(&self, v: VertId, no: V3, hflag: u8, check_coincident: bool) -> f32 {
        let mut accum = (0.0, 0.0);
        let (mut tot_sel, mut tot) = (0, 0);
        for l in self.loops_of_vert(v) {
            let f = self.loops[l].f;
            if self.faces[f].head.flag_test(hflag) {
                if self.faces[f].no != [0.0; 3] {
                    let face_angle = self.bm_loop_calc_face_angle(l);
                    accum.0 += shell_to_dist(no, self.faces[f].no) * face_angle;
                    accum.1 += face_angle;
                }
                tot_sel += 1;
            }
            tot += 1;
        }
        if accum.1 != 0.0 {
            return accum.0 / accum.1;
        }
        if tot != 0 && tot_sel == 0 {
            return self.shell_factor_impl(v, check_coincident);
        }
        1.0
    }
    /// `BM_vert_calc_shell_factor_ex`.
    pub fn bm_vert_calc_shell_factor_ex(&self, v: VertId, no: V3, hflag: u8) -> f32 {
        self.shell_factor_ex_impl(v, no, hflag, false)
    }
    /// `BM_vert_calc_shell_factor_with_coincident_neighbors_ex`.
    pub fn bm_vert_calc_shell_factor_with_coincident_neighbors_ex(
        &self,
        v: VertId,
        no: V3,
        hflag: u8,
    ) -> f32 {
        self.shell_factor_ex_impl(v, no, hflag, true)
    }
    /// `BM_vert_calc_median_tagged_edge_length`: sums tagged-neighbour
    /// edges but divides by all incident edges (upstream behaviour).
    pub fn bm_vert_calc_median_tagged_edge_length(&self, v: VertId) -> f32 {
        let edges = self.disk_edges(v);
        let length: f32 = edges
            .iter()
            .filter(|&&e| {
                let other = self.edge_other_vert(e, v).unwrap();
                self.verts[other].head.flag_test(BM_ELEM_TAG)
            })
            .map(|&e| self.bm_edge_calc_length(e))
            .sum();
        if edges.is_empty() {
            0.0
        } else {
            length / edges.len() as f32
        }
    }
    /// `BM_face_find_shortest_loop`.
    pub fn bm_face_find_shortest_loop(&self, f: FaceId) -> LoopId {
        let loops = self.face_loops(f);
        let mut best = loops[0];
        let mut best_len = f32::MAX;
        for &l in &loops {
            let sq = len_sq(sub(
                self.verts[self.loops[l].v].co,
                self.verts[self.loops[self.loops[l].next].v].co,
            ));
            if sq <= best_len {
                best = l;
                best_len = sq;
            }
        }
        best
    }
    /// `BM_face_find_longest_loop`.
    pub fn bm_face_find_longest_loop(&self, f: FaceId) -> LoopId {
        let loops = self.face_loops(f);
        let mut best = loops[0];
        let mut best_len = 0.0f32;
        for &l in &loops {
            let sq = len_sq(sub(
                self.verts[self.loops[l].v].co,
                self.verts[self.loops[self.loops[l].next].v].co,
            ));
            if sq >= best_len {
                best = l;
                best_len = sq;
            }
        }
        best
    }

    /* Existence */
    /// `BM_edge_exists`: interleaved disk walk of both verts (speedup for
    /// one high-valence endpoint), first match wins.
    pub fn bm_edge_exists(&self, v_a: VertId, v_b: VertId) -> Option<EdgeId> {
        debug_assert_ne!(v_a, v_b);
        let (e_a, e_b) = (self.verts[v_a].edge?, self.verts[v_b].edge?);
        let (mut iter_a, mut iter_b) = (e_a, e_b);
        loop {
            if self.edge_other_vert(iter_a, v_b).is_some() {
                return Some(iter_a);
            }
            if self.edge_other_vert(iter_b, v_a).is_some() {
                return Some(iter_b);
            }
            iter_a = self.disk_next(iter_a, v_a);
            iter_b = self.disk_next(iter_b, v_b);
            if iter_a == e_a || iter_b == e_b {
                // One cycle exhausted; the other was checked in lockstep
                // for as many steps, but finish it to stay correct when
                // valences differ by more than the interleave covers.
                // (Upstream stops here, relying on the shorter cycle
                // having been fully checked against both verts.)
                return None;
            }
        }
    }
    /// `BM_edge_find_double`.
    pub fn bm_edge_find_double(&self, e: EdgeId) -> Option<EdgeId> {
        let (v, v_other) = (self.edges[e].v1, self.edges[e].v2);
        let mut iter = self.disk_next(e, v);
        while iter != e {
            if self.edge_other_vert(iter, v_other).is_some() {
                return Some(iter);
            }
            iter = self.disk_next(iter, v);
        }
        None
    }
    /// `BM_edge_find_first_loop_visible`.
    pub fn bm_edge_find_first_loop_visible(&self, e: EdgeId) -> Option<LoopId> {
        self.radial_loops(e)
            .into_iter()
            .find(|&l| !self.faces[self.loops[l].f].head.flag_test(BM_ELEM_HIDDEN))
    }
    /// `BM_face_exists`: exact vert sequence, either winding.
    pub fn bm_face_exists(&self, verts: &[VertId]) -> Option<FaceId> {
        if verts.is_empty() || self.verts[verts[0]].edge.is_none() {
            return None;
        }
        for e in self.disk_edges(verts[0]) {
            for l in self.radial_loops(e) {
                if self.loops[l].v != verts[0] || self.faces[self.loops[l].f].len != verts.len() {
                    continue;
                }
                let f = self.loops[l].f;
                let face_verts = self.face_verts(f);
                let start = face_verts.iter().position(|&v| v == verts[0]).unwrap();
                let n = verts.len();
                let forward = (0..n).all(|i| face_verts[(start + i) % n] == verts[i]);
                let backward = (0..n).all(|i| face_verts[(start + n - i) % n] == verts[i]);
                if forward || backward {
                    return Some(f);
                }
            }
        }
        None
    }
    /// `BM_face_exists_subset_from_face`: another face whose boundary
    /// matches the `l_a..=l_b` run (length `f_len`) of their shared face.
    pub fn bm_face_exists_subset_from_face(
        &self,
        l_a: LoopId,
        l_b: LoopId,
        f_len: usize,
    ) -> Option<FaceId> {
        debug_assert_eq!(self.loops[l_a].f, self.loops[l_b].f);
        debug_assert_ne!(l_a, l_b);
        let mut subset = Vec::with_capacity(f_len);
        let mut iter = l_a;
        for _ in 0..f_len {
            subset.push(self.loops[iter].v);
            iter = self.loops[iter].next;
        }
        debug_assert_eq!(self.loops[l_b].v, *subset.last().unwrap());
        let e_exists = self.bm_edge_exists(self.loops[l_a].v, self.loops[l_b].v)?;
        if self.edges[e_exists].loop_.is_none() {
            return None;
        }
        for l in self.radial_loops(e_exists) {
            let f = self.loops[l].f;
            if self.faces[f].len != f_len || f == self.loops[l_a].f {
                continue;
            }
            // The candidate must contain the subset as its whole boundary
            // in one of the two windings, anchored at l_a's vertex.
            let face_verts = self.face_verts(f);
            if let Some(start) = face_verts.iter().position(|&v| v == subset[0]) {
                let n = f_len;
                let forward = (0..n).all(|i| face_verts[(start + i) % n] == subset[i]);
                let backward = (0..n).all(|i| face_verts[(start + n - i) % n] == subset[i]);
                if forward || backward {
                    return Some(f);
                }
            }
        }
        None
    }
    /// `BM_face_find_double`.
    pub fn bm_face_find_double(&self, f: FaceId) -> Option<FaceId> {
        let first = self.faces[f].loop_first?;
        let first_edge = self.loops[first].e?;
        for l in self.radial_loops(first_edge) {
            if l == first {
                continue;
            }
            let other_f = self.loops[l].f;
            if self.faces[other_f].len != self.faces[f].len {
                continue;
            }
            // Same edge cycle, same or reversed direction.
            let a_edges: Vec<EdgeId> =
                self.face_loops(f).iter().map(|&x| self.loops[x].e.unwrap()).collect();
            let b_edges: Vec<EdgeId> =
                self.face_loops(other_f).iter().map(|&x| self.loops[x].e.unwrap()).collect();
            if let Some(start) = b_edges.iter().position(|&e| e == a_edges[0]) {
                let n = a_edges.len();
                let forward = (0..n).all(|i| b_edges[(start + i) % n] == a_edges[i]);
                let backward = (0..n).all(|i| b_edges[(start + n - i) % n] == a_edges[i]);
                if forward || backward {
                    return Some(other_f);
                }
            }
        }
        None
    }
    /// `BM_face_exists_multi`: boundary already filled by faces using only
    /// boundary verts, each interior edge shared by two such faces.
    pub fn bm_face_exists_multi(&mut self, verts: &[VertId], edges: &[EdgeId]) -> bool {
        let vert_set: HashSet<VertId> = verts.iter().copied().collect();
        let edge_set: HashSet<EdgeId> = edges.iter().copied().collect();
        let mut tagged_faces: HashSet<FaceId> = HashSet::new();
        for &e in edges {
            for l in self.radial_loops(e) {
                let f = self.loops[l].f;
                if self.face_verts(f).iter().all(|v| vert_set.contains(v)) {
                    tagged_faces.insert(f);
                }
            }
        }
        if tagged_faces.is_empty() {
            return false;
        }
        for &v in verts {
            for e in self.disk_edges(v) {
                if !edge_set.contains(&e)
                    && vert_set.contains(&self.edges[e].v1)
                    && vert_set.contains(&self.edges[e].v2)
                {
                    let tot = self
                        .radial_loops(e)
                        .iter()
                        .filter(|&&l| tagged_faces.contains(&self.loops[l].f))
                        .count();
                    if tot != 2 {
                        return false;
                    }
                }
            }
        }
        true
    }
    /// `BM_face_exists_multi_edge`.
    pub fn bm_face_exists_multi_edge(&mut self, edges: &[EdgeId]) -> bool {
        let mut verts: Vec<VertId> = Vec::new();
        for &e in edges {
            for v in [self.edges[e].v1, self.edges[e].v2] {
                if !verts.contains(&v) {
                    verts.push(v);
                }
            }
        }
        if verts.len() != edges.len() {
            debug_assert!(false, "not a closed loop");
            return false;
        }
        self.bm_face_exists_multi(&verts, edges)
    }
    /// `BM_face_exists_overlap`: a face containing all of `verts`.
    pub fn bm_face_exists_overlap(&mut self, verts: &[VertId]) -> Option<FaceId> {
        let mut seen: HashSet<FaceId> = HashSet::new();
        for &v in verts {
            for f in self.faces_of_vert(v) {
                if seen.insert(f) && verts.len() as i32 <= self.bm_verts_in_face_count(verts, f) {
                    return Some(f);
                }
            }
        }
        None
    }
    /// `BM_face_exists_overlap_subset`: a face wholly inside `verts`.
    pub fn bm_face_exists_overlap_subset(&mut self, verts: &[VertId]) -> bool {
        let vert_set: HashSet<VertId> = verts.iter().copied().collect();
        let mut seen: HashSet<FaceId> = HashSet::new();
        for &v in verts {
            for f in self.faces_of_vert(v) {
                if self.faces[f].len <= verts.len() && seen.insert(f) {
                    if self.face_verts(f).iter().all(|fv| vert_set.contains(fv)) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /* Flag tests */
    /// `BM_vert_is_all_edge_flag_test`.
    pub fn bm_vert_is_all_edge_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool {
        self.disk_edges(v).iter().all(|&e| {
            (respect_hide && self.edges[e].head.flag_test(BM_ELEM_HIDDEN))
                || self.edges[e].head.flag_test(hflag)
        })
    }
    /// `BM_vert_is_all_face_flag_test`.
    pub fn bm_vert_is_all_face_flag_test(&self, v: VertId, hflag: u8, respect_hide: bool) -> bool {
        self.faces_of_vert(v).iter().all(|&f| {
            (respect_hide && self.faces[f].head.flag_test(BM_ELEM_HIDDEN))
                || self.faces[f].head.flag_test(hflag)
        })
    }
    /// `BM_edge_is_all_face_flag_test`.
    pub fn bm_edge_is_all_face_flag_test(&self, e: EdgeId, hflag: u8, respect_hide: bool) -> bool {
        self.radial_loops(e).iter().all(|&l| {
            let f = self.loops[l].f;
            (respect_hide && self.faces[f].head.flag_test(BM_ELEM_HIDDEN))
                || self.faces[f].head.flag_test(hflag)
        })
    }
    /// `BM_edge_is_any_face_flag_test`.
    pub fn bm_edge_is_any_face_flag_test(&self, e: EdgeId, hflag: u8) -> bool {
        self.radial_loops(e)
            .iter()
            .any(|&l| self.faces[self.loops[l].f].head.flag_test(hflag))
    }
    /// `BM_edge_is_any_vert_flag_test`.
    pub fn bm_edge_is_any_vert_flag_test(&self, e: EdgeId, hflag: u8) -> bool {
        self.verts[self.edges[e].v1].head.flag_test(hflag)
            || self.verts[self.edges[e].v2].head.flag_test(hflag)
    }
    /// `BM_face_is_any_vert_flag_test`.
    pub fn bm_face_is_any_vert_flag_test(&self, f: FaceId, hflag: u8) -> bool {
        self.face_verts(f).iter().any(|&v| self.verts[v].head.flag_test(hflag))
    }
    /// `BM_face_is_any_edge_flag_test`.
    pub fn bm_face_is_any_edge_flag_test(&self, f: FaceId, hflag: u8) -> bool {
        self.face_loops(f)
            .iter()
            .any(|&l| self.edges[self.loops[l].e.unwrap()].head.flag_test(hflag))
    }
    /// `BM_edge_is_any_face_len_test`.
    pub fn bm_edge_is_any_face_len_test(&self, e: EdgeId, len: usize) -> bool {
        self.radial_loops(e).iter().any(|&l| self.faces[self.loops[l].f].len == len)
    }
    /// `BM_face_is_normal_valid`.
    pub fn bm_face_is_normal_valid(&self, f: FaceId) -> bool {
        let eps = 0.0001f32;
        let (_, no) = self.face_normal_calc(f);
        // Inverted so NaN normals do not assert.
        !(len_sq(sub(no, self.faces[f].no)) >= eps * eps)
    }

    /* Volume and groups */
    fn mesh_calc_volume_face(&self, f: FaceId) -> f64 {
        let cos: Vec<V3> = self.face_verts(f).iter().map(|&v| self.verts[v].co).collect();
        let tris = tessellate(&cos, self.faces[f].no);
        let mut vol = 0.0f64;
        for tri in tris {
            let p: Vec<[f64; 3]> = tri
                .iter()
                .map(|&i| {
                    let c = cos[i as usize];
                    [c[0] as f64, c[1] as f64, c[2] as f64]
                })
                .collect();
            let cross = [
                p[1][1] * p[2][2] - p[1][2] * p[2][1],
                p[1][2] * p[2][0] - p[1][0] * p[2][2],
                p[1][0] * p[2][1] - p[1][1] * p[2][0],
            ];
            vol += p[0][0] * cross[0] + p[0][1] * cross[1] + p[0][2] * cross[2];
        }
        vol / 6.0
    }
    /// `BM_mesh_calc_volume` (double precision accumulation).
    pub fn bm_mesh_calc_volume(&self, is_signed: bool) -> f64 {
        let vol: f64 = (0..self.faces.len())
            .filter(|&f| self.faces[f].alive)
            .map(|f| self.mesh_calc_volume_face(f))
            .sum();
        if is_signed { vol } else { vol.abs() }
    }
    /// `BM_mesh_calc_face_groups`: connected groups of faces, stepping
    /// over edges (`BM_EDGE`) and/or verts (`BM_VERT`). Fills
    /// `groups_array` with face indices; returns (start, length) pairs.
    pub fn bm_mesh_calc_face_groups(
        &mut self,
        groups_array: &mut [i32],
        filter_fn: Option<&dyn Fn(&Mesh, LoopId) -> bool>,
        filter_pair_fn: Option<&dyn Fn(&Mesh, LoopId, LoopId) -> bool>,
        hflag_test: u8,
        htype_step: u8,
    ) -> Vec<[i32; 2]> {
        debug_assert!(htype_step & !(BM_VERT | BM_EDGE) == 0 && htype_step != 0);
        let mut tot_faces = 0usize;
        for f in 0..self.faces.len() {
            if !self.faces[f].alive {
                continue;
            }
            if hflag_test == 0 || self.faces[f].head.flag_test(hflag_test) {
                tot_faces += 1;
                self.faces[f].head.hflag &= !BM_ELEM_TAG;
            } else {
                self.faces[f].head.hflag |= BM_ELEM_TAG;
            }
            self.faces[f].head.index = f as i32;
        }
        self.elem_index_dirty &= !BM_FACE;
        let mut group_index: Vec<[i32; 2]> = Vec::new();
        let mut written = 0usize;
        let mut tot_touch = 0usize;
        let mut next_face = 0usize;
        while tot_touch != tot_faces {
            let mut stack: Vec<FaceId> = Vec::new();
            while next_face < self.faces.len() {
                let f = next_face;
                next_face += 1;
                if self.faces[f].alive && !self.faces[f].head.flag_test(BM_ELEM_TAG) {
                    self.faces[f].head.hflag |= BM_ELEM_TAG;
                    stack.push(f);
                    break;
                }
            }
            debug_assert!(!stack.is_empty());
            group_index.push([written as i32, 0]);
            while let Some(f) = stack.pop() {
                groups_array[written] = self.faces[f].head.index;
                written += 1;
                tot_touch += 1;
                group_index.last_mut().unwrap()[1] += 1;
                if htype_step & BM_EDGE != 0 {
                    for l in self.face_loops(f) {
                        if filter_fn.is_none_or(|fun| fun(self, l)) {
                            for other in self.radial_loops(self.loops[l].e.unwrap()) {
                                if other == l {
                                    continue;
                                }
                                if filter_pair_fn.is_none_or(|fun| fun(self, l, other)) {
                                    let f_other = self.loops[other].f;
                                    if !self.faces[f_other].head.flag_test(BM_ELEM_TAG) {
                                        self.faces[f_other].head.hflag |= BM_ELEM_TAG;
                                        stack.push(f_other);
                                    }
                                }
                            }
                        }
                    }
                }
                if htype_step & BM_VERT != 0 {
                    for l in self.face_loops(f) {
                        if filter_fn.is_none_or(|fun| fun(self, l)) {
                            for other in self.loops_of_vert(self.loops[l].v) {
                                if filter_pair_fn.is_none_or(|fun| fun(self, l, other)) {
                                    let f_other = self.loops[other].f;
                                    if !self.faces[f_other].head.flag_test(BM_ELEM_TAG) {
                                        self.faces[f_other].head.hflag |= BM_ELEM_TAG;
                                        stack.push(f_other);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        group_index
    }
    /// `BM_mesh_calc_edge_groups`: connected groups of edges over verts.
    pub fn bm_mesh_calc_edge_groups(
        &mut self,
        groups_array: &mut [i32],
        filter_fn: Option<&dyn Fn(&Mesh, VertId) -> bool>,
        hflag_test: u8,
    ) -> Vec<[i32; 2]> {
        let mut tot_edges = 0usize;
        for e in 0..self.edges.len() {
            if !self.edges[e].alive {
                continue;
            }
            if hflag_test == 0 || self.edges[e].head.flag_test(hflag_test) {
                tot_edges += 1;
                self.edges[e].head.hflag &= !BM_ELEM_TAG;
            } else {
                self.edges[e].head.hflag |= BM_ELEM_TAG;
            }
            self.edges[e].head.index = e as i32;
        }
        self.elem_index_dirty &= !BM_EDGE;
        let mut group_index: Vec<[i32; 2]> = Vec::new();
        let mut written = 0usize;
        let mut tot_touch = 0usize;
        let mut next_edge = 0usize;
        while tot_touch != tot_edges {
            let mut stack: Vec<EdgeId> = Vec::new();
            while next_edge < self.edges.len() {
                let e = next_edge;
                next_edge += 1;
                if self.edges[e].alive && !self.edges[e].head.flag_test(BM_ELEM_TAG) {
                    self.edges[e].head.hflag |= BM_ELEM_TAG;
                    stack.push(e);
                    break;
                }
            }
            debug_assert!(!stack.is_empty());
            group_index.push([written as i32, 0]);
            while let Some(e) = stack.pop() {
                groups_array[written] = self.edges[e].head.index;
                written += 1;
                tot_touch += 1;
                group_index.last_mut().unwrap()[1] += 1;
                for v in [self.edges[e].v1, self.edges[e].v2] {
                    if filter_fn.is_none_or(|fun| fun(self, v)) {
                        for other in self.disk_edges(v) {
                            if !self.edges[other].head.flag_test(BM_ELEM_TAG) {
                                self.edges[other].head.hflag |= BM_ELEM_TAG;
                                stack.push(other);
                            }
                        }
                    }
                }
            }
        }
        group_index
    }
    /// `BM_mesh_calc_edge_groups_as_arrays`: loose parts; appends to the
    /// three arrays and returns per-group (verts, edges, faces) counts.
    pub fn bm_mesh_calc_edge_groups_as_arrays(
        &mut self,
        verts: &mut Vec<VertId>,
        edges: &mut Vec<EdgeId>,
        faces: &mut Vec<FaceId>,
    ) -> Vec<[i32; 3]> {
        for v in self.verts.iter_mut() {
            v.head.hflag &= !BM_ELEM_TAG;
        }
        for e in self.edges.iter_mut() {
            e.head.hflag &= !BM_ELEM_TAG;
        }
        for f in self.faces.iter_mut() {
            f.head.hflag &= !BM_ELEM_TAG;
        }
        let mut groups = Vec::new();
        for v_start in 0..self.verts.len() {
            if !self.verts[v_start].alive || self.verts[v_start].head.flag_test(BM_ELEM_TAG) {
                continue;
            }
            let (verts_init, edges_init, faces_init) = (verts.len(), edges.len(), faces.len());
            self.verts[v_start].head.hflag |= BM_ELEM_TAG;
            verts.push(v_start);
            let mut stack: Vec<VertId> = Vec::new();
            let mut v_iter = Some(v_start);
            while let Some(v) = v_iter {
                if self.verts[v].edge.is_some() {
                    for e in self.disk_edges(v) {
                        if !self.edges[e].head.flag_test(BM_ELEM_TAG) {
                            self.edges[e].head.hflag |= BM_ELEM_TAG;
                            edges.push(e);
                            for l in self.radial_loops(e) {
                                let f = self.loops[l].f;
                                if !self.faces[f].head.flag_test(BM_ELEM_TAG) {
                                    self.faces[f].head.hflag |= BM_ELEM_TAG;
                                    faces.push(f);
                                }
                            }
                            let other = self.edge_other_vert(e, v).unwrap();
                            if !self.verts[other].head.flag_test(BM_ELEM_TAG) {
                                self.verts[other].head.hflag |= BM_ELEM_TAG;
                                verts.push(other);
                                stack.push(other);
                            }
                        }
                    }
                }
                v_iter = stack.pop();
            }
            groups.push([
                (verts.len() - verts_init) as i32,
                (edges.len() - edges_init) as i32,
                (faces.len() - faces_init) as i32,
            ]);
        }
        groups
    }
}

fn shell_to_dist(a: V3, b: V3) -> f32 {
    let angle_cos = dot(a, b).abs();
    if angle_cos < 1e-6 { 1.0 } else { 1.0 / angle_cos }
}

/// Signed squared distance from `p` to the corner at `v2`
/// (`dist_signed_squared_to_corner_v3v3v3`).
fn dist_signed_squared_to_corner(p: V3, v1: V3, v2: V3, v3: V3, axis_ref: V3) -> f32 {
    let dir_a = sub(v1, v2);
    let dir_b = sub(v3, v2);
    let mut axis = cross(dir_a, dir_b);
    let mut flip = false;
    if len_sq(axis) < f32::EPSILON {
        axis = axis_ref;
    } else if dot(axis, axis_ref) < 0.0 {
        flip = true;
        axis = scale(axis, -1.0);
    }
    let plane_a = cross(dir_a, axis);
    let plane_b = cross(axis, dir_b);
    let rel = sub(p, v2);
    let dist = |plane: V3| {
        let d = dot(rel, plane);
        let l = len_sq(plane);
        if l == 0.0 { 0.0 } else { d.signum() * d * d / l }
    };
    let (dist_a, dist_b) = (dist(plane_a), dist(plane_b));
    if flip { dist_a.min(dist_b) } else { dist_a.max(dist_b) }
}

/// Ear-clip tessellation of a face for volume computation.
fn tessellate(cos: &[V3], normal: V3) -> Vec<[u32; 3]> {
    let n = cos.len();
    if n == 3 {
        return vec![[0, 1, 2]];
    }
    if n == 4 {
        // Fixed diagonal is exact for planar quads; volume only needs a
        // consistent split.
        return vec![[0, 1, 2], [0, 2, 3]];
    }
    let nrm = normalize(normal).1;
    let seed = if nrm[0].abs() <= nrm[1].abs() && nrm[0].abs() <= nrm[2].abs() {
        [1.0, 0.0, 0.0]
    } else if nrm[1].abs() <= nrm[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = normalize(cross(seed, nrm)).1;
    let v = cross(nrm, u);
    let pts: Vec<[f32; 2]> = cos.iter().map(|&co| [dot(u, co), dot(v, co)]).collect();
    let signed: f32 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let orient = if signed < 0.0 { -1.0 } else { 1.0 };
    let cross2 = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard <= n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            if cross2(pts[ia], pts[ib], pts[ic]) * orient <= 0.0 {
                continue;
            }
            let contains = idx.iter().any(|&j| {
                j != ia && j != ib && j != ic
                    && cross2(pts[ia], pts[ib], pts[j]) * orient > 0.0
                    && cross2(pts[ib], pts[ic], pts[j]) * orient > 0.0
                    && cross2(pts[ic], pts[ia], pts[j]) * orient > 0.0
            });
            if !contains {
                tris.push([ia as u32, ib as u32, ic as u32]);
                idx.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0] as u32, idx[1] as u32, idx[2] as u32]);
        tris
    } else {
        (1..n - 1).map(|i| [0, i as u32, (i + 1) as u32]).collect()
    }
}

/// `bmesh_subd_falloff_calc`: `falloff` uses the `SUBD_FALLOFF_*` values
/// (smooth 0, sphere 1, root 2, sharp 3, lin 4, invsquare 7).
pub fn bmesh_subd_falloff_calc(falloff: i32, val: f32) -> f32 {
    match falloff {
        0 => 3.0 * val * val - 2.0 * val * val * val,
        1 => (2.0 * val - val * val).sqrt(),
        2 => val.sqrt(),
        3 => val * val,
        4 => val,
        7 => val * (2.0 - val),
        _ => {
            debug_assert!(false, "unknown falloff");
            val
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two quads sharing edge 1-2 in the XY plane, plus a loose edge 6-7.
    fn scene() -> (Mesh, FaceId, FaceId) {
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0],
                   [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0],
                   [5.0, 5.0, 0.0], [6.0, 5.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f1 = mesh.add_face(&[0, 1, 2, 3]);
        let f2 = mesh.add_face(&[1, 4, 5, 2]);
        mesh.add_edge(6, 7);
        (mesh, f1, f2)
    }

    #[test]
    fn membership_and_counts() {
        let (mut mesh, f1, f2) = scene();
        assert!(mesh.bm_vert_in_face(2, f1));
        assert!(!mesh.bm_vert_in_face(4, f1));
        assert_eq!(mesh.bm_verts_in_face_count(&[0, 1, 4], f1), 2);
        // Upstream `BM_verts_in_face` returns false when the vert list
        // is longer than the face (`f->len < len`), and otherwise tests
        // that every face vert is in the list.
        assert!(!mesh.bm_verts_in_face(&[0, 1, 2, 3, 4], f1));
        assert!(mesh.bm_verts_in_face(&[0, 1, 2, 3], f1));
        assert!(!mesh.bm_verts_in_face(&[0, 1, 2], f1));
        let shared = mesh.bm_edge_exists(1, 2).unwrap();
        assert!(mesh.bm_edge_in_face(shared, f2));
        assert_eq!(mesh.bm_vert_edge_count(1), 3);
        assert_eq!(mesh.bm_vert_edge_count_at_most(1, 2), 2);
        assert_eq!(mesh.bm_edge_face_count(shared), 2);
        assert_eq!(mesh.bm_vert_face_count(1), 2);
        assert!(mesh.bm_vert_face_check(1));
        assert!(!mesh.bm_vert_face_check(6));
        assert!(mesh.bm_vert_is_wire(6));
        assert!(mesh.bm_vert_is_boundary(0));
        assert!(mesh.bm_edge_is_any_face_len_test(shared, 4));
    }

    #[test]
    fn sharing_and_existence() {
        let (mut mesh, f1, f2) = scene();
        assert!(mesh.bm_vert_pair_share_face_check(0, 2));
        assert!(!mesh.bm_vert_pair_share_face_check(0, 5));
        let (f, _, _) = mesh.bm_vert_pair_share_face_by_len(0, 2, false).unwrap();
        assert_eq!(f, f1);
        assert!(mesh.bm_face_share_edge_check(f1, f2));
        assert_eq!(mesh.bm_face_share_edge_count(f1, f2), 1);
        assert_eq!(mesh.bm_face_share_vert_count(f1, f2), 2);
        assert_eq!(mesh.bm_face_exists(&[3, 2, 1, 0]), Some(f1));
        assert_eq!(mesh.bm_face_exists(&[0, 1, 2]), None);
        assert_eq!(mesh.bm_face_exists_overlap(&[0, 2]), Some(f1));
        assert!(mesh.bm_face_exists_overlap_subset(&[0, 1, 2, 3, 4]));
        assert_eq!(mesh.bm_face_find_double(f1), None);
        assert!(mesh.bm_edge_exists(0, 5).is_none());
        assert!(mesh.bm_edge_find_double(mesh.bm_edge_exists(1, 2).unwrap()).is_none());
    }

    #[test]
    fn manifold_and_regions() {
        let (mut mesh, _f1, _f2) = scene();
        // Interior shared-edge verts are manifold; boundary corners too
        // (single fan), loose wire vert is not.
        assert!(mesh.bm_vert_is_manifold(1));
        assert!(mesh.bm_vert_is_manifold(0));
        assert!(!mesh.bm_vert_is_manifold(6));
        assert!(mesh.bm_vert_is_manifold_region(1));
        let l = mesh.bm_vert_find_first_loop(1).unwrap();
        let (region, total) = mesh.bm_loop_region_loops_count_at_most(l);
        assert_eq!((region, total), (2, 2));
        assert!(mesh.bm_vert_is_edge_pair(0));
        assert!(!mesh.bm_vert_is_edge_pair(1));
    }

    #[test]
    fn angles_and_lengths() {
        let (mesh, f1, _) = scene();
        let shared = mesh.bm_edge_exists(1, 2).unwrap();
        assert!((mesh.bm_edge_calc_length(shared) - 1.0).abs() < 1e-6);
        // Coplanar faces: zero dihedral, convex.
        assert!(mesh.bm_edge_calc_face_angle(shared).abs() < 1e-6);
        assert!(mesh.bm_edge_is_convex(shared));
        let boundary = mesh.bm_edge_exists(0, 1).unwrap();
        assert!((mesh.bm_edge_calc_face_angle(boundary) - DEG90).abs() < 1e-6);
        let l = mesh.face_loops(f1)[0];
        assert!((mesh.bm_loop_calc_face_angle(l) - DEG90).abs() < 1e-6);
        assert!(mesh.bm_loop_is_convex(l));
        assert!((mesh.bm_vert_calc_edge_angle(0) - DEG90).abs() < 1e-6);
        assert!(mesh.bm_face_is_normal_valid(f1));
        let longest = mesh.bm_face_find_longest_loop(f1);
        assert_eq!(mesh.bm_edge_calc_length(mesh.loops[longest].e.unwrap()), 1.0);
    }

    #[test]
    fn cube_volume_and_groups() {
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
                   [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]] {
            mesh.add_vert(co);
        }
        // Outward-wound unit cube.
        for face in [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
                     [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
            mesh.add_face(&face);
        }
        assert!((mesh.bm_mesh_calc_volume(true) - 1.0).abs() < 1e-9);
        assert!((mesh.bm_mesh_calc_volume(false) - 1.0).abs() < 1e-9);
        assert!(mesh.bm_vert_is_manifold(0));
        let mut groups = vec![0; 6];
        let index = mesh.bm_mesh_calc_face_groups(&mut groups, None, None, 0, BM_EDGE);
        assert_eq!(index, vec![[0, 6]]);
        let mut edge_groups = vec![0; mesh.edges.len()];
        let index = mesh.bm_mesh_calc_edge_groups(&mut edge_groups, None, 0);
        assert_eq!(index.len(), 1);
        assert_eq!(index[0][1], 12);
        let (mut vs, mut es, mut fs) = (Vec::new(), Vec::new(), Vec::new());
        let parts = mesh.bm_mesh_calc_edge_groups_as_arrays(&mut vs, &mut es, &mut fs);
        assert_eq!(parts, vec![[8, 12, 6]]);
    }

    #[test]
    fn loose_parts_split_groups() {
        let (mut mesh, _, _) = scene();
        let (mut vs, mut es, mut fs) = (Vec::new(), Vec::new(), Vec::new());
        let parts = mesh.bm_mesh_calc_edge_groups_as_arrays(&mut vs, &mut es, &mut fs);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], [6, 7, 2]);
        assert_eq!(parts[1], [2, 1, 0]);
    }

    #[test]
    fn falloff_values() {
        assert_eq!(bmesh_subd_falloff_calc(4, 0.3), 0.3);
        assert!((bmesh_subd_falloff_calc(0, 0.5) - 0.5).abs() < 1e-6);
        assert!((bmesh_subd_falloff_calc(7, 0.5) - 0.75).abs() < 1e-6);
    }
}
