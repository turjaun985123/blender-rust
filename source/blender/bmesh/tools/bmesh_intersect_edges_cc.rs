//! Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_intersect_edges.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Auto-merge / split selection: find active vertices and edges that
//! come within `dist` of other geometry, split edges at the closest
//! points, build a weld target map, and optionally split faces along
//! the resulting edge-nets so welded vertices land inside faces.
//! Omissions: pair search is brute force instead of BVH overlap
//! (same pair sets, quadratic time); face splitting by an edge-net
//! handles a single chord chain through a face, not general nets.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_intersect_edges.cc";
pub const ORIGINAL_LINES: u32 = 1050;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub mod hflag {
    pub const SELECT: u8 = 1 << 0;
    pub const HIDDEN: u8 = 1 << 1;
    pub const TAG: u8 = 1 << 2;
}

#[derive(Clone, Debug)]
pub struct Vert {
    pub co: [f32; 3],
    pub hflag: u8,
    pub alive: bool,
}
impl Default for Vert {
    fn default() -> Self {
        Self { co: [0.0; 3], hflag: 0, alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub v: [usize; 2],
    pub hflag: u8,
    pub alive: bool,
}
impl Default for Edge {
    fn default() -> Self {
        Self { v: [0, 0], hflag: 0, alive: true }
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

/// One side of an intersection pair, before/after edge splitting.
#[derive(Clone, Copy, Debug)]
enum SplitElem {
    Vert(usize),
    Edge { edge: usize, lambda: f32 },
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

/// Parameter of the closest point on line `co + lambda*dir` to `p`.
fn ray_point_factor(p: [f32; 3], co: [f32; 3], dir: [f32; 3]) -> f32 {
    let len_sq = len_sq(dir);
    if len_sq == 0.0 {
        0.0
    } else {
        dot(sub(p, co), dir) / len_sq
    }
}

/// Closest-point parameters between two lines; `None` when parallel
/// within `epsilon` (upstream passes dist^4 as the epsilon).
fn isect_ray_ray_epsilon(
    co_a: [f32; 3],
    dir_a: [f32; 3],
    co_b: [f32; 3],
    dir_b: [f32; 3],
    epsilon: f32,
) -> Option<(f32, f32)> {
    let r = sub(co_a, co_b);
    let (a, e, f) = (len_sq(dir_a), len_sq(dir_b), dot(dir_b, r));
    let (c, b) = (dot(dir_a, r), dot(dir_a, dir_b));
    let denom = a * e - b * b;
    if denom.abs() <= epsilon {
        return None;
    }
    let lambda_a = (b * f - c * e) / denom;
    let lambda_b = (a * f - b * c) / denom;
    Some((lambda_a, lambda_b))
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
        let l = len_sq(no).sqrt();
        if l > 0.0 {
            scale(no, 1.0 / l)
        } else {
            [0.0; 3]
        }
    }

    fn vert_pair_share_face(&self, a: usize, b: usize) -> bool {
        self.faces
            .iter()
            .any(|f| f.alive && f.verts.contains(&a) && f.verts.contains(&b))
    }

    /// Point-in-face test by dominant-axis projection.
    fn face_point_inside(&self, f: usize, co: [f32; 3]) -> bool {
        let no = self.face_normal(f);
        let dominant = (0..3).max_by(|&i, &j| no[i].abs().total_cmp(&no[j].abs())).unwrap();
        let axes: Vec<usize> = (0..3).filter(|&i| i != dominant).collect();
        let p = [co[axes[0]], co[axes[1]]];
        let face = &self.faces[f];
        let n = face.verts.len();
        let mut inside = false;
        for i in 0..n {
            let a = self.verts[face.verts[i]].co;
            let b = self.verts[face.verts[(i + 1) % n]].co;
            let (a, b) = ([a[axes[0]], a[axes[1]]], [b[axes[0]], b[axes[1]]]);
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if p[0] < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// Split edge `e` at `lambda` from `v[0]`; the original edge
    /// becomes the `v_new..v[1]` segment. Returns the new vertex.
    fn edge_split(&mut self, e: usize, lambda: f32) -> usize {
        let [a, b] = self.edges[e].v;
        let co = add(
            self.verts[a].co,
            scale(sub(self.verts[b].co, self.verts[a].co), lambda),
        );
        self.verts.push(Vert { co, hflag: 0, alive: true });
        let v_new = self.verts.len() - 1;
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
        self.edges.push(Edge { v: [a, v_new], hflag: self.edges[e].hflag, alive: true });
        v_new
    }

    /// Best face shared by `v_a`/`v_b` that an edge-net between them
    /// can split: most coplanar with the net, net inside the face.
    fn vert_pair_best_face(
        &self,
        v_a: usize,
        v_b: usize,
        edgenet: &[usize],
        epsilon: f32,
    ) -> Option<usize> {
        let shared: Vec<usize> = self
            .faces
            .iter()
            .enumerate()
            .filter(|(_, f)| {
                f.alive && f.verts.contains(&v_a) && f.verts.contains(&v_b)
            })
            .map(|(fi, _)| fi)
            .collect();
        if edgenet.len() == 1 {
            // Splittable when the segment crosses the face interior
            // (upstream: ray/ray test against the corner edges).
            let mid = scale(add(self.verts[v_a].co, self.verts[v_b].co), 0.5);
            return shared.into_iter().find(|&f| {
                !self.faces[f].verts.windows(2).any(|w| {
                    (w[0] == v_a && w[1] == v_b) || (w[0] == v_b && w[1] == v_a)
                }) && self.face_point_inside(f, mid)
            });
        }
        // Walk the net collecting its vertices.
        let mut net_verts = vec![v_a];
        let mut current = v_a;
        for &e in edgenet {
            current = self.other_vert(e, current);
            net_verts.push(current);
        }
        let mut best: Option<(usize, f32)> = None;
        for f in shared {
            let no = self.face_normal(f);
            let dots: Vec<f32> =
                net_verts.iter().map(|&v| dot(self.verts[v].co, no)).collect();
            if !net_verts[1..]
                .iter()
                .all(|&v| self.face_point_inside(f, self.verts[v].co))
            {
                continue;
            }
            let range = dots.iter().fold(f32::MIN, |m, &d| m.max(d))
                - dots.iter().fold(f32::MAX, |m, &d| m.min(d));
            if best.map(|(_, r)| range < r).unwrap_or(true) {
                best = Some((f, range));
            }
        }
        let (face, range) = best?;
        // Reject when the net is less coplanar than the face itself.
        let no = self.face_normal(face);
        let face_dots: Vec<f32> = self.faces[face]
            .verts
            .iter()
            .map(|&v| dot(self.verts[v].co, no))
            .collect();
        let face_range = face_dots.iter().fold(f32::MIN, |m, &d| m.max(d))
            - face_dots.iter().fold(f32::MAX, |m, &d| m.min(d))
            + 2.0 * epsilon;
        if face_range < range {
            None
        } else {
            Some(face)
        }
    }

    /// Split `face` along a chord chain of vertices (endpoints on the
    /// face, interior vertices inside it).
    fn face_split_edgenet(&mut self, face: usize, chain: &[usize]) -> Vec<usize> {
        let verts = self.faces[face].verts.clone();
        let (a, b) = (chain[0], chain[chain.len() - 1]);
        let (Some(pa), Some(pb)) = (
            verts.iter().position(|&v| v == a),
            verts.iter().position(|&v| v == b),
        ) else {
            return Vec::new();
        };
        let n = verts.len();
        let chain_ab: Vec<usize> = {
            let mut out = Vec::new();
            let mut i = pa;
            loop {
                out.push(verts[i]);
                if i == pb {
                    break;
                }
                i = (i + 1) % n;
            }
            out
        };
        let chain_ba: Vec<usize> = {
            let mut out = Vec::new();
            let mut i = pb;
            loop {
                out.push(verts[i]);
                if i == pa {
                    break;
                }
                i = (i + 1) % n;
            }
            out
        };
        // poly1: face chain a..b + net back b..a
        let mut poly1 = chain_ab;
        poly1.extend(chain[1..chain.len() - 1].iter().rev());
        // poly2: face chain b..a + net a..b
        let mut poly2 = chain_ba;
        poly2.extend(chain[1..chain.len() - 1].iter());
        if poly1.len() < 3 || poly2.len() < 3 {
            return Vec::new();
        }
        self.faces[face].verts = poly1;
        self.faces.push(Face { verts: poly2, alive: true });
        vec![face, self.faces.len() - 1]
    }

    /// `BM_mesh_intersect_edges`.
    pub fn mesh_intersect_edges(
        &mut self,
        flag: u8,
        dist: f32,
        split_faces: bool,
        target_map: Option<&mut HashMap<usize, usize>>,
    ) -> bool {
        let dist_sq = dist * dist;
        let mut pairs: Vec<[SplitElem; 2]> = Vec::new();

        // Tag active verts.
        let mut vert_active = vec![false; self.verts.len()];
        for (i, v) in self.verts.iter().enumerate() {
            if v.alive && v.hflag & flag != 0 {
                vert_active[i] = true;
            }
        }
        let vert_remain = |mesh: &Mesh, i: usize| {
            mesh.verts[i].alive
                && !vert_active[i]
                && mesh.verts[i].hflag & hflag::HIDDEN == 0
        };

        // Vert x Vert (active-active and remain-active).
        for a in 0..self.verts.len() {
            for b in 0..self.verts.len() {
                let pair_ok = (vert_active[a] && vert_active[b] && a < b)
                    || (vert_remain(self, a) && vert_active[b]);
                if pair_ok
                    && len_sq(sub(self.verts[a].co, self.verts[b].co)) < dist_sq
                {
                    pairs.push([SplitElem::Vert(a), SplitElem::Vert(b)]);
                }
            }
        }
        let vertxvert_len = pairs.len();

        // Classify edges; hidden or shorter than `dist` are skipped
        // (their verts were handled above).
        #[derive(Clone, Copy, PartialEq)]
        enum EdgeClass {
            Skip,
            Act,
            Remain,
        }
        let mut edge_class = vec![EdgeClass::Skip; self.edges.len()];
        let mut edge_tagged = vec![false; self.edges.len()];
        for e in 0..self.edges.len() {
            if !self.edges[e].alive {
                continue;
            }
            let [a, b] = self.edges[e].v;
            if self.edges[e].hflag & hflag::HIDDEN != 0
                || len_sq(sub(self.verts[a].co, self.verts[b].co)) < dist_sq
            {
                if split_faces {
                    edge_tagged[e] = true;
                }
                continue;
            }
            if vert_active[a] || vert_active[b] {
                edge_class[e] = EdgeClass::Act;
            } else {
                edge_class[e] = EdgeClass::Remain;
                if split_faces {
                    edge_tagged[e] = true;
                }
            }
        }
        let edges_of = |class: EdgeClass| -> Vec<usize> {
            (0..self.edges.len()).filter(|&e| edge_class[e] == class).collect()
        };
        let act_edges = edges_of(EdgeClass::Act);
        let remain_edges = edges_of(EdgeClass::Remain);
        let act_verts: Vec<usize> =
            (0..self.verts.len()).filter(|&v| vert_active[v]).collect();
        let remain_verts: Vec<usize> =
            (0..self.verts.len()).filter(|&v| vert_remain(self, v)).collect();

        let mut cut_edges: Vec<usize> = Vec::new();
        let mut note_cut = |e: usize, cut: &mut Vec<usize>| {
            if !cut.contains(&e) {
                cut.push(e);
            }
        };

        // Edge x Edge.
        let edgexedge = |mesh: &Mesh,
                         e_a: usize,
                         e_b: usize,
                         pairs: &mut Vec<[SplitElem; 2]>,
                         cut: &mut Vec<usize>| {
            if mesh.edges[e_a].v.iter().any(|v| mesh.edges[e_b].v.contains(v)) {
                return;
            }
            let co_a = mesh.verts[mesh.edges[e_a].v[0]].co;
            let dir_a = sub(mesh.verts[mesh.edges[e_a].v[1]].co, co_a);
            let co_b = mesh.verts[mesh.edges[e_b].v[0]].co;
            let dir_b = sub(mesh.verts[mesh.edges[e_b].v[1]].co, co_b);
            let Some((lambda_a, lambda_b)) =
                isect_ray_ray_epsilon(co_a, dir_a, co_b, dir_b, dist_sq * dist_sq)
            else {
                return;
            };
            // Endpoint proximity is vert-x-edge's job.
            let near_end = |lambda: f32, dir: [f32; 3]| {
                let f = if lambda < 0.5 { lambda } else { 1.0 - lambda };
                f * f * len_sq(dir) < dist_sq
            };
            if !(0.0..=1.0).contains(&lambda_a)
                || !(0.0..=1.0).contains(&lambda_b)
                || near_end(lambda_a, dir_a)
                || near_end(lambda_b, dir_b)
            {
                return;
            }
            let near_a = add(co_a, scale(dir_a, lambda_a));
            let near_b = add(co_b, scale(dir_b, lambda_b));
            if len_sq(sub(near_a, near_b)) < dist_sq {
                note_cut(e_a, cut);
                note_cut(e_b, cut);
                pairs.push([
                    SplitElem::Edge { edge: e_a, lambda: lambda_a },
                    SplitElem::Edge { edge: e_b, lambda: lambda_b },
                ]);
            }
        };
        for (i, &e_a) in act_edges.iter().enumerate() {
            for &e_b in &act_edges[i + 1..] {
                edgexedge(self, e_a, e_b, &mut pairs, &mut cut_edges);
            }
        }
        for &e_a in &remain_edges {
            for &e_b in &act_edges {
                edgexedge(self, e_a, e_b, &mut pairs, &mut cut_edges);
            }
        }

        // Edge x Vert.
        let edgexvert = |mesh: &Mesh,
                         e: usize,
                         v: usize,
                         pairs: &mut Vec<[SplitElem; 2]>,
                         cut: &mut Vec<usize>| {
            let co = mesh.verts[mesh.edges[e].v[0]].co;
            let dir = sub(mesh.verts[mesh.edges[e].v[1]].co, co);
            let lambda = ray_point_factor(mesh.verts[v].co, co, dir);
            if !(0.0..=1.0).contains(&lambda) {
                return;
            }
            let (e_v, factor) = if lambda < 0.5 {
                (mesh.edges[e].v[0], lambda)
            } else {
                (mesh.edges[e].v[1], 1.0 - lambda)
            };
            if v == e_v || factor * factor * len_sq(dir) < dist_sq {
                return;
            }
            let closest = add(co, scale(dir, lambda));
            if len_sq(sub(mesh.verts[v].co, closest)) < dist_sq {
                note_cut(e, cut);
                pairs.push([
                    SplitElem::Edge { edge: e, lambda },
                    SplitElem::Vert(v),
                ]);
            }
        };
        for &e in &act_edges {
            for &v in act_verts.iter().chain(remain_verts.iter()) {
                edgexvert(self, e, v, &mut pairs, &mut cut_edges);
            }
        }
        for &e in &remain_edges {
            for &v in &act_verts {
                edgexvert(self, e, v, &mut pairs, &mut cut_edges);
            }
        }

        // Split cut edges, converting pairs to vert x vert. Cuts on
        // one edge are sorted by lambda and applied progressively.
        if pairs.len() > vertxvert_len {
            for &e in &cut_edges {
                let mut cuts: Vec<(f32, usize, usize)> = Vec::new(); // lambda, pair, side
                for (pi, pair) in pairs.iter().enumerate().skip(vertxvert_len) {
                    for (side, elem) in pair.iter().enumerate() {
                        if let SplitElem::Edge { edge, lambda } = elem {
                            if *edge == e {
                                cuts.push((*lambda, pi, side));
                            }
                        }
                    }
                }
                cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut lambda_prev = 0.0f32;
                for (lambda, pi, side) in cuts {
                    let rel = (lambda - lambda_prev) / (1.0 - lambda_prev);
                    lambda_prev = lambda;
                    if split_faces {
                        edge_tagged[e] = false;
                    }
                    let v_new = self.edge_split(e, rel);
                    pairs[pi][side] = SplitElem::Vert(v_new);
                }
            }
        }

        let Some(target_map) = target_map else {
            return false;
        };
        if pairs.is_empty() {
            return false;
        }
        let vert_of = |elem: SplitElem| match elem {
            SplitElem::Vert(v) => v,
            SplitElem::Edge { .. } => panic!("pair not converted to verts"),
        };
        for pair in &pairs {
            target_map.insert(vert_of(pair[0]), vert_of(pair[1]));
        }
        // Resolve chains so every key points at the final target.
        for pair in &mut pairs {
            let key = vert_of(pair[0]);
            let mut val = vert_of(pair[1]);
            while let Some(&next) = target_map.get(&val) {
                if next == val {
                    break;
                }
                val = next;
            }
            if val != vert_of(pair[1]) {
                target_map.insert(key, val);
                pair[1] = SplitElem::Vert(val);
            }
        }

        if split_faces {
            self.split_faces_along_pairs(&pairs, &mut edge_tagged, dist);
        }
        true
    }

    fn split_faces_along_pairs(
        &mut self,
        pairs: &[[SplitElem; 2]],
        edge_tagged: &mut [bool],
        dist: f32,
    ) {
        // Vertex -> position in the flattened pair array.
        let mut vert_index: HashMap<usize, usize> = HashMap::new();
        for (i, pair) in pairs.iter().enumerate() {
            for (side, elem) in pair.iter().enumerate() {
                if let SplitElem::Vert(v) = elem {
                    vert_index.insert(*v, i * 2 + side);
                }
            }
        }
        let partner = |v: usize, vert_index: &HashMap<usize, usize>| -> Option<usize> {
            let idx = *vert_index.get(&v)?;
            let other = if idx % 2 == 1 { idx - 1 } else { idx + 1 };
            match pairs[other / 2][other % 2] {
                SplitElem::Vert(v) => Some(v),
                SplitElem::Edge { .. } => None,
            }
        };

        let edge_count = self.edges.len();
        for e in 0..edge_count {
            if !self.edges[e].alive || edge_tagged.get(e).copied().unwrap_or(false) {
                continue;
            }
            let (mut va, mut vb) = (self.edges[e].v[0], self.edges[e].v[1]);
            if !vert_index.contains_key(&va) && !vert_index.contains_key(&vb) {
                continue;
            }
            edge_tagged[e] = true;
            if !vert_index.contains_key(&va) {
                std::mem::swap(&mut va, &mut vb);
            }
            let Some(va_dest) = partner(va, &vert_index) else { continue };
            if self.vert_pair_share_face(va, va_dest) {
                continue;
            }
            // Walk an edge-net from va until a face can be split.
            let mut edgenet: Vec<usize> = Vec::new();
            let mut e_net = e;
            let mut v_other = vb;
            let mut best_face = None;
            loop {
                let v_other_dest = partner(v_other, &vert_index).unwrap_or(v_other);
                if vert_index.contains_key(&v_other)
                    && self.vert_pair_share_face(v_other, v_other_dest)
                {
                    break;
                }
                if va_dest == v_other_dest {
                    break;
                }
                if edgenet.is_empty() && self.edge_exists(va_dest, v_other_dest).is_some() {
                    break;
                }
                edgenet.push(e_net);
                best_face = self.vert_pair_best_face(va_dest, v_other_dest, &edgenet, dist);
                if best_face.is_some() {
                    // Connect net ends to their destinations if needed.
                    if va_dest != va && self.edge_exists(va_dest, va).is_none() {
                        let vb2 = if edgenet.len() > 1 {
                            self.other_vert(edgenet[0], va)
                        } else {
                            v_other_dest
                        };
                        self.edges.push(Edge { v: [va_dest, vb2], ..Default::default() });
                        edgenet[0] = self.edges.len() - 1;
                    }
                    if edgenet.len() > 1
                        && v_other_dest != v_other
                        && self.edge_exists(v_other_dest, v_other).is_none()
                    {
                        let last = *edgenet.last().unwrap();
                        let other = self.other_vert(last, v_other);
                        self.edges
                            .push(Edge { v: [v_other_dest, other], ..Default::default() });
                        *edgenet.last_mut().unwrap() = self.edges.len() - 1;
                    }
                    break;
                }
                // Extend the net along a wire edge, or an untagged
                // edge touching active geometry.
                let mut e_next = None;
                for cand in self.vert_edges(v_other) {
                    if cand == e_net {
                        continue;
                    }
                    if !self.edge_faces(cand).is_empty() {
                        if edge_tagged.get(cand).copied().unwrap_or(false) {
                            continue;
                        }
                        if cand >= edge_tagged.len() {
                            continue;
                        }
                        edge_tagged[cand] = true;
                    } else if !self.edge_faces(e_net).is_empty() {
                        continue;
                    }
                    e_next = Some(cand);
                    break;
                }
                let Some(e_next) = e_next else { break };
                e_net = e_next;
                v_other = self.other_vert(e_net, v_other);
                if v_other == va {
                    break;
                }
            }
            if let Some(face) = best_face {
                // Chain of vertices along the net, dest to dest.
                let mut chain = vec![va_dest];
                let mut current = va_dest;
                for &ei in &edgenet {
                    current = self.other_vert(ei, current);
                    chain.push(current);
                }
                self.face_split_edgenet(face, &chain);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_verts_pair_into_target_map() {
        let mut mesh = Mesh {
            verts: vec![
                Vert { co: [0.0, 0.0, 0.0], hflag: hflag::SELECT, alive: true },
                Vert { co: [0.01, 0.0, 0.0], hflag: 0, alive: true },
                Vert { co: [5.0, 0.0, 0.0], hflag: 0, alive: true },
            ],
            ..Default::default()
        };
        let mut map = HashMap::new();
        let ok = mesh.mesh_intersect_edges(hflag::SELECT, 0.1, false, Some(&mut map));
        assert!(ok);
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn crossing_edges_are_split() {
        // Two long edges crossing at the origin, endpoints active.
        let mut mesh = Mesh::default();
        for co in [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0]] {
            mesh.verts.push(Vert { co, hflag: hflag::SELECT, alive: true });
        }
        mesh.edges.push(Edge { v: [0, 1], ..Default::default() });
        mesh.edges.push(Edge { v: [2, 3], ..Default::default() });
        let mut map = HashMap::new();
        let ok = mesh.mesh_intersect_edges(hflag::SELECT, 0.1, false, Some(&mut map));
        assert!(ok);
        // Each edge split once: 4 original + 2 new verts.
        assert_eq!(mesh.verts.len(), 6);
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn no_target_map_returns_false() {
        let mut mesh = Mesh {
            verts: vec![
                Vert { co: [0.0; 3], hflag: hflag::SELECT, alive: true },
                Vert { co: [0.01, 0.0, 0.0], hflag: 0, alive: true },
            ],
            ..Default::default()
        };
        assert!(!mesh.mesh_intersect_edges(hflag::SELECT, 0.1, false, None));
    }
}
