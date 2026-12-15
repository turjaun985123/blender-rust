// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_polygon_edgenet.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Splitting a face into regions defined by an edge-net, and connecting
// isolated edge-net islands (holes) so they form legal regions. Elements
// are indices into [`Mesh`] arenas; the same internal flag bits as
// upstream tag net faces/edges/verts during the walk and are cleared on
// exit. Vertex `edge` fields are temporarily abused as path back-pointers
// during the loop walk, exactly as upstream does.
//
// Omissions (written-partial): the BVH used for connection ray casts is
// replaced by a brute-force scan over the same edges (same hits, slower);
// loop custom-data interpolation for interior verts is not modeled (new
// loops keep default data); `MemArena` scratch becomes owned `Vec`s.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_polygon_edgenet.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1759;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;
pub const BM_ELEM_INTERNAL_TAG: u8 = 1 << 7;
const FLAG_WALK: u8 = 1 << 3;
const FLAG_WALK_ALT: u8 = 1 << 4;
// Net tagging (all must be cleared on exit). Same bit, different elements.
const FACE_NET: u8 = FLAG_WALK;
const EDGE_NET: u8 = FLAG_WALK;
const VERT_VISIT: u8 = FLAG_WALK;
const VERT_IN_QUEUE: u8 = FLAG_WALK_ALT;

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
    pub alive: bool,
}
#[derive(Clone, Debug)]
pub struct Face {
    pub head: Header,
    pub loop_first: Option<LoopId>,
    pub len: usize,
    pub no: [f32; 3],
    pub mat_nr: i16,
    pub alive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub loops: Vec<Loop>,
    pub faces: Vec<Face>,
    pub elem_index_dirty: u8,
    pub totfacesel: usize,
}

impl Mesh {
    pub fn add_vert(&mut self, co: [f32; 3]) -> VertId {
        self.verts.push(Vert { head: Header::new(1), co, no: [0.0; 3], edge: None, alive: true });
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
    fn disk_remove(&mut self, e: EdgeId, v: VertId) {
        let slot = self.disk_slot(e, v);
        let link = self.edges[e].disk[slot];
        if let Some(prev) = link.prev {
            let s = self.disk_slot(prev, v);
            self.edges[prev].disk[s].next = link.next;
        }
        if let Some(next) = link.next {
            let s = self.disk_slot(next, v);
            self.edges[next].disk[s].prev = link.prev;
        }
        if self.verts[v].edge == Some(e) {
            self.verts[v].edge = match link.next {
                Some(next) if next != e => Some(next),
                _ => None,
            };
        }
        self.edges[e].disk[slot] = DiskLink::default();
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
            head: Header::new(2), v1, v2, loop_: None,
            disk: [DiskLink::default(); 2], alive: true,
        });
        let e = self.edges.len() - 1;
        self.disk_append(e, v1);
        self.disk_append(e, v2);
        e
    }
    /// `BM_edge_create` with `BM_CREATE_NO_DOUBLE`: existing edge wins.
    fn edge_create_no_double(&mut self, v1: VertId, v2: VertId) -> EdgeId {
        self.edge_exists(v1, v2).unwrap_or_else(|| self.add_edge(v1, v2))
    }
    pub fn edge_exists(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.disk_edges(a).into_iter().find(|&e| {
            self.edges[e].alive
                && ((self.edges[e].v1 == a && self.edges[e].v2 == b)
                    || (self.edges[e].v1 == b && self.edges[e].v2 == a))
        })
    }
    fn edge_other_vert(&self, e: EdgeId, v: VertId) -> VertId {
        if self.edges[e].v1 == v { self.edges[e].v2 } else { self.edges[e].v1 }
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
    fn radial_remove(&mut self, e: EdgeId, l: LoopId) {
        if self.loops[l].radial_next != Some(l) {
            if self.edges[e].loop_ == Some(l) {
                self.edges[e].loop_ = self.loops[l].radial_next;
            }
            let (next, prev) = (self.loops[l].radial_next, self.loops[l].radial_prev);
            if let Some(n) = next {
                self.loops[n].radial_prev = prev;
            }
            if let Some(p) = prev {
                self.loops[p].radial_next = next;
            }
        } else if self.edges[e].loop_ == Some(l) {
            self.edges[e].loop_ = None;
        }
        self.loops[l].radial_next = None;
        self.loops[l].radial_prev = None;
        self.loops[l].e = None;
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
    /// Face over `verts`/`edges` pairs (`BM_face_create`): loop i uses
    /// verts[i] and edges[i].
    fn add_face_with_edges(&mut self, verts: &[VertId], edges: &[EdgeId]) -> FaceId {
        let n = verts.len();
        assert!(n >= 3 && edges.len() == n);
        self.faces.push(Face {
            head: Header::new(8), loop_first: None, len: n,
            no: [0.0; 3], mat_nr: 0, alive: true,
        });
        let f = self.faces.len() - 1;
        let base = self.loops.len();
        for i in 0..n {
            self.loops.push(Loop {
                head: Header::new(4), v: verts[i], e: None, f,
                next: base + (i + 1) % n, prev: base + (i + n - 1) % n,
                radial_next: None, radial_prev: None, alive: true,
            });
        }
        self.faces[f].loop_first = Some(base);
        for i in 0..n {
            self.radial_append(edges[i], base + i);
        }
        f
    }
    pub fn add_face(&mut self, verts: &[VertId]) -> FaceId {
        let n = verts.len();
        let edges: Vec<EdgeId> = (0..n)
            .map(|i| {
                let (a, b) = (verts[i], verts[(i + 1) % n]);
                self.edge_exists(a, b).unwrap_or_else(|| self.add_edge(a, b))
            })
            .collect();
        let f = self.add_face_with_edges(verts, &edges);
        self.faces[f].no = self.face_normal(f);
        f
    }
    fn face_normal(&self, f: FaceId) -> [f32; 3] {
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
        normalize(n).1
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
    fn kill_face(&mut self, f: FaceId) {
        for l in self.face_loops(f) {
            if let Some(e) = self.loops[l].e {
                self.radial_remove(e, l);
            }
            self.loops[l].alive = false;
        }
        self.faces[f].alive = false;
        self.faces[f].loop_first = None;
    }
    fn kill_edge(&mut self, e: EdgeId) {
        debug_assert!(self.edges[e].loop_.is_none());
        let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
        self.disk_remove(e, v1);
        self.disk_remove(e, v2);
        self.edges[e].alive = false;
    }
    fn face_swap_data(&mut self, a: FaceId, b: FaceId) {
        for l in self.face_loops(a) {
            self.loops[l].f = b;
        }
        for l in self.face_loops(b) {
            self.loops[l].f = a;
        }
        let (fa, fb) = (self.faces[a].clone(), self.faces[b].clone());
        self.faces[a].loop_first = fb.loop_first;
        self.faces[a].len = fb.len;
        self.faces[a].no = fb.no;
        self.faces[a].mat_nr = fb.mat_nr;
        self.faces[b].loop_first = fa.loop_first;
        self.faces[b].len = fa.len;
        self.faces[b].no = fa.no;
        self.faces[b].mat_nr = fa.mat_nr;
    }
    fn face_exists(&self, verts: &[VertId]) -> Option<FaceId> {
        if verts.is_empty() {
            return None;
        }
        for e in self.disk_edges(verts[0]) {
            for l in self.radial_loops(e) {
                if self.loops[l].v != verts[0] {
                    continue;
                }
                let f = self.loops[l].f;
                if self.faces[f].len != verts.len() {
                    continue;
                }
                let fv = self.face_verts(f);
                let start = fv.iter().position(|&v| v == verts[0]).unwrap();
                let n = verts.len();
                if (0..n).all(|i| fv[(start + i) % n] == verts[i])
                    || (0..n).all(|i| fv[(start + n - i) % n] == verts[i])
                {
                    return Some(f);
                }
            }
        }
        None
    }
    fn edge_in_face(&self, e: EdgeId, f: FaceId) -> bool {
        self.radial_loops(e).iter().any(|&l| self.loops[l].f == f)
    }
    /// Move edge `e`'s endpoint from `v_src` to `v_dst`, including loops.
    fn edge_vert_replace(&mut self, e: EdgeId, v_dst: VertId, v_src: VertId) {
        for l in self.radial_loops(e) {
            if self.loops[l].v == v_src {
                self.loops[l].v = v_dst;
            } else {
                let next = self.loops[l].next;
                if self.loops[next].v == v_src {
                    self.loops[next].v = v_dst;
                }
            }
        }
        self.disk_remove(e, v_src);
        if self.edges[e].v1 == v_src {
            self.edges[e].v1 = v_dst;
            self.edges[e].disk[0] = DiskLink::default();
        } else {
            debug_assert_eq!(self.edges[e].v2, v_src);
            self.edges[e].v2 = v_dst;
            self.edges[e].disk[1] = DiskLink::default();
        }
        self.disk_append(e, v_dst);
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
fn normalize(a: V3) -> (f32, V3) {
    let l = dot(a, a).sqrt();
    if l == 0.0 { (0.0, a) } else { (l, scale(a, 1.0 / l)) }
}
/// Projection basis rows of upstream `axis_dominant_v3_to_m3`
/// (`ortho_basis_v3v3_v3` on the normal): identity for +Z. The exact
/// basis matters: connect-islands casts along projected +/-X and the
/// split then starts at the face's first vert, so a rotated basis
/// connects islands to different verts and can stall the split.
fn axis_basis(normal: V3) -> [[f32; 3]; 2] {
    let n = normalize(normal).1;
    let f = n[0] * n[0] + n[1] * n[1];
    if f > f32::EPSILON {
        let d = 1.0 / f.sqrt();
        let r1 = [n[1] * d, -n[0] * d, 0.0];
        let r2 = [-n[2] * r1[1], n[2] * r1[0], n[0] * r1[1] - n[1] * r1[0]];
        [r1, r2]
    } else {
        // Degenerate case: normal along +/-Z.
        [[if n[2] < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0], [0.0, 1.0, 0.0]]
    }
}

/* ------------------------------------------------------------------ */
/* Face split edge-net                                                 */

#[derive(Clone, Copy, Debug)]
struct VertOrder {
    angle: f32,
    v: VertId,
}

impl Mesh {
    fn edge_flagged_radial_count(&self, e: EdgeId) -> usize {
        self.radial_loops(e)
            .iter()
            .filter(|&&l| self.faces[self.loops[l].f].head.api_flag & FACE_NET != 0)
            .count()
    }
    fn edge_flagged_radial_first(&self, e: EdgeId) -> Option<LoopId> {
        self.radial_loops(e)
            .into_iter()
            .find(|&l| self.faces[self.loops[l].f].head.api_flag & FACE_NET != 0)
    }

    /// Pick one boundary edge plus a wire (or second boundary) edge at
    /// `v_init`, ordered by winding around `origin_face`.
    fn find_loop_pair(
        &self,
        v_init: VertId,
        origin_face: FaceId,
        basis: &[[f32; 3]; 2],
    ) -> Option<[EdgeId; 2]> {
        let mut boundary: Vec<EdgeId> = Vec::new();
        let mut wire: Vec<EdgeId> = Vec::new();
        for e in self.disk_edges(v_init) {
            if self.edges[e].head.api_flag & EDGE_NET != 0 {
                match self.edge_flagged_radial_count(e) {
                    1 => boundary.push(e),
                    0 => wire.push(e),
                    _ => {}
                }
            }
        }
        let e0 = boundary.pop()?;
        let (mut e_pair, search) = if wire.is_empty() {
            if boundary.len() < 1 {
                return None;
            }
            let e1 = boundary.pop().unwrap();
            let search = if boundary.len() > 1 { boundary } else { Vec::new() };
            ([e0, e1], search)
        } else {
            let e1 = wire.pop().unwrap();
            let search = if wire.len() > 1 { wire } else { Vec::new() };
            ([e0, e1], search)
        };
        if !search.is_empty() {
            // Best second edge: smallest angle to the boundary edge
            // (largest cosine) in face space.
            let dir2 = |mesh: &Mesh, v: VertId| {
                let d = sub(mesh.verts[v].co, mesh.verts[v_init].co);
                let p = [dot(basis[0], d), dot(basis[1], d)];
                let l = (p[0] * p[0] + p[1] * p[1]).sqrt();
                if l == 0.0 { p } else { [p[0] / l, p[1] / l] }
            };
            let dir_prev = dir2(self, self.edge_other_vert(e_pair[0], v_init));
            let mut best_cos = {
                let d = dir2(self, self.edge_other_vert(e_pair[1], v_init));
                d[0] * dir_prev[0] + d[1] * dir_prev[1]
            };
            for e in search {
                let d = dir2(self, self.edge_other_vert(e, v_init));
                let cos = dir_prev[0] * d[0] + dir_prev[1] * d[1];
                if cos > best_cos {
                    best_cos = cos;
                    e_pair[1] = e;
                }
            }
        }
        // Flip based on winding: upstream compares the face-normal pointer
        // with the original face's, i.e. whether the flagged loop belongs
        // to the face being split.
        let l_walk = self.edge_flagged_radial_first(e_pair[0]).unwrap();
        let mut swap = false;
        if self.loops[l_walk].f == origin_face {
            swap = !swap;
        }
        if self.loops[l_walk].v != v_init {
            swap = !swap;
        }
        if swap {
            e_pair.swap(0, 1);
        }
        Some(e_pair)
    }

    fn find_loop_pair_exists(&self, v_init: VertId) -> bool {
        let (mut boundary, mut wire) = (0usize, 0usize);
        for e in self.disk_edges(v_init) {
            if self.edges[e].head.api_flag & EDGE_NET != 0 {
                match self.edge_flagged_radial_count(e) {
                    1 => boundary += 1,
                    0 => wire += 1,
                    _ => {}
                }
            }
        }
        boundary > 0 && (wire > 0 || boundary >= 2)
    }

    /// Walk from one pair edge to the other through net edges, always
    /// stepping over the best-angle edge; forks are stacked for retry.
    /// On success each vert on the path has `edge` set to its predecessor.
    fn find_loop_walk(
        &mut self,
        v_init: VertId,
        face_normal: V3,
        e_pair: [EdgeId; 2],
    ) -> bool {
        let start = self.edge_other_vert(e_pair[0], v_init);
        self.verts[start].edge = Some(e_pair[0]);
        let v_dst = self.edge_other_vert(e_pair[1], v_init);
        let mut vert_stack: Vec<VertId> = vec![start];
        let mut vert_stack_next: Vec<VertId> = Vec::new();
        let mut vert_visit: Vec<VertId> = Vec::new();
        let mut found = false;

        'outer: while let Some(mut v) = {
            if vert_stack.is_empty() {
                std::mem::swap(&mut vert_stack, &mut vert_stack_next);
            }
            vert_stack.pop()
        } {
            // Fast path: follow single-candidate chains without stacking.
            loop {
                if v == v_dst {
                    found = true;
                    break 'outer;
                }
                let e_first = self.verts[v].edge.expect("path back-pointer");
                let mut candidates: Vec<VertOrder> = Vec::new();
                if self.disk_next(e_first, v) != e_first {
                    for e_next in self.disk_edges(v) {
                        if e_next == e_first {
                            continue;
                        }
                        if self.edges[e_next].head.api_flag & EDGE_NET != 0
                            && self.edge_flagged_radial_count(e_next) < 2
                        {
                            let v_next = self.edge_other_vert(e_next, v);
                            if self.verts[v_next].head.api_flag & VERT_VISIT == 0 {
                                candidates.push(VertOrder { angle: 0.0, v: v_next });
                                self.verts[v_next].edge = Some(e_next);
                            }
                        }
                    }
                }
                if candidates.len() == 1 {
                    v = candidates[0].v;
                    continue;
                }
                if candidates.len() > 1 {
                    let v_prev = self.edge_other_vert(e_first, v);
                    for cand in candidates.iter_mut() {
                        let a = sub(self.verts[v_prev].co, self.verts[v].co);
                        let b = sub(self.verts[cand.v].co, self.verts[v].co);
                        // Upstream `angle_signed_on_axis_v3v3v3_v3`:
                        // clockwise angle from `a` to `b` around the
                        // face normal, in [0, 2pi). The CCW signed
                        // angle picks the wrong fork at crossings.
                        let angle =
                            dot(cross(b, a), face_normal).atan2(dot(a, b));
                        cand.angle = if angle < 0.0 {
                            angle + std::f32::consts::TAU
                        } else {
                            angle
                        };
                    }
                    // Best (largest) angle explored first.
                    candidates.sort_by(|x, y| x.angle.partial_cmp(&y.angle).unwrap());
                    vert_visit.push(v);
                    self.verts[v].head.api_flag |= VERT_VISIT;
                }
                for cand in candidates {
                    vert_stack_next.push(cand.v);
                }
                // Upstream swaps the stacks so the candidates just
                // pushed are explored before older alternatives.
                if !vert_stack_next.is_empty() {
                    std::mem::swap(&mut vert_stack, &mut vert_stack_next);
                }
                break;
            }
        }
        for v in vert_visit {
            self.verts[v].head.api_flag &= !VERT_VISIT;
        }
        found
    }

    /// Find one region loop starting at `v_init`; returns its verts/edges
    /// and whether existing-face checks are needed (no wire edges).
    fn find_loop(
        &mut self,
        v_init: VertId,
        origin_face: FaceId,
        basis: &[[f32; 3]; 2],
    ) -> Option<(Vec<VertId>, Vec<EdgeId>, bool)> {
        let face_normal = self.faces[origin_face].no;
        let e_pair = self.find_loop_pair(v_init, origin_face, basis)?;
        debug_assert!(
            self.edge_flagged_radial_count(e_pair[0]) == 1
                || self.edge_flagged_radial_count(e_pair[1]) == 1
        );
        if !self.find_loop_walk(v_init, face_normal, e_pair) {
            return None;
        }
        let mut check_face_exists = true;
        let mut face_verts = vec![v_init];
        let mut face_edges = vec![e_pair[1]];
        if self.edges[e_pair[1]].loop_.is_none() {
            check_face_exists = false;
        }
        let mut v = self.edge_other_vert(e_pair[1], v_init);
        loop {
            face_verts.push(v);
            let e = self.verts[v].edge.expect("path back-pointer");
            face_edges.push(e);
            if self.edges[e].loop_.is_none() {
                check_face_exists = false;
            }
            v = self.edge_other_vert(e, v);
            if v == v_init {
                break;
            }
            if face_verts.len() > self.verts.len() + 2 {
                return None;
            }
        }
        if face_verts.len() < 3 {
            return None;
        }
        Some((face_verts, face_edges, check_face_exists))
    }

    /// `BM_face_split_edgenet`: split `f` by `edge_net`. Returns the
    /// resulting faces (`f` itself takes over the first region), or
    /// `None` for an empty net.
    pub fn bm_face_split_edgenet(
        &mut self,
        f: FaceId,
        edge_net: &[EdgeId],
    ) -> Option<Vec<FaceId>> {
        if edge_net.is_empty() {
            return None;
        }
        debug_assert_eq!(self.faces[f].head.api_flag & FACE_NET, 0);
        self.faces[f].head.api_flag |= FACE_NET;
        for &e in edge_net {
            debug_assert_eq!(self.edges[e].head.api_flag & EDGE_NET, 0);
            debug_assert!(!self.edge_in_face(e, f));
            self.edges[e].head.api_flag |= EDGE_NET;
            self.verts[self.edges[e].v1].head.api_flag &= !VERT_IN_QUEUE;
            self.verts[self.edges[e].v2].head.api_flag &= !VERT_IN_QUEUE;
        }
        let face_loops = self.face_loops(f);
        for &l in &face_loops {
            self.edges[self.loops[l].e.unwrap()].head.api_flag |= EDGE_NET;
            self.verts[self.loops[l].v].head.api_flag &= !VERT_IN_QUEUE;
        }
        let basis = axis_basis(self.faces[f].no);
        let mut vert_queue: Vec<VertId> = vec![self.loops[face_loops[0]].v];
        self.verts[vert_queue[0]].head.api_flag |= VERT_IN_QUEUE;
        let mut face_arr: Vec<FaceId> = Vec::new();

        while let Some(v) = vert_queue.pop() {
            self.verts[v].head.api_flag &= !VERT_IN_QUEUE;
            let Some((face_verts, face_edges, check_exists)) = self.find_loop(v, f, &basis)
            else {
                continue;
            };
            // Degenerate case: region already exists as a face.
            if check_exists && self.face_exists(&face_verts).is_some() {
                continue;
            }
            let f_new = self.add_face_with_edges(&face_verts, &face_edges);
            debug_assert_ne!(f, f_new);
            self.faces[f_new].no = self.faces[f].no;
            // Selection state is copied: mesh intersection tracks face
            // sides by selection.
            self.faces[f_new].head.hflag = self.faces[f].head.hflag;
            if self.faces[f].head.hflag & BM_ELEM_SELECT != 0 {
                self.totfacesel += 1;
            }
            self.faces[f_new].head.api_flag |= FACE_NET;
            face_arr.push(f_new);
            for l in self.face_loops(f_new) {
                let lv = self.loops[l].v;
                if self.verts[lv].head.api_flag & VERT_IN_QUEUE == 0
                    && self.find_loop_pair_exists(lv)
                {
                    vert_queue.push(lv);
                    self.verts[lv].head.api_flag |= VERT_IN_QUEUE;
                }
            }
        }

        // Cleanup flags.
        for &e in edge_net {
            self.edges[e].head.api_flag &= !EDGE_NET;
            self.verts[self.edges[e].v1].head.api_flag &= !VERT_VISIT;
            self.verts[self.edges[e].v2].head.api_flag &= !VERT_VISIT;
        }
        for &l in &self.face_loops(f) {
            self.edges[self.loops[l].e.unwrap()].head.api_flag &= !EDGE_NET;
            self.verts[self.loops[l].v].head.api_flag &= !VERT_VISIT;
        }
        if !face_arr.is_empty() {
            self.face_swap_data(f, face_arr[0]);
            self.kill_face(face_arr[0]);
            face_arr[0] = f;
        } else {
            self.faces[f].head.api_flag &= !FACE_NET;
        }
        for &face in &face_arr {
            self.faces[face].head.api_flag &= !FACE_NET;
        }
        Some(face_arr)
    }
}

/* ------------------------------------------------------------------ */
/* Connect islands                                                     */

/// Isolated edge group; owns a contiguous slice of the vert array.
#[derive(Clone, Debug)]
struct EdgeGroupIsland {
    edges: Vec<EdgeId>,
    vert_len: usize,
    edge_len: usize,
    /// A previous group already connects here; no back-link needed.
    has_prev_edge: bool,
    min_vert: VertId,
    max_vert: VertId,
    min_axis: [f32; 2],
    max_axis: [f32; 2],
}

fn axis_pt_cmp(a: [f32; 2], b: [f32; 2]) -> std::cmp::Ordering {
    a[0].partial_cmp(&b[0])
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a[1].partial_cmp(&b[1]).unwrap_or(std::cmp::Ordering::Equal))
}

fn group_min_cmp(a: &EdgeGroupIsland, b: &EdgeGroupIsland) -> std::cmp::Ordering {
    axis_pt_cmp(a.min_axis, b.min_axis).then_with(|| axis_pt_cmp(a.max_axis, b.max_axis))
}

/// Segment/segment intersection point in 2D with endpoint bias; the
/// segments must not share endpoints (checked by caller helper).
fn seg_seg_point_2d(
    a: [f32; 2],
    b: [f32; 2],
    c: [f32; 2],
    d: [f32; 2],
    endpoint_bias: f32,
) -> Option<[f32; 2]> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let denom = r[0] * s[1] - r[1] * s[0];
    if denom == 0.0 {
        return None;
    }
    let qp = [c[0] - a[0], c[1] - a[1]];
    let t = (qp[0] * s[1] - qp[1] * s[0]) / denom;
    let u = (qp[0] * r[1] - qp[1] * r[0]) / denom;
    if t >= -endpoint_bias && t <= 1.0 + endpoint_bias && u >= -endpoint_bias && u <= 1.0 + endpoint_bias {
        Some([a[0] + t * r[0], a[1] + t * r[1]])
    } else {
        None
    }
}

/// Shared state for connection searches (upstream
/// `EdgeGroup_FindConnection_Args`); the BVH is a brute-force scan here.
struct FindConnectionArgs {
    edge_arr: Vec<EdgeId>,
    edge_arr_new: Vec<EdgeId>,
    /// Vert-index range of the group being connected from.
    vert_range: [usize; 2],
}

impl Mesh {
    fn edge_isect_verts_point_2d(
        &self,
        e: EdgeId,
        v_a: VertId,
        v_b: VertId,
    ) -> Option<[f32; 2]> {
        // Bias for near-endpoint hits (see upstream #52329).
        let endpoint_bias = 1e-4;
        let pt = seg_seg_point_2d(
            [self.verts[v_a].co[0], self.verts[v_a].co[1]],
            [self.verts[v_b].co[0], self.verts[v_b].co[1]],
            [self.verts[self.edges[e].v1].co[0], self.verts[self.edges[e].v1].co[1]],
            [self.verts[self.edges[e].v2].co[0], self.verts[self.edges[e].v2].co[1]],
            endpoint_bias,
        )?;
        let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
        if v1 != v_a && v2 != v_a && v1 != v_b && v2 != v_b {
            Some(pt)
        } else {
            None
        }
    }
    fn in_vert_range(&self, v: VertId, range: [usize; 2]) -> bool {
        let index = self.verts[v].head.index;
        index >= range[0] as i32 && index < range[1] as i32
    }
    /// Closest edge crossing the segment v_origin->v_other, outside the
    /// origin group.
    fn test_edges_isect_2d_vert(
        &self,
        args: &FindConnectionArgs,
        v_origin: VertId,
        v_other: VertId,
    ) -> Option<EdgeId> {
        let a = [self.verts[v_origin].co[0], self.verts[v_origin].co[1]];
        let b = [self.verts[v_other].co[0], self.verts[v_other].co[1]];
        let dist_orig = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let mut hit_dist = dist_orig;
        let mut hit: Option<EdgeId> = None;
        for &e in &args.edge_arr {
            if let Some(pt) = self.edge_isect_verts_point_2d(e, v_origin, v_other) {
                let t = line_point_factor_2d(pt, a, b);
                let dist_new = dist_orig * t;
                if dist_new < hit_dist && dist_new > 0.0 {
                    if !self.in_vert_range(self.edges[e].v1, args.vert_range) {
                        hit_dist = dist_new;
                        hit = Some(e);
                    }
                }
            }
        }
        if hit.is_none() {
            // Existing connections, no spatial optimization.
            let mut t_best = 1.0f32;
            for &e in &args.edge_arr_new {
                if let Some(pt) = self.edge_isect_verts_point_2d(e, v_origin, v_other) {
                    let t = line_point_factor_2d(pt, a, b);
                    if t < t_best {
                        t_best = t;
                        hit = Some(e);
                    }
                }
            }
        }
        hit
    }
    /// Closest edge hit by a ray from `v_origin` along unit `dir`.
    fn test_edges_isect_2d_ray(
        &self,
        args: &FindConnectionArgs,
        v_origin: VertId,
        dir: [f32; 2],
    ) -> Option<EdgeId> {
        let origin = [self.verts[v_origin].co[0], self.verts[v_origin].co[1]];
        let mut hit_dist = f32::MAX;
        let mut hit: Option<EdgeId> = None;
        for &e in &args.edge_arr {
            if let Some(dist_new) = ray_seg_2d(
                origin,
                dir,
                [self.verts[self.edges[e].v1].co[0], self.verts[self.edges[e].v1].co[1]],
                [self.verts[self.edges[e].v2].co[0], self.verts[self.edges[e].v2].co[1]],
            ) {
                if dist_new < hit_dist && dist_new > 0.0 {
                    let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
                    if v1 != v_origin && v2 != v_origin && !self.in_vert_range(v1, args.vert_range) {
                        hit_dist = dist_new;
                        hit = Some(e);
                    }
                }
            }
        }
        if hit.is_some() {
            for &e in &args.edge_arr_new {
                if let Some(dist_new) = ray_seg_2d(
                    origin,
                    dir,
                    [self.verts[self.edges[e].v1].co[0], self.verts[self.edges[e].v1].co[1]],
                    [self.verts[self.edges[e].v2].co[0], self.verts[self.edges[e].v2].co[1]],
                ) {
                    let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
                    if v1 != v_origin && v2 != v_origin && dist_new < hit_dist && dist_new > 0.0 {
                        hit_dist = dist_new;
                        hit = Some(e);
                    }
                }
            }
        }
        hit
    }
    /// Find a vertex to connect `v_origin` to, casting along +/-X in
    /// projected space. Returns the vert-array index, or -1.
    fn find_connection(
        &mut self,
        args: &FindConnectionArgs,
        v_origin: VertId,
        direction_sign: bool,
    ) -> i32 {
        let dir = [if direction_sign { 1.0 } else { -1.0 }, 0.0];
        let Some(mut e_hit) = self.test_edges_isect_2d_ray(args, v_origin, dir) else {
            return -1;
        };
        let mut v_other: Option<VertId> = None;
        let mut v_other_fallback: Option<VertId> = None;
        let mut vert_search: Vec<VertId> = Vec::new();
        let mut vert_blacklist: Vec<VertId> = Vec::new();
        loop {
            // Closest vertex of the hit edge is searched first.
            let (v1, v2) = (self.edges[e_hit].v1, self.edges[e_hit].v2);
            let dist_sq = |mesh: &Mesh, v: VertId| {
                let a = mesh.verts[v_origin].co;
                let b = mesh.verts[v].co;
                (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
            };
            let pair = if dist_sq(self, v1) > dist_sq(self, v2) {
                [v1, v2]
            } else {
                [v2, v1]
            };
            for v_iter in pair {
                if self.verts[v_iter].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                    let beyond = if direction_sign {
                        self.verts[v_iter].co[0] > self.verts[v_origin].co[0]
                    } else {
                        self.verts[v_iter].co[0] < self.verts[v_origin].co[0]
                    };
                    if beyond {
                        vert_search.push(v_iter);
                        vert_blacklist.push(v_iter);
                        self.verts[v_iter].head.hflag &= !BM_ELEM_INTERNAL_TAG;
                    }
                }
            }
            v_other_fallback = v_other;
            match vert_search.pop() {
                Some(v) => {
                    v_other = Some(v);
                    match self.test_edges_isect_2d_vert(args, v_origin, v) {
                        Some(e) => e_hit = e,
                        None => break,
                    }
                }
                None => {
                    v_other = None;
                    break;
                }
            }
        }
        if v_other.is_none() {
            v_other = v_other_fallback;
        }
        for v in vert_blacklist {
            self.verts[v].head.hflag |= BM_ELEM_INTERNAL_TAG;
        }
        v_other.map_or(-1, |v| self.verts[v].head.index)
    }

    fn test_tagged_and_notface(&self, e: EdgeId, f: FaceId) -> bool {
        self.edges[e].head.hflag & BM_ELEM_INTERNAL_TAG != 0 && !self.edge_in_face(e, f)
    }
    /// Split a delimiting vertex (single-vertex island connection):
    /// returns the new temp vertex holding the wire-only side, if
    /// `v_delimit` really delimits. Internal tags must be set on all
    /// net edges/verts and are left set.
    fn partial_connect(&mut self, v_delimit: VertId, f: FaceId) -> Option<VertId> {
        let mut e_delimit: Vec<EdgeId> = Vec::new();
        let mut e_face_init: Option<EdgeId> = None;
        for e in self.disk_edges(v_delimit) {
            if self.edges[e].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                e_delimit.push(e);
                if self.edges[e].loop_.is_some() && self.edge_in_face(e, f) {
                    e_face_init = Some(e);
                }
            }
        }
        if e_delimit.len() <= 2 {
            return None; // typical edge-chain vert
        }
        // Walk the net from a face edge, clearing vert tags as visited.
        let mut vert_stack: Vec<VertId> = vec![v_delimit];
        self.verts[v_delimit].head.hflag &= !BM_ELEM_INTERNAL_TAG;
        let start_edge = e_face_init.or(self.verts[v_delimit].edge)?;
        let mut search: Vec<VertId> = vec![self.edge_other_vert(start_edge, v_delimit)];
        if self.verts[search[0]].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
            self.verts[search[0]].head.hflag &= !BM_ELEM_INTERNAL_TAG;
            vert_stack.push(search[0]);
        }
        while let Some(v) = search.pop() {
            for e in self.disk_edges(v) {
                if self.edges[e].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                    let v_step = self.edge_other_vert(e, v);
                    if self.verts[v_step].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                        self.verts[v_step].head.hflag &= !BM_ELEM_INTERNAL_TAG;
                        search.push(v_step);
                        vert_stack.push(v_step);
                    }
                }
            }
        }
        // Delimiter if some incident net edge was not walked and is not a
        // face edge; walked edges get their tag cleared (restored below).
        let mut is_delimit = false;
        for e in self.disk_edges(v_delimit) {
            let v_step = self.edge_other_vert(e, v_delimit);
            if self.verts[v_step].head.hflag & BM_ELEM_INTERNAL_TAG != 0
                && !self.edge_in_face(e, f)
            {
                is_delimit = true;
            } else {
                self.edges[e].head.hflag &= !BM_ELEM_INTERNAL_TAG;
            }
        }
        let mut v_split = None;
        if is_delimit {
            let co = self.verts[v_delimit].co;
            let split = self.add_vert(co);
            // Separate tested edges onto the temp vert.
            let tested: Vec<EdgeId> = self
                .disk_edges(v_delimit)
                .into_iter()
                .filter(|&e| self.test_tagged_and_notface(e, f))
                .collect();
            for e in tested {
                self.edge_vert_replace(e, split, v_delimit);
            }
            self.verts[split].head.hflag |= BM_ELEM_INTERNAL_TAG;
            if self.verts[split].edge.is_none() {
                self.verts[split].alive = false;
            } else {
                v_split = Some(split);
            }
        }
        for v in vert_stack {
            self.verts[v].head.hflag |= BM_ELEM_INTERNAL_TAG;
        }
        for e in e_delimit {
            self.edges[e].head.hflag |= BM_ELEM_INTERNAL_TAG;
        }
        v_split
    }
    /// Splice temp vert into the original: move its edges over.
    fn vert_splice(&mut self, v_orig: VertId, v_temp: VertId) {
        for e in self.disk_edges(v_temp) {
            self.edge_vert_replace(e, v_orig, v_temp);
        }
        self.verts[v_temp].alive = false;
        self.verts[v_temp].edge = None;
    }
    fn vert_splice_check_double_face(&self, v_orig: VertId, v_temp: VertId) -> bool {
        // Would splicing create a face that already exists?
        for e in self.disk_edges(v_temp) {
            for l in self.radial_loops(e) {
                if self.loops[l].v != v_temp {
                    continue;
                }
                let f = self.loops[l].f;
                let mut verts = self.face_verts(f);
                for v in verts.iter_mut() {
                    if *v == v_temp {
                        *v = v_orig;
                    }
                }
                if let Some(existing) = self.face_exists(&verts) {
                    if existing != f {
                        return true;
                    }
                }
            }
        }
        false
    }
    fn edge_find_double(&self, e: EdgeId) -> Option<EdgeId> {
        let (v, other) = (self.edges[e].v1, self.edges[e].v2);
        self.disk_edges(v)
            .into_iter()
            .find(|&iter| iter != e && (self.edges[iter].v1 == other || self.edges[iter].v2 == other))
    }

    /// `BM_face_split_edgenet_connect_islands`: connect holes in the net.
    /// Returns the extended net, or `None` when there is a single island.
    pub fn bm_face_split_edgenet_connect_islands(
        &mut self,
        f: FaceId,
        edge_net_init: &[EdgeId],
        mut use_partial_connect: bool,
    ) -> Option<Vec<EdgeId>> {
        let mut edge_arr: Vec<EdgeId> = edge_net_init.to_vec();
        for l in self.face_loops(f) {
            edge_arr.push(self.loops[l].e.unwrap());
        }
        for &e in &edge_arr {
            self.edges[e].head.hflag |= BM_ELEM_INTERNAL_TAG;
            self.verts[self.edges[e].v1].head.hflag |= BM_ELEM_INTERNAL_TAG;
            self.verts[self.edges[e].v2].head.hflag |= BM_ELEM_INTERNAL_TAG;
        }

        // Split out delimiting vertices for partial connections.
        let mut temp_pairs: Vec<(VertId, VertId)> = Vec::new(); // (temp, orig)
        if use_partial_connect {
            for &e in edge_net_init {
                for v_delimit in [self.edges[e].v1, self.edges[e].v2] {
                    while let Some(v_temp) = self.partial_connect(v_delimit, f) {
                        temp_pairs.push((v_temp, v_delimit));
                    }
                }
            }
            if temp_pairs.is_empty() {
                use_partial_connect = false;
            }
        }

        // Group edges into islands, scanning backwards so the outer
        // boundary is handled first.
        let mut groups: Vec<EdgeGroupIsland> = Vec::new();
        {
            let mut edge_index = edge_arr.len() - 1;
            let mut edge_in_group_tot = 0usize;
            loop {
                let mut group_edges: Vec<EdgeId> = Vec::new();
                let mut unique_verts = 0usize;
                let start_vert = self.edges[edge_arr[edge_index]].v1;
                debug_assert!(self.verts[start_vert].head.hflag & BM_ELEM_INTERNAL_TAG != 0);
                let mut vstack = vec![start_vert];
                self.verts[start_vert].head.hflag &= !BM_ELEM_INTERNAL_TAG;
                while let Some(v) = vstack.pop() {
                    unique_verts += 1;
                    for e in self.disk_edges(v) {
                        if self.edges[e].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                            self.edges[e].head.hflag &= !BM_ELEM_INTERNAL_TAG;
                            group_edges.push(e);
                            let other = self.edge_other_vert(e, v);
                            if self.verts[other].head.hflag & BM_ELEM_INTERNAL_TAG != 0 {
                                vstack.push(other);
                                self.verts[other].head.hflag &= !BM_ELEM_INTERNAL_TAG;
                            }
                        }
                    }
                }
                edge_in_group_tot += group_edges.len();
                groups.push(EdgeGroupIsland {
                    edge_len: group_edges.len(),
                    edges: group_edges,
                    vert_len: unique_verts,
                    has_prev_edge: false,
                    min_vert: start_vert,
                    max_vert: start_vert,
                    min_axis: [0.0; 2],
                    max_axis: [0.0; 2],
                });
                if edge_in_group_tot == edge_arr.len() {
                    break;
                }
                while self.edges[edge_arr[edge_index]].head.hflag & BM_ELEM_INTERNAL_TAG == 0 {
                    debug_assert_ne!(edge_index, 0);
                    edge_index -= 1;
                }
            }
        }

        let mut edge_net_new: Vec<EdgeId> = edge_net_init.to_vec();
        let mut ok = false;
        if groups.len() > 1 {
            ok = true;
            let basis = axis_basis(self.faces[f].no);
            // Group spans in projected space; boundary group first before
            // sorting (groups were collected boundary-first).
            let mut vert_arr_len = 0usize;
            for group in groups.iter_mut() {
                group.min_vert = self.edges[group.edges[0]].v1;
                group.max_vert = self.edges[group.edges[0]].v2;
                let (mut min_axis, mut max_axis) = ([f32::MAX; 2], [f32::MIN; 2]);
                for &e in &group.edges {
                    for v in [self.edges[e].v1, self.edges[e].v2] {
                        let co = self.verts[v].co;
                        let axis_value = [dot(basis[0], co), dot(basis[1], co)];
                        if axis_pt_cmp(axis_value, min_axis) == std::cmp::Ordering::Less {
                            group.min_vert = v;
                            min_axis = axis_value;
                        }
                        if axis_pt_cmp(axis_value, max_axis) == std::cmp::Ordering::Greater {
                            group.max_vert = v;
                            max_axis = axis_value;
                        }
                    }
                }
                group.min_axis = min_axis;
                group.max_axis = max_axis;
                vert_arr_len += group.vert_len;
            }
            groups.sort_by(group_min_cmp);

            // Project verts to 2D in place (backed up), assign indices in
            // group order so each group owns a contiguous range.
            let f_co_ref = self.verts[self.loops[self.face_loops(f)[0]].v].co;
            let mut vert_arr: Vec<VertId> = Vec::with_capacity(vert_arr_len);
            let mut verts_group_table: Vec<usize> = Vec::with_capacity(vert_arr_len);
            let mut vert_coords_backup: Vec<V3> = Vec::with_capacity(vert_arr_len);
            for (g_index, group) in groups.iter().enumerate() {
                for &e in &group.edges {
                    for v in [self.edges[e].v1, self.edges[e].v2] {
                        if self.verts[v].head.hflag & BM_ELEM_INTERNAL_TAG == 0 {
                            self.verts[v].head.hflag |= BM_ELEM_INTERNAL_TAG;
                            vert_coords_backup.push(self.verts[v].co);
                            let rel = sub(self.verts[v].co, f_co_ref);
                            self.verts[v].co = [dot(basis[0], rel), dot(basis[1], rel), 0.0];
                            self.verts[v].head.index = vert_arr.len() as i32;
                            vert_arr.push(v);
                            verts_group_table.push(g_index);
                        }
                    }
                }
            }
            self.elem_index_dirty |= 1; // BM_VERT

            let remap: Vec<i32> = if use_partial_connect {
                let mut remap = vec![-1; vert_arr.len()];
                for &(v_temp, v_orig) in &temp_pairs {
                    remap[self.verts[v_temp].head.index as usize] =
                        self.verts[v_orig].head.index;
                }
                remap
            } else {
                Vec::new()
            };
            let overlap = |remap: &[i32], a: usize, b: usize| {
                !remap.is_empty() && (remap[a] == b as i32 || remap[b] == a as i32)
            };

            let mut args = FindConnectionArgs {
                edge_arr: edge_arr.clone(),
                edge_arr_new: Vec::new(),
                vert_range: [0, groups[0].vert_len],
            };
            for g_index in 1..groups.len() {
                args.vert_range = [
                    args.vert_range[1],
                    args.vert_range[1] + groups[g_index].vert_len,
                ];
                // Connect from the group's min vert backwards.
                if !groups[g_index].has_prev_edge {
                    let v_origin = groups[g_index].min_vert;
                    let index_other = self.find_connection(&args, v_origin, false);
                    if index_other != -1
                        && !overlap(&remap, self.verts[v_origin].head.index as usize, index_other as usize)
                    {
                        let v_end = vert_arr[index_other as usize];
                        let existed = self.edge_exists(v_origin, v_end).is_some();
                        let e_new = self.edge_create_no_double(v_origin, v_end);
                        self.edges[e_new].head.hflag =
                            if existed { self.edges[e_new].head.hflag & !BM_ELEM_SELECT_UV }
                            else { self.edges[e_new].head.hflag | BM_ELEM_SELECT_UV };
                        edge_net_new.push(e_new);
                        args.edge_arr_new.push(e_new);
                    }
                }
                // Connect from the group's max vert forwards.
                {
                    let v_origin = groups[g_index].max_vert;
                    let index_other = self.find_connection(&args, v_origin, true);
                    if index_other != -1 {
                        if !overlap(&remap, self.verts[v_origin].head.index as usize, index_other as usize) {
                            let v_end = vert_arr[index_other as usize];
                            let existed = self.edge_exists(v_origin, v_end).is_some();
                            let e_new = self.edge_create_no_double(v_origin, v_end);
                            self.edges[e_new].head.hflag =
                                if existed { self.edges[e_new].head.hflag & !BM_ELEM_SELECT_UV }
                                else { self.edges[e_new].head.hflag | BM_ELEM_SELECT_UV };
                            edge_net_new.push(e_new);
                            args.edge_arr_new.push(e_new);
                        }
                        let g_other = verts_group_table[index_other as usize];
                        groups[g_other].has_prev_edge = true;
                    }
                }
            }
            for (i, &v) in vert_arr.iter().enumerate() {
                self.verts[v].co = vert_coords_backup[i];
            }
        }

        // Splice temp verts back, then drop connection edges that became
        // doubles (only ones created here).
        if use_partial_connect {
            for &(v_temp, v_orig) in &temp_pairs {
                if self.edge_exists(v_orig, v_temp).is_none()
                    && !self.vert_splice_check_double_face(v_orig, v_temp)
                {
                    self.vert_splice(v_orig, v_temp);
                }
            }
            let mut i = edge_net_init.len();
            while i < edge_net_new.len() {
                while self.edge_find_double(edge_net_new[i]).is_some() {
                    if self.edges[edge_net_new[i]].head.hflag & BM_ELEM_SELECT_UV != 0 {
                        let e = edge_net_new[i];
                        self.kill_edge(e);
                    }
                    let last = edge_net_new.pop().unwrap();
                    if i < edge_net_new.len() {
                        edge_net_new[i] = last;
                    } else {
                        break;
                    }
                }
                i += 1;
            }
        }
        for &e in edge_arr.iter().chain(edge_net_new.iter()) {
            self.edges[e].head.hflag &= !(BM_ELEM_INTERNAL_TAG | BM_ELEM_SELECT_UV);
            self.verts[self.edges[e].v1].head.hflag &= !BM_ELEM_INTERNAL_TAG;
            self.verts[self.edges[e].v2].head.hflag &= !BM_ELEM_INTERNAL_TAG;
        }
        if ok {
            Some(edge_net_new)
        } else {
            None
        }
    }
}

fn line_point_factor_2d(pt: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let denom = ab[0] * ab[0] + ab[1] * ab[1];
    if denom == 0.0 {
        0.0
    } else {
        ((pt[0] - a[0]) * ab[0] + (pt[1] - a[1]) * ab[1]) / denom
    }
}

/// Ray/segment intersection distance along unit `dir`, if any.
fn ray_seg_2d(origin: [f32; 2], dir: [f32; 2], a: [f32; 2], b: [f32; 2]) -> Option<f32> {
    let s = [b[0] - a[0], b[1] - a[1]];
    let denom = dir[0] * s[1] - dir[1] * s[0];
    if denom == 0.0 {
        return None;
    }
    let qp = [a[0] - origin[0], a[1] - origin[1]];
    let t = (qp[0] * s[1] - qp[1] * s[0]) / denom;
    let u = (qp[0] * dir[1] - qp[1] * dir[0]) / denom;
    if t > 0.0 && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> (Mesh, FaceId) {
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f = mesh.add_face(&[0, 1, 2, 3]);
        (mesh, f)
    }

    #[test]
    fn split_quad_by_diagonal() {
        let (mut mesh, f) = quad();
        let diagonal = mesh.add_edge(0, 2);
        let faces = mesh.bm_face_split_edgenet(f, &[diagonal]).unwrap();
        assert_eq!(faces.len(), 2);
        assert!(faces.contains(&f));
        assert!(faces.iter().all(|&face| mesh.faces[face].len == 3));
        // Flags cleared.
        assert_eq!(mesh.edges[diagonal].head.api_flag & EDGE_NET, 0);
    }

    #[test]
    fn split_quad_by_cross() {
        let (mut mesh, f) = quad();
        let center = mesh.add_vert([0.5, 0.5, 0.0]);
        let spokes: Vec<EdgeId> = (0..4).map(|v| mesh.add_edge(center, v)).collect();
        let faces = mesh.bm_face_split_edgenet(f, &spokes).unwrap();
        assert_eq!(faces.len(), 4);
        assert!(faces.iter().all(|&face| mesh.faces[face].len == 3));
    }

    #[test]
    fn split_empty_net_is_none() {
        let (mut mesh, f) = quad();
        assert_eq!(mesh.bm_face_split_edgenet(f, &[]), None);
    }

    #[test]
    fn connect_islands_inner_quad() {
        // Big quad with an isolated inner quad net: connecting must add
        // edges, after which splitting yields the frame plus inner face
        // regions (inner quad itself is a hole region boundary).
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 4.0, 0.0], [0.0, 4.0, 0.0],
                   [1.0, 1.0, 0.0], [3.0, 1.0, 0.0], [3.0, 3.0, 0.0], [1.0, 3.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f = mesh.add_face(&[0, 1, 2, 3]);
        let inner: Vec<EdgeId> = [(4, 5), (5, 6), (6, 7), (7, 4)]
            .iter()
            .map(|&(a, b)| mesh.add_edge(a, b))
            .collect();
        let connected = mesh
            .bm_face_split_edgenet_connect_islands(f, &inner, false)
            .expect("two islands need connecting");
        assert!(connected.len() > inner.len());
        // Original verts restored after projection.
        assert_eq!(mesh.verts[4].co, [1.0, 1.0, 0.0]);
        let faces = mesh.bm_face_split_edgenet(f, &connected).unwrap();
        assert!(faces.len() >= 2);
    }

    #[test]
    fn connect_single_island_is_none() {
        let (mut mesh, f) = quad();
        let diagonal = mesh.add_edge(0, 2);
        assert_eq!(mesh.bm_face_split_edgenet_connect_islands(f, &[diagonal], false), None);
    }
}
