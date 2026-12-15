// Rust port of upstream Blender file `source/blender/bmesh/tools/bmesh_decimate_dissolve.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// Planar decimate: dissolve edges between near-coplanar faces into
// n-gons (cheapest angle first, heap-ordered), clean up wire edges
// left behind, then dissolve near-straight two-edge vertices with a
// degenerate-collapse guard.
// Omissions: one UV layer for the UV delimiter (upstream checks all
// float2 layers); face-join failure cases that upstream resolves by
// returning an existing face are treated as "cannot dissolve";
// custom data other than loop UVs is not interpolated.

pub const ORIGINAL_PATH: &str = "source/blender/bmesh/tools/bmesh_decimate_dissolve.cc";
pub const ORIGINAL_LINES: u32 = 578;
pub const STATUS: &str = "written-partial";

use std::cmp::Ordering;
use std::collections::BinaryHeap;

const COST_INVALID: f32 = f32::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Delimit(pub u32);
impl Delimit {
    pub const NONE: Self = Self(0);
    pub const NORMAL: Self = Self(1 << 0);
    pub const MATERIAL: Self = Self(1 << 1);
    pub const SEAM: Self = Self(1 << 2);
    pub const SHARP: Self = Self(1 << 3);
    pub const UV: Self = Self(1 << 4);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for Delimit {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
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
    pub seam: bool,
    pub smooth: bool,
    pub alive: bool,
}
impl Default for Edge {
    fn default() -> Self {
        Self { v: [0, 0], seam: false, smooth: true, alive: true }
    }
}

#[derive(Clone, Debug)]
pub struct Face {
    pub verts: Vec<usize>,
    /// Per-corner UVs, parallel to `verts` when present.
    pub loop_uvs: Option<Vec<[f32; 2]>>,
    pub mat_nr: i32,
    pub oflag: u16,
    pub alive: bool,
}
impl Default for Face {
    fn default() -> Self {
        Self {
            verts: Vec::new(),
            loop_uvs: None,
            mat_nr: 0,
            oflag: 0,
            alive: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
}

// --- vector helpers -------------------------------------------------------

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
fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    if l > 0.0 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0; 3]
    }
}

// --- lazy heap with cost updates ------------------------------------------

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
    fn insert(&mut self, elem: usize, cost: f32) {
        self.version[elem] += 1;
        self.cost[elem] = Some(cost);
        self.heap.push(HeapItem { cost, elem, version: self.version[elem] });
    }
    fn update(&mut self, elem: usize, cost: f32) {
        if self.cost[elem].is_some() {
            self.insert(elem, cost);
        }
    }
    fn remove(&mut self, elem: usize) {
        self.cost[elem] = None;
        self.version[elem] += 1;
    }
    fn cost_of(&self, elem: usize) -> Option<f32> {
        self.cost[elem]
    }
    /// Cheapest live entry, discarding stale ones.
    fn top(&mut self) -> Option<(usize, f32)> {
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
    fn pop_top(&mut self) -> Option<(usize, f32)> {
        let top = self.top()?;
        self.heap.pop();
        Some(top)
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

    /// Consistent winding across the edge (loops run opposite ways).
    fn edge_is_contiguous(&self, e: usize) -> bool {
        let faces = self.edge_faces(e);
        if faces.len() != 2 {
            return false;
        }
        let [a, b] = self.edges[e].v;
        let dir = |f: usize| {
            let face = &self.faces[f];
            let n = face.verts.len();
            (0..n).any(|i| face.verts[i] == a && face.verts[(i + 1) % n] == b)
        };
        dir(faces[0]) != dir(faces[1])
    }

    fn edge_is_contiguous_uv(&self, e: usize) -> bool {
        let faces = self.edge_faces(e);
        if faces.len() != 2 {
            return false;
        }
        let uv_at = |f: usize, v: usize| -> Option<[f32; 2]> {
            let face = &self.faces[f];
            let uvs = face.loop_uvs.as_ref()?;
            face.verts.iter().position(|&x| x == v).map(|i| uvs[i])
        };
        let [a, b] = self.edges[e].v;
        match (uv_at(faces[0], a), uv_at(faces[1], a), uv_at(faces[0], b), uv_at(faces[1], b)) {
            (Some(a0), Some(a1), Some(b0), Some(b1)) => a0 == a1 && b0 == b1,
            _ => true, // no UV layer: nothing to delimit
        }
    }

    fn edge_is_delimiter(&self, e: usize, delimit: Delimit) -> bool {
        debug_assert_eq!(self.edge_faces(e).len(), 2);
        if delimit.contains(Delimit::SEAM) && self.edges[e].seam {
            return true;
        }
        if delimit.contains(Delimit::SHARP) && !self.edges[e].smooth {
            return true;
        }
        if delimit.contains(Delimit::MATERIAL) {
            let faces = self.edge_faces(e);
            if self.faces[faces[0]].mat_nr != self.faces[faces[1]].mat_nr {
                return true;
            }
        }
        if delimit.contains(Delimit::NORMAL) && !self.edge_is_contiguous(e) {
            return true;
        }
        if delimit.contains(Delimit::UV) && !self.edge_is_contiguous_uv(e) {
            return true;
        }
        false
    }

    fn vert_is_delimiter(&self, v: usize, delimit: Delimit) -> bool {
        if delimit == Delimit::NONE {
            return false;
        }
        self.vert_edges(v)
            .iter()
            .any(|&e| self.edge_faces(e).len() == 2 && self.edge_is_delimiter(e, delimit))
    }

    /// Dissolve error: negative cosine of the face angle (cheapest =
    /// flattest first), or `COST_INVALID`.
    fn edge_dissolve_error(&self, e: usize, delimit: Delimit) -> f32 {
        let faces = self.edge_faces(e);
        if faces.len() == 2 && !self.edge_is_delimiter(e, delimit) {
            let mut angle_cos_neg =
                dot(self.face_normal(faces[0]), self.face_normal(faces[1]));
            if self.edge_is_contiguous(e) {
                angle_cos_neg = -angle_cos_neg;
            }
            angle_cos_neg
        } else {
            COST_INVALID
        }
    }

    /// `pi - angle` at a two-edge vertex, else 90 degrees.
    fn vert_edge_angle(&self, v: usize) -> f32 {
        let edges = self.vert_edges(v);
        if edges.len() == 2 {
            let a = self.verts[self.other_vert(edges[0], v)].co;
            let b = self.verts[self.other_vert(edges[1], v)].co;
            let c = self.verts[v].co;
            let (d1, d2) = (normalize(sub(a, c)), normalize(sub(b, c)));
            std::f32::consts::PI - dot(d1, d2).clamp(-1.0, 1.0).acos()
        } else {
            std::f32::consts::FRAC_PI_2
        }
    }

    /// Vertex dissolve cost: edge angle scaled by the face angle of a
    /// manifold edge, so sharp corners between near-planar faces are
    /// not left behind. Delimited vertices use the plain angle.
    fn vert_edge_face_angle(&self, v: usize, delimit: Delimit) -> f32 {
        const UNIT: f32 = std::f32::consts::FRAC_PI_2;
        let angle = self.vert_edge_angle(v);
        if let Some(&e) = self.vert_edges(v).first() {
            let faces = self.edge_faces(e);
            if faces.len() == 2 && !self.vert_is_delimiter(v, delimit) {
                let face_angle = dot(self.face_normal(faces[0]), self.face_normal(faces[1]))
                    .clamp(-1.0, 1.0)
                    .acos();
                return (angle / UNIT) * (face_angle / UNIT) * UNIT;
            }
        }
        angle
    }

    /// Join the two faces sharing edge `e` into one n-gon.
    /// Returns the surviving face index.
    ///
    /// The faces may share more than `e`: after neighbouring joins
    /// they can share a whole chain of edges through a common vert
    /// (e.g. the last two hexagons of a dissolved 2x2 grid share two
    /// edges via the centre vert). Upstream `BM_faces_join` unions
    /// the faces, so the joined boundary is the symmetric difference
    /// of the two rings' edges -- every shared edge is dissolved,
    /// not just `e`. A single-edge splice would duplicate the chain
    /// verts and wrongly reject the join.
    fn faces_join_pair(&mut self, e: usize) -> Option<usize> {
        let faces = self.edge_faces(e);
        if faces.len() != 2 {
            return None;
        }
        // Directed boundary edges of both faces, with the UV of the
        // edge's first vert when a UV layer is present on both.
        let have_uvs = self.faces[faces[0]].loop_uvs.is_some()
            && self.faces[faces[1]].loop_uvs.is_some();
        let mut directed: Vec<(usize, usize, Option<[f32; 2]>)> = Vec::new();
        for &fi in &faces {
            let face = &self.faces[fi];
            let n = face.verts.len();
            for i in 0..n {
                let uv = if have_uvs {
                    face.loop_uvs.as_ref().map(|uvs| uvs[i])
                } else {
                    None
                };
                directed.push((face.verts[i], face.verts[(i + 1) % n], uv));
            }
        }
        // Shared edges appear in both rings (opposite directions in a
        // consistently wound mesh); drop every occurrence of them.
        let shared: Vec<(usize, usize)> = directed
            .iter()
            .map(|&(a, b, _)| (a.min(b), a.max(b)))
            .filter(|pair| {
                directed
                    .iter()
                    .filter(|&&(a, b, _)| (a.min(b), a.max(b)) == *pair)
                    .count()
                    > 1
            })
            .collect();
        let boundary: Vec<(usize, usize, Option<[f32; 2]>)> = directed
            .into_iter()
            .filter(|&(a, b, _)| !shared.contains(&(a.min(b), a.max(b))))
            .collect();
        if boundary.len() < 3 {
            return None; // identical/double face: nothing to join
        }
        // Chain the boundary edges into one cycle.
        let mut verts: Vec<usize> = Vec::with_capacity(boundary.len());
        let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(boundary.len());
        let mut used = vec![false; boundary.len()];
        let mut cur = boundary[0].0;
        loop {
            let next = boundary
                .iter()
                .enumerate()
                .find(|(i, edge)| !used[*i] && edge.0 == cur);
            let Some((i, &(from, to, uv))) = next else {
                return None; // boundary does not chain
            };
            // A second unused edge from the same vert would make the
            // union boundary branch (non-manifold join).
            if boundary
                .iter()
                .enumerate()
                .any(|(j, edge)| j != i && !used[j] && edge.0 == cur)
            {
                return None;
            }
            used[i] = true;
            verts.push(from);
            if let Some(uv) = uv {
                uvs.push(uv);
            }
            cur = to;
            if cur == boundary[0].0 {
                break;
            }
            if verts.len() > boundary.len() {
                return None;
            }
        }
        if !used.iter().all(|&u| u) || verts.len() < 3 {
            return None; // more than one boundary cycle
        }
        let mut sorted = verts.clone();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted.len() != verts.len() {
            return None; // would create a degenerate/double face
        }
        let keep = faces[0];
        self.faces[keep].verts = verts;
        self.faces[keep].loop_uvs = if have_uvs { Some(uvs) } else { None };
        self.faces[faces[1]].alive = false;
        // Dissolve every shared edge, not just `e`.
        for edge in &mut self.edges {
            if edge.alive
                && shared.contains(&(edge.v[0].min(edge.v[1]), edge.v[0].max(edge.v[1])))
            {
                edge.alive = false;
            }
        }
        Some(keep)
    }

    /// Remove a two-edge vertex, joining its edges into one.
    /// Returns the joined edge index.
    fn vert_collapse_edge(&mut self, v: usize) -> Option<usize> {
        let edges = self.vert_edges(v);
        if edges.len() != 2 {
            return None;
        }
        let ends = [
            self.other_vert(edges[0], v),
            self.other_vert(edges[1], v),
        ];
        if ends[0] == ends[1] {
            return None;
        }
        for face in &mut self.faces {
            if !face.alive {
                continue;
            }
            if let Some(pos) = face.verts.iter().position(|&x| x == v) {
                face.verts.remove(pos);
                if let Some(uvs) = &mut face.loop_uvs {
                    uvs.remove(pos);
                }
                if face.verts.len() < 3 {
                    face.alive = false;
                }
            }
        }
        self.edges[edges[0]].alive = false;
        self.edges[edges[1]].alive = false;
        self.verts[v].alive = false;
        // Reuse an existing edge between the ends if there is one.
        if let Some(existing) = self
            .edges
            .iter()
            .position(|e| e.alive && (e.v == ends || e.v == [ends[1], ends[0]]))
        {
            return Some(existing);
        }
        self.edges.push(Edge { v: ends, ..Default::default() });
        Some(self.edges.len() - 1)
    }

    /// Degenerate check for collapsing a two-edge vertex: projected
    /// ear triangles must not flip corners or contain other corners.
    fn vert_collapse_is_degenerate(&self, v: usize) -> bool {
        let edges = self.vert_edges(v);
        if edges.len() != 2 {
            return true;
        }
        if edges.iter().any(|&e| self.edge_faces(e).is_empty()) {
            return false; // wire edges are allowed
        }
        let pair = [
            self.other_vert(edges[0], v),
            self.other_vert(edges[1], v),
        ];
        let (a, c, b) = (
            self.verts[pair[0]].co,
            self.verts[v].co,
            self.verts[pair[1]].co,
        );
        let cos = dot(normalize(sub(a, c)), normalize(sub(b, c)));
        if cos.abs() >= 1.0 - f32::EPSILON {
            return false; // straight line: nothing to flip
        }
        for &fi in &self.edge_faces(edges[1]) {
            let face = &self.faces[fi];
            if face.verts.len() > 3 && face.verts.contains(&v) {
                if self.loop_collapse_is_degenerate(fi, v) {
                    return true;
                }
            }
        }
        false
    }

    fn loop_collapse_is_degenerate(&self, fi: usize, v: usize) -> bool {
        let face = &self.faces[fi];
        let n = face.verts.len();
        let pos = face.verts.iter().position(|&x| x == v).unwrap();
        let center = self.verts[v].co;
        let no = self.face_normal(fi);
        // Project onto the plane of the two non-dominant axes.
        let dominant = (0..3).max_by(|&i, &j| no[i].abs().total_cmp(&no[j].abs())).unwrap();
        let axes: Vec<usize> = (0..3).filter(|&i| i != dominant).collect();
        let proj = |co: [f32; 3]| {
            [
                co[axes[0]] - center[axes[0]],
                co[axes[1]] - center[axes[1]],
            ]
        };
        let at = |k: isize| {
            let idx = (pos as isize + k).rem_euclid(n as isize) as usize;
            proj(self.verts[face.verts[idx]].co)
        };
        let tri = [at(-1), [0.0, 0.0], at(1)];
        let cross2 = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
            (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
        };
        let sign = |x: f32| x.partial_cmp(&0.0).unwrap_or(Ordering::Equal);
        // Corner flips before/after the ear.
        let prev_v = face.verts[(pos + n - 1) % n];
        if self.vert_edges(prev_v).len() != 2 {
            let adj = at(-2);
            if sign(cross2(adj, tri[0], tri[1])) != sign(cross2(adj, tri[0], tri[2])) {
                return true;
            }
        }
        let next_v = face.verts[(pos + 1) % n];
        if self.vert_edges(next_v).len() != 2 {
            let adj = at(2);
            if sign(cross2(adj, tri[2], tri[1])) != sign(cross2(adj, tri[2], tri[0])) {
                return true;
            }
        }
        // No other face vertex inside the ear triangle.
        let mut tri = tri;
        if cross2(tri[0], tri[1], tri[2]) < 0.0 {
            tri.swap(1, 2);
        }
        for k in 2..n - 1 {
            let p = at(k as isize);
            let inside = cross2(tri[0], tri[1], p) >= 0.0
                && cross2(tri[1], tri[2], p) >= 0.0
                && cross2(tri[2], tri[0], p) >= 0.0;
            if inside {
                return true;
            }
        }
        false
    }

    /// `BM_mesh_decimate_dissolve_ex`.
    pub fn decimate_dissolve_ex(
        &mut self,
        angle_limit: f32,
        dissolve_boundaries: bool,
        mut delimit: Delimit,
        vinput: &[usize],
        einput: &[usize],
        oflag_out: u16,
    ) {
        let angle_limit_cos_neg = -angle_limit.cos();
        if delimit.contains(Delimit::UV)
            && !self.faces.iter().any(|f| f.loop_uvs.is_some())
        {
            delimit.0 &= !Delimit::UV.0;
        }
        let mut vinput: Vec<Option<usize>> = vinput.iter().map(|&v| Some(v)).collect();

        // --- first: edges ---
        {
            let was_wire: Vec<bool> = (0..self.edges.len())
                .map(|e| self.edges[e].alive && self.edge_faces(e).is_empty())
                .collect();
            let mut heap = CostHeap::new(self.edges.len());
            for &e in einput {
                if self.edges[e].alive {
                    let cost = self.edge_dissolve_error(e, delimit);
                    heap.insert(e, cost);
                }
            }
            while let Some((e, cost)) = heap.top() {
                if cost >= angle_limit_cos_neg {
                    break;
                }
                heap.pop_top();
                let joined = if self.edges[e].alive && self.edge_faces(e).len() == 2 {
                    self.faces_join_pair(e)
                } else {
                    None
                };
                match joined {
                    Some(f_new) => {
                        heap.remove(e);
                        if oflag_out != 0 {
                            self.faces[f_new].oflag |= oflag_out;
                        }
                        // Re-cost edges around the joined face. The
                        // heap may need slots for edges created later;
                        // face edges all pre-exist here.
                        let face = self.faces[f_new].clone();
                        let n = face.verts.len();
                        for i in 0..n {
                            let (a, b) = (face.verts[i], face.verts[(i + 1) % n]);
                            if let Some(ei) = self.edges.iter().position(|x| {
                                x.alive && (x.v == [a, b] || x.v == [b, a])
                            }) {
                                if ei < heap.cost.len() && heap.cost_of(ei).is_some() {
                                    let c = self.edge_dissolve_error(ei, delimit);
                                    heap.update(ei, c);
                                }
                            }
                        }
                    }
                    None => heap.insert(e, COST_INVALID),
                }
            }

            // Cleanup: edges that became wire (were not wire before)
            // are removed, with any vertices they orphan.
            for e in (0..self.edges.len()).rev() {
                if self.edges[e].alive
                    && self.edge_faces(e).is_empty()
                    && !was_wire.get(e).copied().unwrap_or(false)
                {
                    let ends = self.edges[e].v;
                    self.edges[e].alive = false;
                    for v in ends {
                        if self.vert_edges(v).is_empty() {
                            for slot in &mut vinput {
                                if *slot == Some(v) {
                                    *slot = None;
                                }
                            }
                            self.verts[v].alive = false;
                        }
                    }
                }
            }
        }

        // --- second: vertices ---
        if dissolve_boundaries {
            for slot in &vinput {
                if let Some(v) = *slot {
                    if self.verts[v].alive && self.vert_edges(v).len() == 2 {
                        self.vert_collapse_edge(v);
                    }
                }
            }
        } else {
            let mut heap = CostHeap::new(self.verts.len());
            for slot in &vinput {
                if let Some(v) = *slot {
                    if self.verts[v].alive {
                        let cost = self.vert_edge_face_angle(v, delimit);
                        heap.insert(v, cost);
                    }
                }
            }
            while let Some((v, cost)) = heap.top() {
                if cost >= angle_limit {
                    break;
                }
                heap.pop_top();
                let collapsed = if self.verts[v].alive
                    && !self.vert_collapse_is_degenerate(v)
                {
                    self.vert_collapse_edge(v)
                } else {
                    None
                };
                match collapsed {
                    Some(e_new) => {
                        heap.remove(v);
                        // Re-cost the joined edge's endpoints, plus
                        // previously-invalid vertices around its faces
                        // (they may dissolve now).
                        let mut recost: Vec<usize> = self.edges[e_new].v.to_vec();
                        for fi in self.edge_faces(e_new) {
                            let face = self.faces[fi].clone();
                            for &fv in &face.verts {
                                if heap.cost_of(fv) == Some(COST_INVALID) {
                                    recost.push(fv);
                                }
                            }
                        }
                        for rv in recost {
                            if rv < heap.cost.len()
                                && heap.cost_of(rv).is_some()
                                && self.verts[rv].alive
                            {
                                let c = self.vert_edge_face_angle(rv, delimit);
                                heap.update(rv, c);
                            }
                        }
                    }
                    None => heap.insert(v, COST_INVALID),
                }
            }
        }
    }

    /// `BM_mesh_decimate_dissolve`: all vertices and edges as input.
    pub fn decimate_dissolve(
        &mut self,
        angle_limit: f32,
        dissolve_boundaries: bool,
        delimit: Delimit,
    ) {
        let vinput: Vec<usize> = (0..self.verts.len())
            .filter(|&v| self.verts[v].alive)
            .collect();
        let einput: Vec<usize> = (0..self.edges.len())
            .filter(|&e| self.edges[e].alive)
            .collect();
        self.decimate_dissolve_ex(
            angle_limit,
            dissolve_boundaries,
            delimit,
            &vinput,
            &einput,
            0,
        );
    }

    pub fn alive_faces(&self) -> usize {
        self.faces.iter().filter(|f| f.alive).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_grid() -> Mesh {
        // 2x2 quads in a plane (9 verts), shared edges coplanar.
        let mut mesh = Mesh::default();
        for y in 0..3 {
            for x in 0..3 {
                mesh.verts.push(Vert {
                    co: [x as f32, y as f32, 0.0],
                    alive: true,
                });
            }
        }
        for y in 0..2 {
            for x in 0..2 {
                let a = y * 3 + x;
                mesh.faces.push(Face {
                    verts: vec![a, a + 1, a + 4, a + 3],
                    alive: true,
                    ..Default::default()
                });
            }
        }
        for f in &mesh.faces.clone() {
            for i in 0..4 {
                let e = [f.verts[i], f.verts[(i + 1) % 4]];
                if !mesh.edges.iter().any(|x| x.v == e || x.v == [e[1], e[0]]) {
                    mesh.edges.push(Edge { v: e, ..Default::default() });
                }
            }
        }
        mesh
    }

    #[test]
    fn planar_grid_dissolves_to_one_ngon() {
        let mut mesh = flat_grid();
        mesh.decimate_dissolve(0.1, false, Delimit::NONE);
        assert_eq!(mesh.alive_faces(), 1);
        let face = mesh.faces.iter().find(|f| f.alive).unwrap();
        assert_eq!(face.verts.len(), 4); // corners only
    }

    #[test]
    fn material_delimiter_blocks_dissolve() {
        let mut mesh = flat_grid();
        mesh.faces[0].mat_nr = 1;
        mesh.decimate_dissolve(0.1, false, Delimit::MATERIAL);
        assert!(mesh.alive_faces() > 1);
    }

    #[test]
    fn sharp_angle_is_kept() {
        // Two quads at 90 degrees: nothing dissolves at small limit.
        let mut mesh = flat_grid();
        mesh.faces.truncate(2);
        // Fold second quad up.
        mesh.verts[2].co = [1.0, 0.0, 1.0];
        mesh.verts[5].co = [1.0, 1.0, 1.0];
        mesh.decimate_dissolve(0.1, false, Delimit::NONE);
        assert_eq!(mesh.alive_faces(), 2);
    }
}
