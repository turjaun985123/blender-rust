//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_decimate_collapse.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Quadric-error edge-collapse decimation: per-vertex quadrics from
//! face planes (plus weighted boundary planes), cheapest edge first
//! from a heap, with degenerate-topology and face-flip guards,
//! topology-cost fallback on flat areas, optional vertex weights,
//! mirror symmetry, and temporary triangulation of quads/n-gons with
//! re-joining afterwards when triangles are not wanted.
//! Omissions: triangulation is a fan, not beauty polyfill; symmetry
//! matching is brute force instead of a KD-tree; loop custom data is
//! limited to UV blending at the kept vertex (vertex/edge data are
//! interpolated); heap is lazy (stale entries skipped).

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_decimate_collapse.cc";
pub const ORIGINAL_LINES: u32 = 1541;
pub const STATUS: &str = "written-partial";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

const BOUNDARY_PRESERVE_WEIGHT: f64 = 100.0;
const OPTIMIZE_EPS: f64 = 1e-8;
const TOPOLOGY_FALLBACK_EPS: f32 = 1e-12;
const COST_INVALID: f32 = f32::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CdUseFlag(pub u32);
impl CdUseFlag {
    pub const VERT: Self = Self(1 << 0);
    pub const EDGE: Self = Self(1 << 1);
    pub const LOOP: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOrAssign for CdUseFlag {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub co: [f32; 3],
    pub no: [f32; 3],
    /// Interpolatable custom data.
    pub data: Vec<f32>,
    pub alive: bool,
}
impl Default for Vert {
    fn default() -> Self {
        Self { co: [0.0; 3], no: [0.0; 3], data: Vec::new(), alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub v: [usize; 2],
    pub data: Vec<f32>,
    pub alive: bool,
}
impl Default for Edge {
    fn default() -> Self {
        Self { v: [0, 0], data: Vec::new(), alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub loop_uvs: Option<Vec<[f32; 2]>>,
    /// Original face this triangle came from, when triangulated.
    pub tri_origin: Option<usize>,
    pub alive: bool,
}
impl Default for Face {
    fn default() -> Self {
        Self { verts: Vec::new(), loop_uvs: None, tri_origin: None, alive: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

// --- vectors --------------------------------------------------------------

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len_sq(a: [f32; 3]) -> f32 {
    dot(a, a)
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = len_sq(a).sqrt();
    if l > 0.0 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0; 3]
    }
}

// --- quadric --------------------------------------------------------------

/// Error quadric `x^T A x + 2 b^T x + c` (A symmetric).
#[derive(Clone, Copy, Default)]
struct Quadric {
    a: [[f64; 3]; 3],
    b: [f64; 3],
    c: f64,
}

impl Quadric {
    fn from_plane(plane: [f64; 4]) -> Self {
        let n = [plane[0], plane[1], plane[2]];
        let d = plane[3];
        let mut q = Quadric::default();
        for i in 0..3 {
            for j in 0..3 {
                q.a[i][j] = n[i] * n[j];
            }
            q.b[i] = d * n[i];
        }
        q.c = d * d;
        q
    }
    fn add(&mut self, other: &Quadric) {
        for i in 0..3 {
            for j in 0..3 {
                self.a[i][j] += other.a[i][j];
            }
            self.b[i] += other.b[i];
        }
        self.c += other.c;
    }
    fn mul(&mut self, s: f64) {
        for i in 0..3 {
            for j in 0..3 {
                self.a[i][j] *= s;
            }
            self.b[i] *= s;
        }
        self.c *= s;
    }
    fn evaluate(&self, x: [f64; 3]) -> f64 {
        let mut result = self.c;
        for i in 0..3 {
            result += 2.0 * self.b[i] * x[i];
            for j in 0..3 {
                result += x[i] * self.a[i][j] * x[j];
            }
        }
        result
    }
    /// Minimizer of the quadric, when A is well-conditioned enough.
    fn optimize(&self, eps: f64) -> Option<[f64; 3]> {
        // Solve A x = -b by Gaussian elimination with pivoting.
        let mut m = [
            [self.a[0][0], self.a[0][1], self.a[0][2], -self.b[0]],
            [self.a[1][0], self.a[1][1], self.a[1][2], -self.b[1]],
            [self.a[2][0], self.a[2][1], self.a[2][2], -self.b[2]],
        ];
        let scale = m.iter().flatten().take(9).fold(0.0f64, |s, &x| s.max(x.abs()));
        if scale == 0.0 {
            return None;
        }
        for col in 0..3 {
            let pivot = (col..3)
                .max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))
                .unwrap();
            if m[pivot][col].abs() <= eps * scale {
                return None;
            }
            m.swap(col, pivot);
            for row in col + 1..3 {
                let f = m[row][col] / m[col][col];
                for k in col..4 {
                    m[row][k] -= f * m[col][k];
                }
            }
        }
        let mut x = [0.0; 3];
        for i in (0..3).rev() {
            let mut sum = m[i][3];
            for j in i + 1..3 {
                sum -= m[i][j] * x[j];
            }
            x[i] = sum / m[i][i];
        }
        Some(x)
    }
}

// --- lazy cost heap -------------------------------------------------------

#[derive(PartialEq)]
struct HeapItem {
    cost: f32,
    elem: usize,
    version: u64,
}
impl Eq for HeapItem {}
impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.total_cmp(&self.cost)
    }
}

struct CostHeap {
    heap: BinaryHeap<HeapItem>,
    cost: Vec<Option<f32>>,
    version: Vec<u64>,
}

impl CostHeap {
    fn new(count: usize) -> Self {
        Self {
            heap: BinaryHeap::new(),
            cost: vec![None; count],
            version: vec![0; count],
        }
    }
    fn insert_or_update(&mut self, elem: usize, cost: f32) {
        self.version[elem] += 1;
        self.cost[elem] = Some(cost);
        self.heap.push(HeapItem { cost, elem, version: self.version[elem] });
    }
    fn remove(&mut self, elem: usize) {
        self.cost[elem] = None;
        self.version[elem] += 1;
    }
    fn contains(&self, elem: usize) -> bool {
        self.cost[elem].is_some()
    }
    fn top_cost(&mut self) -> Option<f32> {
        self.peek().map(|(_, c)| c)
    }
    fn peek(&mut self) -> Option<(usize, f32)> {
        while let Some(item) = self.heap.peek() {
            if self.cost[item.elem] == Some(item.cost)
                && self.version[item.elem] == item.version
            {
                return Some((item.elem, item.cost));
            }
            self.heap.pop();
        }
        None
    }
    fn pop_min(&mut self) -> Option<usize> {
        let (elem, _) = self.peek()?;
        self.heap.pop();
        self.cost[elem] = None;
        Some(elem)
    }
}

impl Mesh {
    fn edge_faces(&self, e: usize) -> Vec<usize> {
        let [a, b] = self.edges[e].v;
        self.faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.alive && {
                    let n = f.verts.len();
                    (0..n).any(|i| {
                        let (x, y) = (f.verts[i], f.verts[(i + 1) % n]);
                        (x == a && y == b) || (x == b && y == a)
                    })
                }
            })
            .map(|(fi, _)| fi)
            .collect()
    }

    fn vert_edges(&self, v: usize) -> Vec<usize> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && e.v.contains(&v))
            .map(|(ei, _)| ei)
            .collect()
    }

    fn other_vert(&self, e: usize, v: usize) -> usize {
        if self.edges[e].v[0] == v {
            self.edges[e].v[1]
        } else {
            self.edges[e].v[0]
        }
    }

    fn edge_exists(&self, a: usize, b: usize) -> Option<usize> {
        self.edges
            .iter()
            .enumerate()
            .find(|(_, e)| e.alive && (e.v == [a, b] || e.v == [b, a]))
            .map(|(ei, _)| ei)
    }

    pub fn alive_faces(&self) -> usize {
        self.faces.iter().filter(|f| f.alive).count()
    }

    fn face_normal(&self, f: usize) -> [f32; 3] {
        let face = &self.faces[f];
        let n = face.verts.len();
        let mut no = [0.0; 3];
        for i in 0..n {
            let a = self.verts[face.verts[i]].co;
            let b = self.verts[face.verts[(i + 1) % n]].co;
            no[0] += (a[1] - b[1]) * (a[2] + b[2]);
            no[1] += (a[2] - b[2]) * (a[0] + b[0]);
            no[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        normalize(no)
    }

    fn face_center_median(&self, f: usize) -> [f32; 3] {
        let face = &self.faces[f];
        let mut cent = [0.0; 3];
        for &v in &face.verts {
            for i in 0..3 {
                cent[i] += self.verts[v].co[i];
            }
        }
        let n = face.verts.len() as f32;
        [cent[0] / n, cent[1] / n, cent[2] / n]
    }

    fn build_quadrics(&self) -> Vec<Quadric> {
        let mut quadrics = vec![Quadric::default(); self.verts.len()];
        for fi in 0..self.faces.len() {
            if !self.faces[fi].alive {
                continue;
            }
            let no = self.face_normal(fi);
            let center = self.face_center_median(fi);
            let plane = [
                no[0] as f64,
                no[1] as f64,
                no[2] as f64,
                -(no[0] as f64 * center[0] as f64
                    + no[1] as f64 * center[1] as f64
                    + no[2] as f64 * center[2] as f64),
            ];
            let q = Quadric::from_plane(plane);
            for &v in &self.faces[fi].verts {
                quadrics[v].add(&q);
            }
        }
        // Boundary preservation planes.
        for e in 0..self.edges.len() {
            if !self.edges[e].alive {
                continue;
            }
            let faces = self.edge_faces(e);
            if faces.len() != 1 {
                continue;
            }
            let [v1, v2] = self.edges[e].v;
            let edge_vec = sub(self.verts[v2].co, self.verts[v1].co);
            let edge_plane = cross(edge_vec, self.face_normal(faces[0]));
            let n = normalize(edge_plane);
            if len_sq(edge_plane).sqrt() <= f32::EPSILON {
                continue;
            }
            let center = [
                (self.verts[v1].co[0] + self.verts[v2].co[0]) / 2.0,
                (self.verts[v1].co[1] + self.verts[v2].co[1]) / 2.0,
                (self.verts[v1].co[2] + self.verts[v2].co[2]) / 2.0,
            ];
            let plane = [
                n[0] as f64,
                n[1] as f64,
                n[2] as f64,
                -(n[0] as f64 * center[0] as f64
                    + n[1] as f64 * center[1] as f64
                    + n[2] as f64 * center[2] as f64),
            ];
            let mut q = Quadric::from_plane(plane);
            q.mul(BOUNDARY_PRESERVE_WEIGHT);
            quadrics[v1].add(&q);
            quadrics[v2].add(&q);
        }
        quadrics
    }

    fn calc_target_co(&self, e: usize, quadrics: &[Quadric]) -> [f64; 3] {
        let [v1, v2] = self.edges[e].v;
        let mut q = quadrics[v1];
        q.add(&quadrics[v2]);
        if let Some(co) = q.optimize(OPTIMIZE_EPS) {
            return co;
        }
        [
            0.5 * (self.verts[v1].co[0] as f64 + self.verts[v2].co[0] as f64),
            0.5 * (self.verts[v1].co[1] as f64 + self.verts[v2].co[1] as f64),
            0.5 * (self.verts[v1].co[2] as f64 + self.verts[v2].co[2] as f64),
        ]
    }

    /// Would moving the collapsed vertex to `optimize_co` flip a
    /// neighbouring face?
    fn collapse_is_degenerate_flip(&self, e: usize, optimize_co: [f32; 3]) -> bool {
        for &v in &self.edges[e].v {
            for face in self.faces.iter() {
                if !face.alive {
                    continue;
                }
                let n = face.verts.len();
                let Some(ci) = face.verts.iter().position(|&x| x == v) else {
                    continue;
                };
                // Skip faces using the collapsing edge itself.
                let prev = face.verts[(ci + n - 1) % n];
                let next = face.verts[(ci + 1) % n];
                if self.edges[e].v.contains(&prev) || self.edges[e].v.contains(&next) {
                    if prev == self.other_vert(e, v) || next == self.other_vert(e, v) {
                        continue;
                    }
                }
                let co_prev = self.verts[prev].co;
                let co_next = self.verts[next].co;
                let vec_other = sub(co_prev, co_next);
                let cross_exist = cross(vec_other, sub(co_prev, self.verts[v].co));
                let cross_optim = cross(vec_other, sub(co_prev, optimize_co));
                if dot(cross_exist, cross_optim)
                    <= (len_sq(cross_exist) + len_sq(cross_optim)) * 0.01
                {
                    return true;
                }
            }
        }
        false
    }

    /// Link condition: collapsing must not create duplicate edges or
    /// faces, and all incident edges must be manifold or boundary.
    fn collapse_is_degenerate_topology(&self, e: usize) -> bool {
        let [v1, v2] = self.edges[e].v;
        for v in [v1, v2] {
            for ei in self.vert_edges(v) {
                let count = self.edge_faces(ei).len();
                if count == 0 || count > 2 {
                    return true;
                }
            }
        }
        let neighbours = |v: usize| -> Vec<usize> {
            self.vert_edges(v)
                .iter()
                .map(|&ei| self.other_vert(ei, v))
                .collect()
        };
        let (n1, n2) = (neighbours(v1), neighbours(v2));
        // Apex vertices of faces on `e` may be shared; others may not.
        let apexes: Vec<usize> = self
            .edge_faces(e)
            .iter()
            .flat_map(|&fi| self.faces[fi].verts.iter().copied())
            .filter(|&v| v != v1 && v != v2)
            .collect();
        n1.iter()
            .any(|v| *v != v2 && n2.contains(v) && !apexes.contains(v))
    }

    fn topology_cost(&self, e: usize, squared: bool) -> f32 {
        let [v1, v2] = self.edges[e].v;
        let d = sub(self.verts[v1].co, self.verts[v2].co);
        let denom = if squared {
            (-len_sq(d)).min(-f32::EPSILON)
        } else {
            (-len_sq(d).sqrt()).min(-f32::EPSILON)
        };
        dot(self.verts[v1].no, self.verts[v2].no).abs() / denom
    }

    fn build_edge_cost_single(
        &self,
        e: usize,
        quadrics: &[Quadric],
        vweights: Option<&[f32]>,
        vweight_factor: f32,
        heap: &mut CostHeap,
    ) {
        let [v1, v2] = self.edges[e].v;
        let clear = |heap: &mut CostHeap| heap.remove(e);
        if let Some(w) = vweights {
            if w[v1] == 0.0 || w[v2] == 0.0 {
                clear(heap);
                return;
            }
        }
        // Only collapse edges on triangles (boundary: one triangle,
        // manifold: two).
        let faces = self.edge_faces(e);
        let ok = match faces.len() {
            1 => self.faces[faces[0]].verts.len() == 3,
            2 => faces.iter().all(|&f| self.faces[f].verts.len() == 3),
            _ => false,
        };
        if !ok {
            clear(heap);
            return;
        }
        let optimize_co = self.calc_target_co(e, quadrics);
        let mut cost =
            (quadrics[v1].evaluate(optimize_co) + quadrics[v2].evaluate(optimize_co))
                as f32;
        cost = cost.abs();
        if cost < TOPOLOGY_FALLBACK_EPS {
            // Flat area: topology cost keeps the result even. Kept
            // below zero so these collapse before quadric-cost edges.
            match vweights {
                None => cost = self.topology_cost(e, true) - cost,
                Some(w) => {
                    let e_weight = w[v1] + w[v2];
                    cost = self.topology_cost(e, false) - cost;
                    if e_weight != 0.0 {
                        cost *= 1.0 + e_weight * vweight_factor;
                    }
                    debug_assert!(cost <= 0.0);
                }
            }
        } else if let Some(w) = vweights {
            let e_weight = 2.0 - (w[v1] + w[v2]);
            if e_weight != 0.0 {
                let length = len_sq(sub(self.verts[v1].co, self.verts[v2].co)).sqrt();
                cost += length * (e_weight * vweight_factor);
            }
        }
        heap.insert_or_update(e, cost);
    }

    /// Mirror map: edge index -> mirrored edge index (or -1), matched
    /// by flipped endpoints within `limit`.
    fn edge_symmetry_map(&self, axis: usize, limit: f32) -> Vec<i32> {
        let limit_sq = limit * limit;
        let mut map = vec![-1i32; self.edges.len()];
        let flip = |co: [f32; 3]| {
            let mut co = co;
            co[axis] = -co[axis];
            co
        };
        for i in 0..self.edges.len() {
            if !self.edges[i].alive || map[i] != -1 {
                continue;
            }
            let e = self.edges[i].v;
            let (f1, f2) = (flip(self.verts[e[0]].co), flip(self.verts[e[1]].co));
            let dir = sub(f2, f1);
            let mut found = -1i32;
            for j in 0..self.edges.len() {
                if !self.edges[j].alive {
                    continue;
                }
                let o = self.edges[j].v;
                let (o1, o2) = (self.verts[o[0]].co, self.verts[o[1]].co);
                let other_dir = sub(o2, o1);
                let matches = if dot(other_dir, dir) > 0.0 {
                    len_sq(sub(f1, o1)) <= limit_sq && len_sq(sub(f2, o2)) <= limit_sq
                } else {
                    len_sq(sub(f1, o2)) <= limit_sq && len_sq(sub(f2, o1)) <= limit_sq
                };
                if matches && (found == -1 || (j as i32) < found) {
                    found = j as i32;
                }
            }
            if found != -1 {
                map[i] = found;
                map[found as usize] = i as i32;
            }
        }
        map
    }

    /// Fan-triangulate faces with >3 sides, tagging pieces with the
    /// original face index. Returns true if anything was cut.
    fn triangulate_begin(&mut self) -> bool {
        let mut has_cut = false;
        let face_count = self.faces.len();
        for fi in 0..face_count {
            if !self.faces[fi].alive || self.faces[fi].verts.len() <= 3 {
                continue;
            }
            has_cut = true;
            let face = self.faces[fi].clone();
            let n = face.verts.len();
            // Fan from vertex 0; new diagonal edges are added.
            for k in 1..n - 1 {
                let tri = vec![face.verts[0], face.verts[k], face.verts[k + 1]];
                let uvs = face.loop_uvs.as_ref().map(|uvs| {
                    vec![uvs[0], uvs[k], uvs[k + 1]]
                });
                if k == 1 {
                    self.faces[fi].verts = tri;
                    self.faces[fi].loop_uvs = uvs;
                    self.faces[fi].tri_origin = Some(fi);
                } else {
                    self.faces.push(Face {
                        verts: tri,
                        loop_uvs: uvs,
                        tri_origin: Some(fi),
                        alive: true,
                    });
                }
                let (a, b) = (face.verts[0], face.verts[k + 1]);
                if k + 1 < n - 1 && self.edge_exists(a, b).is_none() {
                    self.edges.push(Edge { v: [a, b], ..Default::default() });
                }
            }
        }
        has_cut
    }

    /// Re-join triangle pairs that came from the same original face,
    /// where the shared edge survived and the quad is convex.
    fn triangulate_end(&mut self) {
        let mut to_join: Vec<usize> = Vec::new();
        for e in 0..self.edges.len() {
            if !self.edges[e].alive {
                continue;
            }
            let faces = self.edge_faces(e);
            if faces.len() != 2 {
                continue;
            }
            let (fa, fb) = (faces[0], faces[1]);
            let origin = self.faces[fa].tri_origin;
            if origin.is_none() || origin != self.faces[fb].tri_origin {
                continue;
            }
            if self.faces[fa].verts.len() == 3 && self.faces[fb].verts.len() == 3 {
                // Convexity of the resulting quad.
                let [a, b] = self.edges[e].v;
                let apex = |f: usize| {
                    *self.faces[f]
                        .verts
                        .iter()
                        .find(|&&v| v != a && v != b)
                        .unwrap()
                };
                let quad = [a, apex(fa), b, apex(fb)];
                if quad.iter().collect::<std::collections::HashSet<_>>().len() < 4 {
                    continue;
                }
                let co: Vec<[f32; 3]> =
                    quad.iter().map(|&v| self.verts[v].co).collect();
                let signs: Vec<f32> = (0..4)
                    .map(|i| {
                        let d1 = sub(co[(i + 1) % 4], co[i]);
                        let d2 = sub(co[(i + 2) % 4], co[(i + 1) % 4]);
                        dot(cross(d1, d2), self.face_normal(fa))
                    })
                    .collect();
                if signs.iter().any(|&s| s < 0.0) && signs.iter().any(|&s| s > 0.0) {
                    continue; // concave
                }
            }
            to_join.push(e);
        }
        for e in to_join {
            if !self.edges[e].alive {
                continue;
            }
            let faces = self.edge_faces(e);
            if faces.len() != 2 {
                continue;
            }
            let [a, b] = self.edges[e].v;
            let rotate = |face: &Face, first: usize, second: usize| {
                let n = face.verts.len();
                let pos = (0..n)
                    .find(|&i| face.verts[i] == first && face.verts[(i + 1) % n] == second)?;
                Some((0..n).map(|k| face.verts[(pos + k) % n]).collect::<Vec<_>>())
            };
            let (Some(fa), Some(fb)) = (
                rotate(&self.faces[faces[0]], a, b),
                rotate(&self.faces[faces[1]], b, a),
            ) else {
                continue;
            };
            let mut verts = vec![a];
            verts.extend_from_slice(&fb[2..]);
            verts.push(b);
            verts.extend_from_slice(&fa[2..]);
            let mut sorted = verts.clone();
            sorted.sort_unstable();
            sorted.dedup();
            if sorted.len() != verts.len() {
                // Joining would duplicate a face/vertex: drop the
                // joined face instead (upstream kills it too).
                self.faces[faces[0]].alive = false;
                self.faces[faces[1]].alive = false;
                self.edges[e].alive = false;
                continue;
            }
            self.faces[faces[0]].verts = verts;
            self.faces[faces[0]].loop_uvs = None;
            self.faces[faces[1]].alive = false;
            self.edges[e].alive = false;
        }
    }

    /// Collapse edge `e`, removing `v_clear` into the other vertex.
    /// Returns the other edges removed (apex edges on the clear side).
    fn edge_collapse(
        &mut self,
        e: usize,
        v_clear: usize,
        symmetry_map: Option<&mut [i32]>,
        cd_flag: CdUseFlag,
        cd_fac: f32,
    ) -> Option<Vec<usize>> {
        let faces = self.edge_faces(e);
        if faces.is_empty() || faces.len() > 2 {
            return None;
        }
        if faces.iter().any(|&f| self.faces[f].verts.len() != 3) {
            return None;
        }
        let v_other = self.other_vert(e, v_clear);
        let apexes: Vec<usize> = faces
            .iter()
            .map(|&f| {
                *self.faces[f]
                    .verts
                    .iter()
                    .find(|&&v| v != v_clear && v != v_other)
                    .unwrap()
            })
            .collect();
        // Duplicate apex edges would result.
        if apexes.len() == 2 && apexes[0] == apexes[1] {
            return None;
        }
        let clear_other: Vec<usize> = apexes
            .iter()
            .filter_map(|&apex| self.edge_exists(v_clear, apex))
            .collect();

        if cd_flag.contains(CdUseFlag::VERT) {
            let (a, b) = (self.verts[v_clear].data.clone(), self.verts[v_other].data.clone());
            for (i, slot) in self.verts[v_other].data.iter_mut().enumerate() {
                if let (Some(&x), Some(&y)) = (a.get(i), b.get(i)) {
                    *slot = x + (y - x) * cd_fac;
                }
            }
        }
        if cd_flag.contains(CdUseFlag::EDGE) {
            for &apex in &apexes {
                if let (Some(e_clear), Some(e_keep)) = (
                    self.edge_exists(v_clear, apex),
                    self.edge_exists(v_other, apex),
                ) {
                    let (a, b) =
                        (self.edges[e_clear].data.clone(), self.edges[e_keep].data.clone());
                    for (i, slot) in self.edges[e_keep].data.iter_mut().enumerate() {
                        if let (Some(&x), Some(&y)) = (a.get(i), b.get(i)) {
                            *slot = x + (y - x) * cd_fac;
                        }
                    }
                }
            }
        }
        if cd_flag.contains(CdUseFlag::LOOP) {
            // Blend UVs at the kept vertex towards the clear
            // vertex's UVs in shared faces.
            for &fi in &faces {
                let face = &mut self.faces[fi];
                if let Some(uvs) = &mut face.loop_uvs {
                    let clear_uv = face
                        .verts
                        .iter()
                        .position(|&v| v == v_clear)
                        .map(|i| uvs[i]);
                    if let (Some(clear_uv), Some(pos)) = (
                        clear_uv,
                        face.verts.iter().position(|&v| v == v_other),
                    ) {
                        uvs[pos] = [
                            clear_uv[0] + (uvs[pos][0] - clear_uv[0]) * cd_fac,
                            clear_uv[1] + (uvs[pos][1] - clear_uv[1]) * cd_fac,
                        ];
                    }
                }
            }
        }

        // Kill the collapsing faces and edge; splice v_clear into
        // v_other everywhere else.
        for &fi in &faces {
            self.faces[fi].alive = false;
        }
        self.edges[e].alive = false;
        for face in &mut self.faces {
            if face.alive {
                for v in &mut face.verts {
                    if *v == v_clear {
                        *v = v_other;
                    }
                }
            }
        }
        for edge in &mut self.edges {
            if edge.alive && edge.v.contains(&v_clear) {
                // Apex edges duplicate kept edges; others re-end.
                let other = if edge.v[0] == v_clear { edge.v[1] } else { edge.v[0] };
                if apexes.contains(&other) || other == v_other {
                    edge.alive = false;
                } else if edge.v[0] == v_clear {
                    edge.v[0] = v_other;
                } else {
                    edge.v[1] = v_other;
                }
            }
        }
        self.verts[v_clear].alive = false;

        if let Some(map) = symmetry_map {
            for (i, &apex) in apexes.iter().enumerate() {
                let cleared = clear_other[i];
                if map[cleared] != -1 {
                    if let Some(keep) = self.edge_exists(v_other, apex) {
                        map[map[cleared] as usize] = keep as i32;
                    }
                }
            }
        }
        Some(clear_other)
    }

    /// Collapse with guards, quadric/weight/normal updates and heap
    /// refresh of the neighbourhood. `optimize_co` is precomputed
    /// (and guards pre-checked) when `optimize_co_calc` is false,
    /// as in the symmetry path.
    #[allow(clippy::too_many_arguments)]
    fn decim_edge_collapse(
        &mut self,
        e: usize,
        quadrics: &mut [Quadric],
        vweights: Option<&mut [f32]>,
        vweight_factor: f32,
        heap: &mut CostHeap,
        symmetry_map: Option<&mut [i32]>,
        cd_flag: CdUseFlag,
        optimize_co: &mut [f32; 3],
        optimize_co_calc: bool,
    ) -> bool {
        let v_other = self.edges[e].v[0];
        let v_clear = self.edges[e].v[1];
        let v_clear_no = self.verts[v_clear].no;

        if optimize_co_calc {
            if self.collapse_is_degenerate_topology(e) {
                heap.insert_or_update(e, COST_INVALID);
                return false;
            }
            let co = self.calc_target_co(e, quadrics);
            *optimize_co = [co[0] as f32, co[1] as f32, co[2] as f32];
            if self.collapse_is_degenerate_flip(e, *optimize_co) {
                heap.insert_or_update(e, COST_INVALID);
                return false;
            }
        }

        let cd_fac = {
            let (a, b) = (self.verts[v_other].co, self.verts[v_clear].co);
            if len_sq(sub(a, b)) > f32::EPSILON * f32::EPSILON {
                let d = sub(b, a);
                dot(sub(*optimize_co, a), d) / len_sq(d)
            } else {
                0.5
            }
        };

        let Some(clear_other) =
            self.edge_collapse(e, v_clear, symmetry_map, cd_flag, cd_fac)
        else {
            heap.insert_or_update(e, COST_INVALID);
            return false;
        };

        if let Some(w) = vweights.as_deref_mut() {
            w[v_other] = (w[v_other] + (w[v_clear] - w[v_other]) * cd_fac).clamp(0.0, 1.0);
        }
        self.verts[v_other].co = *optimize_co;
        for cleared in clear_other {
            heap.remove(cleared);
        }
        let q_clear = quadrics[v_clear];
        quadrics[v_other].add(&q_clear);
        // Interpolate the vertex normal.
        let no = [
            self.verts[v_other].no[0]
                + (v_clear_no[0] - self.verts[v_other].no[0]) * cd_fac,
            self.verts[v_other].no[1]
                + (v_clear_no[1] - self.verts[v_other].no[1]) * cd_fac,
            self.verts[v_other].no[2]
                + (v_clear_no[2] - self.verts[v_other].no[2]) * cd_fac,
        ];
        self.verts[v_other].no = normalize(no);

        // Refresh costs around the kept vertex and across its fan
        // (edges previously invalid may be collapsible now).
        let mut refresh: Vec<usize> = self.vert_edges(v_other);
        for face in &self.faces {
            if face.alive && face.verts.len() == 3 && face.verts.contains(&v_other) {
                let others: Vec<usize> =
                    face.verts.iter().copied().filter(|&v| v != v_other).collect();
                if let Some(e_outer) = self.edge_exists(others[0], others[1]) {
                    refresh.push(e_outer);
                }
            }
        }
        refresh.sort_unstable();
        refresh.dedup();
        for ei in refresh {
            if ei < heap.cost.len() {
                self.build_edge_cost_single(
                    ei,
                    quadrics,
                    vweights.as_deref(),
                    vweight_factor,
                    heap,
                );
            }
        }
        true
    }

    /// `BM_mesh_decimate_collapse`.
    pub fn decimate_collapse(
        &mut self,
        factor: f32,
        mut vweights: Option<&mut Vec<f32>>,
        vweight_factor: f32,
        do_triangulate: bool,
        symmetry_axis: i32,
        symmetry_eps: f32,
    ) {
        let use_triangulate = self.triangulate_begin();
        // Vertex normals are needed for the topology fallback;
        // compute any that are unset.
        for v in 0..self.verts.len() {
            if self.verts[v].alive && len_sq(self.verts[v].no) == 0.0 {
                let mut no = [0.0; 3];
                for fi in 0..self.faces.len() {
                    if self.faces[fi].alive && self.faces[fi].verts.contains(&v) {
                        let fno = self.face_normal(fi);
                        for i in 0..3 {
                            no[i] += fno[i];
                        }
                    }
                }
                self.verts[v].no = normalize(no);
            }
        }

        let mut quadrics = self.build_quadrics();
        let mut heap = CostHeap::new(self.edges.len());
        for e in 0..self.edges.len() {
            if self.edges[e].alive {
                self.build_edge_cost_single(
                    e,
                    &quadrics,
                    vweights.as_deref().map(|w| &w[..]),
                    vweight_factor,
                    &mut heap,
                );
            }
        }
        let face_tot_target = (self.alive_faces() as f32 * factor) as usize;

        let mut cd_flag = CdUseFlag::default();
        if self.verts.iter().any(|v| !v.data.is_empty()) {
            cd_flag |= CdUseFlag::VERT;
        }
        if self.edges.iter().any(|e| !e.data.is_empty()) {
            cd_flag |= CdUseFlag::EDGE;
        }
        if self.faces.iter().any(|f| f.loop_uvs.is_some()) {
            cd_flag |= CdUseFlag::LOOP;
        }

        if symmetry_axis == -1 {
            while self.alive_faces() > face_tot_target {
                match heap.top_cost() {
                    Some(cost) if cost != COST_INVALID => {}
                    _ => break,
                }
                let Some(e) = heap.pop_min() else { break };
                if !self.edges[e].alive {
                    continue;
                }
                let mut optimize_co = [0.0; 3];
                self.decim_edge_collapse(
                    e,
                    &mut quadrics,
                    vweights.as_deref_mut().map(|w| &mut w[..]),
                    vweight_factor,
                    &mut heap,
                    None,
                    cd_flag,
                    &mut optimize_co,
                    true,
                );
            }
        } else {
            let axis = symmetry_axis as usize;
            let mut symmetry_map = self.edge_symmetry_map(axis, symmetry_eps);
            while self.alive_faces() > face_tot_target {
                match heap.top_cost() {
                    Some(cost) if cost != COST_INVALID => {}
                    _ => break,
                }
                let Some(e) = heap.pop_min() else { break };
                if !self.edges[e].alive {
                    continue;
                }
                let e_mirr_index = symmetry_map[e];
                let mut e_mirr: Option<usize> = None;
                let mut invalidate = 0u8;
                if e_mirr_index != -1 && e_mirr_index as usize != e {
                    let mi = e_mirr_index as usize;
                    if heap.contains(mi) && self.edges[mi].alive {
                        // Ignore edges sharing a vertex with their
                        // mirror (pivot would move off-axis).
                        if self.edges[e].v.iter().any(|v| self.edges[mi].v.contains(v)) {
                            invalidate |= 1;
                        } else {
                            e_mirr = Some(mi);
                        }
                    } else {
                        invalidate |= 1;
                    }
                }
                let mut optimize_co = [0.0; 3];
                if invalidate == 0 {
                    let ok_a = !self.collapse_is_degenerate_topology(e);
                    let ok_b = e_mirr
                        .map(|mi| !self.collapse_is_degenerate_topology(mi))
                        .unwrap_or(true);
                    if !ok_a || !ok_b {
                        invalidate |= 1 | if e_mirr.is_some() { 2 } else { 0 };
                    } else {
                        let co = self.calc_target_co(e, &quadrics);
                        optimize_co = [co[0] as f32, co[1] as f32, co[2] as f32];
                        if e_mirr_index as usize == e {
                            optimize_co[axis] = 0.0;
                        }
                        if self.collapse_is_degenerate_flip(e, optimize_co) {
                            invalidate |= 1 | if e_mirr.is_some() { 2 } else { 0 };
                        }
                    }
                }
                if invalidate == 0 {
                    let collapsed = self.decim_edge_collapse(
                        e,
                        &mut quadrics,
                        vweights.as_deref_mut().map(|w| &mut w[..]),
                        vweight_factor,
                        &mut heap,
                        Some(&mut symmetry_map),
                        cd_flag,
                        &mut optimize_co,
                        false,
                    );
                    if collapsed {
                        if let Some(mi) = e_mirr {
                            if heap.contains(mi) && self.edges[mi].alive {
                                heap.remove(mi);
                                optimize_co[axis] = -optimize_co[axis];
                                self.decim_edge_collapse(
                                    mi,
                                    &mut quadrics,
                                    vweights.as_deref_mut().map(|w| &mut w[..]),
                                    vweight_factor,
                                    &mut heap,
                                    Some(&mut symmetry_map),
                                    cd_flag,
                                    &mut optimize_co,
                                    false,
                                );
                            }
                        }
                        continue;
                    } else if e_mirr.is_some() {
                        invalidate |= 2;
                    }
                }
                if invalidate & 1 != 0 && self.edges[e].alive {
                    heap.insert_or_update(e, COST_INVALID);
                }
                if invalidate & 2 != 0 {
                    if let Some(mi) = e_mirr {
                        heap.remove(mi);
                        if self.edges[mi].alive {
                            heap.insert_or_update(mi, COST_INVALID);
                        }
                    }
                }
            }
        }

        if !do_triangulate && use_triangulate {
            self.triangulate_end();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(n: usize) -> Mesh {
        let mut mesh = Mesh::default();
        for y in 0..=n {
            for x in 0..=n {
                // Slight dome so quadrics have something to measure.
                let z = -((x as f32 - n as f32 / 2.0).powi(2)
                    + (y as f32 - n as f32 / 2.0).powi(2))
                    * 0.05;
                mesh.verts.push(Vert {
                    co: [x as f32, y as f32, z],
                    ..Default::default()
                });
            }
        }
        let w = n + 1;
        for y in 0..n {
            for x in 0..n {
                let a = y * w + x;
                mesh.faces.push(Face {
                    verts: vec![a, a + 1, a + w + 1, a + w],
                    ..Default::default()
                });
            }
        }
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f.verts[i], f.verts[(i + 1) % 4]];
                if mesh.edge_exists(e[0], e[1]).is_none() {
                    mesh.edges.push(Edge { v: e, ..Default::default() });
                }
            }
        }
        mesh
    }

    #[test]
    fn collapse_reduces_face_count() {
        let mut mesh = grid(6);
        let before = mesh.alive_faces();
        mesh.decimate_collapse(0.5, None, 0.0, true, -1, 0.0);
        let after = mesh.alive_faces();
        assert!(after < before * 2, "triangulated {before} -> {after}");
        assert!(after <= (before * 2) / 2 + 2);
    }

    #[test]
    fn zero_weights_block_collapse() {
        let mut mesh = grid(4);
        let mut weights = vec![0.0f32; mesh.verts.len()];
        mesh.decimate_collapse(0.1, Some(&mut weights), 1.0, true, -1, 0.0);
        // Triangulated but nothing collapsed: 16 quads -> 32 tris.
        assert_eq!(mesh.alive_faces(), 32);
    }

    #[test]
    fn quadric_of_plane_evaluates_distance() {
        let q = Quadric::from_plane([0.0, 0.0, 1.0, -2.0]);
        assert!((q.evaluate([5.0, 5.0, 2.0])).abs() < 1e-12);
        assert!((q.evaluate([0.0, 0.0, 3.0]) - 1.0).abs() < 1e-12);
    }
}
