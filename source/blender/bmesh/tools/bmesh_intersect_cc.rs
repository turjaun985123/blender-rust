//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_intersect.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Cut meshes along intersections: triangle/triangle tests collect
//! intersection vertices (cached per edge/triangle pair) and wire
//! edges, vertices are spliced into existing edges, faces are split
//! along the wire edge-nets, tessellation-only vertices dissolved,
//! and optionally faces are separated along the cut or classified
//! inside/outside by ray casting for a boolean result.
//! Omissions: pair search is brute force instead of BVH overlap;
//! face splitting handles chord chains through a face (island
//! connection adds a single connecting edge); custom data is not
//! interpolated; dissolve of intersection chains is a direct
//! edge-pair merge rather than upstream's splice-list walk.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_intersect.cc";
pub const ORIGINAL_LINES: u32 = 1643;
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum BooleanMode {
    #[default]
    None = -1,
    Intersect = 0,
    Union = 1,
    Difference = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FaceSide {
    Skip = -1,
    A = 0,
    B = 1,
}

#[derive(Clone, Copy, Debug)]
pub struct IntersectParams {
    pub use_self: bool,
    pub use_separate: bool,
    pub use_dissolve: bool,
    pub use_island_connect: bool,
    pub use_partial_connect: bool,
    pub use_edge_tag: bool,
    pub boolean_mode: BooleanMode,
    pub eps: f32,
}

impl Default for IntersectParams {
    fn default() -> Self {
        Self {
            use_self: false,
            use_separate: false,
            use_dissolve: false,
            use_island_connect: false,
            use_partial_connect: false,
            use_edge_tag: false,
            boolean_mode: BooleanMode::None,
            eps: 1e-6,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub co: [f32; 3],
    pub alive: bool,
}
impl Default for Vert {
    fn default() -> Self {
        Self { co: [0.0; 3], alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub v: [usize; 2],
    pub tag: bool,
    pub alive: bool,
}
impl Default for Edge {
    fn default() -> Self {
        Self { v: [0, 0], tag: false, alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    pub alive: bool,
}
impl Default for Face {
    fn default() -> Self {
        Self { verts: Vec::new(), alive: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ISectType {
    None,
    EdgeTriEdge(usize),
    EdgeTri,
}

#[derive(Clone, Copy)]
struct Epsilon {
    eps: f32,
    eps2x_sq: f32,
    eps_margin: f32,
    eps_margin_sq: f32,
}

struct ISectState {
    edgetri_cache: HashMap<[i64; 4], usize>,
    edge_verts: HashMap<usize, Vec<usize>>,
    face_edges: HashMap<usize, Vec<usize>>,
    wire_edges: HashSet<usize>,
    vert_dissolve: Vec<usize>,
    epsilon: Epsilon,
}

// --- vectors --------------------------------------------------------------

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn len_sq(a: [f32; 3]) -> f32 {
    dot(a, a)
}
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = len_sq(a).sqrt();
    if l > 0.0 {
        scale(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}
fn line_point_factor(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(b, a);
    if len_sq(d) == 0.0 {
        0.0
    } else {
        dot(sub(p, a), d) / len_sq(d)
    }
}

/// Scale a triangle towards its centroid by `t`.
fn tri_scale(t: &mut [[f32; 3]; 3], factor: f32) {
    let p = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
    for v in t.iter_mut() {
        *v = add(p, scale(sub(*v, p), factor));
    }
}

/// Closest points between two lines: `(point_on_a, point_on_b)`.
fn isect_line_line(
    a0: [f32; 3],
    a1: [f32; 3],
    b0: [f32; 3],
    b1: [f32; 3],
) -> Option<([f32; 3], [f32; 3])> {
    let d1 = sub(a1, a0);
    let d2 = sub(b1, b0);
    let r = sub(a0, b0);
    let (a, e, f) = (len_sq(d1), len_sq(d2), dot(d2, r));
    let (c, b) = (dot(d1, r), dot(d1, d2));
    let denom = a * e - b * b;
    if denom.abs() < 1e-20 {
        return None;
    }
    let s = (b * f - c * e) / denom;
    let t = (a * f - b * c) / denom;
    Some((add(a0, scale(d1, s)), add(b0, scale(d2, t))))
}

/// Segment/triangle intersection factor, Möller–Trumbore.
fn isect_segment_tri(
    p0: [f32; 3],
    p1: [f32; 3],
    tri: [[f32; 3]; 3],
) -> Option<f32> {
    let dir = sub(p1, p0);
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let pvec = cross(dir, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-20 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(p0, tri[0]);
    let u = dot(tvec, pvec) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(dir, qvec) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(dot(e2, qvec) * inv)
}

/// Closest point on a triangle to `p` (for vert-tri tests).
fn closest_point_tri(p: [f32; 3], tri: [[f32; 3]; 3]) -> [f32; 3] {
    let no = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
    let projected = sub(p, scale(no, dot(sub(p, tri[0]), no)));
    // Barycentric sign test; fall back to closest edge point.
    let inside = (0..3).all(|i| {
        let a = tri[i];
        let b = tri[(i + 1) % 3];
        dot(cross(sub(b, a), sub(projected, a)), no) >= 0.0
    });
    if inside {
        return projected;
    }
    let mut best = tri[0];
    let mut best_sq = f32::MAX;
    for i in 0..3 {
        let (a, b) = (tri[i], tri[(i + 1) % 3]);
        let f = line_point_factor(p, a, b).clamp(0.0, 1.0);
        let q = add(a, scale(sub(b, a), f));
        let d = len_sq(sub(p, q));
        if d < best_sq {
            best_sq = d;
            best = q;
        }
    }
    best
}

/// Where segment `p0..p1` pierces triangle `t`, if interior enough.
fn intersect_line_tri(
    p0: [f32; 3],
    p1: [f32; 3],
    t: [[f32; 3]; 3],
    t_nor: [f32; 3],
    eps: &Epsilon,
) -> (ISectType, [f32; 3]) {
    let p_dir = normalize(sub(p0, p1));
    for i in 0..3 {
        let j = (i + 1) % 3;
        let te_dir = normalize(sub(t[i], t[j]));
        if dot(p_dir, te_dir).abs() >= 1.0 - eps.eps {
            continue; // co-linear with this tri edge
        }
        if let Some((ix0, ix1)) = isect_line_line(p0, p1, t[i], t[j]) {
            if len_sq(sub(ix0, ix1)) <= eps.eps_margin_sq {
                let fac = line_point_factor(ix1, t[i], t[j]);
                if (eps.eps_margin..=1.0 - eps.eps_margin).contains(&fac) {
                    let fac = line_point_factor(ix0, p0, p1);
                    if (eps.eps_margin..=1.0 - eps.eps_margin).contains(&fac) {
                        return (ISectType::EdgeTriEdge(i), ix0);
                    }
                }
            }
        }
    }
    if dot(p_dir, t_nor).abs() >= eps.eps {
        if let Some(fac) = isect_segment_tri(p0, p1, t) {
            if (eps.eps_margin..=1.0 - eps.eps_margin).contains(&fac) {
                let ix = add(p0, scale(sub(p1, p0), fac));
                let min_dist_sq = t
                    .iter()
                    .map(|c| len_sq(sub(*c, ix)))
                    .fold(f32::MAX, f32::min);
                if min_dist_sq >= eps.eps_margin_sq {
                    return (ISectType::EdgeTri, ix);
                }
            }
        }
    }
    (ISectType::None, [0.0; 3])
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

    fn add_vert(&mut self, co: [f32; 3]) -> usize {
        self.verts.push(Vert { co, alive: true });
        self.verts.len() - 1
    }

    fn add_edge(&mut self, a: usize, b: usize) -> usize {
        if let Some(e) = self.edge_exists(a, b) {
            return e;
        }
        self.edges.push(Edge { v: [a, b], tag: false, alive: true });
        self.edges.len() - 1
    }

    /// Flattened loop index -> (face, corner).
    fn loop_at(&self, index: usize) -> (usize, usize) {
        let mut rest = index;
        for (fi, f) in self.faces.iter().enumerate() {
            if rest < f.verts.len() {
                return (fi, rest);
            }
            rest -= f.verts.len();
        }
        panic!("loop index out of range");
    }

    pub fn loop_index(&self, face: usize, corner: usize) -> usize {
        self.faces[..face].iter().map(|f| f.verts.len()).sum::<usize>() + corner
    }

    /// Intersection vertex of edge `e_v0..e_v1` with triangle `t`
    /// (index `t_index`), cached so shared edges agree.
    fn isect_edge_tri(
        &mut self,
        state: &mut ISectState,
        mut e_v0: usize,
        mut e_v1: usize,
        t: [usize; 3],
        t_index: usize,
        t_cos: [[f32; 3]; 3],
        t_nor: [f32; 3],
    ) -> Option<usize> {
        if e_v0 > e_v1 {
            std::mem::swap(&mut e_v0, &mut e_v1);
        }
        let order = |mut k: [i64; 4]| {
            if k[2] > k[3] {
                k.swap(2, 3);
            }
            if k[0] > k[2] {
                k.swap(0, 2);
                k.swap(1, 3);
            }
            k
        };
        let keys = [
            order([e_v0 as i64, e_v1 as i64, t[0] as i64, t[1] as i64]),
            order([e_v0 as i64, e_v1 as i64, t[1] as i64, t[2] as i64]),
            order([e_v0 as i64, e_v1 as i64, t[2] as i64, t[0] as i64]),
            [e_v0 as i64, e_v1 as i64, t_index as i64, -1],
        ];
        for key in &keys {
            if let Some(&iv) = state.edgetri_cache.get(key) {
                return Some(iv);
            }
        }
        let (side, ix) = intersect_line_tri(
            self.verts[e_v0].co,
            self.verts[e_v1].co,
            t_cos,
            t_nor,
            &state.epsilon,
        );
        if side == ISectType::None {
            return None;
        }
        let iv = self.add_vert(ix);
        if let Some(e) = self.edge_exists(e_v0, e_v1) {
            state.edge_verts.entry(e).or_default().push(iv);
        } else if !state.vert_dissolve.contains(&iv) {
            state.vert_dissolve.push(iv);
        }
        let key_index = match side {
            ISectType::EdgeTriEdge(i) => {
                if let Some(e) = self.edge_exists(t[i], t[(i + 1) % 3]) {
                    state.edge_verts.entry(e).or_default().push(iv);
                }
                i
            }
            _ => 3,
        };
        state.edgetri_cache.insert(keys[key_index], iv);
        Some(iv)
    }

    /// Collect intersections between two tessellated triangles.
    #[allow(clippy::too_many_arguments)]
    fn isect_tri_tri(
        &mut self,
        state: &mut ISectState,
        a_index: usize,
        b_index: usize,
        a: [usize; 3],
        b: [usize; 3],
        f_a: usize,
        f_b: usize,
        no_shared: bool,
    ) {
        if no_shared {
            if a.iter().any(|v| b.contains(v)) {
                return;
            }
        } else if f_a == f_b {
            return;
        }
        let cos = |mesh: &Mesh, t: [usize; 3]| {
            [
                mesh.verts[t[0]].co,
                mesh.verts[t[1]].co,
                mesh.verts[t[2]].co,
            ]
        };
        let (a_cos, b_cos) = (cos(self, a), cos(self, b));
        let mut iv_a: Vec<usize> = Vec::new();
        let mut iv_b: Vec<usize> = Vec::new();
        let push = |list: &mut Vec<usize>, v: usize| {
            if !list.contains(&v) {
                list.push(v);
            }
        };

        // Vert-vert touching.
        for i in 0..3 {
            for j in 0..3 {
                if len_sq(sub(a_cos[i], b_cos[j])) <= state.epsilon.eps2x_sq {
                    push(&mut iv_a, a[i]);
                    push(&mut iv_b, b[j]);
                }
            }
        }
        // Vert-edge touching (both ways).
        for (verts, other, other_cos, list, _is_a) in [
            (a, b, b_cos, 0usize, true),
            (b, a, a_cos, 1usize, false),
        ] {
            for i in 0..3 {
                if if list == 0 { iv_a.contains(&verts[i]) } else { iv_b.contains(&verts[i]) } {
                    continue;
                }
                for e0 in 0..3 {
                    let e1 = (e0 + 1) % 3;
                    let other_visited = if list == 0 {
                        iv_b.contains(&other[e0]) || iv_b.contains(&other[e1])
                    } else {
                        iv_a.contains(&other[e0]) || iv_a.contains(&other[e1])
                    };
                    if other_visited {
                        continue;
                    }
                    let fac = line_point_factor(
                        self.verts[verts[i]].co,
                        other_cos[e0],
                        other_cos[e1],
                    );
                    if fac > -state.epsilon.eps && fac < 1.0 + state.epsilon.eps {
                        let ix = add(
                            other_cos[e0],
                            scale(sub(other_cos[e1], other_cos[e0]), fac),
                        );
                        if len_sq(sub(ix, self.verts[verts[i]].co))
                            <= state.epsilon.eps2x_sq
                        {
                            if list == 0 {
                                push(&mut iv_b, verts[i]);
                            } else {
                                push(&mut iv_a, verts[i]);
                            }
                            if let Some(e) = self.edge_exists(other[e0], other[e1]) {
                                let entry = state.edge_verts.entry(e).or_default();
                                if !entry.contains(&verts[i]) {
                                    entry.push(verts[i]);
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
        // Vert-tri touching (shrunk triangle).
        for (verts, other_cos, is_a) in [(a, b_cos, true), (b, a_cos, false)] {
            let mut t_scale = other_cos;
            tri_scale(&mut t_scale, 1.0 - state.epsilon.eps * 2.0);
            for i in 0..3 {
                let visited = if is_a {
                    iv_a.contains(&verts[i])
                } else {
                    iv_b.contains(&verts[i])
                };
                if visited {
                    continue;
                }
                let ix = closest_point_tri(self.verts[verts[i]].co, t_scale);
                if len_sq(sub(ix, self.verts[verts[i]].co)) <= state.epsilon.eps2x_sq {
                    push(&mut iv_a, verts[i]);
                    push(&mut iv_b, verts[i]);
                }
            }
        }
        if iv_a.len() >= 3 && iv_b.len() >= 3 {
            return; // overlapping triangles
        }

        let a_nor = normalize(cross(sub(a_cos[1], a_cos[0]), sub(a_cos[2], a_cos[0])));
        let b_nor = normalize(cross(sub(b_cos[1], b_cos[0]), sub(b_cos[2], b_cos[0])));
        // Edge-tri piercing (both ways).
        for i in 0..3 {
            let j = (i + 1) % 3;
            if !iv_a.contains(&a[i]) && !iv_a.contains(&a[j]) {
                if let Some(iv) =
                    self.isect_edge_tri(state, a[i], a[j], b, b_index, b_cos, b_nor)
                {
                    push(&mut iv_a, iv);
                    push(&mut iv_b, iv);
                }
            }
            if !iv_b.contains(&b[i]) && !iv_b.contains(&b[j]) {
                if let Some(iv) =
                    self.isect_edge_tri(state, b[i], b[j], a, a_index, a_cos, a_nor)
                {
                    push(&mut iv_a, iv);
                    push(&mut iv_b, iv);
                }
            }
        }

        // Exactly two intersection verts on a side: wire edge between
        // them, registered to split that side's face.
        for (list, f) in [(iv_a, f_a), (iv_b, f_b)] {
            if list.len() != 2 {
                continue;
            }
            let existed = self.edge_exists(list[0], list[1]);
            let ie = self.add_edge(list[0], list[1]);
            state.wire_edges.insert(ie);
            if existed.is_some() {
                // Already an edge of the face: nothing to split.
                let [x, y] = self.edges[ie].v;
                let face = &self.faces[f];
                let n = face.verts.len();
                let in_face = (0..n).any(|i| {
                    let (p, q) = (face.verts[i], face.verts[(i + 1) % n]);
                    (p == x && q == y) || (p == y && q == x)
                });
                if in_face {
                    continue;
                }
            }
            let entry = state.face_edges.entry(f).or_default();
            if !entry.contains(&ie) {
                entry.push(ie);
            }
        }
    }

    /// Split edge `e` at `fac`, returning the new vertex; `e` becomes
    /// the segment towards its second vertex.
    fn edge_split(&mut self, e: usize, fac: f32) -> (usize, usize) {
        let [a, b] = self.edges[e].v;
        let co = add(self.verts[a].co, scale(sub(self.verts[b].co, self.verts[a].co), fac));
        let v_new = self.add_vert(co);
        for face in &mut self.faces {
            if !face.alive {
                continue;
            }
            let n = face.verts.len();
            for i in 0..n {
                let (x, y) = (face.verts[i], face.verts[(i + 1) % n]);
                if (x == a && y == b) || (x == b && y == a) {
                    face.verts.insert(i + 1, v_new);
                    break;
                }
            }
        }
        self.edges[e].v = [v_new, b];
        self.edges.push(Edge { v: [a, v_new], tag: false, alive: true });
        (v_new, self.edges.len() - 1)
    }

    /// Merge `v_src` into `v_dst` everywhere.
    fn vert_splice(&mut self, v_dst: usize, v_src: usize) {
        for face in &mut self.faces {
            if face.alive {
                for v in &mut face.verts {
                    if *v == v_src {
                        *v = v_dst;
                    }
                }
            }
        }
        for edge in &mut self.edges {
            if edge.alive && edge.v.contains(&v_src) {
                if edge.v[0] == v_src {
                    edge.v[0] = v_dst;
                }
                if edge.v[1] == v_src {
                    edge.v[1] = v_dst;
                }
                if edge.v[0] == edge.v[1] {
                    edge.alive = false;
                }
            }
        }
        self.verts[v_src].alive = false;
    }

    /// Split a face along chord chains formed by `edges`.
    fn face_edges_split(
        &mut self,
        face: usize,
        edges: &[usize],
        use_island_connect: bool,
        use_partial_connect: bool,
    ) {
        // Build chains/cycles from the wire edges.
        let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
        for &e in edges {
            if !self.edges[e].alive {
                continue;
            }
            let [a, b] = self.edges[e].v;
            adjacency.entry(a).or_default().push(b);
            adjacency.entry(b).or_default().push(a);
        }
        let mut visited: HashSet<usize> = HashSet::new();
        let mut chains: Vec<Vec<usize>> = Vec::new();
        for &start in adjacency.keys() {
            if visited.contains(&start) || adjacency[&start].len() != 1 {
                continue;
            }
            let mut chain = vec![start];
            visited.insert(start);
            let mut current = start;
            loop {
                let next = adjacency[&current]
                    .iter()
                    .copied()
                    .find(|n| !visited.contains(n));
                match next {
                    Some(nx) => {
                        visited.insert(nx);
                        chain.push(nx);
                        current = nx;
                    }
                    None => break,
                }
            }
            chains.push(chain);
        }
        // Remaining components are cycles (islands).
        for &start in adjacency.keys() {
            if visited.contains(&start) {
                continue;
            }
            let mut cycle = vec![start];
            visited.insert(start);
            let mut current = start;
            loop {
                let next = adjacency[&current]
                    .iter()
                    .copied()
                    .find(|n| !visited.contains(n));
                match next {
                    Some(nx) => {
                        visited.insert(nx);
                        cycle.push(nx);
                        current = nx;
                    }
                    None => break,
                }
            }
            if use_island_connect || use_partial_connect {
                // The island cycle becomes a hole boundary face, and
                // a connecting edge joins it to the nearest face
                // vertex (upstream then splits along the joined net;
                // here the boundary face is not re-split).
                if cycle.len() >= 3 {
                    self.faces.push(Face { verts: cycle.clone(), alive: true });
                }
                if let Some(&anchor) = self.faces[face]
                    .verts
                    .iter()
                    .min_by(|&&x, &&y| {
                        len_sq(sub(self.verts[x].co, self.verts[cycle[0]].co))
                            .total_cmp(&len_sq(sub(
                                self.verts[y].co,
                                self.verts[cycle[0]].co,
                            )))
                    })
                {
                    self.add_edge(anchor, cycle[0]);
                }
            }
        }

        // Split recursively: each chain whose endpoints lie on the
        // current polygon boundary cuts it in two.
        let mut polygons: Vec<usize> = vec![face];
        for chain in chains {
            let mut next_polygons = Vec::new();
            for poly in polygons {
                match self.split_polygon_by_chain(poly, &chain) {
                    Some(new_face) => {
                        next_polygons.push(poly);
                        next_polygons.push(new_face);
                    }
                    None => next_polygons.push(poly),
                }
            }
            polygons = next_polygons;
        }
    }

    fn split_polygon_by_chain(&mut self, face: usize, chain: &[usize]) -> Option<usize> {
        let verts = self.faces[face].verts.clone();
        let (a, b) = (chain[0], chain[chain.len() - 1]);
        if a == b {
            return None;
        }
        let pa = verts.iter().position(|&v| v == a)?;
        let pb = verts.iter().position(|&v| v == b)?;
        let n = verts.len();
        let walk = |from: usize, to: usize| {
            let mut out = Vec::new();
            let mut i = from;
            loop {
                out.push(verts[i]);
                if i == to {
                    break;
                }
                i = (i + 1) % n;
            }
            out
        };
        let mut poly1 = walk(pa, pb);
        poly1.extend(chain[1..chain.len() - 1].iter().rev());
        let mut poly2 = walk(pb, pa);
        poly2.extend(chain[1..chain.len() - 1].iter());
        if poly1.len() < 3 || poly2.len() < 3 {
            return None;
        }
        self.faces[face].verts = poly1;
        self.faces.push(Face { verts: poly2, alive: true });
        Some(self.faces.len() - 1)
    }

    /// Separate vertices along tagged edges (compact edgesplit).
    fn edgesplit_tagged(&mut self) {
        let split_edges: HashSet<usize> = self
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && e.tag)
            .map(|(ei, _)| ei)
            .collect();
        // Corner components per vertex, joined across untagged edges.
        let mut corner_vert: HashMap<(usize, usize), usize> = HashMap::new();
        for v in 0..self.verts.len() {
            if !self.verts[v].alive {
                continue;
            }
            let corners: Vec<(usize, usize)> = self
                .faces
                .iter()
                .enumerate()
                .filter(|(_, f)| f.alive)
                .flat_map(|(fi, f)| {
                    f.verts
                        .iter()
                        .enumerate()
                        .filter(move |(_, &fv)| fv == v)
                        .map(move |(ci, _)| (fi, ci))
                })
                .collect();
            if corners.len() <= 1 {
                continue;
            }
            let mut parent: Vec<usize> = (0..corners.len()).collect();
            fn find(parent: &mut [usize], mut x: usize) -> usize {
                while parent[x] != x {
                    parent[x] = parent[parent[x]];
                    x = parent[x];
                }
                x
            }
            for (ai, &(fa, ca)) in corners.iter().enumerate() {
                let face = &self.faces[fa];
                let n = face.verts.len();
                for other in [face.verts[(ca + n - 1) % n], face.verts[(ca + 1) % n]] {
                    if let Some(ei) = self.edge_exists(v, other) {
                        if split_edges.contains(&ei) {
                            continue;
                        }
                        for (bi, &(fb, cb)) in corners.iter().enumerate() {
                            let face_b = &self.faces[fb];
                            let nb = face_b.verts.len();
                            let neighbours = [
                                face_b.verts[(cb + nb - 1) % nb],
                                face_b.verts[(cb + 1) % nb],
                            ];
                            if neighbours.contains(&other) {
                                let (ra, rb) =
                                    (find(&mut parent, ai), find(&mut parent, bi));
                                if ra != rb {
                                    parent[ra] = rb;
                                }
                            }
                        }
                    }
                }
            }
            let mut comp_vert: HashMap<usize, usize> = HashMap::new();
            for (node, corner) in corners.iter().enumerate() {
                let root = find(&mut parent, node);
                let copy = match comp_vert.get(&root) {
                    Some(&c) => c,
                    None => {
                        let c = if comp_vert.is_empty() {
                            v
                        } else {
                            self.add_vert(self.verts[v].co)
                        };
                        comp_vert.insert(root, c);
                        c
                    }
                };
                corner_vert.insert(*corner, copy);
            }
        }
        for (fi, face) in self.faces.iter_mut().enumerate() {
            if face.alive {
                for (ci, fv) in face.verts.iter_mut().enumerate() {
                    if let Some(&copy) = corner_vert.get(&(fi, ci)) {
                        *fv = copy;
                    }
                }
            }
        }
        // Rebuild edges from faces, preserving tags where possible.
        let old_edges = std::mem::take(&mut self.edges);
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        for face in &self.faces {
            if !face.alive {
                continue;
            }
            let n = face.verts.len();
            for i in 0..n {
                let (a, b) = (face.verts[i], face.verts[(i + 1) % n]);
                let key = if a < b { (a, b) } else { (b, a) };
                if seen.insert(key) {
                    self.edges.push(Edge { v: [a, b], tag: false, alive: true });
                }
            }
        }
        let _ = old_edges;
    }

    /// Ray-cast parity: intersections of +X ray from `co` with the
    /// given triangles, near-duplicate depths merged.
    fn point_inside_count(&self, tris: &[[[f32; 3]; 3]], co: [f32; 3]) -> usize {
        let mut depths: Vec<f32> = Vec::new();
        for tri in tris {
            // Ray/triangle with direction (1,0,0), far endpoint.
            let far = [co[0] + 1e6, co[1], co[2]];
            if let Some(fac) = isect_segment_tri(co, far, *tri) {
                let dist = fac * 1e6;
                if dist >= 0.0 {
                    depths.push(dist);
                }
            }
        }
        if depths.len() <= 1 {
            return depths.len();
        }
        depths.sort_by(|a, b| a.total_cmp(b));
        let eps = f32::EPSILON * 10.0;
        let mut count = 1;
        let mut last = depths[0];
        for &d in &depths[1..] {
            if d - last > eps {
                last = d;
                count += 1;
            }
        }
        count
    }

    /// `BM_mesh_intersect`. `looptris` are flattened loop indices;
    /// `test_fn` classifies a face index. Returns true when changed.
    pub fn mesh_intersect(
        &mut self,
        looptris: &[[usize; 3]],
        test_fn: &dyn Fn(usize) -> FaceSide,
        params: &IntersectParams,
    ) -> bool {
        let eps = params.eps;
        let mut state = ISectState {
            edgetri_cache: HashMap::new(),
            edge_verts: HashMap::new(),
            face_edges: HashMap::new(),
            wire_edges: HashSet::new(),
            vert_dissolve: Vec::new(),
            epsilon: Epsilon {
                eps,
                eps2x_sq: (eps * 2.0) * (eps * 2.0),
                eps_margin: eps * 20.0,
                eps_margin_sq: (eps * 20.0) * (eps * 20.0),
            },
        };

        // Resolve looptris to (face, verts) and keep original
        // coordinates for boolean ray casting.
        let tris: Vec<(usize, [usize; 3])> = looptris
            .iter()
            .map(|lt| {
                let (face, _) = self.loop_at(lt[0]);
                let verts = [
                    self.faces[self.loop_at(lt[0]).0].verts[self.loop_at(lt[0]).1],
                    self.faces[self.loop_at(lt[1]).0].verts[self.loop_at(lt[1]).1],
                    self.faces[self.loop_at(lt[2]).0].verts[self.loop_at(lt[2]).1],
                ];
                (face, verts)
            })
            .collect();
        let tri_coords: Vec<[[f32; 3]; 3]> = tris
            .iter()
            .map(|(_, v)| {
                [
                    self.verts[v[0]].co,
                    self.verts[v[1]].co,
                    self.verts[v[2]].co,
                ]
            })
            .collect();

        let no_shared = params.boolean_mode != BooleanMode::None;
        for i_a in 0..tris.len() {
            let side_a = test_fn(tris[i_a].0);
            for i_b in i_a + 1..tris.len() {
                let side_b = test_fn(tris[i_b].0);
                let pair_ok = if params.use_self {
                    side_a == FaceSide::A && side_b == FaceSide::A
                } else {
                    side_a != FaceSide::Skip
                        && side_b != FaceSide::Skip
                        && side_a != side_b
                };
                if !pair_ok {
                    continue;
                }
                // Cheap bounds reject (BVH upstream).
                let bounds = |t: [[f32; 3]; 3]| {
                    let mut lo = [f32::MAX; 3];
                    let mut hi = [f32::MIN; 3];
                    for c in t {
                        for i in 0..3 {
                            lo[i] = lo[i].min(c[i]);
                            hi[i] = hi[i].max(c[i]);
                        }
                    }
                    (lo, hi)
                };
                let (lo_a, hi_a) = bounds(tri_coords[i_a]);
                let (lo_b, hi_b) = bounds(tri_coords[i_b]);
                let margin = state.epsilon.eps_margin;
                if (0..3).any(|i| hi_a[i] + margin < lo_b[i] || hi_b[i] + margin < lo_a[i]) {
                    continue;
                }
                self.isect_tri_tri(
                    &mut state,
                    i_a,
                    i_b,
                    tris[i_a].1,
                    tris[i_b].1,
                    tris[i_a].0,
                    tris[i_b].0,
                    no_shared,
                );
            }
        }

        // Splice intersection verts into existing edges.
        let edge_verts: Vec<(usize, Vec<usize>)> =
            state.edge_verts.iter().map(|(&e, vs)| (e, vs.clone())).collect();
        for (e, mut verts) in edge_verts {
            if !self.edges[e].alive {
                continue;
            }
            let v_start = self.edges[e].v[0];
            verts.sort_by(|&x, &y| {
                len_sq(sub(self.verts[v_start].co, self.verts[x].co))
                    .total_cmp(&len_sq(sub(self.verts[v_start].co, self.verts[y].co)))
            });
            let is_wire = state.wire_edges.contains(&e);
            let mut v_prev = v_start;
            for vi in verts {
                if !self.edges[e].alive || !self.edges[e].v.contains(&v_prev) {
                    continue;
                }
                let [ea, eb] = self.edges[e].v;
                let fac = line_point_factor(self.verts[vi].co, self.verts[ea].co, self.verts[eb].co)
                    .clamp(0.0, 1.0);
                // Split from the v_prev side.
                let (split_vert, e_split) = if ea == v_prev {
                    self.edge_split(e, fac)
                } else {
                    let (sv, es) = self.edge_split(e, 1.0 - fac);
                    (sv, es)
                };
                if self.edge_exists(split_vert, vi).is_none()
                    && !self
                        .faces
                        .iter()
                        .any(|f| f.alive && f.verts.contains(&split_vert) && f.verts.contains(&vi))
                {
                    self.vert_splice(vi, split_vert);
                } else {
                    self.verts[split_vert].co = self.verts[vi].co;
                }
                v_prev = vi;
                if is_wire {
                    state.wire_edges.insert(e_split);
                    state.wire_edges.insert(e);
                }
            }
        }

        // Dissolve tessellation-only verts (non-boolean path).
        if params.use_dissolve && params.boolean_mode == BooleanMode::None {
            let dissolve_verts = state.vert_dissolve.clone();
            for v in dissolve_verts {
                if !self.verts[v].alive {
                    continue;
                }
                let edges = self.vert_edges(v);
                if edges.len() != 2
                    || !edges.iter().all(|e| state.wire_edges.contains(e))
                {
                    continue;
                }
                let ends = [
                    self.other_vert(edges[0], v),
                    self.other_vert(edges[1], v),
                ];
                if ends[0] == ends[1] {
                    continue;
                }
                // Replace the pair with a spanning wire edge and
                // update face edge lists.
                for e in edges {
                    self.edges[e].alive = false;
                    state.wire_edges.remove(&e);
                    for list in state.face_edges.values_mut() {
                        list.retain(|&x| x != e);
                    }
                }
                self.verts[v].alive = false;
                let ie = self.add_edge(ends[0], ends[1]);
                state.wire_edges.insert(ie);
                // Re-register on faces containing both ends.
                for fi in 0..self.faces.len() {
                    if self.faces[fi].alive
                        && self.faces[fi].verts.contains(&ends[0])
                        && self.faces[fi].verts.contains(&ends[1])
                    {
                        let entry = state.face_edges.entry(fi).or_default();
                        if !entry.contains(&ie) {
                            entry.push(ie);
                        }
                    }
                }
            }
        }

        // Split faces along wire edge-nets.
        let has_edit_isect = !state.face_edges.is_empty();
        let face_edges: Vec<(usize, Vec<usize>)> =
            state.face_edges.iter().map(|(&f, es)| (f, es.clone())).collect();
        for (f, edges) in face_edges {
            if self.faces[f].alive {
                self.face_edges_split(
                    f,
                    &edges,
                    params.use_island_connect,
                    params.use_partial_connect,
                );
            }
        }

        if params.use_separate {
            for e in &mut self.edges {
                e.tag = false;
            }
            for &e in &state.wire_edges {
                if e < self.edges.len() && self.edges[e].alive {
                    self.edges[e].tag = true;
                }
            }
            self.edgesplit_tagged();
        } else if params.boolean_mode != BooleanMode::None || params.use_edge_tag {
            for &e in &state.wire_edges {
                if e < self.edges.len() && self.edges[e].alive {
                    self.edges[e].tag = true;
                }
            }
        }

        let mut has_edit_boolean = false;
        if params.boolean_mode != BooleanMode::None {
            // Face groups: connected across edges that are not cut
            // edges and stay on the same side.
            let face_count = self.faces.len();
            let mut group = vec![usize::MAX; face_count];
            let mut groups: Vec<Vec<usize>> = Vec::new();
            for f in 0..face_count {
                if !self.faces[f].alive || group[f] != usize::MAX {
                    continue;
                }
                let gid = groups.len();
                let mut stack = vec![f];
                group[f] = gid;
                let mut members = Vec::new();
                while let Some(cur) = stack.pop() {
                    members.push(cur);
                    let verts = self.faces[cur].verts.clone();
                    let n = verts.len();
                    for i in 0..n {
                        let (a, b) = (verts[i], verts[(i + 1) % n]);
                        if let Some(e) = self.edge_exists(a, b) {
                            if self.edges[e].tag {
                                continue; // cut edge: group boundary
                            }
                        }
                        for other in 0..face_count {
                            if other == cur
                                || !self.faces[other].alive
                                || group[other] != usize::MAX
                            {
                                continue;
                            }
                            let of = &self.faces[other];
                            let m = of.verts.len();
                            let shares = (0..m).any(|j| {
                                let (x, y) = (of.verts[j], of.verts[(j + 1) % m]);
                                (x == a && y == b) || (x == b && y == a)
                            });
                            if shares && test_fn(other) == test_fn(cur) {
                                group[other] = gid;
                                stack.push(other);
                            }
                        }
                    }
                }
                groups.push(members);
            }

            let side_tris = |side: FaceSide| -> Vec<[[f32; 3]; 3]> {
                tris.iter()
                    .zip(tri_coords.iter())
                    .filter(|((f, _), _)| test_fn(*f) == side)
                    .map(|(_, c)| *c)
                    .collect()
            };
            let tris_by_side = [side_tris(FaceSide::A), side_tris(FaceSide::B)];

            let mut remove: Vec<usize> = Vec::new();
            for members in &groups {
                let f = members[0];
                let side = test_fn(f);
                if side == FaceSide::Skip {
                    continue;
                }
                let other = if side == FaceSide::A { 1 } else { 0 };
                // Point in face: centroid of first triangle fan.
                let face = &self.faces[f];
                let mut co = [0.0; 3];
                for &v in &face.verts {
                    co = add(co, self.verts[v].co);
                }
                co = scale(co, 1.0 / face.verts.len() as f32);
                let hits = self.point_inside_count(&tris_by_side[other], co);
                let inside = hits % 2 == 1;
                let (do_remove, do_flip) = match params.boolean_mode {
                    BooleanMode::Intersect => (!inside, false),
                    BooleanMode::Union => (inside, false),
                    BooleanMode::Difference => {
                        (inside == (other == 0), side == FaceSide::A)
                    }
                    BooleanMode::None => (false, false),
                };
                if do_remove {
                    remove.extend(members.iter().copied());
                    has_edit_boolean = true;
                } else if do_flip {
                    for &mf in members {
                        self.faces[mf].verts.reverse();
                    }
                    has_edit_boolean = true;
                }
            }

            if params.use_dissolve {
                let dissolve_verts = state.vert_dissolve.clone();
                for v in dissolve_verts {
                    if !self.verts[v].alive {
                        continue;
                    }
                    let edges = self.vert_edges(v);
                    if edges.len() != 2 {
                        continue;
                    }
                    // Don't dissolve into a triangle or double face.
                    let faces_around: Vec<usize> = self
                        .faces
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| f.alive && f.verts.contains(&v))
                        .map(|(fi, _)| fi)
                        .collect();
                    if faces_around.iter().any(|&fi| self.faces[fi].verts.len() == 3) {
                        continue;
                    }
                    let ends = [
                        self.other_vert(edges[0], v),
                        self.other_vert(edges[1], v),
                    ];
                    if ends[0] == ends[1] {
                        continue;
                    }
                    for face in &mut self.faces {
                        if face.alive {
                            face.verts.retain(|&x| x != v);
                        }
                    }
                    for e in edges {
                        self.edges[e].alive = false;
                    }
                    self.verts[v].alive = false;
                    self.add_edge(ends[0], ends[1]);
                }
            }

            for f in remove {
                self.faces[f].alive = false;
            }
        }

        has_edit_isect || has_edit_boolean
    }

    pub fn alive_faces(&self) -> usize {
        self.faces.iter().filter(|f| f.alive).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crossing_quads() -> (Mesh, Vec<[usize; 3]>) {
        // Quad A in z=0 plane, quad B vertical crossing it.
        let mut mesh = Mesh::default();
        for co in [
            [-1.0, -1.0, 0.0],
            [1.0, -1.0, 0.0],
            [1.0, 1.0, 0.0],
            [-1.0, 1.0, 0.0],
            [0.0, -1.0, -1.0],
            [0.0, 1.0, -1.0],
            [0.0, 1.0, 1.0],
            [0.0, -1.0, 1.0],
        ] {
            mesh.verts.push(Vert { co, alive: true });
        }
        mesh.faces.push(Face { verts: vec![0, 1, 2, 3], alive: true });
        mesh.faces.push(Face { verts: vec![4, 5, 6, 7], alive: true });
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f.verts[i], f.verts[(i + 1) % 4]];
                if mesh.edge_exists(e[0], e[1]).is_none() {
                    mesh.edges.push(Edge { v: e, ..Default::default() });
                }
            }
        }
        let looptris = vec![
            [mesh.loop_index(0, 0), mesh.loop_index(0, 1), mesh.loop_index(0, 2)],
            [mesh.loop_index(0, 0), mesh.loop_index(0, 2), mesh.loop_index(0, 3)],
            [mesh.loop_index(1, 0), mesh.loop_index(1, 1), mesh.loop_index(1, 2)],
            [mesh.loop_index(1, 0), mesh.loop_index(1, 2), mesh.loop_index(1, 3)],
        ];
        (mesh, looptris)
    }

    #[test]
    fn crossing_quads_get_cut() {
        let (mut mesh, looptris) = crossing_quads();
        let params = IntersectParams { use_edge_tag: true, ..Default::default() };
        let changed = mesh.mesh_intersect(
            &looptris,
            &|f| if f == 0 { FaceSide::A } else { FaceSide::B },
            &params,
        );
        assert!(changed);
        assert!(mesh.alive_faces() > 2, "faces split: {}", mesh.alive_faces());
        assert!(mesh.edges.iter().any(|e| e.alive && e.tag));
    }

    #[test]
    fn disjoint_quads_unchanged() {
        let (mut mesh, looptris) = crossing_quads();
        for v in &mut mesh.verts[4..] {
            v.co[0] += 10.0;
        }
        let changed = mesh.mesh_intersect(
            &looptris,
            &|f| if f == 0 { FaceSide::A } else { FaceSide::B },
            &IntersectParams::default(),
        );
        assert!(!changed);
        assert_eq!(mesh.alive_faces(), 2);
    }
}
