// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_polygon.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.
//
// Polygon geometry: normals (Newell), area, perimeter, tangents, centers,
// tessellation, triangulation and split legality. Elements are indices
// into [`Mesh`] arenas; loop UVs are stored on the loop (the single UV
// layer selected by `cd_loop_uv_offset`, kept for signature parity).
//
// Omissions (written-partial): ngon tessellation uses ear clipping
// instead of `BLI_polyfill` (same result for simple polygons, different
// degenerate-case choices) and the beautify pass is not applied;
// multires (`CD_MDISPS`) interpolation on triangulate/flip and general
// custom-data copying are not modeled — new loops copy the source loop's
// UV only. Quad beauty uses the concave-diagonal test plus a
// shortest-diagonal tie-break instead of rotate-beauty scoring.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_polygon.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1530;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type VertId = usize;
pub type EdgeId = usize;
pub type LoopId = usize;
pub type FaceId = usize;

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_TAG: u8 = 1 << 4;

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
    pub uv: [f32; 2],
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
    pub fn edge_exists(&self, a: VertId, b: VertId) -> Option<EdgeId> {
        self.disk_edges(a).into_iter().find(|&e| {
            self.edges[e].alive
                && ((self.edges[e].v1 == a && self.edges[e].v2 == b)
                    || (self.edges[e].v1 == b && self.edges[e].v2 == a))
        })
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
    /// Face over `verts` in winding order; boundary edges reused/created.
    pub fn add_face(&mut self, verts: &[VertId]) -> FaceId {
        let n = verts.len();
        assert!(n >= 3);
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
                radial_next: None, radial_prev: None, uv: [0.0; 2], alive: true,
            });
        }
        self.faces[f].loop_first = Some(base);
        for i in 0..n {
            let (a, b) = (verts[i], verts[(i + 1) % n]);
            let e = self.edge_exists(a, b).unwrap_or_else(|| self.add_edge(a, b));
            self.radial_append(e, base + i);
        }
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
    /// Swap loop cycle/length/normal/material between two faces
    /// (`bmesh_face_swap_data`), repointing loops at their new face.
    fn face_swap_data(&mut self, a: FaceId, b: FaceId) {
        let (la, lb) = (self.face_loops(a), self.face_loops(b));
        for l in la {
            self.loops[l].f = b;
        }
        for l in lb {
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
}

/* Vector helpers */
type V3 = [f32; 3];
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f32 { dot(a, a).sqrt() }
fn len_sq(a: V3) -> f32 { dot(a, a) }
fn normalize(a: V3) -> (f32, V3) {
    let l = len(a);
    if l == 0.0 { (0.0, a) } else { (l, scale(a, 1.0 / l)) }
}
fn mid(a: V3, b: V3) -> V3 { scale(add(a, b), 0.5) }
/// Newell accumulation term for edge prev->curr.
fn newell_cross(prev: V3, curr: V3) -> V3 {
    [
        (prev[1] - curr[1]) * (prev[2] + curr[2]),
        (prev[2] - curr[2]) * (prev[0] + curr[0]),
        (prev[0] - curr[0]) * (prev[1] + curr[1]),
    ]
}
fn mul_mat3(m: &[[f32; 3]; 3], v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}
/// In-plane orthonormal axes for `normal`; `negate` flips the first axis
/// (upstream `axis_dominant_v3_to_m3_negate`, used before polyfill).
fn axis_basis(normal: V3, negate: bool) -> [[f32; 3]; 2] {
    let n = normalize(normal).1;
    let seed = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        [1.0, 0.0, 0.0]
    } else if n[1].abs() <= n[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let mut u = normalize(cross(seed, n)).1;
    if negate {
        u = scale(u, -1.0);
    }
    [u, cross(n, u)]
}
fn project2(basis: &[[f32; 3]; 2], co: V3) -> [f32; 2] {
    [dot(basis[0], co), dot(basis[1], co)]
}

/// Angle from `v1` to `v2` in `[0, 2π]` (`angle_signed_v2v2_pos`,
/// wrapping upstream `angle_signed_v2v2`). Note the upstream perp dot
/// is `v1.y * v2.x - v1.x * v2.y`, i.e. clockwise-positive; the
/// opposite sign makes `bm_face_splits_check_legal` accept cuts that
/// leave the face on the concave side.
fn angle_signed_v2v2_pos(v1: [f32; 2], v2: [f32; 2]) -> f32 {
    let angle = (v1[1] * v2[0] - v1[0] * v2[1]).atan2(v1[0] * v2[0] + v1[1] * v2[1]);
    if angle < 0.0 { angle + std::f32::consts::TAU } else { angle }
}

fn poly_normal(cos: &[V3]) -> (f32, V3) {
    let mut n = [0.0; 3];
    for i in 0..cos.len() {
        n = add(n, newell_cross(cos[(i + cos.len() - 1) % cos.len()], cos[i]));
    }
    normalize(n)
}
fn normal_tri(a: V3, b: V3, c: V3) -> (f32, V3) {
    normalize(cross(sub(b, a), sub(c, a)))
}
fn normal_quad(a: V3, b: V3, c: V3, d: V3) -> (f32, V3) {
    // Diagonal cross product, as upstream normal_quad_v3.
    normalize(cross(sub(c, a), sub(d, b)))
}

/// Ear-clip a simple polygon given in 2D; returns index triples in the
/// original winding. Degenerate ears are skipped; a fan is the fallback.
fn ear_clip(pts: &[[f32; 2]]) -> Vec<[u32; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    let signed_area: f32 = (0..n)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let orient = if signed_area < 0.0 { -1.0 } else { 1.0 };
    let cross2 = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = 0;
    while idx.len() > 3 {
        guard += 1;
        if guard > n * n + 16 {
            break;
        }
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            if cross2(pts[ia], pts[ib], pts[ic]) * orient <= 0.0 {
                continue; // reflex or degenerate corner
            }
            let contains = idx.iter().any(|&j| {
                j != ia && j != ib && j != ic && {
                    let p = pts[j];
                    cross2(pts[ia], pts[ib], p) * orient > 0.0
                        && cross2(pts[ib], pts[ic], p) * orient > 0.0
                        && cross2(pts[ic], pts[ia], p) * orient > 0.0
                }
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
    } else {
        // Fallback fan (self-intersecting/degenerate input).
        tris.clear();
        for i in 1..n - 1 {
            tris.push([0, i as u32, (i + 1) as u32]);
        }
    }
    tris
}

fn point_in_poly_2d(pt: [f32; 2], poly: &[[f32; 2]]) -> bool {
    // Crossing-number test; boundary counts as inside via the edge check.
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > pt[1]) != (b[1] > pt[1]) {
            let x = a[0] + (pt[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if pt[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

impl Mesh {
    fn face_cos(&self, f: FaceId) -> Vec<V3> {
        self.face_verts(f).iter().map(|&v| self.verts[v].co).collect()
    }

    /// `BM_face_calc_tessellation`.
    pub fn bm_face_calc_tessellation(
        &self,
        f: FaceId,
        use_fixed_quad: bool,
    ) -> (Vec<LoopId>, Vec<[u32; 3]>) {
        let loops = self.face_loops(f);
        match loops.len() {
            3 => (loops, vec![[0, 1, 2]]),
            4 if use_fixed_quad => (loops, vec![[0, 1, 2], [0, 2, 3]]),
            _ => {
                let basis = axis_basis(self.faces[f].no, true);
                let pts: Vec<[f32; 2]> =
                    self.face_cos(f).iter().map(|&co| project2(&basis, co)).collect();
                let tris = ear_clip(&pts);
                (loops, tris)
            }
        }
    }

    /// `BM_face_calc_point_in_face`: centroid of the largest tessellation
    /// triangle, so concave faces still get an interior point.
    pub fn bm_face_calc_point_in_face(&self, f: FaceId) -> V3 {
        let cos = self.face_cos(f);
        if cos.len() == 3 {
            return scale(add(add(cos[0], cos[1]), cos[2]), 1.0 / 3.0);
        }
        let (_, tris) = self.bm_face_calc_tessellation(f, false);
        let mut best = tris[0];
        let mut best_area = -1.0f32;
        for tri in tris {
            let (a, b, c) = (cos[tri[0] as usize], cos[tri[1] as usize], cos[tri[2] as usize]);
            let area = len_sq(cross(sub(b, a), sub(c, a)));
            if area > best_area {
                best_area = area;
                best = tri;
            }
        }
        let (a, b, c) = (cos[best[0] as usize], cos[best[1] as usize], cos[best[2] as usize]);
        scale(add(add(a, b), c), 1.0 / 3.0)
    }

    /// `BM_face_calc_area` (Newell magnitude / 2).
    pub fn bm_face_calc_area(&self, f: FaceId) -> f32 {
        let cos = self.face_cos(f);
        let mut n = [0.0; 3];
        for i in 0..cos.len() {
            n = add(n, newell_cross(cos[i], cos[(i + 1) % cos.len()]));
        }
        len(n) * 0.5
    }
    /// `BM_face_calc_area_with_mat3`.
    pub fn bm_face_calc_area_with_mat3(&self, f: FaceId, mat3: &[[f32; 3]; 3]) -> f32 {
        let cos: Vec<V3> = self.face_cos(f).iter().map(|&co| mul_mat3(mat3, co)).collect();
        let mut n = [0.0; 3];
        for i in 0..cos.len() {
            n = add(n, newell_cross(cos[i], cos[(i + 1) % cos.len()]));
        }
        len(n) * 0.5
    }
    /// `BM_face_calc_area_uv_signed` (Green's theorem). The offset selects
    /// the UV layer upstream; here loops carry one UV set.
    pub fn bm_face_calc_area_uv_signed(&self, f: FaceId, _cd_loop_uv_offset: i32) -> f32 {
        let loops = self.face_loops(f);
        let mut cross_sum = 0.0f32;
        for i in 0..loops.len() {
            let a = self.loops[loops[i]].uv;
            let b = self.loops[loops[(i + 1) % loops.len()]].uv;
            cross_sum += (b[0] - a[0]) * (b[1] + a[1]);
        }
        cross_sum * 0.5
    }
    /// `BM_face_calc_area_uv`.
    pub fn bm_face_calc_area_uv(&self, f: FaceId, cd_loop_uv_offset: i32) -> f32 {
        self.bm_face_calc_area_uv_signed(f, cd_loop_uv_offset).abs()
    }
    /// `BM_face_calc_perimeter`.
    pub fn bm_face_calc_perimeter(&self, f: FaceId) -> f32 {
        let cos = self.face_cos(f);
        (0..cos.len()).map(|i| len(sub(cos[(i + 1) % cos.len()], cos[i]))).sum()
    }
    /// `BM_face_calc_perimeter_with_mat3`.
    pub fn bm_face_calc_perimeter_with_mat3(&self, f: FaceId, mat3: &[[f32; 3]; 3]) -> f32 {
        let cos: Vec<V3> = self.face_cos(f).iter().map(|&co| mul_mat3(mat3, co)).collect();
        (0..cos.len()).map(|i| len(sub(cos[(i + 1) % cos.len()], cos[i]))).sum()
    }

    fn longest_loop(&self, f: FaceId) -> LoopId {
        let loops = self.face_loops(f);
        let mut best = loops[0];
        let mut best_sq = 0.0f32;
        for &l in &loops {
            let a = self.verts[self.loops[l].v].co;
            let b = self.verts[self.loops[self.loops[l].next].v].co;
            let sq = len_sq(sub(b, a));
            if sq >= best_sq {
                best_sq = sq;
                best = l;
            }
        }
        best
    }

    /// `BM_face_calc_tangent_from_edge`.
    pub fn bm_face_calc_tangent_from_edge(&self, f: FaceId) -> V3 {
        let l = self.longest_loop(f);
        let a = self.verts[self.loops[l].v].co;
        let b = self.verts[self.loops[self.loops[l].next].v].co;
        normalize(sub(a, b)).1
    }
    /// `BM_face_calc_tangent_pair_from_edge`.
    pub fn bm_face_calc_tangent_pair_from_edge(&self, f: FaceId) -> (V3, V3) {
        let l = self.longest_loop(f);
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let tangent_a = normalize(sub(co(l), co(self.loops[l].next))).1;
        let vec_prev = sub(co(self.loops[l].prev), co(l));
        let next = self.loops[l].next;
        let vec_next = sub(co(next), co(self.loops[next].next));
        // Adjacent loop least co-linear with the tangent wins.
        let pick = if len_sq(cross(tangent_a, vec_next)) > len_sq(cross(tangent_a, vec_prev)) {
            vec_next
        } else {
            vec_prev
        };
        (tangent_a, normalize(pick).1)
    }
    fn quad_tangent_pair(&self, f: FaceId) -> (V3, V3) {
        let v = self.face_cos(f);
        let mut a = add(sub(v[3], v[2]), sub(v[0], v[1]));
        let mut b = add(sub(v[0], v[3]), sub(v[1], v[2]));
        let (la, na) = normalize(a);
        let (lb, nb) = normalize(b);
        a = na;
        b = nb;
        if la < lb {
            std::mem::swap(&mut a, &mut b);
        }
        (a, b)
    }
    /// `BM_face_calc_tangent_from_edge_pair`.
    pub fn bm_face_calc_tangent_from_edge_pair(&self, f: FaceId) -> V3 {
        let verts = self.face_verts(f);
        match verts.len() {
            3 => self.bm_vert_tri_calc_tangent_edge_pair([verts[0], verts[1], verts[2]]),
            4 => self.quad_tangent_pair(f).0,
            _ => {
                // Two longest disconnected edges of the ngon.
                let loops = self.face_loops(f);
                let l_long = self.longest_loop(f);
                let pos = loops.iter().position(|&l| l == l_long).unwrap();
                let n = loops.len();
                let mut other = loops[(pos + n - 2) % n];
                let mut best_sq = 0.0f32;
                // Walk backwards from prev-prev to next, exclusive of the
                // longest edge and its neighbours.
                let mut i = (pos + n - 2) % n;
                loop {
                    let l = loops[i];
                    let a = self.verts[self.loops[l].v].co;
                    let b = self.verts[self.loops[self.loops[l].next].v].co;
                    let sq = len_sq(sub(b, a));
                    if sq >= best_sq {
                        best_sq = sq;
                        other = l;
                    }
                    if i == (pos + 1) % n {
                        break;
                    }
                    i = (i + n - 1) % n;
                }
                let co = |id: LoopId| self.verts[self.loops[id].v].co;
                let vec_a = sub(co(self.loops[l_long].next), co(l_long));
                let vec_b = sub(co(other), co(self.loops[other].next));
                let (l, tangent) = normalize(add(vec_a, vec_b));
                if l == 0.0 {
                    normalize(vec_a).1
                } else {
                    tangent
                }
            }
        }
    }
    /// `BM_face_calc_tangent_from_edge_diagonal` (O(n^2), as upstream).
    pub fn bm_face_calc_tangent_from_edge_diagonal(&self, f: FaceId) -> V3 {
        let cos = self.face_cos(f);
        let n = cos.len();
        let mut tangent = [0.0; 3];
        let mut dist_max_sq = 0.0f32;
        for i in 0..n {
            // Non-adjacent edges only: from i+1 up to (not incl.) i-1.
            let mut j = (i + 1) % n;
            while j != (i + n - 1) % n {
                let (a, b) = (cos[j], cos[(j + 1) % n]);
                let ab = sub(b, a);
                let t = if len_sq(ab) == 0.0 {
                    0.0
                } else {
                    (dot(sub(cos[i], a), ab) / len_sq(ab)).clamp(0.0, 1.0)
                };
                let closest = add(a, scale(ab, t));
                let vec = sub(cos[i], closest);
                if len_sq(vec) > dist_max_sq {
                    dist_max_sq = len_sq(vec);
                    tangent = vec;
                }
                j = (j + 1) % n;
            }
        }
        normalize(tangent).1
    }
    /// `BM_face_calc_tangent_from_vert_diagonal` (O(n^2)).
    pub fn bm_face_calc_tangent_from_vert_diagonal(&self, f: FaceId) -> V3 {
        let cos = self.face_cos(f);
        let mut tangent = [0.0; 3];
        let mut dist_max_sq = 0.0f32;
        for i in 0..cos.len() {
            for j in (i + 1)..cos.len() {
                let vec = sub(cos[i], cos[j]);
                if len_sq(vec) > dist_max_sq {
                    dist_max_sq = len_sq(vec);
                    tangent = vec;
                }
            }
        }
        normalize(tangent).1
    }
    /// `BM_face_calc_tangent_auto`.
    pub fn bm_face_calc_tangent_auto(&self, f: FaceId) -> V3 {
        let verts = self.face_verts(f);
        match verts.len() {
            3 => self.bm_vert_tri_calc_tangent_from_edge([verts[0], verts[1], verts[2]]),
            4 => self.quad_tangent_pair(f).0,
            _ => self.bm_face_calc_tangent_from_edge(f),
        }
    }
    /// `BM_face_calc_tangent_pair_auto`.
    pub fn bm_face_calc_tangent_pair_auto(&self, f: FaceId) -> (V3, V3) {
        let verts = self.face_verts(f);
        match verts.len() {
            3 => self.bm_vert_tri_calc_tangent_pair_from_edge([verts[0], verts[1], verts[2]]),
            4 => self.quad_tangent_pair(f),
            _ => self.bm_face_calc_tangent_pair_from_edge(f),
        }
    }

    /// `BM_face_calc_bounds_expand`.
    pub fn bm_face_calc_bounds_expand(&self, f: FaceId, min: &mut V3, max: &mut V3) {
        for co in self.face_cos(f) {
            for i in 0..3 {
                min[i] = min[i].min(co[i]);
                max[i] = max[i].max(co[i]);
            }
        }
    }
    /// `BM_face_calc_center_bounds`.
    pub fn bm_face_calc_center_bounds(&self, f: FaceId) -> V3 {
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        self.bm_face_calc_bounds_expand(f, &mut min, &mut max);
        mid(min, max)
    }
    /// `BM_face_calc_center_bounds_vcos` (positions indexed by vert index).
    pub fn bm_face_calc_center_bounds_vcos(&self, f: FaceId, vert_positions: &[V3]) -> V3 {
        let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in self.face_verts(f) {
            let co = vert_positions[self.verts[v].head.index as usize];
            for i in 0..3 {
                min[i] = min[i].min(co[i]);
                max[i] = max[i].max(co[i]);
            }
        }
        mid(min, max)
    }
    /// `BM_face_calc_center_median`.
    pub fn bm_face_calc_center_median(&self, f: FaceId) -> V3 {
        let cos = self.face_cos(f);
        scale(cos.iter().fold([0.0; 3], |acc, &co| add(acc, co)), 1.0 / cos.len() as f32)
    }
    /// `BM_face_calc_center_median_vcos`.
    pub fn bm_face_calc_center_median_vcos(&self, f: FaceId, vert_positions: &[V3]) -> V3 {
        let verts = self.face_verts(f);
        let sum = verts
            .iter()
            .fold([0.0; 3], |acc, &v| add(acc, vert_positions[self.verts[v].head.index as usize]));
        scale(sum, 1.0 / verts.len() as f32)
    }
    /// `BM_face_calc_center_median_weighted`.
    pub fn bm_face_calc_center_median_weighted(&self, f: FaceId) -> V3 {
        let loops = self.face_loops(f);
        let edge_len = |mesh: &Mesh, l: LoopId| {
            let e = mesh.loops[l].e.expect("loop edge");
            len(sub(mesh.verts[mesh.edges[e].v1].co, mesh.verts[mesh.edges[e].v2].co))
        };
        let mut center = [0.0; 3];
        let mut totw = 0.0f32;
        let mut w_prev = edge_len(self, self.loops[loops[0]].prev);
        for &l in &loops {
            let w_curr = edge_len(self, l);
            let w = w_curr + w_prev;
            center = add(center, scale(self.verts[self.loops[l].v].co, w));
            totw += w;
            w_prev = w_curr;
        }
        if totw != 0.0 {
            center = scale(center, 1.0 / totw);
        }
        center
    }

    /// `BM_face_calc_normal`: tri/quad fast paths, Newell otherwise.
    pub fn bm_face_calc_normal(&self, f: FaceId) -> (f32, V3) {
        let cos = self.face_cos(f);
        match cos.len() {
            3 => normal_tri(cos[0], cos[1], cos[2]),
            4 => normal_quad(cos[0], cos[1], cos[2], cos[3]),
            _ => poly_normal(&cos),
        }
    }
    /// `BM_face_calc_normal_vcos`.
    pub fn bm_face_calc_normal_vcos(&self, f: FaceId, vertex_cos: &[V3]) -> (f32, V3) {
        let cos: Vec<V3> = self
            .face_verts(f)
            .iter()
            .map(|&v| vertex_cos[self.verts[v].head.index as usize])
            .collect();
        match cos.len() {
            3 => normal_tri(cos[0], cos[1], cos[2]),
            4 => normal_quad(cos[0], cos[1], cos[2], cos[3]),
            _ => poly_normal(&cos),
        }
    }
    /// `BM_face_normal_update`.
    pub fn bm_face_normal_update(&mut self, f: FaceId) {
        self.faces[f].no = self.bm_face_calc_normal(f).1;
    }
    /// `BM_face_calc_normal_subset`: Newell over loops first..=last.
    pub fn bm_face_calc_normal_subset(&self, first: LoopId, last: LoopId) -> (f32, V3) {
        let mut n = [0.0; 3];
        let mut prev = self.verts[self.loops[last].v].co;
        let mut iter = first;
        loop {
            let curr = self.verts[self.loops[iter].v].co;
            n = add(n, newell_cross(prev, curr));
            prev = curr;
            if iter == last {
                break;
            }
            iter = self.loops[iter].next;
        }
        normalize(n)
    }

    fn loop_normal_accum(&self, l: LoopId, no: &mut V3) {
        let co = |id: LoopId| self.verts[self.loops[id].v].co;
        let vec1 = normalize(sub(co(l), co(self.loops[l].prev))).1;
        let vec2 = normalize(sub(co(self.loops[l].next), co(l))).1;
        let fac = (-dot(vec1, vec2)).clamp(-1.0, 1.0).acos();
        *no = add(*no, scale(self.faces[self.loops[l].f].no, fac));
    }
    fn vert_calc_normal_filtered(&self, v: VertId, hflag: Option<u8>) -> Option<V3> {
        let mut no = [0.0; 3];
        let mut count = 0;
        for l in self.loops_of_vert(v) {
            if hflag.is_none_or(|flag| self.faces[self.loops[l].f].head.hflag & flag != 0) {
                self.loop_normal_accum(l, &mut no);
                count += 1;
            }
        }
        if count > 0 {
            Some(normalize(no).1)
        } else {
            None
        }
    }
    /// `BM_vert_calc_normal_ex`: angle-weighted, flagged faces only.
    pub fn bm_vert_calc_normal_ex(&self, v: VertId, hflag: u8) -> Option<V3> {
        self.vert_calc_normal_filtered(v, Some(hflag))
    }
    /// `BM_vert_calc_normal`.
    pub fn bm_vert_calc_normal(&self, v: VertId) -> Option<V3> {
        self.vert_calc_normal_filtered(v, None)
    }
    /// `BM_vert_normal_update_all`.
    pub fn bm_vert_normal_update_all(&mut self, v: VertId) {
        let mut no = [0.0; 3];
        let mut count = 0;
        for l in self.loops_of_vert(v) {
            let f = self.loops[l].f;
            self.bm_face_normal_update(f);
            self.loop_normal_accum(l, &mut no);
            count += 1;
        }
        self.verts[v].no = if count > 0 { normalize(no).1 } else { [0.0; 3] };
    }
    /// `BM_vert_normal_update`.
    pub fn bm_vert_normal_update(&mut self, v: VertId) {
        if let Some(no) = self.bm_vert_calc_normal(v) {
            self.verts[v].no = no;
        }
    }
    /// `BM_edge_normals_update`.
    pub fn bm_edge_normals_update(&mut self, e: EdgeId) {
        let faces: Vec<FaceId> = self.radial_loops(e).iter().map(|&l| self.loops[l].f).collect();
        for f in faces {
            self.bm_face_normal_update(f);
        }
        let (v1, v2) = (self.edges[e].v1, self.edges[e].v2);
        self.bm_vert_normal_update(v1);
        self.bm_vert_normal_update(v2);
    }

    /// `BM_verts_calc_normal_from_cloud_ex`: farthest-point frame, refined
    /// by a Newell pass over angle-sorted verts. Returns
    /// (normal, center, tangent vert index).
    pub fn bm_verts_calc_normal_from_cloud_ex(&self, verts: &[VertId]) -> (V3, V3, usize) {
        let cos: Vec<V3> = verts.iter().map(|&v| self.verts[v].co).collect();
        let inv = 1.0 / cos.len() as f32;
        let center = cos.iter().fold([0.0; 3], |acc, &co| add(acc, scale(co, inv)));

        let mut co_a_index = 0;
        let mut dist_max = -1.0f32;
        for (i, &co) in cos.iter().enumerate() {
            let d = len_sq(sub(co, center));
            if d > dist_max {
                dist_max = d;
                co_a_index = i;
            }
        }
        let co_a = cos[co_a_index];
        let dir_a = normalize(sub(co_a, center)).1;

        let mut co_b = center;
        let mut dir_b = [0.0; 3];
        dist_max = -1.0;
        for (i, &co) in cos.iter().enumerate() {
            if i == co_a_index {
                continue;
            }
            let mut dir_test = sub(co, center);
            dir_test = sub(dir_test, scale(dir_a, dot(dir_test, dir_a)));
            let d = len_sq(dir_test);
            if d > dist_max {
                dist_max = d;
                co_b = co;
                dir_b = dir_test;
            }
        }

        if cos.len() <= 3 {
            return (normal_tri(center, co_a, co_b).1, center, co_a_index);
        }
        dir_b = normalize(dir_b).1;
        let mut co_a_opposite = co_a;
        let mut co_b_opposite = co_b;
        let (mut dot_a_min, mut dot_b_min) = (f32::MAX, f32::MAX);
        for &co in &cos {
            if co != co_a && dot(dir_a, co) < dot_a_min {
                dot_a_min = dot(dir_a, co);
                co_a_opposite = co;
            }
            if co != co_b && dot(dir_b, co) < dot_b_min {
                dot_b_min = dot(dir_b, co);
                co_b_opposite = co;
            }
        }
        let (quad_len, mut normal) = normal_quad(co_a, co_b, co_a_opposite, co_b_opposite);
        if quad_len != 0.0 {
            // Sort radially around the initial normal (descending angle so
            // the refined normal does not flip), then Newell-accumulate.
            let mut order: Vec<usize> = (0..cos.len()).collect();
            let angles: Vec<f32> = cos
                .iter()
                .map(|&co| {
                    let d = sub(co, center);
                    let angle = dot(cross(dir_a, d), normal).atan2(dot(dir_a, d));
                    if angle.is_finite() { angle } else { 0.0 }
                })
                .collect();
            order.sort_by(|&a, &b| angles[b].partial_cmp(&angles[a]).unwrap());
            let mut refine = [0.0; 3];
            let mut prev = cos[order[cos.len() - 1]];
            for &i in &order {
                refine = add(refine, newell_cross(prev, cos[i]));
                prev = cos[i];
            }
            let (refine_len, refine_n) = normalize(refine);
            if refine_len != 0.0 {
                // Recompute the tangent index against the refined normal.
                dist_max = -1.0;
                for (i, &co) in cos.iter().enumerate() {
                    let mut dir_test = sub(co, center);
                    dir_test = sub(dir_test, scale(refine_n, dot(dir_test, refine_n)));
                    let d = len_sq(dir_test);
                    if d > dist_max {
                        dist_max = d;
                        co_a_index = i;
                    }
                }
                normal = refine_n;
            }
        }
        (normal, center, co_a_index)
    }
    /// `BM_verts_calc_normal_from_cloud`.
    pub fn bm_verts_calc_normal_from_cloud(&self, verts: &[VertId]) -> V3 {
        self.bm_verts_calc_normal_from_cloud_ex(verts).0
    }

    /// `BM_face_normal_flip_ex`: reverse the loop cycle and negate the
    /// stored normal. Multires loop data is not modeled (see header).
    pub fn bm_face_normal_flip_ex(
        &mut self,
        f: FaceId,
        _cd_loop_mdisp_offset: i32,
        _use_loop_mdisp_flip: bool,
    ) {
        let loops = self.face_loops(f);
        let n = loops.len();
        // Keep loop 0 in place, reverse the rest: new order is
        // [0, n-1, n-2, ..., 1]; each loop keeps its vertex, its edge
        // becomes the edge to the following vertex in the new order.
        let order: Vec<LoopId> = std::iter::once(loops[0])
            .chain((1..n).rev().map(|i| loops[i]))
            .collect();
        for (i, &l) in order.iter().enumerate() {
            self.loops[l].next = order[(i + 1) % n];
            self.loops[l].prev = order[(i + n - 1) % n];
        }
        // Re-link radial cycles for the new boundary edges.
        for &l in &loops {
            if let Some(e) = self.loops[l].e {
                self.radial_remove(e, l);
            }
        }
        for (i, &l) in order.iter().enumerate() {
            let a = self.loops[l].v;
            let b = self.loops[order[(i + 1) % n]].v;
            let e = self.edge_exists(a, b).unwrap_or_else(|| self.add_edge(a, b));
            self.radial_append(e, l);
        }
        self.faces[f].no = scale(self.faces[f].no, -1.0);
    }
    /// `BM_face_normal_flip`.
    pub fn bm_face_normal_flip(&mut self, f: FaceId) {
        self.bm_face_normal_flip_ex(f, -1, true);
    }

    /// `BM_face_point_inside_test`: dominant-axis projection containment.
    pub fn bm_face_point_inside_test(&self, f: FaceId, co: V3) -> bool {
        let basis = axis_basis(self.faces[f].no, false);
        let pts: Vec<[f32; 2]> = self.face_cos(f).iter().map(|&c| project2(&basis, c)).collect();
        point_in_poly_2d(project2(&basis, co), &pts)
    }

    /// `BM_face_triangulate`: replace `f` by triangles; `f` keeps one of
    /// them (swap-with-last, as upstream). Returns (new faces, new edges,
    /// duplicate faces for caller de-duplication). `quad_method`/
    /// `ngon_method` use the `MOD_TRIANGULATE_*` values.
    pub fn bm_face_triangulate(
        &mut self,
        f: FaceId,
        quad_method: i32,
        ngon_method: i32,
        use_tag: bool,
    ) -> (Vec<FaceId>, Vec<EdgeId>, Vec<FaceId>) {
        let verts = self.face_verts(f);
        let n = verts.len();
        assert!(n > 3);
        let _ = ngon_method; // ear-clip for both; beautify omitted
        let (loops, tris) = if n == 4 {
            // Choose the diagonal; loops are rotated so tris are
            // (0,1,2),(0,2,3) over the rotated order.
            let cos = self.face_cos(f);
            let split_02 = match quad_method {
                1 => true,  // fixed: 0->2
                2 => false, // alternate: 1->3
                3 => len_sq(sub(cos[2], cos[0])) < len_sq(sub(cos[3], cos[1])),
                4 => len_sq(sub(cos[2], cos[0])) > len_sq(sub(cos[3], cos[1])),
                _ => {
                    // Beauty: avoid a diagonal outside a concave quad,
                    // else take the shorter diagonal.
                    let flip = quad_flip(&cos);
                    if flip & 1 != 0 {
                        false
                    } else if flip & 2 != 0 {
                        true
                    } else {
                        len_sq(sub(cos[2], cos[0])) <= len_sq(sub(cos[3], cos[1]))
                    }
                }
            };
            let face_loops = self.face_loops(f);
            let order: Vec<LoopId> = if split_02 {
                face_loops.clone()
            } else {
                vec![face_loops[1], face_loops[2], face_loops[3], face_loops[0]]
            };
            (order, vec![[0, 1, 2], [0, 2, 3]])
        } else {
            self.bm_face_calc_tessellation(f, false)
        };

        let last = tris.len() - 1;
        let mut faces_new = Vec::new();
        let mut edges_new = Vec::new();
        let mut faces_double = Vec::new();
        let mut last_created = f;
        for (i, tri) in tris.iter().enumerate() {
            let src_loops = [loops[tri[0] as usize], loops[tri[1] as usize], loops[tri[2] as usize]];
            let tri_verts: Vec<VertId> = src_loops.iter().map(|&l| self.loops[l].v).collect();
            let f_new = self.add_face(&tri_verts);
            self.faces[f_new].no = self.faces[f].no;
            self.faces[f_new].mat_nr = self.faces[f].mat_nr;
            self.faces[f_new].head.hflag = self.faces[f].head.hflag;
            // Copy loop UVs from the source loops.
            let new_loops = self.face_loops(f_new);
            for (dst, src) in new_loops.iter().zip(src_loops.iter()) {
                self.loops[*dst].uv = self.loops[*src].uv;
            }
            // Duplicate check: another triangle on the same first edge
            // with the same third vertex.
            let l_new = new_loops[0];
            for other in self.radial_loops(self.loops[l_new].e.unwrap()) {
                if other != l_new
                    && self.faces[self.loops[other].f].len == 3
                    && self.loops[self.loops[l_new].prev].v == self.loops[self.loops[other].prev].v
                    && self.loops[other].f != f
                {
                    faces_double.push(if i != last { f_new } else { f });
                    break;
                }
            }
            if i != last {
                if use_tag {
                    self.faces[f_new].head.hflag |= BM_ELEM_TAG;
                }
                faces_new.push(f_new);
            }
            {
                for &l in &new_loops {
                    let e = self.loops[l].e.unwrap();
                    if self.radial_loops(e).len() == 1 {
                        if use_tag {
                            self.edges[e].head.hflag |= BM_ELEM_TAG;
                        }
                        if !edges_new.contains(&e) {
                            edges_new.push(e);
                        }
                    }
                }
            }
            last_created = f_new;
        }
        // The original face must stay valid: swap it with the last
        // created triangle and kill that slot.
        self.face_swap_data(f, last_created);
        self.kill_face(last_created);
        self.elem_index_dirty |= 8; // BM_FACE
        (faces_new, edges_new, faces_double)
    }

    /// `BM_face_splits_check_legal`: `None` out splits that leave the face
    /// (concave-side), cross the boundary, or cross an earlier split.
    pub fn bm_face_splits_check_legal(&mut self, f: FaceId, splits: &mut [Option<[LoopId; 2]>]) {
        let loops = self.face_loops(f);
        // Mirrored projection, matching the winding convention the
        // upstream angle comparison below is written for.
        let basis = axis_basis(self.faces[f].no, true);
        let mut pts: Vec<[f32; 2]> =
            self.face_cos(f).iter().map(|&co| project2(&basis, co)).collect();
        if is_convex_2d(&pts) {
            return;
        }
        let center = [
            pts.iter().map(|p| p[0]).sum::<f32>() / pts.len() as f32,
            pts.iter().map(|p| p[1]).sum::<f32>() / pts.len() as f32,
        ];
        for (i, &l) in loops.iter().enumerate() {
            self.loops[l].head.index = i as i32;
            pts[i] = [pts[i][0] - center[0], pts[i][1] - center[1]];
        }
        self.elem_index_dirty |= 4; // BM_LOOP
        let idx = |mesh: &Mesh, l: LoopId| mesh.loops[l].head.index as usize;
        let edge_pts: Vec<[[f32; 2]; 2]> = splits
            .iter()
            .map(|s| match s {
                Some([a, b]) => [pts[idx(self, *a)], pts[idx(self, *b)]],
                None => [[0.0; 2]; 2],
            })
            .collect();

        for i in 0..splits.len() {
            let Some([la, lb]) = splits[i] else { continue };
            let pair = [pts[idx(self, la)], pts[idx(self, lb)]];
            if pair[0] == pair[1] {
                continue; // overlapping cut: always allowed
            }
            let dir = normalize2([pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]]);
            for side in 0..2 {
                let l_side = [la, lb][side];
                let co = pair[side];
                // Skip coincident neighbours (zero-length edges).
                let mut l_prev = self.loops[l_side].prev;
                let mut limit = loops.len() as i32 - 3;
                while pts[idx(self, l_prev)] == co && limit > 0 {
                    l_prev = self.loops[l_prev].prev;
                    limit -= 1;
                }
                let mut l_next = self.loops[l_side].next;
                limit = loops.len() as i32 - 3;
                while pts[idx(self, l_next)] == co && limit > 0 {
                    l_next = self.loops[l_next].next;
                    limit -= 1;
                }
                let dir_other = if side == 0 { dir } else { [-dir[0], -dir[1]] };
                let p_prev = pts[idx(self, l_prev)];
                let p_next = pts[idx(self, l_next)];
                let dir_prev = normalize2([p_prev[0] - co[0], p_prev[1] - co[1]]);
                let dir_next = normalize2([p_next[0] - co[0], p_next[1] - co[1]]);
                if angle_signed_v2v2_pos(dir_prev, dir_other)
                    > angle_signed_v2v2_pos(dir_prev, dir_next)
                {
                    splits[i] = None;
                    break;
                }
            }
        }
        let share_vert = |a: [[f32; 2]; 2], b: [[f32; 2]; 2]| {
            a[0] == b[0] || a[0] == b[1] || a[1] == b[0] || a[1] == b[1]
        };
        // Boundary crossing.
        for i in 0..pts.len() {
            let boundary = [pts[(i + pts.len() - 1) % pts.len()], pts[i]];
            for j in 0..splits.len() {
                if splits[j].is_some()
                    && !share_vert(boundary, edge_pts[j])
                    && seg_seg_cross_2d(boundary, edge_pts[j])
                {
                    splits[j] = None;
                }
            }
        }
        // Split/split crossing: first of a crossing set survives.
        for i in 0..splits.len() {
            if splits[i].is_none() {
                continue;
            }
            for j in (i + 1)..splits.len() {
                if splits[j].is_some()
                    && !share_vert(edge_pts[i], edge_pts[j])
                    && seg_seg_cross_2d(edge_pts[i], edge_pts[j])
                {
                    splits[i] = None;
                    break;
                }
            }
        }
    }

    /// `BM_face_splits_check_optimal`: keep only splits whose face is the
    /// most optimal (flattest) shared face for their vertex pair.
    pub fn bm_face_splits_check_optimal(&self, f: FaceId, splits: &mut [Option<[LoopId; 2]>]) {
        for split in splits.iter_mut() {
            if let Some([la, lb]) = *split {
                let (va, vb) = (self.loops[la].v, self.loops[lb].v);
                if self.vert_pair_share_face_by_angle(va, vb) != Some(f) {
                    *split = None;
                }
            }
        }
    }
    fn vert_pair_share_face_by_angle(&self, va: VertId, vb: VertId) -> Option<FaceId> {
        let mut best: Option<FaceId> = None;
        let mut best_dot = -1.0f32;
        let mut best_pair: Option<(LoopId, LoopId)> = None;
        for la in self.loops_of_vert(va) {
            let f = self.loops[la].f;
            let Some(lb) = self.face_loops(f).into_iter().find(|&l| self.loops[l].v == vb) else {
                continue;
            };
            if self.loops[la].next == lb || self.loops[la].prev == lb {
                continue; // adjacent: not a split
            }
            match best {
                None => {
                    best = Some(f);
                    best_pair = Some((la, lb));
                }
                Some(_) => {
                    if best_dot == -1.0 {
                        let (a, b) = best_pair.unwrap();
                        best_dot = self.split_dot(a, b);
                    }
                    let d = self.split_dot(la, lb);
                    if d > best_dot {
                        best_dot = d;
                        best = Some(f);
                        best_pair = Some((la, lb));
                    }
                }
            }
        }
        best
    }
    fn split_dot(&self, la: LoopId, lb: LoopId) -> f32 {
        let (la_len, na) = self.bm_face_calc_normal_subset(la, lb);
        let (lb_len, nb) = self.bm_face_calc_normal_subset(lb, la);
        if la_len != 0.0 && lb_len != 0.0 {
            dot(na, nb)
        } else {
            -1.0
        }
    }

    /// `BM_face_as_array_vert_tri`.
    pub fn bm_face_as_array_vert_tri(&self, f: FaceId) -> [VertId; 3] {
        debug_assert_eq!(self.faces[f].len, 3);
        let v = self.face_verts(f);
        [v[0], v[1], v[2]]
    }
    /// `BM_face_as_array_vert_quad`.
    pub fn bm_face_as_array_vert_quad(&self, f: FaceId) -> [VertId; 4] {
        debug_assert_eq!(self.faces[f].len, 4);
        let v = self.face_verts(f);
        [v[0], v[1], v[2], v[3]]
    }
    /// `BM_face_as_array_loop_tri`.
    pub fn bm_face_as_array_loop_tri(&self, f: FaceId) -> [LoopId; 3] {
        debug_assert_eq!(self.faces[f].len, 3);
        let l = self.face_loops(f);
        [l[0], l[1], l[2]]
    }
    /// `BM_face_as_array_loop_quad`.
    pub fn bm_face_as_array_loop_quad(&self, f: FaceId) -> [LoopId; 4] {
        debug_assert_eq!(self.faces[f].len, 4);
        let l = self.face_loops(f);
        [l[0], l[1], l[2], l[3]]
    }

    fn tri_unique_edge(&self, verts: [VertId; 3]) -> usize {
        // Edge most different from the other two, via projected separation
        // (upstream's sqrt-free form).
        let cos: Vec<V3> = verts.iter().map(|&v| self.verts[v].co).collect();
        let mut difs = [0.0f32; 3];
        for i_next in 0..3 {
            let i_curr = (i_next + 2) % 3;
            let i_prev = (i_next + 1) % 3;
            let proj_dir = sub(mid(cos[i_prev], cos[i_next]), cos[i_curr]);
            let project = |p: V3| {
                if len_sq(proj_dir) == 0.0 {
                    [0.0; 3]
                } else {
                    scale(proj_dir, dot(p, proj_dir) / len_sq(proj_dir))
                }
            };
            difs[i_next] = len_sq(sub(project(cos[i_prev]), project(cos[i_next])));
        }
        // axis_sort ascending: smallest difference first is the unique edge.
        let mut order = [0usize, 1, 2];
        order.sort_by(|&a, &b| difs[a].partial_cmp(&difs[b]).unwrap());
        order[0]
    }
    /// `BM_vert_tri_calc_tangent_from_edge`.
    pub fn bm_vert_tri_calc_tangent_from_edge(&self, verts: [VertId; 3]) -> V3 {
        let index = self.tri_unique_edge(verts);
        let a = self.verts[verts[index]].co;
        let b = self.verts[verts[(index + 1) % 3]].co;
        normalize(sub(a, b)).1
    }
    /// `BM_vert_tri_calc_tangent_pair_from_edge`.
    pub fn bm_vert_tri_calc_tangent_pair_from_edge(&self, verts: [VertId; 3]) -> (V3, V3) {
        let index = self.tri_unique_edge(verts);
        let (next, prev) = ((index + 1) % 3, (index + 2) % 3);
        let co = |i: usize| self.verts[verts[i]].co;
        let tangent_a = normalize(sub(co(index), co(next))).1;
        let vec_prev = sub(co(prev), co(index));
        let vec_next = sub(co(next), co(prev));
        let pick = if len_sq(cross(tangent_a, vec_next)) > len_sq(cross(tangent_a, vec_prev)) {
            vec_next
        } else {
            vec_prev
        };
        (tangent_a, normalize(pick).1)
    }
    /// `BM_vert_tri_calc_tangent_edge_pair`.
    pub fn bm_vert_tri_calc_tangent_edge_pair(&self, verts: [VertId; 3]) -> V3 {
        let index = self.tri_unique_edge(verts);
        let a = self.verts[verts[index]].co;
        let b = self.verts[verts[(index + 1) % 3]].co;
        let other = self.verts[verts[(index + 2) % 3]].co;
        normalize(sub(other, mid(a, b))).1
    }
}

/// Which quad diagonal lies outside: bit0 = 1->3 diagonal bad (concave at
/// a corner it would cut), bit1 = 0->2 bad. Approximation of
/// `is_quad_flip_v3` via signed volumes against the quad normal.
fn quad_flip(cos: &[V3]) -> u8 {
    let n = poly_normal(cos).1;
    let side = |a: V3, b: V3, p: V3| dot(cross(sub(b, a), sub(p, a)), n);
    let mut flip = 0;
    // Diagonal 0-2 is outside when 1 and 3 lie on the same side of it
    // relative to winding (both should be opposite for a convex quad).
    if side(cos[0], cos[2], cos[1]) * side(cos[0], cos[2], cos[3]) > 0.0 {
        flip |= 2;
    }
    if side(cos[1], cos[3], cos[0]) * side(cos[1], cos[3], cos[2]) > 0.0 {
        flip |= 1;
    }
    flip
}

fn normalize2(v: [f32; 2]) -> [f32; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if l == 0.0 { v } else { [v[0] / l, v[1] / l] }
}
fn is_convex_2d(pts: &[[f32; 2]]) -> bool {
    let n = pts.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let (a, b, c) = (pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        let cr = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if cr != 0.0 {
            if sign == 0.0 {
                sign = cr;
            } else if cr * sign < 0.0 {
                return false;
            }
        }
    }
    true
}
/// Proper segment crossing (upstream `ISECT_LINE_LINE_CROSS`).
fn seg_seg_cross_2d(a: [[f32; 2]; 2], b: [[f32; 2]; 2]) -> bool {
    let orient = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let (d1, d2) = (orient(b[0], b[1], a[0]), orient(b[0], b[1], a[1]));
    let (d3, d4) = (orient(a[0], a[1], b[0]), orient(a[0], a[1], b[1]));
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0))
        && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

/// `poly_rotate_plane` (declared in `bmesh_private.hh`, defined here):
/// rotate verts so the normal points along +Z.
pub fn poly_rotate_plane(normal: V3, verts: &mut [V3]) {
    let basis = axis_basis(normal, false);
    for vert in verts.iter_mut() {
        let p = project2(&basis, *vert);
        *vert = [p[0], p[1], 0.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> (Mesh, FaceId) {
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0], [0.0, 1.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f = mesh.add_face(&[0, 1, 2, 3]);
        mesh.bm_face_normal_update(f);
        (mesh, f)
    }

    #[test]
    fn area_perimeter_normal_center() {
        let (mesh, f) = quad_mesh();
        assert!((mesh.bm_face_calc_area(f) - 2.0).abs() < 1e-6);
        assert!((mesh.bm_face_calc_perimeter(f) - 6.0).abs() < 1e-6);
        let (_, no) = mesh.bm_face_calc_normal(f);
        assert!((no[2] - 1.0).abs() < 1e-6);
        assert_eq!(mesh.bm_face_calc_center_median(f), [1.0, 0.5, 0.0]);
        assert_eq!(mesh.bm_face_calc_center_bounds(f), [1.0, 0.5, 0.0]);
        let scaled = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert!((mesh.bm_face_calc_area_with_mat3(f, &scaled) - 4.0).abs() < 1e-6);
        assert!((mesh.bm_face_calc_perimeter_with_mat3(f, &scaled) - 10.0).abs() < 1e-6);
    }

    #[test]
    fn tessellation_and_point_in_face() {
        let (mesh, f) = quad_mesh();
        let (loops, tris) = mesh.bm_face_calc_tessellation(f, true);
        assert_eq!(loops.len(), 4);
        assert_eq!(tris, vec![[0, 1, 2], [0, 2, 3]]);
        let p = mesh.bm_face_calc_point_in_face(f);
        assert!(mesh.bm_face_point_inside_test(f, p));
        assert!(!mesh.bm_face_point_inside_test(f, [5.0, 5.0, 0.0]));
    }

    #[test]
    fn concave_ngon_tessellates_inside() {
        // Arrow/chevron pentagon, area = 3 (2x2 square minus notch triangle 1).
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0],
                   [1.0, 1.0, 0.0], [0.0, 2.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f = mesh.add_face(&[0, 1, 2, 3, 4]);
        mesh.bm_face_normal_update(f);
        assert!((mesh.bm_face_calc_area(f) - 3.0).abs() < 1e-6);
        let (_, tris) = mesh.bm_face_calc_tessellation(f, false);
        assert_eq!(tris.len(), 3);
        let p = mesh.bm_face_calc_point_in_face(f);
        assert!(mesh.bm_face_point_inside_test(f, p));
        assert!(!mesh.bm_face_point_inside_test(f, [1.0, 1.8, 0.0]));
    }

    #[test]
    fn tangents_are_unit_and_in_plane() {
        let (mesh, f) = quad_mesh();
        for t in [mesh.bm_face_calc_tangent_from_edge(f),
                  mesh.bm_face_calc_tangent_from_edge_pair(f),
                  mesh.bm_face_calc_tangent_from_edge_diagonal(f),
                  mesh.bm_face_calc_tangent_from_vert_diagonal(f),
                  mesh.bm_face_calc_tangent_auto(f)] {
            assert!((len(t) - 1.0).abs() < 1e-6);
            assert!(t[2].abs() < 1e-6);
        }
        let (a, b) = mesh.bm_face_calc_tangent_pair_auto(f);
        assert!((len(a) - 1.0).abs() < 1e-6 && (len(b) - 1.0).abs() < 1e-6);
        // Longest edges run along X.
        assert!(mesh.bm_face_calc_tangent_from_edge(f)[0].abs() > 0.99);
    }

    #[test]
    fn uv_area_signed() {
        let (mut mesh, f) = quad_mesh();
        for (i, l) in mesh.face_loops(f).into_iter().enumerate() {
            mesh.loops[l].uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][i];
        }
        assert!((mesh.bm_face_calc_area_uv(f, 0) - 1.0).abs() < 1e-6);
        assert!(mesh.bm_face_calc_area_uv_signed(f, 0) != 0.0);
    }

    #[test]
    fn vert_normal_and_flip() {
        let (mut mesh, f) = quad_mesh();
        mesh.bm_vert_normal_update_all(0);
        assert!((mesh.verts[0].no[2] - 1.0).abs() < 1e-6);
        mesh.bm_face_normal_flip(f);
        assert!((mesh.faces[f].no[2] + 1.0).abs() < 1e-6);
        let (_, no) = mesh.bm_face_calc_normal(f);
        assert!((no[2] + 1.0).abs() < 1e-6);
        // Winding reversed but same vertex set.
        let mut verts = mesh.face_verts(f);
        verts.sort_unstable();
        assert_eq!(verts, vec![0, 1, 2, 3]);
    }

    #[test]
    fn triangulate_quad_and_ngon() {
        let (mut mesh, f) = quad_mesh();
        let (new_faces, _edges, doubles) = mesh.bm_face_triangulate(f, 1, 1, false);
        assert_eq!(new_faces.len(), 1);
        assert!(doubles.is_empty());
        assert_eq!(mesh.faces[f].len, 3);
        let total: f32 = std::iter::once(f)
            .chain(new_faces.iter().copied())
            .map(|face| mesh.bm_face_calc_area(face))
            .sum();
        assert!((total - 2.0).abs() < 1e-6);

        let mut mesh = Mesh::default();
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.0;
            mesh.add_vert([a.cos(), a.sin(), 0.0]);
        }
        let f = mesh.add_face(&[0, 1, 2, 3, 4, 5]);
        mesh.bm_face_normal_update(f);
        let area = mesh.bm_face_calc_area(f);
        let (new_faces, _, _) = mesh.bm_face_triangulate(f, 0, 1, true);
        assert_eq!(new_faces.len(), 3);
        let total: f32 = std::iter::once(f)
            .chain(new_faces.iter().copied())
            .map(|face| mesh.bm_face_calc_area(face))
            .sum();
        assert!((total - area).abs() < 1e-5);
    }

    #[test]
    fn cloud_normal_flat_square() {
        let (mesh, _f) = quad_mesh();
        let (no, center, _tangent) = mesh.bm_verts_calc_normal_from_cloud_ex(&[0, 1, 2, 3]);
        assert!(no[2].abs() > 0.99);
        assert_eq!(center, [1.0, 0.5, 0.0]);
    }

    #[test]
    fn splits_legal_rejects_outside_cut() {
        // Chevron: split 2->4 passes through the notch (outside), 0->2 is legal.
        let mut mesh = Mesh::default();
        for co in [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0],
                   [1.0, 1.0, 0.0], [0.0, 2.0, 0.0]] {
            mesh.add_vert(co);
        }
        let f = mesh.add_face(&[0, 1, 2, 3, 4]);
        mesh.bm_face_normal_update(f);
        let loops = mesh.face_loops(f);
        let mut splits = vec![Some([loops[2], loops[4]]), Some([loops[0], loops[2]])];
        mesh.bm_face_splits_check_legal(f, &mut splits);
        assert_eq!(splits[0], None);
        assert!(splits[1].is_some());
    }
}
